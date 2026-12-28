// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `aws_bedrock_agentcore`'s agent and endpoint, off the metric's dimension.

use serde_json::Value;

use dfe_core::Event;

use super::Entry;

/// `<agent>::<endpoint>` as its two names.
fn agent_and_endpoint(event: &mut Event, _params: &Value) {
    let Some((agent, endpoint)) = event
        .get_str("aws.dimensions.Name")
        .and_then(|name| name.split_once("::"))
        .filter(|(agent, endpoint)| {
            !agent.is_empty() && !endpoint.is_empty() && !endpoint.contains("::")
        })
        .map(|(agent, endpoint)| (agent.to_owned(), endpoint.to_owned()))
    else {
        return;
    };
    let _ = event.set("aws.bedrock_agentcore.agent_name", agent);
    let _ = event.set("aws.bedrock_agentcore.endpoint_name", endpoint);
}

/// The script equivalents this module registers.
pub const ENTRIES: &[Entry] = &[Entry {
    hash: "cd587055345d02333e83cbfad01b3f615a2838e1ad10549696122a41f4708044",
    source: "aws_bedrock_agentcore",
    name: "agent_and_endpoint",
    run: agent_and_endpoint,
}];
