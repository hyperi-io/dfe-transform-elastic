// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `cockroachdb`'s `up` gauge in words.

use serde_json::Value;

use dfe_core::Event;

use super::Entry;

/// `up` for a gauge of 1 and `down` for 0.
fn describe_up(event: &mut Event, _params: &Value) {
    let value = event.get_f64("cockroachdb.status.up.value");
    let state = if value == Some(1.0) {
        "up"
    } else if value == Some(0.0) {
        "down"
    } else {
        return;
    };
    let _ = event.set("cockroachdb.status.up.value_description", state);
}

/// The script equivalents this module registers.
pub const ENTRIES: &[Entry] = &[Entry {
    hash: "33b1866cfb5e3db2e62959e5cbc43378180770d2f8605b7bddbf9842f05ddc5d",
    source: "cockroachdb",
    name: "describe_up",
    run: describe_up,
}];
