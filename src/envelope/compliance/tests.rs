// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use dfe_runtime::Event;
use metrics::{Counter, Gauge, Histogram, Key, KeyName, Metadata, SharedString, Unit};
use serde_json::{Map, Value, json};

use super::READER;
use crate::envelope::hyperi_agent::Unread;
use crate::envelope::hyperi_agent::tests::{fields, run};
use crate::envelope::{Envelope, detect};

const AT: &str = "2026-01-02T03:04:05Z";
const HOST: &str = "web1.example.com";
const UID: &str = "11111111111111111111111111111111";
const HASH: &str = "0000000000000000000000000000000000000000000000000000000000000000";

/// An RFC 7396 merge patch.
fn patched(mut base: Value, patch: &Value) -> Value {
    let Some(patch) = patch.as_object() else {
        return patch.clone();
    };
    let map = base.as_object_mut().expect("an object");
    for (key, value) in patch {
        if value.is_null() {
            map.shift_remove(key);
        } else {
            let old = map.get(key).cloned().unwrap_or_else(|| json!({}));
            map.insert(key.clone(), patched(old, value));
        }
    }
    base
}

fn device() -> Value {
    json!({"hostname": HOST, "uid": UID, "os": {"name": "Ubuntu 24.04", "type": "linux"}})
}

fn check() -> Value {
    json!({
        "activity_id": 1, "category_uid": 2, "class_name": "Compliance Finding",
        "class_uid": 2003, "type_uid": 200_301, "time": AT, "severity_id": 1,
        "message": "nginx takes only what cnsa2 allows",
        "metadata": {"version": "1.10.0", "product": {
            "name": "edge-integration-linux", "vendor_name": "HyperI", "version": "0.0.0-test"}},
        "device": device(),
        "finding_info": {"uid": "web1.example.com/1111/nginx/tls-versions",
            "title": "nginx TLS versions"},
        "compliance": {"control": "tls-versions", "standards": ["cnsa2"], "status_id": 1,
            "status": "Pass", "status_code": "met", "status_detail": ""},
        "profile": {"name": "cnsa2", "version": "1", "hash": HASH},
        "target": {"id": "nginx", "name": "nginx", "kind": "service", "version": "1.24.0",
            "path": "/etc/nginx/nginx.conf", "role": "server"},
        "check": {"found": "TLSv1.3", "wanted": "TLSv1.3", "outside": "", "until": "",
            "method": "config", "live": ""},
        "report": {"schema": 1, "reason": "start", "scan_uid": "scan-1", "checker_hash": HASH},
    })
}

/// What [`check`] lands with, by path.
fn check_fields() -> Value {
    json!({
        "@timestamp": AT, "message": "nginx takes only what cnsa2 allows",
        "host.name": HOST, "host.id": UID, "host.os.type": "linux",
        "host.os.name": "Ubuntu 24.04", "event.kind": "state",
        "event.category": ["configuration"], "event.outcome": "success", "event.severity": 1,
        "compliance.class_uid": 2003, "compliance.activity_id": 1,
        "compliance.product.name": "edge-integration-linux",
        "compliance.product.version": "0.0.0-test",
        "compliance.finding_uid": "web1.example.com/1111/nginx/tls-versions",
        "compliance.control": "tls-versions", "compliance.standards": ["cnsa2"],
        "compliance.status_id": 1, "compliance.status_code": "met",
        "compliance.profile.name": "cnsa2", "compliance.profile.version": "1",
        "compliance.profile.hash": HASH, "compliance.target.id": "nginx",
        "compliance.target.name": "nginx", "compliance.target.kind": "service",
        "compliance.target.version": "1.24.0",
        "compliance.target.path": "/etc/nginx/nginx.conf", "compliance.target.role": "server",
        "compliance.check.found": "TLSv1.3", "compliance.check.wanted": "TLSv1.3",
        "compliance.check.method": "config", "compliance.report.reason": "start",
        "compliance.report.scan_uid": "scan-1", "compliance.report.checker_hash": HASH,
    })
}

/// A check with this result, and the fields it then lands with.
fn result(status: (u8, &str, &str), severity: u8, outcome: &str) -> (Value, Value) {
    let (id, name, code) = status;
    (
        json!({"severity_id": severity,
            "compliance": {"status_id": id, "status": name, "status_code": code}}),
        json!({"event.severity": severity, "event.outcome": outcome,
            "compliance.status_id": id, "compliance.status_code": code}),
    )
}

