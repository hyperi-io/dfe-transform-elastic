// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! The zone a log line's own time is in, for the date processor after it.

use serde_json::{Value, json};

use dfe_core::Event;
use dfe_core::date_formats::{is_configured_zone, zone_in_line};

/// A zone the operator set, or `None` where it is empty or `local`.
pub(super) fn set_by_operator(zone: &str) -> Option<&str> {
    let zone = zone.trim();
    (!zone.is_empty() && zone != "local").then_some(zone)
}

/// The operator's `tz_map` name for a zone in the line, in any case.
fn mapped<'e>(event: &'e Event, named: &str) -> Option<&'e str> {
    let row = event.get("_conf.tz_map")?.as_array()?.iter().find(|row| {
        row.get("tz_short")
            .and_then(Value::as_str)
            .is_some_and(|short| short.eq_ignore_ascii_case(named))
    })?;
    set_by_operator(row.get("tz_long")?.as_str()?)
}

/// Read `time` in the zone the line names, by the operator's name for it first.
pub(super) fn read_in_line_zone(event: &mut Event, time: &str, mut named: String) {
    if let Some(zone) = mapped(event, &named).map(str::to_owned) {
        read_in_configured_zone(event, time, zone);
        return;
    }
    named.make_ascii_uppercase();
    match zone_in_line(&named) {
        Some(offset) => hand_over(event, offset),
        None => drop_time(event, time, &named),
    }
}

/// Read `time` in a zone the operator set.
pub(super) fn read_in_configured_zone(event: &mut Event, time: &str, zone: String) {
    if is_configured_zone(&zone) {
        hand_over(event, zone);
    } else {
        drop_time(event, time, &zone);
    }
}

fn hand_over(event: &mut Event, zone: String) {
    let _ = event.set("_temp_.date_timezone", zone);
}

/// Leave `time` unread, because reading it as UTC puts the event hours out.
fn drop_time(event: &mut Event, time: &str, zone: &str) {
    event.remove(time);
    let _ = event.append(
        "error.message",
        json!(format!("unknown time zone [{zone}]")),
    );
}
