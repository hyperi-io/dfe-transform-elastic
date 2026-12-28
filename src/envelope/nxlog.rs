// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `NXLog`'s names for a Windows event, from `im_msvistalog` through `to_json()`.
//!
//! The fields of `System` and the event's own values are side by side in one flat object. The names
//! and forms here are those of its manual.

use std::borrow::Cow;
use std::collections::HashSet;

use serde_json::{Map, Value, json};

use super::RECEIVER_KEYS;
use super::event_xml;
use super::hyperi_agent::{keyword, text};

/// Its name for a field of `System`, and the body's.
const SYSTEM: [(&str, &str); 21] = [
    ("SourceName", "provider"),
    ("ProviderGuid", "provider_guid"),
    ("EventID", "event_id"),
    ("Version", "version"),
    ("LevelValue", "level"),
    ("Level", "level_text"),
    ("TaskValue", "task"),
    // Community Edition's.
    ("Task", "task"),
    ("Category", "task_text"),
    ("OpcodeValue", "opcode"),
    ("Opcode", "opcode_text"),
    ("Keywords", "keywords"),
    ("RecordNumber", "record_id"),
    ("ActivityID", "activity_id"),
    ("RelatedActivityID", "related_activity_id"),
    ("ExecutionProcessID", "process_id"),
    ("ExecutionThreadID", "thread_id"),
    ("Channel", "channel"),
    ("Hostname", "computer"),
    ("EventTime", "time_created"),
    ("UserID", "user_id"),
];

/// Its names for the account of `UserID`.
const ACCOUNT: [(&str, &str); 3] = [
    ("Domain", "domain"),
    ("AccountName", "name"),
    ("AccountType", "type"),
];

/// Its other names, which no value of the event's can be told from.
const OTHER: [&str; 5] = [
    // Community Edition's, whose names ignore case, so an event's own `ProcessId` is this too.
    "ProcessID",
    "ThreadID",
    "EventData",
    "UserData",
    "ERROR_EVT_UNRESOLVED",
];

/// What it works out from the event's level, by the name it gives it.
const EVENT_TYPES: [(&str, &str); 7] = [
    ("CRITICAL", "critical"),
    ("ERROR", "error"),
    ("WARNING", "warning"),
    ("INFO", "information"),
    ("VERBOSE", "verbose"),
    ("AUDIT_SUCCESS", "information"),
    ("AUDIT_FAILURE", "information"),
];
const SEVERITIES: [&str; 5] = ["DEBUG", "INFO", "WARNING", "ERROR", "CRITICAL"];

/// What the record says of the sender and not of the event.
const SENDER: [&str; 3] = ["EventReceivedTime", "SourceModuleName", "SourceModuleType"];

/// The channel of the event `record` has as `NXLog`'s own fields.
pub(super) fn channel(record: &Map<String, Value>) -> Option<&str> {
    let said = |key: &str| record.get(key).and_then(Value::as_str);
    let is_event = said("SourceModuleType") == Some("im_msvistalog")
        && record.contains_key("EventID")
        && record.contains_key("SourceName");
    said("Channel").filter(|_| is_event)
}

/// The body of an event sent as fields, taken out of `own`. A field that can't be read for certain
/// stays there and is counted.
pub(super) fn fields(own: &mut Map<String, Value>) -> Map<String, Value> {
    let mut body = Map::from_iter([("system".into(), Value::Object(system(own)))]);
    let mut is_named = false;
    // Its later versions send the section's XML beside the values.
    for section in ["EventData", "UserData"] {
        let xml = own.get(section).and_then(Value::as_str);
        let read = xml.map(|xml| event_xml::body(&format!("<Event>{xml}</Event>")));
        if let Some(Ok(mut read)) = read {
            own.shift_remove(section);
            read.shift_remove("system");
            body.extend(read);
            is_named = true;
        }
    }
    put_message(&mut body, own);
    if is_named {
        remove_copies(own, &body);
    } else {
        let is_value = |(name, value): &(String, Value)| is_data(name) && !is_nested(value);
        let (values, rest): (Map<_, _>, Map<_, _>) =
            std::mem::take(own).into_iter().partition(is_value);
        *own = rest;
        let values = values.into_iter().filter(|(_, value)| !value.is_null());
        // `AddPrefix` names the section too.
        let values = values.map(|(name, value)| match name.strip_prefix("EventData.") {
            Some(name) => (name.to_owned(), json!(text(value))),
            None => (name, json!(text(value))),
        });
        body.insert("event_data".into(), values.collect());
    }
    let unread = own.keys().filter(|name| is_own(name) || name.contains('.'));
    metrics::counter!("event_fields_unread_total").increment(unread.count() as u64);
    body
}

/// Add to the `body` its XML gave what `NXLog` alone says of the event, and take the copies of
/// the rest out of `own`.
pub(super) fn add_to(body: &mut Map<String, Value>, own: &mut Map<String, Value>) {
    let mut said = system(own);
    if let Some(Value::Object(system)) = body.get_mut("system") {
        // The account goes ahead of its id, which is put in it.
        let id = system.shift_remove_entry("user_id");
        for key in ["level_text", "task_text", "opcode_text", "user"] {
            if let Some(value) = said.shift_remove(key) {
                system.entry(key).or_insert(value);
            }
        }
        system.extend(id);
    }
    put_message(body, own);
    own.retain(|name, _| !is_own(name));
    remove_copies(own, body);
}

