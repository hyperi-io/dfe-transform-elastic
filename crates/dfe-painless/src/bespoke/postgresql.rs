// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `postgresql`'s time zone.

use serde_json::Value;

use dfe_core::Event;

use super::{Entry, line_time_zone};

/// `postgresql/log`, `script_timezone`: the operator's name for the zone the
/// line gives, else the line's own.
fn time_zone(event: &mut Event, _params: &Value) {
    let named = event.get_string("event.timezone").unwrap_or_else(|| {
        let _ = event.set("event.timezone", "UTC");
        "UTC".to_owned()
    });
    line_time_zone::read_in_line_zone(event, "_temp_.timestamp", named);
}

/// The script equivalent this module registers.
pub const ENTRIES: &[Entry] = &[Entry {
    hash: "32765723a9128f35802dd52f623a1b9f1d64de8e6f29294b4e29f4f4804abe7a",
    source: "postgresql",
    name: "time_zone",
    run: time_zone,
}];
