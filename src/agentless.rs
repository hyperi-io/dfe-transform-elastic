// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! Agentless mode: the source is read off each event instead of configured.
//!
//! Each event runs through its detected source's transform exactly as agent mode
//! would, and goes out stamped `_source` with the source's catalogue label so
//! dfe-loader routes it to that source's table.

use dfe_runtime::{Event, Transform};
use metrics::Counter;
use serde_json::Value;

use crate::conf::SourceConf;
use crate::config::{Mode, SourceConfig, Unmatched};
use crate::detect::{Detector, detectable, label};
use crate::envelope::{self, Envelope, EnvelopeSetting, Resolver, detect as detect_envelope};
use crate::metrics::TransformMetrics;
use crate::pipeline::{Batch, did_not_unwrap};
use crate::registry::{self, Framing};

/// The dead-letter reason under `detect.unmatched: stop`.
const UNMATCHED: &str = "matched no source marker";

/// What an event with no transform is logged under.
const NO_TRANSFORM: &str = "unmatched";

/// One source's transform and how its output is labelled.
struct Target {
    transform: &'static (dyn Transform + Sync),
    resolver: Resolver,
    label: &'static str,
    detected: Counter,
}

impl Target {
    fn new(name: &'static str, pin: EnvelopeSetting) -> crate::Result<Self> {
        let source = registry::source(name)?;
        let label = label(name)
            .ok_or_else(|| crate::Error::Config(format!("{name} has no catalogue label")))?;
        Ok(Self {
            transform: source.transform,
            resolver: Resolver::new(pin, source.framing, source.dataset),
            label,
            detected: metrics::counter!("events_detected_total", "source" => label),
        })
    }

    /// Run the event through this source's transform and stamp the label.
    fn run(
        &self,
        batch: &mut Batch,
        conf: &SourceConf,
        event: Event,
        taken: Option<Value>,
    ) -> Option<Result<Event, String>> {
        let mut result =
            batch.transform_opened(self.transform, &self.resolver, conf, event, taken)?;
        if let Ok(event) = &mut result
            && let Some(fields) = event.as_value_mut().as_object_mut()
        {
            fields.insert("_source".into(), Value::from(self.label));
        }
        Some(result)
    }
}

/// The detector and the transforms it can hand an event to.
pub struct Agentless {
    detector: Detector,
    /// One slot per [`detectable`] source, empty for one `candidates` excludes, then one per
    /// source that reads an endpoint's records, which `candidates` never narrows.
    targets: Vec<Option<Target>>,
    /// The source of each slot after the [`detectable`] ones.
    readers: Vec<&'static str>,
    unmatched: Unmatched,
    fallback: Option<Target>,
    /// `source.envelope`, which every event no source claims is unwrapped as.
    pin: EnvelopeSetting,
    /// `source.conf`, set as `_conf` on every event before its transform runs.
    conf: SourceConf,
    events_unmatched: Counter,
    events_fallback: Counter,
}

impl Agentless {
    /// The agentless stage for `source` with `conf` set as `_conf` on every event,
    /// or `None` in agent mode.
    ///
    /// # Errors
    ///
    /// When a candidate or the fallback names no registered, labelled source.
    pub fn new(
        source: &SourceConfig,
        conf: &SourceConf,
        metrics: &TransformMetrics,
    ) -> crate::Result<Option<Self>> {
        if source.mode != Mode::Agentless {
            return Ok(None);
        }
        let detector = Detector::new(&source.detect.candidates)
            .map_err(|e| crate::Error::Config(e.to_string()))?;

        let mut targets = Vec::with_capacity(detectable().len());
        for &name in detectable() {
            let wanted = source.detect.candidates.is_empty()
                || source.detect.candidates.iter().any(|c| c == name);
            let target = || Target::new(name, source.envelope);
            targets.push(wanted.then(target).transpose()?);
        }
        let readers: Vec<_> = envelope::readers().map(|r| r.source).collect();
        for &name in &readers {
            targets.push(Some(Target::new(name, source.envelope)?));
        }

        let fallback = match source.detect.unmatched {
            Unmatched::Fallback => {
                let name = registry::sources()
                    .find(|s| *s == source.detect.fallback)
                    .ok_or_else(|| crate::Error::UnknownSource(source.detect.fallback.clone()))?;
                Some(Target::new(name, source.envelope)?)
            }
            Unmatched::Passthrough | Unmatched::Stop => None,
        };

        Ok(Some(Self {
            detector,
            targets,
            readers,
            unmatched: source.detect.unmatched,
            fallback,
            pin: source.envelope,
            conf: conf.clone(),
            events_unmatched: metrics.events_unmatched.clone(),
            events_fallback: metrics.events_fallback.clone(),
        }))
    }

