// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `entityanalytics_entra_id`'s original event, kept where the tag asks for it.

use serde_json::Value;

use dfe_core::Event;

use super::Entry;
use crate::helpers::event_text;

/// `event.original` as the event's JSON.
fn keep_original(event: &mut Event, _params: &Value) {
    if let Some(text) = event_text(event) {
        let _ = event.set("event.original", text);
    }
}

/// The script equivalents this module registers.
pub const ENTRIES: &[Entry] = &[Entry {
    hash: "0f9f3bf9e89aec7d2b91d8e09ed29304a5921ee602c03fab36d34f78dffc701d",
    source: "entityanalytics_entra_id",
    name: "keep_original",
    run: keep_original,
}];
