// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `source.conf` through a real transform.
//!
//! `cisco_nexus` resolves a zone abbreviation such as `AEST` through
//! `_conf.tz_map`. With nothing setting `_conf` the date processors fail and
//! the event leaves as a pipeline error, which is what `source.conf` fixes.
//! The lines are invented, with documentation-range addresses.

// Tests assert by panicking, which the workspace lints ban in library code.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use dfe_runtime::event::pin_ingest_instant;
use dfe_runtime::{Event, TransformResult};
use dfe_transform_elastic::conf::SourceConf;
use dfe_transform_elastic::config::Config;
use dfe_transform_elastic::envelope::{EnvelopeSetting, Resolver};
use dfe_transform_elastic::pipeline::{BatchOutcome, transform_batch_resolved};
use dfe_transform_elastic::registry;
use serde_json::{Map, Value, json};

const NEXUS: &str = "filebeat.cisco_nexus.default";

/// Three of the layouts the nexus pipeline groks, each stamped `AEST`, its time in UTC and the
/// processors that can't read it without a map.
const AEST_LINES: [(&str, &str, &[&str]); 3] = [
    (
        "<189>Jun 14 15:10:05 192.0.2.10 6031594: Jun 14 15:10:00.123 AEST: %ETHPORT-5-IF_UP: Interface Ethernet1/10 is up in mode access",
        "2026-06-14T05:10:00.123Z",
        &[EVENT_DATE, HEADER_DATE],
    ),
    (
        "<189>nx-syn-01: 2026 Jun 14 15:10:00 AEST: %ETHPORT-5-IF_UP: Interface Ethernet1/10 is up in mode access",
        "2026-06-14T05:10:00Z",
        &[EVENT_DATE],
    ),
    (
        "<190>Jun 14 15:11:05 192.0.2.10 6031595: Jun 14 15:11:00.456 AEST: %AUTHPRIV-6-SYSTEM_MSG: pam_unix(sshd:session): session opened for user admin",
        "2026-06-14T05:11:00.456Z",
        &[EVENT_DATE, HEADER_DATE],
    ),
];

/// The tags of the processors that date the event and its syslog header.
const EVENT_DATE: &str = "date_set_timestamp_with_timezone";
const HEADER_DATE: &str = "date_set_syslog_time_output_with_timezone";

/// The clock a line with no year takes its year from.
const READ_AT: &str = "2026-07-01T00:00:00.000000000Z";

/// The same layout stamped `UTC`, which the pipeline reads without any map.
const UTC_LINE: &str = "<189>Jun 14 05:10:05 192.0.2.10 6031594: Jun 14 05:10:00.123 UTC: %ETHPORT-5-IF_UP: Interface Ethernet1/10 is up in mode access";

fn settings(value: Value) -> Map<String, Value> {
    let Value::Object(map) = value else {
        panic!("settings are an object");
    };
    map
}

fn tz_map() -> Map<String, Value> {
    settings(json!({"tz_map": [{"tz_short": "AEST", "tz_long": "Australia/Sydney"}]}))
}

fn run(conf: &SourceConf, envelope: EnvelopeSetting, event: Event) -> (Event, BatchOutcome) {
    pin_ingest_instant(READ_AT);
    let intake = registry::intake(NEXUS).expect("registered");
    let dataset = registry::dataset(NEXUS).expect("registered");
    let transform = registry::lookup(NEXUS).expect("registered");
    let resolver = Resolver::new(envelope, intake, dataset);
    let (mut out, outcome, _) = transform_batch_resolved(transform, &resolver, conf, vec![event]);
    assert_eq!(out.len(), 1, "the event is kept");
    (out.remove(0), outcome)
}

fn beats(line: &str) -> Event {
    Event::new(json!({ "message": line }))
}

/// The tags `error.message` gives the processors that failed.
fn failed(event: &Event) -> Vec<&str> {
    let messages = event.get("error.message").and_then(Value::as_array);
    messages
        .into_iter()
        .flatten()
        .filter_map(|message| {
            let (_, tag) = message.as_str()?.split_once("with tag ")?;
            tag.split(' ').next()
        })
        .collect()
}

/// What the zone map changes, line by line.
#[test]
fn a_tz_map_resolves_an_abbreviation_the_pipeline_cannot() {
    let with = SourceConf::new(&tz_map());
    for (line, at, unread) in AEST_LINES {
        let (without, _) = run(&SourceConf::default(), EnvelopeSetting::Beats, beats(line));
        assert_eq!(
            without.get_str("event.kind"),
            Some("pipeline_error"),
            "{line}"
        );
        assert!(!without.has("@timestamp"), "{line}");
        assert_eq!(without.get_str("event.timezone"), Some("AEST"), "{line}");
        assert_eq!(failed(&without), unread, "{line}");

        let (resolved, outcome) = run(&with, EnvelopeSetting::Beats, beats(line));
        assert_eq!(outcome.errored, 0, "{line}");
        assert_eq!(resolved.get_str("event.kind"), Some("event"), "{line}");
        assert_eq!(
            resolved.get_str("event.timezone"),
            Some("Australia/Sydney"),
            "{line}"
        );
        assert!(!resolved.has("error.message"), "{line}");
        let stamp = resolved.get_str("@timestamp").expect("a parsed timestamp");
        assert!(stamp.ends_with("+10:00"), "{stamp}");
        let stamp: jiff::Timestamp = stamp.parse().expect("an instant");
        assert_eq!(stamp.to_string(), at, "{line}");
        assert!(
            !resolved.has("_conf"),
            "the pipeline drops its scratch `_conf`"
        );
    }
}

