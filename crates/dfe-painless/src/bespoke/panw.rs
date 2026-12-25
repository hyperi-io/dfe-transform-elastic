// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `panw`'s file name, from a Unix or a Windows path.

use serde_json::Value;

use dfe_core::Event;

use super::Entry;

/// `script_b7379098`: what follows the last `/`, or the last `\` where there is no `/`.
fn file_name(event: &mut Event, _params: &Value) {
    let Some(path) = event.get_str("file.path") else {
        return;
    };
    let separator = if path.contains('/') { '/' } else { '\\' };
    let name = path.rsplit(separator).next().unwrap_or(path);
    if !name.is_empty() {
        let _ = event.set("file.name", name.to_owned());
    }
}

/// The script equivalents this module registers.
pub const ENTRIES: &[Entry] = &[Entry {
    hash: "9f980c28bb5635e008b94e0d170e411c56d49839954e6befb59d2fa4b183a1fe",
    source: "panw",
    name: "file_name",
    run: file_name,
}];
