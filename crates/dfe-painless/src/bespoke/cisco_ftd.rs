// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `cisco_ftd`'s failover messages, whose text is the reason.

use serde_json::Value;

use dfe_core::Event;

use super::Entry;

/// `event.reason` as the whole message, for ids 101001 to 105052.
fn failover_reason(event: &mut Event, _params: &Value) {
    let id = event.get_as_i64("_temp_.cisco.message_id");
    if id.is_some_and(|id| (101_001..=105_052).contains(&id))
        && let Some(message) = event.get_string("message")
    {
        let _ = event.set("event.reason", message);
    }
}

/// The script equivalents this module registers.
pub const ENTRIES: &[Entry] = &[Entry {
    hash: "ee5596f23dec942fb158774b34cbb98fc46617082e2aa9ac5bf65b64de145dd7",
    source: "cisco_ftd",
    name: "failover_reason",
    run: failover_reason,
}];
