// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `proofpoint_tap`'s event time, moved on to when a threat was found, and the
//! hashes among a message's threats.

use serde_json::Value;

use dfe_core::Event;
use dfe_core::date_formats::iso8601_is_before;

use super::Entry;

/// Set the event's time to the latest of `times`, where one is later.
pub(super) fn advance_event_time(event: &mut Event, times: &[Value]) {
    let Some(start) = event.get_str("@timestamp") else {
        return;
    };
    let mut latest = start;
    for time in times.iter().filter_map(Value::as_str) {
        if iso8601_is_before(latest, time) == Some(true) {
            latest = time;
        }
    }
    let latest = latest.to_owned();
    event.update("@timestamp", latest);
}

/// `timestamp-is-maximum`: the latest of a click or message and its threats, in any order.
fn threat_time(event: &mut Event, _params: &Value) {
    let mut times = Vec::new();
    let streams = event.get_object("proofpoint_tap");
    for record in streams.into_iter().flat_map(|streams| streams.values()) {
        let listed = record.get("threat_info_map").and_then(Value::as_array);
        let threats = listed.into_iter().flatten().chain([record]);
        times.extend(threats.filter_map(|holder| holder.pointer("/threat/time").cloned()));
    }
    advance_event_time(event, &times);
}

/// The script that adds each threat that is a SHA-256 to `related.hash`.
fn threat_hashes(event: &mut Event, _params: &Value) {
    let hashes: Vec<String> = event
        .get_array("json.threatsInfoMap")
        .into_iter()
        .flatten()
        .filter_map(|found| found.get("threat")?.as_str())
        .filter(|threat| threat.len() == 64 && threat.bytes().all(|b| b.is_ascii_hexdigit()))
        .map(str::to_ascii_lowercase)
        .collect();
    for hash in hashes {
        let _ = event.append_unique("related.hash", hash);
    }
}

/// The script equivalents this module registers.
pub const ENTRIES: &[Entry] = &[
    Entry {
        hash: "7b2cdc01ee42353f8a0f40081e4e94e7309965b4b66878a635fbb4a86cfa45e9",
        source: "proofpoint_tap",
        name: "blocked_click_time",
        run: threat_time,
    },
    Entry {
        hash: "1285cb2b7c62d71e42985e48c5772a690b4c78f8783fa55d3dd4d3f3600d1667",
        source: "proofpoint_tap",
        name: "permitted_click_time",
        run: threat_time,
    },
    Entry {
        hash: "010d2bf07f15844dca4a4e505afa3919df4478fa08572486f193df5c6477caa0",
        source: "proofpoint_tap",
        name: "blocked_message_time",
        run: threat_time,
    },
    Entry {
        hash: "ae5d9352da54b0fdf2b09827a80915d769781b255d569bb66cf4eae728193ed9",
        source: "proofpoint_tap",
        name: "delivered_message_time",
        run: threat_time,
    },
    Entry {
        hash: "ead921d0c6808250b532e6dd3a3e7c93d8a42339a1ef7e568fb5a6095954aa73",
        source: "proofpoint_tap",
        name: "threat_hashes",
        run: threat_hashes,
    },
];
