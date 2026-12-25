// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `proofpoint_essentials`'s event time, moved on to when a threat was found.

use serde_json::Value;

use dfe_core::Event;

use super::Entry;
use super::proofpoint_tap::advance_event_time;

/// `timestamp-is-maximum`: the latest of the event and its threats.
fn threat_time(event: &mut Event, _params: &Value) {
    let Some(threat) = event.get("proofpoint_essentials.threat") else {
        return;
    };
    let times: Vec<Value> = match threat.get("event_type").and_then(Value::as_str) {
        Some("messages_blocked" | "messages_delivered") => threat
            .get("threats_info_map")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|found| found.get("threat_time").cloned())
            .collect(),
        Some("clicks_blocked" | "clicks_permitted") => {
            threat.get("threat_time").cloned().into_iter().collect()
        }
        _ => return,
    };
    advance_event_time(event, &times);
}

/// The script equivalents this module registers.
pub const ENTRIES: &[Entry] = &[Entry {
    hash: "ebe3dac02cd180d6dd795001993ba92b96a576b27ce4945b993fa65d5e18b887",
    source: "proofpoint_essentials",
    name: "threat_time",
    run: threat_time,
}];
