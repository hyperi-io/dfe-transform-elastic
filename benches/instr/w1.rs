// Project:   dfe-transform-elastic
// File:      benches/instr/w1.rs
// Purpose:   W1, a batch of Beats records holding Cisco IOS syslog events
// Language:  Rust
//
// License:   BUSL-1.1
// Copyright: (c) 2026 HYPERI PTY LIMITED

//! B Kafka records of one Beats event each, taken a stage further by each arm in the order the
//! service runs them. Each arm adds, and drains to:
//!
//! - `control_copy_batch_b100`: a copy of each record, which no transform change touches. A copied record.
//! - `parse_batch_b100`: each record parsed into its event. A parsed event.
//! - `transform_batch_b100`: each event's envelope detected and unwrapped, then the Cisco IOS pipeline run on it. A transformed event.
//! - `serialise_batch_b100`: each transformed event written as one payload. A serialised payload.

use bench_harness::Arm;

use crate::sinks::{self, ArmSpec, copy_step, parse_step, serialise_step, transform_step};

/// N: the batches each arm counts.
const N: usize = 1_000;

/// B: the records of a batch.
const B: usize = 100;

/// The events as sent, one a line of the fixture and one a record.
const EVENTS: &str = "w1/events.ndjson";

/// Each arm's name, path, step and digest. The digest is the bytes one step makes: the records for
/// the copy and the parse, the emitted events for the transform, and the payloads for the
/// serialise. A unit test holds each to the fixtures.
const ARMS: [ArmSpec; 4] = [
    ("control_copy_batch_b100", "control", copy_step, 21_325),
    ("parse_batch_b100", "json", parse_step, 21_325),
    (
        "transform_batch_b100",
        "json, beats, cisco_ios",
        transform_step,
        100,
    ),
    (
        "serialise_batch_b100",
        "json, beats, cisco_ios, serialised",
        serialise_step,
        82_364,
    ),
];

/// The workload's arms.
pub fn arms() -> Vec<Arm> {
    sinks::arms(&ARMS, EVENTS, N, B)
}

#[cfg(test)]
mod tests {
    /// A fixture change moves an arm's bytes, and the failure names the digest to commit.
    #[test]
    fn each_arms_digest_is_one_steps_bytes_from_the_fixtures() {
        use super::{ARMS, B, EVENTS};
        use crate::sinks::{payload_lengths, records, total};

        // The payloads the three fixture lines become, each checked by hand against the Cisco IOS
        // pipeline's rules: sequence, facility, severity, code, time and the ACL fields.
        const PAYLOADS: [usize; 3] = [623, 1037, 817];

        // A unit test has no config() to hand the counted process its fixtures.
        let corpus = concat!(env!("CARGO_MANIFEST_DIR"), "/benches/instr/fixtures");
        temp_env::with_var("BENCH_FIXTURES", Some(corpus), || {
            let read: u64 = records(EVENTS, B).iter().map(|r| r.len() as u64).sum();
            assert_eq!(
                payload_lengths(&records(EVENTS, 3)),
                PAYLOADS,
                "the transform's output moved"
            );
            let payloads: usize = (0..B).map(|at| PAYLOADS[at % PAYLOADS.len()]).sum();
            let expected = [read, read, B as u64, payloads as u64];
            for ((name, _, _, digest), bytes) in ARMS.into_iter().zip(expected) {
                let bytes = total(bytes, 1);
                assert_eq!(
                    bytes, digest,
                    "{name}: the fixtures make {bytes} bytes a step, so commit {bytes} in ARMS"
                );
            }
        });
    }
}
