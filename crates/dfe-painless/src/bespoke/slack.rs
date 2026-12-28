// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `slack`'s audit action time, where it is in microseconds.

use chrono::{DateTime, Datelike, SecondsFormat};
use serde_json::Value;

use dfe_core::Event;

use super::Entry;

const ACTION_TIME: &str = "slack.audit.details.action_timestamp";

/// `action-timestamp-microseconds`: the action's time as the event's.
///
/// One past the year 9999 isn't in microseconds, so the date step rejects it.
fn action_time(event: &mut Event, _params: &Value) {
    if let Some(at) = event
        .get_i64(ACTION_TIME)
        .and_then(DateTime::from_timestamp_micros)
        .filter(|at| at.year() <= 9999)
    {
        let _ = event.set(
            "@timestamp",
            at.to_rfc3339_opts(SecondsFormat::Micros, true),
        );
        event.remove(ACTION_TIME);
    }
}

/// The script equivalents this module registers.
pub const ENTRIES: &[Entry] = &[Entry {
    hash: "83cc0320dcf65ac594c1096efe04cf2fedf8bbd276202055e9c963ed6a401122",
    source: "slack",
    name: "action_time",
    run: action_time,
}];
