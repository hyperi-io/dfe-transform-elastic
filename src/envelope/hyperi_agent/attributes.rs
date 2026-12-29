// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! A record hyperi-agent sent over OTLP, put back as the one its other outputs send.
//!
//! The log's body is the event's message, or the whole event as JSON where it has none. Every
//! other field is an attribute of its own, as text.

use dfe_runtime::prelude::bounded_list;
use dfe_runtime::{Event, OBJECT_BYTES, charge};
use serde_json::{Map, Value, json};

use super::super::{RECEIVER_KEYS, compliance, otlp};
use super::{APP_NAME, put};

/// The attributes every record of the agent's has.
const OWN: [&str; 4] = [
    "log.record.uid",
    "hyperi.collected",
    "hyperi.source.type",
    "hyperi.source.name",
];

/// Where an attribute goes in the record: its object, or none, and its key.
const PLACES: [(&str, &str, &str); 10] = [
    ("log.record.uid", "", "id"),
    ("hyperi.collected", "", "collected"),
    ("hyperi.stream", "", "stream"),
    ("hyperi.source.type", "source", "type"),
    ("hyperi.source.name", "source", "name"),
    ("hyperi.agent.version", "agent", "version"),
    // Another host's are on the record itself.
    ("host.name", "host", "name"),
    ("host.id", "host", "id"),
    ("os.type", "host", "os"),
    ("hyperi.host.via", "host", "via"),
];

/// Where a value of the resource goes, unless an attribute said it.
const RESOURCE: [(&str, &str, &str); 5] = [
    ("service.version", "agent", "version"),
    ("service.instance.id", "agent", "id"),
    ("host.name", "host", "name"),
    ("host.id", "host", "id"),
    ("os.type", "host", "os"),
];

/// The fields under `event` that are numbers: a file's, those of a macOS log line and those of a
/// Windows event.
const NUMBERS: [&str; 12] = [
    "offset",
    "pid",
    "uid",
    "system.event_id",
    "system.qualifiers",
    "system.version",
    "system.level",
    "system.task",
    "system.opcode",
    "system.record_id",
    "system.process_id",
    "system.thread_id",
];

/// The sources with events that have no message. A line of a file always is one.
pub(super) const NO_MESSAGE: [&str; 4] = [
    "windows_event_log",
    "journald",
    "unified_log",
    "hyperi_audit",
];

/// The most levels of objects the agent flattens into one name.
const DEEPEST: usize = 7;

/// Whether hyperi-agent sent `row`, an OTLP log.
pub(in crate::envelope) fn is_ours(row: &Map<String, Value>) -> bool {
    let said = |place: &str, name: &str| row.get(place)?.get(name)?.as_str();
    row.contains_key("_signal")
        && OWN.iter().all(|name| said("attributes", name).is_some())
        && said("resource", "service.name") == Some(APP_NAME)
        && said("resource", "service.version").is_some()
}

/// Whether `row`, an OTLP log in either of dfe-receiver's modes, is the agent's and claims to be a
/// compliance record. With `any`, whatever it is.
pub(super) fn may_hold_record(row: &Map<String, Value>, any: bool) -> bool {
    let said = row.get("attributes").or_else(|| row.get("LogAttributes"));
    said.and_then(Value::as_object).is_some_and(|said| {
        said.contains_key("hyperi.source.type")
            && (any
                || said.contains_key("event.class_uid")
                    && (said.get("event.metadata.product.vendor_name"))
                        .is_some_and(|vendor| vendor == "HyperI"))
    })
}