/// The summary of a scan with this result, and the fields it lands with.
fn summary(code: &str, status: (u8, &str), counts: [u64; 6]) -> (Value, Value) {
    let (id, name) = status;
    let [checks, passed, warned, failed, unreadable, not_in_use] = counts;
    let record = patched(
        check(),
        &json!({
            "target": null, "check": null, "severity_id": 3,
            "message": format!("TLS checks: {code}"),
            "finding_info": {"uid": "web1.example.com/1111/tls.summary", "title": "TLS checks"},
            "compliance": {"control": "tls.summary", "status_id": id, "status": name,
                "status_code": code},
            "report": {"reason": "interval", "interval_secs": 3600, "checks": checks,
                "passed": passed, "warned": warned, "failed": failed,
                "unreadable": unreadable, "not_in_use": not_in_use},
        }),
    );
    let without: Map<String, Value> = check_fields()
        .as_object()
        .expect("an object")
        .keys()
        .filter(|key| key.starts_with("compliance.target.") || key.starts_with("compliance.check."))
        .map(|key| (key.clone(), Value::Null))
        .collect();
    let want = patched(
        patched(check_fields(), &Value::Object(without)),
        &json!({
            "event.outcome": null, "event.severity": 3, "message": format!("TLS checks: {code}"),
            "compliance.finding_uid": "web1.example.com/1111/tls.summary",
            "compliance.control": "tls.summary", "compliance.status_id": id,
            "compliance.status_code": code, "compliance.report.reason": "interval",
            "compliance.report.interval_secs": 3600, "compliance.report.checks": checks,
            "compliance.report.passed": passed, "compliance.report.warned": warned,
            "compliance.report.failed": failed, "compliance.report.unreadable": unreadable,
            "compliance.report.not_in_use": not_in_use,
        }),
    );
    (record, want)
}

fn product(activity: u8, said: &str) -> (Value, Value) {
    let message = format!(
        "edge-integration-linux 0.0.0-test by HyperI {said}, \
         https://hyperi.io/open-source/edge-integration-linux/"
    );
    let of = json!({"name": "edge-integration-linux", "vendor_name": "HyperI",
        "version": "0.0.0-test",
        "url_string": "https://hyperi.io/open-source/edge-integration-linux/"});
    let mut record = json!({
        "activity_id": activity, "category_uid": 6, "class_name": "Application Lifecycle",
        "class_uid": 6002, "type_uid": 600_200 + u32::from(activity), "time": AT,
        "severity_id": 1, "message": message,
        "metadata": {"version": "1.10.0", "product": of}, "app": of, "device": device(),
    });
    let mut want = json!({
        "@timestamp": AT, "message": message, "host.name": HOST, "host.id": UID,
        "host.os.type": "linux", "host.os.name": "Ubuntu 24.04", "event.kind": "state",
        "event.category": ["configuration"], "event.severity": 1,
        "compliance.class_uid": 6002, "compliance.activity_id": activity,
        "compliance.product.name": "edge-integration-linux",
        "compliance.product.version": "0.0.0-test",
    });
    if activity == 99 {
        record["activity_name"] = json!("Running");
        want["compliance.activity_name"] = json!("Running");
    }
    (record, want)
}

