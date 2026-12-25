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
/// `None` where the text could still hold it.
fn redact(text: &str, mut secrets: Vec<String>) -> Option<String> {
    let Ok(Members(members)) = serde_json::from_str(text) else {
        // An escape can spell the key, so only text without one is clear of it.
        let clear = secrets.is_empty() && !text.contains(KEY) && !text.contains("\\u");
        return clear.then(|| text.to_owned());
    };
    let mut redacted = String::with_capacity(text.len());
    let mut kept = 0;
    let mut others = Vec::with_capacity(members.len());
    for (key, value) in members {
        if key != KEY {
            others.push((key, value));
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
    (!members_may_hold(&others, &secrets, MAX_DEPTH)).then_some(redacted)
}

/// How deep an alert is read before it counts as holding the secret.
const MAX_DEPTH: usize = 64;

/// Whether any member may hold the secret, by its name or in its value.
fn members_may_hold(members: &[(String, &RawValue)], secrets: &[String], depth: usize) -> bool {
    members.iter().any(|(key, value)| {
        key.contains(KEY) || holds(key, secrets) || may_hold(value, secrets, depth)
    })
}

/// Whether a value may hold the secret at any depth, every member of a repeated
/// key included.
fn may_hold(value: &RawValue, secrets: &[String], depth: usize) -> bool {
    let Some(depth) = depth.checked_sub(1) else {
        return true;
    };
    let text = value.get();
    match text.as_bytes().first() {
        Some(b'{') => serde_json::from_str(text).map_or(true, |Members(members)| {
            members_may_hold(&members, secrets, depth)
        }),
        Some(b'[') => serde_json::from_str::<Vec<&RawValue>>(text).map_or(true, |items| {
            items.iter().any(|item| may_hold(item, secrets, depth))
        }),
        Some(b'"') => {
            serde_json::from_str::<String>(text).map_or(true, |held| holds(&held, secrets))
        }
        _ => secrets.iter().any(|secret| secret == text),
    }
}

/// Whether text holds the secret, or its key with a value after it.
fn holds(text: &str, secrets: &[String]) -> bool {
    let assigned = |(at, key): (usize, &str)| {
        text[at + key.len()..]
            .trim_start_matches(|c: char| c.is_whitespace() || "\\\"'".contains(c))
            .starts_with([':', '='])
    };
    secrets.iter().any(|secret| text.contains(secret.as_str()))
        || text.match_indices(KEY).any(assigned)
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
    hash: "3370748e08f39713982f99eec10ab322b924a6be9c307d9bc0f6d23d1db0fd47",
    source: "cisco_meraki",
    name: "redact_raw_copies",
    run: redact_raw_copies,
}];
