// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `ti_anomali`'s expiry for an indicator the feed never deletes.

use serde_json::Value;

use dfe_core::Event;

use super::Entry;
use crate::indicator_expiry::expire_from;

/// `ti_anomali/threatstream`, `script-default-deleted_at`: `json.deleted_at`,
/// the configured lifetime after the indicator was added.
fn default_deleted_at(event: &mut Event, _params: &Value) {
    expire_from(event, "json.added_at", "json.deleted_at");
}

/// The script equivalent this module registers.
pub const ENTRIES: &[Entry] = &[Entry {
    hash: "e5db9eb3633b4753703de6805af81b4f5781cf6585f09ffffa5741e5b1c74eb3",
    source: "ti_anomali",
    name: "default_deleted_at",
    run: default_deleted_at,
}];