/// Every record a route has to carry, and what it lands with.
fn cases() -> Vec<(&'static str, Value, Value)> {
    let of_check = |name, (patch, want): (Value, Value)| {
        (
            name,
            patched(check(), &patch),
            patched(check_fields(), &want),
        )
    };
    let failed = result((3, "Fail", "not_allowed"), 4, "failure");
    let mut warned = result((2, "Warning", "allowed_until"), 2, "success");
    warned.0["check"] = json!({"until": "2027-01-01"});
    warned.1["compliance.check.until"] = json!("2027-01-01");
    let mut removed = result((99, "Other", "removed"), 1, "unknown");
    removed.0["activity_id"] = json!(3);
    removed.0["type_uid"] = json!(200_303);
    removed.0["check"] = json!({"found": "", "wanted": "", "method": ""});
    removed.1["compliance.activity_id"] = json!(3);
    for gone in ["found", "wanted", "method"] {
        removed.1[format!("compliance.check.{gone}")] = Value::Null;
    }
    let of = |name, (record, want): (Value, Value)| (name, record, want);

    vec![
        ("a passed check", check(), check_fields()),
        of_check("a failed check", failed),
        of_check(
            "a version limit",
            result((3, "Fail", "version_limit"), 2, "failure"),
        ),
        of_check(
            "a result not known",
            result((0, "Unknown", "not_set"), 1, "unknown"),
        ),
        of_check("a warning", warned),
        of_check("a check that went away", removed),
        of(
            "a failed scan",
            summary("fail", (3, "Fail"), [4, 3, 0, 1, 0, 0]),
        ),
        of(
            "a warned scan",
            summary("warn", (2, "Warning"), [4, 3, 1, 0, 0, 0]),
        ),
        of(
            "an unread scan",
            summary("unknown", (0, "Unknown"), [4, 3, 0, 0, 1, 0]),
        ),
        of(
            "an empty scan",
            summary("none_apply", (99, "Other"), [0, 0, 0, 0, 0, 2]),
        ),
        of(
            "an untrusted scan",
            summary("untrusted", (0, "Unknown"), [0; 6]),
        ),
        of(
            "a scan that erred",
            summary("error", (0, "Unknown"), [0; 6]),
        ),
        of(
            "a bad profile",
            summary("profile_error", (0, "Unknown"), [0; 6]),
        ),
        of(
            "bad checks",
            summary("checks_error", (0, "Unknown"), [0; 6]),
        ),
        of("a product that started", product(3, "started")),
        of("a product running", product(99, "is running")),
    ]
}

/// `text` as hyperi-agent sends what it read.
fn from_agent(event: &Value) -> Value {
    json!({
        "id": "0a1b", "time": "2026-01-02T03:04:09Z", "collected": "2026-01-02T03:04:10Z",
        "host": {"name": "web1", "id": "h1", "os": "linux"},
        "agent": {"id": "a1", "version": "0.6.0"},
        "source": {"type": "agent", "name": "checks"},
        "event": event,
    })
}

/// The attributes hyperi-agent makes of a value.
fn flatten(name: &str, value: &Value, out: &mut Map<String, Value>) {
    match value {
        Value::Null => {}
        Value::String(_) => {
            out.insert(name.to_owned(), value.clone());
        }
        Value::Object(map) => {
            for (key, inner) in map {
                flatten(&format!("{name}.{key}"), inner, out);
            }
        }
        other => {
            out.insert(name.to_owned(), json!(other.to_string()));
        }
    }
}

/// The record as hyperi-agent sends it over OTLP, and dfe-receiver writes that in generic mode.
fn over_otlp(record: &Value) -> Value {
    let mut attributes = Map::new();
    for (name, value) in [
        ("log.record.uid", "0a1b"),
        ("hyperi.collected", "2026-01-02T03:04:10Z"),
        ("hyperi.source.type", "agent"),
        ("hyperi.source.name", "checks"),
    ] {
        attributes.insert(name.to_owned(), json!(value));
    }
    let mut body = record.to_string();
    for (name, value) in record.as_object().expect("an object") {
        if name == "message"
            && let Some(message) = value.as_str()
        {
            body = message.to_owned();
        } else {
            flatten(&format!("event.{name}"), value, &mut attributes);
        }
    }
    json!({
        "_signal": "log", "_timestamp": "2026-01-02T03:04:09.000Z", "body": body,
        "attributes": attributes,
        "resource": {"service.name": "hyperi-agent", "service.version": "0.6.0",
            "host.name": "web1", "os.type": "linux"},
    })
}

/// The same as dfe-receiver writes it in its default mode.
fn as_row(sent: &Value) -> Value {
    json!({
        "Timestamp": "2026-01-02 03:04:09.000", "Body": sent["body"],
        "LogAttributes": sent["attributes"], "ResourceAttributes": sent["resource"],
        "ServiceName": "hyperi-agent",
    })
}

fn syslog(appname: &str, msgid: &str, key: &str, line: Value) -> Value {
    let mut event = json!({
        "facility": "local6", "severity": "info", "hostname": "claimed.example.com",
        "timestamp": "2026-01-02T03:04:08Z", "appname": appname, "msgid": msgid,
        "_source": "syslog",
    });
    event[key] = line;
    event
}

fn xml_of(line: &str) -> String {
    let data = line
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    format!(
        "<Event xmlns='http://schemas.microsoft.com/win/2004/08/events/event'><System>\
         <Provider Name='HyperI'/><EventID>1</EventID><Channel>HyperI-Compliance</Channel>\
         <Computer>WEB1</Computer></System><EventData><Data>{data}</Data></EventData></Event>"
    )
}

