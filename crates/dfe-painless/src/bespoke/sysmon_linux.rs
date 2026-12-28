// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `sysmon_linux`'s process names, off the executables' paths.

use serde_json::Value;

use dfe_core::Event;

use super::Entry;
use crate::helpers::file_name;

/// What sysmon writes for an executable it couldn't resolve.
const UNKNOWN: &str = "(null)";

/// The process's and its parent's name. The syslog header's `sysmon` holds
/// `process.name` until the executable gives the process's own.
fn process_names(event: &mut Event, _params: &Value) {
    for (path, target) in [
        ("process.executable", "process.name"),
        ("process.parent.executable", "process.parent.name"),
    ] {
        let name = event
            .get_str(path)
            .filter(|path| *path != UNKNOWN)
            .and_then(file_name)
            .map(str::to_owned);
        if let Some(name) = name {
            let _ = event.set(target, name);
        }
    }
}

/// The script equivalents this module registers.
pub const ENTRIES: &[Entry] = &[Entry {
    hash: "1b0401c83090e2bf57fa5c63e4842a1d19070b2ee5148e6c9948091ca7a68c16",
    source: "sysmon_linux",
    name: "process_names",
    run: process_names,
}];
