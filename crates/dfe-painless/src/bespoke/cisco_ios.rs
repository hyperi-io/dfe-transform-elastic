// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `cisco_ios`'s time zone.

use serde_json::Value;

use dfe_core::Event;

use super::{Entry, line_time_zone};

/// `cisco/ios`, `script_timezone`: the operator's name for the zone the line
/// gives, else the line's own, else the operator's `tz_offset`.
fn time_zone(event: &mut Event, _params: &Value) {
    const TIME: &str = "_temp_.cisco_timestamp";
    if let Some(named) = event.get_string("_temp_.tz") {
        line_time_zone::read_in_line_zone(event, TIME, named);
        return;
    }
    let zone = event
        .get_str("_conf.tz_offset")
        .and_then(line_time_zone::set_by_operator)
        .unwrap_or("UTC")
        .to_owned();
    let _ = event.set("event.timezone", zone.as_str());
    line_time_zone::read_in_configured_zone(event, TIME, zone);
}

/// The script equivalent this module registers.
pub const ENTRIES: &[Entry] = &[Entry {
    hash: "a9215dff2a1d49458b0aa173fcf343de295bbc18319a1b310af0cc3bdb210d31",
    source: "cisco_ios",
    name: "time_zone",
    run: time_zone,
}];
