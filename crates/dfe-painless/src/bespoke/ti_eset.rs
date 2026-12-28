// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `ti_eset`'s email addresses, sent as one line.

use serde_json::Value;

use dfe_core::Event;

use super::Entry;
use crate::helpers::members_for;

/// Each address as its own list member.
fn email_addresses(event: &mut Event, _params: &Value) {
    let path = "threat.indicator.email.address";
    let Some(line) = event.get_string(path) else {
        return;
    };
    let addresses = line.split(' ').filter(|address| !address.is_empty());
    if let Some(addresses) = members_for(event, path, addresses) {
        event.update(path, addresses);
    }
}

/// The script equivalents this module registers.
pub const ENTRIES: &[Entry] = &[Entry {
    hash: "3973b161d11fdbf16f27291ec8db031b3d71ca90938ed88e9db81a55709cb7be",
    source: "ti_eset",
    name: "email_addresses",
    run: email_addresses,
}];
