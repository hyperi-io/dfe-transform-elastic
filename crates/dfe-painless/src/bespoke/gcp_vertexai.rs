// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `gcp_vertexai`'s key names, in the prompt as well as the response.

use serde_json::Value;

use dfe_core::Event;

use super::Entry;
use crate::common::keys_to_snake_case;
use crate::helpers::SnakeRule;

/// Every key of the request and the response in snake case.
fn prompt_and_response_keys(event: &mut Event, _params: &Value) {
    let Some(logs) = event
        .as_value_mut()
        .pointer_mut("/gcp/vertexai/prompt_response_logs")
    else {
        return;
    };
    for member in ["full_request", "full_response"] {
        if let Some(held) = logs.get_mut(member) {
            keys_to_snake_case(held, SnakeRule::CamelBreak);
        }
    }
}

/// The script equivalents this module registers.
pub const ENTRIES: &[Entry] = &[Entry {
    hash: "52de863f006b3ea222121714f06e7b5a09659dc844a621b8bc027adebef0232c",
    source: "gcp_vertexai",
    name: "prompt_and_response_keys",
    run: prompt_and_response_keys,
}];
