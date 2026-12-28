// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `cisco_ise`'s two log-detail scripts: the `cisco-av-pair` repeats parsed
//! into a map, and one `key=value` line folded into `log_details`.
//!
//! Only `mdm-tlv` carries sub-keys of its own. Every other pair keeps its value
//! whole, because a value may hold `=` characters -- `FQSubjectName` ships a
//! whole distinguished name -- and splitting on those would shred it.

use serde_json::{Map, Value};

use dfe_core::Event;

use super::Entry;

/// The map the `kv` processor filled and both scripts write back into.
const LOG_DETAILS: &str = "cisco_ise.log.log_details";

/// The repeated attribute the first script parses.
const AV_PAIR: &str = "cisco_ise.log.log_details.cisco-av-pair";

/// The only top key whose value is itself a `key=value` pair.
const NESTED: &str = "mdm-tlv";

/// `script_parse_av_pairs` in `cisco_ise/log`: `cisco_ise.log.cisco_av_pair`,
/// one entry per `cisco-av-pair` the device repeated.
fn parse_av_pairs(event: &mut Event, _params: &Value) {
    let Some(held) = event.get(AV_PAIR).cloned() else {
        return;
    };
    if held.is_null() {
        return;
    }
    // A lone pair arrives as a string; the script lists it before walking.
    let pairs = match held {
        Value::String(_) => {
            let listed = Value::Array(vec![held]);
            let _ = event.set(AV_PAIR, listed.clone());
            listed
        }
        other => other,
    };
    let Value::Array(pairs) = pairs else {
        return;
    };

    let mut attributes = Map::new();
    for pair in &pairs {
        let Some(text) = pair.as_str() else {
            continue;
        };
        let Some(first_eq) = text.find('=').filter(|at| *at > 0) else {
            continue;
        };
        let top_key = text[..first_eq].trim();
        let rest = &text[first_eq + 1..];
        if top_key != NESTED {
            attributes.insert(top_key.to_owned(), Value::from(rest.trim()));
            continue;
        }
        fold_nested(&mut attributes, rest);
    }

    if !attributes.is_empty() {
        let _ = event.set("cisco_ise.log.cisco_av_pair", Value::Object(attributes));
    }
}

/// One `mdm-tlv` line folded into the shared `mdm-tlv` map.
///
/// The script descends a level at every `=` that has ANOTHER unescaped `=`
/// after it, so a two-part line writes one flat entry and a three-part line
/// nests.
fn fold_nested(attributes: &mut Map<String, Value>, rest: &str) {
    if !attributes.contains_key(NESTED) {
        attributes.insert(NESTED.to_owned(), Value::Object(Map::new()));
    }
    let chars: Vec<char> = rest.chars().collect();
    let count = chars.len();
    let mut in_escape = false;
    let mut start = 0usize;
    let mut key = String::new();
    let mut depth: Vec<String> = Vec::new();

    for at in 0..count {
        let current = chars[at];
        if in_escape {
            in_escape = false;
            continue;
        }
        if current == '\\' {
            in_escape = true;
            continue;
        }
        if current == '=' {
            chars[start..at]
                .iter()
                .collect::<String>()
                .trim()
                .clone_into(&mut key);
            let next_split = chars[at + 1..]
                .iter()
                .position(|held| *held == '=')
                .map(|found| found + at + 1);
            if let Some(split) = next_split
                && chars[split - 1] != '\\'
            {
                // A level per `=` is input-controlled, and the serialise and
                // the drop recurse once per level.
                if depth.len() >= dfe_core::event::MAX_PATH_DEPTH {
                    return;
                }
                let Some(inner) = descend(attributes, &depth, &key) else {
                    return;
                };
                depth.push(inner);
            }
            start = at + 1;
        }
        if at == count - 1 {
            let value = chars[start..count]
                .iter()
                .collect::<String>()
                .trim()
                .to_owned();
            let Some(target) = walk(attributes, &depth) else {
                return;
            };
            target.insert(key.clone(), Value::from(value));
        }
    }
}

/// Open the child map a descent moves into, reporting the key it took.
fn descend(attributes: &mut Map<String, Value>, depth: &[String], key: &str) -> Option<String> {
    let target = walk(attributes, depth)?;
    if !target.contains_key(key) {
        target.insert(key.to_owned(), Value::Object(Map::new()));
    }
    // A key already holding something other than a map is where Painless
    // raises, so nothing more of this line is written.
    target.get(key)?.as_object()?;
    Some(key.to_owned())
}

/// The map at a depth under `mdm-tlv`.
fn walk<'a>(
    attributes: &'a mut Map<String, Value>,
    depth: &[String],
) -> Option<&'a mut Map<String, Value>> {
    let mut current = attributes.get_mut(NESTED)?.as_object_mut()?;
    for segment in depth {
        current = current.get_mut(segment)?.as_object_mut()?;
    }
    Some(current)
}

/// `cisco_ise_log_log_details_raw_split` in `cisco_ise/log`: the single
/// `key=value` line the purge-audit pipeline leaves in `log_details_raw`,
/// folded into `log_details`.
///
/// Only the FIRST `=` splits, so a value carrying more of them stays whole.
fn split_log_details_raw(event: &mut Event, _params: &Value) {
    let Some(raw) = event.get_string("cisco_ise.log.log_details_raw") else {
        return;
    };
    let mut details = event.get_object(LOG_DETAILS).cloned().unwrap_or_default();
    match raw.find('=') {
        None => {
            details.insert(raw, Value::Null);
        }
        Some(at) => {
            details.insert(raw[..at].to_owned(), Value::from(&raw[at + 1..]));
        }
    }
    let _ = event.set(LOG_DETAILS, Value::Object(details));
}

