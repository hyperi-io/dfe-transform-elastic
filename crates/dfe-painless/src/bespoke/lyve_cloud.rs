// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `lyve_cloud`'s related addresses, without those that failed to parse.

use std::collections::HashSet;

use serde_json::Value;

use dfe_core::Event;

use super::Entry;

/// `related.ip` less every member of `_failed_ips`.
fn drop_failed_ips(event: &mut Event, _params: &Value) {
    let Some(mut addresses) = event.take_array("related.ip") else {
        return;
    };
    if let Some(failed) = event.get_array("_failed_ips") {
        let failed: HashSet<&Value> = failed.iter().collect();
        addresses.retain(|address| !failed.contains(address));
    }
    event.update("related.ip", addresses);
}

/// The script equivalents this module registers.
pub const ENTRIES: &[Entry] = &[Entry {
    hash: "a14dbc7dc1726e1cdf45e78bd90df22710cf88e75d03c69cb66f79ee463d7a13",
    source: "lyve_cloud",
    name: "drop_failed_ips",
    run: drop_failed_ips,
}];