    /// Detect the event's source, transform and label it, counted in `batch`
    /// as [`Batch::transform`] counts it. `scratch` is reused between events.
    pub fn transform(
        &self,
        batch: &mut Batch,
        mut event: Event,
        scratch: &mut String,
    ) -> Option<Result<Event, String>> {
        let came = envelope::kept(&event, None);
        let taken = match envelope::open(&mut event) {
            Ok(taken) => taken,
            Err(e) => return Some(Err(batch.failed(NO_TRANSFORM, did_not_unwrap(&e)))),
        };
        let found = match envelope::reader(&event) {
            // An endpoint's record names what it is, so it needs no marker.
            Some(Ok(reader)) => self
                .readers
                .iter()
                .position(|source| *source == reader.source)
                .map(|at| detectable().len() + at),
            // The fallback's pipeline cannot read a record either.
            Some(Err(reason)) if self.unmatched != Unmatched::Stop => {
                self.events_unmatched.increment(1);
                batch.envelopes.unread.add(reason);
                envelope::pass_on(&mut event, came, taken, None);
                return Some(batch.emitted(NO_TRANSFORM, event));
            }
            Some(Err(_)) => None,
            // A fetched event carries the provider's own payload, which no
            // syslog marker describes.
            None if is_fetched(&event) => None,
            None => self.detector.detect_event(&event, scratch),
        };
        match found.and_then(|i| self.targets[i].as_ref()) {
            Some(target) => {
                target.detected.increment(1);
                target.run(batch, &self.conf, event, taken)
            }
            None => self.unmatched(batch, event, taken),
        }
    }

    /// An event no marker claimed, handled as `detect.unmatched` says.
    #[cold]
    #[inline(never)]
    fn unmatched(
        &self,
        batch: &mut Batch,
        mut event: Event,
        taken: Option<Value>,
    ) -> Option<Result<Event, String>> {
        self.events_unmatched.increment(1);
        if let Some(target) = &self.fallback {
            self.events_fallback.increment(1);
            return target.run(batch, &self.conf, event, taken);
        }
        if self.unmatched == Unmatched::Stop {
            return Some(Err(batch.failed(NO_TRANSFORM, UNMATCHED.to_owned())));
        }
        Some(match unwrap_receiver(&mut event, self.pin) {
            Ok(()) => {
                envelope::keep_read_time(&mut event, taken);
                batch.emitted(NO_TRANSFORM, event)
            }
            Err(e) => Err(batch.failed(NO_TRANSFORM, did_not_unwrap(&e))),
        })
    }
}

fn is_fetched(event: &Event) -> bool {
    event
        .as_value()
        .as_object()
        .is_some_and(|fields| fields.contains_key("_source_fetcher"))
}