/// The record `line` as dfe-receiver sends a forwarded event.
fn forwarded(line: &str) -> Value {
    json!({
        "message": xml_of(line),
        "winlog": {"computer_name": "WEB1", "channel": "HyperI-Compliance",
            "provider_name": "HyperI", "event_id": "1", "record_id": "7"},
        "wec": {"subscription": "windows", "host": "web1.corp.example.com",
            "sign_in": "kerberos", "host_match": "name"},
        "_source": "wec",
    })
}

fn winlogbeat(line: &str) -> Value {
    json!({
        "@timestamp": "2026-01-02T03:04:07.000Z",
        "agent": {"type": "winlogbeat", "version": "9.0.0"},
        "event": {"code": "1", "provider": "HyperI"},
        "host": {"name": "web1"},
        "message": "rendered",
        "winlog": {"channel": "HyperI-Compliance", "computer_name": "WEB1",
            "event_data": {"param1": line}},
    })
}

/// The agent's Windows event of the integration's channel.
fn agent_winlog(line: &str) -> Value {
    let mut event = from_agent(&json!({
        "system": {"channel": "HyperI-Compliance", "computer": "WEB1", "event_id": 1},
        "data": [line], "message": "rendered",
    }));
    event["source"] = json!({"type": "windows_event_log", "name": "compliance"});
    event
}

/// `record` as each route delivers it.
fn routes(record: &Value) -> Vec<(&'static str, Envelope, Value)> {
    let line = record.to_string();
    let mut direct = record.clone();
    direct["_source"] = json!("http");
    // A shipper's own `host` text must not cost the record its host.
    let mut beside = direct.clone();
    beside["host"] = json!("collector");
    let mut around = direct.clone();
    around["host"] = json!({"name": "collector", "hostname": "collector",
        "ip": ["192.0.2.1"], "mac": ["00-00-5E-00-53-01"]});
    around["event"] = json!({"outcome": "failure"});
    around["agent"] = json!({"type": null});
    let agent = from_agent(record);
    let of_agent = Envelope::HyperiAgent;
    let ours = Envelope::Compliance;
    let linux = |key, value| syslog("hyperi-tls", "-", key, value);
    let text = json!(agent.to_string());
    let own = syslog("hyperi-agent", "hyperi.compliance", "message", text);
    let mut blank = syslog("hyperi-agent", "hyperi.compliance", "json", agent.clone());
    blank["message"] = json!("");
    let mut with_xml = winlogbeat(&line);
    with_xml["message"] = json!(xml_of("another line"));
    vec![
        ("HTTPS", ours, direct),
        ("HTTPS beside a shipper's host", ours, beside),
        ("HTTPS beside a shipper's own fields", ours, around),
        ("the agent over HTTPS", of_agent, agent.clone()),
        ("the agent over syslog", of_agent, own),
        (
            "the agent over parsed syslog",
            of_agent,
            syslog("hyperi-agent", "hyperi.compliance", "json", agent.clone()),
        ),
        ("the agent over parsed syslog, no text", of_agent, blank),
        (
            "the agent over OTLP, as a row",
            of_agent,
            as_row(&over_otlp(record)),
        ),
        ("the agent over OTLP", of_agent, over_otlp(record)),
        ("the agent's Windows channel", of_agent, agent_winlog(&line)),
        ("Linux syslog", ours, linux("message", json!(line))),
        ("parsed syslog", ours, linux("json", record.clone())),
        (
            "a Mac's syslog",
            ours,
            syslog("hyperi-audit", "hyperi_report", "message", json!(line)),
        ),
        ("a forwarded event", ours, forwarded(&line)),
        ("Winlogbeat", ours, winlogbeat(&line)),
        ("Winlogbeat beside XML", ours, with_xml),
        (
            "Fluent Bit's XML",
            ours,
            json!({"System": xml_of(&line), "_source": "fluent"}),
        ),
    ]
}

/// What the record put on the document, by path.
fn landed(event: &Event) -> BTreeMap<String, Value> {
    const RECORD: [&str; 6] = [
        "@timestamp",
        "message",
        "event.kind",
        "event.category",
        "event.outcome",
        "event.severity",
    ];
    let mut out = fields(event);
    out.retain(|path, _| {
        RECORD.contains(&path.as_str())
            || path.starts_with("compliance.")
            || path.starts_with("host.")
    });
    if let Some(id) = event.get_str("host.id") {
        out.insert("host.id".into(), json!(id));
    }
    out
}

