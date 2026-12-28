// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! The zone a log line's own time is in, for the date processor after it.

use serde_json::{Value, json};

use dfe_core::Event;
use dfe_core::date_formats::{is_configured_zone, zone_in_line};

use super::Entry;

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

/// The zone to read a time in, or the name that gives none.
type Reading = Result<String, String>;

/// Read the zone the line names, by the operator's name for it first.
fn line_zone(event: &Event, mut named: String) -> Reading {
    if let Some(zone) = mapped(event, &named) {
        return configured_zone(zone.to_owned());
    }
    if named.contains('/') {
        return configured_zone(named);
    }
    named.make_ascii_uppercase();
    zone_in_line(&named).ok_or(named)
}

fn configured_zone(zone: String) -> Reading {
    if is_configured_zone(&zone) {
        Ok(zone)
    } else {
        Err(zone)
    }
}

/// Read `time` in the zone the line names, by the operator's name for it first.
pub(super) fn read_in_line_zone(event: &mut Event, time: &str, named: String) {
    let zone = line_zone(event, named);
    hand_over(event, zone, "_temp_.date_timezone", [time]);
}

/// Read `time` in a zone the operator set.
pub(super) fn read_in_configured_zone(event: &mut Event, time: &str, zone: String) {
    hand_over(event, configured_zone(zone), "_temp_.date_timezone", [time]);
}

/// Write the zone at `into`, or leave the times unread, because reading them as
/// UTC puts the event hours out.
fn hand_over<'a>(
    event: &mut Event,
    zone: Reading,
    into: &str,
    times: impl IntoIterator<Item = &'a str>,
) {
    match zone {
        Ok(zone) => {
            let _ = event.set(into, zone);
        }
        Err(name) => {
            for time in times {
                event.remove(time);
            }
            let _ = event.append(
                "error.message",
                json!(format!("unknown time zone [{name}]")),
            );
        }
    }
}

/// `read_zone_in_line`, the step ahead of the date processors in each pipeline
/// that hands them the line's own zone: the zone at `params.zone` goes to
/// `params.into`, and one nobody knows takes `params.times` with it.
fn read_zone_in_line(event: &mut Event, params: &Value) {
    let param = |name: &str| params.get(name).and_then(Value::as_str);
    let (Some(from), Some(into)) = (param("zone"), param("into")) else {
        return;
    };
    let Some(named) = event.get_string(from) else {
        return;
    };
    let times = params.get("times").and_then(Value::as_array);
    let zone = line_zone(event, named);
    hand_over(
        event,
        zone,
        into,
        times.into_iter().flatten().filter_map(Value::as_str),
    );
}

/// The step every source here shares.
pub const ENTRIES: &[Entry] = &[Entry {
    hash: "a7b55ce8a818068d4185ac0d7e9fb0b8cd57d139bf299b3c329fdccc24287e47",
    source: "line_time_zone",
    name: "read_zone_in_line",
    run: read_zone_in_line,
}];
