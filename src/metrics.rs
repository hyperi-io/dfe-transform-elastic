// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! The metric catalogue this service emits.
//!
//! Two layers, both from scalo:
//!
//! - [`ServiceMetrics`] -- the platform-wide data-plane metrics every DFE
//!   component reports, so a dashboard can sum across components.
//! - [`AppMetrics`] plus the handful below, for the questions only this service
//!   can answer.
//!
//! Names are registered and served BARE: scalo prepends `metrics.namespace` only
//! when a deployment sets one, so services are told apart by scrape labels.
//!
//! Every metric here is emitted by [`crate::service`].
//! `ServiceApp::register_metrics` builds the same set without starting the
//! service, so `metrics-manifest` describes what actually runs.

use metrics::{Counter, Histogram};
use scalo::metrics::groups::AppMetrics;
use scalo::metrics::{MetricsManager, ServiceMetrics};

/// Every metric the transform service reports.
pub struct TransformMetrics {
    /// Platform data-plane metrics shared with the rest of DFE.
    pub dfe: ServiceMetrics,

    /// Mandatory app-level group: build info, record counts, memory gauges.
    pub app: AppMetrics,

    /// Events the transform emitted.
    pub events_transformed: Counter,

    /// Events the transform deliberately dropped, per its source pipeline.
    pub events_dropped: Counter,

    /// Events whose transform returned an error. Counted, not fatal.
    pub events_errored: Counter,

    /// Events whose input did not parse: the transform wrote only envelope
    /// fields, so `event.original` went back into `message`. A rising rate is a
    /// source whose lines no longer parse, with no error to show it.
    pub events_unparsed_original_restored: Counter,

    /// Records refused as not JSON, or too large to read, and dead-lettered.
    pub parse_errors: Counter,

    /// Payloads that were not valid UTF-8 and were decoded with U+FFFD
    /// replacements. A non-zero rate means an upstream encoding problem.
    pub lossy_payloads: Counter,

    /// Pipeline scripts the runtime has an equivalent for, and ran.
    pub painless_handled: Counter,

    /// Pipeline scripts skipped because the runtime has no equivalent. The event is
    /// still emitted, so a high rate is silent data loss rather than an error.
    pub painless_unhandled: Counter,

    /// `GeoIP` lookups answered from the cache.
    pub geoip_cache_hits: Counter,

    /// `GeoIP` lookups that reached a database.
    pub geoip_cache_misses: Counter,

    /// Addresses currently held in the `GeoIP` cache.
    pub geoip_cache_size: metrics::Gauge,

    /// Sends the sink refused in a way no retry can fix, stopping the loop with
    /// the block unreleased so the restarted service reads it again.
    pub send_failures: Counter,

    /// Sends the sink refused for now: a full producer queue, or a broker or
    /// listener it cannot reach. Retried until it takes them, not lost. A
    /// steady rate means the sink, not the transform, is the constraint.
    pub send_backpressure: Counter,

    /// Sends the sink transport dead-lettered. Their records go to the DLQ
    /// `dlq` configures and are not counted delivered. The pipeline screens
    /// out what the producer would refuse, so a value here is a broker or
    /// topic ceiling below `sink.max_message_bytes`.
    pub send_filtered_dlq: Counter,

    /// Events too large for one Kafka record even on their own. Dead-lettered:
    /// no broker would ever accept one, and retrying blocks the partition.
    pub events_oversize: Counter,

    /// Batches whose events did not look like the envelope the config pinned.
    /// The pinned value still wins, so a steady rate means the pin is wrong.
    pub envelope_contradicted: Counter,

    /// Records from hyperi-agent or edge-integration-macos emitted as they
    /// arrived, by why no transform ran. Registered here for the manifest and
    /// incremented per reason by the loop.
    pub endpoint_unread: Counter,

    /// Endpoint records emitted with no host name. Registered here for the manifest and
    /// incremented per source by the loop.
    pub endpoint_host_missing: Counter,

    /// Values lost where a Windows event names two alike. Registered here for
    /// the manifest and incremented by the XML reader.
    pub event_data_repeats: Counter,

    /// Windows events sent as values with no names. Registered here for the
    /// manifest and incremented by the reader of Fluent Bit's fields.
    pub event_data_unnamed: Counter,

    /// Fields `NXLog` sent that can't be read for certain. Registered here for
    /// the manifest and incremented by the reader of its fields.
    pub event_fields_unread: Counter,

    /// Agentless events a marker claimed, by the catalogue label they were
    /// stamped with. Registered here for the manifest and incremented per
    /// source by `agentless`.
    pub events_detected: Counter,

