// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `cyberarkpas`'s tag for a record from the vault monitor.

use serde_json::Value;

use dfe_core::Event;

use super::Entry;

/// `script_rewrite_the_default_tag`: the input's audit tag, as the monitor's.
fn monitor_tag(event: &mut Event, _params: &Value) {
    let tags = event.as_value_mut().get_mut("tags");
    if let Some(tag) = tags
        .and_then(Value::as_array_mut)
        .and_then(|tags| tags.iter_mut().find(|tag| *tag == "cyberarkpas-audit"))
    {
        *tag = "cyberarkpas-monitor".into();
    }
}

/// The script equivalents this module registers.
pub const ENTRIES: &[Entry] = &[Entry {
    hash: "598a0dfb16bcb03fcfb3730d3556f561520f877286de99e22caa800269aa6540",
    source: "cyberarkpas",
    name: "monitor_tag",
    run: monitor_tag,
}];