/// Rewrite `row`, an OTLP log, as the agent's own record, where the agent sent it.
///
/// # Errors
///
/// Where the record takes more memory than one may.
pub(super) fn open(row: &mut Map<String, Value>) -> dfe_runtime::Result<()> {
    if !is_ours(row) {
        return Ok(());
    }
    let mut take = |key: &str| match row.shift_remove(key) {
        Some(Value::Object(said)) => said,
        _ => Map::new(),
    };
    let (mut said, mut resource) = (take("attributes"), take("resource"));
    let body = row.shift_remove("body").unwrap_or_default();
    let stamp = row.shift_remove("_timestamp");
    row.shift_remove("_observed_timestamp");
    // The receiver writes a field the sender left out as an empty one.
    row.retain(|key, value| {
        let is_set = key.starts_with('_') || !(value.is_null() || *value == "" || *value == 0);
        is_set && !RECEIVER_KEYS.contains(&key.as_str())
    });

    // The resource is the host that sent the record.
    if said.contains_key("host.name") {
        for key in ["host.name", "host.id", "os.type"] {
            resource.shift_remove(key);
        }
    }
    resource.shift_remove("service.name");
    for (name, object, key) in PLACES {
        match said.shift_remove(name) {
            Some(value) if object.is_empty() => {
                row.insert(key.into(), value);
            }
            Some(value) => put(row, object, key, value),
            None => {}
        }
    }
    for (name, object, key) in RESOURCE {
        let is_said = row.get(object).is_some_and(|said| said.get(key).is_some());
        if let Some(value) = resource.shift_remove(name).filter(|_| !is_said) {
            put(row, object, key, value);
        }
    }
    if let Some(os) = row.get_mut("host").and_then(|host| host.get_mut("os"))
        && os == "darwin"
    {
        *os = json!("macos");
    }

    let [mut flat, mut fields, mut tags, mut rest] = std::array::from_fn(|_| Map::new());
    for (name, value) in said {
        let listed = |key: &str| -> dfe_runtime::Result<_> {
            let Some(text) = value.as_str().filter(|text| !text.is_empty()) else {
                return Ok(None);
            };
            let items = bounded_list(text.split(','))?;
            Ok(Some((key.to_owned(), json!(items))))
        };
        match name.as_str() {
            "hyperi.seq" => {
                row.insert("seq".into(), number(&value).unwrap_or(value));
            }
            "hyperi.tags" => row.extend(listed("tags")?),
            "hyperi_ip" => tags.extend(listed("ip")?),
            "hyperi_mac" => tags.extend(listed("mac")?),
            _ => {
                if let Some(name) = name.strip_prefix("event.") {
                    flat.insert(name.to_owned(), value);
                } else if let Some(name) = name.strip_prefix("fields.") {
                    nest(&mut fields, name, DEEPEST, value)?;
                } else if let Some(name) = name.strip_prefix("hyperi_") {
                    tags.insert(name.to_owned(), value);
                } else {
                    rest.insert(name, value);
                }
            }
        }
    }
    let source = row.get("source").and_then(|source| source.get("type"));
    let kind = source.and_then(Value::as_str).unwrap_or_default();
    let (event, unplaced) = event(body, flat, kind)?;
    if let Some(body) = unplaced {
        row.insert("body".into(), Value::String(body));
    }
    // The agent makes the severity of the event's own level.
    if has_level(&event) {
        row.shift_remove("severity_text");
        row.shift_remove("severity_number");
    }
    if let Some(time) = time(&event, stamp) {
        row.insert("time".into(), time);
    }
    row.insert("event".into(), Value::Object(event));
    if !tags.is_empty() {
        row.insert("_tags".into(), json!({ "hyperi": tags }));
    }
    // What a collector on the way added.
    let more = [
        ("fields", fields),
        ("attributes", rest),
        ("resource", resource),
    ];
    for (key, more) in more.into_iter().filter(|(_, more)| !more.is_empty()) {
        row.insert(key.into(), Value::Object(more));
    }
    Ok(())
}

/// The event, from the log's `body` and the attributes under `event`, and the body where the event
/// has no name free for it.
fn event(
    body: Value,
    flat: Map<String, Value>,
    kind: &str,
) -> dfe_runtime::Result<(Map<String, Value>, Option<String>)> {
    let text = match body {
        Value::Null => None,
        Value::String(text) => Some(text),
        body => Some(body.to_string()),
    };
    let is_compliance = flat.contains_key("class_uid")
        && flat
            .get("metadata.product.vendor_name")
            .is_some_and(|vendor| vendor == "HyperI");
    // The whole event is the body of one whose `message` is missing or is no text.
    if is_compliance
        && let Some(Value::Object(whole)) = text.as_deref().and_then(otlp::object)
        && compliance::is_record(&whole)
    {
        return Ok((whole, None));
    }
    if NO_MESSAGE.contains(&kind)
        && !flat.is_empty()
        && let Some(Value::Object(whole)) = text.as_deref().and_then(otlp::object)
        && said_in(&whole, "", 1, &flat) == Some(flat.len())
    {
        return Ok((whole, None));
    }
    let mut event = Map::new();
    for (name, value) in flat {
        let value = match name.as_str() {
            path if is_compliance => compliance::typed(path, &value).unwrap_or(value),
            "data" => value.as_str().and_then(otlp::list).unwrap_or(value),
            name if NUMBERS.contains(&name) => number(&value).unwrap_or(value),
            _ => value,
        };
        // The name of a value can have a dot in it.
        let is_data = name.starts_with("event_data.");
        let levels = if is_data { 2 } else { DEEPEST };
        nest(&mut event, &name, levels, value)?;
    }
    let mut keys = ["message", "MESSAGE"];
    if kind == "journald" {
        keys.reverse();
    }
    // A message that isn't text is an attribute.
    let free = keys.into_iter().find(|key| !event.contains_key(*key));
    match (text, free) {
        (Some(text), Some(key)) => {
            event.insert(key.into(), Value::String(text));
            Ok((event, None))
        }
        (text, _) => Ok((event, text)),
    }
}

