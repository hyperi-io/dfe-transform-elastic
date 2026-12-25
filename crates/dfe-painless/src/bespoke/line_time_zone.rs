// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! The zone a log line's own time is in, for the date processor after it.

use serde_json::{Value, json};

use dfe_core::Event;
use dfe_core::date_formats::zone_for_abbreviation;

/// The zone the operator's `tz_map` gives an abbreviation.
pub(super) fn mapped(event: &Event, short: &str) -> Option<String> {
    let row = event
        .get("_conf.tz_map")?
        .as_array()?
        .iter()
        .find(|row| row.get("tz_short").and_then(Value::as_str) == Some(short))?;
    row.get("tz_long")?.as_str().map(str::to_owned)
}

/// Hand `zone` to the date processor.
///
/// An abbreviation nobody knows drops the time at `time` instead, because
/// reading it as UTC puts the event hours out.
pub(super) fn read_in(event: &mut Event, time: &str, zone: &str) {
    let abbreviated = zone.len() <= 4 && !zone.contains(['+', '-']);
    let known = if abbreviated {
        zone_for_abbreviation(zone)
    } else {
        Some(zone.to_owned())
    };
    if let Some(known) = known {
        let _ = event.set("_temp_.date_timezone", known);
        return;
    }
    event.remove(time);
    let _ = event.append(
        "error.message",
        json!(format!("unknown time zone [{zone}]")),
    );
}
