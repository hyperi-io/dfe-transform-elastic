// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `falco`'s event time.

use serde_json::Value;

use dfe_core::Event;
use dfe_core::date_formats::{epoch_millis_to_iso8601, parse_date};

use super::Entry;

/// `falco/alerts`: the kernel event's own time, in epoch nanoseconds or ISO
/// 8601, else the time of the alert.
fn event_time(event: &mut Event, _params: &Value) {
    const TIMES: [&str; 5] = [
        "falco.output_fields.evt.time.iso8601",
        "falco.output_fields.evt.time.rawtime",
        "falco.output_fields.evt.time",
        "falco.output_fields.event.time",
        "falco.time",
    ];
    let Some((path, at, millis)) = TIMES
        .iter()
        .find_map(|path| read_time(event.get(path)?).map(|(at, millis)| (*path, at, millis)))
    else {
        return;
    };
    if path.ends_with("iso8601") {
        let _ = match millis {
            Some(millis) => event.set(path, millis),
            None => event.set(path, at.as_str()),
        };
    }
    let _ = event.set("@timestamp", at);
}

/// The time as `@timestamp` holds it, and in milliseconds where it is a number.
fn read_time(time: &Value) -> Option<(String, Option<i64>)> {
    if let Some(text) = time.as_str() {
        return Some((parse_date(text, &["ISO8601"], None)?, None));
    }
    let millis = time.as_i64()? / 1_000_000;
    Some((epoch_millis_to_iso8601(millis)?, Some(millis)))
}

/// The script equivalent this module registers.
pub const ENTRIES: &[Entry] = &[Entry {
    hash: "e8aad7030a496c6d5eb2419fa1081bcb8256478bfe1d76e13862ce169123c1ed",
    source: "falco",
    name: "event_time",
    run: event_time,
}];
