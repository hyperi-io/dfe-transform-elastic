// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `kafka`'s metric names, which the fingerprint after each script tells one
//! metric set's documents apart by.

use serde_json::Value;

use dfe_core::Event;

use super::Entry;

/// The most text one record's metric names may come to, in bytes.
const NAMES_MAX: usize = 1024 * 1024;

/// Every leaf path under `kafka.<set>`, in order.
fn metric_names(event: &mut Event, set: &str) {
    let root = format!("kafka.{set}");
    let Some(metrics) = event.get(&root).filter(|metrics| metrics.is_object()) else {
        return;
    };
    if names_size(root.len(), metrics) > NAMES_MAX {
        let error = format!("field [{root}] has names too long to fingerprint");
        let _ = event.append("error.message", error);
        return;
    }
    let mut names: Vec<String> = Vec::new();
    let mut open = vec![(root, metrics)];
    while let Some((path, value)) = open.pop() {
        match value {
            Value::Object(members) => open.extend(
                members
                    .iter()
                    .map(|(name, member)| (format!("{path}.{name}"), member)),
            ),
            _ => names.push(path),
        }
    }
    names.sort_unstable();
    let _ = event.set(&format!("kafka_{set}_metric_fingerprint"), names);
}

/// How much text the path of `value`, which takes `path` bytes, and of
/// everything under it come to.
fn names_size(path: usize, value: &Value) -> usize {
    let members = value.as_object().into_iter().flatten();
    members
        .map(|(name, member)| names_size(path + 1 + name.len(), member))
        .fold(path, usize::saturating_add)
}

/// The consumer's metrics.
fn consumer(event: &mut Event, _params: &Value) {
    metric_names(event, "consumer");
}

/// The controller's metrics.
fn controller(event: &mut Event, _params: &Value) {
    metric_names(event, "controller");
}

/// The JVM's metrics.
fn jvm(event: &mut Event, _params: &Value) {
    metric_names(event, "jvm");
}

/// The log manager's metrics.
fn log_manager(event: &mut Event, _params: &Value) {
    metric_names(event, "log_manager");
}

/// The network's metrics.
fn network(event: &mut Event, _params: &Value) {
    metric_names(event, "network");
}

/// The producer's metrics.
fn producer(event: &mut Event, _params: &Value) {
    metric_names(event, "producer");
}

/// The replica manager's metrics.
fn replica_manager(event: &mut Event, _params: &Value) {
    metric_names(event, "replica_manager");
}

/// The topic's metrics.
fn topic(event: &mut Event, _params: &Value) {
    metric_names(event, "topic");
}

/// The script equivalents this module registers.
pub const ENTRIES: &[Entry] = &[
    Entry {
        hash: "769c9a27a62d1d5c09e03547ee78e72b38d81c72bdc978ff7e562a172ef261f5",
        source: "kafka",
        name: "consumer",
        run: consumer,
    },
    Entry {
        hash: "7914de0b43d8b9168ee9a1bb5d6a4cf6d9994c8ac3cf0c4e6bd0c3185eb18669",
        source: "kafka",
        name: "controller",
        run: controller,
    },
    Entry {
        hash: "9ac00f5b1ae7ab78eb8f424fcfe77291f2c8bf79289dc37bffb3d27031694f11",
        source: "kafka",
        name: "jvm",
        run: jvm,
    },
    Entry {
        hash: "a705aedb7d5e7e84efc25d789664054ed7bbf9b98524ac4ba1e2c9b501a1970b",
        source: "kafka",
        name: "log_manager",
        run: log_manager,
    },
    Entry {
        hash: "4a2b3046f7f3b923062813e6477dbf3cde627305ec175c3d18b48ca62feb4224",
        source: "kafka",
        name: "network",
        run: network,
    },
    Entry {
        hash: "1b0aeaab371cb730553f918f4a628591d4960adf931e0f0d714012ede980f1c3",
        source: "kafka",
        name: "producer",
        run: producer,
    },
    Entry {
        hash: "54e8d9ce021564da667ac548d8bb09dcef4da7aa40cf96d9f6e7ee8cdf7db752",
        source: "kafka",
        name: "replica_manager",
        run: replica_manager,
    },
    Entry {
        hash: "3231cd149be4f2cda4cf220f9d194391310e1f9418dea88ce032ea0993681172",
        source: "kafka",
        name: "topic",
        run: topic,
    },
];
