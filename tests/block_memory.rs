// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! The largest block one receive takes, `source.batch_size` records that come to
//! `source.max_batch_bytes`, through the whole service loop, with its memory
//! held to the deployment contract.
//!
//! This test is its own process, so the high-water mark is that block's alone.

#![cfg(any(feature = "kafka", feature = "grpc"))]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::future::Future;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::Duration;

use dfe_transform_elastic::config::Config;
use dfe_transform_elastic::metrics::TransformMetrics;
use dfe_transform_elastic::service::{engine_config, run_loop, with_dead_letters};
use scalo::transport::memory::MemoryTransport;
use scalo::transport::{
    AnyReceiver, DeliveryGuarantee, MemoryConfig, Record, SendResult, TransportBase,
    TransportError, TransportResult, TransportSender,
};
use scalo::worker::BatchEngine;
use tokio_util::sync::CancellationToken;

/// Sent after the block, so its arrival says every event before it went.
const MARKER: &[u8] = br#"{"message":"{\"uuid\":\"block-marker\"}"}"#;

/// Inside nextest's 5 minute kill, so a stall fails with a count.
const MARKER_DEADLINE: Duration = Duration::from_secs(240);

/// A sink that counts what it is given and keeps none of it, so the peak is
/// the service's and not the sink's.
#[derive(Default)]
struct Counting {
    records: AtomicUsize,
    bytes: AtomicUsize,
    marker: AtomicBool,
}

impl TransportBase for Counting {
    fn close(&self) -> impl Future<Output = TransportResult<()>> + Send {
        std::future::ready(Ok(()))
    }
    fn is_healthy(&self) -> bool {
        true
    }
    fn name(&self) -> &'static str {
        "counting"
    }
    fn delivery_guarantee(&self) -> DeliveryGuarantee {
        DeliveryGuarantee::Acknowledged
    }
}

impl TransportSender for Counting {
    fn send(
        &self,
        _destination: &str,
        _payload: bytes::Bytes,
    ) -> impl Future<Output = SendResult> + Send {
        std::future::ready(SendResult::Fatal(TransportError::Internal(
            "the loop sends blocks".into(),
        )))
    }

    fn send_batch(&self, records: &[Record]) -> impl Future<Output = SendResult> + Send {
        self.records.fetch_add(records.len(), Ordering::Relaxed);
        let bytes: usize = records.iter().map(|r| r.payload.len()).sum();
        self.bytes.fetch_add(bytes, Ordering::Relaxed);
        let finder = memchr::memmem::Finder::new(b"block-marker");
        if records.iter().any(|r| finder.find(&r.payload).is_some()) {
            self.marker.store(true, Ordering::Release);
        }
        std::future::ready(SendResult::Ok)
    }
}

/// One okta record of `bytes` bytes.
fn record_of(bytes: usize) -> Vec<u8> {
    let around = |text: &str| format!(r#"{{"message":"{{\"displayMessage\":\"{text}\"}}"}}"#);
    around(&"x".repeat(bytes - around("").len())).into_bytes()
}

#[tokio::test]
async fn the_largest_block_stays_inside_the_pod_limit() {
    let config: Config = serde_json::from_value(serde_json::json!({
        "source": { "name": "filebeat.okta.default", "topics": ["in"], "envelope": "beats" },
        "sink": { "topic": "out" },
    }))
    .expect("a valid config");

    let records = config.source.batch_size;
    let record = record_of(config.source.max_batch_bytes / records);
    let source = MemoryTransport::new(&MemoryConfig {
        recv_timeout_ms: 50,
        buffer_size: records + 1,
        ..MemoryConfig::default()
    })
    .unwrap();
    for _ in 0..records {
        source.inject(Some("in"), record.clone()).await.unwrap();
    }
    source.inject(Some("in"), MARKER.to_vec()).await.unwrap();
    let consumer = AnyReceiver::Memory(source);

    let engine = with_dead_letters(BatchEngine::new(engine_config(&config)));
    let sink = Counting::default();
    let shutdown = CancellationToken::new();
    let manager = scalo::metrics::MetricsManager::new("transform_elastic_block_test");
    let metrics = TransformMetrics::register(&manager, "0.0.0-test", "test");

    let run = run_loop(
        &config, &engine, &consumer, &sink, &shutdown, &metrics, None,
    );
    tokio::pin!(run);
    let delivered = tokio::time::timeout(MARKER_DEADLINE, async {
        while !sink.marker.load(Ordering::Acquire) {
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    });
    tokio::select! {
        result = &mut run => panic!("the loop stopped: {result:?}"),
        arrived = delivered => arrived.unwrap_or_else(|_| {
            panic!(
                "the marker did not reach the sink within {MARKER_DEADLINE:?}: {} of {} records sent",
                sink.records.load(Ordering::Relaxed),
                records + 1,
            )
        }),
    }
    shutdown.cancel();
    run.await.expect("the loop stops cleanly on shutdown");

    let sent = sink.records.load(Ordering::Relaxed);
    let bytes = sink.bytes.load(Ordering::Relaxed);
    eprintln!("{records} records in one block, {sent} records of {bytes} bytes sent");
    assert_eq!(sent, records + 1, "every record and the marker went");

    // Fails over the contract's memory limit, warns over its request.
    scalo::deployment::test_support::assert_peak_memory(
        "the_largest_block_stays_inside_the_pod_limit",
        &dfe_transform_elastic::deployment::contract().resources,
    );
}
