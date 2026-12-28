// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `apache_spark`'s application name and executor id, off the metric's bean name.

use serde_json::Value;

use dfe_core::Event;

use super::Entry;

/// The bean's `name` property, off `metrics:name=<name>,type=gauges`.
fn bean_name(event: &Event) -> Option<&str> {
    let (_, name) = event.get_str("apache_spark.mbean")?.split_once("name=")?;
    name.split(',').next()
}

/// The application an `application.<name>.<metric>` bean belongs to. The name
/// holds dots of its own.
fn application_name(event: &mut Event, _params: &Value) {
    let name = bean_name(event)
        .and_then(|name| name.strip_prefix("application."))
        .and_then(|name| name.rsplit_once('.'))
        .map(|(name, _)| name.to_owned())
        .filter(|name| !name.is_empty());
    if let Some(name) = name {
        let _ = event.set("apache_spark.application.name", name);
    }
}

/// The application of an `<application>.<executor>.<metric>` bean, and the
/// executor's id unless it is the driver.
fn name_application(event: &mut Event, id: &str, application_name: &str) {
    let Some((application, rest)) = bean_name(event).and_then(|name| name.split_once('.')) else {
        return;
    };
    let executor = rest.split('.').next().unwrap_or(rest);
    let application = application.to_owned();
    if executor == "driver" {
        let _ = event.set("apache_spark.driver.application_name", application);
        return;
    }
    let executor = executor.to_owned();
    let _ = event.set(id, executor);
    let _ = event.set(application_name, application);
}

/// A driver metric's application.
fn driver_application(event: &mut Event, _params: &Value) {
    name_application(
        event,
        "apache_spark.executors.id",
        "apache_spark.executors.application_name",
    );
}

/// An executor metric's application.
fn executor_application(event: &mut Event, _params: &Value) {
    name_application(
        event,
        "apache_spark.executor.id",
        "apache_spark.executor.application_name",
    );
}

/// The script equivalents this module registers.
pub const ENTRIES: &[Entry] = &[
    Entry {
        hash: "a1b2320fc4fdb80a3c0e4a7a65484ef1a9640674878ec70a57621d25e049e88e",
        source: "apache_spark",
        name: "application_name",
        run: application_name,
    },
    Entry {
        hash: "9f74444dee2ff7ade1c070a634b87599fca5bd819127e6561a4b572dcbd53a7d",
        source: "apache_spark",
        name: "driver_application",
        run: driver_application,
    },
    Entry {
        hash: "0353ec0c4cbde4612b17e253471a2c3ccf4b7b4ad203c6d6355aa6b1c1dd893a",
        source: "apache_spark",
        name: "executor_application",
        run: executor_application,
    },
];
