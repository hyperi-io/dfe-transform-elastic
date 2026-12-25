// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `ti_threatq`'s indicator expiry and the reason for it.

use serde_json::Value;

use dfe_core::Event;
use dfe_core::date_formats::iso8601_plus;

use super::Entry;

const EXPIRY: &str = "threatq.ioc_expired_at";

/// `script-expired_ioc`: when the indicator expires, and which setting decided it.
fn indicator_expiry(event: &mut Event, params: &Value) {
    let is_expired = event.get_str("threatq.status") == Some("Expired");
    if !event.has_value(EXPIRY) {
        let expiry = if is_expired {
            event.get_str("@timestamp").map(str::to_owned)
        } else {
            configured_expiry(event)
        };
        let Some(expiry) = expiry else {
            return;
        };
        let _ = event.set(EXPIRY, expiry);
    }
    let reason = if event.has_value("threatq.expired_at") {
        "expired_at"
    } else if event.has_value("threatq.expires_at") {
        "expires_at"
    } else if is_expired {
        "expired_status"
    } else {
        "expired_default"
    };
    if let Some(reason) = params.get(reason) {
        let _ = event.set("threatq.ioc_expiration_reason", reason.clone());
    }
}

/// The last update plus the operator's `10d`, `5h` or `30m`, or 90 days where it isn't one.
fn configured_expiry(event: &mut Event) -> Option<String> {
    let updated = event.get_str("threatq.updated_at")?.to_owned();
    let duration = event.get_as_string("_conf.ioc_expiration_duration")?;
    let configured = duration.chars().next_back().and_then(|unit| {
        let count: i64 = duration.strip_suffix(unit)?.parse().ok()?;
        iso8601_plus(&updated, unit, count, 0)
    });
    if configured.is_none() {
        let message = "invalid ioc_expiration_duration: using default 90 days";
        let _ = event.append("error.message", message);
    }
    configured.or_else(|| iso8601_plus(&updated, 'd', 90, 0))
}

/// The script equivalents this module registers.
pub const ENTRIES: &[Entry] = &[Entry {
    hash: "2a0961fdf41b15a4cb81ea4ada2fab61c1d222a1e3ac3e879e69439f05c2406e",
    source: "ti_threatq",
    name: "indicator_expiry",
    run: indicator_expiry,
}];