#[test]
fn every_record_lands_the_same_by_every_route() {
    for (case, record, want) in cases() {
        for (route, family, event) in routes(&record) {
            let name = format!("{case} by {route}");
            let mut opened = Event::new(event.clone());
            crate::envelope::open(&mut opened).expect("opens");
            assert_eq!(detect(&opened).family, family, "{name}");

            let (out, unread) = run(READER.source, event);
            assert_eq!(unread, [], "{name}");
            assert_eq!(
                out.get_str("data_stream.dataset"),
                Some(READER.dataset),
                "{name}"
            );
            let by = match route {
                "Winlogbeat" | "Winlogbeat beside XML" => "winlogbeat",
                _ if family == Envelope::HyperiAgent => "hyperi-agent",
                _ => "edge-integration-linux",
            };
            assert_eq!(out.get_str("agent.type"), Some(by), "{name}");
            let version = match by {
                "winlogbeat" => "9.0.0",
                "hyperi-agent" => "0.6.0",
                _ => "0.0.0-test",
            };
            assert_eq!(out.get_str("agent.version"), Some(version), "{name}");

            let want: BTreeMap<String, Value> =
                serde_json::from_value(want.clone()).expect("paths");
            assert_eq!(landed(&out), want, "{name}");
            for left in [
                "class_uid",
                "appname",
                "hostname",
                "winlog.event_data",
                "json",
            ] {
                assert_eq!(out.get(left), None, "{name}: {left}");
            }
        }
    }
}

/// A record off its contract goes out as it came and is counted.
#[test]
fn a_record_off_the_contract_is_passed_on_and_counted() {
    let bad = [
        ("an unknown class", json!({"class_uid": 2004})),
        (
            "a status outside the contract",
            json!({"compliance": {"status_id": 5}}),
        ),
        ("a required field gone", json!({"device": {"uid": null}})),
        ("a check with no target id", json!({"target": {"id": null}})),
        ("a category of the other", json!({"category_uid": 6})),
        ("a type of the other", json!({"type_uid": 600_203})),
        ("no standard", json!({"compliance": {"standards": []}})),
        (
            "too many standards",
            json!({"compliance": {"standards": vec!["x"; 16_385]}}),
        ),
        (
            "a check with a field gone",
            json!({"check": {"live": null}}),
        ),
        ("a target with no check", json!({"check": null})),
        ("a number for text", json!({"message": 7})),
        ("no message", json!({"message": null})),
        (
            "no vendor",
            json!({"metadata": {"product": {"vendor_name": null}}}),
        ),
        ("no class", json!({"class_uid": null})),
        ("a time that is none", json!({"time": "yesterday"})),
        (
            "a list of numbers",
            json!({"compliance": {"standards": [2]}}),
        ),
        ("a count below zero", json!({"report": {"checks": -1}})),
    ];
    for (case, patch) in bad {
        let record = patched(check(), &patch);
        for (route, _, event) in routes(&record) {
            let name = format!("{case} by {route}");
            let mut stamped = event.clone();
            stamped["_read_at"] = json!(AT);
            let (out, unread) = run(READER.source, stamped);
            assert_eq!(unread, [(Unread::UnknownType, 1)], "{name}");
            assert_eq!(out.as_value(), &event, "{name}");
        }
    }
}

/// A field the contract does not have is left out, and what held it is kept.
#[test]
fn a_field_of_a_newer_agent_costs_nothing() {
    let more = json!({"extra": "x", "report": {"more": {"deep": "y"}},
        "compliance": {"extra": "x", "report": {"failed": "9"}}});
    let (started, of_product) = product(3, "started");
    for (record, want) in [
        (patched(check(), &more), check_fields()),
        (
            patched(started, &json!({"target": {"id": "x"}})),
            of_product,
        ),
    ] {
        for (route, _, mut event) in routes(&record) {
            event["tags"] = json!(["own"]);
            let (out, unread) = run(READER.source, event);
            assert_eq!(unread, [], "{route}");
            let mut got = landed(&out);
            if route.starts_with("HTTPS") {
                let tags = json!(["own", "preserve_original_event"]);
                assert_eq!(out.get("tags"), Some(&tags), "{route}");
                let line = out.get_str("event.original").expect("a line");
                let line: Value = serde_json::from_str(line).expect("JSON");
                for (key, sent) in record.as_object().expect("an object") {
                    assert_eq!(line.get(key), Some(sent), "{route}: {key}");
                }
                assert_eq!(out.get("extra"), record.get("extra"), "{route}");
                let extra = got.remove("compliance.extra");
                let sent = record.get("compliance").and_then(|said| said.get("extra"));
                assert_eq!(extra.as_ref(), sent, "{route}");
            } else {
                let tags = out.get("tags").and_then(Value::as_array).expect("tags");
                assert!(tags.contains(&json!("preserve_original_event")), "{route}");
                // A syslog line is opened without the tags its delivery had.
                if route == "the agent over HTTPS" {
                    assert!(tags.contains(&json!("own")), "{route}");
                }
                let line = out.get_str("event.original").expect("a line");
                let line: Value = serde_json::from_str(line).expect("JSON");
                assert_eq!(line, record, "{route}");
            }
            let want: BTreeMap<String, Value> =
                serde_json::from_value(want.clone()).expect("paths");
            assert_eq!(got, want, "{route}");
        }
    }
}

