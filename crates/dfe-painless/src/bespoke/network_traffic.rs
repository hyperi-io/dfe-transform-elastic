// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `network_traffic`'s NFS host name, which older agents sent as one dotted key.

use serde_json::Value;

use dfe_core::Event;

use super::Entry;

/// The `host.hostname` key moved under `network_traffic.nfs`, or left where it
/// is if that holds something else.
fn nfs_host_name(event: &mut Event, _params: &Value) {
    const KEY: &str = "host.hostname";
    let Some(name) = event.as_value().get(KEY).cloned() else {
        return;
    };
    if (name.is_null() || event.set("network_traffic.nfs.host.hostname", name).is_ok())
        && let Some(members) = event.as_value_mut().as_object_mut()
    {
        members.shift_remove(KEY);
    }
}

/// The script equivalents this module registers.
pub const ENTRIES: &[Entry] = &[Entry {
    hash: "3684327198a59a501cfc0969133d1b78aa5f9302c9d91a93e6181bb664952685",
    source: "network_traffic",
    name: "nfs_host_name",
    run: nfs_host_name,
}];
