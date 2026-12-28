// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `carbon_black_cloud`'s `related` lists, without their repeats.

use serde_json::Value;

use dfe_core::Event;

use super::Entry;
use crate::helpers::dedup_array;

/// Each `related` value once, and the hashes in order.
fn unique_related(event: &mut Event, _params: &Value) {
    let Some(related) = event.as_value_mut().get_mut("related") else {
        return;
    };
    for field in ["user", "ip", "hash"] {
        if let Some(Value::Array(values)) = related.get_mut(field) {
            dedup_array(values);
            if field == "hash" {
                values.sort_by(|a, b| a.as_str().cmp(&b.as_str()));
            }
        }
    }
}

/// The script equivalents this module registers.
pub const ENTRIES: &[Entry] = &[
    Entry {
        hash: "01f6c5ddf8aecdb26bbca314a25cf7f77e1aba4737487ca5d5bf640fc9bdebe9",
        source: "carbon_black_cloud",
        name: "unique_related",
        run: unique_related,
    },
    Entry {
        hash: "45172127de01ec44f5a072af889c3c7daeab5f8eff1da34dea96da393bb6b74b",
        source: "carbon_black_cloud",
        name: "unique_related",
        run: unique_related,
    },
];
