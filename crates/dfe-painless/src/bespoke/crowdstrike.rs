// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `crowdstrike`'s user address and file extension.

use serde_json::Value;

use dfe_core::Event;

use super::Entry;

/// `set_user_email_from_email_addresses`: the first address an identity has.
fn first_address(event: &mut Event, _params: &Value) {
    let addresses = event.get_array("crowdstrike.idp.timeline.user_entity.email_addresses");
    if let Some(first) = addresses.and_then(|held| held.first())
        && !first.is_null()
    {
        let _ = event.set("user.email", first.clone());
    }
}

/// `extract_file_extension_from_filename`: the extension in lower case, where there is one.
fn file_extension(event: &mut Event, _params: &Value) {
    if let Some((_, extension)) = event
        .get_str("crowdstrike.event.Filename")
        .and_then(|name| name.rsplit_once('.'))
        && !extension.is_empty()
    {
        let _ = event.set("file.extension", extension.to_lowercase());
    }
}

/// The script equivalents this module registers.
pub const ENTRIES: &[Entry] = &[
    Entry {
        hash: "192929b5a7391f7c34e84e5325643159d73e35ffc11fdc2580c48f4f09ca713b",
        source: "crowdstrike",
        name: "first_address",
        run: first_address,
    },
    Entry {
        hash: "9a72b3b61b62f76ff327d25e426b686cdbd9f3f072358d568a2258cf0247e5d5",
        source: "crowdstrike",
        name: "file_extension",
        run: file_extension,
    },
];
