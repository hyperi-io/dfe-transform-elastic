// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! The event time comes out of the source's own line, with no shipper stamp to
//! hide its absence.

use dfe_runtime::Transform;
use dfe_transforms::filebeat::{
    checkpoint, cisco_ios, falco_alerts, jamf_compliance_reporter_log, postgresql_log, squid_log,
};
use serde_json::{Value, json};

use crate::script_effects::check;

const TIME: &str = "@timestamp";

#[test]
fn squid_stamps_the_time_its_log_line_carries() {
    let line = |at: &str| {
        json!({ "message": format!(
            "{at}   5006 192.0.2.1 TCP_MISS/200 19763 CONNECT example.com:443 user DIRECT/198.51.100.2 -"
        ) })
    };
    check(
        &squid_log::default::Default,
        vec![
            (
                "milliseconds",
                line("1767225600.049"),
                TIME,
                json!("2026-01-01T00:00:00.049Z"),
            ),
            (
                "before the shipper read it",
                {
                    let mut event = line("1767225600.049");
                    event[TIME] = json!("2026-01-02T00:00:00.000Z");
                    event
                },
                TIME,
                json!("2026-01-01T00:00:00.049Z"),
            ),
        ],
    );
}

#[test]
fn checkpoint_stamps_the_time_the_firewall_names() {
    let line = |fields: &str| {
        json!({ "message": format!(
            "<134>1 2026-01-01T09:00:00Z fw1 CheckPoint 1930 - [action:\"Accept\"; {fields}]"
        ) })
    };
    let seconds = "time:\"1767225600\"";
    let in_zone = |zone: &str, fields: &str| {
        let mut event = line(fields);
        let message = event["message"].as_str().expect("a line");
        event["message"] = json!(message.replace("Z fw1", " fw1"));
        event["_conf"] = json!({ "tz_offset": zone });
        event
    };
    check(
        &checkpoint::default::Default,
        vec![
            (
                "epoch seconds",
                line(seconds),
                TIME,
                json!("2026-01-01T00:00:00.000Z"),
            ),
            (
                "epoch milliseconds",
                line("time:\"1767225600500\""),
                TIME,
                json!("2026-01-01T00:00:00.500Z"),
            ),
            (
                "ISO 8601 with a zone",
                line("time:\"2026-01-01T10:00:00+10:00\""),
                TIME,
                json!("2026-01-01T00:00:00.000Z"),
            ),
            (
                "ISO 8601 with no offset",
                in_zone("+10:00", "time:\"2026-01-01T10:00:00\""),
                TIME,
                json!("2026-01-01T00:00:00.000Z"),
            ),
            (
                "with one, whatever the operator's zone",
                in_zone("Nowhere", "time:\"2026-01-01T10:00:00+10:00\""),
                TIME,
                json!("2026-01-01T00:00:00.000Z"),
            ),
            (
                "the earliest across zones",
                in_zone(
                    "+10:00",
                    "time:\"2026-01-01T10:00:30\"; time:\"2026-01-01T00:00:10Z\"",
                ),
                TIME,
                json!("2026-01-01T00:00:10.000Z"),
            ),
            (
                "the earliest of several",
                line("time:\"1767225660\"; time:\"1767225600\""),
                TIME,
                json!("2026-01-01T00:00:00.000Z"),
            ),
            (
                "every one of several",
                line("time:\"1767225660\"; time:\"1767225600\""),
                "checkpoint.time",
                json!(["2026-01-01T00:01:00.000Z", "2026-01-01T00:00:00.000Z"]),
            ),
            (
                "a time it can't read",
                line("time:\"noon\""),
                "error.message",
                json!(["fail-checkpoint_time_conversion_script"]),
            ),
        ],
    );
}

#[test]
fn jamf_audit_events_stamp_the_time_in_their_header() {
    let event = |header: Value| {
        let mut held = json!({ "event_name": "AUE_ACCEPT", "event_id": 33 });
        for (key, value) in header.as_object().expect("a header") {
            held[key] = value.clone();
        }
        json!({ "message": json!({ "header": held }).to_string() })
    };
    let seconds = 1_767_225_600;
    check(
        &jamf_compliance_reporter_log::default::Default,
        vec![
            (
                "with an offset",
                event(json!({ "time_seconds_epoch": seconds, "time_milliseconds_offset": 281 })),
                TIME,
                json!("2026-01-01T00:00:00.281Z"),
            ),
            (
                "with none",
                event(json!({ "time_seconds_epoch": seconds })),
                TIME,
                json!("2026-01-01T00:00:00.000Z"),
            ),
            (
                "no time at all",
                event(json!({ "time_seconds_epoch": 0 })),
                TIME,
                Value::Null,
            ),
        ],
    );
}

