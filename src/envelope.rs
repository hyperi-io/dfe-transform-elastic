// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! How the vendor payload is wrapped on the way in.
//!
//! The transform pipeline is the same whichever way an event arrives. Only the
//! wrapper differs, and this module unwraps it, so the parsers are reused
//! across every transport that can carry the same vendor payload rather than
//! being tied to the one Elastic happens to ship.
//!
//! [`Envelope::Beats`] is the shape the transforms expect: the raw vendor
//! payload as a string in `message`. It covers Elastic Agent too, and anything
//! that passed a Beats document through unaltered.
//!
//! [`Envelope::Receiver`] is what dfe-receiver produces, on any of its
//! transports -- syslog, gelf, fluent, splunk-hec, otlp, grpc, prometheus,
//! netflow, sflow. The syslog arm puts a syslog-shaped line back in `message`,
//! because that is what the transforms grok. The rest pass their payload
//! through with their own field names moved onto the ECS paths those names
//! would otherwise shadow.
//!
//! [`Envelope::Fetcher`] is what dfe-fetcher produces: the provider's own JSON
//! at the top level with the fetcher's stamps beside it.
//!
//! Every source takes all three. A record with no line for its pipeline goes
//! where the pipeline reads it, which for a few sources isn't `message`, and a
//! document an agent built keeps its fields where they are.
//!
//! [`Envelope::HyperiAgent`] is a record hyperi-agent read off a host: a Windows event or an
//! audit line, put in the document the winlog or log input writes. Over syslog the record is the
//! message, as text or parsed by the receiver, which [`open`] takes out first.
//!
//! [`linux`] reads a host's audit records and Sysmon events out of any of these.
//!
//! [`Envelope::WindowsEvent`] is a Windows event as Fluent Bit, `NXLog` or OpenTelemetry sent it,
//! put in the document the winlog input writes.
//!
//! [`Envelope::EdgeIntegrationMacos`] is a record a Mac's own audit pipeline sent, laid out in
//! ECS. hyperi-agent can carry the same record, and it is laid out the same way.
//!
//! [`Envelope::Compliance`] is a compliance record of hyperi-agent or an edge integration, laid
//! out in ECS by [`compliance`].
//!
//! Which one it is comes from [`detect`], read off each event.
//! `source.envelope` in the config pins it instead, for the shapes that carry
//! no marker at all.

use std::borrow::Cow;

use dfe_runtime::{Event, syslog_pri};
use serde_json::{Map, Value, json};

use crate::detect::render_structured;
use crate::registry::Framing;

pub mod compliance;
mod event_xml;
mod fetcher;
pub mod hyperi_agent;
pub mod linux;
pub mod macos;
mod nxlog;
mod otlp;
mod windows;

pub use fetcher::{FETCHER_DROPPED_KEYS, FETCHER_KEPT_KEYS};
use hyperi_agent::{FORWARDED, Reader, Unread};

#[cfg(test)]
#[path = "../tests/support/receiver_syslog.rs"]
mod receiver;

/// The receiver's own field names, removed once they have been lifted.
///
/// `_source` is deliberately NOT here. It carries the receiver's variant id,
/// and dfe-loader routes a transformed row to its source's table by matching
/// that field, so stripping it put every row in the catch-all `dfe.main` with
/// nothing to attribute it by (hyperi-io/dfe-transform-elastic#67).
///
/// Public so a test asserts against THIS list rather than a copy of it. The
/// integration suite held a hand-written six of them, so `procid`, `msgid`,
/// `timestamp`, `structured_data`, `facility`, `severity`, `hostname` and
/// `appname` were checked by nothing outside this file.
pub const RECEIVER_KEYS: &[&str] = &[
    "_raw",
    // OTLP and Vector's gRPC tag with these instead of `_source`, so a record
    // from either reaches the loader with no field to route on.
    "_signal",
    "_vector_type",
    "facility",
    "severity",
    "hostname",
    "appname",
    "procid",
    "msgid",
    "timestamp",
    "structured_data",
];

/// The [`RECEIVER_KEYS`] the receiver adds as tags on every transport.
const TAG_KEYS: [&str; 3] = ["_raw", "_signal", "_vector_type"];

/// The fields a Cisco header adds, removed from a rebuilt syslog line alone
/// because another transport's payload may own either name.
const CISCO_KEYS: &[&str] = &["sequence", "timezone"];

/// What one dfe-receiver transport calls things, and what ECS calls them.
///
/// A transport with no entry keeps its payload and loses only `_raw`, which is
/// the conservative reading: the transform's grok gets what arrived rather than
/// a shape invented for it.
struct Transport {
    /// The value the converter writes into `_source`.
    name: &'static str,
    /// Copied onto the ECS path, then removed.
    ///
    /// The removal is not tidiness. `host` and `source` are bare STRINGS on
    /// these transports and ECS objects everywhere else, so leaving one in
    /// place shadows the whole `source.*` subtree and the pipeline's writes
    /// under it go nowhere.
    lift: &'static [(&'static str, &'static str)],
    /// Removed without being lifted: describes the delivery, not the event.
    drop: &'static [&'static str],
}

/// Epoch seconds rather than a string, so the lift has to convert.
const EPOCH_SECONDS: &str = "@timestamp:epoch_seconds";

/// Epoch milliseconds rather than a string. Prometheus remote-write is the only
/// transport that sends this resolution.
const EPOCH_MILLIS: &str = "@timestamp:epoch_millis";

/// What netflow and sflow share: one envelope head, written by the same
/// `write_envelope_head`, with the protocol name substituted.
///
/// The exporter is an observer in ECS's sense and the packet sequence is the
/// event's. `protocol`, `version`, `observation_domain`, `record_count` and
/// `flows` are the packet's own structure, and ECS has no home for them.
const FLOW_LIFT: &[(&str, &str)] = &[
    ("exporter_ip", "observer.ip"),
    ("packet_seq", "event.sequence"),
    ("t_collected", "event.created"),
];

/// Every transport whose own field names need moving out of ECS's way.
///
/// syslog is absent because it has an arm of its own -- it is the only one that
/// rebuilds a line rather than passing the payload through.
const TRANSPORTS: &[Transport] = &[
    Transport {
        name: "gelf",
        lift: &[
            ("host", "host.name"),
            ("level", "log.syslog.severity.code"),
            ("severity", "log.syslog.severity.name"),
        ],
        // `short_message` was copied into `message` by the converter.
        drop: &["version", "short_message", "timestamp"],
    },
    Transport {
        name: "fluent",
        lift: &[("timestamp", EPOCH_SECONDS)],
        drop: &[],
    },
    Transport {
        name: "splunk_hec",
        lift: &[
            ("host", "host.name"),
            ("source", "log.file.path"),
            ("sourcetype", "event.provider"),
            ("_time", EPOCH_SECONDS),
        ],
        drop: &["index"],
    },
    // OTLP's generic mode. `body` is the log line and the tracing pair is ECS's
    // own. `attributes`, `resource` and the scope pair stay put: they carry the
    // sender's data, and inventing a home for them would be a guess.
    Transport {
        name: "otlp",
        lift: &[
            ("body", "message"),
            ("severity_text", "log.level"),
            ("severity_number", "event.severity"),
            ("trace_id", "trace.id"),
            ("span_id", "span.id"),
            ("_timestamp", "@timestamp"),
            ("_observed_timestamp", "event.created"),
            // Lifted to their own names, so an empty one is dropped.
            ("scope_name", "scope_name"),
            ("scope_version", "scope_version"),
        ],
        drop: &[],
    },
    // Vector's gRPC transport tags metrics and traces with `_vector_type` and
    // adds nothing else. A log event is the sender's own map, untagged, and is
    // read as a bare payload instead -- so this arm only ever sees a metric or
    // a trace, whose stamp is the one field with an ECS home.
    Transport {
        name: "grpc",
        lift: &[("timestamp", "@timestamp")],
        drop: &[],
    },
    // Prometheus remote-write, native mode: the series labels arrive as
    // top-level fields, so `__name__` and the rest are the sender's own naming.
    // `job` and `instance` are the two with an exact ECS home.
    Transport {
        name: "prometheus",
        lift: &[
            ("job", "service.name"),
            ("instance", "service.address"),
            ("timestamp", EPOCH_MILLIS),
        ],
        drop: &[],
    },
    Transport {
        name: "netflow",
        lift: FLOW_LIFT,
        drop: &[],
    },
    Transport {
        name: "sflow",
        lift: FLOW_LIFT,
        drop: &[],
    },
];

/// The fetcher's marker, which only its records have.
const FETCHER_SOURCE: &str = "_source_fetcher";

/// The facility used when the receiver saw no PRI. 1 (user) is what a syslogd
/// assumes for an unprefixed line.
const DEFAULT_FACILITY: u8 = 1;

/// The severity used when the receiver saw no PRI.
const DEFAULT_SEVERITY: u8 = 5;

/// What the operator said about the envelope.
///
/// `auto` is the default: the family is read off each event, so a deployment
/// that changes producer needs no config change. Naming one
/// pins it, which is the way through for an envelope that carries no marker.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Default,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum EnvelopeSetting {
    /// Detect the family from each event.
    #[default]
    Auto,
    /// Beats, Elastic Agent, or anything passed through unaltered.
    #[serde(alias = "elastic")]
    Beats,
    /// dfe-receiver, on any of its transports.
    #[serde(alias = "syslog")]
    Receiver,
    /// dfe-fetcher.
    Fetcher,
}

impl EnvelopeSetting {
    /// The family the operator pinned, or `None` when they left it to detection.
    #[must_use]
    pub const fn pinned(self) -> Option<Envelope> {
        match self {
            Self::Auto => None,
            Self::Beats => Some(Envelope::Beats),
            Self::Receiver => Some(Envelope::Receiver),
            Self::Fetcher => Some(Envelope::Fetcher),
        }
    }
}

/// How the payload is wrapped on the way in.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    Default,
    serde::Serialize,
    serde::Deserialize,
    schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum Envelope {
    /// Beats or Elastic Agent: the raw vendor payload is a string in `message`.
    #[default]
    Beats,
    /// dfe-receiver JSON, from any of its transports. `_source` names which,
    /// and the unwrap for that transport lifts it to the Elastic-equivalent
    /// fields. Accepts `syslog` as a name for the era when that was the only
    /// one.
    #[serde(alias = "syslog")]
    Receiver,
    /// dfe-fetcher JSON: the provider's own payload at the top level, with the
    /// fetcher's delivery keys alongside it.
    Fetcher,
    /// hyperi-agent JSON: what it read off the host under `event`. Always
    /// detected, never pinned, because every record names itself.
    HyperiAgent,
    /// edge-integration-macos JSON: one record of its own, or the text of a
    /// syslog message. Always detected, never pinned.
    EdgeIntegrationMacos,
    /// A compliance record of hyperi-agent or an edge integration: the record itself, its
    /// syslog message or a Windows event that holds it. Always detected, never pinned.
    Compliance,
    /// A Windows event from Fluent Bit's `winevtlog` input or OpenTelemetry's
    /// `windows_event_log` receiver. Always detected, never pinned.
    WindowsEvent,
}

impl Envelope {
    /// The name config, `sources.yaml` and the docs give it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Beats => "beats",
            Self::Receiver => "receiver",
            Self::Fetcher => "fetcher",
            Self::HyperiAgent => "hyperi_agent",
            Self::EdgeIntegrationMacos => "edge_integration_macos",
            Self::WindowsEvent => "windows_event",
            Self::Compliance => "compliance",
        }
    }

    /// Rewrite `event` into the shape `framing` expects in `message`.
    ///
    /// `variant` names which of the producer's transports it came from, since
    /// they do not all agree on where the body goes. It is what detection
    /// returned, not `_source`: Splunk HEC writes no `_source` at all.
    ///
    /// [`Envelope::Beats`] is already the target shape and is a no-op.
    /// [`Delivery::apply`] alone knows the source, so here a fetched record goes
    /// to `message` and a receiver's JSON record stays at the top level.
    ///
    /// # Errors
    ///
    /// Returns [`crate::Error`] if a field cannot be set on the event, a macOS
    /// record sent as text is not JSON or a Windows event's XML was cut short.
    pub fn unwrap_into_beats(
        self,
        event: &mut Event,
        framing: Framing,
        variant: &str,
    ) -> crate::Result<()> {
        match self {
            Self::Beats => Ok(()),
            Self::Receiver => unwrap_receiver(event, framing, variant, None).map(drop),
            Self::Fetcher => fetcher::unwrap(event, "").map(drop),
            Self::HyperiAgent => hyperi_agent::unwrap(event),
            Self::EdgeIntegrationMacos => macos::unwrap(event),
            Self::WindowsEvent => windows::unwrap(event),
            Self::Compliance => compliance::unwrap(event),
        }
    }

    /// What wrote the wrapper, as `agent.type` where the payload names no
    /// agent of its own.
    ///
    /// Beats stamps the beat's own name here, so the DFE producers stamp
    /// theirs -- an operator reading `agent.type` learns what shipped the
    /// event either way.
    #[must_use]
    pub const fn producer(self) -> &'static str {
        match self {
            Self::Beats => "filebeat",
            Self::Receiver | Self::WindowsEvent => "dfe-receiver",
            Self::Fetcher => "dfe-fetcher",
            Self::HyperiAgent => "hyperi-agent",
            Self::Compliance => "hyperi-compliance",
            Self::EdgeIntegrationMacos => "edge-integration-macos",
        }
    }
}

/// What one event's wrapper turned out to be.
///
/// The family selects the unwrap. The variant names which of that producer's
/// shapes it is, and is carried so the logs and metrics can report it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Detected {
    /// The producer whose wrapper is around the payload.
    pub family: Envelope,
    /// Which of that producer's shapes. Borrowed for the Elastic variants,
    /// which are a closed set, and owned for the other two, whose variant is
    /// whatever string the producer wrote.
    pub variant: Cow<'static, str>,
}

/// Name the family from the marker keys, most specific first.
///
/// Top-level `contains_key` and nothing else -- no path walking, no parse, and
/// no allocation on the Elastic arms. Called once per EVENT through
/// [`Resolver::resolve`]: a scalo `WorkBatch` spans partitions, so one batch
/// can carry two producers' wrappers.
///
/// `_source_fetcher` is tested before `_source` because a fetched payload can
/// carry a field of that name itself.
#[must_use]
pub fn detect(event: &Event) -> Detected {
    identify(event, true).0
}

/// An event that names its own kind.
struct Named {
    family: Envelope,
    variant: Cow<'static, str>,
    /// The source that reads it, or why none does.
    found: Result<&'static Reader, Unread>,
}

/// What `keys` is, where it names its own kind. A compliance record is looked for only where
/// `reads_records` says to.
fn named(keys: &Map<String, Value>, reads_records: bool) -> Option<Named> {
    let of = |family| {
        move |(variant, found)| Named {
            family,
            variant,
            found,
        }
    };
    // Ahead of `_source`, which the receiver puts on a record too. Its `host` and
    // `source` would then read as Splunk HEC's.
    if let Some(claim) = hyperi_agent::claim(keys, reads_records) {
        return Some(of(Envelope::HyperiAgent)(claim));
    }
    if reads_records && let Some(claim) = compliance::claim(keys) {
        return Some(of(Envelope::Compliance)(claim));
    }
    if let Some(claim) = macos::claim(keys) {
        return Some(of(Envelope::EdgeIntegrationMacos)(claim));
    }
    let (input, channel) = windows::claim(keys)?;
    if reads_records && let Some(claim) = compliance::claim_shipped(keys, channel) {
        return Some(of(Envelope::Compliance)(claim));
    }
    let found = Ok(hyperi_agent::reader_of(channel));
    Some(of(Envelope::WindowsEvent)((Cow::Borrowed(input), found)))
}

/// [`detect`], and for an event that names its own kind the source that reads it.
fn identify(
    event: &Event,
    reads_records: bool,
) -> (Detected, Option<Result<&'static Reader, Unread>>) {
    let named = event
        .as_value()
        .as_object()
        .filter(|keys| !keys.contains_key(FETCHER_SOURCE))
        .and_then(|keys| named(keys, reads_records));
    match named {
        Some(Named {
            family,
            variant,
            found,
        }) => (Detected { family, variant }, Some(found)),
        None => (detect_wrapper(event), None),
    }
}

