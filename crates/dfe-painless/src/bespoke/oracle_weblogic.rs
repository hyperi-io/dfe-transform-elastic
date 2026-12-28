// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `oracle_weblogic`'s deployment state by name.

use serde_json::Value;

use dfe_core::Event;

use super::Entry;
use crate::helpers::whole_number;

/// The states 0, 1 and 2 stand for.
const STATES: [&str; 3] = ["Shutdown", "Starting", "Running"];

/// The name of a deployed application's state.
fn deployment_state(event: &mut Event, _params: &Value) {
    let state = event
        .get("oracle_weblogic.deployed_application.deployment.state.value")
        .and_then(whole_number)
        .and_then(|state| STATES.get(usize::try_from(state).ok()?));
    if let Some(state) = state {
        let path = "oracle_weblogic.deployed_application.deployment.state.name";
        let _ = event.set(path, *state);
    }
}

/// The script equivalents this module registers.
pub const ENTRIES: &[Entry] = &[Entry {
    hash: "3a6ac4cf36296fa949742b34738acc545c2a5cb587b8db25ac4c49d7c1635566",
    source: "oracle_weblogic",
    name: "deployment_state",
    run: deployment_state,
}];
