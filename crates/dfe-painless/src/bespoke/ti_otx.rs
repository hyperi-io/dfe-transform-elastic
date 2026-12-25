// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `ti_otx`'s expiry for an indicator that arrives without one.

use serde_json::Value;

use dfe_core::Event;

use super::Entry;
use crate::indicator_expiry::expire_from;

/// `ti_otx/pulses_subscribed`, `script-default-expiration`: `otx.expiration`,
/// the configured lifetime after the indicator was created.
fn default_expiration(event: &mut Event, _params: &Value) {
    expire_from(event, "otx.created", "otx.expiration");
}

/// The script equivalent this module registers.
pub const ENTRIES: &[Entry] = &[Entry {
    hash: "507d03709367d0bf10947c2311586cbe50e24853e8548756463fb8b3ae58fe1b",
    source: "ti_otx",
    name: "default_expiration",
    run: default_expiration,
}];