/// [`detect`] for an event that does not name its own kind.
fn detect_wrapper(event: &Event) -> Detected {
    let Some(keys) = event.as_value().as_object() else {
        return Detected {
            family: Envelope::Beats,
            variant: Cow::Borrowed(BARE),
        };
    };

    let owned = |family, key: &str| Detected {
        family,
        variant: keys
            .get(key)
            .and_then(Value::as_str)
            .map_or(Cow::Borrowed(UNNAMED), safe_variant),
    };

    if keys.contains_key(FETCHER_SOURCE) {
        return owned(Envelope::Fetcher, FETCHER_SOURCE);
    }
    if let Some(source) = keys.get("_source") {
        // A routing rule may have replaced the transport's name with a catalogue
        // label, so what the event carries says which transport it was.
        let named = source.as_str().is_some_and(is_transport_name);
        if let Some(transport) = infer_transport(keys).filter(|_| !named) {
            return Detected {
                family: Envelope::Receiver,
                variant: Cow::Borrowed(transport),
            };
        }
        return owned(Envelope::Receiver, "_source");
    }
    // OTLP's generic mode tags `_signal` and the Vector gRPC source tags
    // metrics and traces `_vector_type`. Neither writes `_source`.
    if keys.contains_key("_signal") {
        return Detected {
            family: Envelope::Receiver,
            variant: Cow::Borrowed("otlp"),
        };
    }
    if keys.contains_key("_vector_type") {
        return Detected {
            family: Envelope::Receiver,
            variant: Cow::Borrowed("grpc"),
        };
    }
    // An agent's line sent over OTLP has none of the receiver's marks left.
    if hyperi_agent::is_line(keys) {
        return Detected {
            family: Envelope::Receiver,
            variant: Cow::Borrowed("file"),
        };
    }
    // Splunk HEC writes no marker, so `sourcetype` stands in: the one key in
    // its metadata no other shape uses. A HEC event whose sender sent no
    // metadata is indistinguishable from a bare one and falls through.
    if keys.contains_key("sourcetype") {
        return Detected {
            family: Envelope::Receiver,
            variant: Cow::Borrowed("splunk_hec"),
        };
    }
    if keys.contains_key("data_stream") && keys.contains_key("elastic_agent") {
        return Detected {
            family: Envelope::Beats,
            variant: Cow::Borrowed("agent"),
        };
    }
    if keys.contains_key("fileset") {
        return Detected {
            family: Envelope::Beats,
            variant: Cow::Borrowed("module"),
        };
    }

    Detected {
        family: Envelope::Beats,
        variant: Cow::Borrowed(BARE),
    }
}

/// The Elastic variant with no wrapper at all: `message` and maybe `tags`.
///
/// The fallback rather than a detected shape, since it carries no marker.
pub const BARE: &str = "bare";

/// How a batch arrived, worked out once and applied to every event in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Delivery {
    /// The family to unwrap with.
    pub envelope: Envelope,
    /// Which of that producer's shapes, and what `input.type` becomes where
    /// the payload names none.
    pub variant: Cow<'static, str>,
    /// What a syslog delivery must leave in `message`.
    pub framing: Framing,
    /// `<package>.<data_stream>` for the configured source.
    pub dataset: &'static str,
}

impl Delivery {
    /// A Beats delivery, which needs no unwrap and no metadata put back.
    ///
    /// For callers with no source to hand -- offline tools and tests -- where
    /// the dataset would go unused anyway.
    #[must_use]
    pub const fn beats() -> Self {
        Self {
            envelope: Envelope::Beats,
            variant: Cow::Borrowed(BARE),
            framing: Framing::Body,
            dataset: "",
        }
    }

    /// Remove the wrapper, then put back the metadata Beats would have set
    /// where the payload does not carry it already.
    ///
    /// A Beats delivery already carries all of it, so only its Windows fields are settled.
    ///
    /// # Errors
    ///
    /// Returns [`crate::Error`] if a field cannot be set on the event.
    pub fn apply(&self, event: &mut Event) -> crate::Result<()> {
        self.unwrap_for_pipeline(event, None)?.stamp(event)
    }

    /// [`Delivery::apply`] without what it returns to be written once the
    /// pipeline has run. `taken` is what [`open`] returned of the event.
    pub(crate) fn unwrap_for_pipeline(
        &self,
        event: &mut Event,
        taken: Option<Value>,
    ) -> crate::Result<Late> {
        let lifted = taken.is_some();
        let shipped = taken.filter(|time| !time.is_null());
        settle_windows(event, self.dataset);
        if linux::reads(self.dataset) {
            linux::settle(event);
        }
        if self.envelope == Envelope::Beats {
            let waits = shipped.is_some() && OWN_TIME_DATASETS.contains(&self.dataset);
            let (read_at, now) = if waits {
                (shipped, None)
            } else {
                (None, shipped)
            };
            keep_read_time(event, now);
            // A bare line has no input of its own, and these pipelines parse a file's line.
            if FILE_INPUT_DATASETS.contains(&self.dataset) && !event.has_value("agent.type") {
                event.set_if_absent("input.type", json!("log"))?;
            }
            return Ok(Late {
                read_at,
                ..Late::default()
            });
        }

        // Read before the unwrap, which removes the delivery keys.
        let ingested = ingest_time(event);

        let mut header = Vec::new();
        let mut line = None;
        if self.envelope == Envelope::Fetcher {
            line = fetcher::unwrap(event, self.dataset)?;
        } else if self.envelope == Envelope::Receiver {
            // Snort's syslog alert is read behind the header it wrote, and its file line has none.
            let alert = self.dataset == "snort.log"
                && event
                    .get_str("message")
                    .is_some_and(|line| line.starts_with('['));
            let framing = if alert { Framing::Line } else { self.framing };
            // These pipelines write the header's fields themselves, or get them once run.
            let reads_line = matches!(framing, Framing::Body | Framing::Priority)
                && !linux::reads(self.dataset)
                || FILE_INPUT_DATASETS.contains(&self.dataset);
            let held = reads_line.then_some(&mut header);
            let transported = unwrap_receiver(event, framing, &self.variant, held)?;
            // The Forward tag is dfe-receiver's unless `_tag` holds it, and juniper's pipeline reads `tag`.
            if (lifted || self.variant == "fluent")
                && !event.has_value("_tag")
                && let Some(tag) = event.remove("tag")
            {
                header.push(("tag", tag));
            }
            // These wait, because pipelines write both themselves.
            let agents = event
                .as_value()
                .as_object()
                .is_some_and(hyperi_agent::is_line);
            let mut waits = Held::new();
            if agents || self.variant == "otlp" {
                waits.extend(
                    event
                        .remove("event.created")
                        .map(|time| ("event.created", time)),
                );
            }
            if agents {
                waits.extend(event.remove("event.id").map(|id| ("event.id", id)));
            }
            if !waits.is_empty() {
                header.append(&mut waits);
                let held = event.get("event").and_then(Value::as_object);
                if held.is_some_and(serde_json::Map::is_empty) {
                    event.remove("event");
                }
            }
            line = fetcher::place_sent(event, self.dataset, lifted || transported)?;
        } else {
            self.envelope
                .unwrap_into_beats(event, self.framing, &self.variant)?;
        }

        // A Windows event of the integration is a record to its own source alone.
        if compliance::reads(self.dataset)
            && let Some(document) = event.as_value_mut().as_object_mut()
        {
            compliance::lay_out_winlog(document);
        }

        // A Beats or Agent document the receiver forwards keeps its own agent,
        // input, namespace and data stream type, as Elasticsearch keeps them.
        // The dataset names the pipeline that runs here, so it is ours.
        // This build's version only ever describes our own agent, never a
        // shipper's type.
        let carried = event.has_value("agent.type");
        if !carried {
            event.set_resolved("agent.type", json!(self.envelope.producer()))?;
            event.set_if_absent("agent.version", json!(env!("CARGO_PKG_VERSION")))?;
        }
        if FILE_INPUT_DATASETS.contains(&self.dataset) {
            event.set_if_absent("input.type", json!("log"))?;
        }
        event.set_if_absent("input.type", json!(self.variant.as_ref()))?;
        if carried {
            event.set_if_absent("data_stream.type", json!("logs"))?;
        } else {
            event.set_resolved("data_stream.type", json!("logs"))?;
        }
        event.set_resolved("data_stream.dataset", json!(self.dataset))?;
        event.set_if_absent("data_stream.namespace", json!("default"))?;
        let waits = OWN_TIME_DATASETS.contains(&self.dataset);
        let read_at = shipped.or_else(|| ingested.clone());
        if let Some(read_at) = read_at.as_ref().filter(|_| !waits) {
            // An agent stamps the time it read a record, which pipelines copy.
            event.set_if_absent("@timestamp", read_at.clone())?;
        }
        Ok(Late {
            read_at: read_at.filter(|_| waits),
            ingested,
            header,
            line,
        })
    }
}

/// What a delivery writes once the pipeline has run, so that the pipeline
/// reads what it reads from an agent.
#[derive(Debug, Default)]
pub(crate) struct Late {
    /// When the record was taken in, which Elasticsearch stamps last too.
    ingested: Option<Value>,
    /// The `@timestamp` a pipeline of [`OWN_TIME_DATASETS`] is left to write first.
    read_at: Option<Value>,
    /// What a syslog header held.
    header: Held,
    /// The line, where the delivery moved it out of `message` for its pipeline.
    pub(crate) line: Option<String>,
}

/// Fields written once the pipeline has run, each under its ECS name.
type Held = Vec<(&'static str, Value)>;

impl Late {
    /// Write each field, keeping what the pipeline wrote from its own reading
    /// of a header.
    pub(crate) fn stamp(self, event: &mut Event) -> crate::Result<()> {
        if let Some(read_at) = self.read_at {
            event.set_if_absent("@timestamp", read_at)?;
        }
        if let Some(ingested) = self.ingested
            && event.get("event").is_none_or(Value::is_object)
        {
            event.set_resolved("event.ingested", ingested)?;
        }
        for (field, value) in self.header {
            // Some records hold the whole path as one key.
            if event.as_value().get(field).is_some() {
                continue;
            }
            // Fails only where the pipeline put a scalar on the way, which stays.
            let _ = event.set_if_absent(field, value);
        }
        Ok(())
    }
}

/// The datasets whose pipeline takes the record's own time only where
/// `@timestamp` is empty, so a read time written first would hide it.
const OWN_TIME_DATASETS: &[&str] = &[
    "aws.lambda_logs",
    "aws_securityhub.finding",
    "beyondtrust_epm.event",
    "contrast_security.attack_event",
    "contrast_security.incident",
    "contrast_security.issue",
    "digital_guardian.arc",
    "doppler.activity",
    "kolide.request",
    "workday.sign_on",
];

/// The datasets whose pipeline parses a line only where `input.type` names a
/// file or the journal.
const FILE_INPUT_DATASETS: &[&str] = &["system.auth", "system.syslog"];

/// Settle what Winlogbeat and the winlog input leave different between versions and collectors.
///
/// Winlogbeat 7 sends the event id as a number, and the pipelines compare it with text. An event
/// a collector took from another host is named for the collector, which `winlog.computer_name`
/// puts right on the sources that read every host's. Any other takes it only for want of a name.
fn settle_windows(event: &mut Event, dataset: &str) {
    let Some(document) = event.as_value_mut().as_object_mut() else {
        return;
    };
    let Some(winlog) = document.get_mut("winlog").and_then(Value::as_object_mut) else {
        return;
    };
    if let Some(id) = winlog.get_mut("event_id")
        && id.is_number()
    {
        *id = Value::String(id.to_string());
    }
    hyperi_agent::settle_time(winlog);
    let computer = winlog.get("computer_name").and_then(Value::as_str);
    let computer = computer.filter(|name| !name.is_empty()).map(str::to_owned);
    let named = document.get("host").and_then(|host| host.get("name"));
    let collects = dataset == FORWARDED || linux::reads(dataset);
    if let Some(computer) = computer.filter(|_| collects || named.is_none_or(Value::is_null)) {
        hyperi_agent::put_origin(document, &computer);
    }
}

/// The Microsoft Graph audit logs dfe-fetcher pulls, by the dataset of the
/// Elastic pipeline that reads them.
const GRAPH_AUDIT_DATASETS: &[&str] =
    &["azure.auditlogs", "azure.signinlogs", "azure.provisioning"];

/// The nested objects of a Graph provisioning record that the Event Hub form
/// spells with a capital: `id` is `Id` and `displayName` is `Name` there.
const PROVISIONING_OBJECTS: &[&str] = &[
    "servicePrincipal",
    "sourceSystem",
    "targetSystem",
    "initiatedBy",
    "sourceIdentity",
    "targetIdentity",
];

/// Wrap a Microsoft Graph audit record as the Azure Monitor diagnostic-log
/// record the `azure` pipelines were written for.
///
/// Elastic reads these streams from an Event Hub, where each record is a
/// diagnostic-log envelope (`time`, `category`, `operationName`, ...) around
/// the Graph resource under `properties`. dfe-fetcher delivers the Graph
/// resource itself, whose own `category` is a resource category such as
/// `UserManagement`, so the audit-logs pipeline, which keeps only
/// `category: AuditLogs`, drops every record. The envelope fields are derived
/// from the record.
///
/// A record that already has `time`, `properties` or `message` is in the Event
/// Hub form and is left alone.
fn dress_graph_record(dataset: &str, record: &mut Map<String, Value>) {
    if !GRAPH_AUDIT_DATASETS.contains(&dataset)
        || ["time", "properties", "message"]
            .iter()
            .any(|key| record.contains_key(*key))
    {
        return;
    }

    let (category, time_field, operation, address): (_, _, _, &[&str]) = match dataset {
        "azure.auditlogs" => (
            "AuditLogs",
            "activityDateTime",
            record.get("activityDisplayName").cloned(),
            &["initiatedBy", "user", "ipAddress"],
        ),
        "azure.signinlogs" => (
            "SignInLogs",
            "createdDateTime",
            Some(json!("Sign-in activity")),
            &["ipAddress"],
        ),
        _ => (
            "ProvisioningLogs",
            "activityDateTime",
            Some(json!("Provisioning activity")),
            &[],
        ),
    };
    if dataset == "azure.provisioning" {
        capitalise_provisioning_keys(record);
    }

    // dfe-fetcher copies the event time to `timestamp` for the common header.
    // It is a delivery key here, so it must not reach the Graph resource.
    if record.get("timestamp").is_some() && record.get("timestamp") == record.get(time_field) {
        record.remove("timestamp");
    }

    let mut dressed = Map::new();
    if let Some(time) = record.get(time_field) {
        dressed.insert("time".to_owned(), time.clone());
    }
    dressed.insert("category".to_owned(), json!(category));
    if let Some(operation) = operation.filter(Value::is_string) {
        dressed.insert("operationName".to_owned(), operation);
    }
    // A provisioning record is correlated by its change, and carries the
    // outcome, duration and tenant the Event Hub envelope repeats.
    let correlation = if dataset == "azure.provisioning" {
        "changeId"
    } else {
        "correlationId"
    };
    if let Some(correlation) = record.get(correlation) {
        dressed.insert("correlationId".to_owned(), correlation.clone());
    }
    if dataset == "azure.provisioning" {
        let copies = [
            ("tenantId", record.get("tenantId")),
            ("durationMs", record.get("durationInMilliseconds")),
            (
                "resultType",
                nested(record, &["provisioningStatusInfo", "status"])
                    .filter(|status| status.is_string()),
            ),
        ];
        for (key, value) in copies {
            if let Some(value) = value {
                dressed.insert(key.to_owned(), value.clone());
            }
        }
    }
    let caller = nested(record, address).filter(|ip| ip.as_str().is_some_and(|ip| !ip.is_empty()));
    if let Some(caller) = caller {
        dressed.insert("callerIpAddress".to_owned(), caller.clone());
    }
    dressed.insert(
        "properties".to_owned(),
        Value::Object(std::mem::take(record)),
    );
    *record = dressed;
}

/// The value at `path` below `record`, if every step is an object.
fn nested<'a>(record: &'a Map<String, Value>, path: &[&str]) -> Option<&'a Value> {
    let (first, rest) = path.split_first()?;
    rest.iter()
        .try_fold(record.get(*first)?, |node, key| node.get(*key))
}

