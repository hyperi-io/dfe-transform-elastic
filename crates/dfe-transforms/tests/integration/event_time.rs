// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! The event time comes out of the source's own line, with no shipper stamp to
//! hide its absence, and what `proofpoint_tap` reads beside it.

use dfe_runtime::Transform;
use dfe_transforms::filebeat::{
    checkpoint, cisco_aironet_log, cisco_ios, cisco_nexus, citrix_adc_log, citrix_waf_log,
    falco_alerts, jamf_compliance_reporter_log, postgresql_log, proofpoint_essentials_threat,
    proofpoint_tap_clicks_blocked, proofpoint_tap_clicks_permitted, proofpoint_tap_message_blocked,
    proofpoint_tap_message_delivered, slack_audit, squid_log,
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
                    "time:\"2026-01-01T10:00:05\"; time:\"2026-01-01T00:00:10Z\"",
                ),
                TIME,
                json!("2026-01-01T00:00:05.000Z"),
            ),
            (
                "the earliest of several",
                line("time:\"1767225660\"; time:\"1767225600\""),
                TIME,
                json!("2026-01-01T00:00:00.000Z"),
            ),
            (
                "the earliest first",
                line("time:\"1767225600\"; time:\"1767225660\""),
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
            (
                "the header's time then",
                line("time:\"noon\""),
                TIME,
                json!("2026-01-01T09:00:00.000Z"),
            ),
            (
                "and the time as sent",
                line("time:\"noon\""),
                "checkpoint.time",
                json!("noon"),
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
    fraction: &str,
    (rest, zone_free): (&str, &str),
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
    let at = |offset: &str| json!(format!("2026-07-01T10:00:00.{fraction}{offset}"));
    check(
        transform,
        vec![
            ("UTC", plain("UTC"), TIME, at("Z")),
            ("an abbreviation", plain("CEST"), TIME, at("+02:00")),
            ("one with no summer time", plain("SAST"), TIME, at("+02:00")),
            ("central Africa", plain("CAT"), TIME, at("+02:00")),
            ("east Africa", plain("EAT"), TIME, at("+03:00")),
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
            ("the rest of the line", plain("XYZ"), rest, json!(zone_free)),
        ],
    );
}

#[test]
fn postgresql_reads_its_time_in_the_zone_the_line_names() {
    in_the_zone_the_line_names(
        &postgresql_log::default::Default,
        |zone| format!("2026-07-01 10:00:00.500 {zone} [42] LOG:  ready"),
        "500",
        ("message", "ready"),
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
        "500",
        ("message", "Configured by admin"),
    );
}

#[test]
fn cisco_and_citrix_lines_are_dated_in_the_zone_they_name() {
    in_the_zone_the_line_names(
        &cisco_aironet_log::default::Default,
        |zone| {
            format!(
                "<189>ap1: *spam: Jul  1 2026 10:00:00.500 {zone}: %SYS-5-CONFIG_I: Configured by admin"
            )
        },
        "500",
        ("message", "Configured by admin"),
    );
    in_the_zone_the_line_names(
        &cisco_nexus::default::Default,
        |zone| {
            format!(
                "<189>nx-syn-01: 2026 Jul  1 10:00:00.500 {zone}: %SYS-5-CONFIG_I: Configured by admin"
            )
        },
        "500",
        ("message", "Configured by admin"),
    );
    let citrix = |zone: &str| {
        format!(
            "<134> 07/01/2026:10:00:00 {zone} ns1 0-PPE-0 : default GUI CMD_EXECUTED 42 0 :  \"ready\""
        )
    };
    let id = ("event.id", "42");
    in_the_zone_the_line_names(&citrix_adc_log::default::Default, citrix, "000", id);
    in_the_zone_the_line_names(&citrix_waf_log::default::Default, citrix, "000", id);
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
fn proofpoint_stamps_the_later_of_a_click_and_its_threat() {
    let click = |clicked: &str, found: &str| {
        json!({ "message": json!({
            "event_type": "clicks_permitted", "clickTime": clicked, "threatTime": found,
        }).to_string() })
    };
    let (early, late) = ("2026-01-01T00:00:00.000Z", "2026-01-02T00:00:00.000Z");
    let cases = || {
        vec![
            ("the threat later", click(early, late), TIME, json!(late)),
            ("the click later", click(late, early), TIME, json!(late)),
            ("no threat time", click(early, ""), TIME, json!(early)),
        ]
    };
    check(&proofpoint_essentials_threat::default::Default, cases());
    check(&proofpoint_tap_clicks_blocked::default::Default, cases());
    check(&proofpoint_tap_clicks_permitted::default::Default, cases());
}

#[test]
fn proofpoint_stamps_the_latest_of_a_message_and_its_threats() {
    let day = |day: u8| format!("2026-01-0{day}T00:00:00.000Z");
    let message = |sent: u8, found: &[u8]| {
        let threats: Vec<_> = found
            .iter()
            .map(|at| json!({ "threatTime": day(*at) }))
            .collect();
        json!({ "message": json!({
            "event_type": "messages_blocked", "messageTime": day(sent), "threatsInfoMap": threats,
        }).to_string() })
    };
    let cases = || {
        vec![
            ("one threat", message(1, &[2]), TIME, json!(day(2))),
            ("the latest first", message(1, &[3, 2]), TIME, json!(day(3))),
            ("the latest last", message(1, &[2, 3]), TIME, json!(day(3))),
            ("the message last", message(4, &[2, 3]), TIME, json!(day(4))),
            ("no threats", message(1, &[]), TIME, json!(day(1))),
        ]
    };
    check(&proofpoint_essentials_threat::default::Default, cases());
    check(&proofpoint_tap_message_blocked::default::Default, cases());
    check(&proofpoint_tap_message_delivered::default::Default, cases());
}

#[test]
fn proofpoint_tap_relates_the_threats_that_are_hashes() {
    let hash = "AB".repeat(32);
    let threats = |threats: &[&str]| {
        let threats: Vec<_> = threats
            .iter()
            .map(|threat| json!({ "threat": threat }))
            .collect();
        json!({ "message": json!({
            "messageTime": "2026-01-01T00:00:00.000Z", "threatsInfoMap": threats,
        }).to_string() })
    };
    let related = "related.hash";
    let cases = || {
        vec![
            (
                "once, in lower case",
                threats(&[&hash, "https://example.com", &hash]),
                related,
                json!([hash.to_lowercase()]),
            ),
            (
                "64 characters that aren't hexadecimal",
                threats(&[&"xy".repeat(32)]),
                related,
                Value::Null,
            ),
        ]
    };
    check(&proofpoint_tap_message_blocked::default::Default, cases());
    check(&proofpoint_tap_message_delivered::default::Default, cases());
}

#[test]
fn slack_stamps_the_time_of_the_action() {
    let action = |at: i64| {
        json!({ "message": json!({
            "action": "anomaly", "date_create": 1_767_312_000, "details": { "action_timestamp": at },
        }).to_string() })
    };
    check(
        &slack_audit::default::Default,
        vec![
            (
                "microseconds",
                action(1_767_225_600_345_113),
                TIME,
                json!("2026-01-01T00:00:00.345113Z"),
            ),
            (
                "microseconds, once",
                action(1_767_225_600_345_113),
                "slack.audit.details.action_timestamp",
                Value::Null,
            ),
            (
                "milliseconds",
                action(1_767_225_600_345),
                TIME,
                json!("2026-01-01T00:00:00.345Z"),
            ),
            (
                "a time past the year 9999, and the record's own then",
                action(253_402_300_800_000_000),
                TIME,
                json!("2026-01-02T00:00:00.000Z"),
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
