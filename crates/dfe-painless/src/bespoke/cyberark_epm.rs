// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `cyberark_epm`'s process hash, under the algorithm its length gives away.

use serde_json::Value;

use dfe_core::Event;

use super::Entry;
use crate::helpers::digest_name;

/// `process.hash.<algorithm>` and `related.hash`.
fn process_hash(event: &mut Event, _params: &Value) {
    let Some(hash) = event.get_string("cyberark_epm.raw_event.source_process_hash") else {
        return;
    };
    if let Some(algorithm) = digest_name(&hash) {
        let _ = event.set(&format!("process.hash.{algorithm}"), hash.clone());
        let _ = event.append_unique("related.hash", hash);
    }
}

/// The script equivalents this module registers.
pub const ENTRIES: &[Entry] = &[Entry {
    hash: "4277b453206138580390702f7b986c70efe4e54985449c257084a4ee9c7ffda7",
    source: "cyberark_epm",
    name: "process_hash",
    run: process_hash,
}];
