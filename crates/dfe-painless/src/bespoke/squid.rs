// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `squid`'s event time.

use serde_json::Value;

use dfe_core::Event;
use dfe_core::date_formats::epoch_millis_to_iso8601;

use super::Entry;

/// `squid/log`, `compute_timestamp`: the access log's epoch seconds and
/// milliseconds as the event time.
fn event_time(event: &mut Event, _params: &Value) {
    let (Some(seconds), Some(millis)) =
        (event.get_i64("_tmp.time_s"), event.get_i64("_tmp.time_ms"))
    else {
        return;
    };
    let at = seconds
        .checked_mul(1000)
        .and_then(|s| s.checked_add(millis));
    if let Some(at) = at.and_then(epoch_millis_to_iso8601) {
        let _ = event.set("@timestamp", at);
    }
}

/// The script equivalent this module registers.
pub const ENTRIES: &[Entry] = &[Entry {
    hash: "8c4a870cac2270dfda10bf22099d2db65cedaa59d9320a46c84237a2086231c1",
    source: "squid",
    name: "event_time",
    run: event_time,
}];
