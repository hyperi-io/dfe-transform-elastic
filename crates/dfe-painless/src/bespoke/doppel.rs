// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `doppel`'s tags, which arrive as objects.

use serde_json::Value;

use dfe_core::Event;

use super::Entry;
use crate::helpers::painless_to_string;

/// Each tag as its name, in text.
fn flatten_tags(event: &mut Event, _params: &Value) {
    let Some(Value::Array(tags)) = event.as_value_mut().get_mut("tags") else {
        return;
    };
    tags.retain_mut(|tag| {
        if let Some(name) = tag.get_mut("name") {
            *tag = name.take();
        }
        if !tag.is_null() && !tag.is_string() {
            *tag = painless_to_string(tag).into();
        }
        !tag.is_null()
    });
}

/// The script equivalents this module registers.
pub const ENTRIES: &[Entry] = &[Entry {
    hash: "224fbf7f6d172f951b35aa161512c1996ce90907b7c9e29b8fb4de6798dec4c4",
    source: "doppel",
    name: "flatten_tags",
    run: flatten_tags,
}];
