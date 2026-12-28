// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `fortinet`'s zone names, mapped through the operator's `tz_map`.

use serde_json::Value;

use dfe_core::Event;

use super::Entry;

/// `event.timezone` as the zone the map gives the firewall's, or the event's
/// own. A row takes fortinet's own keys or the ones every other source reads.
fn map_timezone(event: &mut Event, _params: &Value) {
    let text = |held: Option<&Value>| {
        let text = held?.as_str().filter(|text| !text.is_empty())?;
        Some(text.to_owned())
    };
    let either = |row: &Value, keys: [&str; 2]| keys.iter().find_map(|key| text(row.get(*key)));
    let Some(zone) = ["fortinet.firewall.timezone", "event.timezone"]
        .into_iter()
        .find_map(|path| text(event.get(path)))
    else {
        return;
    };
    let mapped = event.get_array("_conf.tz_map").and_then(|rows| {
        rows.iter()
            .find(|row| either(row, ["tz_match_value", "tz_short"]).as_ref() == Some(&zone))
            .and_then(|row| either(row, ["tz_replace_value", "tz_long"]))
    });
    if let Some(mapped) = mapped {
        let _ = event.set("event.timezone", mapped);
    }
}

/// The script equivalents this module registers.
pub const ENTRIES: &[Entry] = &[Entry {
    hash: "10ca6d1b6bc6e45fc7303fe93ba98839b32d33b856940f22afb3f39637960de3",
    source: "fortinet",
    name: "map_timezone",
    run: map_timezone,
}];