#[test]
fn a_record_that_is_the_event_keeps_its_line_only_beside_another_field() {
    let mut plain = check();
    plain["_source"] = json!("http");
    plain["tags"] = json!(["own"]);
    let (out, _) = run(READER.source, plain.clone());
    assert_eq!(out.get("event.original"), None);
    assert_eq!(out.get("tags"), Some(&json!(["own"])));

    // The record lands with a `host`, so the shipper's is dropped.
    plain["host"] = json!("collector");
    let (out, _) = run(READER.source, plain);
    let line = out.get_str("event.original").expect("a line");
    let line: Value = serde_json::from_str(line).expect("JSON");
    assert_eq!(line["host"], "collector");
    assert_eq!(line.get("_source"), None);
}

/// The contract's own schema says which text can be empty, and that is left out.
#[test]
fn empty_text_is_left_out_where_the_contract_has_it() {
    for (path, field) in [
        ("/message", Some("message")),
        ("/device/os/name", Some("host.os.name")),
        (
            "/metadata/product/version",
            Some("compliance.product.version"),
        ),
        ("/compliance/control", Some("compliance.control")),
        ("/profile/name", Some("compliance.profile.name")),
        ("/target/name", Some("compliance.target.name")),
        ("/report/scan_uid", Some("compliance.report.scan_uid")),
        ("/class_name", None),
        ("/device/hostname", None),
        ("/device/uid", None),
        ("/time", None),
        ("/metadata/version", None),
        ("/metadata/product/name", None),
        ("/device/os/type", None),
        ("/finding_info/uid", None),
        ("/compliance/status", None),
        ("/compliance/status_code", None),
        ("/target/id", None),
        ("/target/kind", None),
        ("/report/reason", None),
    ] {
        let mut record = check();
        *record.pointer_mut(path).expect("a field") = json!("");
        for (route, _, event) in routes(&record) {
            let (out, unread) = run(READER.source, event);
            let Some(field) = field else {
                assert_eq!(unread, [(Unread::UnknownType, 1)], "{path} by {route}");
                continue;
            };
            assert_eq!(unread, [], "{path} by {route}");
            let want = patched(check_fields(), &json!({field: null}));
            let want: BTreeMap<String, Value> = serde_json::from_value(want).expect("paths");
            assert_eq!(landed(&out), want, "{path} by {route}");
        }
    }
}

#[test]
fn a_line_that_does_not_parse_is_passed_on_and_counted() {
    let line = check().to_string();
    let cut = &line[..line.len() - 20];
    for (route, event) in [
        (
            "Linux syslog",
            syslog("hyperi-tls", "-", "message", json!(cut)),
        ),
        (
            "a Mac's syslog",
            syslog("hyperi-audit", "hyperi_report", "message", json!(cut)),
        ),
        ("a forwarded event", forwarded(cut)),
        ("Winlogbeat", winlogbeat(cut)),
        (
            "Fluent Bit's XML",
            json!({"System": xml_of(cut), "_source": "fluent"}),
        ),
    ] {
        let (out, unread) = run(READER.source, event.clone());
        assert_eq!(unread, [(Unread::UnknownType, 1)], "{route}");
        assert_eq!(out.as_value(), &event, "{route}");
    }
}

/// Whether `event`, once opened, is read as a record of ours.
fn is_claimed(event: &Value) -> bool {
    let mut opened = Event::new(event.clone());
    crate::envelope::open(&mut opened).expect("opens");
    detect(&opened).family == Envelope::Compliance
        || matches!(crate::envelope::reader(&opened), Some(Ok(reader)) if *reader == READER)
}

