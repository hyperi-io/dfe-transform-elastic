// Project:   dfe-transform-elastic
// File:      benches/instr/sinks.rs
// Purpose:   The source's transform, the batch state and the steps every workload's arms share
// Language:  Rust
//
// License:   BUSL-1.1
// Copyright: (c) 2026 HYPERI PTY LIMITED

//! Kafka records as the service takes them, one Beats event each: read, unwrapped and transformed
//! by the source's pipeline, then serialised one payload an event. The consume, the produce and
//! the dead-letter paths are outside every arm.
//!
//! Each step returns the bytes and the records it made, so teardown's sum is N times the bytes of
//! one step. The parse arm returns the records' length and the transform arm the events it
//! emitted, so the two judge the work done rather than a re-serialised copy. Setup checks the
//! warm-up step's events against what each fixture line must become.

#![allow(
    clippy::panic,
    reason = "a bench panics to fail a run, and every panic names what failed"
)]

use bench_harness::{Arm, BatchIteration, select_all};
use bytes::Bytes;
use dfe_runtime::Event;
use dfe_runtime::transform::Transform;
use dfe_transform_elastic::conf::SourceConf;
use dfe_transform_elastic::envelope::{EnvelopeSetting, Resolver};
use dfe_transform_elastic::pipeline::{read_record, serialise_events, transform_batch_resolved};
use dfe_transform_elastic::registry;

/// The source the arms run, as the config names it.
pub const SOURCE: &str = "filebeat.cisco_ios.default";

/// The per-message byte budget, `sink.max_message_bytes` at its default.
const MAX_MESSAGE_BYTES: usize = 1_048_576;

/// One step through an arm's work, returning the bytes and the records it made.
pub type Step = fn(&mut Batch) -> (u64, u64);

/// One arm: its name, path label, step and committed digest.
pub type ArmSpec = (&'static str, &'static str, Step, u64);

/// The arms of one workload, the control first.
pub fn arms(table: &'static [ArmSpec], fixture: &'static str, n: usize, b: usize) -> Vec<Arm> {
    table
        .iter()
        .enumerate()
        .map(|(at, &(name, path, step, digest))| {
            let arm = Arm::batch(name, n, b, move || build(fixture, step, b))
                .path(path)
                .expect(digest);
            if at == 0 { arm.control() } else { arm }
        })
        .collect()
}

/// Read the fixtures, build the source's parts, then warm one step outside the count.
fn build(fixture: &str, step: Step, b: usize) -> BatchIteration {
    let lines = records(fixture, b);
    select_all(&lines);
    let mut batch = Batch::new(&lines);
    step(&mut batch);
    Box::new(move |_| step(&mut batch))
}

/// `count` lines of the fixture at `relative`, cycled in order, each without its LF.
pub fn records(relative: &str, count: usize) -> Vec<Vec<u8>> {
    let bytes = bench_harness::fixture(relative);
    let lines: Vec<&[u8]> = bytes
        .split(|&byte| byte == b'\n')
        .filter(|line| !line.is_empty())
        .collect();
    lines
        .iter()
        .cycle()
        .take(count)
        .map(|line| line.to_vec())
        .collect()
}

/// The sum teardown expects of `n` steps that each make `bytes`.
#[allow(
    dead_code,
    reason = "the unit tests call it, and cargo bench compiles them out"
)]
pub fn total(bytes: u64, n: usize) -> u64 {
    bytes * n as u64
}

/// A batch's records and the source's parts, built outside the count.
pub struct Batch {
    records: Vec<Bytes>,
    transform: &'static (dyn Transform + Sync),
    resolver: Resolver,
    conf: SourceConf,
    out: Vec<Bytes>,
}

impl Batch {
    /// A record of each of `lines`, and the transform and envelope resolver of [`SOURCE`].
    ///
    /// # Panics
    ///
    /// When the source isn't registered.
    pub fn new(lines: &[Vec<u8>]) -> Self {
        let (Some(transform), Some(framing), Some(dataset)) = (
            registry::lookup(SOURCE),
            registry::framing(SOURCE),
            registry::dataset(SOURCE),
        ) else {
            panic!("{SOURCE} is not registered");
        };
        Self {
            records: lines.iter().cloned().map(Bytes::from).collect(),
            transform,
            resolver: Resolver::new(EnvelopeSetting::Auto, framing, dataset),
            conf: SourceConf::default(),
            out: Vec::with_capacity(lines.len()),
        }
    }
}

impl Batch {
    /// Each record as the event it holds.
    fn events(&self) -> Vec<Event> {
        let read = |record: &Bytes| read_record(record)?.event.ok();
        self.records.iter().filter_map(read).collect()
    }
}

/// The copy each arm opens with, which no transform change touches.
pub fn copy_step(batch: &mut Batch) -> (u64, u64) {
    batch.out.clear();
    for record in &batch.records {
        batch.out.push(Bytes::copy_from_slice(record));
    }
    let bytes = batch.out.iter().map(|record| record.len() as u64).sum();
    (bytes, batch.out.len() as u64)
}

/// The records parsed into events.
pub fn parse_step(batch: &mut Batch) -> (u64, u64) {
    let events = std::hint::black_box(batch.events());
    let bytes = batch.records.iter().map(|record| record.len() as u64).sum();
    (bytes, events.len() as u64)
}

/// The events unwrapped and transformed, `emitted` of them.
pub fn transform_step(batch: &mut Batch) -> (u64, u64) {
    let events = batch.events();
    let (out, outcome, _): (Vec<Event>, _, _) =
        transform_batch_resolved(batch.transform, &batch.resolver, &batch.conf, events);
    std::hint::black_box(out);
    (outcome.emitted as u64, outcome.emitted as u64)
}

/// The transformed events serialised, one payload each.
pub fn serialise_step(batch: &mut Batch) -> (u64, u64) {
    let events = batch.events();
    let (out, _, _) =
        transform_batch_resolved(batch.transform, &batch.resolver, &batch.conf, events);
    let (payloads, _) = serialise_events(&out, MAX_MESSAGE_BYTES);
    let bytes = payloads.iter().map(|p| p.len() as u64).sum();
    (bytes, payloads.len() as u64)
}

/// The length of each payload the source makes of `lines`, in order.
#[allow(
    dead_code,
    reason = "the unit test calls it, and cargo bench compiles it out"
)]
pub fn payload_lengths(lines: &[Vec<u8>]) -> Vec<usize> {
    let batch = Batch::new(lines);
    let events = batch.events();
    let (out, _, _) =
        transform_batch_resolved(batch.transform, &batch.resolver, &batch.conf, events);
    let (payloads, _) = serialise_events(&out, MAX_MESSAGE_BYTES);
    payloads.iter().map(Vec::len).collect()
}