/// The zone a line names, whether the operator maps it, and the event's time.
fn in_the_zone_the_line_names(
    transform: &dyn Transform,
    line: impl Fn(&str) -> String,
    zone_free: &str,
) {
    let plain = |zone: &str| json!({ "message": line(zone) });
    let mapped = |zone: &str| {
        let mut event = plain(zone);
        event["_conf"] = json!({ "tz_map": [
            { "tz_short": "XYZ", "tz_long": "Asia/Kolkata" },
            { "tz_short": "CEST", "tz_long": "America/New_York" },
            { "tz_short": "IST", "tz_long": "Asia/Jerusalem" },
            { "tz_short": "ABC", "tz_long": "CET" },
            { "tz_short": "BAD", "tz_long": "Invalid/Zone" },
            { "tz_short": "PST", "tz_long": "" },
            { "tz_short": "MST", "tz_long": "local" },
        ] });
        event
    };
    let mut shipped = plain("XYZ");
    shipped[TIME] = json!("2026-07-02T00:00:00.000Z");
    let at = |offset: &str| json!(format!("2026-07-01T10:00:00.500{offset}"));
    check(
        transform,
        vec![
            ("UTC", plain("UTC"), TIME, at("Z")),
            ("an abbreviation", plain("CEST"), TIME, at("+02:00")),
            ("one with no summer time", plain("SAST"), TIME, at("+02:00")),
            ("standard time in July", plain("CST"), TIME, at("-06:00")),
            ("the Atlantic", plain("AST"), TIME, at("-04:00")),
            ("Newfoundland", plain("NST"), TIME, at("-03:30")),
            ("one of several zones", plain("IST"), TIME, Value::Null),
            ("another", plain("SST"), TIME, Value::Null),
            (
                "the one the operator names",
                mapped("IST"),
                TIME,
                at("+03:00"),
            ),
            ("in lower case", mapped("xyz"), TIME, at("+05:30")),
            ("a short tzdb name", mapped("ABC"), TIME, at("+02:00")),
            ("a name nobody has", mapped("BAD"), TIME, Value::Null),
            (
                "and the reason",
                mapped("BAD"),
                "error.message",
                json!(["unknown time zone [Invalid/Zone]"]),
            ),
            ("an empty name", mapped("PST"), TIME, at("-08:00")),
            ("a name of local", mapped("MST"), TIME, at("-07:00")),
            (
                "the operator's name for it",
                mapped("XYZ"),
                TIME,
                at("+05:30"),
            ),
            (
                "the operator's name first",
                mapped("CEST"),
                TIME,
                at("-04:00"),
            ),
            (
                "one the operator left out",
                mapped("PDT"),
                TIME,
                at("-07:00"),
            ),
            ("a zone nobody knows", plain("XYZ"), TIME, Value::Null),
            (
                "the shipper's own time then",
                shipped.clone(),
                TIME,
                json!("2026-07-02T00:00:00.000Z"),
            ),
            (
                "the reason",
                plain("XYZ"),
                "error.message",
                json!(["unknown time zone [XYZ]"]),
            ),
            (
                "the rest of the line",
                plain("XYZ"),
                "message",
                json!(zone_free),
            ),
        ],
    );
}

#[test]
fn postgresql_reads_its_time_in_the_zone_the_line_names() {
    in_the_zone_the_line_names(
        &postgresql_log::default::Default,
        |zone| format!("2026-07-01 10:00:00.500 {zone} [42] LOG:  ready"),
        "ready",
    );
    check(
        &postgresql_log::default::Default,
        vec![(
            "an offset",
            json!({ "message": "2026-07-01 10:00:00.500 +03 [42] LOG:  ready" }),
            TIME,
            json!("2026-07-01T10:00:00.500+03:00"),
        )],
    );
}

