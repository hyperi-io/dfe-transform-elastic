// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `aws_securityhub`'s threat intelligence, copied into `related`.

use serde_json::Value;

use dfe_core::Event;

use super::Entry;
use crate::helpers::{keyword, whole_number};

/// Each observable in the `related` list its OCSF type belongs to.
fn related_from_osint(event: &mut Event, _params: &Value) {
    let related: Vec<(&str, Value)> = event
        .get_array("aws_securityhub.finding.osint")
        .map_or_default(|entries| entries.iter().filter_map(related).collect());
    for (field, value) in related {
        let _ = event.append_unique(field, value);
    }
}

/// One observable's list and value, by OCSF `type_id`.
fn related(entry: &Value) -> Option<(&'static str, Value)> {
    let field = match whole_number(entry.get("type_id")?)? {
        1 => "related.ip",
        2 | 3 => "related.hosts",
        4 => "related.hash",
        9 => "related.user",
        _ => return None,
    };
    Some((field, keyword(entry.get("value")?)?))
}

/// The script equivalents this module registers.
pub const ENTRIES: &[Entry] = &[Entry {
    hash: "649d23a489c0f13835d19049f4bc7af826469ad9e0bc9c4ec322c27f8ef029a3",
    source: "aws_securityhub",
    name: "related_from_osint",
    run: related_from_osint,
}];
