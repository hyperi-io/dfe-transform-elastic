// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `coredns`'s response code by name.

use serde_json::Value;

use dfe_core::Event;

use super::Entry;
use crate::helpers::whole_number;

/// `dns.response_code` as the name its number stands for.
fn response_code_name(event: &mut Event, params: &Value) {
    let name = event
        .get("dns.response_code")
        .and_then(whole_number)
        .and_then(|code| usize::try_from(code).ok())
        .and_then(|code| params.get("codes")?.get(code));
    if let Some(name) = name {
        event.update("dns.response_code", name.clone());
    }
}

/// The script equivalents this module registers.
pub const ENTRIES: &[Entry] = &[Entry {
    hash: "5c5ef5d840ddecc699639bdc6240821c088e6b8737d05eb114372a485020623c",
    source: "coredns",
    name: "response_code_name",
    run: response_code_name,
}];
