// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `crowdstrike`'s users, their address and a file's extension.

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

/// `set_user_from_users_entries`: the name and SID of one of a detection's
/// users, and every name in `related.user`.
///
/// The two come from the same entry, which agrees with whichever of them the
/// event has already.
fn users(event: &mut Event, _params: &Value) {
    let Some(users) = event.get_array("crowdstrike.alert.users") else {
        return;
    };
    let member = |user: &Value, name: &str| user.get(name).filter(|held| is_text(held)).cloned();
    let held = ["user.name", "user.id"].map(|path| event.get(path).filter(|held| !is_blank(held)));
    let entries: Vec<[Option<Value>; 2]> = users
        .iter()
        .map(|user| ["user_name", "sid"].map(|name| member(user, name)))
        .collect();
    let mut agreeing = entries.iter().filter(|entry| {
        let mut pairs = entry.iter().zip(held);
        pairs.all(|(member, held)| held.is_none() || member.as_ref() == held)
    });
    let first = agreeing.clone().find(|[name, _]| name.is_some());
    let chosen = first.or_else(|| agreeing.find(|[_, sid]| sid.is_some()));
    if let Some([name, sid]) = chosen.cloned() {
        for (target, value) in [("user.name", name), ("user.id", sid)] {
            if let Some(value) = value {
                let _ = event.set(target, value);
            }
        }
    }
    for name in entries.into_iter().filter_map(|[name, _]| name) {
        let _ = event.append_unique("related.user", name);
    }
}

/// Whether the value is text that says something.
fn is_text(value: &Value) -> bool {
    value.is_string() && !is_blank(value)
}

/// Whether the value is a null or an empty string.
fn is_blank(value: &Value) -> bool {
    value.is_null() || value.as_str() == Some("")
}

/// The script equivalents this module registers.
pub const ENTRIES: &[Entry] = &[
    Entry {
        hash: "83db786d250f738041f9e7ad40f33ba0f5777f8242e40eca62eb46336f32c882",
        source: "crowdstrike",
        name: "users",
        run: users,
    },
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
