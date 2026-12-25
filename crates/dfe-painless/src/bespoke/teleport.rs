// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `teleport`'s choice of cloud metadata, by tag.

use serde_json::Value;

use dfe_core::Event;

use super::Entry;
use super::qualys_vmdr::remove_tag;

/// Take out the tag that asks for both, and the agent's own where it sent no cloud metadata.
fn cloud_tags(event: &mut Event, _params: &Value) {
    remove_tag(event, "both");
    if !event.has_value("cloud") {
        remove_tag(event, "elastic_cloud_data");
    }
}

/// The script equivalents this module registers.
pub const ENTRIES: &[Entry] = &[Entry {
    hash: "f41b37361ab552b315ceaa5a559a699a64a16c6f61407893e5284af6f79e66ba",
    source: "teleport",
    name: "cloud_tags",
    run: cloud_tags,
}];