/// How many attributes the agent makes of `fields`, or `None` where `flat` has another value for
/// one of them, or none.
fn said_in(
    fields: &Map<String, Value>,
    under: &str,
    level: usize,
    flat: &Map<String, Value>,
) -> Option<usize> {
    let mut count = 0;
    for (key, value) in fields {
        let name = format!("{under}{key}");
        count += match value {
            Value::Null => 0,
            Value::Object(fields) if level < DEEPEST => {
                said_in(fields, &format!("{name}."), level + 1, flat)?
            }
            Value::String(_) => (flat.get(&name)? == value).then_some(1)?,
            _ => {
                let said = Event::from_json(flat.get(&name)?.as_str()?).ok()?;
                (said.as_value() == value).then_some(1)?
            }
        };
    }
    Some(count)
}

/// Put `value` in `out` at the dotted `name`, an object for each part but the last, at most
/// `levels` deep.
///
/// Where one name is also the start of another, as `team` is of `team.name`, both values stay
/// under their own names.
fn nest(
    out: &mut Map<String, Value>,
    name: &str,
    levels: usize,
    value: Value,
) -> dfe_runtime::Result<()> {
    if levels > 1
        && let Some((part, rest)) = name.split_once('.')
    {
        if !out.contains_key(part) {
            charge(OBJECT_BYTES)?;
            out.insert(part.to_owned(), json!({}));
        }
        if let Some(Value::Object(inner)) = out.get_mut(part) {
            return nest(inner, rest, levels - 1, value);
        }
    }
    if let Some(Value::Object(held)) = out.insert(name.to_owned(), value) {
        spill(out, name, held);
    }
    Ok(())
}

/// Put each value in `held` in `out`, under its dotted name.
fn spill(out: &mut Map<String, Value>, under: &str, held: Map<String, Value>) {
    for (key, value) in held {
        let name = format!("{under}.{key}");
        match value {
            Value::Object(held) => spill(out, &name, held),
            value => {
                out.insert(name, value);
            }
        }
    }
}

/// Whether `event` has a level: a log line's, journald's or a Windows event's.
fn has_level(event: &Map<String, Value>) -> bool {
    let system = event.get("system").and_then(|system| system.get("level"));
    let levels = [event.get("level"), event.get("PRIORITY"), system];
    levels.into_iter().flatten().any(|level| *level != "")
}

/// The whole number `value` has as text.
fn number(value: &Value) -> Option<Value> {
    let number: u64 = value.as_str()?.parse().ok()?;
    Some(json!(number))
}

