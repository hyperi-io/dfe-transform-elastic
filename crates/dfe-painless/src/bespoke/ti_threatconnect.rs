// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `ti_threatconnect`'s expiry, for an indicator the feed gives none.

use serde_json::Value;

use dfe_core::Event;

use super::Entry;
use crate::indicator_expiry::expire_from;

/// `json.deleted_at` as the last change plus the configured lifetime.
fn default_expiry(event: &mut Event, _params: &Value) {
    expire_from(event, "json.lastModified", "json.deleted_at");
}

/// The script equivalents this module registers.
pub const ENTRIES: &[Entry] = &[Entry {
    hash: "7a83e920e15c32af1d12323a705493274e8226a6374243064c5665f77d3ce852",
    source: "ti_threatconnect",
    name: "default_expiry",
    run: default_expiry,
}];