/// Spell the nested objects of a Graph provisioning record the way the Event
/// Hub form does, which is what the pipeline renames from: `id` becomes `Id`,
/// `displayName` becomes `Name`, and the initiator's `initiatingType` or
/// `initiatorType` becomes `Type`. A key the record already spells that way is
/// kept.
fn capitalise_provisioning_keys(record: &mut Map<String, Value>) {
    for object in PROVISIONING_OBJECTS {
        let Some(Value::Object(inner)) = record.get_mut(*object) else {
            continue;
        };
        for (graph, hub) in [
            ("id", "Id"),
            ("displayName", "Name"),
            ("initiatingType", "Type"),
            ("initiatorType", "Type"),
        ] {
            if inner.contains_key(hub) {
                continue;
            }
            if let Some(value) = inner.remove(graph) {
                inner.insert(hub.to_owned(), value);
            }
        }
    }
}

/// When the producer says it took delivery, if it says at all.
///
/// dfe-fetcher stamps `_timestamp_received` in epoch milliseconds and the flow
/// transports stamp `t_collected` in RFC 3339. Nothing else records one, and
/// this service's own clock is no substitute: it would read as the receive time
/// while actually being the time the batch was transformed, which for a replay
/// is a different day.
fn ingest_time(event: &Event) -> Option<Value> {
    if let Some(collected) = event.get_str("t_collected") {
        return Some(json!(collected));
    }
    let millis = event.get("_timestamp_received")?.as_i64()?;
    let stamped = chrono::DateTime::from_timestamp_millis(millis)?;
    Some(json!(
        stamped.to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
    ))
}

/// Which envelope an event will be unwrapped with, and what was odd about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolution {
    /// How to unwrap, and what to stamp back on.
    pub delivery: Delivery,
    /// What the event looked like, when there was one.
    pub detected: Option<Detected>,
    /// The operator pinned a family the events do not look like.
    pub contradicted: bool,
    /// Why this source's transform must not run on the event, an endpoint's
    /// record it does not read.
    pub unread: Option<Unread>,
}

/// Open a record that arrived as a row of `otel_logs` or as the text of a syslog message, before
/// anything reads what it is.
///
/// Returns the shipper's read time, or null, where a text `log` became the line.
///
/// # Errors
///
/// Where the text was cut short.
pub fn open(event: &mut Event) -> crate::Result<Option<Value>> {
    otlp::open(event);
    hyperi_agent::open(event)?;
    Ok(lift_log_line(event))
}

/// `event` as it came, where [`open`] can change one that holds a compliance record or came to the
/// source of them, `dataset`. One that nothing reads goes out untouched.
pub(crate) fn kept(event: &Event, dataset: Option<&str>) -> Option<Value> {
    let keys = event.as_value().as_object()?;
    let any = dataset.is_some_and(compliance::reads);
    if !hyperi_agent::may_hold_record(keys, any) {
        return None;
    }
    let mut came = keys.clone();
    // Dropped by `open` too.
    came.shift_remove("_read_at");
    Some(Value::Object(came))
}

/// Leave an unread `event` as it goes out: as it `came`, or opened with the read time `taken` of it.
pub(crate) fn pass_on(
    event: &mut Event,
    came: Option<Value>,
    taken: Option<Value>,
    dataset: Option<&str>,
) {
    let any = dataset.is_some_and(compliance::reads);
    match came.filter(|_| any || hyperi_agent::holds_record(event)) {
        Some(came) => *event = Event::new(came),
        None => keep_read_time(event, taken),
    }
}

/// Give an event the read time its shipper sent, unless it holds a time.
pub(crate) fn keep_read_time(event: &mut Event, read_at: Option<Value>) {
    if let Some(time) = read_at.filter(|time| !time.is_null()) {
        // Fails only on an event that is no object, which does not go out.
        let _ = event.set_if_absent("@timestamp", time);
    }
}

/// Take a text `log` as the line where there is no `message`, which is where Fluent Bit's tail
/// input, Fluentd and Docker's `json-file` driver put it.
fn lift_log_line(event: &mut Event) -> Option<Value> {
    let record = event.as_value_mut().as_object_mut()?;
    // `_read_at` is DFE's name, so a sender's copy goes no further.
    record.shift_remove("_read_at");
    if !record.get("log").is_some_and(Value::is_string)
        || record.get("message").is_some_and(|line| {
            !line.is_null() && line.as_str().is_none_or(|line| !line.trim().is_empty())
        })
        || record.contains_key(FETCHER_SOURCE)
        || record.contains_key("agent.type")
        || record.get("agent").and_then(|a| a.get("type")).is_some()
    {
        return None;
    }
    let Some(Value::String(mut line)) = record.shift_remove("log") else {
        return None;
    };
    // Docker's driver keeps the newline that ended a line, where a multi-line message keeps its own.
    if line.find('\n') == line.len().checked_sub(1) {
        line.truncate(line.trim_end_matches(['\n', '\r']).len());
    }
    record.insert("message".into(), Value::String(line));
    // Fluent Bit's HTTP output names its read time `date`, and Forward's arrives as `timestamp`.
    let mut read = record
        .shift_remove("date")
        .or_else(|| record.shift_remove("@timestamp"));
    if read.is_none() && record.get("timestamp").is_some_and(Value::is_number) {
        read = record.shift_remove("timestamp");
    }
    Some(read.and_then(read_time).unwrap_or(Value::Null))
}

/// The time a shipper read a record, as text, from its own text or its count since the epoch.
fn read_time(time: Value) -> Option<Value> {
    if time.is_string() {
        return Some(time);
    }
    // Past this a count is milliseconds, not seconds.
    let is_millis = time.as_f64() > Some(1e11);
    epoch_stamp(&time, if is_millis { 1.0 } else { 1000.0 })
}

/// The source that reads `event`, for one that names its own kind: a record from hyperi-agent or
/// edge-integration-macos, or a Windows event another shipper sent. `None` for any other event.
#[must_use]
pub fn reader(event: &Event) -> Option<Result<&'static Reader, Unread>> {
    let keys = event.as_value().as_object()?;
    if keys.contains_key(FETCHER_SOURCE) {
        return None;
    }
    named(keys, true).map(|named| named.found)
}

/// Every source [`reader`] can name.
pub fn readers() -> impl Iterator<Item = &'static Reader> {
    hyperi_agent::readers()
        .chain(macos::READERS)
        .chain([&compliance::READER])
}

/// The catalogue label of the source of `dataset`, where every record it reads is a host's own and
/// has to name it.
pub(crate) fn endpoint(dataset: &str) -> Option<&'static str> {
    let reader = readers().find(|reader| reader.dataset == dataset)?;
    crate::detect::label(reader.source)
}

/// The data stream `event`, which `found` reads, belongs to when the source of `dataset` takes it.
///
/// # Errors
///
/// Why that source does not read it.
fn stream_of(
    event: &Event,
    found: Result<&'static Reader, Unread>,
    dataset: &'static str,
) -> Result<&'static str, Unread> {
    match found {
        Err(reason) => Err(reason),
        // Either macOS source reads both of a Mac's streams.
        Ok(reader) if macos::reads(dataset) && macos::reads(reader.dataset) => Ok(reader.dataset),
        Ok(reader) if linux::reads(dataset) && *reader == hyperi_agent::AUDITD => Ok(dataset),
        Ok(reader)
            if reader.dataset != dataset && (dataset != FORWARDED || reader.channel.is_none()) =>
        {
            // The channel's own source has no other reason to refuse one.
            let is_ours = compliance::reads(dataset) && compliance::is_windows_event(event);
            Err(if is_ours {
                Unread::UnknownType
            } else {
                Unread::OtherSource
            })
        }
        Ok(_) => Ok(dataset),
    }
}

/// Decide how an event arrived.
///
/// A pinned setting wins over what the events look like, because the whole
/// point of pinning is to name a shape detection cannot see. A contradiction is
/// reported rather than fatal: one odd event must not take the pod down, and
/// the counters make it visible. A record that names its own kind is read as
/// that kind under `receiver`, because the receiver delivers those too.
#[must_use]
pub fn resolve(
    setting: EnvelopeSetting,
    first: Option<&Event>,
    framing: Framing,
    dataset: &'static str,
) -> Resolution {
    // A Windows source takes the integration's channel as it takes any other.
    let identified = first.map(|event| identify(event, dataset != FORWARDED));
    let (detected, found) = identified.unzip();
    let found = found.flatten();
    let variant = detected
        .as_ref()
        .map_or(Cow::Borrowed(BARE), |d| d.variant.clone());

    let mut unread = None;
    let mut stream = dataset;
    let family = detected.as_ref().map_or(Envelope::Beats, |d| d.family);
    // The receiver delivers these too, and each says what it is.
    let pinned = setting
        .pinned()
        .filter(|pinned| found.is_none() || *pinned != Envelope::Receiver);
    let is_named = found.is_some() && pinned.is_none();
    let (envelope, contradicted) = if let Some(pinned) = pinned {
        (pinned, detected.is_some() && family != pinned)
    } else {
        if let (Some(found), Some(event)) = (found, first) {
            match stream_of(event, found, dataset) {
                Ok(own) => stream = own,
                Err(reason) => unread = Some(reason),
            }
        }
        (family, false)
    };
    if !is_named
        && (linux::reads(dataset)
            && pinned.is_none()
            // A fetched line is found once the delivery has unwrapped it.
            && envelope != Envelope::Fetcher
            && !first.is_some_and(linux::is_record)
            // Every record its source reads names itself.
            || compliance::reads(dataset) && first.is_some())
    {
        unread = Some(Unread::UnknownType);
    }

    Resolution {
        delivery: Delivery {
            envelope,
            variant,
            framing,
            dataset: stream,
        },
        detected,
        contradicted,
        unread,
    }
}

/// The variant of a producer that tagged its family but wrote a non-string
/// where its own name should be.
const UNNAMED: &str = "unnamed";

/// The longest a producer-supplied variant name may be.
///
/// Every transport name dfe-receiver and dfe-fetcher use is under a dozen
/// characters, so this is a ceiling rather than a limit anything real reaches.
const VARIANT_MAX: usize = 64;

/// A producer's own name for its transport, trimmed to something safe to log
/// and to stamp into `input.type`.
///
/// The value comes off the wire in `_source` or `_source_fetcher` with no
/// length and no character restriction, and it reaches a log line and an output
/// field unaltered. Non-graphic bytes are dropped rather than escaped, because
/// a transport name is ASCII. A value left with nothing after that is reported
/// as [`UNNAMED`], the same as a non-string.
fn safe_variant(raw: &str) -> Cow<'static, str> {
    let trimmed: String = raw
        .chars()
        .filter(char::is_ascii_graphic)
        .take(VARIANT_MAX)
        .collect();
    if trimmed.is_empty() {
        Cow::Borrowed(UNNAMED)
    } else {
        Cow::Owned(trimmed)
    }
}

/// Decides each event's envelope, with the source's framing and dataset fixed.
///
/// Detection is per EVENT rather than per batch. A scalo `WorkBatch` spans
/// partitions -- a `Record` carries no partition -- so a topic fed by two
/// producers has both wrappers in the same batch, and reading only the first
/// event unwrapped every one of them as whatever that first event looked like.
/// The cost is the handful of top-level `contains_key` calls in [`detect`],
/// against an unwrap measured at 2,740 ns an event.
#[derive(Debug, Clone, Copy)]
pub struct Resolver {
    setting: EnvelopeSetting,
    framing: Framing,
    pub(crate) dataset: &'static str,
}

impl Resolver {
    /// A resolver for one configured source.
    #[must_use]
    pub const fn new(setting: EnvelopeSetting, framing: Framing, dataset: &'static str) -> Self {
        Self {
            setting,
            framing,
            dataset,
        }
    }

    /// How this event arrived, and what was odd about it.
    #[must_use]
    pub fn resolve(&self, event: &Event) -> Resolution {
        resolve(self.setting, Some(event), self.framing, self.dataset)
    }
}

/// Dispatch on the transport the receiver took it from.
///
/// `variant` is what detection returned, which is `_source` for the six
/// transports that write one and the marker key for the ones that do not.
/// syslog is the only transport that rebuilds a line. The rest pass their
/// payload through with their own names moved out of ECS's way.
///
/// `_source` itself is READ here and left on the event -- see [`RECEIVER_KEYS`]
/// for why it is the one receiver key that survives.
///
/// `true` says a syslog header's fields were lifted onto the event.
fn unwrap_receiver(
    event: &mut Event,
    framing: Framing,
    variant: &str,
    held: Option<&mut Held>,
) -> crate::Result<bool> {
    let transport = variant_or_source(event, variant);
    // A header on a line hyperi-agent tailed is the line's own, whatever brought it here.
    let is_line = || {
        event
            .as_value()
            .as_object()
            .is_some_and(hyperi_agent::is_line)
    };
    if transport == "syslog" && !is_line() {
        unwrap_syslog(event, framing, held)?;
        return Ok(true);
    }

    // A transport the receiver marked, not one its field names suggest.
    let marked = event.has("_signal") || event.get_str("_source").is_some_and(is_transport_name);
    // A transport with no spec adds only its tags, so every other field is the sender's.
    let mut added: &[&str] = &TAG_KEYS;
    if let Some(spec) = TRANSPORTS.iter().find(|t| t.name == transport) {
        apply_transport(event, spec)?;
        added = RECEIVER_KEYS;
    }
    for key in added {
        // A record with no line keeps a `_raw` of its own, as Splunk's do.
        if *key == "_raw" && !event.has_value("message") {
            continue;
        }
        event.remove(key);
    }
    Ok(marked)
}

/// The transport's name, from the producer first and detection second.
///
/// `_source` is what the converter wrote and settles it for the six transports
/// that write one, unless a routing rule relabelled it, in which case the
/// event's own fields do. The detected variant covers the transports that write
/// none, chiefly Splunk HEC. With neither, syslog is the only transport a bare
/// payload can still be.
fn variant_or_source<'a>(event: &'a Event, variant: &'a str) -> &'a str {
    if let Some(source) = event.get_str("_source") {
        if is_transport_name(source) {
            return source;
        }
        let inferred = event.as_value().as_object().and_then(infer_transport);
        return inferred.unwrap_or(source);
    }
    if TRANSPORTS.iter().any(|t| t.name == variant) {
        return variant;
    }
    "syslog"
}

/// Whether `name` is a transport this module unwraps.
fn is_transport_name(name: &str) -> bool {
    name == "syslog" || TRANSPORTS.iter().any(|t| t.name == name)
}

/// The fields dfe-receiver's syslog converter writes, each only when the line
/// carried it. `severity` and `timestamp` are left out because gelf writes them
/// too.
const SYSLOG_FIELDS: &[&str] = &[
    "hostname",
    "appname",
    "procid",
    "msgid",
    "structured_data",
    "facility",
];

/// Which transport an event came from when `_source` no longer says.
///
/// dfe-receiver writes `_source` with the transport's name, and a routing rule
/// then overwrites it with the catalogue label (`cisco-asa`). Syslog is the
/// transport with syslog header fields. Any other is the [`TRANSPORTS`] entry
/// with the most of its own source fields present, at least two, so one shared
/// name such as `timestamp` never decides it alone. Entries with the same
/// fields (netflow and sflow) unwrap identically, so the first of them will do.
/// Each writes a scalar, and syslog, gelf and Splunk HEC a line in `message`.
fn infer_transport(keys: &serde_json::Map<String, Value>) -> Option<&'static str> {
    // An agent's document can name a host and a time without being a transport's.
    let line = keys.get("message").is_some_and(Value::is_string);
    let split = |field: &&str| *field != "hostname" && keys.contains_key(*field);
    let agent = keys.get("agent").and_then(|agent| agent.get("type"));
    // A header field other than the host name is the receiver's split, whoever sent the line.
    if (agent.is_some() || keys.contains_key("agent.type"))
        && !(line && SYSLOG_FIELDS.iter().any(split))
    {
        return None;
    }
    if line && SYSLOG_FIELDS.iter().any(|f| keys.contains_key(*f)) {
        return Some("syslog");
    }
    let mut best: Option<(&'static str, usize)> = None;
    for transport in TRANSPORTS {
        if !line && matches!(transport.name, "gelf" | "splunk_hec") {
            continue;
        }
        // App records often hold a trace id, a `job` or an `instance` of their own, but the
        // receiver marks an OTLP record and names every remote-write series.
        let marked = match transport.name {
            "otlp" => {
                // A record with a line of its own needs the receiver's mark, not a `body` alone.
                keys.contains_key("_signal")
                    || !line && keys.get("body").is_some_and(Value::is_string)
            }
            "prometheus" => keys.contains_key("__name__"),
            _ => true,
        };
        if !marked {
            continue;
        }
        let present = transport
            .lift
            .iter()
            .filter(|(from, _)| keys.get(*from).is_some_and(|held| !held.is_object()))
            .count();
        if present >= 2 && best.is_none_or(|(_, n)| present > n) {
            best = Some((transport.name, present));
        }
    }
    best.map(|(name, _)| name)
}

