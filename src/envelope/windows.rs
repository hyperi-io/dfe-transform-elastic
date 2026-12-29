// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! Windows events as Fluent Bit, `NXLog` and OpenTelemetry send them.
//!
//! Each sends an event's XML, or its own fields. Either is read into the body hyperi-agent sends, so
//! the document is the same whoever shipped the event. A field that can't be read for certain stays
//! where the shipper put it.

use dfe_runtime::Event;
use serde_json::{Map, Value, json};

use super::hyperi_agent::{is_name, keyword, put, put_origin, put_time, put_windows};
use super::{RECEIVER_KEYS, TRANSPORTS, apply_transport, event_xml, linux, nxlog, read_time};

/// How a shipper sent an event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Form {
    /// Fluent Bit's `winevtlog` input, with the XML in `System` and the message beside it.
    FluentXml,
    /// The same input's own fields, its default.
    FluentFields,
    /// OpenTelemetry's `windows_event_log` receiver, with the XML as the body.
    OtelXml,
    /// The same receiver's own fields, its default.
    OtelFields,
    /// `NXLog`'s `im_msvistalog` input, with the XML in `EventXML` beside its own fields.
    NxlogXml,
    /// The same input's own fields, its default.
    NxlogFields,
}

impl Form {
    /// The form of the event in `keys`, and its XML or, for one sent as fields, its channel.
    ///
    /// Fluent Bit's OpenTelemetry output puts its record under `body`.
    fn of(keys: &Map<String, Value>) -> Option<(Self, &str)> {
        let (record, nested) = match keys.get("body") {
            Some(Value::Object(body)) => (body, true),
            Some(body) => return xml_in(body).map(|xml| (Self::OtelXml, xml)),
            None => (keys, false),
        };
        if let Some(xml) = record.get("System").and_then(xml_in) {
            return Some((Self::FluentXml, xml));
        }
        if let Some(xml) = record.get("EventXML").and_then(xml_in) {
            return Some((Self::NxlogXml, xml));
        }
        if let Some(channel) = nxlog::channel(record) {
            return Some((Self::NxlogFields, channel));
        }
        let holds = |key: &str| record.contains_key(key);
        let channel = |key: &str| record.get(key).and_then(Value::as_str);
        if holds("EventRecordID") && holds("ProviderName") {
            return channel("Channel").map(|channel| (Self::FluentFields, channel));
        }
        let is_otel =
            nested && holds("record_id") && record.get("event_id").is_some_and(Value::is_object);
        let channel = channel("channel").filter(|_| is_otel)?;
        Some((Self::OtelFields, channel))
    }

    fn is_xml(self) -> bool {
        matches!(self, Self::FluentXml | Self::OtelXml | Self::NxlogXml)
    }

    fn is_fluent(self) -> bool {
        matches!(self, Self::FluentXml | Self::FluentFields)
    }

    /// The shipper's own name for its input.
    fn input(self) -> &'static str {
        match self {
            Self::FluentXml | Self::FluentFields => "winevtlog",
            Self::OtelXml | Self::OtelFields => "windows_event_log",
            Self::NxlogXml | Self::NxlogFields => "im_msvistalog",
        }
    }
}

/// The XML of a Windows event in `value`, and not of one Sysmon for Linux wrote.
fn xml_in(value: &Value) -> Option<&str> {
    let text = value.as_str()?;
    let (tag, _) = text.strip_prefix("<Event ")?.split_once('>')?;
    // Another program's XML can have an `Event` of its own.
    let is_windows = tag.contains("schemas.microsoft.com/win/") && !linux::is_sysmon(text);
    is_windows.then_some(text)
}

/// The shipper's own name for its input and the channel of its event, or `None` where `keys` is no
/// Windows event of theirs.
pub(super) fn claim(keys: &Map<String, Value>) -> Option<(&'static str, &str)> {
    let (form, text) = Form::of(keys)?;
    let channel = if form.is_xml() {
        // XML escapes a `<` inside a value, so the first tag is the event's own.
        let rest = text.split_once("<Channel>").map_or("", |(_, rest)| rest);
        rest.split('<').next().unwrap_or_default()
    } else {
        text
    };
    Some((form.input(), channel))
}

/// Rewrite a shipper's record as the winlog input's document of the same event.
///
/// # Errors
///
/// Where the XML was cut short.
pub(super) fn unwrap(event: &mut Event) -> crate::Result<()> {
    let Some(record) = event.as_value_mut().as_object_mut() else {
        return Ok(());
    };
    let Some((form, text)) = Form::of(record) else {
        return Ok(());
    };
    let mut body = if form.is_xml() {
        event_xml::body(text)?
    } else {
        Map::new()
    };
    let mut host = shipper(record);
    let mut rest = record.shift_remove("body");
    let nested = rest.as_mut().and_then(Value::as_object_mut);
    let own = nested.unwrap_or(&mut *record);
    let read = nxlog::time(own, "EventReceivedTime");
    match form {
        Form::OtelXml => {}
        Form::NxlogXml => {
            own.shift_remove("EventXML");
            nxlog::add_to(&mut body, own);
        }
        Form::NxlogFields => body = nxlog::fields(own),
        Form::OtelFields => body = otel_fields(own),
        Form::FluentFields => body = fluent_fields(own),
        Form::FluentXml => {
            // The values are the XML's again, in a list with no names.
            for key in ["System", "StringInserts", "EventData"] {
                own.shift_remove(key);
            }
            if let Some(Value::String(text)) = own.shift_remove("Message") {
                body.entry("message").or_insert(Value::String(text));
            }
        }
    }
    if form.is_fluent() {
        host = host.or_else(|| shipper(own));
    }
    if let Some(name) = host {
        put(record, "host", "name", name);
    }
    if let Some(read) = read {
        put(record, "event", "created", read);
    }
    lay_out(event, body)?;
    if let Some(rest) = rest
        && rest.as_object().is_some_and(|rest| !rest.is_empty())
    {
        event.set("body", rest)?;
    }
    Ok(())
}

/// Where Fluent Bit's fields go in the body's `system`.
const FLUENT: [(&str, &str); 16] = [
    ("ProviderName", "provider"),
    ("ProviderGuid", "provider_guid"),
    ("EventID", "event_id"),
    ("Qualifiers", "qualifiers"),
    ("Version", "version"),
    ("Level", "level"),
    ("Task", "task"),
    ("Opcode", "opcode"),
    ("Keywords", "keywords"),
    ("EventRecordID", "record_id"),
    ("ActivityID", "activity_id"),
    ("RelatedActivityID", "related_activity_id"),
    ("ProcessID", "process_id"),
    ("ThreadID", "thread_id"),
    ("Channel", "channel"),
    ("Computer", "computer"),
];

/// The body of an event Fluent Bit sent as fields, taken out of `own`.
fn fluent_fields(own: &mut Map<String, Value>) -> Map<String, Value> {
    let mut system = Map::new();
    for (from, to) in FLUENT {
        let value = match own.shift_remove(from) {
            Some(value) if is_blank(&value) => continue,
            // The event's XML has a GUID in small letters.
            Some(Value::String(guid)) if guid.starts_with('{') => json!(guid.to_lowercase()),
            Some(value) => value,
            None => continue,
        };
        system.insert(to.into(), value);
    }
    let time = own.get("TimeCreated").and_then(Value::as_str);
    if let Some(time) = time.and_then(utc) {
        own.shift_remove("TimeCreated");
        system.insert("time_created".into(), time);
    }
    let user = own.shift_remove("UserID").filter(|user| !is_blank(user));
    if let Some(Value::String(user)) = user {
        // An account the host knows is sent by its name.
        let (key, value) = match user.split_once('\\') {
            Some((domain, name)) => ("user", json!({ "domain": domain, "name": name })),
            None => ("user_id", json!(user)),
        };
        system.insert(key.into(), value);
    }

    let mut body = Map::from_iter([("system".into(), Value::Object(system))]);
    if let Some(Value::String(text)) = own.shift_remove("Message") {
        body.insert("message".into(), Value::String(text));
    }
    let unnamed = own.shift_remove("StringInserts");
    if let Some(Value::Object(data)) = own.get_mut("EventData") {
        // A name where the event has a SID would be read as the account's id.
        let is_account = |(name, value): &(String, Value)| {
            name.ends_with("Sid") && value.as_str().is_some_and(|value| value.contains('\\'))
        };
        let (accounts, named): (Map<_, _>, Map<_, _>) =
            std::mem::take(data).into_iter().partition(is_account);
        *data = accounts;
        let named = named.into_iter().map(|(name, value)| match value {
            Value::Number(_) | Value::Bool(_) => (name, Value::String(value.to_string())),
            _ => (name, value),
        });
        body.insert("event_data".into(), named.collect());
    } else if let Some(values) = unnamed.filter(|values| !is_blank(values)) {
        metrics::counter!("event_data_unnamed_total").increment(1);
        body.insert("string_inserts".into(), values);
    }
    if own.get("EventData").is_some_and(is_blank) {
        own.shift_remove("EventData");
    }
    body
}

