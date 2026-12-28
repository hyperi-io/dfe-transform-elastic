// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! Integration tests -- single binary, submodule per source.
//!
//! All integration tests compile as ONE binary (one link cycle).
//! This gives ~3x compile-time reduction vs separate test files.
//!
//! Adding a new source? Add `mod source_name;` in the integration/ directory
//! and declare it here.
//!
//! **A broker test does not belong in this crate.** This one holds transforms,
//! and a transform is exercised here and in `smoke.rs` without a broker. The
//! round-trip and deployment checks live in the service crate, which owns the
//! service loop and the contract:
//!
//! - `tests/broker.rs` -- events in one topic, transformed events out another,
//!   against a real broker.
//! - `src/deployment.rs` -- contract tests, plus drift checks on the committed
//!   Dockerfile and artefacts.
//!
//! That signpost had its own test binary (`e2e.rs` plus an `e2e/deployment.rs`
//! holding nothing but this note), which linked against a crate that compiles
//! as one ~11.6 GB rustc and ran zero tests. A comment does not need a link
//! cycle.
//!
//! These read the synthetic samples under `tests/fixtures/synthetic/`. The
//! floor over the unencumbered samples is `tests/unencumbered.rs`.

mod common;

/// One floor over a sample, `$fixture` in `$dir` under `tests/fixtures/synthetic/`.
macro_rules! floor {
    ($name:ident, $transform:expr, $dir:literal, $fixture:literal, $max_errors:expr) => {
        #[test]
        fn $name() {
            let dir = dfe_runtime::testutil::fixtures()
                .join("synthetic")
                .join($dir);
            crate::common::run_floor(&$transform, &dir, $fixture, $max_errors);
        }
    };
}

#[path = "integration/azure.rs"]
mod azure;

#[path = "integration/bespoke_effects.rs"]
mod bespoke_effects;

#[path = "integration/cisco_meraki.rs"]
mod cisco_meraki;

#[path = "integration/crowdstrike.rs"]
mod crowdstrike;

#[path = "integration/event_time.rs"]
mod event_time;

#[path = "integration/github_secret_scanning.rs"]
mod github_secret_scanning;

#[path = "integration/o365.rs"]
mod o365;

#[path = "integration/okta.rs"]
mod okta;

#[path = "integration/pipeline_corrections.rs"]
mod pipeline_corrections;

#[path = "integration/remaining.rs"]
mod remaining;

#[path = "integration/script_effects.rs"]
mod script_effects;
