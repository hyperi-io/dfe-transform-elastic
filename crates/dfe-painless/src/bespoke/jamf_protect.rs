// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `jamf_protect`'s address type where a screen sharing session ends.

use serde_json::Value;

use dfe_core::Event;

use super::Entry;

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
pub const ENTRIES: &[Entry] = &[Entry {
    hash: "26e5d7cadb7d9cc3282a4df11564a9a2d52f34e390028b47d9e4c4d60335e9df",
    source: "jamf_protect",
    name: "detached_address_type",
    run: detached_address_type,
}];