/// Lift a receiver delivery to the Beats layout and drop its `_source`, so the
/// loader files the row under the sink topic's default table. Any other family
/// is left exactly as it arrived.
fn unwrap_receiver(event: &mut Event, pin: EnvelopeSetting) -> crate::Result<()> {
    let detected = detect_envelope(event);
    if pin.pinned().unwrap_or(detected.family) != Envelope::Receiver {
        return Ok(());
    }
    Envelope::Receiver.unwrap_into_beats(event, Framing::Body, &detected.variant)?;
    event.remove("_source");
    Ok(())
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use scalo::metrics::MetricsManager;
    use serde_json::json;

    use super::*;
    use crate::config::DetectConfig;
    use crate::envelope::hyperi_agent::Unread;

    const ASA: &str = "filebeat.cisco_asa.default";
    const IOS: &str = "filebeat.cisco_ios.default";

    fn stage(unmatched: Unmatched, fallback: &str, candidates: &[&str]) -> Agentless {
        let config = SourceConfig {
            mode: Mode::Agentless,
            detect: DetectConfig {
                unmatched,
                fallback: fallback.into(),
                candidates: candidates.iter().map(|c| (*c).to_owned()).collect(),
            },
            ..SourceConfig::default()
        };
        let metrics = TransformMetrics::register(&MetricsManager::new("test"), "0", "0");
        Agentless::new(&config, &SourceConf::new(&config.conf), &metrics)
            .expect("the config builds")
            .expect("agentless mode")
    }

    /// dfe-receiver's syslog output for one line.
    fn receiver(body: &str) -> Event {
        Event::new(json!({
            "_source": "syslog",
            "message": body,
            "facility": "local4",
            "severity": "notice",
            "timestamp": "2026-03-03T10:30:00+11:00",
            "hostname": "fw01",
            "appname": null,
            "procid": null,
            "msgid": null,
            "structured_data": [],
        }))
    }

    const ASA_LINE: &str = "%ASA-6-302013: Built inbound TCP connection 1 for outside:10.0.0.1/80 \
                            (10.0.0.1/80) to inside:10.0.0.2/1234 (10.0.0.2/1234)";
    const IOS_LINE: &str = "%SYS-5-CONFIG_I: Configured from console by admin on vty0";
    const JUNK: &str = "nothing here names a device";

    /// The events that came through, and the batch they made.
    fn ran(stage: &Agentless, events: Vec<Event>) -> (Vec<Event>, Batch) {
        let mut batch = Batch::default();
        let mut scratch = String::new();
        let out = events
            .into_iter()
            .filter_map(|event| stage.transform(&mut batch, event, &mut scratch)?.ok())
            .collect();
        (out, batch)
    }

    fn sources_of(events: &[Event]) -> Vec<Option<String>> {
        events
            .iter()
            .map(|e| e.get_str("_source").map(str::to_owned))
            .collect()
    }

    #[test]
    fn an_unmatched_text_log_keeps_the_time_its_shipper_sent() {
        let record = json!({ "log": JUNK, "date": 1_771_459_200.0, "_source": "main" });
        let (out, _) = ran(
            &stage(Unmatched::Passthrough, "", &[]),
            vec![Event::new(record)],
        );
        assert_eq!(
            out[0].get_str("@timestamp"),
            Some("2026-02-19T00:00:00.000Z")
        );
        assert_eq!(out[0].get("_read_at"), None);
    }

    #[test]
    fn a_marker_is_found_wherever_the_line_is() {
        let agentless = stage(Unmatched::Stop, "", &[]);
        let events = vec![
            Event::new(json!({ "_signal": "log", "body": ASA_LINE })),
            Event::new(json!({ "_raw": null, "message": ASA_LINE })),
            Event::new(json!({ "_raw": "", "message": ASA_LINE })),
        ];
        let (out, _) = ran(&agentless, events);
        assert_eq!(sources_of(&out), vec![label(ASA).map(str::to_owned); 3]);
    }

    #[test]
    fn a_pinned_receiver_unwraps_what_no_marker_names() {
        let config = SourceConfig {
            mode: Mode::Agentless,
            envelope: EnvelopeSetting::Receiver,
            ..SourceConfig::default()
        };
        let metrics = TransformMetrics::register(&MetricsManager::new("test"), "0", "0");
        let agentless = Agentless::new(&config, &SourceConf::new(&config.conf), &metrics)
            .expect("the config builds")
            .expect("agentless mode");
        let record = json!({ "message": JUNK, "hostname": "fw01", "facility": "local4" });
        let (out, _) = ran(&agentless, vec![Event::new(record)]);
        assert_eq!(out[0].get("facility"), None);
        assert!(out[0].has("log.syslog.facility"));
    }

    /// Each row is a stage, three receiver lines, and the `_source` each output
    /// event must carry. `None` is an event left unlabelled for the loader's
    /// default table, and one that doesn't come out is an error.
    #[test]
    fn stamps_each_event_and_handles_the_unmatched() {
        let asa = label(ASA).map(str::to_owned);
        let ios = label(IOS).map(str::to_owned);
        let rows = [
            (
                "passthrough leaves the stranger unlabelled",
                stage(Unmatched::Passthrough, "", &[]),
                vec![asa.clone(), ios.clone(), None],
            ),
            (
                "fallback labels the stranger as the fallback",
                stage(Unmatched::Fallback, IOS, &[]),
                vec![asa.clone(), ios.clone(), ios.clone()],
            ),
            (
                "stop holds back the stranger alone",
                stage(Unmatched::Stop, "", &[]),
                vec![asa.clone(), ios.clone()],
            ),
            (
                "a candidates list sends ASA lines to the IOS catch-all",
                stage(Unmatched::Passthrough, "", &[IOS]),
                vec![ios.clone(), ios.clone(), None],
            ),
        ];
        for (name, agentless, want) in rows {
            let events = vec![receiver(ASA_LINE), receiver(IOS_LINE), receiver(JUNK)];
            let (out, Batch { outcome, .. }) = ran(&agentless, events);
            assert_eq!(sources_of(&out), want, "{name}");
            assert_eq!(outcome.errored, 3 - want.len(), "{name}");
            assert_eq!(outcome.total(), 3, "{name}");
        }
    }

    /// The map reaches the detected source's transform: a nexus line stamped `IST`, which
    /// names more than one zone, parses with a `tz_map` and is a pipeline error without one.
    #[test]
    fn the_conf_is_set_on_events_a_detected_source_transforms() {
        const NEXUS: &str = "filebeat.cisco_nexus.default";
        const LINE: &str = "<189>Jun 14 15:10:05 192.0.2.10 6031594: Jun 14 15:10:00.123 IST: \
                            %ETHPORT-5-IF_UP: Interface Ethernet1/10 is up in mode access";
        let tz_map = json!({"tz_map": [{"tz_short": "IST", "tz_long": "Asia/Kolkata"}]});
        let serde_json::Value::Object(conf) = tz_map else {
            panic!("an object literal");
        };
        let mut config = SourceConfig {
            mode: Mode::Agentless,
            detect: DetectConfig {
                candidates: vec![NEXUS.into()],
                ..DetectConfig::default()
            },
            ..SourceConfig::default()
        };
        let metrics = TransformMetrics::register(&MetricsManager::new("test"), "0", "0");
        let kinds: Vec<Option<String>> = [serde_json::Map::new(), conf]
            .into_iter()
            .map(|settings| {
                config.conf = settings;
                let agentless = Agentless::new(&config, &SourceConf::new(&config.conf), &metrics)
                    .expect("the config builds")
                    .expect("agentless mode");
                // The receiver keeps the original line in `_raw`, which the nexus
                // pipeline needs whole.
                let mut event = receiver(LINE);
                event
                    .set("_raw", json!(LINE))
                    .expect("an object takes a key");
                let (out, _) = ran(&agentless, vec![event]);
                out[0].get_str("event.kind").map(str::to_owned)
            })
            .collect();
        assert_eq!(kinds, [Some("pipeline_error".into()), Some("event".into())]);
    }

    /// A hyperi-agent record goes to its channel's source beside the syslog lines, whatever
    /// `candidates` holds, and one no source reads stays whole under every policy but `stop`.
    #[test]
    fn a_hyperi_agent_record_is_routed_by_its_channel() {
        let record = |channel: &str| {
            json!({
                "id": "0a1b", "collected": "2026-01-02T03:04:06Z",
                "host": {"name": "ws01", "os": "windows"},
                "agent": {"id": "a1", "version": "0.4.0"},
                "source": {"type": "windows_event_log", "name": "default"},
                "event": {"system": {"channel": channel, "event_id": 7036}},
                "_source": "default",
            })
        };
        let system = label("filebeat.system_system.default").map(str::to_owned);
        let ios = label(IOS).map(str::to_owned);
        let forwarded = label("filebeat.windows_forwarded.default").map(str::to_owned);
        let mut gap = record("System");
        gap["event"] = json!({"message": "events were lost", "gap": true, "channel": "System"});
        for (name, agentless, passes) in [
            ("passthrough", stage(Unmatched::Passthrough, "", &[]), true),
            ("fallback", stage(Unmatched::Fallback, IOS, &[IOS]), true),
            ("stop", stage(Unmatched::Stop, "", &[]), false),
        ] {
            let events = vec![
                Event::new(record("System")),
                receiver(IOS_LINE),
                Event::new(record("Vendor-App/Operational")),
                Event::new(gap.clone()),
            ];
            let (out, batch) = ran(&agentless, events);
            let mut labels = vec![system.clone(), ios.clone(), forwarded.clone()];
            labels.extend(passes.then(|| Some("default".to_owned())));
            assert_eq!(sources_of(&out), labels, "{name}");
            assert_eq!(out[2].get_str("winlog.event_id"), Some("7036"), "{name}");
            let counts = (batch.outcome.emitted, batch.outcome.errored);
            assert_eq!(counts, if passes { (4, 0) } else { (3, 1) }, "{name}");
            let seen: Vec<_> = batch.envelopes.unread.seen().collect();
            if passes {
                assert_eq!(out[3].as_value(), &gap, "{name}");
                assert_eq!(seen, [(Unread::NoSystem, 1)], "{name}");
            } else {
                assert_eq!(seen, [], "{name}");
            }
        }
    }

    /// A line hyperi-agent tailed is detected by its own text, as any shipper's is.
    #[test]
    fn a_line_hyperi_agent_tailed_goes_to_its_devices_source() {
        let agentless = stage(Unmatched::Stop, "", &[ASA, IOS]);
        let record = json!({
            "id": "0a1b", "collected": "2026-01-02T03:04:06Z", "_source": "default",
            "source": {"type": "file", "name": "fw"},
            "event": {"message": ASA_LINE, "path": "/var/log/fw.log"},
        });
        let (out, _) = ran(&agentless, vec![Event::new(record)]);
        assert_eq!(sources_of(&out), [label(ASA).map(str::to_owned)]);
        assert_eq!(out[0].get_str("event.code"), Some("302013"));
    }

    /// A Mac's two streams go to their own sources, whatever `candidates` holds.
    #[test]
    fn a_macos_record_is_routed_by_its_stream() {
        let agentless = stage(Unmatched::Stop, "", &[IOS]);
        let audit = json!({
            "time": "2026-01-02T03:04:05Z", "host": "mac01", "key": "example_key_1",
            "event": "exec", "Image": "/bin/ls", "schema_version": 1, "_source": "default",
        });
        let line = r#"{"time":"2026-01-02T03:04:05Z","host":"mac01","key":"syslog","pid":1}"#;
        let log = json!({
            "message": line, "_source": "syslog", "hostname": "mac01", "msgid": "syslog",
        });
        let (out, batch) = ran(&agentless, vec![Event::new(audit), Event::new(log)]);
        assert_eq!(batch.outcome.emitted, 2);
        let mut labels = sources_of(&out);
        labels.sort_unstable();
        let want = ["macos-audit", "macos-log"].map(|label| Some(label.to_owned()));
        assert_eq!(labels, want);
    }

    #[test]
    fn a_fetched_event_is_unmatched_and_untouched() {
        let agentless = stage(Unmatched::Passthrough, "", &[]);
        let fetched = Event::new(json!({
            "_source": "okta",
            "_source_fetcher": "okta.system",
            "message": ASA_LINE,
        }));
        let (out, batch) = ran(&agentless, vec![fetched]);
        assert_eq!(batch.outcome.emitted, 1);
        assert_eq!(out[0].get_str("_source"), Some("okta"));
        assert_eq!(out[0].get_str("_source_fetcher"), Some("okta.system"));
    }
}
