// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `falco`'s event time.

use serde_json::{Value, json};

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
    let Some((path, at, stored)) = TIMES
        .iter()
        .find_map(|path| read_time(event.get(path)?).map(|(at, stored)| (*path, at, stored)))
    else {
        return;
    };
    let _ = event.set("@timestamp", at);
    if path.ends_with("iso8601") {
        let _ = event.set(path, stored);
    }
}

/// The time as `@timestamp` holds it and as `iso8601` does, which keeps a
/// number a number.
fn read_time(time: &Value) -> Option<(String, Value)> {
    if let Some(text) = time.as_str() {
        let at = parse_date(text, &["ISO8601"], None)?;
        return Some((at.clone(), json!(at)));
    }
    let millis = time.as_i64()? / 1_000_000;
    Some((epoch_millis_to_iso8601(millis)?, json!(millis)))
}

/// The script equivalent this module registers.
pub const ENTRIES: &[Entry] = &[Entry {
    hash: "e8aad7030a496c6d5eb2419fa1081bcb8256478bfe1d76e13862ce169123c1ed",
    source: "falco",
    name: "event_time",
    run: event_time,
}];
