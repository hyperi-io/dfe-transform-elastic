// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `cisco_ios`'s time zone.

use serde_json::Value;

use dfe_core::Event;

use super::{Entry, line_time_zone};

/// `cisco/ios`, `script_timezone`: the operator's name for the zone the line
/// gives, else the line's own, else the operator's `tz_offset`.
fn time_zone(event: &mut Event, _params: &Value) {
    let zone = if let Some(named) = event.get_string("_temp_.tz") {
        let upper = |zone: String| {
            if zone.len() <= 4 {
                zone.to_uppercase()
            } else {
                zone
            }
        };
        line_time_zone::mapped(event, &named).unwrap_or_else(|| upper(named))
    } else {
        let zone = event
            .get_string("_conf.tz_offset")
            .unwrap_or_else(|| "UTC".to_owned());
        let _ = event.set("event.timezone", zone.as_str());
        zone
    };
    line_time_zone::read_in(event, "_temp_.cisco_timestamp", &zone);
}

/// The script equivalent this module registers.
pub const ENTRIES: &[Entry] = &[Entry {
    hash: "a9215dff2a1d49458b0aa173fcf343de295bbc18319a1b310af0cc3bdb210d31",
    source: "cisco_ios",
    name: "time_zone",
    run: time_zone,
}];
