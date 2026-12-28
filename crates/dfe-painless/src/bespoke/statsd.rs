// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! The `StatsD` timers `airflow` and `envoyproxy` read.

use serde_json::{Map, Value};

use dfe_core::Event;

use super::Entry;
use crate::helpers::names;

/// The rates and percentiles neither integration keeps.
const DERIVED: [&str; 6] = ["1m_rate", "5m_rate", "15m_rate", "p75", "p95", "p99"];

/// Drop a timer's derived readings.
fn drop_derived(timer: &mut Value) {
    if let Some(readings) = timer.as_object_mut() {
        readings.retain(|name, _| !DERIVED.iter().any(|derived| name.starts_with(derived)));
    }
}

/// Each airflow timer without its rates and percentiles.
fn airflow_timers(event: &mut Event, _params: &Value) {
    if let Some(Value::Object(timers)) = event.as_value_mut().get_mut("airflow") {
        timers.values_mut().for_each(drop_derived);
    }
}

/// Each `envoy_<group>_<metric>` under `<group>` and each `envoy_<metric>` under
/// `<metric>`, without their rates and percentiles. A name another metric has
/// already leaves this one under its own key.
fn envoy_metrics(event: &mut Event, params: &Value) {
    let Some(Value::Object(held)) = event.as_value_mut().get_mut("envoy") else {
        return;
    };
    let mut single = Vec::new();
    let mut grouped = Vec::new();
    let mut metrics = Map::with_capacity(held.len());
    for (key, mut metric) in std::mem::take(held) {
        drop_derived(&mut metric);
        match place(&key, params) {
            Place::Key => {
                metrics.insert(key, metric);
            }
            Place::Name(_) => single.push((key, metric)),
            Place::Group(..) => grouped.push((key, metric)),
        }
    }
    let mut groups: Map<String, Value> = Map::new();
    for (key, metric) in single.into_iter().chain(grouped) {
        match place(&key, params) {
            Place::Name(name) if !metrics.contains_key(name) => {
                metrics.insert(name.to_owned(), metric);
            }
            Place::Group(group, name) if !metrics.contains_key(group) => {
                if let Some(Value::Object(members)) = groups.get_mut(group) {
                    members.insert(name.to_owned(), metric);
                } else {
                    let members = Map::from_iter([(name.to_owned(), metric)]);
                    groups.insert(group.to_owned(), members.into());
                }
            }
            _ => {
                metrics.insert(key, metric);
            }
        }
    }
    metrics.extend(groups);
    *held = metrics;
}

/// Where a metric's key puts it.
enum Place<'k> {
    /// Under the key as it is.
    Key,
    /// Under this name.
    Name(&'k str),
    /// Under this group, by this name.
    Group(&'k str, &'k str),
}

/// Read one key. A group is what comes before the first `_`, unless `params`
/// lists a longer one.
fn place<'k>(key: &'k str, params: &Value) -> Place<'k> {
    let Some(name) = key.strip_prefix("envoy_") else {
        return Place::Key;
    };
    let listed = names(params, "special_cases").find_map(|group| {
        let rest = name.strip_prefix(group)?;
        (rest.is_empty() || rest.starts_with('_')).then_some(group.len())
    });
    let at = listed.or_else(|| name.find('_')).unwrap_or(name.len());
    match (&name[..at], name[at..].strip_prefix('_')) {
        ("", _) | (_, Some("")) => Place::Key,
        (name, None) => Place::Name(name),
        (group, Some(rest)) => Place::Group(group, rest),
    }
}

/// The script equivalents this module registers.
pub const ENTRIES: &[Entry] = &[
    Entry {
        hash: "861409f98e38964b337600bde51895bb6f96ece3b760fdfda7d9e6ee502969f3",
        source: "airflow",
        name: "airflow_timers",
        run: airflow_timers,
    },
    Entry {
        hash: "c243992764b2eee35393d14da9ac1dc07b88ff188cb2d21d9d52ee81bacd461a",
        source: "envoyproxy",
        name: "envoy_metrics",
        run: envoy_metrics,
    },
];