/// Fluent Bit's local time as UTC.
fn utc(time: &str) -> Option<Value> {
    let time = chrono::DateTime::parse_from_str(time, "%Y-%m-%d %H:%M:%S %z").ok()?;
    let time = time.to_utc();
    Some(json!(
        time.to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
    ))
}

/// Where the collector's fields go in the body's `system`: the field, the key in it or `None` for
/// the field itself, and the body's name.
const OTEL: [(&str, Option<&str>, &str); 14] = [
    ("provider", Some("name"), "provider"),
    ("provider", Some("guid"), "provider_guid"),
    ("event_id", Some("id"), "event_id"),
    ("event_id", Some("qualifiers"), "qualifiers"),
    ("version", None, "version"),
    ("system_time", None, "time_created"),
    ("record_id", None, "record_id"),
    ("correlation", Some("activity_id"), "activity_id"),
    (
        "correlation",
        Some("related_activity_id"),
        "related_activity_id",
    ),
    ("execution", Some("process_id"), "process_id"),
    ("execution", Some("thread_id"), "thread_id"),
    ("channel", None, "channel"),
    ("computer", None, "computer"),
    ("security", Some("user_id"), "user_id"),
];

/// The body of an event the collector sent as fields, taken out of `own`.
fn otel_fields(own: &mut Map<String, Value>) -> Map<String, Value> {
    let mut system = Map::new();
    for (field, key, to) in OTEL {
        let value = match key {
            None => own.shift_remove(field),
            Some(key) => own
                .get_mut(field)
                .and_then(Value::as_object_mut)
                .and_then(|inner| inner.shift_remove(key)),
        };
        // It writes 0 for no qualifiers.
        let is_none = |value: &Value| is_blank(value) || (to == "qualifiers" && *value == 0);
        if let Some(value) = value.filter(|value| !is_none(value)) {
            system.insert(to.into(), value);
        }
    }

    // Each is a number or the host's own text for it, whichever the event had.
    let provider = system.get("provider").and_then(Value::as_str);
    let provider = provider.unwrap_or_default().to_owned();
    for key in ["level", "task", "opcode"] {
        let text = own.get(key).and_then(Value::as_str).unwrap_or_default();
        let (to, value) = match text.parse::<u64>() {
            Ok(number) => (key.to_owned(), json!(number)),
            Err(_) if is_name(&provider, key, text) => (format!("{key}_text"), json!(text)),
            Err(_) => continue,
        };
        own.shift_remove(key);
        system.insert(to, value);
    }
    if let Some(Value::Array(words)) = own.get_mut("keywords") {
        let mut mask = 0;
        words.retain(|word| {
            let bits = word.as_str().and_then(keyword);
            mask |= bits.unwrap_or_default();
            bits.is_none()
        });
        system.insert("keywords".into(), json!(format!("{mask:#x}")));
    }

    let mut body = Map::from_iter([("system".into(), Value::Object(system))]);
    let mut rendered = own.shift_remove("rendering_info");
    let whole = rendered.as_mut().and_then(|info| info.get_mut("message"));
    let whole = whole.map(Value::take).filter(|text| !is_blank(text));
    // A Security event's own message is its first line, and `details` the rest.
    let first = own.shift_remove("message");
    if whole.is_some() {
        own.shift_remove("details");
    }
    if let Some(message) = whole.or(first).filter(|text| !is_blank(text)) {
        body.insert("message".into(), message);
    }
    if let Some(Value::Object(data)) = own.get_mut("event_data") {
        let mut named = std::mem::take(data);
        // The name of the data and not a value in it.
        data.extend(named.shift_remove_entry("name"));
        if let Some(binary) = named.shift_remove("binary") {
            body.insert("binary".into(), binary);
        }
        let mut listed = Vec::new();
        if let Some(Value::Array(all)) = named.get_mut("data") {
            (listed, *all) = std::mem::take(all).into_iter().partition(is_pair);
        }
        let (named, others): (Map<_, _>, Map<_, _>) =
            named.into_iter().partition(|(_, value)| value.is_string());
        data.extend(others);
        let listed = listed.into_iter().filter_map(|value| match value {
            Value::Object(pair) => pair.into_iter().next(),
            _ => None,
        });
        let values = listed.chain(named).filter_map(|(name, value)| match value {
            Value::String(value) => Some((name, value)),
            _ => None,
        });
        event_xml::put_values(&mut body, values);
    }
    if let Some(Value::Object(user_data)) = own.get_mut("user_data")
        && let Some(Value::String(name)) = user_data.get("name").cloned()
    {
        user_data.shift_remove("name");
        let values = user_data.shift_remove("data").unwrap_or_else(|| json!({}));
        body.insert("user_data".into(), json!({ name: values }));
    }
    own.retain(|_, value| !is_blank(value));
    body
}

/// Whether `value` says nothing.
/// Whether `value` is one named text of the event's, as the collector lists them.
fn is_pair(value: &Value) -> bool {
    value.as_object().is_some_and(|pair| {
        pair.len() <= 1
            && pair
                .values()
                .all(|value| value.is_string() || value.is_null())
    })
}

fn is_blank(value: &Value) -> bool {
    match value {
        Value::Null => true,
        Value::String(text) => text.is_empty(),
        Value::Array(values) => values.is_empty(),
        Value::Object(values) => values.values().all(is_blank),
        _ => false,
    }
}

/// Lay out `body` where the winlog input puts it, among what the shipper said of itself.
fn lay_out(event: &mut Event, body: Map<String, Value>) -> crate::Result<()> {
    // OpenTelemetry's severity is the event's level again.
    for key in ["severity_text", "severity_number"] {
        event.remove(key);
    }
    let otlp = TRANSPORTS.iter().find(|spec| spec.name == "otlp");
    if let Some(otlp) = otlp.filter(|_| event.has("_signal")) {
        apply_transport(event, otlp)?;
    }
    // When Fluent Bit read the event: `date` from its HTTP output, `timestamp` from Forward.
    // A `date` in any other form stays where it is.
    let is_time = |at: &Value| {
        at.is_number()
            || at
                .as_str()
                .is_some_and(|at| at.as_bytes().get(10) == Some(&b'T'))
    };
    let read = if event.get("date").is_some_and(is_time) {
        event.remove("date")
    } else {
        event.get("timestamp").filter(|at| at.is_number()).cloned()
    };
    if let Some(read) = read.and_then(read_time) {
        event.set_resolved("event.created", read)?;
    }
    let Some(record) = event.as_value_mut().as_object_mut() else {
        return Ok(());
    };
    for key in RECEIVER_KEYS {
        record.shift_remove(*key);
    }

    let system = body.get("system");
    let computer = system.and_then(|system| system.get("computer")).cloned();
    if let Some(Value::String(computer)) = computer {
        put_origin(record, &computer);
    }
    let mut ecs = match record.shift_remove("event") {
        Some(Value::Object(ecs)) => ecs,
        _ => Map::new(),
    };
    put_windows(record, &mut ecs, body);
    put(record, "host", "os", json!({ "type": "windows" }));
    record.insert("event".into(), Value::Object(ecs));
    put_time(record);
    Ok(())
}

