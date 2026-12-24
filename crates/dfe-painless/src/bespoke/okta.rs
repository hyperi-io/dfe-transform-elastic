// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `okta`'s debug data, with its key names made safe to query.

use serde_json::{Map, Value};

use dfe_core::Event;

use super::Entry;

/// `okta/system`, `painless_purge_spaces_and_dashes`: every space and dash in
/// a key under `okta.debug_context.debug_data` becomes an underscore.
fn underscore_debug_keys(event: &mut Event, _params: &Value) {
    let path = "okta.debug_context.debug_data";
    if let Some(Value::Object(data)) = event.get(path) {
        let renamed = rename_keys(data.clone());
        event.update(path, renamed);
    }
}

/// `map` with its keys renamed, down through maps and the maps in a list.
fn rename_keys(map: Map<String, Value>) -> Map<String, Value> {
    map.into_iter()
        .map(|(key, value)| {
            let value = match value {
                Value::Object(inner) => Value::Object(rename_keys(inner)),
                Value::Array(items) => items
                    .into_iter()
                    .map(|item| match item {
                        Value::Object(inner) => Value::Object(rename_keys(inner)),
                        other => other,
                    })
                    .collect(),
                other => other,
            };
            (key.replace([' ', '-'], "_"), value)
        })
        .collect()
}

/// The script equivalent this module registers.
pub const ENTRIES: &[Entry] = &[Entry {
    hash: "3d6b8535a233ffaa40ffeb52baeaaa6d0053893ba235198481626a228e959c93",
    source: "okta",
    name: "underscore_debug_keys",
    run: underscore_debug_keys,
}];
