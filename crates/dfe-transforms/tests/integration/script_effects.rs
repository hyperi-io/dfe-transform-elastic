// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! What a pipeline script writes, read off the event its whole transform emits.
//!
//! Most of these need a setting no recorded sample carries, so the corpus never
//! reaches them.

use dfe_runtime::{Event, Transform, TransformResult};
use dfe_transforms::filebeat::{
    self, cisco_asa, cisco_ftd, elasticsearch_server, microsoft_exchange_online_message_trace_log,
    okta, sysmon_linux_log, ti_anomali_threatstream, ti_cif3_feed, ti_crowdstrike_intel,
    ti_otx_pulses_subscribed,
};
use serde_json::{Value, json};

/// Every case whose event does not hold `expected` at `path`, null being no field at all.
pub(crate) fn check(transform: &dyn Transform, cases: Vec<(&str, Value, &str, Value)>) {
    let wrong: Vec<_> = cases
        .into_iter()
        .filter_map(|(case, input, path, expected)| {
            let mut event = Event::new(input);
            let outcome = transform
                .transform(&mut event)
                .expect("the transform handles its own failures");
            assert_eq!(outcome, TransformResult::Continue, "{case}");
            let held = event.get(path);
            (held != Some(&expected).filter(|expected| !expected.is_null()))
                .then(|| format!("{case}: {path} is {held:?}, not {expected}\n{event:?}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn cisco_asa_decodes_the_ftd_security_events_it_receives() {
    let pairs = "AccessControlRuleAction: Allow, SrcIP: 192.0.2.1, DstIP: 198.51.100.2, \
                 SrcPort: 40000, DstPort: 443, Protocol: tcp, ACPolicy: Default";
    let event = |rest: &str| json!({ "message": format!("Jan 01 2026 00:00:00 fw1 {rest}") });
    let start = || event(&format!("%FTD-1-430002: {pairs}"));
    let undated = || event(&format!("SFIMS: {pairs}"));
    let start_as = |user: &str| event(&format!("%FTD-1-430002: {pairs}, User: {user}"));
    let (action, code) = ("event.action", "event.code");
    check(
        &cisco_asa::default::Default,
        vec![
            ("the source", start(), "source.ip", json!("192.0.2.1")),
            (
                "the destination port",
                start(),
                "destination.port",
                json!(443),
            ),
            (
                "the policy",
                start(),
                "cisco.asa.security.ac_policy",
                json!("Default"),
            ),
            ("the action", start(), action, json!("connection-started")),
            (
                "no id before FTD 6.3",
                undated(),
                "source.ip",
                json!("192.0.2.1"),
            ),
            ("the id its keys vote for", undated(), code, json!("430002")),
            (
                "a named user",
                start_as("alice"),
                "user.name",
                json!("alice"),
            ),
            (
                "no user",
                start_as("No Authentication Required"),
                "user.name",
                Value::Null,
            ),
            (
                "no user id",
                start_as("No Authentication Required"),
                "user.id",
                Value::Null,
            ),
            (
                "a user it can't find",
                start_as("Not Found"),
                "related.user",
                Value::Null,
            ),
            (
                "a tunnel with no user",
                event(
                    "%ASA-6-602303: IPSEC: An outbound LAN-to-LAN SA (SPI= 0x1) between \
                     192.0.2.1 and 198.51.100.2 (user= Not Found) has been created.",
                ),
                "error",
                Value::Null,
            ),
            (
                "other text with a colon",
                event("sw01: Interface state: down, reason: unplugged"),
                "cisco.asa.security",
                Value::Null,
            ),
            (
                "a pair with no value",
                event("%FTD-1-430002: broken, SrcIP: 192.0.2.1, DstIP: 198.51.100.2"),
                "event.kind",
                json!("event"),
            ),
        ],
    );
    check(
        &cisco_ftd::default::Default,
        vec![(
            "a connection that shows no end",
            undated(),
            action,
            json!("connection-started"),
        )],
    );
}

#[test]
fn elasticsearch_brings_gc_times_to_milliseconds() {
    let gc = |took: &str, over: &str| {
        let message =
            format!("[gc][1234] overhead, spent [{took}] collecting in the last [{over}]");
        let line = json!({
            "@timestamp": "2026-01-01T00:00:00.000Z", "log.level": "INFO", "message": message,
            "event.dataset": "elasticsearch.server",
        });
        json!({ "message": line.to_string() })
    };
    let took = "elasticsearch.server.gc.collection_duration.ms";
    let over = "elasticsearch.server.gc.observation_duration.ms";
    check(
        &elasticsearch_server::default::Default,
        vec![
            ("milliseconds", gc("266ms", "1.5s"), took, json!(266)),
            ("seconds", gc("266ms", "1.5s"), over, json!(1500.0)),
            ("minutes", gc("30s", "1.5m"), over, json!(90000.0)),
            (
                "a unit it does not name",
                gc("30s", "1h"),
                over,
                Value::Null,
            ),
        ],
    );
}

#[test]
fn exchange_online_reads_direction_off_the_local_domains() {
    let mail = |from: &str, to: &str, local: Value| {
        let line = json!({
            "SenderAddress": format!("a@{from}"), "RecipientAddress": format!("b@{to}"),
            "Received": "2026-01-01T00:00:00.0000000", "Status": "Delivered",
            "MessageId": "<1@example.com>", "MessageTraceId": "1",
        });
        json!({ "message": line.to_string(), "_conf": { "local_domains": local } })
    };
    let (ours, theirs) = ("example.com", "example.net");
    let list = || json!(["example.org", "Example.COM"]);
    let path = "email.direction";
    check(
        &microsoft_exchange_online_message_trace_log::default::Default,
        vec![
            (
                "both ends",
                mail(ours, ours, list()),
                path,
                json!("internal"),
            ),
            (
                "neither end",
                mail(theirs, theirs, list()),
                path,
                json!("external"),
            ),
            (
                "the sender",
                mail(ours, theirs, list()),
                path,
                json!("outbound"),
            ),
            (
                "the recipient",
                mail(theirs, ours, list()),
                path,
                json!("inbound"),
            ),
            (
                "one domain, no list",
                mail(theirs, ours, json!(ours)),
                path,
                json!("inbound"),
            ),
        ],
    );
}

#[test]
fn okta_debug_keys_lose_their_spaces_and_dashes() {
    let line = json!({
        "published": "2026-01-01T00:00:00.000Z", "eventType": "user.session.start",
        "debugContext": { "debugData": {
            "Risk Level": "LOW",
            "Log-Only": { "Inner Key": 1 },
            "a-list": [{ "Row Key": 2 }, "left alone"],
        } },
    });
    let event =
        || json!({ "message": line.to_string(), "_conf": { "remove_flattened_debug": true } });
    check(
        &okta::default::Default,
        vec![
            (
                "a space",
                event(),
                "okta.debug_context.debug_data.Risk_Level",
                json!("LOW"),
            ),
            (
                "a map",
                event(),
                "okta.debug_context.debug_data.Log_Only",
                json!({ "Inner_Key": 1 }),
            ),
            (
                "a list",
                event(),
                "okta.debug_context.debug_data.a_list",
                json!([{ "Row_Key": 2 }, "left alone"]),
            ),
        ],
    );
}

#[test]
fn sysmon_linux_splits_both_command_lines() {
    let event = || {
        json!({ "winlog": {
            "channel": "Linux-Sysmon/Operational", "event_id": "1", "computer_name": "host-1",
            "time_created": "2026-01-01T00:00:00.000Z",
            "event_data": {
                "UtcTime": "2026-01-01 00:00:00.000", "Image": "/usr/bin/tar",
                "CommandLine": "tar -c \"my file\"", "ParentCommandLine": "bash -l",
            },
        } })
    };
    check(
        &sysmon_linux_log::default::Default,
        vec![
            (
                "args",
                event(),
                "process.args",
                json!(["tar", "-c", "my file"]),
            ),
            ("the count", event(), "process.args_count", json!(3)),
            (
                "the parent",
                event(),
                "process.parent.args",
                json!(["bash", "-l"]),
            ),
            (
                "the parent's count",
                event(),
                "process.parent.args_count",
                json!(2),
            ),
        ],
    );
}

const COMPLAINT: &str = "invalid ioc_expiration_duration: using default 90 days";

#[test]
fn an_anomali_indicator_expires_after_the_configured_lifetime() {
    let event = |span: &str| {
        json!({
            "json": {
                "added_at": "2026-01-01T00:00:00.500", "itype": "mal_ip", "srcip": "192.0.2.1",
                "id": 1, "value_type": "ip",
            },
            "_conf": { "ioc_expiration_duration": span },
        })
    };
    let path = "anomali.threatstream.deleted_at";
    check(
        &ti_anomali_threatstream::default::Default,
        vec![
            ("days", event("5d"), path, json!("2026-01-06T00:00:00.500Z")),
            (
                "hours",
                event("5h"),
                path,
                json!("2026-01-01T05:00:00.500Z"),
            ),
            (
                "minutes",
                event("5m"),
                path,
                json!("2026-01-01T00:05:00.500Z"),
            ),
            (
                "too long to add",
                event("99999999999999999d"),
                path,
                json!("2026-04-01T00:00:00.500Z"),
            ),
            (
                "past the year 9999",
                event("3000000000d"),
                path,
                json!("2026-04-01T00:00:00.500Z"),
            ),
            (
                "the longest in days",
                event("2900000d"),
                path,
                json!("9965-12-07T00:00:00.500Z"),
            ),
            (
                "the longest in hours",
                event("69600000h"),
                path,
                json!("9965-12-07T00:00:00.500Z"),
            ),
            (
                "the longest in minutes",
                event("4176000000m"),
                path,
                json!("9965-12-07T00:00:00.500Z"),
            ),
            (
                "a day too long",
                event("2900001d"),
                path,
                json!("2026-04-01T00:00:00.500Z"),
            ),
            (
                "an hour too long",
                event("69600001h"),
                path,
                json!("2026-04-01T00:00:00.500Z"),
            ),
            (
                "a minute too long",
                event("4176000001m"),
                path,
                json!("2026-04-01T00:00:00.500Z"),
            ),
            (
                "a negative one",
                event("-5d"),
                path,
                json!("2026-04-01T00:00:00.500Z"),
            ),
            (
                "an unknown unit",
                event("5y"),
                path,
                json!("2026-04-01T00:00:00.500Z"),
            ),
            (
                "no count",
                event("xd"),
                path,
                json!("2026-04-01T00:00:00.500Z"),
            ),
            (
                "the complaint",
                event("5y"),
                "error.message",
                json!([COMPLAINT]),
            ),
        ],
    );
}

#[test]
fn an_otx_indicator_expires_after_the_configured_lifetime() {
    let event = |span: &str| {
        let line = json!({
            "created": "2026-01-01T00:00:00", "expiration": null, "id": 1, "count": 1,
            "indicator": "192.0.2.1", "type": "IPv4",
        });
        json!({ "message": line.to_string(), "_conf": { "ioc_expiration_duration": span } })
    };
    let path = "otx.expiration";
    check(
        &ti_otx_pulses_subscribed::default::Default,
        vec![
            ("days", event("5d"), path, json!("2026-01-06T00:00:00.000Z")),
            (
                "too long to add",
                event("99999999999999999d"),
                path,
                json!("2026-04-01T00:00:00.000Z"),
            ),
            (
                "past the year 9999",
                event("3000000000d"),
                path,
                json!("2026-04-01T00:00:00.000Z"),
            ),
            (
                "a negative one",
                event("-5d"),
                path,
                json!("2026-04-01T00:00:00.000Z"),
            ),
            (
                "an unknown unit",
                event("5y"),
                path,
                json!("2026-04-01T00:00:00.000Z"),
            ),
        ],
    );
}

#[test]
fn a_crowdstrike_indicator_expires_after_the_configured_lifetime() {
    let event = |span: &str| {
        let line = json!({
            "id": "ip_address_192.0.2.1", "indicator": "192.0.2.1", "type": "ip_address",
            "last_updated": 1_767_225_600, "published_date": 1_767_225_600,
        });
        json!({ "message": line.to_string(), "_conf": { "ioc_expiration_duration": span } })
    };
    let path = "ti_crowdstrike.intel.deleted_at";
    check(
        &ti_crowdstrike_intel::default::Default,
        vec![
            ("days", event("5d"), path, json!("2026-01-06T00:00:00.000Z")),
            (
                "hours",
                event("5h"),
                path,
                json!("2026-01-01T05:00:00.000Z"),
            ),
            (
                "minutes",
                event("5m"),
                path,
                json!("2026-01-01T00:05:00.000Z"),
            ),
            (
                "too long to add",
                event("99999999999999999d"),
                path,
                json!("2026-04-01T00:00:00.000Z"),
            ),
            (
                "past the year 9999",
                event("3000000000d"),
                path,
                json!("2026-04-01T00:00:00.000Z"),
            ),
            (
                "a negative one",
                event("-5d"),
                path,
                json!("2026-04-01T00:00:00.000Z"),
            ),
            (
                "an unknown unit",
                event("5y"),
                path,
                json!("2026-04-01T00:00:00.000Z"),
            ),
            (
                "the complaint",
                event("5y"),
                "error.message",
                json!([COMPLAINT]),
            ),
        ],
    );
}

#[test]
fn a_cif3_indicator_needs_no_configured_lifetime() {
    let event = |conf: Value| {
        let line = json!({
            "indicator": "a@example.com", "itype": "email", "tlp": "white", "count": 1,
            "provider": "example.org", "confidence": 8.0, "uuid": "1", "rdata": "",
            "firsttime": "2026-01-01T00:00:00.000000Z", "lasttime": "2026-01-01T00:00:00.000000Z",
            "reporttime": "2026-01-01T00:00:00.000000Z", "tags": ["botnet"],
        });
        json!({ "message": line.to_string(), "_conf": conf })
    };
    let lasting = |span: &str| event(json!({ "ioc_expiration_duration": span }));
    let expiry = "cif3.deleted_at";
    check(
        &ti_cif3_feed::default::Default,
        vec![
            ("none", event(json!({})), "event.kind", json!("enrichment")),
            ("no complaint", event(json!({})), "error", Value::Null),
            ("no expiry", event(json!({})), expiry, Value::Null),
            (
                "days",
                lasting("5d"),
                expiry,
                json!("2026-01-06T00:00:00.000Z"),
            ),
            (
                "a negative one",
                lasting("-5d"),
                expiry,
                json!("2026-04-01T00:00:00.000Z"),
            ),
            (
                "the complaint",
                lasting("-5d"),
                "error.message",
                json!([COMPLAINT]),
            ),
        ],
    );
}

/// An event whose message is one JSON record.
#[expect(
    clippy::needless_pass_by_value,
    reason = "every case builds its own record"
)]
fn line(record: Value) -> Value {
    json!({ "message": record.to_string() })
}

#[test]
fn crowdstrike_names_the_user_the_file_and_the_hosts() {
    let file = |name: &str| {
        line(json!({
            "metadata": { "eventType": "DataProtectionDetectionSummaryEvent" },
            "event": { "Filename": name },
        }))
    };
    let extension = "file.extension";
    check(
        &filebeat::crowdstrike::default::Default,
        vec![
            ("upper case", file("Q3.PDF"), extension, json!("pdf")),
            ("two dots", file("a.tar.GZ"), extension, json!("gz")),
            ("no dot", file("README"), extension, Value::Null),
        ],
    );
    let user = |addresses: Value| line(json!({ "userEntity": { "emailAddresses": addresses } }));
    let two = json!(["a@example.com", "b@example.com"]);
    let email = "user.email";
    check(
        &filebeat::crowdstrike_identity_protection_timeline::default::Default,
        vec![
            ("the first", user(two), email, json!("a@example.com")),
            ("none", user(json!([])), email, Value::Null),
        ],
    );
    let alert = |name: &str| {
        let mut event = line(json!({
            "product": "ngsiem", "type": "correlation-detection", "user_names": ["alice", "bob"],
        }));
        event["user"] = json!({ "name": name });
        event
    };
    check(
        &filebeat::crowdstrike_alert::default::Default,
        vec![
            ("an empty name", alert(""), "user.name", json!("alice")),
            ("a name", alert("carol"), "user.name", json!("carol")),
        ],
    );
}

#[test]
fn a_threatq_indicator_says_when_it_expires_and_why() {
    let event = |span: &str, member: &str, value: &str| {
        let mut record = json!({ "id": 1, "updated_at": "2026-01-01 00:00:00" });
        record[member] = json!(value);
        let mut event = line(record);
        event["@timestamp"] = json!("2026-03-01T00:00:00.000Z");
        event["_conf"] = json!({ "ioc_expiration_duration": span });
        event
    };
    let active = |span: &str| event(span, "status", "Active");
    let expired = || event("10d", "status", "Expired");
    let due = || event("10d", "expires_at", "2026-02-01 00:00:00");
    let gone = || event("10d", "expired_at", "2026-01-15 00:00:00");
    let mut twice = line(json!({
        "id": 1, "updated_at": "2026-01-01 00:00:00",
        "expired_at": "2026-01-15 00:00:00", "expires_at": "2026-02-01 00:00:00",
    }));
    twice["_conf"] = json!({ "ioc_expiration_duration": "10d" });
    let (expiry, reason) = ("threatq.ioc_expired_at", "threatq.ioc_expiration_reason");
    let day = |date: &str| json!(format!("2026-{date}T00:00:00.000Z"));
    let setting = "Expiration set by Elastic from the integration's parameter \
                   `IOC Expiration Duration`";
    let status = "Expiration set by Elastic when threatq.status is 'Expired'";
    let theirs = "Expiration set by ThreatQ from expires_at field";
    let past = "Expiration set by ThreatQ from expired_at field";
    check(
        &filebeat::ti_threatq_threat::default::Default,
        vec![
            ("the setting", active("10d"), expiry, day("01-11")),
            (
                "the setting's reason",
                active("10d"),
                reason,
                json!(setting),
            ),
            ("a unit it can't read", active("10w"), expiry, day("04-01")),
            ("already expired", expired(), expiry, day("01-01")),
            ("the status as reason", expired(), reason, json!(status)),
            ("ThreatQ's own", due(), expiry, day("02-01")),
            ("ThreatQ's reason", due(), reason, json!(theirs)),
            ("one that has expired", gone(), expiry, day("01-15")),
            ("and why", gone(), reason, json!(past)),
            ("both of its dates", twice, reason, json!(past)),
            (
                "the complaint",
                active("10w"),
                "error.message",
                json!([COMPLAINT]),
            ),
        ],
    );
}

#[test]
fn a_defender_assessment_is_created_at_its_later_date() {
    let event = |evaluated: Option<&str>, changed: Option<&str>| {
        line(json!({ "id": "/a", "properties": { "status": {
            "code": "Healthy", "firstEvaluationDate": evaluated, "statusChangeDate": changed,
        } } }))
    };
    let (january, february) = (Some("2026-01-01T00:00:00Z"), Some("2026-02-01T00:00:00Z"));
    let created = "event.created";
    check(
        &filebeat::microsoft_defender_cloud_assessment::default::Default,
        vec![
            (
                "changed later",
                event(january, february),
                created,
                json!("2026-02-01T00:00:00.000Z"),
            ),
            (
                "evaluated later",
                event(february, january),
                created,
                json!("2026-02-01T00:00:00.000Z"),
            ),
            (
                "evaluated only",
                event(january, None),
                created,
                json!("2026-01-01T00:00:00.000Z"),
            ),
            (
                "changed only",
                event(None, january),
                created,
                json!("2026-01-01T00:00:00.000Z"),
            ),
        ],
    );
}

#[test]
fn a_sysmon_qword_keeps_its_high_half() {
    let event = |channel: &str, halves: &str| {
        json!({ "winlog": {
            "channel": channel, "event_id": "13", "computer_name": "host-1",
            "time_created": "2026-01-01T00:00:00.000Z",
            "event_data": {
                "UtcTime": "2026-01-01 00:00:00.000", "EventType": "SetValue",
                "TargetObject": r"HKLM\System\Setup\Size",
                "Details": format!("QWORD ({halves})"),
            },
        } })
    };
    let path = "registry.data.strings";
    let cases = |channel: &str| {
        vec![
            (
                "both halves",
                event(channel, "0x00000001-0x00000002"),
                path,
                json!(["4294967298"]),
            ),
            (
                "the largest",
                event(channel, "0xFFFFFFFF-0xFFFFFFFF"),
                path,
                json!(["18446744073709551615"]),
            ),
        ]
    };
    check(
        &sysmon_linux_log::default::Default,
        cases("Linux-Sysmon/Operational"),
    );
    check(
        &filebeat::windows_sysmon_operational::default::Default,
        cases("Microsoft-Windows-Sysmon/Operational"),
    );
}

/// systemd escapes a `-` in a unit's file name as `\x2d`.
#[test]
fn a_linux_file_name_keeps_its_backslash() {
    let event = |path: &str| {
        json!({ "winlog": {
            "channel": "Linux-Sysmon/Operational", "event_id": "11", "computer_name": "host-1",
            "time_created": "2026-01-01T00:00:00.000Z",
            "event_data": { "UtcTime": "2026-01-01 00:00:00.000", "TargetFilename": path },
        } })
    };
    let unit = r"/run/systemd/by\x2dlabel.swap";
    check(
        &sysmon_linux_log::default::Default,
        vec![
            ("name", event(unit), "file.name", json!(r"by\x2dlabel.swap")),
            (
                "directory",
                event(unit),
                "file.directory",
                json!("/run/systemd"),
            ),
            ("root", event("/initrd"), "file.directory", json!("/")),
        ],
    );
}

#[test]
fn a_panw_file_is_named_from_either_kind_of_path() {
    let event = |path: &str| {
        let columns = format!("192.0.2.1,198.51.100.2{},{path}", ",".repeat(22));
        json!({ "message": columns, "panw": { "panos": { "sub_type": "file" } } })
    };
    let name = "file.name";
    check(
        &filebeat::panw::threat::Threat,
        vec![
            ("windows", event(r"C:\tmp\b.exe"), name, json!("b.exe")),
            ("unix", event("/tmp/b.sh"), name, json!("b.sh")),
        ],
    );
}

#[test]
fn a_sentinel_one_process_keeps_its_container_image() {
    let image = "registry.example.com/app:1";
    let event = line(json!({
        "event.category": "process", "event.type": "Process Creation",
        "k8sCluster.containerImage": image, "k8sCluster.containerImage.sha256": "ab",
    }));
    check(
        &filebeat::sentinel_one_cloud_funnel_event::default::Default,
        vec![("the image", event, "container.image.name", json!(image))],
    );
}

#[test]
fn cisco_asa_reads_the_message_inside_a_repeated_one() {
    let event = || {
        json!({ "message": "Jan 01 2026 00:00:00 fw1 %ASA-2-106017: message repeated 5 times: \
             [ Deny IP due to Land Attack from 192.0.2.1 to 192.0.2.1]" })
    };
    let repeats = "cisco.asa.message_repeats";
    check(
        &cisco_asa::default::Default,
        vec![
            ("the source", event(), "source.ip", json!("192.0.2.1")),
            ("the count", event(), repeats, json!(5)),
        ],
    );
}

#[test]
fn okta_lists_risky_behaviours_without_the_flattened_copy() {
    let mut event = line(json!({
        "uuid": "1", "published": "2026-01-01T00:00:00.000Z",
        "debugContext": { "debugData": {
            "behaviors": "{New IP=POSITIVE, Velocity=NEGATIVE, New City=POSITIVE}",
        } },
    }));
    event["_conf"] = json!({ "remove_flattened_debug": true });
    check(
        &okta::default::Default,
        vec![(
            "two of three",
            event,
            "okta.debug_context.debug_data.risk_behaviors",
            json!(["New IP", "New City"]),
        )],
    );
}

#[test]
fn an_okta_event_type_picks_its_categories_and_tags() {
    let event = || line(json!({ "uuid": "1", "eventType": "zone.create" }));
    check(
        &okta::default::Default,
        vec![
            (
                "the category",
                event(),
                "event.category",
                json!(["configuration"]),
            ),
            ("the type", event(), "event.type", json!(["creation"])),
            ("the tag", event(), "tags", json!(["network-zone"])),
        ],
    );
}

#[test]
fn a_jamf_screen_sharing_session_ends_with_its_address_type() {
    let event = |code: Value| {
        line(
            json!({ "event_type": 1, "event": { "screensharing_detach": {
            "success": true, "source_address_type": code, "source_address": "192.0.2.1",
        } } }),
        )
    };
    let path = "jamf_protect.telemetry.source_address_type";
    check(
        &filebeat::jamf_protect_telemetry::default::Default,
        vec![
            ("a number", event(json!(2)), path, json!("IPv6")),
            ("a code it lacks", event(json!(9)), path, json!("Unknown")),
        ],
    );
}

#[test]
fn vertexai_renames_the_keys_of_the_prompt_too() {
    let event = || {
        json!({ "gcp": { "vertexai_logs": {
            "full_request": { "generationConfig": { "maxOutputTokens": 256 } },
            "full_response": { "modelVersion": "m" },
        } } })
    };
    check(
        &filebeat::gcp_vertexai_prompt_response_logs::default::Default,
        vec![
            (
                "the token limit",
                event(),
                "gcp.vertexai.prompt_response_logs.full_request.generation_config.max_output_tokens",
                json!(256),
            ),
            (
                "the response",
                event(),
                "gcp.vertexai.prompt_response_logs.full_response.model_version",
                json!("m"),
            ),
        ],
    );
}

#[test]
fn a_firewall_totals_one_direction_or_both() {
    let event = |member: &str, sent: i64| {
        let mut record = json!({ "class": "class com.untangle.uvm.app.SessionStatsEvent" });
        record["c2pBytes"] = json!(95);
        record[member] = json!(sent);
        json!({ "message": format!("<174>Jul  8 08:58:34 INFO  uvm[0]:  {record}") })
    };
    let total = "network.bytes";
    let mut counted = event("s2pBytes", 5);
    counted["source"] = json!({ "packets": 3 });
    counted["destination"] = json!({ "packets": 4 });
    check(
        &filebeat::arista_ngfw_log::default::Default,
        vec![
            ("both", event("s2pBytes", 5), total, json!(100)),
            ("sent alone", event("c2pBytes", 95), total, json!(95)),
            ("packets", counted, "network.packets", json!(7)),
        ],
    );
    let traffic = |counts: &str| {
        json!({ "message": format!(
            "<142>May 20 15:19:05 host-1 FVE000 (2026-01-10T09:49:17) firewall: \
             msg_id=\"3000-0151\" Allow 1-Trusted 0-External tcp 192.0.2.1 198.51.100.2 \
             53018 80 {counts} (HTTP-00)"
        ) })
    };
    let both = r#"sent_bytes="652" rcvd_bytes="423""#;
    let received = r#"rcvd_bytes="423""#;
    check(
        &filebeat::watchguard_firebox_log::default::Default,
        vec![
            ("watchguard, both", traffic(both), total, json!(1075)),
            ("watchguard, received", traffic(received), total, json!(423)),
        ],
    );
}

#[test]
fn a_tag_that_picks_cloud_metadata_goes_once_it_is_read() {
    let event = || json!({ "message": "{}", "tags": ["forwarded", "both"] });
    let kept = || json!(["forwarded", "provider_cloud_data"]);
    check(
        &filebeat::qualys_gav_asset::default::Default,
        vec![("gav", event(), "tags", kept())],
    );
    check(
        &filebeat::qualys_vmdr_asset_host_detection::default::Default,
        vec![("vmdr", event(), "tags", kept())],
    );
    let mut described = event();
    described["cloud"] = json!({ "provider": "aws" });
    check(
        &filebeat::teleport_audit::default::Default,
        vec![
            ("teleport", event(), "tags", kept()),
            (
                "teleport, with the agent's own metadata",
                described,
                "tags",
                json!(["forwarded", "elastic_cloud_data", "provider_cloud_data"]),
            ),
        ],
    );
}

#[test]
fn claude_code_keeps_the_event_as_it_arrived() {
    let raw = json!({ "attributes": { "elastic.preserve_original_event": "true" } });
    let (original, tags) = ("event.original", "tags");
    let mut ours = raw.clone();
    ours["_conf"] = json!({ "secret": "synthetic" });
    ours["_ingest"] = json!({ "timestamp": "2026-06-01T00:00:00Z" });
    let cases = || {
        vec![
            ("marked", raw.clone(), original, json!(raw.to_string())),
            (
                "with fields no sender wrote",
                ours.clone(),
                original,
                json!(raw.to_string()),
            ),
            (
                "the tag",
                raw.clone(),
                tags,
                json!(["preserve_original_event"]),
            ),
            ("not marked", json!({}), original, Value::Null),
        ]
    };
    check(&filebeat::claude_code_events::default::Default, cases());
    check(&filebeat::claude_cowork_events::default::Default, cases());
}

#[test]
fn a_vault_monitor_record_is_tagged_as_one() {
    let event = |tags: Value| {
        let mut event = line(json!({ "format": "elastic", "version": "1.0", "syslog": {
            "monitor_record": { "IsoTimestamp": "2026-10-15T00:00:00Z", "Hostname": "vault-1" },
        } }));
        event["tags"] = tags;
        event
    };
    let audit = json!(["forwarded", "cyberarkpas-audit"]);
    let monitor = json!(["forwarded", "cyberarkpas-monitor"]);
    let other = json!(["forwarded"]);
    check(
        &filebeat::cyberarkpas_monitor::default::Default,
        vec![
            ("the default tag", event(audit), "tags", monitor),
            ("no such tag", event(other.clone()), "tags", other),
        ],
    );
}

#[test]
fn a_dataminr_alert_keeps_where_it_happened() {
    let event = |coordinates: Value| {
        line(json!({ "alertId": "1", "estimatedEventLocation": {
            "name": "San Francisco", "coordinates": coordinates,
        } }))
    };
    let path = "source.geo.location";
    let place = json!({ "lat": 37.7749, "lon": -122.4194 });
    check(
        &filebeat::dataminr_pulse_alerts::default::Default,
        vec![
            ("a pair", event(json!([37.7749, -122.4194])), path, place),
            ("one number", event(json!([37.7749])), path, Value::Null),
        ],
    );
}

#[test]
fn an_okta_entity_keeps_the_event_as_it_arrived() {
    let entity = |kind: &str| {
        json!({
            kind: { "id": "1" }, "okta": { "id": "1" }, "tags": ["preserve_original_event"],
        })
    };
    let mut wrong = Vec::new();
    for kind in ["user", "device"] {
        let mut event = Event::new(entity(kind));
        let outcome = filebeat::entityanalytics_okta_entity::default::Default
            .transform(&mut event)
            .expect("the transform handles its own failures");
        assert_eq!(outcome, TransformResult::Continue, "{kind}");
        let original: Option<Value> = event
            .get_str("event.original")
            .and_then(|text| serde_json::from_str(text).ok());
        if original.is_none_or(|held| held["okta"] != json!({ "id": "1" })) {
            wrong.push(format!("{kind}: {event:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn a_secops_alert_places_each_address() {
    let event = |locations: Value| {
        line(json!({ "event": { "principal": { "ipGeoArtifact": locations } } }))
    };
    let at = |latitude: f64| {
        json!({ "ip": "192.0.2.1", "location": {
            "countryOrRegion": "United States",
            "regionCoordinates": { "latitude": latitude, "longitude": -122.5 },
        } })
    };
    let nowhere = json!({ "ip": "192.0.2.1", "location": { "countryOrRegion": "United States" } });
    let place = |latitude: f64| json!({ "lat": latitude, "lon": -122.5 });
    let path = "host.geo.location";
    check(
        &filebeat::google_secops_alert::default::Default,
        vec![
            (
                "two places",
                event(json!([at(37.5), nowhere, at(38.5)])),
                path,
                json!([place(37.5), place(38.5)]),
            ),
            ("no place", event(json!([nowhere])), path, Value::Null),
        ],
    );
}

#[test]
fn a_jamf_alert_keeps_its_text_and_its_facts_tags() {
    let alert = json!({ "input": { "match": { "facts": [{ "tags": ["Visibility", "T1547"] }] } } });
    let event = |tags: Value| json!({ "jamf_protect": { "alerts": alert }, "tags": tags });
    let kept = event(json!(["preserve_original_event", "T1547"]));
    let untagged = event(Value::Null);
    let original = json!(alert.to_string());
    let both = json!(["preserve_original_event", "T1547", "Visibility"]);
    check(
        &filebeat::jamf_protect_alerts::default::Default,
        vec![
            ("the text", kept.clone(), "event.original", original),
            ("both lists", kept, "tags", both),
            (
                "no tags of its own",
                untagged,
                "tags",
                json!(["Visibility", "T1547"]),
            ),
        ],
    );
}

#[test]
fn an_ingress_error_is_dated_from_its_line() {
    let event = |line: &str, zone: Value, read: &str| {
        json!({
            "@timestamp": read, "event": { "timezone": zone },
            "message": format!("E{line}.816036       8 config.go:489] no such file"),
        })
    };
    let december = |zone: &str| event("1231 23:15:13", json!(zone), "2027-01-01T00:00:05.000Z");
    let unzoned = event("1231 23:15:13", Value::Null, "2027-01-01T00:00:05.000Z");
    let unread = event(
        "1231 23:15:13",
        json!("Nowhere"),
        "2027-01-01T00:00:05.000Z",
    );
    let path = "@timestamp";
    check(
        &filebeat::nginx_ingress_controller_error::default::Default,
        vec![
            (
                "last year's",
                december("UTC"),
                path,
                json!("2026-12-31T23:15:13.816Z"),
            ),
            (
                "an offset",
                december("+11:00"),
                path,
                json!("2026-12-31T23:15:13.816+11:00"),
            ),
            (
                "this year's",
                event("0601 10:00:00", json!("UTC"), "2027-06-01T10:00:05.000Z"),
                path,
                json!("2027-06-01T10:00:00.816Z"),
            ),
            ("no zone", unzoned.clone(), path, Value::Null),
            (
                "no zone, and why",
                unzoned.clone(),
                "error.message",
                json!(["can't read the line's time in time zone []"]),
            ),
            (
                "nothing left behind",
                unzoned,
                "timestamp_month",
                Value::Null,
            ),
            ("no such zone", unread, path, Value::Null),
        ],
    );
}

#[test]
fn a_kafka_metric_set_is_fingerprinted() {
    let event = json!({ "kafka": { "topic": { "net": { "in": 1 }, "name": "t" } } });
    let topic = &filebeat::kafka_topic::default::Default;
    let expected = json!("SDr6dGpzV80I7P99pfUBxjoCdDk=");
    let path = "kafka.topic.metric_fingerprint";
    check(
        topic,
        vec![
            ("the names", event.clone(), path, expected),
            ("no error", event, "error", Value::Null),
        ],
    );
}

#[test]
fn an_envoy_line_that_is_no_access_log_is_an_error() {
    let event = || json!({ "message": "ACCESS nothing else" });
    check(
        &filebeat::envoyproxy_log::default::Default,
        vec![
            ("the kind", event(), "event.kind", json!("pipeline_error")),
            ("nothing left behind", event(), "temp_message", Value::Null),
        ],
    );
}

#[test]
fn a_fortinet_time_is_read_in_the_mapped_zone() {
    let line = "<190>date=2026-01-01 time=10:00:00 devname=\"fw1\" type=\"traffic\" tz=\"AEST\"";
    let rows = json!([{ "tz_match_value": "AEST", "tz_replace_value": "Australia/Brisbane" }]);
    let event = || json!({ "message": line, "_conf": { "tz_map": rows } });
    check(
        &filebeat::fortinet::default::Default,
        vec![
            (
                "the time",
                event(),
                "@timestamp",
                json!("2026-01-01T10:00:00.000+10:00"),
            ),
            (
                "the zone",
                event(),
                "event.timezone",
                json!("Australia/Brisbane"),
            ),
        ],
    );
}

#[test]
fn a_panw_url_log_reads_past_its_http_headers() {
    let event =
        json!({ "message": r#"a,b,Host:"x, y"; ,c"#, "panw": { "panos": { "sub_type": "url" } } });
    let quoted = json!(r#"a,b,"Host:""x, y""; ",c"#);
    check(
        &filebeat::panw::threat::Threat,
        vec![("one column", event, "message", quoted)],
    );
}

#[test]
fn a_cortex_event_names_the_host_in_full() {
    let event = |host: &str, domain: &str| {
        line(json!({ "host_metadata_hostname": host, "host_metadata_domain": domain }))
    };
    let (name, full) = ("host.name", json!("host-1.corp.example"));
    let related = json!(["Corp.example", "HOST-1", "host-1.corp.example"]);
    let short = || event("HOST-1", "Corp.example");
    let long = event("HOST-1.corp.example", "Corp.example");
    check(
        &filebeat::panw_cortex_xdr_event::default::Default,
        vec![
            ("host and domain", short(), name, full.clone()),
            ("related too", short(), "related.hosts", related),
            ("already in full", long, name, full),
        ],
    );
}

#[test]
fn an_anomali_indicator_says_when_it_is_deleted() {
    let event = |lifetime: &str, expires: &str| {
        json!({
            "_ingest": { "timestamp": "2026-01-01T00:00:00.000Z" },
            "_conf": { "ioc_duration_before_deletion": lifetime },
            "json": { "itype": "apt_ip", "expiration_ts": expires },
        })
    };
    let never = "9999-12-31T00:00:00.000Z";
    let path = "anomali.threatstream.deletion_scheduled_at";
    let day = |date: &str| json!(format!("2026-{date}T00:00:00.000Z"));
    let complaint = json!(["invalid ioc_duration_before_deletion: using default 90 days"]);
    let soon = event("10d", "2026-01-02T00:00:00.000Z");
    check(
        &filebeat::ti_anomali_intelligence::default::Default,
        vec![
            ("the setting", event("10d", never), path, day("01-11")),
            ("its own expiry first", soon, path, day("01-02")),
            ("no expiry", event("48h", ""), path, day("01-03")),
            (
                "a unit it can't read",
                event("10w", never),
                path,
                day("04-01"),
            ),
            (
                "and it says so",
                event("10w", never),
                "error.message",
                complaint,
            ),
        ],
    );
}