/// When the event was: the log's `stamp`, or the one time in the event that is it said more finely.
/// The agent sends milliseconds.
fn time(event: &Map<String, Value>, stamp: Option<Value>) -> Option<Value> {
    let read = |time: &Value| chrono::DateTime::parse_from_rfc3339(time.as_str()?).ok();
    let system = event.get("system");
    let said = [
        system.and_then(|system| system.get("time_created")),
        event.get("time"),
    ];
    let said = said.into_iter().flatten();
    let mut said = said.filter_map(|time| Some((read(time)?, time)));
    let Some((at, stamp)) = stamp.and_then(|stamp| Some((read(&stamp)?, stamp))) else {
        return said.next().map(|(_, time)| time.clone());
    };
    let mut same = said.filter(|(time, _)| time.timestamp_millis() == at.timestamp_millis());
    match (same.next(), same.next()) {
        (Some((_, time)), None) => Some(time.clone()),
        (Some((first, time)), Some((second, _))) if second == first || second == at => {
            Some(time.clone())
        }
        (Some((first, _)), Some((_, time))) if first == at => Some(time.clone()),
        _ => Some(stamp),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
pub(in crate::envelope) mod tests {
    use chrono::{DateTime, SecondsFormat, Utc};

    /// The most a list one attribute holds may have.
    const MAX_LIST_ITEMS: usize = 16_384;

    use super::*;
    use crate::envelope::hyperi_agent::tests::{cases, run, tag};

    /// The version of the agent whose `otlp_sink.rs` the functions here follow.
    const VERSION: &str = "0.4.2";

    /// The sink's `flatten`.
    fn flatten(name: &str, value: &Value, depth: usize, out: &mut Map<String, Value>) {
        match value {
            Value::Null => {}
            Value::Object(fields) if depth < 6 => {
                for (key, value) in fields {
                    flatten(&format!("{name}.{key}"), value, depth + 1, out);
                }
            }
            Value::String(text) => {
                out.insert(name.into(), json!(text));
            }
            other => {
                out.insert(name.into(), json!(other.to_string()));
            }
        }
    }

    /// The sink's `severity`.
    fn severity(event: &Value) -> Option<String> {
        if let Some(level) = event["level"].as_str().filter(|level| !level.is_empty()) {
            return Some(match level.to_ascii_lowercase().as_str() {
                "default" => "notice".into(),
                "fault" => "crit".into(),
                level => level.into(),
            });
        }
        let named = |names: &str, number: &Value| {
            let number = match number {
                Value::String(text) => text.trim().to_owned(),
                other => other.to_string(),
            };
            let name = names.split(' ').nth(number.parse().ok()?)?;
            (name != "none").then(|| name.to_owned())
        };
        let syslog = "emerg alert crit err warning notice info debug";
        let windows = "none crit error warning info debug";
        named(syslog, &event["PRIORITY"]).or_else(|| named(windows, &event["system"]["level"]))
    }

    /// The sink's `log_entry`: the body and the attributes of `record`, sent from the host `own`.
    fn entry(record: &Value, own: &Value) -> (String, Map<String, Value>) {
        let mut said = Map::new();
        let version = Some(VERSION) != record["agent"]["version"].as_str();
        for (name, place) in [
            ("log.record.uid", "/id"),
            ("hyperi.collected", "/collected"),
            ("hyperi.source.type", "/source/type"),
            ("hyperi.source.name", "/source/name"),
            ("hyperi.stream", "/stream"),
            ("hyperi.seq", "/seq"),
            (
                "hyperi.agent.version",
                if version { "/agent/version" } else { "/none" },
            ),
            ("hyperi_product", "/_tags/hyperi/product"),
            ("hyperi_dataset", "/_tags/hyperi/dataset"),
            ("hyperi_os_version", "/_tags/hyperi/os_version"),
            ("hyperi_arch", "/_tags/hyperi/arch"),
        ] {
            let value = record.pointer(place).unwrap_or(&Value::Null);
            flatten(name, value, 0, &mut said);
        }
        for (name, place) in [
            ("hyperi.tags", "/tags"),
            ("hyperi_ip", "/_tags/hyperi/ip"),
            ("hyperi_mac", "/_tags/hyperi/mac"),
        ] {
            if let Some(listed) = record.pointer(place).and_then(Value::as_array) {
                let listed: Vec<_> = listed.iter().filter_map(Value::as_str).collect();
                said.insert(name.into(), json!(listed.join(",")));
            }
        }
        if record["host"] != *own {
            said.extend(host(&record["host"]));
        }
        let event = record["event"].as_object().unwrap();
        let text = ["message", "MESSAGE"].into_iter();
        let text = text.filter_map(|key| Some((key, event.get(key)?.as_str()?)));
        let text = text.collect::<Vec<_>>().first().copied();
        for (key, value) in event {
            if Some(key.as_str()) != text.map(|(key, _)| key) {
                flatten(&format!("event.{key}"), value, 0, &mut said);
            }
        }
        for (key, value) in record["fields"].as_object().into_iter().flatten() {
            flatten(&format!("fields.{key}"), value, 0, &mut said);
        }
        let body = text.map_or_else(|| record["event"].to_string(), |(_, text)| text.to_owned());
        (body, said)
    }

    /// The attributes that name `host`.
    fn host(host: &Value) -> Map<String, Value> {
        let mut said = Map::new();
        for (name, key) in [
            ("host.name", "name"),
            ("host.id", "id"),
            ("os.type", "os"),
            ("hyperi.host.via", "via"),
        ] {
            flatten(name, &host[key], 0, &mut said);
        }
        if host["os"] == "macos" {
            said["os.type"] = json!("darwin");
        }
        said
    }

    /// `record` as the agent's OTLP output sends it from the host `own`, in dfe-receiver's generic
    /// mode and in its default one.
    pub fn over_otlp(record: &Value, own: &Value) -> [Value; 2] {
        let (body, said) = entry(record, own);
        let mut resource = json!({
            "service.name": "hyperi-agent", "service.version": VERSION,
            "service.instance.id": record["agent"]["id"],
        });
        resource.as_object_mut().unwrap().extend(host(own));
        let severity = severity(&record["event"]);
        let level = u8::from(severity.is_some()) * 9;
        let severity = severity.unwrap_or_default();
        let time = record["time"]
            .as_str()
            .or_else(|| record["collected"].as_str());
        let time = DateTime::parse_from_rfc3339(time.unwrap()).unwrap();
        let time = DateTime::from_timestamp_millis(time.timestamp_millis()).unwrap();
        let time = DateTime::<Utc>::to_rfc3339_opts(&time, SecondsFormat::Nanos, true);
        let seen = "2026-01-02T03:04:07.000000000Z";
        let row = |time: &str| time.replace('T', " ").replace('Z', "");
        [
            json!({
                "_signal": "log", "_timestamp": time, "_observed_timestamp": seen, "trace_id": "",
                "span_id": "", "severity_text": severity, "severity_number": level, "body": body,
                "attributes": said, "resource": resource, "scope_name": "", "scope_version": "",
                "_source": "main", "_org_id": "acme",
            }),
            json!({
                "Timestamp": row(&time), "ObservedTimestamp": row(seen), "TraceId": "",
                "SpanId": "", "SeverityText": severity, "SeverityNumber": level, "Body": body,
                "ServiceName": "hyperi-agent", "LogAttributes": said,
                "ResourceAttributes": resource, "ScopeName": "", "ScopeVersion": "",
                "_source": "main", "_org_id": "acme",
            }),
        ]
    }

    /// What the agent's HTTPS output leaves at the receiver.
    fn received(record: &Value) -> Value {
        let mut record = record.clone();
        record["_source"] = json!("main");
        record["_org_id"] = json!("acme");
        record
    }

    fn opened(sent: Value) -> Value {
        let mut sent = Event::new(sent);
        otlp::open(&mut sent);
        open(sent.as_value_mut().as_object_mut().unwrap()).unwrap();
        sent.into_value()
    }

    /// `to` with each key of `change`.
    fn with(mut to: Value, change: Value) -> Value {
        let Value::Object(change) = change else {
            panic!("{change} is no object");
        };
        to.as_object_mut().unwrap().extend(change);
        to
    }

    /// The host of the agent's tests, its `own()`.
    fn own() -> Value {
        json!({"name": "web1", "id": "machine-1", "os": "macos"})
    }

    /// A record of a line of a file on that host.
    fn record() -> Value {
        json!({
            "id": "abc", "time": "2023-11-14T22:13:20.000000000Z",
            "collected": "2023-11-14T22:14:20Z", "host": own(),
            "agent": {"id": "test", "version": "0.0.0"},
            "source": {"type": "file", "name": "logs"}, "event": {"message": "m"},
        })
    }

    /// Each case is one of the tests in the agent's own `otlp_sink.rs`, at v0.4.2, by its name: the
    /// record, the body and the attributes it checks.
    #[test]
    fn the_agents_own_cases_come_back_as_its_records() {
        let event = |kind: &str, event: Value| json!({"source": {"type": kind, "name": "logs"}, "event": event});
        let deep = (0..8).fold(json!({"leaf": "v"}), |inner, _| json!({"n": inner}));
        let cut = (0..7).fold(
            json!(r#"{"n":{"leaf":"v"}}"#),
            |inner, _| json!({ "n": inner }),
        );
        for (from, change, body, said, back) in [
            (
                "a_record_maps_onto_a_log_entry",
                json!({
                    "stream": "file:logs:1-3", "seq": 7, "tags": ["site-a", "soc"],
                    "fields": {"team": "data"},
                    "_tags": {"hyperi": {
                        "product": "hyperi-agent", "dataset": "nginx.access",
                        "os_version": "24.04", "ip": ["192.0.2.7", "2001:db8::7"],
                    }},
                    "event": {
                        "message": "session closed", "level": "WARN", "path": "/var/log/app.log",
                        "fields": {"status": 500, "ok": false, "gone": null},
                    },
                }),
                "session closed",
                json!({
                    "log.record.uid": "abc", "hyperi.collected": "2023-11-14T22:14:20Z",
                    "hyperi.agent.version": "0.0.0", "hyperi.source.type": "file",
                    "hyperi.source.name": "logs", "hyperi.stream": "file:logs:1-3",
                    "hyperi.seq": "7", "hyperi.tags": "site-a,soc",
                    "hyperi_product": "hyperi-agent", "hyperi_dataset": "nginx.access",
                    "hyperi_os_version": "24.04", "hyperi_ip": "192.0.2.7,2001:db8::7",
                    "fields.team": "data", "event.fields.ok": "false",
                    "event.fields.status": "500", "event.level": "WARN",
                    "event.path": "/var/log/app.log",
                }),
                json!({"event": {
                    "message": "session closed", "level": "WARN", "path": "/var/log/app.log",
                    "fields": {"status": "500", "ok": "false"},
                }}),
            ),
            (
                "a_body_is_the_message_else_the_whole_event",
                event("file", json!({"message": "m", "x": 1})),
                "m",
                json!({"event.x": "1"}),
                event("file", json!({"message": "m", "x": "1"})),
            ),
            (
                "a_body_is_the_message_else_the_whole_event",
                event("journald", json!({"MESSAGE": "j", "PRIORITY": "3"})),
                "j",
                json!({"event.PRIORITY": "3"}),
                json!({}),
            ),
            (
                "a_body_is_the_message_else_the_whole_event",
                event("windows_event_log", json!({"x": 1})),
                r#"{"x":1}"#,
                json!({"event.x": "1"}),
                json!({}),
            ),
            (
                "a_body_is_the_message_else_the_whole_event",
                event("journald", json!({"message": 5})),
                r#"{"message":5}"#,
                json!({"event.message": "5"}),
                json!({}),
            ),
            (
                "another_hosts_record_names_its_host_and_the_agents_own_does_not",
                json!({"host": {"name": "dc1", "id": "dc1-id", "os": "windows", "via": "wec1"}}),
                "m",
                json!({
                    "host.name": "dc1", "host.id": "dc1-id", "os.type": "windows",
                    "hyperi.host.via": "wec1",
                }),
                json!({}),
            ),
            (
                "a_time_before_the_epoch_is_not_lost_and_a_missing_one_is_the_collection_time",
                json!({"time": null, "agent": {"id": "test", "version": VERSION}}),
                "m",
                json!({"hyperi.agent.version": null, "host.name": null}),
                json!({"time": "2023-11-14T22:14:20.000000000Z"}),
            ),
            (
                "nesting_past_the_depth_limit_is_json_text",
                event("file", with(deep, json!({"message": "m"}))),
                "m",
                json!({"event.n.n.n.n.n.n.n": r#"{"n":{"leaf":"v"}}"#}),
                event("file", with(cut, json!({"message": "m"}))),
            ),
        ] {
            let sent = with(record(), change);
            let (ours, attributes) = entry(&sent, &own());
            assert_eq!(ours, body, "{from}");
            for (name, want) in said.as_object().unwrap() {
                assert_eq!(attributes.get(name).unwrap_or(&Value::Null), want, "{from}");
            }
            if said.get("log.record.uid").is_some() {
                assert_eq!(json!(attributes), said, "{from}");
            }
            let want = received(&with(sent.clone(), back));
            for sent in over_otlp(&sent, &own()) {
                assert_eq!(opened(sent), want, "{from}: {body}");
            }
        }
    }

    #[test]
    fn a_record_over_otlp_gives_the_document_it_gives_over_https() {
        let mut records: Vec<_> = cases()
            .into_iter()
            .map(|case| (case.name, case.source, case.record))
            .collect();
        let mut tagged = records[0].clone();
        tagged.0 += ", with tags and fields";
        tagged.2["_tags"] = tag("windows.sysmon");
        for (key, value) in [
            ("ip", json!(["192.0.2.7", "2001:db8::7"])),
            ("mac", json!(["00-00-5E-00-53-01"])),
            ("os_version", json!("10.0.26100")),
            ("arch", json!("x86_64")),
        ] {
            tagged.2["_tags"]["hyperi"][key] = value;
        }
        tagged.2["tags"] = json!(["site-a", "soc"]);
        tagged.2["fields"] = json!({"team": "data", "owner": {"name": "ops"}});
        records.push(tagged);
        let macs: Value =
            serde_json::from_str(include_str!("../../../tests/macos/records.json")).unwrap();
        for case in macs.as_array().unwrap() {
            let event = &case["record"];
            let record = json!({
                "id": "0a1b", "time": event["time"], "collected": "2026-01-02T03:05:10Z",
                "host": {"name": "mac01", "id": "h1", "os": "macos"},
                "agent": {"id": "a1", "version": "0.4.0"},
                "source": {"type": "unified_log", "name": "default"}, "event": event,
            });
            let source = format!("filebeat.{}.default", case["dataset"].as_str().unwrap());
            let name = case["name"].as_str().unwrap().to_owned();
            records.push((name, source.replace("macos.", "macos_"), record));
        }
        for (name, source, record) in records {
            let host = &record["host"];
            let own = match &host["via"] {
                Value::Null => host.clone(),
                via => json!({"name": via, "id": "w1", "os": "windows"}),
            };
            let (mut want, unread) = run(&source, received(&record));
            assert_eq!(unread, [], "{name}");
            // A pipeline's own clock.
            want.remove("event.ingested");
            for sent in over_otlp(&record, &own) {
                let (mut ours, unread) = run(&source, sent);
                assert_eq!(unread, [], "{name}");
                ours.remove("event.ingested");
                assert_eq!(ours.as_value(), want.as_value(), "{name}");
            }
        }
    }

    #[test]
    fn a_message_that_is_json_is_still_the_message() {
        let line = json!({"path": "/x", "offset": 7});
        for kind in ["file", "windows_event_log", "journald"] {
            for (message, fields) in [
                (r#"{"a":1}"#, json!({})),
                ("{\"path\" : \"/x\",  \"path\": 1.50}", line.clone()),
                (r#"{"a":1,"path":"/x"}"#, line.clone()),
                (r#"{"path":"/x"}"#, line.clone()),
                (r#"{"path":"/y"}"#, json!({"path": "/x"})),
                (r#"{"path":"/x","offset":8}"#, line.clone()),
                (r#"{"path":"/x","message":"m"}"#, json!({"path": "/x"})),
                (r#"{"path":"/x","offset":7}"#, line.clone()),
                ("[1]", json!({"path": "/x"})),
                ("null", json!({})),
                ("", json!({})),
            ] {
                // Only of a file does the log say that the body is no event.
                if kind != "file" && message == r#"{"path":"/x","offset":7}"# {
                    continue;
                }
                let key = match kind {
                    "journald" => "MESSAGE",
                    _ => "message",
                };
                let event = with(fields, json!({ key: message }));
                let source = json!({"type": kind, "name": "a"});
                let record = with(record(), json!({"source": source, "event": event}));
                for sent in over_otlp(&record, &own()) {
                    assert_eq!(opened(sent), received(&record), "{kind}: {message}");
                }
            }
        }
    }

    /// What a collector on the way adds or changes, and what the agent never sends.
    #[test]
    fn a_value_with_no_place_stays_and_none_replaces_another() {
        let [sent, _] = over_otlp(&record(), &own());
        let teams = json!({"team": "blue", "team.name": "ops", "team.name.first": "o"});
        for (place, change, back) in [
            (
                "/attributes",
                json!({"k8s.pod.name": "p1", "service.version": "9"}),
                json!({"attributes": {"k8s.pod.name": "p1", "service.version": "9"}}),
            ),
            (
                "/resource",
                json!({"cloud.region": "r1", "log.record.uid": "x", "hyperi.stream": "s"}),
                json!({"resource": {
                    "cloud.region": "r1", "log.record.uid": "x", "hyperi.stream": "s",
                }}),
            ),
            (
                "",
                json!({
                    "trace_id": "t1", "span_id": "s1", "flags": 1, "scope_name": "app",
                    "severity_text": "WARN", "severity_number": 13,
                }),
                json!({
                    "trace_id": "t1", "span_id": "s1", "flags": 1, "scope_name": "app",
                    "severity_text": "WARN", "severity_number": 13,
                }),
            ),
            (
                "/attributes",
                json!({
                    "fields.team": "blue", "fields.team.name": "ops", "fields.team.name.first": "o",
                }),
                json!({ "fields": teams }),
            ),
            (
                "/attributes",
                json!({
                    "fields.team.name.first": "o", "fields.team.name": "ops", "fields.team": "blue",
                }),
                json!({ "fields": teams }),
            ),
            (
                "/attributes",
                json!({"event.event_data": "[1]", "event.event_data.a.b": "2"}),
                json!({"event": {"message": "m", "event_data": "[1]", "event_data.a.b": "2"}}),
            ),
            (
                "/attributes",
                json!({"event.message": "5", "event.MESSAGE": "6"}),
                json!({"event": {"message": "5", "MESSAGE": "6"}, "body": "m"}),
            ),
            (
                "/attributes",
                json!({"event.message": "5"}),
                json!({"event": {"message": "5", "MESSAGE": "m"}}),
            ),
            (
                "/attributes",
                json!({"hyperi.tags": "", "hyperi_ip": "", "hyperi_mac": ""}),
                json!({}),
            ),
            ("", json!({"body": null}), json!({"event": {}})),
        ] {
            let mut sent = sent.clone();
            let object = sent.pointer_mut(place).unwrap();
            *object = with(object.take(), change.clone());
            let want = received(&with(record(), back));
            assert_eq!(opened(sent), want, "{change}");
        }

        let mut deep = sent;
        deep["attributes"][format!("event.{}", ["n"; 500].join("."))] = json!("x");
        let left = ["n"; 494].join(".");
        assert_eq!(
            opened(deep).pointer("/event/n/n/n/n/n/n"),
            Some(&json!({ left: "x" }))
        );
    }

    #[test]
    fn a_list_in_one_attribute_is_held_to_a_lists_limit() {
        let [sent, _] = over_otlp(&record(), &own());
        for name in ["hyperi.tags", "hyperi_ip", "hyperi_mac"] {
            for (count, is_read) in [(MAX_LIST_ITEMS, true), (MAX_LIST_ITEMS + 1, false)] {
                let mut row = sent.as_object().unwrap().clone();
                row["attributes"][name] = json!(vec!["a"; count].join(","));
                assert_eq!(open(&mut row).is_ok(), is_read, "{name}: {count}");
            }
        }
    }

    #[test]
    fn a_log_with_less_than_the_agent_always_sends_is_not_its_record() {
        let [sent, _] = over_otlp(&record(), &own());
        let attributes = OWN.map(|name| ("/attributes", name));
        let resource = ["service.name", "service.version"].map(|name| ("/resource", name));
        for (place, name) in attributes
            .into_iter()
            .chain(resource)
            .chain([("", "_signal")])
        {
            let mut other = sent.clone();
            let object = other.pointer_mut(place).unwrap().as_object_mut().unwrap();
            object.shift_remove(name).unwrap();
            assert_eq!(opened(other.clone()), other, "{name}");
        }
        let mut other = sent;
        other["resource"]["service.name"] = json!("app");
        assert_eq!(opened(other.clone()), other);
    }

    #[test]
    fn the_time_is_the_stamp_or_the_one_time_that_says_it_more_finely() {
        let stamp = "2026-01-02T03:04:05.507000000Z";
        let (a, b) = ("2026-01-02T03:04:05.5071Z", "2026-01-02T03:04:05.5072Z");
        let short = "2026-01-02T03:04:05.507Z";
        let east = "2026-01-02T14:04:05.5071+11:00";
        let other = "2026-01-02T03:04:06Z";
        for (stamp, created, time_said, want) in [
            (Some(stamp), Some(a), None, Some(a)),
            (Some(stamp), None, Some(a), Some(a)),
            (Some(stamp), Some(a), Some(b), Some(stamp)),
            (Some(stamp), Some(a), Some(east), Some(a)),
            (Some(stamp), Some(short), None, Some(short)),
            (Some(stamp), Some(short), Some(b), Some(b)),
            (Some(stamp), Some(b), Some(short), Some(b)),
            (Some(stamp), Some(other), Some(b), Some(b)),
            (Some(stamp), Some(other), None, Some(stamp)),
            (Some(stamp), Some("x"), None, Some(stamp)),
            (None, Some(a), Some(b), Some(a)),
            (Some(""), None, Some(b), Some(b)),
            (None, Some("x"), None, None),
        ] {
            let event = json!({"system": {"time_created": created}, "time": time_said});
            let got = time(event.as_object().unwrap(), stamp.map(|stamp| json!(stamp)));
            assert_eq!(got, want.map(|time| json!(time)), "{stamp:?}, {event}");
        }
    }
}
