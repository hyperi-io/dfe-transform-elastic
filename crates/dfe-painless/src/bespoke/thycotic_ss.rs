// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `thycotic_ss`'s ECS categories, by the CEF event's name.

use serde_json::Value;

use dfe_core::Event;

use super::Entry;

/// `event.category` and `event.type` off the table row the name picks.
fn categorise(event: &mut Event, params: &Value) {
    let Some(name) = event.get_str("cef.name") else {
        return;
    };
    // The table spells one name with an en dash, where the appliance sends a hyphen.
    let row = params
        .get(name)
        .or_else(|| params.get(name.replace(" - ", " \u{2013} ")));
    let Some(row) = row else {
        return;
    };
    for (member, target) in [("category", "event.category"), ("type", "event.type")] {
        if let Some(value) = row.get(member) {
            let _ = event.set(target, value.clone());
        }
    }
}

/// The script equivalents this module registers.
pub const ENTRIES: &[Entry] = &[Entry {
    hash: "4910f74637b0b4cb80005b73485fbf85bed81655439cf97f17a726a2ac8edae9",
    source: "thycotic_ss",
    name: "categorise",
    run: categorise,
}];