#[test]
fn another_vendors_record_is_not_claimed_on_any_route() {
    let vendor = json!({"metadata": {"product": {"vendor_name": "AWS"}}});
    let no_class = json!({"class_uid": null});
    for patch in [vendor, no_class] {
        for (route, _, event) in routes(&patched(check(), &patch)) {
            assert!(!is_claimed(&event), "{route}: {patch}");
            let (_, unread) = run(READER.source, event);
            assert_eq!(unread, [(Unread::UnknownType, 1)], "{route}: {patch}");
        }
    }
}

/// What the integration's tag or channel brings that holds no record it can read.
#[test]
fn what_holds_no_record_is_left_to_its_own_reader() {
    let audit = json!({"time": AT, "host": HOST, "key": "exec", "event": "exec",
        "schema_version": 1, "path": "/bin/ls"});
    let bad = patched(check(), &json!({"message": null})).to_string();
    let forwarded = Some("windows.forwarded");
    for (name, event, dataset) in [
        (
            "a Mac's audit record",
            syslog(
                "hyperi-audit",
                "hyperi_report",
                "message",
                json!(audit.to_string()),
            ),
            Some("macos.audit"),
        ),
        (
            "a JSON log line",
            syslog(
                "hyperi-tls",
                "-",
                "message",
                json!(r#"{"level":"info","msg":"starting"}"#),
            ),
            None,
        ),
        ("the agent's Windows event", agent_winlog(&bad), forwarded),
        (
            "Fluent Bit's XML",
            json!({"System": xml_of(&bad), "_source": "fluent"}),
            forwarded,
        ),
    ] {
        let found = crate::envelope::reader(&Event::new(event.clone()));
        let found = found.map(|found| found.expect("a reader").dataset);
        assert_eq!(found, dataset, "{name}");
        let (out, unread) = run(READER.source, event.clone());
        assert_eq!(out.as_value(), &event, "{name}");
        let reason = if dataset == Some("macos.audit") {
            Unread::OtherSource
        } else {
            Unread::UnknownType
        };
        assert_eq!(unread, [(reason, 1)], "{name}");
    }
}

#[test]
fn the_channel_is_known_in_any_letter_case() {
    let line = check().to_string();
    for (route, event) in [
        ("the agent's Windows channel", agent_winlog(&line)),
        ("a forwarded event", forwarded(&line)),
        ("Winlogbeat", winlogbeat(&line)),
        (
            "Fluent Bit's XML",
            json!({"System": xml_of(&line), "_source": "fluent"}),
        ),
    ] {
        let event = event
            .to_string()
            .replace("HyperI-Compliance", "hyperi-compliance");
        let event = serde_json::from_str(&event).expect("JSON");
        let (out, unread) = run(READER.source, event);
        assert_eq!(unread, [], "{route}");
        assert_eq!(out.get_str("compliance.control"), Some("tls-versions"));
    }
}

/// Counts the data names an event repeats.
#[derive(Default)]
struct Repeats(Arc<AtomicU64>);

impl metrics::Recorder for Repeats {
    fn describe_counter(&self, _: KeyName, _: Option<Unit>, _: SharedString) {}
    fn describe_gauge(&self, _: KeyName, _: Option<Unit>, _: SharedString) {}
    fn describe_histogram(&self, _: KeyName, _: Option<Unit>, _: SharedString) {}
    fn register_counter(&self, key: &Key, _: &Metadata<'_>) -> Counter {
        if key.name() == "event_data_repeats_total" {
            Counter::from_arc(Arc::clone(&self.0))
        } else {
            Counter::noop()
        }
    }
    fn register_gauge(&self, _: &Key, _: &Metadata<'_>) -> Gauge {
        Gauge::noop()
    }
    fn register_histogram(&self, _: &Key, _: &Metadata<'_>) -> Histogram {
        Histogram::noop()
    }
}

#[test]
fn a_repeated_data_name_is_counted_once() {
    let line = check().to_string();
    let xml = xml_of(&line).replace(
        "</EventData>",
        "<Data Name='a'>1</Data><Data Name='a'>2</Data></EventData>",
    );
    let mut from_receiver = forwarded(&line);
    from_receiver["message"] = json!(xml);
    for (route, event) in [
        ("a forwarded event", from_receiver),
        (
            "Fluent Bit's XML",
            json!({"System": xml, "_source": "fluent"}),
        ),
    ] {
        for source in [READER.source, "filebeat.windows_forwarded.default"] {
            let repeats = Repeats::default();
            let (_, unread) = metrics::with_local_recorder(&repeats, || run(source, event.clone()));
            assert_eq!(unread, [], "{route} to {source}");
            // Winlogbeat's form of a forwarded event has no XML left to read on that source.
            let want = u64::from(route != "a forwarded event" || source == READER.source);
            assert_eq!(
                repeats.0.load(Ordering::Relaxed),
                want,
                "{route} to {source}"
            );
        }
    }
}

/// A pinned envelope reads no record that names itself, so the compliance source labels none its own.
#[test]
fn a_pinned_source_counts_what_is_no_record() {
    use crate::envelope::{EnvelopeSetting, resolve};
    use crate::registry::Framing;

    let line = json!({"message": "starting", "_source": "http"});
    let fetched = json!({"message": "starting", "_source_fetcher": "s3"});
    for (setting, dataset, event, unread) in [
        (EnvelopeSetting::Receiver, READER.dataset, &line, true),
        (EnvelopeSetting::Beats, READER.dataset, &check(), true),
        (EnvelopeSetting::Fetcher, READER.dataset, &fetched, true),
        (EnvelopeSetting::Receiver, "endpoint.linux", &line, false),
        (EnvelopeSetting::Beats, "endpoint.linux", &line, false),
        (EnvelopeSetting::Fetcher, "endpoint.linux", &fetched, false),
        (EnvelopeSetting::Receiver, READER.dataset, &check(), false),
    ] {
        let event = Event::new(event.clone());
        let found = resolve(setting, Some(&event), Framing::Body, dataset);
        let want = unread.then_some(Unread::UnknownType);
        assert_eq!(found.unread, want, "{setting:?} on {dataset}");
    }
}

#[test]
fn what_no_record_claims_is_counted_by_this_source_alone() {
    let other_vendor = patched(
        check(),
        &json!({"metadata": {"product": {"vendor_name": "AWS"}}}),
    );
    for (name, event) in [
        ("another vendor's finding", other_vendor),
        (
            "a log line of the tool",
            syslog("hyperi-tls", "-", "message", json!("starting")),
        ),
        (
            "a Mac's other record",
            syslog("hyperi-audit", "exec", "message", json!("{}")),
        ),
        (
            "a parsed line that is no object",
            syslog("hyperi-tls", "-", "json", json!([1])),
        ),
    ] {
        assert_eq!(
            crate::envelope::reader(&Event::new(event.clone())),
            None,
            "{name}"
        );
        let (out, unread) = run(READER.source, event.clone());
        assert_eq!(unread, [(Unread::UnknownType, 1)], "{name}");
        assert_eq!(out.as_value(), &event, "{name}");
    }
}

#[test]
fn a_record_for_another_source_passes_through_whole() {
    let batch = json!({"events": [check(), check()]});
    let elsewhere = routes(&check())
        .into_iter()
        // To any other source this is a Windows event of the agent's.
        .filter(|(route, _, _)| *route != "the agent's Windows channel")
        .map(|(route, _, event)| (route, "filebeat.okta.default", event, Unread::OtherSource));
    for (route, source, event, reason) in
        elsewhere.chain([("the whole body", READER.source, batch, Unread::UnsplitBatch)])
    {
        let (out, unread) = run(source, event.clone());
        assert_eq!(unread, [(reason, 1)], "{route}");
        assert_eq!(out.as_value(), &event, "{route}");
    }
}

#[test]
fn a_windows_source_lays_the_channel_out_as_any_windows_event() {
    const FORWARDED: &str = "filebeat.windows_forwarded.default";
    let line = check().to_string();
    let windows = Some("windows.forwarded");
    for (route, event, dataset) in [
        ("the agent's Windows channel", agent_winlog(&line), windows),
        ("a forwarded event", forwarded(&line), windows),
        // A Beats document is stamped by its own shipper.
        ("Winlogbeat", winlogbeat(&line), None),
        (
            "Fluent Bit's XML",
            json!({"System": xml_of(&line), "_source": "fluent"}),
            windows,
        ),
    ] {
        let (out, unread) = run(FORWARDED, event);
        assert_eq!(unread, [], "{route}");
        assert_eq!(out.get_str("data_stream.dataset"), dataset, "{route}");
        assert_eq!(
            out.get_str("winlog.channel"),
            Some("HyperI-Compliance"),
            "{route}"
        );
        assert_eq!(out.get("compliance"), None, "{route}");
    }
}