/// The name the shipper gave its own host: `host.name`, else OpenTelemetry's resource, else what
/// one of Fluent Bit's filters added.
fn shipper(record: &mut Map<String, Value>) -> Option<Value> {
    let resource = record.get("resource");
    let collected = resource.and_then(|own| own.get("host.name")).cloned();
    let mut take = |key: &str| {
        let is_text = record.get(key).is_some_and(Value::is_string);
        is_text.then(|| record.shift_remove(key)).flatten()
    };
    let found = [take("host.name"), collected, take("hostname"), take("host")];
    found.into_iter().flatten().find(|name| name != "")
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use std::collections::BTreeMap;
    use std::fmt::Write as _;

    use quick_xml::escape::escape;

    use super::*;
    use crate::envelope::hyperi_agent::tests::{Case, cases, fields, run};
    use crate::envelope::hyperi_agent::{AUDITD, reader_of};
    use crate::envelope::otlp;

    const FORWARDED: &str = "filebeat.windows_forwarded.default";

    fn windows_cases() -> impl Iterator<Item = Case> {
        cases()
            .into_iter()
            .filter(|case| case.source != AUDITD.source)
    }

    /// The XML Windows renders for the event in `body`, with its texts where the shipper asked for
    /// them.
    fn xml(body: &Value, rendered: bool) -> String {
        let system = &body["system"];
        let text = |value: &Value| {
            let text = value
                .as_str()
                .map_or_else(|| value.to_string(), str::to_owned);
            escape(&text).into_owned()
        };
        let element = |tag: &str, key: &str| match &system[key] {
            Value::Null => String::new(),
            value => format!("<{tag}>{}</{tag}>", text(value)),
        };
        let attribute = |tag: &str, key: &str| match &system[key] {
            Value::Null => String::new(),
            value => format!(" {tag}='{}'", text(value)),
        };
        let mut out = format!(
            "<Event xmlns='http://schemas.microsoft.com/win/2004/08/events/event'><System>\
             <Provider{}{}/><EventID{}>{}</EventID>{}{}{}{}{}<TimeCreated{}/>{}\
             <Correlation{}/><Execution{}{}/>{}{}<Security{}/></System>",
            attribute("Name", "provider"),
            attribute("Guid", "provider_guid"),
            attribute("Qualifiers", "qualifiers"),
            text(&system["event_id"]),
            element("Version", "version"),
            element("Level", "level"),
            element("Task", "task"),
            element("Opcode", "opcode"),
            element("Keywords", "keywords"),
            attribute("SystemTime", "time_created"),
            element("EventRecordID", "record_id"),
            attribute("ActivityID", "activity_id"),
            attribute("ProcessID", "process_id"),
            attribute("ThreadID", "thread_id"),
            element("Channel", "channel"),
            element("Computer", "computer"),
            attribute("UserID", "user_id"),
        );
        if let Some(user_data) = body["user_data"].as_object() {
            let (name, values) = user_data.iter().next().unwrap();
            let values = values.as_object().unwrap().iter();
            let values = values.filter(|(name, _)| !name.starts_with('@'));
            write!(out, "<UserData><{name} xmlns='urn:x'>").unwrap();
            for (name, value) in values {
                write!(out, "<{name}>{}</{name}>", text(value)).unwrap();
            }
            write!(out, "</{name}></UserData>").unwrap();
        } else {
            out += "<EventData>";
            for (name, value) in body["event_data"].as_object().into_iter().flatten() {
                write!(out, "<Data Name='{name}'>{}</Data>", text(value)).unwrap();
            }
            for value in body["data"].as_array().into_iter().flatten() {
                write!(out, "<Data>{}</Data>", text(value)).unwrap();
            }
            if let Some(binary) = body["binary"].as_str() {
                write!(out, "<Binary>{binary}</Binary>").unwrap();
            }
            out += "</EventData>";
        }
        if rendered {
            let shown = |tag: &str, value: &Value| match value {
                Value::Null => String::new(),
                value => format!("<{tag}>{}</{tag}>", text(value)),
            };
            write!(
                out,
                "<RenderingInfo Culture='en-US'>{}{}{}{}</RenderingInfo>",
                shown("Message", &body["message"]),
                shown("Level", &system["level_text"]),
                shown("Task", &system["task_text"]),
                shown("Opcode", &system["opcode_text"]),
            )
            .unwrap();
        }
        out + "</Event>"
    }

    /// `body` as dfe-receiver lays out a log record it took over OTLP.
    fn over_otlp(body: &Value, host: &str) -> Value {
        json!({
            "_signal": "log", "_timestamp": "2026-01-02T03:04:05.499152900Z",
            "_observed_timestamp": "2026-01-02T03:04:06Z", "trace_id": "", "span_id": "",
            "severity_text": "", "severity_number": 9, "body": body, "attributes": {},
            "resource": {"host.name": host, "os.type": "windows"},
            "scope_name": "", "scope_version": "",
        })
    }

    /// `body` as the receiver's default OTLP mode lays it out.
    fn otel_row(body: Value, host: &str) -> Value {
        let body = match body {
            Value::String(text) => text,
            body => body.to_string(),
        };
        json!({
            "Timestamp": "2026-01-02 03:04:05.499152900", "ObservedTimestamp": "",
            "TraceId": "", "SpanId": "", "SeverityText": "", "SeverityNumber": 0, "Body": body,
            "ServiceName": "", "LogAttributes": {"log.file.name": "the.log"},
            "ResourceAttributes": {"host.name": host, "os.type": "windows"}, "ScopeName": "",
            "ScopeVersion": "", "_timestamp_received": 1_767_323_046_000_i64, "_source": "main",
        })
    }

    /// The event as each shipper sends its XML, from the host named `host`.
    fn sent(event: &Value, host: &str) -> Vec<(&'static str, Value)> {
        let fluent = json!({
            "System": xml(event, false),
            "Message": event["message"],
            "StringInserts": ["a", 1, null],
        });
        let with = |more: Value| {
            let mut record = fluent.clone();
            let more = more.as_object().unwrap().clone();
            record.as_object_mut().unwrap().extend(more);
            record
        };
        vec![
            ("OpenTelemetry", over_otlp(&json!(xml(event, true)), host)),
            ("Fluent Bit", with(json!({"hostname": host}))),
            (
                "Fluent Bit over HTTP",
                with(json!({"date": 1_767_323_046.5, "hostname": host, "_source": "main"})),
            ),
            (
                "Fluent Bit over Forward",
                with(json!({
                    "hostname": host, "tag": "winevtlog.0", "timestamp": 1_767_323_046.5,
                    "_source": "fluent",
                })),
            ),
            (
                "Fluent Bit over Forward, labelled",
                with(json!({
                    "host": host, "tag": "winevtlog.0", "timestamp": 1_767_323_046.5,
                    "_source": "windows",
                })),
            ),
            (
                "Fluent Bit over OTLP",
                over_otlp(&with(json!({"hostname": host})), ""),
            ),
            (
                "Fluent Bit over OTLP, as a row",
                otel_row(with(json!({"hostname": host})), ""),
            ),
            (
                "OpenTelemetry, as a row",
                otel_row(json!(xml(event, true)), host),
            ),
        ]
    }

    /// What the event's own source and the one that reads every channel make of `record`, less what
    /// the shipper alone says.
    fn said(source: &str, record: Value) -> (Event, BTreeMap<String, Value>) {
        const SHIPPER: [&str; 7] = [
            "SourceModule",
            "event.created",
            "attributes",
            "resource.",
            "scope_",
            "tag",
            "_",
        ];
        let (out, unread) = run(source, record);
        assert_eq!(unread, []);
        let mut said = fields(&out);
        said.retain(|path, _| !SHIPPER.iter().any(|name| path.starts_with(name)));
        (out, said)
    }

    #[test]
    fn an_event_as_xml_gives_the_fields_its_beats_form_gives() {
        for case in windows_cases() {
            for source in [case.source.as_str(), FORWARDED] {
                let (_, theirs) = said(source, case.beats.clone());
                let event = &case.record["event"];
                let host = event["system"]["computer"].as_str().unwrap();
                for (shipper, record) in sent(event, host) {
                    let name = format!("{} from {shipper} through {source}", case.name);
                    let (out, mut ours) = said(source, record);
                    let mut want = theirs.clone();
                    // Fluent Bit's XML has no names in it, so a task we have none for is a number.
                    let number = json!(event["system"]["task"].to_string());
                    if shipper.starts_with("Fluent") && ours.get("winlog.task") == Some(&number) {
                        for path in ["winlog.task", "event.action"] {
                            ours.remove(path);
                            want.remove(path);
                        }
                    }
                    assert_eq!(ours, want, "{name}");
                    assert_ne!(out.get_str("event.kind"), Some("pipeline_error"), "{name}");
                    if source != FORWARDED {
                        let expect = case.expect.iter();
                        for (path, want) in expect.filter(|(path, _)| *path != "agent.name") {
                            assert_eq!(out.get(path), Some(want), "{name}: {path}");
                        }
                    }
                }
            }
        }
    }

    /// Over the records the receiver wrote for the real shippers.
    #[test]
    fn both_otlp_modes_give_the_same_document() {
        let mut read = 0;
        for otlp::tests::Sent { name, row, generic } in otlp::tests::sent() {
            if claim(generic.as_object().unwrap()).is_none() {
                continue;
            }
            read += 1;
            let ((_, ours), (out, theirs)) = (said(FORWARDED, row), said(FORWARDED, generic));
            assert_eq!(ours, theirs, "{name}");
            assert_eq!(out.get_str("event.code"), Some("4688"), "{name}");
            assert_eq!(out.get_str("host.name"), Some("WS01"), "{name}");
        }
        assert_eq!(read, 4);
    }

    /// What Fluent Bit 5.2.2 and an OpenTelemetry collector 0.167.0 sent from a Windows 11 host, the
    /// collector's as dfe-receiver's default OTLP mode wrote it. Each file has seven 4688s, seven of
    /// Sysmon's event 1 and one 4104.
    const REAL: [(&str, &str); 4] = [
        (
            "Fluent Bit, XML",
            include_str!("../../tests/windows/fluent-bit-xml.jsonl"),
        ),
        (
            "Fluent Bit, fields",
            include_str!("../../tests/windows/fluent-bit-plain.jsonl"),
        ),
        (
            "OpenTelemetry, XML",
            include_str!("../../tests/windows/otel-xml.jsonl"),
        ),
        (
            "OpenTelemetry, fields",
            include_str!("../../tests/windows/otel-plain.jsonl"),
        ),
    ];

    /// What every shipper says of an event, whatever it calls it.
    const SHARED: [&str; 9] = [
        "event.action",
        "event.code",
        "event.outcome",
        "event.provider",
        "log.level",
        "winlog.channel",
        "winlog.keywords",
        "winlog.opcode",
        "winlog.task",
    ];

    #[test]
    fn a_real_hosts_events_keep_what_each_shipper_sent() {
        let number = |text: &str| match text.strip_prefix("0x") {
            Some(hex) => u64::from_str_radix(hex, 16).unwrap(),
            None => text.parse().unwrap(),
        };
        let mut shared: BTreeMap<(String, String), (&str, Value)> = BTreeMap::new();
        for (shipper, file) in REAL {
            let mut read = BTreeMap::new();
            for line in file.lines() {
                let mut sent: Value = serde_json::from_str(line).unwrap();
                let is_fluent = shipper.starts_with("Fluent");
                if is_fluent {
                    // What its HTTP output puts beside the event.
                    sent["date"] = json!(1_767_323_046.5);
                }
                let text = |value: &Value| value.as_str().unwrap_or_default().to_owned();
                let xml = text(&sent["System"]) + &text(&sent["Body"]);
                let fields: Value = serde_json::from_str(&xml).unwrap_or_default();
                // The value of the event's own data named `name`, and nothing where it has no names.
                let value = |name: &str| {
                    let tag = format!("<Data Name='{name}'>");
                    let named = xml.split_once(&tag).map(|(_, rest)| rest);
                    let value = named.and_then(|rest| rest.split('<').next());
                    let value =
                        value.map(|value| value.replace("&quot;", "\"").replace("&gt;", ">"));
                    let value = value.or_else(|| Some(text(fields["event_data"].get(name)?)));
                    value.map(|value| value.replace("&amp;", "&"))
                };
                let time = match xml.split_once("SystemTime='") {
                    Some((_, time)) => time.split('\'').next().unwrap().to_owned(),
                    None if fields.is_object() => text(&fields["system_time"]),
                    None => {
                        let time = text(&sent["TimeCreated"]);
                        let time = chrono::DateTime::parse_from_str(&time, "%F %T %z").unwrap();
                        time.to_utc().format("%FT%T").to_string()
                    }
                };

                let mut opened = Event::new(sent.clone());
                otlp::open(&mut opened);
                let (_, channel) = claim(opened.as_value().as_object().unwrap()).unwrap();
                let own = reader_of(channel);
                for source in [own.source, FORWARDED] {
                    let (out, _) = said(source, sent.clone());
                    let name = format!("{shipper} through {source}: {:?}", out.get_str("message"));
                    assert_ne!(out.get_str("event.kind"), Some("pipeline_error"), "{name}");
                    assert_eq!(
                        out.get_str("host.name"),
                        Some("pc1.corp.acme.example"),
                        "{name}"
                    );
                    // Sysmon's pipeline takes the time in the event's own data.
                    let own = value("UtcTime").map(|time| time.replace(' ', "T"));
                    let millis = |time: &str| time[..time.len().min(23)].to_owned();
                    if let Some(own) = &own {
                        assert_ne!(millis(own), millis(&time), "{name}");
                    }
                    let want = millis(own.as_ref().unwrap_or(&time));
                    let got = out.get_str("@timestamp").unwrap();
                    assert!(got.starts_with(&want), "{name}: {got}, not {want}");
                    let id = out.get_str("event.code").unwrap().to_owned();
                    assert!(!out.has("date") && !out.has("body"), "{name}");
                    // Sysmon's pipeline writes the time of its own.
                    if is_fluent && id != "1" {
                        let created = Some("2026-01-02T03:04:06.500Z");
                        assert_eq!(out.get_str("event.created"), created, "{name}");
                    }
                    let record = out.get("winlog.record_id").unwrap().to_string();
                    let theirs = json!(SHARED.map(|path| out.get(path)));
                    let first = shared
                        .entry((source.to_owned(), record))
                        .or_insert((shipper, theirs.clone()));
                    assert_eq!(first.1, theirs, "{name}, not as {}", first.0);
                    let (task, message, copies): (_, _, &[_]) = match id.as_str() {
                        "1" => (
                            "Process Create (rule: ProcessCreate)",
                            "Process Create:",
                            &[
                                ("Image", "process.executable"),
                                ("ProcessId", "process.pid"),
                                ("CommandLine", "process.command_line"),
                                ("ParentImage", "process.parent.executable"),
                            ],
                        ),
                        "4688" => (
                            "Process Creation",
                            "A new process has been created.",
                            &[
                                ("NewProcessName", "process.executable"),
                                ("NewProcessId", "process.pid"),
                                ("ParentProcessName", "process.parent.executable"),
                            ],
                        ),
                        _ => (
                            "Execute a Remote Command",
                            "Creating Scriptblock text (1 of 1):",
                            &[("ScriptBlockText", "powershell.file.script_block_text")],
                        ),
                    };
                    assert_eq!(out.get_str("winlog.task"), Some(task), "{name}");
                    let first = out.get_str("message").and_then(|text| text.lines().next());
                    assert_eq!(first, Some(message), "{name}");
                    for (from, to) in copies {
                        let want = value(from).map(|value| {
                            if to.ends_with("pid") {
                                json!(number(&value))
                            } else {
                                json!(value)
                            }
                        });
                        assert_eq!(out.get(to), want.as_ref(), "{name}: {to}");
                    }
                    // The pipelines drop an empty value.
                    let listed = |list: &Value| {
                        let values = list.as_array().unwrap().iter();
                        values.filter(|value| **value != "").cloned().collect()
                    };
                    let want: Option<Vec<_>> =
                        xml.is_empty().then(|| listed(&sent["StringInserts"]));
                    let kept = out.get("winlog.string_inserts").map(listed);
                    assert_eq!(kept, want, "{name}");
                    *read.entry(id).or_insert(0) += 1;
                }
            }
            let want = [("1", 14), ("4104", 2), ("4688", 14)];
            let want = want.map(|(id, count)| (id.to_owned(), count));
            assert_eq!(read, BTreeMap::from(want), "{shipper}");
        }
    }

    #[test]
    fn an_event_a_collector_sent_is_its_own_hosts() {
        let case = windows_cases().next().unwrap();
        for (shipper, record) in sent(&case.record["event"], "collector.example.com") {
            let (out, _) = run(&case.source, record);
            assert_eq!(out.get_str("host.name"), Some("WS01"), "{shipper}");
            assert_eq!(
                out.get_str("agent.name"),
                Some("collector.example.com"),
                "{shipper}"
            );
        }
    }

    #[test]
    fn a_shippers_record_is_known_by_its_xml_or_its_fields() {
        let channel = "Microsoft-Windows-Sysmon/Operational";
        let parsed = json!({"record_id": 1, "channel": channel, "event_id": {"id": 1}});
        let plain = json!({"EventRecordID": 1, "Channel": channel, "ProviderName": "a"});
        let event = json!({"system": {"provider": "Microsoft-Windows-Sysmon", "event_id": 1,
            "channel": "microsoft-windows-sysmon/operational", "computer": "WS01"}});
        let windows = xml(&event, false);
        let linux = windows.replace("Microsoft-Windows-Sysmon'", "Linux-Sysmon'");
        let linux = linux.replace("Name='Linux-Sysmon'", "Name=\"Linux-Sysmon\"");
        let other = windows.replace("microsoft-windows-sysmon/operational", "Vendor/Admin");
        let sysmon = "filebeat.windows_sysmon_operational.default";
        let nxlog = json!({
            "EventID": 1, "Channel": channel, "SourceName": "a", "SourceModuleType": "im_msvistalog",
        });
        let mut from_a_file = nxlog.clone();
        from_a_file["SourceModuleType"] = json!("im_file");
        let not_nxlogs = json!({
            "EventID": 1, "Hostname": "WS01", "Channel": channel, "SourceName": "a", "Message": "x",
            "EventTime": "2026-01-02T03:04:05Z",
        });
        let over_gelf = json!({
            "version": "1.1", "host": "WS01", "short_message": "x", "_EventID": 1,
            "_Channel": channel, "_SourceName": "a", "_SourceModuleType": "im_msvistalog",
        });
        for (record, want) in [
            (not_nxlogs, None),
            (json!({"EventID": 1, "Hostname": "WS01"}), None),
            (
                json!({"EventID": 1, "SourceModuleType": "im_msvistalog"}),
                None,
            ),
            (over_gelf, None),
            (nxlog.clone(), Some(("im_msvistalog", sysmon))),
            (json!({"body": nxlog}), Some(("im_msvistalog", sysmon))),
            (
                json!({"EventXML": windows}),
                Some(("im_msvistalog", sysmon)),
            ),
            (from_a_file, None),
            (json!({"message": nxlog.to_string()}), None),
            (json!({"EventXML": linux}), None),
            (
                json!({"EventXML": "<Event><EventID>1</EventID></Event>"}),
                None,
            ),
            (
                json!({"Message": windows, "SourceModuleType": "im_msvistalog"}),
                None,
            ),
            (
                json!({"EventXML": "it said <Event xmlns='http://schemas.microsoft.com/win/'>"}),
                None,
            ),
            (json!({"System": windows}), Some(("winevtlog", sysmon))),
            (
                json!({"body": {"System": windows}}),
                Some(("winevtlog", sysmon)),
            ),
            (
                json!({"body": windows}),
                Some(("windows_event_log", sysmon)),
            ),
            (
                json!({"body": other}),
                Some(("windows_event_log", FORWARDED)),
            ),
            (json!({"body": parsed}), Some(("windows_event_log", sysmon))),
            (json!({"body": plain}), Some(("winevtlog", sysmon))),
            (plain.clone(), Some(("winevtlog", sysmon))),
            // The collector's fields come under `body` alone.
            (parsed.clone(), None),
            (
                json!({"body": {"record_id": 1, "channel": "Security", "event_id": 1}}),
                None,
            ),
            (json!({"EventRecordID": 1, "Channel": "Security"}), None),
            (json!({"System": linux}), None),
            (json!({"body": linux}), None),
            (json!({"message": windows}), None),
            // dfe-receiver's forwarded event is its own shape, not a shipper's.
            (
                json!({
                    "message": windows,
                    "winlog": {"computer_name": "WS01", "channel": channel,
                        "provider_name": "Microsoft-Windows-Sysmon", "event_id": "1",
                        "record_id": "7"},
                    "wec": {"subscription": "windows", "host": "ws01.corp.example.com",
                        "sign_in": "kerberos", "host_match": "name"},
                }),
                None,
            ),
            // Another program's XML.
            (json!({"body": "<EventList><Event/></EventList>"}), None),
            (json!({"body": "<Event><System/></Event>"}), None),
            (json!({"System": "<Event xmlns='urn:x'></Event>"}), None),
            (
                json!({"body": "<Event id='1'>http://schemas.microsoft.com/win/</Event>"}),
                None,
            ),
            (json!({"body": "<Event "}), None),
            (json!({"System": "C:\\Windows"}), None),
            (json!({"System": {"EventID": 1}, "body": 3}), None),
            (json!({}), None),
        ] {
            let keys = record.as_object().unwrap();
            let found = claim(keys).map(|(input, channel)| (input, reader_of(channel).source));
            assert_eq!(found, want, "{record}");
        }
    }

    #[test]
    fn xml_cut_short_fails_whole_and_says_why() {
        let case = windows_cases().next().unwrap();
        for (shipper, record) in sent(&case.record["event"], "WS01") {
            let mut record = Event::new(record);
            otlp::open(&mut record);
            let mut record = record.into_value();
            let at = if record["body"].is_string() {
                "/body"
            } else if record["body"].is_object() {
                "/body/System"
            } else {
                "/System"
            };
            let xml = record.pointer_mut(at).unwrap();
            *xml = json!(xml.as_str().unwrap()[..400]);
            let mut event = Event::new(record.clone());
            let error = unwrap(&mut event).expect_err("cut short").to_string();
            assert!(error.contains("event XML"), "{shipper}: {error}");
            assert_eq!(event.as_value(), &record, "{shipper}");
        }
    }

    /// The event as the collector parses it, with the host's texts where it asked for them. The
    /// older layout, a list of pairs, goes with the numbers.
    fn parsed(case: &Case, rendered: bool) -> Value {
        let event = &case.record["event"];
        let system = &event["system"];
        let shown = |key: &str| match (&system[key], &system[format!("{key}_text")]) {
            (_, Value::String(text)) if rendered => text.clone(),
            (Value::Null, _) => String::new(),
            (number, _) => number.to_string(),
        };
        let or = |key: &str, none: Value| match &system[key] {
            Value::Null => none,
            value => value.clone(),
        };
        let named = event["event_data"].as_object().into_iter().flatten();
        let named = named.map(|(name, value)| (name.clone(), value.clone()));
        let unnamed = event["data"].as_array().into_iter().flatten().cloned();
        let mut data = if rendered {
            let numbered = (1..).zip(unnamed);
            let numbered = numbered.map(|(n, value)| (format!("param{n}"), value));
            Value::Object(named.chain(numbered).collect())
        } else {
            let pairs = named.chain(unnamed.map(|value| (String::new(), value)));
            let pairs = pairs.map(|(name, value)| json!({ name: value }));
            json!({ "data": pairs.collect::<Vec<_>>() })
        };
        if event["binary"].is_string() {
            data["binary"] = event["binary"].clone();
        }
        let message = event["message"].as_str().unwrap_or_default();
        let mut body = json!({
            "event_id": {"id": system["event_id"], "qualifiers": or("qualifiers", json!(0))},
            "provider": {
                "name": system["provider"], "guid": or("provider_guid", json!("")),
                "event_source": "",
            },
            "system_time": system["time_created"], "computer": system["computer"],
            "channel": system["channel"], "record_id": system["record_id"],
            "version": or("version", json!(0)), "level": shown("level"), "task": shown("task"),
            "opcode": shown("opcode"), "keywords": [system["keywords"]], "message": "",
            "event_data": data, "correlation": {},
        });
        if system["process_id"].is_number() {
            let (process, thread) = (&system["process_id"], &system["thread_id"]);
            body["execution"] = json!({"process_id": process, "thread_id": thread});
        }
        if system["activity_id"].is_string() {
            body["correlation"]["activity_id"] = system["activity_id"].clone();
        }
        if system["user_id"].is_string() {
            body["security"] = json!({"user_id": system["user_id"]});
        }
        if let Some(user_data) = event["user_data"].as_object() {
            let (name, values) = user_data.iter().next().unwrap();
            let mut values = values.clone();
            values.as_object_mut().unwrap().shift_remove("@xmlns");
            body["user_data"] = json!({"name": name, "data": values});
        }
        if rendered {
            if case.beats["winlog"]["keywords"].is_array() {
                body["keywords"] = case.beats["winlog"]["keywords"].clone();
            }
            body["message"] = json!(message);
            if system["channel"] == "Security" {
                body["message"] = json!(message.lines().next());
                body["details"] = json!({"Subject": {"Account Name": "alice"}});
            }
            body["rendering_info"] = json!({
                "culture": "en-US", "message": message, "level": body["level"],
                "task": body["task"], "opcode": body["opcode"], "keywords": body["keywords"],
                "channel": "", "provider": "",
            });
        }
        body
    }

    /// Take out of both documents what `ours` could not name: a text of the host's that no table
    /// has, or a number with none.
    fn leave_out_unnamed(
        case: &Case,
        ours: &mut BTreeMap<String, Value>,
        want: &mut BTreeMap<String, Value>,
    ) {
        for (key, paths) in [
            ("task", &["winlog.task", "event.action"][..]),
            ("opcode", &["winlog.opcode"]),
            ("level", &["log.level"]),
        ] {
            let number = json!(case.record["event"]["system"][key].to_string());
            let kept = ours.remove(&format!("body.{key}")).is_some();
            if kept || ours.get(paths[0]) == Some(&number) {
                for path in paths {
                    ours.remove(*path);
                    want.remove(*path);
                }
            }
        }
    }

    #[test]
    fn an_event_the_collector_parsed_gives_the_fields_its_beats_form_gives() {
        for case in windows_cases() {
            let system = &case.record["event"]["system"];
            let host = system["computer"].as_str().unwrap();
            for (source, rendered) in [
                (case.source.as_str(), true),
                (FORWARDED, true),
                (case.source.as_str(), false),
            ] {
                let name = format!("{} through {source}, rendered {rendered}", case.name);
                let (_, mut want) = said(source, case.beats.clone());
                let (_, mut ours) = said(source, over_otlp(&parsed(&case, rendered), host));
                // The tables name every text of these three.
                let id = system["event_id"].as_u64().unwrap();
                if !rendered || ![1, 4688, 4104].contains(&id) {
                    leave_out_unnamed(&case, &mut ours, &mut want);
                }
                if !rendered {
                    want.remove("message");
                }
                // The collector writes 0 where an event has neither.
                for (path, key) in [("winlog.version", "version"), ("winlog.qualifiers", "")] {
                    if system[key].is_null() {
                        ours.remove(path);
                        want.remove(path);
                    }
                }
                assert_eq!(ours, want, "{name}");
            }
        }
    }

    /// What the collector can't say for certain stays where it put it.
    #[test]
    fn a_text_no_table_has_is_left_in_the_body() {
        let body = json!({
            "event_id": {"id": 100, "qualifiers": 0}, "record_id": 7, "channel": "Application",
            "provider": {"name": "Example App", "guid": "", "event_source": ""},
            "computer": "WS01", "system_time": "2026-01-02T03:04:05Z", "level": "Erreur",
            "task": "Aufgabe", "opcode": "Info", "keywords": ["Classic", "Klassisch"],
            "message": "It ran.", "details": {"Subject": {}, "Extra": "x"},
            "event_data": {"name": "Values", "a": "b", "data": [{"d": "e"}, "f", {"g": 1}]},
            "user_data": {"data": {"h": "i"}}, "debug_data": {"component": "c"},
            "execution": {"process_id": 4, "thread_id": 8, "session_id": 1},
        });
        let (out, _) = run(
            "filebeat.system_application.default",
            over_otlp(&body, "WS01"),
        );
        assert_eq!(
            out.get("body"),
            Some(&json!({
                "level": "Erreur", "task": "Aufgabe", "keywords": ["Klassisch"],
                "details": {"Subject": {}, "Extra": "x"},
                "event_data": {"name": "Values", "data": ["f", {"g": 1}]},
                "user_data": {"data": {"h": "i"}}, "debug_data": {"component": "c"},
                "execution": {"session_id": 1},
            }))
        );
        for (path, want) in [
            ("winlog.opcode", json!("Info")),
            ("winlog.keywords", json!(["Classic"])),
            ("winlog.event_data", json!({"d": "e", "a": "b"})),
            ("message", json!("It ran.")),
        ] {
            assert_eq!(out.get(path), Some(&want), "{path}");
        }
        for path in ["winlog.task", "log.level"] {
            assert!(!out.has_value(path), "{path}");
        }
    }

    /// The event as Fluent Bit sends it with neither option set, `more` among it.
    fn plain(event: &Value, more: &Value) -> Value {
        let system = &event["system"];
        let guid = system["provider_guid"].as_str().map(str::to_uppercase);
        let mut record = json!({
            "ProviderGuid": guid, "TimeCreated": "2026-01-02 14:04:05 +1100",
            "UserID": system["user_id"], "Message": event["message"], "hostname": "WS01",
        });
        for (key, name) in FLUENT {
            if name != "provider_guid" {
                record[key] = system[name].clone();
            }
        }
        let more = more.as_object().unwrap().clone();
        record.as_object_mut().unwrap().extend(more);
        record
    }

    #[test]
    fn fluent_bits_fields_with_named_data_give_the_fields_the_beats_form_gives() {
        let mut read = 0;
        for case in windows_cases() {
            let event = &case.record["event"];
            if event["user_data"].is_object() || event["data"].is_array() {
                continue;
            }
            read += 1;
            let record = plain(event, &json!({"EventData": event["event_data"]}));
            for record in [over_otlp(&record, ""), otel_row(record.clone(), ""), record] {
                let (_, mut want) = said(&case.source, case.beats.clone());
                let (_, mut ours) = said(&case.source, record);
                leave_out_unnamed(&case, &mut ours, &mut want);
                // It sends whole seconds.
                for path in ["@timestamp", "winlog.time_created"] {
                    let (ours, want) = (ours.remove(path), want.remove(path));
                    let second =
                        |time: Option<Value>| time.map(|time| time.to_string()[..20].to_owned());
                    assert_eq!(second(ours), second(want), "{}: {path}", case.name);
                }
                assert_eq!(ours, want, "{}", case.name);
            }
        }
        assert!(read >= 4, "{read}");
    }

    #[test]
    fn fluent_bits_values_with_no_names_are_kept_and_given_none() {
        let values = json!(["S-1-5-18", 5996, true, "alice"]);
        for case in windows_cases() {
            let blank = json!({"StringInserts": values, "UserID": ""});
            let record = plain(&case.record["event"], &blank);
            let (out, _) = run(&case.source, record);
            assert!(!out.has("winlog.user"), "{}", case.name);
            assert_eq!(
                out.get("winlog.string_inserts"),
                Some(&values),
                "{}",
                case.name
            );
            assert!(!out.has("winlog.event_data"), "{}", case.name);
            let computer = &case.record["event"]["system"]["computer"];
            assert_eq!(out.get("host.name"), Some(computer), "{}", case.name);
        }
    }

    /// The event as `to_json()` writes it under the HTTP config of dfe-receiver's `docs/nxlog.md`, by
    /// `NXLog`'s manual, `more` among it.
    fn from_nxlog(event: &Value, more: &Value) -> Value {
        let system = &event["system"];
        let guid = system["provider_guid"].as_str().map(str::to_uppercase);
        let time = system["time_created"].as_str().unwrap();
        let time = chrono::DateTime::parse_from_rfc3339(time).unwrap();
        let time = time.with_timezone(&chrono::FixedOffset::east_opt(39_600).unwrap());
        let mut record = json!({
            "EventTime": time.format("%Y-%m-%dT%H:%M:%S%.6f%:z").to_string(),
            "Hostname": system["computer"], "Keywords": system["keywords"],
            "LevelValue": system["level"], "EventType": "INFO", "SeverityValue": 2,
            "Severity": "INFO", "EventID": system["event_id"], "SourceName": system["provider"],
            "ProviderGuid": guid, "Version": system["version"], "TaskValue": system["task"],
            "OpcodeValue": system["opcode"], "RecordNumber": system["record_id"],
            "ActivityID": system["activity_id"], "ExecutionProcessID": system["process_id"],
            "ExecutionThreadID": system["thread_id"], "Channel": system["channel"],
            "UserID": system["user_id"], "Message": event["message"],
            "Category": system["task_text"], "Opcode": system["opcode_text"],
            "Level": system["level_text"], "EventReceivedTime": "2026-01-02T14:04:06.5+11:00",
            "SourceModuleName": "windows_security", "SourceModuleType": "im_msvistalog",
        });
        let named = event["event_data"].as_object().cloned().unwrap_or_default();
        let more = more.as_object().unwrap().clone();
        record.as_object_mut().unwrap().extend(named);
        record.as_object_mut().unwrap().extend(more);
        record
    }

    #[test]
    fn nxlogs_xml_gives_the_fields_the_beats_form_gives() {
        for case in windows_cases() {
            let event = &case.record["event"];
            let xml = xml(event, false);
            let whole = from_nxlog(event, &json!({"EventXML": xml, "_source": "main"}));
            for (sent, record) in [("all", whole), ("the XML", json!({"EventXML": xml}))] {
                for source in [case.source.as_str(), FORWARDED] {
                    let name = format!("{}, {sent} through {source}", case.name);
                    let (_, mut want) = said(source, case.beats.clone());
                    let (_, mut ours) = said(source, record.clone());
                    if sent == "the XML" {
                        // The host's texts are beside the XML.
                        want.remove("message");
                        ours.remove("message");
                        leave_out_unnamed(&case, &mut ours, &mut want);
                    }
                    assert_eq!(ours, want, "{name}");
                }
            }
        }
    }

    #[test]
    fn nxlogs_own_fields_give_the_fields_the_beats_form_gives() {
        let mut read = 0;
        for case in windows_cases() {
            let event = &case.record["event"];
            if event["user_data"].is_object() || event["data"].is_array() {
                continue;
            }
            read += 1;
            let whole = xml(event, false);
            let (_, section) = whole.split_once("</System>").unwrap();
            let section = section.strip_suffix("</Event>").unwrap();
            for more in [json!({}), json!({"EventData": section})] {
                for source in [case.source.as_str(), FORWARDED] {
                    let (_, mut want) = said(source, case.beats.clone());
                    let (_, mut ours) = said(source, from_nxlog(event, &more));
                    // It sends microseconds.
                    for path in ["@timestamp", "winlog.time_created"] {
                        let (ours, want) = (ours.remove(path), want.remove(path));
                        let second = |time: Option<Value>| {
                            time.map(|time| time.to_string()[..20].to_owned())
                        };
                        assert_eq!(second(ours), second(want), "{}: {path}", case.name);
                    }
                    assert_eq!(ours, want, "{} with {more}", case.name);
                }
            }
        }
        assert!(read >= 4, "{read}");
    }

    /// The sample of a logon in `NXLog`'s documentation, which an older version wrote.
    #[test]
    fn what_nxlog_does_not_say_for_certain_stays_where_it_was() {
        let logon = json!({
            "EventTime": "2026-01-02 14:04:05", "Hostname": "PC-1",
            "Keywords": -9_214_364_837_600_034_816_i64, "EventType": "AUDIT_SUCCESS",
            "SeverityValue": 2, "Severity": "INFO", "EventID": 4624, "Version": 2, "Task": 12544,
            "SourceName": "Microsoft-Windows-Security-Auditing", "OpcodeValue": 0,
            "RecordNumber": 2747, "ProcessID": 576, "ThreadID": 2816, "Channel": "Security",
            "Category": "%1", "Domain": "CORP", "TargetUserName": "alice", "LogonType": "3",
            "KeyLength": 0, "LogFileCleared.SubjectUserSid": "S-1-5-18", "Extra": {"a": 1},
            "EventReceivedTime": "2026-01-02 14:04:06", "SourceModuleName": "in",
            "SourceModuleType": "im_msvistalog", "_timestamp_received": 1_767_323_046_000_i64,
        });
        let (out, _) = run("filebeat.system_security.default", logon.clone());
        for (path, want) in [
            ("event.code", json!("4624")),
            ("event.outcome", json!("success")),
            ("log.level", json!("information")),
            ("host.name", json!("PC-1")),
            ("winlog.event_data.TargetUserName", json!("alice")),
            ("winlog.event_data.KeyLength", json!("0")),
            ("winlog.keywords", json!(["Audit Success"])),
        ] {
            assert_eq!(out.get(path), Some(&want), "{path}");
        }
        for name in [
            "EventTime",
            "ProcessID",
            "ThreadID",
            "Category",
            "Domain",
            "LogFileCleared.SubjectUserSid",
            "Extra",
            "EventReceivedTime",
        ] {
            let kept = out.as_value().get(name);
            assert_eq!(kept, logon.get(name), "{name}");
            let data = out.get("winlog.event_data").unwrap();
            assert!(data.get(name).is_none(), "{name}");
        }
        assert!(out.has_value("@timestamp"));
        assert!(!out.has("winlog.process"));
    }

    #[test]
    fn a_security_event_names_its_process_by_number() {
        let sent = |id: u32| {
            json!({
                "EventTime": "2026-01-02 14:04:05", "Hostname": "PC-1", "EventID": id,
                "SourceName": "Microsoft-Windows-Security-Auditing", "Channel": "Security",
                "SeverityValue": 2, "Severity": "INFO", "EventType": "AUDIT_SUCCESS",
                "RecordNumber": 2747, "SourceModuleName": "in",
                "SourceModuleType": "im_msvistalog",
            })
        };
        for (id, data, want) in [
            (4703, json!({"ProcessId": "0x1f4"}), Some(500)),
            (4616, json!({"ProcessId": "0x4"}), Some(4)),
            (
                4696,
                json!({"ProcessId": "0x3e8", "TargetProcessId": "0x1f4"}),
                Some(1000),
            ),
            (
                4688,
                json!({"ProcessId": "0x3e8", "NewProcessId": "0x1f4"}),
                Some(500),
            ),
            (4688, json!({"ProcessId": "0x3e8"}), None),
            (4703, json!({"ProcessId": "-"}), None),
        ] {
            let mut event = sent(id);
            let fields = event.as_object_mut().unwrap();
            fields.extend(data.as_object().unwrap().clone());
            let (out, _) = run("filebeat.system_security.default", event);
            let want = want.map(|pid| json!(pid));
            assert_eq!(out.get("process.pid"), want.as_ref(), "{id} {data}");
        }
    }

    #[test]
    fn a_process_id_is_read_only_where_it_is_the_events_own() {
        let security = "Microsoft-Windows-Security-Auditing";
        let pid = json!({"ProcessId": "0x1f4"});
        for (provider, code, id, process, data, want) in [
            (
                security,
                json!("5156"),
                json!("5156"),
                json!({}),
                json!({"ProcessID": "1048"}),
                json!(1048),
            ),
            (
                security,
                json!("5158"),
                json!("5158"),
                json!({}),
                json!({"ProcessId": 3440}),
                json!(3440),
            ),
            (
                security,
                json!("4703"),
                json!("4703"),
                json!({"pid": 7}),
                pid.clone(),
                json!(7),
            ),
            (
                security,
                json!(4688),
                json!("4688"),
                json!({}),
                pid.clone(),
                Value::Null,
            ),
            (
                security,
                Value::Null,
                json!(4688),
                json!({}),
                pid.clone(),
                Value::Null,
            ),
            (
                "Microsoft-Windows-Sysmon",
                json!("1"),
                json!("1"),
                json!({}),
                pid.clone(),
                Value::Null,
            ),
        ] {
            let mut event = Event::from(json!({
                "event": {"code": code}, "process": process,
                "winlog": {"provider_name": provider, "event_id": id, "event_data": data},
            }));
            dfe_painless::windows::name_process(&mut event);
            let got = event.get("process.pid").unwrap_or(&Value::Null);
            assert_eq!(got, &want, "{provider} {code} {id}");
            assert_eq!(event.get("winlog.event_data"), Some(&data));
        }
    }

    #[test]
    fn a_field_nxlog_was_told_to_add_is_not_the_events_where_it_names_those() {
        let case = windows_cases()
            .find(|case| case.record["event"]["system"]["event_id"] == 4688)
            .unwrap();
        let event = &case.record["event"];
        let whole = xml(event, false);
        for named in [
            json!({"EventXML": whole}),
            json!({"EventData": "<EventData><Data Name='NewProcessId'>0x1</Data></EventData>"}),
        ] {
            let mut record = from_nxlog(event, &named);
            record["Site"] = json!("syd");
            let (out, _) = run(&case.source, record);
            assert_eq!(out.get_str("Site"), Some("syd"), "{named}");
            assert!(!out.has("winlog.event_data.Site"), "{named}");
        }
    }

    #[test]
    fn nxlogs_account_goes_with_its_id() {
        let case = windows_cases().next().unwrap();
        let account = json!({
            "UserID": "S-1-5-18", "Domain": "NT AUTHORITY", "AccountName": "SYSTEM",
            "AccountType": "User",
        });
        let event = &case.record["event"];
        let mut with_xml = from_nxlog(event, &account);
        with_xml["EventXML"] = json!(xml(event, false));
        for record in [from_nxlog(event, &account), with_xml] {
            let (out, _) = run(FORWARDED, record);
            for (path, want) in [
                ("winlog.user.identifier", "S-1-5-18"),
                ("winlog.user.domain", "NT AUTHORITY"),
                ("winlog.user.name", "SYSTEM"),
            ] {
                assert_eq!(out.get_str(path), Some(want), "{path}");
            }
        }
    }

    /// `case` as each sender has it, with `time` for the event's own.
    fn timed(case: &Case, time: &str) -> Vec<(&'static str, Value)> {
        let mut record = case.record.clone();
        record["event"]["system"]["time_created"] = json!(time);
        let host = record["event"]["system"]["computer"].as_str().unwrap();
        let mut all = sent(&record["event"], host);
        let of_fields = Case {
            record: record.clone(),
            ..windows_cases().find(|own| own.name == case.name).unwrap()
        };
        all.push((
            "OpenTelemetry's fields",
            over_otlp(&parsed(&of_fields, true), host),
        ));
        let mut beats = case.beats.clone();
        beats["winlog"]["time_created"] = json!(time);
        all.push(("Beats", beats));
        all.push(("hyperi-agent", record));
        for (_, record) in &mut all {
            record["_timestamp_received"] = json!(1_767_323_046_000_i64);
        }
        all
    }

    #[test]
    fn a_time_that_cannot_be_read_costs_the_time_alone() {
        const TIMES: [&str; 5] = ["", "yesterday", "2026-13-45T99:00:00Z", "2/01/2026", " UTC"];
        let is_time = |path: &str| path == "@timestamp" || path.starts_with("winlog.time_created");
        for case in windows_cases() {
            for source in [case.source.as_str(), FORWARDED] {
                let good = timed(&case, "2026-01-02T03:04:05.499152Z");
                for time in TIMES {
                    for ((shipper, bad), (_, good)) in timed(&case, time).into_iter().zip(&good) {
                        let name = format!("{} from {shipper} at {time:?}", case.name);
                        let (out, mut ours) = said(source, bad);
                        let (_, mut want) = said(source, good.clone());
                        assert!(out.has_value("@timestamp"), "{name}");
                        let text = out.get_str("winlog.time_created_text");
                        assert_eq!(text.unwrap_or_default(), time, "{name}");
                        ours.retain(|path, _| !is_time(path));
                        want.retain(|path, _| !is_time(path));
                        assert_eq!(ours, want, "{name}");
                    }
                }
            }
        }
    }

    #[test]
    fn a_time_written_with_utc_is_read() {
        for case in windows_cases() {
            let written = timed(&case, "2026-01-02 03:04:05.499152 UTC");
            let good = timed(&case, "2026-01-02T03:04:05.499152Z");
            for ((shipper, written), (_, good)) in written.into_iter().zip(good) {
                let (_, ours) = said(&case.source, written);
                let (_, want) = said(&case.source, good);
                assert_eq!(ours, want, "{} from {shipper}", case.name);
            }
        }
    }

    /// Fluent Bit's own fields have a time of their own form.
    #[test]
    fn a_fluent_bit_time_that_cannot_be_read_stays_where_it_was() {
        for case in windows_cases() {
            let mut record = plain(&case.record["event"], &json!({"TimeCreated": "yesterday"}));
            record["_timestamp_received"] = json!(1_767_323_046_000_i64);
            let (out, _) = run(&case.source, record);
            assert_eq!(
                out.get_str("TimeCreated"),
                Some("yesterday"),
                "{}",
                case.name
            );
            assert!(out.has_value("@timestamp"), "{}", case.name);
            assert_ne!(out.get_str("event.kind"), Some("pipeline_error"));
        }
    }

    /// Fluent Bit sends an account the host knows by its name, where the event has its SID.
    #[test]
    fn an_accounts_name_is_never_its_id() {
        let security =
            windows_cases().find(|case| case.record["event"]["system"]["event_id"] == 4688);
        let security = security.unwrap();
        let more = json!({
            "UserID": "CORP\\alice",
            "EventData": {"SubjectUserSid": "CORP\\alice", "SubjectUserName": "alice", "Id": 7},
        });
        let (out, _) = run(&security.source, plain(&security.record["event"], &more));
        assert_eq!(out.get_str("winlog.user.name"), Some("alice"));
        assert_eq!(out.get_str("winlog.user.domain"), Some("CORP"));
        assert_eq!(out.get("winlog.event_data.Id"), Some(&json!("7")));
        assert_eq!(
            out.get("EventData"),
            Some(&json!({"SubjectUserSid": "CORP\\alice"}))
        );
        assert!(!out.has_value("user.id"));
    }
}