    /// Agentless events no marker claimed, whatever `detect.unmatched` then did
    /// with them. A steady rate means a device type the table does not know.
    pub events_unmatched: Counter,

    /// Unmatched events that ran `detect.fallback`'s transform.
    pub events_fallback: Counter,

    /// Events per received batch. Shows whether `batch_size` is being reached.
    pub batch_events: Histogram,

    /// Elapsed seconds to transform one batch.
    pub batch_duration: Histogram,
}

impl TransformMetrics {
    /// Register the whole catalogue against `manager`.
    ///
    /// `version` and `commit` become labels on the `info` gauge.
    #[must_use]
    pub fn register(manager: &MetricsManager, version: &str, commit: &str) -> Self {
        Self {
            dfe: ServiceMetrics::register(manager),
            app: AppMetrics::new(manager, version, commit),
            events_transformed: manager.counter(
                "events_transformed_total",
                "Events emitted by the transform",
            ),
            events_dropped: manager.counter(
                "events_dropped_total",
                "Events the transform dropped by design",
            ),
            events_errored: manager.counter(
                "events_errored_total",
                "Events whose transform returned an error",
            ),
            events_unparsed_original_restored: manager.counter(
                "events_unparsed_original_restored_total",
                "Events whose line the pipeline did not read, so it went back into message",
            ),
            parse_errors: manager.counter(
                "parse_errors_total",
                "Records refused as not JSON, or too large to read, and dead-lettered",
            ),
            lossy_payloads: manager.counter(
                "lossy_payloads_total",
                "Payloads decoded with U+FFFD replacements for invalid UTF-8",
            ),
            painless_handled: manager.counter(
                "painless_handled_total",
                "Painless scripts the runtime recognised and ran",
            ),
            painless_unhandled: manager.counter(
                "painless_unhandled_total",
                "Painless scripts skipped because nothing recognised them",
            ),
            geoip_cache_hits: manager.counter(
                "geoip_cache_hits_total",
                "GeoIP lookups answered from the cache",
            ),
            geoip_cache_misses: manager.counter(
                "geoip_cache_misses_total",
                "GeoIP lookups that reached a database",
            ),
            geoip_cache_size: manager.gauge(
                "geoip_cache_entries",
                "Addresses currently held in the GeoIP cache",
            ),
            send_failures: manager.counter(
                "send_failures_total",
                "Sends the sink refused permanently, stopping the loop with the block unreleased",
            ),
            send_backpressure: manager.counter(
                "send_backpressure_total",
                "Sends the sink refused for now, retried until it takes them",
            ),
            send_filtered_dlq: manager.counter(
                "send_filtered_dlq_total",
                "Sends the sink transport dead-lettered, dropped with no DLQ to hold them",
            ),
            events_oversize: manager.counter(
                "events_oversize_total",
                "Events too large for one Kafka record, dead-lettered",
            ),
            envelope_contradicted: manager.counter(
                "envelope_contradicted_total",
                "Batches whose events did not look like the pinned envelope",
            ),
            endpoint_unread: manager.counter_with_labels(
                "endpoint_unread_total",
                "hyperi-agent and edge-integration-macos records emitted untransformed, by reason",
                &["reason"],
                "custom",
            ),
            endpoint_host_missing: manager.counter_with_labels(
                "endpoint_host_missing_total",
                "Windows, Linux and macOS records emitted with no host.name, by catalogue source",
                &["source"],
                "custom",
            ),
            event_data_repeats: manager.counter(
                "event_data_repeats_total",
                "Values dropped from a Windows event's XML because an earlier one has their name",
            ),
            event_data_unnamed: manager.counter(
                "event_data_unnamed_total",
                "Windows events whose values Fluent Bit sent with no names",
            ),
            event_fields_unread: manager.counter(
                "event_fields_unread_total",
                "Fields of a Windows event left where NXLog put them, by field and not by event",
            ),
            events_detected: manager.counter_with_labels(
                "events_detected_total",
                "Agentless events a marker claimed, by catalogue source",
                &["source"],
                "custom",
            ),
            events_unmatched: manager.counter(
                "events_unmatched_total",
                "Agentless events no marker claimed",
            ),
            events_fallback: manager.counter(
                "events_fallback_total",
                "Unmatched events that ran the fallback transform",
            ),
            batch_events: manager.histogram("batch_events", "Events per received batch"),
            batch_duration: manager
                .histogram("batch_duration_seconds", "Seconds to transform one batch"),
        }
    }

