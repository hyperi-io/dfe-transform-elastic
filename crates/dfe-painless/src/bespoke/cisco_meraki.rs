// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `cisco_meraki`'s webhook secret, taken out of the raw copies of an alert.

use std::fmt;

use serde::de::{Deserialize, Deserializer, MapAccess, Visitor};
use serde_json::Value;
use serde_json::value::RawValue;

use dfe_core::Event;

use super::Entry;

/// The key a webhook sends its secret under.
const KEY: &str = "sharedSecret";

/// What a raw copy holds in the secret's place, as JSON.
const REDACTED: &str = "\"XXXXXXXX\"";

/// `cisco_meraki/events`: `event.original` and `message` without the secret.
///
/// A copy that can't be shown free of it is removed.
fn redact_raw_copies(event: &mut Event, _params: &Value) {
    let secrets: Vec<String> = ["_conf.secret", "json.sharedSecret"]
        .into_iter()
        .filter_map(|path| event.get_string(path))
        .filter(|secret| !secret.is_empty())
        .collect();
    for copy in ["event.original", "message"] {
        if !event.has_value(copy) {
            continue;
        }
        let redacted = event
            .get_str(copy)
            .and_then(|text| redact(text, secrets.clone()));
        if let Some(redacted) = redacted {
            let _ = event.set(copy, redacted);
        } else {
            event.remove(copy);
        }
    }
}

/// An alert's JSON text with its secret replaced and every other byte kept, or
/// `None` where the text isn't an alert or holds the secret anywhere else.
fn redact(text: &str, mut secrets: Vec<String>) -> Option<String> {
    let Members(members) = serde_json::from_str(text).ok()?;
    let mut redacted = String::with_capacity(text.len());
    let mut kept = 0;
    for (key, value) in members {
        if key != KEY {
            continue;
        }
        match serde_json::from_str(value.get()).ok()? {
            Value::Null => continue,
            Value::String(sent) if sent.is_empty() => continue,
            Value::String(sent) => secrets.push(sent),
            _ => {}
        }
        let start = value.get().as_ptr().addr() - text.as_ptr().addr();
        redacted.push_str(&text[kept..start]);
        redacted.push_str(REDACTED);
        kept = start + value.get().len();
    }
    redacted.push_str(&text[kept..]);

    let Value::Object(alert) = serde_json::from_str(&redacted).ok()? else {
        return None;
    };
    let leaks = alert.iter().any(|(key, value)| {
        (key != KEY && holds(key, &secrets)) || holds_anywhere(value, &secrets)
    });
    (!leaks).then_some(redacted)
}

/// Whether a value names the secret's key or holds the secret at any depth.
fn holds_anywhere(value: &Value, secrets: &[String]) -> bool {
    match value {
        Value::String(text) => holds(text, secrets),
        Value::Array(items) => items.iter().any(|item| holds_anywhere(item, secrets)),
        Value::Object(members) => members
            .iter()
            .any(|(key, value)| holds(key, secrets) || holds_anywhere(value, secrets)),
        Value::Number(number) => secrets.contains(&number.to_string()),
        Value::Null | Value::Bool(_) => false,
    }
}

/// Whether text names the secret's key or holds the secret.
fn holds(text: &str, secrets: &[String]) -> bool {
    text.contains(KEY) || secrets.iter().any(|secret| text.contains(secret.as_str()))
}

/// An object's members in order, a repeated key included, each value as the
/// text spells it.
struct Members<'a>(Vec<(String, &'a RawValue)>);

impl<'de: 'a, 'a> Deserialize<'de> for Members<'a> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Read;

        impl<'de> Visitor<'de> for Read {
            type Value = Vec<(String, &'de RawValue)>;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("an object")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut members = Vec::new();
                while let Some(member) = map.next_entry()? {
                    members.push(member);
                }
                Ok(members)
            }
        }

        deserializer.deserialize_map(Read).map(Members)
    }
}

/// The script equivalent this module registers.
pub const ENTRIES: &[Entry] = &[Entry {
    hash: "2a02385eb08466833b1582dc5f3f3e09fdefcd33b0c5b2768b363dfd095fcf6c",
    source: "cisco_meraki",
    name: "redact_raw_copies",
    run: redact_raw_copies,
}];
