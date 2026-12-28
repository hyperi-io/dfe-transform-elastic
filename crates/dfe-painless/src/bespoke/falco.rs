// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `falco`'s forwarded alerts and event time.

use serde_json::{Map, Value};

use dfe_core::Event;
use dfe_core::date_formats::{epoch_millis_to_iso8601, parse_date};

use super::Entry;

/// `falco/alerts`, `move_falco_fields`: an alert Falco Sidekick forwards as the
/// whole record goes under `falco`, and its JSON is `event.original`.
fn move_fields(event: &mut Event, params: &Value) {
    let fields = params.get("fields").and_then(Value::as_array);
    let alert: Map<String, Value> = fields
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter_map(|field| Some((field.to_owned(), event.remove(field)?)))
        .collect();
    let alert = Value::Object(alert);
    let original = alert.to_string();
    let _ = event.set("falco", alert);
    let _ = event.set("event.original", original);
}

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

/// The script equivalents this module registers.
pub const ENTRIES: &[Entry] = &[
    Entry {
        hash: "0310232932adb4be61ba44792fae7f9726c51b72dd231c3a34e73b3774e1e60e",
        source: "falco",
        name: "move_fields",
        run: move_fields,
    },
    Entry {
        hash: "e8aad7030a496c6d5eb2419fa1081bcb8256478bfe1d76e13862ce169123c1ed",
        source: "falco",
        name: "event_time",
        run: event_time,
    },
];
