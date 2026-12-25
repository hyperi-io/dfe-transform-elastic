// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `panw_cortex_xdr`'s full name for the host of an event.

use serde_json::Value;

use dfe_core::Event;

use super::Entry;

/// `create_host_name_from_host_hostname_and_host_domain`: the host's name in its
/// domain, which it may already hold.
fn full_host_name(event: &mut Event, _params: &Value) {
    let lower = |path: &str| event.get_str(path).map(str::to_lowercase);
    let (Some(host), Some(domain)) = (lower("host.hostname"), lower("host.domain")) else {
        return;
    };
    let is_full = host
        .strip_suffix(&domain)
        .is_some_and(|name| name.ends_with('.'));
    let name = if is_full {
        host
    } else {
        format!("{host}.{domain}")
    };
    let _ = event.set("host.name", name);
}

/// The script equivalents this module registers.
pub const ENTRIES: &[Entry] = &[Entry {
    hash: "6fa18bcc5480772247a96e4e3ee7b258dc41a27af2efb19a74ebe57cb79af025",
    source: "panw_cortex_xdr",
    name: "full_host_name",
    run: full_host_name,
}];