    /// The commit hash this binary was built from, or `unknown`.
    ///
    /// CI sets `GIT_COMMIT`; a local `cargo build` does not.
    #[must_use]
    pub fn commit() -> &'static str {
        option_env!("GIT_COMMIT").unwrap_or("unknown")
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    /// The registry stores each descriptor namespaced, so the assertions match
    /// on the bare suffix rather than the whole name.
    fn manifest_names(manager: &MetricsManager) -> Vec<String> {
        manager
            .registry()
            .manifest()
            .metrics
            .into_iter()
            .map(|m| m.name)
            .collect()
    }

    /// An empty catalogue is the exact failure `register_metrics` exists to
    /// prevent, and both layers have to be in it.
    #[test]
    fn registration_populates_the_manifest() {
        let manager = MetricsManager::new("dfe-transform-elastic");
        let _m = TransformMetrics::register(&manager, "0.1.0", "abc1234");
        let names = manifest_names(&manager);

        for expected in [
            "_events_transformed_total",
            "_events_dropped_total",
            "_events_errored_total",
            "_events_unparsed_original_restored_total",
            "_parse_errors_total",
            "_lossy_payloads_total",
            "_painless_handled_total",
            "_painless_unhandled_total",
            "_geoip_cache_hits_total",
            "_geoip_cache_misses_total",
            "_geoip_cache_entries",
            "_send_failures_total",
            "_send_backpressure_total",
            "_send_filtered_dlq_total",
            "_events_oversize_total",
            "_events_detected_total",
            "_events_unmatched_total",
            "_events_fallback_total",
            "_batch_events",
            "_batch_duration_seconds",
            // AppMetrics layer.
            "_info",
            "_records_received_total",
        ] {
            assert!(
                names.iter().any(|n| n.ends_with(expected)),
                "{expected} missing from the manifest"
            );
        }
    }

    /// The manager the service registers into: no namespace, as the running
    /// service has unless a deployment sets `metrics.namespace`.
    fn served_manager() -> MetricsManager {
        MetricsManager::with_config(scalo::metrics::MetricsConfig::offline(""))
    }

    /// A metric registered twice appears twice in the manifest and doubles in
    /// any dashboard that sums the catalogue; scalo's registry lists each name
    /// once (scalo-rs#125), so any duplicate here is ours.
    #[test]
    fn no_metric_is_registered_twice() {
        let manager = served_manager();
        let _m = TransformMetrics::register(&manager, "0.1.0", "abc1234");

        let mut counts: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
        for name in manifest_names(&manager) {
            *counts.entry(name).or_default() += 1;
        }

        let mut duplicates: Vec<&str> = counts
            .iter()
            .filter(|(_, n)| **n > 1)
            .map(|(name, _)| name.as_str())
            .collect();
        duplicates.sort_unstable();

        assert!(duplicates.is_empty(), "registered twice: {duplicates:?}");
    }

    #[test]
    fn commit_is_never_empty() {
        assert_ne!(TransformMetrics::commit(), "");
    }

    /// The runtime sets `metrics-manifest` lists beside this service's own
    /// that `TransformMetrics` does not register: the worker pool's and the
    /// batch engine's, which scalo's `worker-batch` feature compiles in.
    fn register_runtime_worker_sets(manager: &MetricsManager) {
        scalo::worker::engine::metrics::describe(manager);
        scalo::worker::AdaptiveWorkerPool::new(scalo::worker::WorkerPoolConfig {
            min_threads: 1,
            max_threads: 1,
            ..scalo::worker::WorkerPoolConfig::default()
        })
        .register_metrics(manager);
    }

    /// The committed `docs/metrics-manifest.json` is what an operator builds a
    /// dashboard from, and it went stale the moment three metrics were added
    /// without regenerating it. Compared by NAME SET rather than byte-for-byte,
    /// because the file also carries the version and commit of the build.
    ///
    /// Refresh with `dfe-transform-elastic metrics-manifest > docs/metrics-manifest.json`.
    #[test]
    fn the_committed_metrics_manifest_lists_what_is_registered() {
        let path =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/metrics-manifest.json");
        let committed: serde_json::Value = serde_json::from_str(
            &std::fs::read_to_string(&path).expect("metrics-manifest.json is committed"),
        )
        .expect("metrics-manifest.json is JSON");

        let mut on_disk: Vec<String> = committed["metrics"]
            .as_array()
            .expect("manifest has a metrics array")
            .iter()
            .filter_map(|m| m["name"].as_str().map(String::from))
            .collect();
        on_disk.sort_unstable();
        on_disk.dedup();

        let manager = served_manager();
        let _m = TransformMetrics::register(&manager, "0.1.0", "abc1234");
        register_runtime_worker_sets(&manager);
        let mut registered = manifest_names(&manager);
        registered.sort_unstable();
        registered.dedup();

        assert_eq!(
            on_disk, registered,
            "docs/metrics-manifest.json is stale -- regenerate it"
        );
    }
}