fn put_message(body: &mut Map<String, Value>, own: &mut Map<String, Value>) {
    if let Some(Value::String(text)) = own.shift_remove("Message") {
        body.entry("message").or_insert(Value::String(text));
    }
}

/// The time in `key`, as UTC, where it names its zone.
pub(super) fn time(own: &mut Map<String, Value>, key: &str) -> Option<Value> {
    let time = read("time_created", own.get(key)?)?;
    own.shift_remove(key);
    Some(time)
}

/// The fields of `System`, taken out of `own`.
fn system(own: &mut Map<String, Value>) -> Map<String, Value> {
    let mut system = Map::new();
    // The account is the event's own only beside its id.
    if own.get("UserID").is_some_and(Value::is_string) {
        let of = |(from, to): (&str, &str)| Some((to.to_owned(), own.shift_remove(from)?));
        let account: Map<_, _> = ACCOUNT.into_iter().filter_map(of).collect();
        // An id NXLog looked up is the name again.
        if account.get("name").is_some() && account.get("name") == own.get("UserID") {
            own.shift_remove("UserID");
        }
        if !account.is_empty() {
            system.insert("user".into(), Value::Object(account));
        }
    }
    for (from, to) in SYSTEM {
        let Some(value) = own.get(from) else { continue };
        if value.is_null() || value == "" {
            own.shift_remove(from);
        } else if let Some(value) = read(to, value).filter(|_| !system.contains_key(to)) {
            own.shift_remove(from);
            system.insert(to.into(), value);
        }
    }
    let event_type = own.get("EventType").and_then(Value::as_str);
    let level = EVENT_TYPES
        .iter()
        .find(|(name, _)| event_type == Some(name));
    if let Some((_, level)) = level {
        own.shift_remove("EventType");
        system.entry("level_text").or_insert_with(|| json!(level));
    }
    let severity = own.get("Severity").and_then(Value::as_str);
    if severity.is_some_and(|name| SEVERITIES.contains(&name)) {
        own.shift_remove("Severity");
    }
    own.shift_remove("SeverityValue");
    system
}

/// `value` as the body has the field named `to`, or `None` where it can't be read for certain.
fn read(to: &str, value: &Value) -> Option<Value> {
    let said = value.as_str();
    match to {
        "event_id" | "version" | "level" | "task" | "opcode" | "record_id" | "process_id"
        | "thread_id" => {
            let number = said.map_or_else(|| value.as_u64(), |said| said.parse().ok());
            number.map(|number| json!(number))
        }
        // A signed number in Community Edition, where the top bit is most events'.
        "keywords" => {
            let signed = |number: i64| number.cast_unsigned();
            let mask = match said {
                Some(said) => keyword(said)
                    .or_else(|| said.parse().ok())
                    .or_else(|| said.parse().ok().map(signed)),
                None => value.as_u64().or_else(|| value.as_i64().map(signed)),
            };
            mask.map(|mask| json!(format!("{mask:#x}")))
        }
        "time_created" => {
            let time = chrono::DateTime::parse_from_rfc3339(said?).ok()?.to_utc();
            Some(json!(
                time.to_rfc3339_opts(chrono::SecondsFormat::AutoSi, true)
            ))
        }
        "user_id" => said
            .filter(|said| said.starts_with("S-1-"))
            .map(Value::from),
        // The event's XML has a GUID in small letters.
        "provider_guid" | "activity_id" | "related_activity_id" => {
            said.map(|guid| json!(guid.to_lowercase()))
        }
        // A `%1` is a text the host couldn't look up.
        _ => said.filter(|said| !said.starts_with('%')).map(Value::from),
    }
}

/// Whether `name` is one `NXLog` gives a field of its own.
fn is_own(name: &str) -> bool {
    let names = |list: &[(&str, &str)]| list.iter().any(|(own, _)| *own == name);
    names(&SYSTEM) || names(&ACCOUNT) || OTHER.contains(&name) || name.starts_with("UserData.")
}

/// Whether `name` is a value of the event's, where nothing else in the record says which are.
fn is_data(name: &str) -> bool {
    let plain = name.strip_prefix("EventData.").unwrap_or(name);
    let is_ours = plain.starts_with('_') || RECEIVER_KEYS.contains(&plain);
    !(is_ours || plain.contains('.') || SENDER.contains(&plain) || is_own(name))
}

fn is_nested(value: &Value) -> bool {
    value.is_object() || value.is_array()
}

/// Take out of `own` each field that says again what one of the same name in `body` says.
fn remove_copies(own: &mut Map<String, Value>, body: &Map<String, Value>) {
    fn collect<'a>(value: &'a Value, said: &mut HashSet<(String, Cow<'a, str>)>) {
        for (key, value) in value.as_object().into_iter().flatten() {
            if let Value::String(value) = value {
                said.insert((key.to_ascii_lowercase(), value.into()));
            } else {
                collect(value, said);
            }
        }
    }
    let mut said = HashSet::new();
    for section in ["event_data", "user_data"] {
        if let Some(section) = body.get(section) {
            collect(section, &mut said);
        }
    }
    own.retain(|name, value| {
        let name = name.rsplit('.').next().unwrap_or(name);
        !said.contains(&(name.to_ascii_lowercase(), text(value.clone()).into()))
    });
}
