// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `elasticsearch`'s garbage collection times, brought to milliseconds.

use serde_json::{Value, json};

use dfe_core::Event;

use super::Entry;
use crate::helpers::painless_mul;

/// `elasticsearch/server`: `ms` for how long a collection took and for the span
/// it was observed over, from the time and unit the server logs.
///
/// A unit the script does not name writes nothing.
fn gc_durations_in_ms(event: &mut Event, params: &Value) {
    if !event.has_value("elasticsearch.server.gc") {
        return;
    }
    for span in ["observation_duration", "collection_duration"] {
        let base = format!("elasticsearch.server.gc.{span}");
        let Some(unit) = event.get(&format!("{base}.unit")) else {
            continue;
        };
        let factor = if Some(unit) == params.get("seconds_unit") {
            params.get("ms_in_one_s")
        } else if Some(unit) == params.get("minutes_unit") {
            params.get("ms_in_one_m")
        } else if Some(unit) == params.get("milliseconds_unit") {
            Some(&json!(1))
        } else {
            None
        };
        let ms = match (event.get(&format!("{base}.time")), factor) {
            (Some(time), Some(factor)) if time.is_number() => painless_mul(time, factor),
            _ => continue,
        };
        let _ = event.set(&format!("{base}.ms"), ms);
    }
}

/// The script equivalent this module registers.
pub const ENTRIES: &[Entry] = &[Entry {
    hash: "fb2f77383e3453184488c61bc48b176fe1e7cc4d3ba02e861c41519427d6b247",
    source: "elasticsearch",
    name: "gc_durations_in_ms",
    run: gc_durations_in_ms,
}];
