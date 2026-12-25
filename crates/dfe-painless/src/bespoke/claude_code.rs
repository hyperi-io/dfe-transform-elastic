// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `claude_code` and `claude_cowork`'s copy of the event as it arrived.

use serde_json::Value;

use dfe_core::Event;

use super::Entry;
use crate::helpers::event_text;

/// `set_event_original`: the whole event as text, and the tag that keeps it.
fn event_original(event: &mut Event, _params: &Value) {
    let Some(text) = event_text(event) else {
        return;
    };
    let _ = event.set("event.original", text);
    let _ = event.append_unique("tags", "preserve_original_event");
}

/// The script equivalents this module registers.
pub const ENTRIES: &[Entry] = &[Entry {
    hash: "d7e8b5ffca6572aa6dad38f2b15e39c4ae7cedd63e380a701190ab5218c7f805",
    source: "claude_code",
    name: "event_original",
    run: event_original,
}];
