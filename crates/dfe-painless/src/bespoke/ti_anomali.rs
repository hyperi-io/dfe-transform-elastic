// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `ti_anomali`'s expiry for an indicator the feed never deletes.

use serde_json::Value;

use dfe_core::Event;
use dfe_core::date_formats::{iso8601_is_before, iso8601_plus};

use super::Entry;
use crate::indicator_expiry::{DEFAULT_DAYS, expire_from, lifetime};

/// `ti_anomali/threatstream`, `script-default-deleted_at`: `json.deleted_at`,
/// the configured lifetime after the indicator was added.
fn default_deleted_at(event: &mut Event, _params: &Value) {
    expire_from(event, "json.added_at", "json.deleted_at");
}

/// `ti_anomali/intelligence`, `script_calculate_deletion_scheduled_at`: the
/// configured lifetime after now, or the indicator's own expiry where that is first.
fn deletion_scheduled_at(event: &mut Event, _params: &Value) {
    let (Some(now), Some(configured)) = (
        event.get_str("@timestamp"),
        event.get_str("_conf.ioc_duration_before_deletion"),
    ) else {
        return;
    };
    let span = lifetime(configured);
    let (unit, count) = span.unwrap_or(('d', DEFAULT_DAYS));
    let Some(due) = iso8601_plus(now, unit, count, 0) else {
        return;
    };
    let own = event.get_str("json.expiration_ts").map(str::to_owned);
    let due = own
        .filter(|own| iso8601_is_before(own, &due) == Some(true))
        .unwrap_or(due);
    if span.is_none() {
        let _ = event.append(
            "error.message",
            "invalid ioc_duration_before_deletion: using default 90 days",
        );
    }
    let _ = event.set("json.deletion_scheduled_at", due);
}

/// The script equivalents this module registers.
pub const ENTRIES: &[Entry] = &[
    Entry {
        hash: "e5db9eb3633b4753703de6805af81b4f5781cf6585f09ffffa5741e5b1c74eb3",
        source: "ti_anomali",
        name: "default_deleted_at",
        run: default_deleted_at,
    },
    Entry {
        hash: "e2f9a7bcaad6107512fb152cb44a2fcf6cd6450c0be3e58154670e65ad245e20",
        source: "ti_anomali",
        name: "deletion_scheduled_at",
        run: deletion_scheduled_at,
    },
];