#[test]
fn cisco_ios_reads_its_time_in_the_zone_the_line_names() {
    let line = |time: &str| {
        format!(
            "<189>2360957: Jul  1 2026 10:00:00.500{time}: %SYS-5-CONFIG_I: Configured by admin"
        )
    };
    let set = |zone: &str| json!({ "message": line(""), "_conf": { "tz_offset": zone } });
    let offset = set("+10:00");
    let at = |offset: &str| json!(format!("2026-07-01T10:00:00.500{offset}"));
    check(
        &cisco_ios::default::Default,
        vec![
            (
                "lower case",
                json!({ "message": line(" mdt") }),
                TIME,
                json!("2026-07-01T10:00:00.500-06:00"),
            ),
            (
                "none",
                json!({ "message": line("") }),
                TIME,
                json!("2026-07-01T10:00:00.500Z"),
            ),
            ("the operator's CET", set("CET"), TIME, at("+02:00")),
            ("the operator's NZ", set("NZ"), TIME, at("+12:00")),
            ("the operator's PRC", set("PRC"), TIME, at("+08:00")),
            ("the operator's ROK", set("ROK"), TIME, at("+09:00")),
            ("the operator's Iran", set("Iran"), TIME, at("+03:30")),
            ("an empty one", set(""), TIME, at("Z")),
            ("a local one", set("local"), TIME, at("Z")),
            ("one nobody has", set("Nowhere"), TIME, Value::Null),
            (
                "the line after it",
                set("Nowhere"),
                "event.code",
                json!("CONFIG_I"),
            ),
            (
                "a long zone nobody knows",
                json!({ "message": line(" METDST") }),
                "error.message",
                json!(["unknown time zone [METDST]"]),
            ),
            (
                "the line after that",
                json!({ "message": line(" EST-5") }),
                "event.code",
                json!("CONFIG_I"),
            ),
            (
                "the operator's offset",
                offset.clone(),
                TIME,
                json!("2026-07-01T10:00:00.500+10:00"),
            ),
            (
                "kept on the event",
                offset,
                "event.timezone",
                json!("+10:00"),
            ),
        ],
    );
    in_the_zone_the_line_names(
        &cisco_ios::default::Default,
        |zone| line(&format!(" {zone}")),
        "Configured by admin",
    );
}

#[test]
fn a_line_with_no_year_keeps_the_one_it_was_written_in() {
    assert!(dfe_runtime::event::pin_ingest_instant(
        "2025-12-31T20:00:00.000000000Z"
    ));
    let line = |time: &str| {
        json!({ "message": format!(
            "<189>2360957: {time}: %SYS-5-CONFIG_I: Configured by admin"
        ) })
    };
    check(
        &cisco_ios::default::Default,
        vec![
            (
                "the last of the old year",
                line("Dec 31 19:59:59"),
                TIME,
                json!("2025-12-31T19:59:59.000Z"),
            ),
            (
                "the new year, where it has begun",
                line("Jan  1 06:59:59 AEDT"),
                TIME,
                json!("2026-01-01T06:59:59.000+11:00"),
            ),
        ],
    );
}

#[test]
fn falco_stamps_the_time_of_the_kernel_event() {
    let alert = |fields: Value| {
        json!({ "message": json!({
            "priority": "Notice",
            "rule": "Terminal shell in container",
            "time": "2026-01-01T00:00:09.123456789Z",
            "output_fields": fields,
        }).to_string() })
    };
    let nanos = 1_767_225_600_089_890_892_i64;
    let at = || json!("2026-01-01T00:00:00.089Z");
    check(
        &falco_alerts::default::Default,
        vec![
            (
                "nanoseconds",
                alert(json!({ "evt.time.iso8601": nanos })),
                TIME,
                at(),
            ),
            (
                "ISO 8601 to the nanosecond",
                alert(json!({ "evt.time.iso8601": "2026-01-01T00:00:00.089890892+0000" })),
                TIME,
                at(),
            ),
            (
                "the raw time",
                alert(json!({ "evt.time.rawtime": nanos })),
                TIME,
                at(),
            ),
            (
                "a bare time",
                alert(json!({ "evt.time": nanos })),
                TIME,
                at(),
            ),
            (
                "the alert's own time without one",
                alert(json!({ "container.id": "host" })),
                TIME,
                json!("2026-01-01T00:00:09.123Z"),
            ),
        ],
    );
}
