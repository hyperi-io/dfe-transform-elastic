// Project:   dfe-transform-elastic
// File:      tests/fuzz_seeds.rs
// Purpose:   Run every fuzz target body over its committed seeds on stable
// Language:  Rust
//
// License:   BUSL-1.1
// Copyright: (c) 2026 HYPERI PTY LIMITED

//! The libFuzzer targets need nightly. This runs the same bodies over every file in
//! `fuzz/corpus/<target>/`, so CI catches a seed or a crash regression that panics again.

// A test asserts by panicking, which the workspace lints ban in library code.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

#[path = "../fuzz/fuzz_targets/bodies.rs"]
mod bodies;
#[path = "../fuzz/fuzz_targets/record_body.rs"]
mod record_body;

use std::path::Path;

/// Which of the target's readers took the input.
type Body = fn(&[u8]) -> Vec<bool>;

const TARGETS: &[(&str, Body)] = &[
    ("record", record_body::record),
    ("grok_dissect", bodies::grok_dissect),
    ("csv", bodies::csv),
    ("date", bodies::date),
];

/// The names `fuzz/.gitignore` commits, ahead of the inputs a local fuzz run leaves beside them.
const COMMITTED: [&str; 6] = ["seed-", "crash-", "oom-", "timeout-", "leak-", "slow-unit-"];

/// No committed input panics a target, and every reader takes at least one.
#[test]
fn every_target_survives_its_seeds() {
    let corpus = Path::new(env!("CARGO_MANIFEST_DIR")).join("fuzz/corpus");
    for (name, body) in TARGETS {
        let dir = corpus.join(name);
        let mut read: Vec<bool> = Vec::new();
        for entry in std::fs::read_dir(&dir).expect("seed directory") {
            let entry = entry.expect("seed entry");
            let file = entry.file_name().into_string().expect("an ASCII name");
            if !COMMITTED.iter().any(|prefix| file.starts_with(prefix)) {
                continue;
            }
            let data = std::fs::read(entry.path()).expect("seed file");
            let took = body(&data);
            read.resize(took.len(), false);
            read.iter_mut()
                .zip(took)
                .for_each(|(read, took)| *read |= took);
        }
        let unread: Vec<_> = (0..read.len()).filter(|at| !read[*at]).collect();
        assert!(!read.is_empty(), "{name} has no seeds in {}", dir.display());
        assert!(unread.is_empty(), "{name}: no seed reaches {unread:?}");
    }
}