/// An abbreviation the pipeline reads without a map is not changed by one.
#[test]
fn a_tz_map_leaves_a_line_that_needed_none() {
    let none = SourceConf::default();
    let mapped = SourceConf::new(&tz_map());
    let (plain, _) = run(&none, EnvelopeSetting::Beats, beats(UTC_LINE));
    let (with, _) = run(&mapped, EnvelopeSetting::Beats, beats(UTC_LINE));
    assert_eq!(plain.as_value(), with.as_value());
    assert_eq!(with.get_str("event.timezone"), Some("UTC"));
}

/// `tz_offset` is the fallback for a line carrying no zone at all.
#[test]
fn a_tz_offset_sets_the_zone_of_a_line_with_none() {
    let line = "<189>nx-syn-01: 2026 Jun 14 15:10:00: %ETHPORT-5-IF_UP: Interface Ethernet1/10 is up in mode access";
    let offset = SourceConf::new(&settings(json!({"tz_offset": "+10:00"})));
    let (without, _) = run(&SourceConf::default(), EnvelopeSetting::Beats, beats(line));
    let (with, _) = run(&offset, EnvelopeSetting::Beats, beats(line));
    assert_ne!(without.get_str("event.timezone"), Some("+10:00"));
    assert_eq!(with.get_str("event.timezone"), Some("+10:00"));
}

/// The map goes on after the envelope unwraps, so a receiver delivery keeps it.
#[test]
fn the_map_survives_the_receiver_unwrap() {
    let event = Event::new(json!({
        "message": "ignored once the raw line is read",
        "_raw": AEST_LINES[0].0,
        "facility": "local7",
        "severity": "notice",
        "hostname": "192.0.2.10",
        "_source": "syslog"
    }));
    let (out, outcome) = run(
        &SourceConf::new(&tz_map()),
        EnvelopeSetting::Receiver,
        event,
    );
    assert_eq!(outcome.errored, 0);
    assert_eq!(out.get_str("event.timezone"), Some("Australia/Sydney"));
    assert_eq!(out.get_str("event.kind"), Some("event"));
}

/// Empty settings change nothing: the same output, byte for byte, as no conf.
#[test]
fn empty_settings_are_the_same_as_no_conf() {
    let empty = SourceConf::new(&Map::new());
    for line in AEST_LINES.iter().map(|(line, ..)| line).chain([&UTC_LINE]) {
        let (none, _) = run(&SourceConf::default(), EnvelopeSetting::Beats, beats(line));
        let (same, _) = run(&empty, EnvelopeSetting::Beats, beats(line));
        assert_eq!(none.as_value().to_string(), same.as_value().to_string());
    }
}

const MERAKI_EVENTS: &str = "filebeat.cisco_meraki_events.default";

/// A Meraki dashboard alert as the events pipeline reads it, carrying `secret` as its shared secret.
fn meraki_alert(secret: &str) -> Event {
    Event::new(json!({
        "json": {
            "sharedSecret": secret,
            "occurredAt": "2026-03-04T05:06:07.000000Z",
            "deviceSerial": "Q2XX-0000-0000"
        }
    }))
}

/// Run one alert through the Meraki events transform with `conf` set.
fn meraki_result(conf: &SourceConf, secret: &str) -> TransformResult {
    let transform = registry::lookup(MERAKI_EVENTS).expect("registered");
    let mut event = meraki_alert(secret);
    conf.apply(&mut event);
    transform
        .transform(&mut event)
        .expect("the alert transforms")
}

/// The shared secret is a reference in the config, so the operator sets it from a
/// mounted file and the config never holds it. An alert carrying that secret is kept, one
/// carrying another is dropped, and with no secret set every alert that carries one is dropped.
#[tokio::test]
async fn a_meraki_shared_secret_comes_from_a_reference_and_is_checked() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("shared");
    std::fs::write(&path, "meraki-shared\n").unwrap();

    let yaml = format!(
        "source:\n  name: {MERAKI_EVENTS}\n  topics: [in]\n  group_id: g\n  \
         brokers: [b:9092]\n  conf:\n    secret: 'file:{}'\nsink:\n  topic: out\n",
        path.display()
    );
    let config: Config =
        scalo::yaml::from_str(&yaml, "config.yaml", scalo::yaml::Profile::Config).unwrap();
    config.validate().expect("a reference validates");
    assert!(
        !serde_json::to_string(&config)
            .unwrap()
            .contains("meraki-shared"),
        "the config holds the reference and not the secret"
    );

    let conf = SourceConf::resolve(&config.source.conf).await.unwrap();
    assert!(matches!(
        meraki_result(&conf, "meraki-shared"),
        TransformResult::Continue
    ));
    assert!(matches!(
        meraki_result(&conf, "someone-elses"),
        TransformResult::Drop
    ));
    assert!(matches!(
        meraki_result(&SourceConf::default(), "meraki-shared"),
        TransformResult::Drop
    ));
}

/// A plain `secret` stays refused, at validation and again where it is resolved.
#[tokio::test]
async fn a_plain_meraki_secret_is_refused() {
    let yaml = format!(
        "source:\n  name: {MERAKI_EVENTS}\n  topics: [in]\n  group_id: g\n  \
         brokers: [b:9092]\n  conf:\n    secret: meraki-shared\nsink:\n  topic: out\n"
    );
    let config: Config =
        scalo::yaml::from_str(&yaml, "config.yaml", scalo::yaml::Profile::Config).unwrap();
    let refused = config.validate().expect_err("a plain secret is refused");
    assert!(
        refused
            .to_string()
            .contains("source.conf.secret names a secret")
    );
    assert!(!refused.to_string().contains("meraki-shared"));
    let refused = SourceConf::resolve(&config.source.conf).await.unwrap_err();
    assert!(!refused.to_string().contains("meraki-shared"));
}
