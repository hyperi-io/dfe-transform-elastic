// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `logstash`'s event action, a list of mixed types.

use serde_json::Value;

use dfe_core::Event;

use super::Entry;
use crate::helpers::painless_to_string;

/// Each member of the action as text.
fn action_text(event: &mut Event, _params: &Value) {
    let path = "logstash.log.log_event.action";
    if let Some(members) = event.take_array(path) {
        let held = members.iter().filter(|member| !member.is_null());
        let text: Vec<String> = held.map(painless_to_string).collect();
        event.update(path, text);
    }
}

/// The script equivalents this module registers.
pub const ENTRIES: &[Entry] = &[Entry {
    hash: "a6e13c66f713579310f7cf207218a05bc82c979dd648bbe9c3b2ad81f50c049e",
    source: "logstash",
    name: "action_text",
    run: action_text,
}];
