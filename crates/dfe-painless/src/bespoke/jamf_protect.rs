// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `jamf_protect`'s copy of an alert and its tags, and the address type where a
//! screen sharing session ends.

use serde_json::Value;

use dfe_core::Event;

use super::Entry;

/// The alert script that keeps an alert sent as an object as text too.
fn alert_original(event: &mut Event, _params: &Value) {
    if let Some(alert) = event.get("jamf_protect.alerts").map(Value::to_string) {
        let _ = event.set("event.original", alert);
    }
}

/// The alert script that adds the tags of the first matched fact.
fn fact_tags(event: &mut Event, _params: &Value) {
    let tags = event.get_array("jamf_protect.alerts.input.match.facts.0.tags");
    for tag in tags.cloned().into_iter().flatten() {
        let _ = event.append_unique("tags", tag);
    }
}

/// The address type's name, from the member the event has.
///
/// The script looks under a `screen` object no event holds.
fn detached_address_type(event: &mut Event, params: &Value) {
    let Some(code) = event
        .get_as_string("jamf_protect.telemetry.event.screensharing_detach.source_address_type")
    else {
        return;
    };
    let named = params.get("itemTypeMap").and_then(|names| names.get(&code));
    let name = named.cloned().unwrap_or_else(|| "Unknown".into());
    let _ = event.set("jamf_protect.telemetry.source_address_type", name);
}

/// The script equivalents this module registers.
pub const ENTRIES: &[Entry] = &[
    Entry {
        hash: "e9b3df15153d2d58c1766e0b05a93f90116611dd6b4e56d6206947309a672585",
        source: "jamf_protect",
        name: "alert_original",
        run: alert_original,
    },
    Entry {
        hash: "3a99359fd3e3a2ab38197846b106dc735208ae79d234a8267b041c102ec499f9",
        source: "jamf_protect",
        name: "fact_tags",
        run: fact_tags,
    },
    Entry {
        hash: "26e5d7cadb7d9cc3282a4df11564a9a2d52f34e390028b47d9e4c4d60335e9df",
        source: "jamf_protect",
        name: "detached_address_type",
        run: detached_address_type,
    },
];
