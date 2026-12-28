// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! An OTLP log as dfe-receiver sends it in its default mode, `hyperdx`.
//!
//! That mode writes a row of the `otel_logs` table. It is renamed here to what the
//! `generic` mode sends, so everything after reads one form.

use dfe_runtime::Event;
use serde_json::{Value, json};

use super::hyperi_agent;

/// Each column, and the generic mode's name for it.
const ROW: [(&str, &str); 11] = [
    ("Timestamp", "_timestamp"),
    ("ObservedTimestamp", "_observed_timestamp"),
    ("TraceId", "trace_id"),
    ("SpanId", "span_id"),
    ("SeverityText", "severity_text"),
    ("SeverityNumber", "severity_number"),
    ("Body", "body"),
    ("LogAttributes", "attributes"),
    ("ResourceAttributes", "resource"),
    ("ScopeName", "scope_name"),
    ("ScopeVersion", "scope_version"),
];

/// Rename a row to the generic record.
///
/// A row's body is text whatever the sender put there, so an object's JSON is made one again. Not
/// hyperi-agent's, which can be a message that is JSON.
pub(super) fn open(event: &mut Event) {
    let Some(row) = event.as_value_mut().as_object_mut() else {
        return;
    };
    let is_object = |key: &str| row.get(key).is_some_and(Value::is_object);
    if !row.get("Body").is_some_and(Value::is_string)
        || !(is_object("LogAttributes") || is_object("ResourceAttributes"))
    {
        return;
    }
    for (from, to) in ROW {
        let Some(value) = row.shift_remove(from) else {
            continue;
        };
        let value = match (from, value) {
            ("Timestamp" | "ObservedTimestamp", Value::String(time)) if !time.is_empty() => {
                json!(format!("{}Z", time.replacen(' ', "T", 1)))
            }
            (_, value) => value,
        };
        row.insert(to.into(), value);
    }
    // The resource has it as `service.name`.
    row.shift_remove("ServiceName");
    row.insert("_signal".into(), json!("log"));
    if !hyperi_agent::is_ours(row)
        && let Some(body) = row.get_mut("body")
        && let Some(object) = body.as_str().and_then(object)
    {
        *body = object;
    }
}

/// The object `text` is the JSON of.
pub(super) fn object(text: &str) -> Option<Value> {
    if !text.trim_start().starts_with('{') {
        return None;
    }
    let value = Event::from_json(text).ok()?.into_value();
    value.is_object().then_some(value)
}

/// The list `text` is the JSON of.
pub(super) fn list(text: &str) -> Option<Value> {
    let value = Event::from_json(text).ok()?.into_value();
    value.is_array().then_some(value)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
pub(super) mod tests {
    use super::*;
    use crate::envelope::hyperi_agent::tests::{fields, run};
    use crate::envelope::{detect, linux};

    /// What one shipper sent, as dfe-receiver wrote it in each mode.
    #[derive(serde::Deserialize)]
    pub struct Sent {
        pub name: String,
        pub row: Value,
        pub generic: Value,
    }

    pub fn sent() -> Vec<Sent> {
        let file = include_str!("../../tests/otlp/logs.json");
        let mut file: Value = serde_json::from_str(file).expect("the fixture is JSON");
        serde_json::from_value(file["records"].take()).expect("the records are pairs")
    }

    fn opened(record: Value) -> Value {
        let mut event = Event::new(record);
        open(&mut event);
        event.into_value()
    }

    #[test]
    fn a_row_opens_to_what_the_generic_mode_sends() {
        for Sent { name, row, generic } in sent() {
            let ours = opened(row);
            let mut theirs = opened(generic.clone());
            assert_eq!(theirs, generic, "{name}: a generic record is left alone");
            // A row takes the time it was seen where the event had none.
            if theirs["_timestamp"] == "" {
                theirs["_timestamp"] = theirs["_observed_timestamp"].clone();
            }
            // Text that is an object's JSON can't be told from an object.
            if let Some(body) = theirs["body"].as_str().and_then(object) {
                theirs["body"] = body;
            }
            assert_eq!(ours, theirs, "{name}");
        }
    }

    #[test]
    fn both_modes_give_a_linux_host_the_same_document() {
        let mut read = 0;
        for Sent { name, row, generic } in sent() {
            let body = generic["body"].as_str().unwrap_or_default();
            if linux::in_text(body).is_none() {
                continue;
            }
            read += 1;
            let (ours, unread) = run(linux::SYSMON.source, row);
            let (theirs, _) = run(linux::SYSMON.source, generic);
            assert_eq!(unread, [], "{name}");
            assert_eq!(fields(&ours), fields(&theirs), "{name}");
            assert!(ours.has_value("host.name"), "{name}");
        }
        assert_eq!(read, 4);
    }

    #[test]
    fn a_line_of_json_is_the_message_in_both_modes() {
        let line = r#"{"eventType":"user.session.start","count":3}"#;
        let mut read = 0;
        for Sent { name, row, generic } in sent() {
            if generic["body"] != line {
                continue;
            }
            read += 1;
            for record in [row, generic] {
                let mut event = Event::new(opened(record));
                let found = detect(&event);
                assert_eq!(found.variant, "otlp", "{name}");
                found
                    .family
                    .unwrap_into_beats(&mut event, crate::registry::Framing::Body, &found.variant)
                    .unwrap();
                assert_eq!(event.get_str("message"), Some(line), "{name}");
            }
        }
        assert_eq!(read, 2);
    }

    #[test]
    fn a_record_that_is_no_row_stays_as_it_is() {
        for record in [
            json!({"Body": "text", "Subject": "hello"}),
            json!({"Body": "{\"a\":1}", "LogAttributes": "none"}),
            json!({"Body": {"a": 1}, "LogAttributes": {}}),
            json!({"LogAttributes": {}, "ResourceAttributes": {}}),
            json!({"SpanName": "GET", "ResourceAttributes": {}}),
            json!({"message": "Body", "body": "text"}),
            json!([1]),
        ] {
            assert_eq!(opened(record.clone()), record);
        }
    }

    #[test]
    fn a_body_is_an_object_only_where_it_parses_to_one() {
        for (body, want) in [
            (r#"{"a":1}"#, json!({"a": 1})),
            (" {\"a\":1}\n", json!({"a": 1})),
            (r#"{"a":1"#, json!(r#"{"a":1"#)),
            (r#"{"a":1} {"b":2}"#, json!(r#"{"a":1} {"b":2}"#)),
            ("[1]", json!("[1]")),
            ("12", json!("12")),
            ("", json!("")),
        ] {
            let record = opened(json!({"Body": body, "ResourceAttributes": {}}));
            let want = json!({"body": want, "resource": {}, "_signal": "log"});
            assert_eq!(record, want);
        }
    }
}
