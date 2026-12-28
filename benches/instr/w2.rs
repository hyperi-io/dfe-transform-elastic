// Project:   dfe-transform-elastic
// File:      benches/instr/w2.rs
// Purpose:   W2, the user agent processor on a batch of strings
// Language:  Rust
//
// License:   BUSL-1.1
// Copyright: (c) 2026 HYPERI PTY LIMITED

//! B User-Agent strings through the `user_agent` processor's parse. The arms don't nest:
//!
//! - `control_copy_uas_b100`: a copy of each string, which no parser change touches.
//! - `ua_hit_batch_b100`: the same four strings every batch, each read before the count starts.
//! - `ua_miss_batch_b100`: each string is read for the first time.

use std::hint::black_box;

use bench_harness::{Arm, BatchIteration, select_all};
use dfe_runtime::enrichment::user_agent::parse;

use crate::sinks::records;

/// B: the strings one batch reads.
const B: usize = 100;

/// The strings as sent, one a line.
const STRINGS: &str = "w2/user_agents.txt";

/// The batches of distinct strings the miss arm has, more than a run takes, so none repeats.
const MISS_BATCHES: usize = 310;

/// One step through an arm's strings, returning the bytes it made.
type Step = fn(&[String]) -> u64;

/// Each arm's name, path, step, N, batches of pool and digest. The digest is the bytes one step
/// makes: the strings and their LFs for the copy, and for a parse the name, version, operating
/// system and device text, which is 29, 32, 15 and 10 bytes for the four lines.
const ARMS: [(&str, &str, Step, usize, usize, u64); 3] = [
    (
        "control_copy_uas_b100",
        "control",
        copy_step,
        10_000,
        1,
        7_275,
    ),
    (
        "ua_hit_batch_b100",
        "seen string",
        parse_step,
        3_000,
        1,
        2_150,
    ),
    (
        "ua_miss_batch_b100",
        "unseen string",
        parse_step,
        300,
        MISS_BATCHES,
        2_150,
    ),
];

/// The workload's arms.
pub fn arms() -> Vec<Arm> {
    ARMS.iter()
        .enumerate()
        .map(|(at, &(name, path, step, n, batches, digest))| {
            let arm = Arm::batch(name, n, B, move || build(step, batches))
                .path(path)
                .expect(digest);
            if at == 0 { arm.control() } else { arm }
        })
        .collect()
}

/// The first `batches` x B strings, the fixture's lines in order and, past one batch, numbered.
fn pool(batches: usize) -> Vec<String> {
    records(STRINGS, batches * B)
        .into_iter()
        .enumerate()
        .map(|(at, line)| {
            let line = String::from_utf8_lossy(&line).into_owned();
            if batches == 1 {
                line
            } else {
                format!("{line} n/{at}")
            }
        })
        .collect()
}

/// Build the pool, then warm one step outside the count.
fn build(step: Step, batches: usize) -> BatchIteration {
    let pool = pool(batches);
    select_all(&pool);
    step(&pool[..B]);
    let mut next = 0;
    Box::new(move |_| {
        next = (next + 1) % batches;
        let from = next * B;
        (step(&pool[from..from + B]), B as u64)
    })
}

/// The copy the other arms are read against.
fn copy_step(strings: &[String]) -> u64 {
    strings
        .iter()
        .map(|ua| black_box(ua.clone()).len() as u64 + 1)
        .sum()
}

/// Each string parsed, summing the text of the answers.
fn parse_step(strings: &[String]) -> u64 {
    strings
        .iter()
        .map(|ua| {
            let read = black_box(parse(black_box(ua)));
            [
                &read.name,
                &read.version,
                &read.os_name,
                &read.os_version,
                &read.device,
            ]
            .into_iter()
            .flatten()
            .map(|text| text.len() as u64)
            .sum::<u64>()
        })
        .sum()
}

#[cfg(test)]
mod tests {
    /// A fixture change moves an arm's bytes, and the failure names the digest to commit.
    #[test]
    fn each_w2_arms_digest_is_one_steps_bytes_from_the_fixtures() {
        use std::collections::HashSet;

        use super::{ARMS, B, build, pool};

        /// The number a miss arm's first string ends in.
        fn first_number(batch: &[String]) -> u64 {
            let (_, number) = batch[0].rsplit_once(" n/").expect("a numbered string");
            number.parse().expect("a number")
        }

        let corpus = concat!(env!("CARGO_MANIFEST_DIR"), "/benches/instr/fixtures");
        temp_env::with_var("BENCH_FIXTURES", Some(corpus), || {
            for (name, _, step, _, batches, digest) in ARMS {
                let strings = pool(batches);
                for batch in strings.chunks(B).take(2) {
                    assert_eq!(step(batch), digest, "{name}");
                }
                if batches > 1 {
                    let distinct: HashSet<&String> = strings.iter().collect();
                    assert_eq!(distinct.len(), strings.len(), "{name} repeats a string");
                    let mut iteration = build(first_number, batches);
                    let read = [iteration(0).0, iteration(1).0];
                    assert_eq!(read, [B as u64, 2 * B as u64], "{name}");
                }
            }
        });
    }
}
