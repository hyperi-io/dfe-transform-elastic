// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `microsoft_exchange_online_message_trace`'s mail direction.

use serde_json::Value;

use dfe_core::Event;

use super::Entry;

/// `microsoft_exchange_online_message_trace/log`: `email.direction`, from which
/// ends of the message are in the domains the integration is told are local.
///
/// The setting is one domain or a list, compared without case.
fn mail_direction(event: &mut Event, _params: &Value) {
    let is_local = |path: &str| {
        let Some(domain) = event.get_str(path) else {
            return false;
        };
        let matches = |local: &Value| {
            local
                .as_str()
                .is_some_and(|local| local.to_lowercase() == domain.to_lowercase())
        };
        match event.get("_conf.local_domains") {
            Some(Value::Array(domains)) => domains.iter().any(matches),
            Some(one) => matches(one),
            None => false,
        }
    };
    let direction = match (is_local("source.domain"), is_local("destination.domain")) {
        (true, true) => "internal",
        (false, false) => "external",
        (true, false) => "outbound",
        (false, true) => "inbound",
    };
    let _ = event.set("email.direction", direction);
}

/// The script equivalent this module registers.
pub const ENTRIES: &[Entry] = &[Entry {
    hash: "b907613780f43c3038ce3eaaa3675b1b7985ee515e2d89a755b6887b8166afcb",
    source: "microsoft_exchange_online_message_trace",
    name: "mail_direction",
    run: mail_direction,
}];