/// Move a transport's own field names onto their ECS homes.
///
/// Lifted before dropped, and the source key is removed as it is lifted: a bare
/// `host` string left in place makes `host.name` unwritable, since ECS wants an
/// object where the transport put a scalar.
fn apply_transport(event: &mut Event, spec: &Transport) -> crate::Result<()> {
    for (from, to) in spec.lift {
        let Some(value) = event.remove(from) else {
            continue;
        };
        // A line that opens at the epoch is still a line.
        let line = *to == "message" && value.as_str().is_some_and(|text| !text.is_empty());
        // OTLP numbers a severity nobody set 0.
        if !line && is_unset(&value) || (*from == "severity_number" && value.as_i64() == Some(0)) {
            continue;
        }
        // `set_resolved` throughout: a transport's payload can spell an ECS
        // target as one dotted key of its own, and splitting the path leaves
        // that key holding the value the pipeline then fails to find.
        match *to {
            EPOCH_SECONDS => {
                if let Some(stamped) = epoch_stamp(&value, 1000.0) {
                    event.set_resolved("@timestamp", stamped)?;
                }
            }
            EPOCH_MILLIS => {
                if let Some(stamped) = epoch_stamp(&value, 1.0) {
                    event.set_resolved("@timestamp", stamped)?;
                }
            }
            // The pipelines read text.
            "message" if value.is_object() || value.is_array() => {
                event.set_resolved("message", value.to_string())?;
            }
            path => event.set_resolved(path, value)?,
        }
    }
    for key in spec.drop {
        event.remove(key);
    }
    Ok(())
}

/// Whether a transport wrote this to mean "I did not have one".
///
/// OTLP fills `trace_id`, `span_id` and `_observed_timestamp` in every log,
/// with an empty string or the Unix epoch where it had no value, and lifting
/// those writes an ECS field that says something false.
///
/// The trade is deliberate: a sender that genuinely means midnight on
/// 1970-01-01 loses that stamp. Nothing this service ingests does -- the epoch
/// is what a zeroed `Timestamp` renders as -- and treating it as real puts
/// every OTLP log's `event.created` fifty-six years in the past.
fn is_unset(value: &Value) -> bool {
    match value {
        Value::Null => true,
        Value::String(s) => s.is_empty() || s.starts_with("1970-01-01T00:00:00"),
        _ => false,
    }
}

/// An epoch stamp, whole or fractional, as the RFC 3339 string ECS wants.
///
/// `per_milli` is what one unit of the incoming number is worth in
/// milliseconds: 1000 for seconds, 1 for milliseconds.
fn epoch_stamp(value: &Value, per_milli: f64) -> Option<Value> {
    let count = value.as_f64()?;
    #[allow(clippy::cast_possible_truncation)]
    let millis = (count * per_milli) as i64;
    let stamped = chrono::DateTime::from_timestamp_millis(millis)?;
    Some(json!(
        stamped.to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
    ))
}

/// Leave `message` holding what the pipeline groks, and lift the parsed header
/// onto ECS `log.syslog.*` either way.
///
/// [`Framing::Body`] wants the body alone, because a prefixed header would
/// corrupt the first field of a CSV or key-value pipeline. It comes from the
/// receiver's parsed fields with a wrong tag split repaired (`repaired_body`).
/// `_raw`, which is opt-in, is read only when those fields hold no message at
/// all. [`Framing::Priority`] is the same, but puts the `<PRI>` back on a line
/// the receiver split no header off. Every other framing prefers `_raw` when
/// present, because a rebuilt line has only what the parse kept, and otherwise
/// rebuilds from the same repaired fields, restoring an unsplit line whole.
fn unwrap_syslog(
    event: &mut Event,
    framing: Framing,
    held: Option<&mut Held>,
) -> crate::Result<()> {
    let message = match framing {
        Framing::Body | Framing::Priority
            if event.get_str("message").is_some_and(|m| !m.is_empty()) =>
        {
            (framing == Framing::Priority)
                .then(|| unsplit_line(event))
                .flatten()
                .or_else(|| repaired_body(event))
        }
        // A `_raw` with no header to take off, or with nothing behind one, is the line.
        Framing::Body | Framing::Priority => repaired_body(event)
            .filter(|body| !body.is_empty())
            .or_else(|| {
                raw_line(event).map(|raw| {
                    let body = strip_syslog_header(&raw).filter(|body| !body.is_empty());
                    body.map(str::to_owned).unwrap_or(raw)
                })
            }),
        Framing::Line | Framing::Rfc5424 | Framing::Mixed | Framing::Bsd5424 => {
            Some(raw_line(event).unwrap_or_else(|| reconstruct(event, framing)))
        }
    };

    lift_to_ecs(event, held)?;

    // A line holds Cisco's keys in its header, and a body has nowhere for them.
    let line_framed = !matches!(framing, Framing::Body | Framing::Priority);
    // One pass, as removing key by key hashes each and shifts the fields after it.
    if let Some(fields) = event.as_value_mut().as_object_mut() {
        fields.retain(|key, _| {
            let key = key.as_str();
            !(RECEIVER_KEYS.contains(&key) || line_framed && CISCO_KEYS.contains(&key))
        });
    }

    if let Some(line) = message {
        event.set("message", json!(line))?;
    }
    Ok(())
}

/// The original line, when the receiver kept one.
///
/// Preferred over reconstruction: a device's exact spelling is not always
/// recoverable from the parsed fields.
fn raw_line(event: &Event) -> Option<String> {
    let raw = event.get_str("_raw")?;
    (!raw.trim().is_empty()).then(|| raw.to_string())
}

/// Whether `app` can be a real RFC 3164 tag: at most 32 of letters, digits and
/// `._-/`, with a letter in it, and optionally a `[pid]` after them.
/// `1,2015/01/05` is a CSV field, and a bare `1` a version number, neither of
/// them a tag.
fn is_tag(app: &str) -> bool {
    let name = match app.strip_suffix(']').and_then(|rest| rest.split_once('[')) {
        Some((name, pid)) if !pid.is_empty() && !pid.contains(['[', ']']) => name,
        _ => app,
    };
    name.len() <= 32
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-' | b'/'))
        && name.bytes().any(|b| b.is_ascii_alphabetic())
}

/// The body the receiver's parsed fields describe, when its split was wrong.
///
/// dfe-receiver reads an RFC 3164 header with its own parser, which takes a tag
/// only when the token after the host reads `name:` or `name[pid]:`
/// (`header_fields` in `convert.rs`), and uses `syslog_loose` for RFC 5424.
/// `syslog_loose` alone takes the first token of a tagless line as the tag,
/// ending it at a space or a colon and dropping that one separator, so a
/// tagless PAN-OS line arrives with `1,2015/01/05` as `appname`. When `appname`
/// is not a tag, the
/// body is `appname[procid]`, a space and `message`. The space is exact when
/// the token ended at one, which is how every tagless device line seen ends it.
/// A number before a second stamp is NX-OS's sequence number, which had a colon.
///
/// With no `hostname` or `appname` the parse found no header at all: either
/// `message` is the whole line, or it starts with the tail of a Cisco stamp
/// (`.838 EST: `) the parse left behind. A `hostname` that is not a host name,
/// with no `appname`, is the first token of a line that had no host, such as
/// PAN-OS CSV.
///
/// `None` leaves `message` as it is.
fn repaired_body(event: &Event) -> Option<String> {
    let message = event.get_str("message").unwrap_or_default();
    match event.get_str("appname") {
        Some(app) if is_tag(app) => None,
        Some(app) => {
            let mut body = String::with_capacity(app.len() + message.len() + 8);
            body.push_str(app);
            if let Some(pid) = event.get_str("procid") {
                body.push('[');
                body.push_str(pid);
                body.push(']');
            }
            let number = !app.is_empty() && app.bytes().all(|b| b.is_ascii_digit());
            if number && bsd_stamp(message).is_some() {
                body.push(':');
            }
            if !body.is_empty() && !message.is_empty() {
                body.push(' ');
            }
            body.push_str(message);
            Some(body)
        }
        None => match event.get_str("hostname") {
            Some(host) if !is_host_name(host) && message.is_empty() => Some(host.to_owned()),
            Some(host) if !is_host_name(host) => Some(format!("{host} {message}")),
            Some(_) => None,
            None => strip_syslog_header(message)
                .or_else(|| strip_stamp_tail(message))
                .map(str::to_owned),
        },
    }
}

/// Whether `host` can be a host name or address. None holds a CSV or key-value
/// separator, a quote or an angle bracket (RFC 1123 section 2.1).
fn is_host_name(host: &str) -> bool {
    !host.contains([',', '=', '|', '"', '<', '>'])
}

/// `<PRI>` as the line opened, or `None` where the receiver read none.
fn pri(event: &Event) -> Option<String> {
    let facility = event
        .get_str("facility")
        .and_then(syslog_pri::facility_code);
    let severity = event
        .get_str("severity")
        .and_then(syslog_pri::severity_code);
    (facility.is_some() || severity.is_some()).then(|| {
        let value = syslog_pri::compose(
            facility.unwrap_or(DEFAULT_FACILITY),
            severity.unwrap_or(DEFAULT_SEVERITY),
        );
        format!("<{value}>")
    })
}

/// The line as sent, when the receiver read a PRI and split no header off it, so
/// `message` is everything after the PRI.
fn unsplit_line(event: &Event) -> Option<String> {
    const HEADER: [&str; 5] = [
        "timestamp",
        "hostname",
        "appname",
        "msgid",
        "structured_data",
    ];
    if HEADER.iter().any(|field| event.has(field)) {
        return None;
    }
    let message = event.get_str("message")?;
    Some(format!("{}{message}", pri(event)?))
}

/// Whether the record shows an RFC 5424 line: that header alone has a message id
/// or structured data, or leaves a colon on the end of an app name.
fn is_rfc5424(event: &Event) -> bool {
    event.has("msgid")
        || event.has("structured_data")
        || event
            .get_str("appname")
            .is_some_and(|app| app.ends_with(':'))
}

/// `.838 EST: body` or `.838: body`, the tail of a Cisco stamp.
fn strip_stamp_tail(message: &str) -> Option<&str> {
    let fraction = message.strip_prefix('.')?;
    let digits = fraction.bytes().take_while(u8::is_ascii_digit).count();
    if !(1..=9).contains(&digits) {
        return None;
    }
    cisco_body(&fraction[digits..]).filter(|body| !body.is_empty())
}

/// The body of a syslog line, or `None` when its header does not read in full.
///
/// Optional `<PRI>`, then RFC 5424 (`1 TIMESTAMP HOST APP PROCID MSGID SD`) or
/// RFC 3164 (`Mmm dd hh:mm:ss`, or an RFC 3339 stamp, then HOST and an optional
/// tag). A Cisco stamp that ends `[ TZ]:` has no host. A tag is taken only when
/// the first token is `name:` or `name[pid]:` with the colon followed by a space
/// or the end, so `1,2015/01/05 05:38:58,...` stays in the body.
fn strip_syslog_header(line: &str) -> Option<&str> {
    let rest = line.get(pri_len(line.as_bytes())..)?;
    let body = rfc5424_body(rest).or_else(|| rfc3164_body(rest))?;
    let body = body.trim_end_matches(['\r', '\n']);
    (!body.is_empty()).then_some(body)
}

/// The host a syslog header names, or `None` where `line` starts with none that reads.
fn header_host(line: &str) -> Option<&str> {
    let line = line.get(pri_len(line.as_bytes())..)?;
    let line = line.strip_prefix("1 ").unwrap_or(line);
    let rest = match bsd_stamp(line) {
        Some(after) => after.strip_prefix(' ')?,
        None => token(line).filter(|(stamp, _)| is_rfc3339(stamp))?.1,
    };
    let (host, _) = token(rest)?;
    (host != "-" && !host.ends_with(':') && is_host_name(host)).then_some(host)
}

/// Bytes taken by a leading `<PRI>`, or zero.
///
/// RFC 5424 bounds PRI at 191 (facility 23, severity 7), and Beats' syslog
/// reader rejects a line above it, so `<999>` is not a PRI here either.
fn pri_len(b: &[u8]) -> usize {
    if b.first() != Some(&b'<') {
        return 0;
    }
    let digits = b[1..].iter().take_while(|d| d.is_ascii_digit()).count();
    let in_range = b
        .get(1..=digits)
        .and_then(|d| std::str::from_utf8(d).ok())
        .and_then(|d| d.parse::<u16>().ok())
        .is_some_and(|pri| pri <= 191);
    if (1..=3).contains(&digits) && in_range && b.get(1 + digits) == Some(&b'>') {
        digits + 2
    } else {
        0
    }
}

/// The first space-delimited token and what follows its space.
fn token(s: &str) -> Option<(&str, &str)> {
    let (tok, rest) = s.split_once(' ')?;
    (!tok.is_empty()).then_some((tok, rest))
}

/// `dddd-dd-ddTdd:dd:dd`, an optional fraction, then `Z` or `+dd:dd`.
fn is_rfc3339(t: &str) -> bool {
    let b = t.as_bytes();
    let shape = |at: usize, pat: &[u8]| {
        b.get(at..at + pat.len()).is_some_and(|w| {
            w.iter().zip(pat).all(|(&c, &p)| {
                if p == b'd' {
                    c.is_ascii_digit()
                } else {
                    c == p
                }
            })
        })
    };
    if !shape(0, b"dddd-dd-ddTdd:dd:dd") {
        return false;
    }
    let mut i = 19;
    if b.get(i) == Some(&b'.') {
        let frac = b[i + 1..].iter().take_while(|d| d.is_ascii_digit()).count();
        if !(1..=9).contains(&frac) {
            return false;
        }
        i += 1 + frac;
    }
    match b.get(i) {
        Some(b'Z') => i + 1 == b.len(),
        Some(b'+' | b'-') => shape(i + 1, b"dd:dd") && i + 6 == b.len(),
        _ => false,
    }
}

/// RFC 5424: version, five header tokens, then structured data.
fn rfc5424_body(s: &str) -> Option<&str> {
    let digits = s.bytes().take_while(u8::is_ascii_digit).count();
    if !(1..=3).contains(&digits) || s.as_bytes().get(digits) != Some(&b' ') {
        return None;
    }
    let (stamp, s) = token(&s[digits + 1..])?;
    if stamp != "-" && !is_rfc3339(stamp) {
        return None;
    }
    // HOST, APP-NAME, PROCID, MSGID.
    let (_, s) = token(s)?;
    let (_, s) = token(s)?;
    let (_, s) = token(s)?;
    let (_, s) = token(s)?;

    if let Some(after) = s.strip_prefix('-') {
        return match after.as_bytes().first() {
            None => Some(after),
            Some(b' ') => Some(&after[1..]),
            Some(_) => None,
        };
    }
    let mut rest = s;
    let mut groups = 0;
    while rest.starts_with('[') {
        let b = rest.as_bytes();
        let mut j = 1;
        loop {
            match b.get(j)? {
                b'\\' => j += 2,
                b']' => break,
                _ => j += 1,
            }
        }
        rest = &rest[j + 1..];
        groups += 1;
    }
    (groups > 0).then(|| rest.strip_prefix(' ').unwrap_or(rest))
}

/// RFC 3164, with a BSD, Cisco or RFC 3339 stamp.
fn rfc3164_body(s: &str) -> Option<&str> {
    if let Some(after) = bsd_stamp(s) {
        return cisco_body(after).or_else(|| host_and_tag(after.strip_prefix(' ')?));
    }
    let (stamp, rest) = token(s)?;
    is_rfc3339(stamp).then(|| host_and_tag(rest)).flatten()
}

