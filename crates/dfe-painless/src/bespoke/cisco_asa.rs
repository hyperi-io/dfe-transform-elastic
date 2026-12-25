// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `cisco_asa`'s repeated messages.

use serde_json::Value;

use dfe_core::Event;

use super::Entry;

/// `script_message_repeats`: the message inside a `message repeated 5 times: [ ... ]` line.
fn repeated_message(event: &mut Event, _params: &Value) {
    if let (Some(prefix), Some(message)) = (
        event.get_str("_temp_.message_prefix"),
        event.get_str("_temp_.extracted_message"),
    ) {
        let whole = format!("{prefix}{message}");
        let _ = event.set("_temp_.full_message", whole);
    }
}

/// The script equivalents this module registers.
pub const ENTRIES: &[Entry] = &[Entry {
    hash: "b47f2ac68568e9f76176cb8b1459ed24335b7421948d4d2e32dd87bdfca08643",
    source: "cisco_asa",
    name: "repeated_message",
    run: repeated_message,
}];
