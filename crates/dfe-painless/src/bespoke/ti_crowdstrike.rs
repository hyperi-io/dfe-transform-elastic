// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `ti_crowdstrike`'s indicator value, filed under the ECS field its own IOC
//! type names.

use serde_json::Value;

use super::Entry;
use crate::indicator_expiry::{CONFIGURED, configured_lifetime, expire_from};
use dfe_core::event::Event;

/// `ti_crowdstrike/ioc`, the untagged STIX mapping processor:
/// `threat.indicator.type`, and the value copied to the field that type asks
/// for.
///
/// Every write descends `ctx.threat.indicator` with no null guard, so a
/// document that never built it raises and the processor's own `on_failure`
/// takes the whole thing -- not even the type is written.
fn ioc_value_by_type(event: &mut Event, params: &Value) {
    if !matches!(event.get("threat.indicator"), Some(Value::Object(_))) {
        return;
    }
    let Some(ioc_type) = event.get_string("ti_crowdstrike.ioc.type") else {
        return;
    };
    let Some(mapping) = params.get(&ioc_type).and_then(Value::as_str) else {
        return;
    };
    let target = match (ioc_type.as_str(), mapping) {
        // An IP is left alone here so the conversion checks further down the
        // pipeline get to decide which of the two address fields it lands in.
        ("domain", _) => "threat.indicator.url.domain",
        ("md5", "file") => "threat.indicator.file.hash.md5",
        ("sha256", "file") => "threat.indicator.file.hash.sha256",
        ("sha1", "file") => "threat.indicator.file.hash.sha1",
        _ => "",
    };
    let _ = event.set("threat.indicator.type", mapping.to_owned());
    if target.is_empty() {
        return;
    }
    let Some(value) = event.get("ti_crowdstrike.ioc.value").cloned() else {
        return;
    };
    let _ = event.set(target, value);
}

/// `ti_crowdstrike/intel`, `script-default-deleted_at`: `json.deleted_at`, the
/// configured lifetime after `json.last_updated`, both in epoch seconds.
fn intel_deleted_at(event: &mut Event, _params: &Value) {
    let Some((unit, count)) = configured_lifetime(event, CONFIGURED) else {
        return;
    };
    let seconds = match unit {
        'd' => 24 * 60 * 60,
        'h' => 60 * 60,
        _ => 60,
    };
    let expiry = event
        .get_as_i64("json.last_updated")
        .and_then(|from| from.checked_add(count.checked_mul(seconds)?));
    if let Some(expiry) = expiry {
        let _ = event.set("json.deleted_at", expiry);
    }
}

/// `ti_crowdstrike/ioc`, `script-default-deleted_at`: `json.deleted_at`, the
/// configured lifetime after `json.modified_on`.
fn ioc_deleted_at(event: &mut Event, _params: &Value) {
    expire_from(event, "json.modified_on", "json.deleted_at");
}

/// The script equivalents this module registers.
pub const ENTRIES: &[Entry] = &[
    Entry {
        hash: "a91c16c88d4edef0c9e6ecbdb5f8bf28cb73d35dbaea807396ca2f6e364baa28",
        source: "ti_crowdstrike",
        name: "ioc_deleted_at",
        run: ioc_deleted_at,
    },
    Entry {
        hash: "605fb98ed9cea0256ae2a57306b745f29b40ce092b84f2c13a4080f5c23ef5e7",
        source: "ti_crowdstrike",
        name: "ioc_value_by_type",
        run: ioc_value_by_type,
    },
    Entry {
        hash: "ec98350b337e10fb3340cbc6e35a7ffd839ea36b22954f22ee3742e707dda7b6",
        source: "ti_crowdstrike",
        name: "intel_deleted_at",
        run: intel_deleted_at,
    },
];
