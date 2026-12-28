// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `auth0`'s login start and end, sent as text or in scientific notation.

use serde_json::Value;

use dfe_core::Event;

use super::Entry;

/// A millisecond stamp as a whole number, whatever notation it came in.
fn whole_millis(event: &mut Event, path: &str) {
    let stamp: Option<f64> = event
        .get_as_string(path)
        .and_then(|text| text.trim().parse().ok())
        .filter(|stamp: &f64| stamp.is_finite());
    if let Some(stamp) = stamp {
        event.update(path, stamp.round() as i64);
    }
}

/// When the login started.
fn initiated_at(event: &mut Event, _params: &Value) {
    whole_millis(event, "auth0.logs.data.details.initiatedAt");
}

/// When the login completed.
fn completed_at(event: &mut Event, _params: &Value) {
    whole_millis(event, "auth0.logs.data.details.completedAt");
}

/// The script equivalents this module registers.
pub const ENTRIES: &[Entry] = &[
    Entry {
        hash: "2d69e31d85c7587cf7ea336ce1baf0bdd77c140a14dddd3cb94bbc8bfb4d4723",
        source: "auth0",
        name: "initiated_at",
        run: initiated_at,
    },
    Entry {
        hash: "39f5d94fd84a4fee55e55898f0d630ff54953a607ddff160f0fac3d3fd0ff787",
        source: "auth0",
        name: "completed_at",
        run: completed_at,
    },
];
