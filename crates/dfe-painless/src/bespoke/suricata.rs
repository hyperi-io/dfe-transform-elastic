// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `suricata`'s eve passes: the trailing dot trimmed off a TLS server name,
//! the flow's span as a nanosecond duration, the host's MAC addresses and a
//! query's top-level domain.

use serde_json::Value;

use super::Entry;
use dfe_core::event::Event;

/// `suricata/eve`, processor `suricata_trim_tls_sni`:
/// `suricata.eve.tls.sni` without the trailing dot a fully qualified name
/// carries.
///
/// Everything ECS reads the name from -- `destination.domain`,
/// `related.hosts`, `tls.client.server_name` -- is copied out of it after this
/// runs, so one trim reaches all four.
fn trim_tls_sni(event: &mut Event, _params: &Value) {
    let Some(sni) = event.get_string("suricata.eve.tls.sni") else {
        return;
    };
    let Some(trimmed) = sni.strip_suffix('.') else {
        return;
    };
    let trimmed = trimmed.to_owned();
    event.update("suricata.eve.tls.sni", trimmed);
}

/// `suricata/eve`, the untagged flow-span processor: `event.duration` in
/// nanoseconds.
///
/// The script parses both ends inside a `try` and writes nothing where either
/// fails, so a flow with no end keeps no duration. A span that runs backwards
/// is dropped as well.
fn flow_duration(event: &mut Event, _params: &Value) {
    if !event.has_value("event") {
        return;
    }
    let (Some(start), Some(end)) = (
        instant_nanos(event, "event.start"),
        instant_nanos(event, "event.end"),
    ) else {
        return;
    };
    if start > end {
        return;
    }
    let _ = event.set("event.duration", end - start);
}

/// One ISO-8601 instant as nanoseconds since the epoch, or `None` where
/// `Instant.parse` would have raised.
fn instant_nanos(event: &Event, path: &str) -> Option<i64> {
    chrono::DateTime::parse_from_rfc3339(event.get_str(path)?)
        .ok()?
        .timestamp_nanos_opt()
}

/// `script_6d904333`: the host's MAC addresses as ECS writes them.
fn host_macs(event: &mut Event, _params: &Value) {
    let Some(held) = event.get_mut("host.mac") else {
        return;
    };
    let addresses = match held {
        Value::Array(addresses) => addresses.as_mut_slice(),
        one => std::slice::from_mut(one),
    };
    for address in addresses {
        if let Value::String(text) = address
            && text.contains(|c: char| c == ':' || c.is_lowercase())
        {
            *text = text.replace(':', "-").to_uppercase();
        }
    }
}

/// `suricata_dns_top_level_domain`: what follows the registered domain's first dot.
fn top_level_domain(event: &mut Event, _params: &Value) {
    let suffix = event
        .get_str("dns.question.registered_domain")
        .and_then(|domain| domain.split_once('.'))
        .map(|(_, suffix)| suffix.to_owned())
        .filter(|suffix| !suffix.is_empty());
    if let Some(suffix) = suffix {
        let _ = event.set("dns.question.top_level_domain", suffix);
    }
}

/// The script equivalents this module registers.
pub const ENTRIES: &[Entry] = &[
    Entry {
        hash: "d4806e8ffc92e2f74dc38a872168d9f7483f441f227ccbfb3825faabefd42190",
        source: "suricata",
        name: "host_macs",
        run: host_macs,
    },
    Entry {
        hash: "d53cddcd89da3357fac1464e3f1272ad0220695946cf2744d478f052583bc96a",
        source: "suricata",
        name: "top_level_domain",
        run: top_level_domain,
    },
    Entry {
        hash: "cf62239bdb15883ec349cf9e658e797c2c4b8b21f4f01d98058c0ee4e546da1f",
        source: "suricata",
        name: "trim_tls_sni",
        run: trim_tls_sni,
    },
    Entry {
        hash: "8e303327b531f01b62d6873b2d874615ea57eeaace24002330dd89cf74e744b4",
        source: "suricata",
        name: "flow_duration",
        run: flow_duration,
    },
];
