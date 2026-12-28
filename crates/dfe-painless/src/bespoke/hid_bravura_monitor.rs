// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `hid_bravura_monitor`'s performance fields, sent in mixed case.

use serde_json::Value;

use dfe_core::Event;

use super::Entry;

/// Every `perf` field under its lower-case name.
fn lowercase_perf(event: &mut Event, _params: &Value) {
    if let Some(Value::Object(perf)) = event.get_mut("hid_bravura_monitor.perf") {
        *perf = std::mem::take(perf)
            .into_iter()
            .map(|(name, value)| (name.to_lowercase(), value))
            .collect();
    }
}

/// The script equivalents this module registers.
pub const ENTRIES: &[Entry] = &[Entry {
    hash: "0ab0a632ca6de5f6b8a0ec6b08689a9602bfab6804f23c45d59eb66107b047ad",
    source: "hid_bravura_monitor",
    name: "lowercase_perf",
    run: lowercase_perf,
}];