/// What follows `Mmm dd hh:mm:ss[.fff]`, or `None` when the stamp does not read.
/// A leading `*` or `.` is Cisco's unsynchronised-clock mark.
fn bsd_stamp(s: &str) -> Option<&str> {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let b = s.as_bytes();
    let mut i = usize::from(matches!(b.first(), Some(b'*' | b'.')));
    if !MONTHS.contains(&s.get(i..i + 3)?) {
        return None;
    }
    i += 3;
    let spaces = b[i..].iter().take_while(|&&c| c == b' ').count();
    if !(1..=2).contains(&spaces) {
        return None;
    }
    i += spaces;
    let day = b[i..].iter().take_while(|c| c.is_ascii_digit()).count();
    if !(1..=2).contains(&day) || b.get(i + day) != Some(&b' ') {
        return None;
    }
    i += day + 1;
    let clock = b.get(i..i + 8)?;
    let ok = clock.iter().enumerate().all(|(n, &c)| match n {
        2 | 5 => c == b':',
        _ => c.is_ascii_digit(),
    });
    if !ok {
        return None;
    }
    i += 8;
    if b.get(i) == Some(&b'.') {
        let frac = b[i + 1..].iter().take_while(|d| d.is_ascii_digit()).count();
        if !(1..=9).contains(&frac) {
            return None;
        }
        i += 1 + frac;
    }
    s.get(i..)
}

/// Cisco's `: body` or ` TZ: body` straight after the stamp, which has no host.
fn cisco_body(after: &str) -> Option<&str> {
    let rest = if let Some(r) = after.strip_prefix(':') {
        r
    } else {
        let (tz, r) = after.strip_prefix(' ')?.split_once(':')?;
        if !(2..=5).contains(&tz.len()) || !tz.bytes().all(|c| c.is_ascii_uppercase()) {
            return None;
        }
        r
    };
    Some(rest.strip_prefix(' ').unwrap_or(rest))
}

/// HOST, then the body with a leading `name:` or `name[pid]:` tag removed.
fn host_and_tag(s: &str) -> Option<&str> {
    let (host, rest) = token(s)?;
    if host.ends_with(':') {
        return None;
    }
    let b = rest.as_bytes();
    let mut j = b
        .iter()
        .take_while(|c| !matches!(c, b' ' | b':' | b'[' | b']'))
        .count();
    if j == 0 {
        return Some(rest);
    }
    if b.get(j) == Some(&b'[') {
        let pid = b[j + 1..]
            .iter()
            .take_while(|c| !matches!(c, b' ' | b'[' | b']'))
            .count();
        if pid == 0 || b.get(j + 1 + pid) != Some(&b']') {
            return Some(rest);
        }
        j += pid + 2;
    }
    if b.get(j) == Some(&b':') && matches!(b.get(j + 1), None | Some(b' ')) {
        let body = &rest[j + 1..];
        return Some(body.strip_prefix(' ').unwrap_or(body));
    }
    Some(rest)
}

/// Rebuild the line from the receiver's parsed fields, as close to what was sent
/// as they allow.
///
/// RFC 3164, `<PRI>TIMESTAMP HOSTNAME APPNAME[PROCID]: BODY`, unless the source's
/// pipeline reads RFC 5424 and the line was one.
fn reconstruct(event: &Event, framing: Framing) -> String {
    if let Some(line) = unsplit_line(event) {
        return line;
    }
    // A `Mmm dd` stamp is read with whole seconds, in UTC unless the receiver is told otherwise.
    let rfc3339 = event
        .get_str("timestamp")
        .is_some_and(|ts| ts.contains('.') || !ts.ends_with("+00:00"));
    let five = match framing {
        // Citrix sends `Mmm dd HH:mm:ss <local0.info> ADDRESS`, where a level stands for the host.
        Framing::Rfc5424 => is_rfc5424(event) || event.get_str("hostname").is_none_or(is_host_name),
        Framing::Mixed => is_rfc5424(event),
        // A `Mmm dd` line may lack the host or tag the 5424 layout needs.
        Framing::Bsd5424 => {
            is_rfc5424(event) || rfc3339 && event.has("hostname") && event.has("appname")
        }
        Framing::Line | Framing::Body | Framing::Priority => false,
    };
    if let Some(pri) = pri(event).filter(|_| five) {
        return rfc5424_line(event, pri);
    }

    let mut line = match pri(event) {
        // The grok a 5424 pipeline has for a `Mmm dd` line takes no `<PRI>`.
        Some(pri) if framing != Framing::Rfc5424 => pri,
        // A grok behind an RFC 3164 header may require `<PRI>`, so one is written there.
        None if framing == Framing::Line => {
            format!(
                "<{}>",
                syslog_pri::compose(DEFAULT_FACILITY, DEFAULT_SEVERITY)
            )
        }
        _ => String::new(),
    };

    let sequence = event.get_str("sequence");
    let zone = event.get_str("timezone");
    let cisco = sequence.is_some() || zone.is_some();
    if let Some(sequence) = sequence {
        line.push_str(sequence);
        line.push_str(": ");
    }

    if let Some(ts) = event.get_str("timestamp") {
        // A pipeline that reads an RFC 3339 stamp gets back one that was sent.
        let sent_as_is = !cisco && rfc3339 && matches!(framing, Framing::Rfc5424 | Framing::Mixed);
        let stamp = if sent_as_is {
            Some(ts.to_owned())
        } else {
            rfc3164_timestamp(ts, cisco)
        };
        if let Some(stamp) = stamp {
            line.push_str(&stamp);
            if let Some(zone) = zone {
                line.push(' ');
                line.push_str(zone);
            }
            // Cisco closes its stamp with a colon where it names no host.
            if zone.is_some()
                || sequence.is_some() && !event.has("hostname") && !event.has("appname")
            {
                line.push(':');
            }
            line.push(' ');
        }
    }

    if let Some(host) = event.get_str("hostname").filter(|h| is_host_name(h)) {
        line.push_str(host);
        line.push(' ');
    }

    // A split the receiver got wrong has no real tag, so the repaired body
    // stands alone and nothing is written in a tag's place.
    if let Some(body) = repaired_body(event) {
        line.push_str(&body);
        return line;
    }

    if let Some(app) = event.get_str("appname") {
        line.push_str(app);
        if let Some(pid) = event.get_str("procid") {
            line.push('[');
            line.push_str(pid);
            line.push(']');
        }
        line.push_str(": ");
    }

    if let Some(body) = event.get_str("message") {
        line.push_str(body);
    }

    line
}

/// `<PRI>1 TIMESTAMP HOSTNAME APPNAME PROCID MSGID SD MSG`, a nil field as `-`.
fn rfc5424_line(event: &Event, pri: String) -> String {
    let mut line = pri;
    line.push('1');
    for field in ["timestamp", "hostname", "appname", "procid", "msgid"] {
        line.push(' ');
        line.push_str(event.get_str(field).unwrap_or("-"));
    }
    let message = event.get_str("message").unwrap_or_default();
    if let Some(data) = event.get("structured_data") {
        line.push(' ');
        render_structured(data, &mut line);
    } else if !opens_with_structured_data(message) {
        // The receiver keeps structured data it could not parse at the head of
        // the message, where it already stands in the SD field.
        line.push_str(" -");
    }
    if !message.is_empty() {
        line.push(' ');
        line.push_str(message);
    }
    line
}

/// Whether the message starts with `[id key="value"]`, or Check Point's
/// `[key:"value"]`, rather than text like `[WARN]`.
fn opens_with_structured_data(message: &str) -> bool {
    message.strip_prefix('[').is_some_and(|data| {
        let head = data.split(']').next().unwrap_or(data);
        head.contains("=\"") || head.contains(":\"")
    })
}

/// RFC 3339 from the receiver to the `MMM dd HH:mm:ss` the vendor groks match,
/// with the fraction of a second where `fraction` is set.
fn rfc3164_timestamp(rfc3339: &str, fraction: bool) -> Option<String> {
    let layout = if fraction {
        "%b %e %H:%M:%S%.f"
    } else {
        "%b %e %H:%M:%S"
    };
    chrono::DateTime::parse_from_rfc3339(rfc3339)
        .ok()
        .map(|dt| dt.format(layout).to_string())
}

/// The receiver's field names against the ECS ones they belong under.
///
/// A list rather than a hand-written arm per field, so a transport that names
/// its header differently is an entry. Walked directly: building a `Vec` of the
/// matches first cost an allocation on every event for nothing.
const SYSLOG_TO_ECS: &[(&str, &str)] = &[
    ("hostname", "log.syslog.hostname"),
    ("appname", "log.syslog.appname"),
    ("procid", "log.syslog.procid"),
    ("msgid", "log.syslog.msgid"),
    ("facility", "log.syslog.facility.name"),
    ("severity", "log.syslog.severity.name"),
    ("hostname", "host.hostname"),
    ("timestamp", "@timestamp"),
];

/// Copy the parsed header onto ECS `log.syslog.*`, `host.hostname` and
/// `@timestamp`.
///
/// The transform's own grok sets the same fields when it matches. Setting them
/// here as well means the header survives a grok that does not.
///
/// A tag that fails [`is_tag`], or a host that fails [`is_host_name`] with no
/// tag after it, is the receiver taking the first word of a line that had none,
/// which `repaired_body` has already put back in the message. It and the
/// `procid` split from a tag are dropped rather than lifted.
fn lift_to_ecs(event: &mut Event, held: Option<&mut Held>) -> crate::Result<()> {
    if event.get_str("appname").is_none()
        && event.get_str("hostname").is_some_and(|h| !is_host_name(h))
    {
        event.remove("hostname");
    }
    if event.get_str("appname").is_some_and(|app| !is_tag(app)) {
        event.remove("appname");
        event.remove("procid");
    }
    apply_renames(event, SYSLOG_TO_ECS, held)
}

