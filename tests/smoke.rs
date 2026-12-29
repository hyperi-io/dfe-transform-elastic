// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! Startup smoke test: does the service come up with the config it ships?
//!
//! Everything `run` does before it touches a broker, in order -- load the
//! mounted config, validate it, resolve the transform for the configured
//! source, register the metrics, build the envelope resolver, and put a batch
//! through to the bytes a producer would send. A regression in any of those is
//! a pod that starts and dies, which is what a deploy finds out and a test
//! should have.
//!
//! The Kafka transports themselves are not built here; the broker round trip in
//! `tests/broker.rs` covers those.

// A test asserts by panicking; the workspace lints ban that in library code.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use dfe_runtime::Event;
use dfe_transform_elastic::conf::SourceConf;
use dfe_transform_elastic::config::{Config, ENV_PREFIX};
use dfe_transform_elastic::envelope::Resolver;
use dfe_transform_elastic::metrics::TransformMetrics;
use dfe_transform_elastic::pipeline::{read_record, serialise_events, transform_batch_resolved};
use dfe_transform_elastic::registry;
use serde_json::json;

/// The file the chart mounts and the image points `--config` at.
fn shipped_config() -> Config {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/config.example.yaml");
    scalo::config::load_typed(Some(path), ENV_PREFIX).expect("the shipped config loads")
}

/// One event for the shipped source, Beats-wrapped: the raw vendor payload as a
/// string in `message`, which is how Beats delivers it.
fn shipped_source_event() -> Vec<u8> {
    let raw = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/unencumbered/okta/panther-okta-systemlog.ndjson"
    ))
    .expect("the okta sample is committed");
    let line = raw
        .lines()
        .find(|l| !l.trim().is_empty())
        .expect("the okta fixture has a line");

    let beat = serde_json::json!({ "message": line });
    serde_json::to_vec(&beat).expect("the event serialises")
}

/// The whole startup path, up to the first `recv`.
#[test]
fn the_service_starts_on_the_shipped_config() {
    let config = shipped_config();
    config.validate().expect("the shipped config validates");
    assert_eq!(
        config.source.name, "filebeat.okta.default",
        "the fixture below is for this source"
    );

    let source = &config.source.name;
    let transform = registry::lookup(source).expect("the configured source has a transform");
    let framing = registry::framing(source).expect("the configured source has a framing");
    let dataset = registry::dataset(source).expect("the configured source has a dataset");

    let manager = scalo::metrics::MetricsManager::new("transform_elastic_smoke");
    let _metrics = TransformMetrics::register(&manager, "0.0.0-smoke", "smoke");

    let resolver = Resolver::new(config.source.envelope, framing, dataset);

    let read = read_record(&shipped_source_event()).expect("a record");
    let event = read.event.expect("the seeded record must parse");

    let (out, outcome, _) =
        transform_batch_resolved(transform, &resolver, &SourceConf::default(), vec![event]);
    assert_eq!(outcome.errored, 0, "the transform raised on a clean event");
    assert_eq!(outcome.emitted, 1);

    // `ecs.version` is stamped on the transform's first line, and the `okta.*`
    // namespace only exists once `message` has been unpacked -- together they
    // say the transform ran rather than merely being called.
    let event = out.first().expect("one event out");
    assert_eq!(event.get_str("ecs.version"), Some("8.11.0"));
    assert!(event.has("okta.event_type"), "the payload was not unpacked");

    let (payloads, serialised) = serialise_events(&out, config.sink.max_message_bytes);
    assert_eq!(serialised.serialised, 1);
    assert_eq!(serialised.oversize, 0);
    assert_eq!(payloads.len(), 1, "one message per event");
}

/// `GeoIP` is resolved lazily on the first lookup, and a deployment with no
/// database must degrade to empty fields rather than failing to start.
#[test]
fn a_geoip_lookup_without_a_database_is_empty_rather_than_fatal() {
    // Forces the readers open, which is what the service reports at startup.
    // Either answer is a pass; a panic is not.
    let _ = dfe_runtime::enrichment::geoip_global::enabled();

    // A private address has no data in any database, so this is the one lookup
    // whose answer does not depend on which MMDB happens to be on the box.
    let fields = dfe_runtime::enrichment::geoip_global::geoip_lookup("geoip_city", "10.0.0.1");
    assert!(
        fields.is_empty(),
        "a private address must enrich to nothing"
    );
}

/// A one-core limit still leaves a worker free beside a blocked one.
#[cfg(feature = "kafka")]
#[test]
fn the_runtime_has_at_least_two_workers() {
    use std::io::{BufRead, BufReader, Read};
    use std::process::{Command, Stdio};
    use std::time::Duration;

    let mut child = Command::new(env!("CARGO_BIN_EXE_dfe-transform-elastic"))
        .args(["--log-format", "json", "--log-level", "info"])
        .args(["--metrics-addr", "127.0.0.1:0", "--config"])
        .arg(concat!(env!("CARGO_MANIFEST_DIR"), "/config.example.yaml"))
        .arg("run")
        .env("TOKIO_WORKER_THREADS", "1")
        .env("DFE_TRANSFORM_ELASTIC_VERSION_CHECK__ENABLED", "false")
        .env("DFE_TRANSFORM_ELASTIC_GEOIP__ENABLED", "false")
        .env("DFE_TRANSFORM_ELASTIC_DLQ__ENABLED", "false")
        .env_remove("RUST_LOG")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("the built binary runs");

    let (lines, received) = std::sync::mpsc::channel();
    let streams: [Box<dyn Read + Send>; 2] = [
        Box::new(child.stdout.take().expect("stdout is piped")),
        Box::new(child.stderr.take().expect("stderr is piped")),
    ];
    for stream in streams {
        let lines = lines.clone();
        std::thread::spawn(move || {
            for line in BufReader::new(stream).lines().map_while(Result::ok) {
                if lines.send(line).is_err() {
                    break;
                }
            }
        });
    }
    drop(lines);

    let mut log = Vec::new();
    while let Ok(line) = received.recv_timeout(Duration::from_secs(30)) {
        let starting = line.contains("transform service starting");
        log.push(line);
        if starting {
            break;
        }
    }
    let _ = child.kill();
    let _ = child.wait();

    let start = log
        .iter()
        .find(|l| l.contains("transform service starting"))
        .unwrap_or_else(|| panic!("no start line: {log:#?}"));
    assert!(start.contains("\"workers\":2"), "{start}");
}

/// The account and host of a MySQL `CREATE USER` can each be quoted their own way.
#[test]
fn a_mysql_account_is_read_whichever_way_each_half_is_quoted() {
    let transform =
        registry::lookup("filebeat.mysql_enterprise_audit.default").expect("registered");
    for account in [
        "'app'@'db.example.com'",
        "`app`@\"db.example.com\"",
        "app@'db.example.com'",
        "'app'@db.example.com",
    ] {
        let line = json!({
            "timestamp": "2026-12-01 03:04:05",
            "class": "general",
            "general_data": {
                "sql_command": "create_user",
                "query": format!("CREATE USER IF NOT EXISTS {account} IDENTIFIED BY <secret>"),
            },
        });
        let mut event = Event::new(json!({ "message": line.to_string() }));
        transform
            .transform(&mut event)
            .expect("the line transforms");

        assert_eq!(event.get_str("user.target.name"), Some("app"), "{account}");
        assert_eq!(
            event.get_str("user.target.domain"),
            Some("db.example.com"),
            "{account}"
        );
        assert!(!event.has("__quote") && !event.has("__quote2"), "{account}");
    }
}