/// Each ECS value and the message codes that take it.
type Codes = [(&'static str, &'static [&'static str])];

/// The threat-centric NAC events' categories.
const NAC_CATEGORIES: &Codes = &[
    ("authentication", &["91110"]),
    ("configuration", &["91004", "91018"]),
];

/// The administrative and operational audit's categories.
const AUDIT_CATEGORIES: &Codes = &[
    (
        "iam",
        &[
            "51001", "51002", "51020", "51021", "52000", "52001", "52002", "58005", "60077",
            "60078", "60080", "60081", "60084", "60093", "60094", "60115", "60116", "60134",
            "60188", "60461", "61077",
        ],
    ),
    (
        "authentication",
        &[
            "51001", "51002", "51020", "51021", "60077", "60078", "60080", "60081", "60115",
            "60116", "60188", "61077",
        ],
    ),
    ("network", &["60134", "61025", "61026"]),
    ("process", &["58005", "60067", "60070", "60456"]),
    ("configuration", &["52000", "52001", "52002", "60084"]),
];

/// The administrative and operational audit's types.
const AUDIT_TYPES: &Codes = &[
    ("admin", &["51001", "51002", "51020", "51021"]),
    ("change", &["52001", "60084"]),
    ("connection", &["61025", "61026"]),
    ("creation", &["52000"]),
    ("deletion", &["52002"]),
    ("end", &["61026"]),
    ("user", &["60080", "60081", "60115", "60116"]),
    (
        "info",
        &[
            "51001", "51002", "51020", "51021", "52000", "52001", "52002", "58005", "60067",
            "60070", "60077", "60078", "60080", "60081", "60084", "60093", "60094", "60115",
            "60116", "60134", "60188", "60456", "60461", "61025", "61026", "61077",
        ],
    ),
    ("start", &["60067", "60456", "61025"]),
];

/// A threat-centric NAC message's action and category.
fn categorise_nac(event: &mut Event, _params: &Value) {
    categorise(event, &[("event.category", NAC_CATEGORIES)]);
}

/// An audit message's action, category and type.
fn categorise_audit(event: &mut Event, _params: &Value) {
    let tables = [
        ("event.category", AUDIT_CATEGORIES),
        ("event.type", AUDIT_TYPES),
    ];
    categorise(event, &tables);
}

/// `event.action` off the message's title, and each field off its table.
fn categorise(event: &mut Event, tables: &[(&str, &Codes)]) {
    let title = event
        .get_str("cisco_ise.log.message.description")
        .and_then(|text| text.split(':').next())
        .map(str::to_lowercase);
    if let Some(title) = title {
        let _ = event.set("event.action", title);
    }
    let Some(code) = event.get_as_string("cisco_ise.log.message.code") else {
        return;
    };
    for (path, table) in tables {
        let values: Vec<&str> = table
            .iter()
            .filter(|(_, codes)| codes.contains(&code.as_str()))
            .map(|(value, _)| *value)
            .collect();
        if !values.is_empty() {
            let _ = event.set(path, values);
        }
    }
}

/// Every `cisco_ise` script this module runs.
pub const ENTRIES: &[Entry] = &[
    Entry {
        hash: "afe608fb21e8f675433aecc727a1c6e1463f2634c095fb537fbae3198c73b1a5",
        source: "cisco_ise",
        name: "categorise_nac",
        run: categorise_nac,
    },
    Entry {
        hash: "8021e364fa7a5c195d43a27c65a40d3de2d235deba4d34581c87982c4b601510",
        source: "cisco_ise",
        name: "categorise_audit",
        run: categorise_audit,
    },
    Entry {
        hash: "81b2bec4b395b036dc5ca7bc29262827fd278de1b6cf7e29f3bb8ad979f1aa5d",
        source: "cisco_ise",
        name: "parse_av_pairs",
        run: parse_av_pairs,
    },
    Entry {
        hash: "cd89d5720ba215bd958b9e894188bbfa0d7d8485742cc6963b0914cafbb975a9",
        source: "cisco_ise",
        name: "split_log_details_raw",
        run: split_log_details_raw,
    },
];

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    /// How many maps deep `value` goes, walked without recursion.
    fn depth(mut value: &Value) -> usize {
        let mut levels = 0;
        while let Some(child) = value.as_object().and_then(|map| map.values().next()) {
            levels += 1;
            value = child;
        }
        levels
    }

    /// A three-part line nests one level. A line of more parts than a path may
    /// write stops folding at that depth rather than nesting once per `=`.
    #[test]
    fn an_mdm_tlv_line_nests_at_most_the_path_depth() {
        let mut shallow = Map::new();
        fold_nested(&mut shallow, "a=b=c");
        assert_eq!(
            Value::Object(shallow),
            serde_json::json!({ NESTED: { "a": { "b": "c" } } })
        );

        let mut deep = Map::new();
        fold_nested(&mut deep, &"a=".repeat(1_000));
        let levels = depth(&Value::Object(deep));
        assert!(
            levels <= dfe_core::event::MAX_PATH_DEPTH + 1,
            "{levels} levels"
        );
    }
}