/// Move each `from` onto its `to`, skipping the fields this event does not
/// carry.
///
/// A source that feeds a LATER destination as well is cloned, and the last
/// destination for a source takes the value itself. Of the eight pairs only
/// `hostname` has two destinations, so seven events' worth of clone per
/// receiver event goes away, and every source here is in [`RECEIVER_KEYS`] and
/// would have been removed a few lines later regardless.
fn apply_renames(
    event: &mut Event,
    renames: &[(&str, &'static str)],
    mut held: Option<&mut Held>,
) -> crate::Result<()> {
    for (index, (from, to)) in renames.iter().enumerate() {
        let reused = renames
            .iter()
            .skip(index + 1)
            .any(|(later, _)| later == from);
        // `set` needs the event mutably, so a value fed to a later destination
        // has to be cloned out first.
        let value = if reused {
            event.get(from).cloned()
        } else {
            event.remove(from)
        };
        let Some(value) = value else {
            continue;
        };
        // Pipelines read their year from `@timestamp`, so it is never held back.
        match held.as_deref_mut() {
            Some(held) if *to != "@timestamp" => held.push((*to, value)),
            _ => event.set_resolved(to, value)?,
        }
    }
    Ok(())
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    /// The receiver's output for `<165>1 2026-03-03T10:30:00+11:00 web01 nginx
    /// 1234 ID47 - the body`.
    fn receiver_event() -> Event {
        Event::new(json!({
            "message": "the body",
            "facility": "local4",
            "severity": "notice",
            "timestamp": "2026-03-03T10:30:00+11:00",
            "hostname": "web01",
            "appname": "nginx",
            "procid": "1234",
            "msgid": "ID47",
            "_source": "syslog"
        }))
    }

    /// A fetched payload can carry a field called `_source` of its own, so the
    /// fetcher's key has to be tested first or its events read as receiver ones.
    #[test]
    fn the_fetcher_marker_wins_over_a_payload_field_of_the_same_name() {
        let event = Event::new(json!({
            "_source": "s3://bucket/key",
            "_source_fetcher": "aws.cloudtrail",
        }));
        let detected = detect(&event);
        assert_eq!(detected.family, Envelope::Fetcher);
        assert_eq!(detected.variant, "aws.cloudtrail");
    }

    /// A marker whose value is not a string still names its family, so the
    /// unwrap is right even though the variant cannot be reported.
    #[test]
    fn a_marker_with_a_non_string_value_still_names_its_family() {
        let event = Event::new(json!({ "_source": 7 }));
        let detected = detect(&event);
        assert_eq!(detected.family, Envelope::Receiver);
        assert_eq!(detected.variant, "unnamed");
    }

    /// A JSON line that is an array or a scalar has no keys to read, and must
    /// fall through rather than panic.
    #[test]
    fn an_event_that_is_not_an_object_detects_as_bare() {
        let detected = detect(&Event::new(json!([1, 2, 3])));
        assert_eq!(detected.family, Envelope::Beats);
        assert_eq!(detected.variant, BARE);
    }

    #[test]
    fn beats_envelope_leaves_the_event_alone() {
        let mut event = Event::new(json!({ "message": "raw payload" }));
        Envelope::Beats
            .unwrap_into_beats(&mut event, Framing::Line, "syslog")
            .unwrap();
        assert_eq!(event.get_str("message"), Some("raw payload"));
    }

    /// A transport this table has never heard of must not be run through the
    /// syslog reconstruction, which would build a line out of fields it never
    /// set. The payload survives and only `_source` goes.
    ///
    /// Every transport dfe-receiver ships today has an arm, so the case this
    /// guards is the next one it grows.
    #[test]
    fn a_receiver_transport_without_an_arm_keeps_its_payload() {
        let mut event = Event::new(json!({
            "_source": "a_transport_from_the_future",
            "whatever": "the sender called it",
            "value": 1234.0,
        }));

        Envelope::Receiver
            .unwrap_into_beats(&mut event, Framing::Line, "a_transport_from_the_future")
            .unwrap();

        assert_eq!(event.get_str("whatever"), Some("the sender called it"));
        assert_eq!(event.get("value"), Some(&json!(1234.0)));
        assert!(!event.has("message"), "no line may be reconstructed");
    }

    /// dfe-loader routes a transformed row to its source's table by matching
    /// `_source`, so an unwrap that strips it costs the row its table.
    #[test]
    fn the_receivers_variant_id_survives_every_arm() {
        let arms: [(&str, Event); 3] = [
            ("syslog", receiver_event()),
            (
                "gelf",
                Event::new(
                    json!({ "_source": "gelf", "message": "m", "host": "web01", "level": 6 }),
                ),
            ),
            (
                "a_transport_from_the_future",
                Event::new(json!({ "_source": "a_transport_from_the_future", "whatever": "x" })),
            ),
        ];

        for (variant, mut event) in arms {
            Envelope::Receiver
                .unwrap_into_beats(&mut event, Framing::Line, variant)
                .unwrap();
            assert_eq!(
                event.get_str("_source"),
                Some(variant),
                "{variant}: the variant id was stripped"
            );
        }
    }

    /// Splunk HEC writes no `_source`, so there is nothing to carry through --
    /// and inventing one would put a value into a routing field nothing owns.
    #[test]
    fn a_transport_that_wrote_no_variant_id_gains_none() {
        let mut event = Event::new(json!({
            "message": "a line",
            "sourcetype": "pan:traffic",
        }));

        Envelope::Receiver
            .unwrap_into_beats(&mut event, Framing::Body, "splunk_hec")
            .unwrap();

        assert!(!event.has("_source"));
    }

    /// A bare `host` string is an ECS OBJECT everywhere else, so leaving one
    /// where gelf and Splunk HEC put it shadows the whole `host.*` subtree and
    /// every write the pipeline makes under it goes nowhere.
    #[test]
    fn a_transports_own_names_move_off_the_ecs_paths_they_shadow() {
        let mut event = Event::new(json!({
            "_source": "gelf",
            "message": "short message",
            "host": "web01",
            "version": "1.1",
            "short_message": "short message",
            "level": 6,
            "severity": "informational",
        }));

        Envelope::Receiver
            .unwrap_into_beats(&mut event, Framing::Line, "gelf")
            .unwrap();

        assert_eq!(event.get_str("message"), Some("short message"));
        assert_eq!(event.get_str("host.name"), Some("web01"));
        assert_eq!(
            event.get_str("log.syslog.severity.name"),
            Some("informational")
        );
        // `host` is present, but as the ECS object -- what must not survive is
        // the bare string that was standing where the object goes.
        assert_eq!(event.get_str("host"), None);
        for gone in ["version", "short_message", "severity"] {
            assert!(!event.has(gone), "{gone} survived");
        }
    }

    /// Splunk HEC writes no `_source`, so only the detected variant says which
    /// transport it is -- and without that its `source` string shadows ECS.
    #[test]
    fn the_hec_arm_is_selected_by_the_detected_variant_alone() {
        let mut event = Event::new(json!({
            "message": "a line",
            "host": "fw01",
            "source": "/var/log/panw",
            "sourcetype": "pan:traffic",
            "index": "main",
            "_time": 1_771_459_200_u64,
        }));

        Envelope::Receiver
            .unwrap_into_beats(&mut event, Framing::Body, "splunk_hec")
            .unwrap();

        assert_eq!(event.get_str("host.name"), Some("fw01"));
        assert_eq!(event.get_str("log.file.path"), Some("/var/log/panw"));
        assert_eq!(event.get_str("event.provider"), Some("pan:traffic"));
        assert_eq!(
            event.get_str("@timestamp"),
            Some("2026-02-19T00:00:00.000Z")
        );
        // Each is now the ECS object its name belongs to, never the bare
        // string that was shadowing it.
        for shadowed in ["host", "source", "sourcetype"] {
            assert_eq!(
                event.get_str(shadowed),
                None,
                "{shadowed} is still a bare string and shadows ECS"
            );
        }
        for gone in ["index", "_time"] {
            assert!(!event.has(gone), "{gone} survived");
        }
    }

    /// The syslog arm is selected by `_source`, not by being the only one.
    #[test]
    fn the_syslog_arm_is_selected_by_its_transport_name() {
        let mut event = receiver_event();
        assert_eq!(event.get_str("_source"), Some("syslog"));

        Envelope::Receiver
            .unwrap_into_beats(&mut event, Framing::Line, "syslog")
            .unwrap();

        assert_eq!(
            event.get_str("message"),
            Some("<165>Mar  3 10:30:00 web01 nginx[1234]: the body")
        );
    }

    /// Beats hands an API source its payload SERIALISED in `message`, so a
    /// fetcher record -- the same payload as a real object -- is re-serialised
    /// into the shape the transform parses.
    #[test]
    fn fetcher_serialises_the_payload_into_message() {
        let mut event = Event::new(json!({
            "actor": { "id": "00u1", "type": "User" },
            "eventType": "user.session.start",
            "_timestamp_fetcher": 1_700_000_000_000_u64,
            "_timestamp_received": 1_700_000_000_000_u64,
            "_source_fetcher": "okta",
        }));

        Envelope::Fetcher
            .unwrap_into_beats(&mut event, Framing::Body, "syslog")
            .unwrap();

        let message = event.get_str("message").expect("payload in message");
        let payload: Value = serde_json::from_str(message).expect("message is the payload");
        assert_eq!(
            payload.pointer("/actor/id").and_then(Value::as_str),
            Some("00u1")
        );
        assert_eq!(
            payload.get("eventType").and_then(Value::as_str),
            Some("user.session.start")
        );
    }

    /// A provider that hands back a bare line is already in the Beats shape,
    /// so re-serialising it would wrap the string in a second layer of JSON.
    ///
    /// The marker has to survive this branch of the unwrap as well as the
    /// re-serialising one.
    #[test]
    fn fetcher_leaves_an_already_wrapped_line_alone() {
        let mut event = Event::new(json!({
            "message": "<134>1 raw syslog line",
            "_source_fetcher": "somewhere",
        }));

        Envelope::Fetcher
            .unwrap_into_beats(&mut event, Framing::Body, "syslog")
            .unwrap();
        assert_eq!(event.get_str("message"), Some("<134>1 raw syslog line"));
        assert_eq!(event.get_str("_source_fetcher"), Some("somewhere"));
    }

    #[test]
    fn syslog_reconstructs_a_line_into_message() {
        let mut event = receiver_event();
        Envelope::Receiver
            .unwrap_into_beats(&mut event, Framing::Line, "syslog")
            .unwrap();

        // local4 = 20, notice = 5 -> 20*8+5 = 165.
        assert_eq!(
            event.get_str("message"),
            Some("<165>Mar  3 10:30:00 web01 nginx[1234]: the body")
        );
    }

    /// What a line-framed transform is handed for the events dfe-receiver
    /// writes (`dfe-receiver/src/server/syslog/convert.rs`). The receiver
    /// reads the header only where it finds a stamp at the front of what follows
    /// the PRI. A year-first NX-OS line has none, so the whole text arrives as
    /// `message` with the PRI's facility and severity and no stamp, host or tag.
    #[test]
    fn reconstruct_hands_the_transform_the_line_the_device_sent() {
        let rows: [(&str, Value, &str); 6] = [
            (
                "a sequence number before NX-OS's own stamp",
                json!({
                    "message": "Mar  3 10:29:59.739 AEST: %SYS-5-CONFIG_I: changed",
                    "facility": "local0", "severity": "info",
                    "timestamp": "2026-03-03T10:30:00+00:00",
                    "hostname": "sw1", "appname": "6031594",
                }),
                "<134>Mar  3 10:30:00 sw1 6031594: Mar  3 10:29:59.739 AEST: %SYS-5-CONFIG_I: changed",
            ),
            (
                "a full BSD header",
                json!({
                    "message": "hello", "facility": "local0", "severity": "info",
                    "timestamp": "2026-03-03T10:30:00+00:00",
                    "hostname": "fw01", "appname": "sshd", "procid": "12",
                }),
                "<134>Mar  3 10:30:00 fw01 sshd[12]: hello",
            ),
            (
                "an RFC 5424 line, rewritten as RFC 3164",
                json!({
                    "message": "the body", "facility": "local4", "severity": "notice",
                    "timestamp": "2026-03-03T10:30:00+00:00", "hostname": "web01",
                    "appname": "nginx", "procid": "1234", "msgid": "ID47",
                }),
                "<165>Mar  3 10:30:00 web01 nginx[1234]: the body",
            ),
            (
                "a year-first NX-OS line, no header read",
                json!({
                    "message": "2018 Apr 20 13:15:07 nexus-switch %ETHPORT-5-IF_DOWN_LINK_FAILURE: Interface Ethernet1/33 is down (Link failure)",
                    "facility": "local7", "severity": "info",
                }),
                "<190>2018 Apr 20 13:15:07 nexus-switch %ETHPORT-5-IF_DOWN_LINK_FAILURE: Interface Ethernet1/33 is down (Link failure)",
            ),
            (
                "a line with a PRI and no header",
                json!({ "message": "plain text", "facility": "user", "severity": "info" }),
                "<14>plain text",
            ),
            (
                "a line with no PRI and no header",
                json!({ "message": "plain text" }),
                "<13>plain text",
            ),
        ];
        for (name, delivered, want) in rows {
            let mut event = Event::new(delivered);
            event.set("_source", json!("syslog")).unwrap();
            Envelope::Receiver
                .unwrap_into_beats(&mut event, Framing::Line, "syslog")
                .unwrap();
            assert_eq!(event.get_str("message"), Some(want), "{name}");
        }
    }

    /// The header each framing rebuilds, for records as dfe-receiver splits them.
    #[test]
    fn a_rebuilt_line_keeps_the_header_the_pipeline_reads() {
        let five = json!({
            "message": "the body", "facility": "local4", "severity": "notice",
            "timestamp": "2026-03-03T10:30:00+00:00", "hostname": "web01",
            "appname": "nginx", "procid": "1234", "msgid": "ID47",
        });
        let unspaced = json!({
            "message": "", "facility": "local0", "severity": "info",
            "timestamp": "2026-01-05T05:38:59+00:00", "hostname": "a=1,b=2,c=3",
        });
        let rows: [(&str, Framing, Value, &str); 17] = [
            (
                "a payload with no space, read as the host, is the body",
                Framing::Body,
                unspaced.clone(),
                "a=1,b=2,c=3",
            ),
            (
                "and the same for a priority body",
                Framing::Priority,
                unspaced,
                "a=1,b=2,c=3",
            ),
            (
                "5424 for a pipeline that reads no 3164 header",
                Framing::Rfc5424,
                five.clone(),
                "<165>1 2026-03-03T10:30:00+00:00 web01 nginx 1234 ID47 - the body",
            ),
            (
                "5424 for a mixed pipeline, shown by its message id",
                Framing::Mixed,
                five,
                "<165>1 2026-03-03T10:30:00+00:00 web01 nginx 1234 ID47 - the body",
            ),
            (
                "a mixed pipeline's BSD line stays BSD",
                Framing::Mixed,
                json!({
                    "message": "hello", "facility": "local0", "severity": "info",
                    "timestamp": "2026-03-03T10:30:00+00:00",
                    "hostname": "fw01", "appname": "filterlog", "procid": "12",
                }),
                "<134>Mar  3 10:30:00 fw01 filterlog[12]: hello",
            ),
            (
                "5424 structured data goes back before the message",
                Framing::Mixed,
                json!({
                    "message": "", "facility": "user", "severity": "info",
                    "timestamp": "2026-03-03T10:30:00.330-07:00", "hostname": "srx",
                    "appname": "RT_FLOW", "msgid": "SESSION",
                    "structured_data": [{"id": "junos@1", "params": {"a": "1", "b": "x y"}}],
                }),
                r#"<14>1 2026-03-03T10:30:00.330-07:00 srx RT_FLOW - SESSION [junos@1 a="1" b="x y"]"#,
            ),
            (
                "structured data the receiver could not parse stays in its place",
                Framing::Rfc5424,
                json!({
                    "message": "[flags:\"1\"; product:\"x\"]", "facility": "local0",
                    "severity": "info", "timestamp": "2026-03-03T10:30:00+00:00",
                    "hostname": "gw", "appname": "CheckPoint", "procid": "1930",
                }),
                r#"<134>1 2026-03-03T10:30:00+00:00 gw CheckPoint 1930 - [flags:"1"; product:"x"]"#,
            ),
            (
                "an RFC 3339 stamp with no PRI comes back as sent",
                Framing::Rfc5424,
                json!({
                    "message": "body", "timestamp": "2026-03-03T10:30:00.228730-04:00",
                    "hostname": "sw1", "appname": "lldpd", "procid": "7",
                }),
                "2026-03-03T10:30:00.228730-04:00 sw1 lldpd[7]: body",
            ),
            (
                "a BSD line with no PRI gets none",
                Framing::Rfc5424,
                json!({
                    "message": "192.0.2.1 CEF:0|a|b", "timestamp": "2026-06-12T23:37:17+00:00",
                    "hostname": "<local0.info>",
                }),
                "Jun 12 23:37:17 <local0.info> 192.0.2.1 CEF:0|a|b",
            ),
            (
                "and one with a PRI loses it, for the grok that reads its level",
                Framing::Rfc5424,
                json!({
                    "message": "192.0.2.1 CEF:0|a|b", "timestamp": "2026-06-12T23:37:17+00:00",
                    "facility": "local0", "severity": "info", "hostname": "<local0.info>",
                }),
                "Jun 12 23:37:17 <local0.info> 192.0.2.1 CEF:0|a|b",
            ),
            (
                "a message in brackets is no structured data",
                Framing::Rfc5424,
                json!({
                    "message": "[WARN] disk full", "facility": "local0", "severity": "info",
                    "timestamp": "2026-03-03T10:30:00+00:00", "hostname": "gw",
                    "appname": "app", "procid": "1",
                }),
                "<134>1 2026-03-03T10:30:00+00:00 gw app 1 - - [WARN] disk full",
            ),
            (
                "a line-framed source keeps the BSD header",
                Framing::Line,
                json!({
                    "message": "body", "facility": "local0", "severity": "info",
                    "timestamp": "2026-03-03T10:30:00.5+10:00", "hostname": "h",
                    "appname": "app", "msgid": "ID1",
                }),
                "<134>Mar  3 10:30:00 h app: body",
            ),
            (
                "a priority body with no header split keeps the PRI",
                Framing::Priority,
                json!({ "message": "date=2026-03-03,time=10:30:00", "facility": "local7", "severity": "info" }),
                "<190>date=2026-03-03,time=10:30:00",
            ),
            (
                "and a body framing leaves it off, so JSON stays JSON",
                Framing::Body,
                json!({ "message": r#"{"a":1}"#, "facility": "user", "severity": "notice" }),
                r#"{"a":1}"#,
            ),
            (
                "a CSV field read as the host goes back into the body",
                Framing::Body,
                json!({
                    "message": "10:30:00,x,CONFIG", "timestamp": "2026-03-25T23:58:57+00:00",
                    "hostname": "1,2026/03/25",
                }),
                "1,2026/03/25 10:30:00,x,CONFIG",
            ),
            (
                "a split header still leaves a body framing its body",
                Framing::Body,
                json!({
                    "message": "1,2026/03/25,x", "facility": "user", "severity": "info",
                    "timestamp": "2026-03-25T23:58:57+00:00", "hostname": "fw01",
                }),
                "1,2026/03/25,x",
            ),
            (
                "a line framing with no header split is the line",
                Framing::Mixed,
                json!({ "message": "2026-03-03T10:30:00Z host x", "facility": "user", "severity": "err" }),
                "<11>2026-03-03T10:30:00Z host x",
            ),
        ];
        assert_rebuilt(&rows);
    }

    /// A Cisco line's sequence number and zone go back into its header, and a
    /// `Mmm dd` pipeline takes an RFC 3339 record as RFC 5424 only with a host and a tag.
    #[test]
    fn a_cisco_or_dated_header_is_rebuilt_as_sent() {
        let rows: [(&str, Framing, Value, &str); 7] = [
            (
                "a Cisco sequence number goes back, with a colon after the stamp",
                Framing::Line,
                json!({
                    "message": "%X-5-Y: text", "facility": "local7", "severity": "notice",
                    "timestamp": "2026-06-02T15:54:02+00:00", "sequence": "31174977",
                }),
                "<189>31174977: Jun  2 15:54:02: %X-5-Y: text",
            ),
            (
                "a Cisco zone and fraction go back",
                Framing::Line,
                json!({
                    "message": "%X-4-Y: text", "facility": "local6", "severity": "warning",
                    "timestamp": "2026-06-02T15:54:02.964+00:00",
                    "sequence": "3188044", "timezone": "GMT",
                }),
                "<180>3188044: Jun  2 15:54:02.964 GMT: %X-4-Y: text",
            ),
            (
                "a Cisco zone alone, on a mixed pipeline",
                Framing::Mixed,
                json!({
                    "message": "%X-5-Y: text", "facility": "local7", "severity": "notice",
                    "timestamp": "2026-03-01T18:46:11+10:00", "timezone": "EST",
                }),
                "<189>Mar  1 18:46:11 EST: %X-5-Y: text",
            ),
            (
                "a Cisco sequence number ahead of a host takes no colon",
                Framing::Line,
                json!({
                    "message": "text", "facility": "local7", "severity": "notice",
                    "timestamp": "2026-06-02T15:54:02+00:00", "sequence": "7", "hostname": "sw1",
                }),
                "<189>7: Jun  2 15:54:02 sw1 text",
            ),
            (
                "an RFC 3339 stamp marks 5424 where the 3164 header takes none",
                Framing::Bsd5424,
                json!({
                    "message": "08[CFG] x", "facility": "daemon", "severity": "info",
                    "timestamp": "2026-07-03T23:01:56.547105-05:00",
                    "hostname": "fw01", "appname": "charon", "procid": "18610",
                }),
                "<30>1 2026-07-03T23:01:56.547105-05:00 fw01 charon 18610 - - 08[CFG] x",
            ),
            (
                "the same pipeline's hostless line stays 3164",
                Framing::Bsd5424,
                json!({
                    "message": "hello", "facility": "local0", "severity": "info",
                    "timestamp": "2026-03-03T10:30:00+10:00",
                    "appname": "filterlog", "procid": "12",
                }),
                "<134>Mar  3 10:30:00 filterlog[12]: hello",
            ),
            (
                "and so does one with a host and no tag",
                Framing::Bsd5424,
                json!({
                    "message": "(squid-1)[12]: hello", "facility": "local4", "severity": "info",
                    "timestamp": "2026-03-03T10:30:00+10:00", "hostname": "fw01",
                }),
                "<166>Mar  3 10:30:00 fw01 (squid-1)[12]: hello",
            ),
        ];
        assert_rebuilt(&rows);
    }

    /// Each row's record unwraps to the line wanted, with no receiver field left
    /// behind and no first CSV field lifted as a host.
    fn assert_rebuilt(rows: &[(&str, Framing, Value, &str)]) {
        for (name, framing, delivered, want) in rows {
            let mut event = Event::new(delivered.clone());
            event.set("_source", json!("syslog")).unwrap();
            Envelope::Receiver
                .unwrap_into_beats(&mut event, *framing, "syslog")
                .unwrap();
            assert_eq!(event.get_str("message"), Some(*want), "{name}");
            assert!(!event.has("sequence") && !event.has("timezone"), "{name}");
            assert_ne!(
                event.get_str("host.hostname"),
                Some("1,2026/03/25"),
                "{name}"
            );
        }
    }

    /// A body-framed pipeline reads `message` as CSV or key-value, so a
    /// prefixed header corrupts its first field. The body must come through
    /// untouched while the header still reaches the ECS fields.
    #[test]
    fn body_framing_leaves_message_alone() {
        let mut event = receiver_event();
        event.set("sequence", "7").unwrap();
        event.set("timezone", "EST").unwrap();
        Envelope::Receiver
            .unwrap_into_beats(&mut event, Framing::Body, "syslog")
            .unwrap();

        assert_eq!(event.get_str("message"), Some("the body"));
        assert_eq!(event.get_str("log.syslog.hostname"), Some("web01"));
        // The body can't show a Cisco header's number and zone.
        assert_eq!(event.get_str("sequence"), Some("7"));
        assert_eq!(event.get_str("timezone"), Some("EST"));
    }

    /// With no parsed message at all, body framing falls back to the body cut
    /// from `_raw`, and leaves `message` unset when that header does not read.
    #[test]
    fn body_framing_cuts_the_body_from_raw_only_without_a_message() {
        let rows: &[(&str, Option<&str>, Option<&str>)] = &[
            (
                "PAN-OS has no tag, so the colon in the stamp is not one",
                Some(
                    "<11>Jan  5 05:38:59 PAN1.exampleCustomer.com 1,2015/01/05 05:38:58,0006C110285,THREAT,vulnerability",
                ),
                Some("1,2015/01/05 05:38:58,0006C110285,THREAT,vulnerability"),
            ),
            (
                "a 3164 tag with a pid",
                Some("<134>Oct 26 16:27:11 fw01 filterlog[123]: 5,,,1000000103,igb0,match"),
                Some("5,,,1000000103,igb0,match"),
            ),
            (
                "a 3164 tag without a pid",
                Some("<134>Oct 26 16:27:11 fw01 sshd: Accepted publickey"),
                Some("Accepted publickey"),
            ),
            (
                "5424 with structured data",
                Some(
                    r#"<165>1 2026-03-03T10:30:00.003+11:00 web01 app 1234 ID47 [exampleSDID@32473 iut="3" note="a \] b"][x@1 k="v"] An application event"#,
                ),
                Some("An application event"),
            ),
            (
                "5424 with nil structured data",
                Some("<165>1 2026-03-03T10:30:00Z web01 app - - - the 5424 body"),
                Some("the 5424 body"),
            ),
            (
                "Cisco stamp with a fraction and zone has no host",
                Some("<189>Jun  5 05:09:30.838 EST: %IP-4-DUPADDR: Duplicate address 172.16.1.216"),
                Some("%IP-4-DUPADDR: Duplicate address 172.16.1.216"),
            ),
            (
                "Cisco unsynchronised-clock mark",
                Some("<189>*Nov 14 08:30:56.699: %LINK-5-CHANGED: Interface Gi2, changed state"),
                Some("%LINK-5-CHANGED: Interface Gi2, changed state"),
            ),
            (
                "meraki has a space before any colon, so no tag",
                Some(
                    "<134>Oct  2 21:09:28 192.168.128.1 1 1696306168.009553886 satosugu events x url='https://a.b/'",
                ),
                Some("1 1696306168.009553886 satosugu events x url='https://a.b/'"),
            ),
            (
                "an RFC 3339 stamp with a 3164 host",
                Some("<134>2026-03-03T10:30:00+11:00 web01 nginx: GET /"),
                Some("GET /"),
            ),
            (
                "a colon with no space after it is not a tag",
                Some("<134>Oct 26 16:27:11 h tag:value rest"),
                Some("tag:value rest"),
            ),
            (
                "no PRI",
                Some("Oct 26 16:27:11 h body here"),
                Some("body here"),
            ),
            (
                "a line with no header is the message",
                Some("<165>a full line"),
                Some("<165>a full line"),
            ),
            (
                "the highest PRI the RFC allows",
                Some("<191>Oct 26 16:27:11 fw01 sshd: top pri"),
                Some("top pri"),
            ),
            (
                "a PRI above 191 is not a PRI",
                Some("<192>Oct 26 16:27:11 fw01 sshd: high pri"),
                Some("<192>Oct 26 16:27:11 fw01 sshd: high pri"),
            ),
            (
                "nor is a three-digit one far above it",
                Some("<999>Oct 26 16:27:11 fw01 sshd: high pri"),
                Some("<999>Oct 26 16:27:11 fw01 sshd: high pri"),
            ),
            (
                "a header with no body is the message",
                Some("<134>Oct 26 16:27:11 host"),
                Some("<134>Oct 26 16:27:11 host"),
            ),
            (
                "a 5424 header short of tokens",
                Some("<165>1 2026-03-03T10:30:00Z web01 app"),
                Some("<165>1 2026-03-03T10:30:00Z web01 app"),
            ),
            (
                "a bad 5424 stamp",
                Some("<165>1 yesterday web01 app - - - x"),
                Some("<165>1 yesterday web01 app - - - x"),
            ),
            (
                "an unterminated structured-data group",
                Some(r#"<165>1 - h a - - [id k="v" body"#),
                Some(r#"<165>1 - h a - - [id k="v" body"#),
            ),
            ("no _raw", None, None),
            ("a blank _raw", Some("  "), None),
        ];
        for (name, raw, want) in rows {
            let mut event = receiver_event();
            event.remove("message");
            if let Some(raw) = raw {
                event.set("_raw", json!(raw)).unwrap();
            }
            Envelope::Receiver
                .unwrap_into_beats(&mut event, Framing::Body, "syslog")
                .unwrap();
            assert_eq!(event.get_str("message"), *want, "{name}");
            assert!(!event.has("_raw"), "{name}: _raw is a receiver key");
        }
    }

    /// `line` split as `syslog_loose` reads it, which on a tagless line takes the first body word
    /// as the tag. dfe-receiver's own RFC 3164 split does not, so this is the split the repair is
    /// for.
    fn parsed_event(line: &str) -> Event {
        use syslog_loose::{ProcId, Variant};
        let m = syslog_loose::parse_message(line, Variant::Either);
        let mut fields = serde_json::Map::new();
        fields.insert("message".into(), json!(m.msg));
        fields.insert("_source".into(), json!("syslog"));
        for (key, value) in [
            ("hostname", m.hostname),
            ("appname", m.appname),
            ("msgid", m.msgid),
        ] {
            if let Some(value) = value {
                fields.insert(key.into(), json!(value));
            }
        }
        match m.procid {
            Some(ProcId::PID(pid)) => fields.insert("procid".into(), json!(pid.to_string())),
            Some(ProcId::Name(name)) => fields.insert("procid".into(), json!(name)),
            None => None,
        };
        Event::new(Value::Object(fields))
    }

    /// Body framing is fed from the parsed fields, with a wrong tag split put
    /// back, whether or not `_raw` is there. Line framing prefers `_raw` and
    /// otherwise rebuilds from the same repaired fields. The separator rule is
    /// the one `syslog_loose` was measured to leave: it drops one space or colon
    /// after the first token, so a tagless body rejoins with a single space.
    #[test]
    fn a_wrong_tag_split_is_repaired_from_the_parsed_fields() {
        let rows: &[(&str, &str, &str)] = &[
            (
                "tagless PAN-OS",
                "<11>Jan  5 05:38:59 PAN1.exampleCustomer.com 1,2015/01/05 05:38:58,0006C110285,THREAT,vuln,1",
                "1,2015/01/05 05:38:58,0006C110285,THREAT,vuln,1",
            ),
            (
                "PAN-OS with a colon later in the body",
                "<134>Jan  5 05:38:59 PAN1 1,2015/01/05 05:38:58,x,y: z",
                "1,2015/01/05 05:38:58,x,y: z",
            ),
            (
                "Cisco stamp tail left in the message",
                "<189>Jun  5 05:09:30.838 EST: %IP-4-DUPADDR: Duplicate address 172.16.1.216",
                "%IP-4-DUPADDR: Duplicate address 172.16.1.216",
            ),
            (
                "Cisco unsynchronised-clock line the parse gave up on",
                "<189>*Nov 14 08:30:56.699: %LINK-5-CHANGED: Interface Gi2, changed",
                "%LINK-5-CHANGED: Interface Gi2, changed",
            ),
            (
                "meraki",
                "<134>Oct  2 21:09:28 192.168.128.1 1 1696306168.009553886 satosugu events x url='https://a.b/'",
                "1 1696306168.009553886 satosugu events x url='https://a.b/'",
            ),
            (
                "a real tag with a pid is left alone",
                "<134>Oct 26 16:27:11 fw01 filterlog[123]: 5,,,1000000103,igb0",
                "5,,,1000000103,igb0",
            ),
            (
                "a real tag with a colon in the body",
                "<134>Oct 26 16:27:11 h sshd[1]: Accepted: ok",
                "Accepted: ok",
            ),
            (
                "a tag with no space after the colon",
                "<134>Oct 26 16:27:11 h tag:value rest",
                "value rest",
            ),
            (
                "a tagless first word that reads as a tag is left alone",
                "<134>Oct 26 16:27:11 h plain body with no colon",
                "body with no colon",
            ),
            (
                "a colon-ended CSV field rejoins with a space",
                "<134>Oct 26 16:27:11 h 1,2:3,4",
                "1,2 3,4",
            ),
        ];
        for (name, line, body) in rows {
            for raw in [None, Some(*line)] {
                let mut event = parsed_event(line);
                if let Some(raw) = raw {
                    event.set("_raw", json!(raw)).unwrap();
                }
                Envelope::Receiver
                    .unwrap_into_beats(&mut event, Framing::Body, "syslog")
                    .unwrap();
                assert_eq!(event.get_str("message"), Some(*body), "{name}, raw {raw:?}");

                let mut event = parsed_event(line);
                if let Some(raw) = raw {
                    event.set("_raw", json!(raw)).unwrap();
                }
                Envelope::Receiver
                    .unwrap_into_beats(&mut event, Framing::Line, "syslog")
                    .unwrap();
                let rebuilt = event.get_str("message").unwrap();
                match raw {
                    Some(raw) => assert_eq!(rebuilt, raw, "{name}: _raw wins on a line"),
                    None => assert!(rebuilt.ends_with(body), "{name}: {rebuilt}"),
                }
            }
        }
    }

    /// The tag grammar `is_tag` applies, as the split repair and the header lift
    /// both see it.
    #[test]
    fn is_tag_follows_the_rfc3164_grammar() {
        let rows: &[(&str, bool)] = &[
            ("nginx", true),
            ("sshd[1234]", true),
            ("CRON/daemon", true),
            ("a.b_c-d", true),
            ("%ASA-6-302021", false),
            ("1,2015/01/05", false),
            ("2015/01/05", false),
            ("1", false),
            ("", false),
            ("[123]", false),
            ("sshd[]", false),
            ("sshd[1]x", false),
            ("a b", false),
            ("abcdefghijklmnopqrstuvwxyz0123456", false),
        ];
        for (app, want) in rows {
            assert_eq!(is_tag(app), *want, "{app:?}");
        }
    }

    /// A tagless line makes `syslog_loose` hand a body word over as the
    /// `appname`. It must not reach `log.syslog.appname`, while a real tag
    /// still does. The PAN-OS and Cisco IOS rows are lines from the
    /// unencumbered fixtures, each behind a header.
    #[test]
    fn a_body_beside_a_line_names_no_transport() {
        let record = serde_json::json!({ "message": "x", "body": "other", "scope_name": "app" });
        assert_eq!(infer_transport(record.as_object().unwrap()), None);
    }

    #[test]
    fn an_invalid_tag_is_not_lifted_into_log_syslog_appname() {
        const PANW: &str = include_str!("../tests/fixtures/unencumbered/panw/metron-panos-csv.log");
        const IOS: &str =
            include_str!("../tests/fixtures/unencumbered/cisco_ios/cisco-ios-syslog.log");

        let mut rows: Vec<(String, String, Option<&str>)> = vec![
            (
                "tagless PAN-OS".into(),
                "<11>Jan  5 05:38:59 PAN1 1,2015/01/05 05:38:58,0006C110285,THREAT,vuln,1".into(),
                None,
            ),
            (
                "a real tag with a pid".into(),
                "<134>Oct 26 16:27:11 fw01 filterlog[123]: 5,,,1000000103,igb0".into(),
                Some("filterlog"),
            ),
            (
                "a real tag".into(),
                "<134>Oct 26 16:27:11 h sshd[1]: Accepted: ok".into(),
                Some("sshd"),
            ),
        ];
        for line in PANW.lines().filter(|l| !l.is_empty()) {
            rows.push((
                format!("panw fixture {line:.30}"),
                format!("<11>Jan  5 05:38:59 PAN1 {line}"),
                None,
            ));
        }
        for line in IOS.lines().filter(|l| l.starts_with('<')) {
            rows.push((format!("cisco_ios fixture {line:.30}"), line.into(), None));
        }

        let splits: [(&str, fn(&str) -> Event); 2] = [
            ("first-word", parsed_event),
            ("receiver", |line| Event::new(receiver::record(line))),
        ];
        for ((split, parse), (name, line, want)) in
            splits.iter().flat_map(|s| rows.iter().map(move |r| (s, r)))
        {
            let mut event = parse(line);
            let parsed = event.get_str("appname").map(str::to_owned);
            let name = format!("{split}: {name}");
            Envelope::Receiver
                .unwrap_into_beats(&mut event, Framing::Body, "syslog")
                .unwrap();
            let got = event.get_str("log.syslog.appname");
            if name.contains(": cisco_ios") {
                // The receiver's own parse decides which of these carry a tag.
                assert_eq!(
                    got.is_some(),
                    parsed.as_deref().is_some_and(is_tag),
                    "{name}: parsed {parsed:?}, lifted {got:?}"
                );
            } else {
                assert_eq!(got, *want, "{name}: parsed {parsed:?}");
                if want.is_none() {
                    assert!(!event.has("log.syslog.procid"), "{name}");
                }
            }
        }
    }

    /// A routing rule overwrites `_source` with a catalogue label, so the
    /// transport is read off the event's own fields, and the label survives.
    #[test]
    fn a_relabelled_source_is_unwrapped_by_its_fields() {
        let syslog = |label: &str| {
            let mut event = parsed_event(
                "<11>Jan  5 05:38:59 PAN1 1,2015/01/05 05:38:58,0006C110285,THREAT,vuln,1",
            );
            event.set("_source", json!(label)).unwrap();
            event
        };
        let rows: Vec<(&str, Event, &str, &str, Option<&str>)> = vec![
            // name, event, path that must hold, its value, message afterwards
            (
                "cisco-asa syslog",
                syslog("cisco-asa"),
                "log.syslog.hostname",
                "PAN1",
                Some("1,2015/01/05 05:38:58,0006C110285,THREAT,vuln,1"),
            ),
            (
                "demo-syslog syslog",
                syslog("demo-syslog"),
                "log.syslog.hostname",
                "PAN1",
                Some("1,2015/01/05 05:38:58,0006C110285,THREAT,vuln,1"),
            ),
            (
                "relabelled gelf",
                Event::new(
                    json!({"_source": "cisco-asa", "message": "m", "host": "web01", "level": 6, "severity": "info"}),
                ),
                "host.name",
                "web01",
                Some("m"),
            ),
            (
                "relabelled otlp",
                Event::new(
                    json!({"_source": "cisco-asa", "body": "the line", "severity_text": "INFO", "trace_id": "abc"}),
                ),
                "log.level",
                "INFO",
                Some("the line"),
            ),
            (
                "an unknown label with no transport fields is left as it was",
                Event::new(json!({"_source": "mystery", "whatever": "x"})),
                "whatever",
                "x",
                None,
            ),
            (
                "a Beats document's objects are not a transport's fields",
                Event::new(json!({
                    "_source": "mystery", "host": {"name": "web01"}, "source": {"ip": "192.0.2.1"},
                })),
                "source.ip",
                "192.0.2.1",
                None,
            ),
            (
                "one shared field does not pick a transport",
                Event::new(json!({"_source": "mystery", "job": "j"})),
                "job",
                "j",
                None,
            ),
        ];
        for (name, mut event, path, value, message) in rows {
            let label = event.get_str("_source").unwrap().to_owned();
            let detected = detect(&event);
            assert_eq!(detected.family, Envelope::Receiver, "{name}");
            Envelope::Receiver
                .unwrap_into_beats(&mut event, Framing::Body, &detected.variant)
                .unwrap();
            assert_eq!(event.get_str(path), Some(value), "{name}");
            assert_eq!(event.get_str("message"), message, "{name}");
            assert_eq!(event.get_str("_source"), Some(label.as_str()), "{name}");
        }
    }

    /// `_raw` is the device's own spelling, and beats any reconstruction.
    #[test]
    fn raw_wins_over_reconstruction() {
        let mut event = receiver_event();
        event
            .set("_raw", json!("<165>original spelling from the device"))
            .unwrap();

        Envelope::Receiver
            .unwrap_into_beats(&mut event, Framing::Line, "syslog")
            .unwrap();
        assert_eq!(
            event.get_str("message"),
            Some("<165>original spelling from the device")
        );
    }

    /// An empty `_raw` is not a line -- fall back rather than emit nothing.
    #[test]
    fn empty_raw_falls_back_to_reconstruction() {
        let mut event = receiver_event();
        event.set("_raw", json!("   ")).unwrap();

        Envelope::Receiver
            .unwrap_into_beats(&mut event, Framing::Line, "syslog")
            .unwrap();
        assert!(event.get_str("message").unwrap().contains("the body"));
    }

    #[test]
    fn parsed_header_survives_on_ecs_fields() {
        let mut event = receiver_event();
        Envelope::Receiver
            .unwrap_into_beats(&mut event, Framing::Line, "syslog")
            .unwrap();

        assert_eq!(event.get_str("log.syslog.hostname"), Some("web01"));
        assert_eq!(event.get_str("log.syslog.appname"), Some("nginx"));
        assert_eq!(event.get_str("log.syslog.procid"), Some("1234"));
        assert_eq!(event.get_str("log.syslog.msgid"), Some("ID47"));
        assert_eq!(event.get_str("log.syslog.facility.name"), Some("local4"));
        assert_eq!(event.get_str("log.syslog.severity.name"), Some("notice"));
        assert_eq!(event.get_str("host.hostname"), Some("web01"));
        assert_eq!(
            event.get_str("@timestamp"),
            Some("2026-03-03T10:30:00+11:00")
        );
    }

    /// The receiver's own field names must not reach the output -- the
    /// contract is that both envelopes produce the same shape.
    #[test]
    fn receiver_fields_are_removed() {
        let mut event = receiver_event();
        Envelope::Receiver
            .unwrap_into_beats(&mut event, Framing::Line, "syslog")
            .unwrap();

        for key in RECEIVER_KEYS {
            assert!(!event.has(key), "{key} leaked into the output");
        }
    }

    /// A line the receiver could not parse a PRI from still gets one, or the
    /// vendor groks that require `<PRI>` would all miss.
    #[test]
    fn a_missing_pri_defaults_rather_than_being_omitted() {
        let mut event = Event::new(json!({ "message": "plain line", "_source": "syslog" }));
        Envelope::Receiver
            .unwrap_into_beats(&mut event, Framing::Line, "syslog")
            .unwrap();

        // user(1)*8 + notice(5) = 13.
        assert_eq!(event.get_str("message"), Some("<13>plain line"));
    }

    /// The PRI the envelope writes must match the RFC for every combination,
    /// not just the one in the fixture.
    #[test]
    fn pri_is_facility_times_eight_plus_severity() {
        for (fcode, fname) in syslog_pri::FACILITIES.iter().enumerate() {
            for (scode, sname) in syslog_pri::SEVERITIES.iter().enumerate() {
                let mut event = Event::new(json!({
                    "message": "b",
                    "facility": fname,
                    "severity": sname,
                }));
                Envelope::Receiver
                    .unwrap_into_beats(&mut event, Framing::Line, "syslog")
                    .unwrap();

                let expected = format!("<{}>", fcode * 8 + scode);
                let line = event.get_str("message").unwrap();
                assert!(
                    line.starts_with(&expected),
                    "{fname}/{sname}: expected {expected}, got {line}"
                );
            }
        }
    }

    /// An event with nothing but a body must still come out as a line rather
    /// than a panic or an empty string.
    #[test]
    fn a_bare_body_still_produces_a_line() {
        let mut event = Event::new(json!({ "message": "" }));
        Envelope::Receiver
            .unwrap_into_beats(&mut event, Framing::Line, "syslog")
            .unwrap();
        assert_eq!(event.get_str("message"), Some("<13>"));
    }

    /// A Filebeat document as the receiver routes it: the shipper's whole
    /// envelope, plus the `_source` its routing rule stamped.
    fn shipped_through_the_receiver() -> Event {
        Event::new(json!({
            "agent": { "type": "filebeat", "version": "9.5.5", "name": "edge01" },
            "data_stream": { "dataset": "cisco_ios.log", "namespace": "branch01", "type": "logs" },
            "input": { "type": "filestream" },
            "log": { "file": { "path": "/var/log/cisco_ios.log" } },
            "message": "<189>29: Mar  3 10:30:00: %SYS-5-CONFIG_I: Configured from console",
            "_source": "el0a1b2c3d",
        }))
    }

    fn receiver_delivery(event: &Event, dataset: &'static str) -> Delivery {
        Delivery {
            envelope: Envelope::Receiver,
            variant: detect(event).variant,
            framing: Framing::Line,
            dataset,
        }
    }

    /// Elasticsearch keeps what the shipper stamped, so a Beats or Agent
    /// document forwarded by the receiver must too: a replaced `agent.type`
    /// fills the meta schema's `agent_type` column with `dfe-receiver`.
    #[test]
    fn a_receiver_delivery_keeps_the_shippers_agent_input_and_namespace() {
        let mut event = shipped_through_the_receiver();
        receiver_delivery(&event, "cisco_ios.log")
            .apply(&mut event)
            .unwrap();

        assert_eq!(event.get_str("agent.type"), Some("filebeat"));
        assert_eq!(event.get_str("agent.version"), Some("9.5.5"));
        assert_eq!(event.get_str("input.type"), Some("filestream"));
        assert_eq!(event.get_str("data_stream.namespace"), Some("branch01"));
        assert_eq!(event.get_str("data_stream.dataset"), Some("cisco_ios.log"));
        assert_eq!(event.get_str("data_stream.type"), Some("logs"));
    }

    /// The dataset names the pipeline this transform runs, which a shipper's
    /// value cannot change, so it is written whatever arrived.
    #[test]
    fn a_receiver_delivery_writes_the_dataset_of_the_pipeline_that_ran() {
        let mut event = shipped_through_the_receiver();
        receiver_delivery(&event, "cisco_ios.other")
            .apply(&mut event)
            .unwrap();

        assert_eq!(
            event.get_str("data_stream.dataset"),
            Some("cisco_ios.other")
        );
    }

    /// A raw line the receiver wrapped carries no shipper metadata, so it still
    /// gets the delivery's own: the producer, this build, the transport, and
    /// Elasticsearch's default namespace.
    #[test]
    fn a_bare_line_through_the_receiver_still_gets_the_delivery_labels() {
        let mut event = receiver_event();
        receiver_delivery(&event, "panw.panos")
            .apply(&mut event)
            .unwrap();

        assert_eq!(event.get_str("agent.type"), Some("dfe-receiver"));
        assert_eq!(
            event.get_str("agent.version"),
            Some(env!("CARGO_PKG_VERSION"))
        );
        assert_eq!(event.get_str("input.type"), Some("syslog"));
        assert_eq!(event.get_str("data_stream.namespace"), Some("default"));
        assert_eq!(event.get_str("data_stream.dataset"), Some("panw.panos"));
        assert_eq!(event.get_str("data_stream.type"), Some("logs"));
    }

    /// A shipper that names its agent without a version gets none of ours:
    /// this build's version beside a shipper's type would describe neither.
    #[test]
    fn a_shipper_agent_without_a_version_gains_none_of_ours() {
        let mut event = shipped_through_the_receiver();
        event.remove("agent.version");
        receiver_delivery(&event, "cisco_ios.log")
            .apply(&mut event)
            .unwrap();

        assert_eq!(event.get_str("agent.type"), Some("filebeat"));
        assert!(!event.has("agent.version"), "{:?}", event.get("agent"));
    }

    /// A shipper field holding null is no value, which is how an ingest `set`
    /// with `override: false` reads it.
    #[test]
    fn a_null_shipper_field_is_filled() {
        let mut event = shipped_through_the_receiver();
        event.set("data_stream.namespace", Value::Null).unwrap();
        receiver_delivery(&event, "cisco_ios.log")
            .apply(&mut event)
            .unwrap();

        assert_eq!(event.get_str("data_stream.namespace"), Some("default"));
    }

    /// Run `record` through a fetcher delivery for `dataset` and return the
    /// payload the transform will parse.
    fn dressed_payload(dataset: &'static str, record: Value) -> Value {
        let mut event = Event::new(record);
        Delivery {
            envelope: Envelope::Fetcher,
            variant: detect(&event).variant,
            framing: Framing::Body,
            dataset,
        }
        .apply(&mut event)
        .unwrap();
        serde_json::from_str(event.get_str("message").expect("payload in message")).unwrap()
    }

    /// A Graph provisioning record names its nested objects `id` and
    /// `displayName`, and the Event Hub form the pipeline renames from spells
    /// them `Id` and `Name`. The envelope fields are derived from the record.
    #[test]
    fn a_graph_provisioning_record_gets_the_event_hub_spelling() {
        let payload = dressed_payload(
            "azure.provisioning",
            json!({
                "id": "75b5b0ae",
                "activityDateTime": "2019-05-04T03:00:54Z",
                "tenantId": "74beb175",
                "changeId": "b6502552",
                "durationInMilliseconds": 3236,
                "provisioningStatusInfo": { "status": "success" },
                "servicePrincipal": { "id": "6cc35b93", "displayName": "Contoso" },
                "initiatedBy": { "initiatingType": "system", "id": "", "displayName": "Service" },
                "sourceIdentity": { "Id": "kept", "id": "dropped-by-the-existing-key" },
                "_source_fetcher": "azure.entra_provisioning",
                "_timestamp_received": 1_771_459_200_000_u64,
            }),
        );
        assert_eq!(payload["category"], "ProvisioningLogs");
        assert_eq!(payload["operationName"], "Provisioning activity");
        assert_eq!(payload["time"], "2019-05-04T03:00:54Z");
        assert_eq!(payload["correlationId"], "b6502552");
        assert_eq!(payload["tenantId"], "74beb175");
        assert_eq!(payload["durationMs"], 3236);
        assert_eq!(payload["resultType"], "success");
        let properties = &payload["properties"];
        assert_eq!(properties["servicePrincipal"]["Id"], "6cc35b93");
        assert_eq!(properties["servicePrincipal"]["Name"], "Contoso");
        assert!(properties["servicePrincipal"].get("id").is_none());
        assert_eq!(properties["initiatedBy"]["Type"], "system");
        assert_eq!(properties["initiatedBy"]["Name"], "Service");
        assert_eq!(properties["sourceIdentity"]["Id"], "kept");
    }

    /// dfe-fetcher copies an Entra event's time to `timestamp` for the common
    /// header. The Graph resource has no such field, so it stays out of
    /// `properties`, but a `timestamp` that is not that copy is the
    /// provider's and stays.
    #[test]
    fn the_fetchers_timestamp_copy_stays_out_of_the_graph_resource() {
        let stamped = dressed_payload(
            "azure.auditlogs",
            json!({
                "activityDateTime": "2018-01-09T21:20:02Z",
                "timestamp": "2018-01-09T21:20:02Z",
            }),
        );
        assert!(stamped["properties"].get("timestamp").is_none());

        let provider = dressed_payload(
            "azure.auditlogs",
            json!({
                "activityDateTime": "2018-01-09T21:20:02Z",
                "timestamp": "provider's own",
            }),
        );
        assert_eq!(provider["properties"]["timestamp"], "provider's own");
    }

    /// The fetcher moves the provider's whole payload into `message`, so a
    /// provider field that happens to be called `agent` or `data_stream` never
    /// stands in for the delivery's labels.
    #[test]
    fn a_fetcher_delivery_still_gets_its_own_labels() {
        let mut event = Event::new(json!({
            "agent": { "type": "provider-agent" },
            "data_stream": { "namespace": "provider-ns" },
            "eventType": "user.session.start",
            "_timestamp_fetcher": 1_771_459_200_000_u64,
            "_timestamp_received": 1_771_459_200_000_u64,
            "_source_fetcher": "okta.system_log",
        }));
        Delivery {
            envelope: Envelope::Fetcher,
            variant: detect(&event).variant,
            framing: Framing::Body,
            dataset: "okta.system",
        }
        .apply(&mut event)
        .unwrap();

        assert_eq!(event.get_str("agent.type"), Some("dfe-fetcher"));
        assert_eq!(
            event.get_str("agent.version"),
            Some(env!("CARGO_PKG_VERSION"))
        );
        assert_eq!(event.get_str("input.type"), Some("okta.system_log"));
        assert_eq!(event.get_str("data_stream.namespace"), Some("default"));
        assert_eq!(event.get_str("data_stream.dataset"), Some("okta.system"));
        assert_eq!(
            event.get_str("event.ingested"),
            Some("2026-02-19T00:00:00.000Z")
        );
        let payload: Value =
            serde_json::from_str(event.get_str("message").expect("payload in message")).unwrap();
        assert_eq!(
            payload.pointer("/agent/type").and_then(Value::as_str),
            Some("provider-agent")
        );
    }

    /// What a collector says of itself is not the host's, on the source that reads its events.
    #[test]
    fn a_windows_event_is_settled_to_the_host_and_id_it_has() {
        let collector = json!({"name": "wec1", "ip": ["192.0.2.1"]});
        for (name, dataset, host, computer, want, observer) in [
            (
                "forwarded",
                FORWARDED,
                collector.clone(),
                "web1.example.com",
                json!({"name": "web1.example.com"}),
                Some(&collector),
            ),
            (
                "the collector's own",
                FORWARDED,
                collector.clone(),
                "WEC1.example.com",
                collector.clone(),
                None,
            ),
            (
                "on another source",
                "system.security",
                collector.clone(),
                "web1.example.com",
                collector.clone(),
                None,
            ),
            (
                "with no host",
                FORWARDED,
                Value::Null,
                "web1.example.com",
                json!({"name": "web1.example.com"}),
                None,
            ),
            (
                "with no host, on another source",
                "system.security",
                Value::Null,
                "web1.example.com",
                json!({"name": "web1.example.com"}),
                None,
            ),
        ] {
            let mut event = Event::new(json!({
                "host": host, "winlog": {"event_id": 4104, "computer_name": computer},
            }));
            settle_windows(&mut event, dataset);
            assert_eq!(event.get_str("winlog.event_id"), Some("4104"), "{name}");
            assert_eq!(event.get("host"), Some(&want), "{name}");
            assert_eq!(event.get("observer"), observer, "{name}");
            assert_eq!(
                event.get_str("agent.name"),
                observer.map(|_| "wec1"),
                "{name}"
            );
        }
    }

    #[test]
    fn a_malformed_timestamp_is_dropped_rather_than_emitted_raw() {
        let mut event = receiver_event();
        event.set("timestamp", json!("not a timestamp")).unwrap();
        Envelope::Receiver
            .unwrap_into_beats(&mut event, Framing::Line, "syslog")
            .unwrap();

        let line = event.get_str("message").unwrap();
        assert!(!line.contains("not a timestamp"), "{line}");
        assert!(line.starts_with("<165>web01"), "{line}");
    }
}
