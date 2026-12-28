// Project:   dfe-transform-elastic
// File:      benches/instr/main.rs
// Purpose:   Instruction counts for the transform's batch path, one workload a source shape
// Language:  Rust
//
// License:   BUSL-1.1
// Copyright: (c) 2026 HYPERI PTY LIMITED

//! W1 is a batch of Beats records holding Cisco IOS syslog events, taken through the service one stage
//! further an arm. Gungraun counts each arm's N iterations in perf direct mode, and bench-harness
//! keeps setup and teardown outside the count. W2 reads a batch of User-Agent strings, seen
//! before and not:
//!
//! ```text
//! cargo bench --bench instr --features jemalloc -- --default-tool=perf --nocapture
//! ```

#![allow(
    missing_docs,
    clippy::missing_panics_doc,
    reason = "a bench panics to fail a run, and every panic names what failed"
)]

#[cfg(feature = "jemalloc")]
#[global_allocator]
static GLOBAL: tikv_jemallocator::Jemalloc = tikv_jemallocator::Jemalloc;

#[cfg(target_os = "linux")]
mod sinks;
#[cfg(target_os = "linux")]
mod w1;
#[cfg(target_os = "linux")]
mod w2;

#[cfg(target_os = "linux")]
mod linux {
    use std::hint::black_box;
    use std::path::Path;

    use bench_harness::{Allocator, Case, Done, case, gungraun, run, teardown};
    use gungraun::{LibraryBenchmarkConfig, library_benchmark, library_benchmark_group};

    use crate::{w1, w2};

    /// The allocator this bench links, as the release build links it.
    const ALLOCATOR: Allocator = if cfg!(feature = "jemalloc") {
        Allocator::Named("jemalloc")
    } else {
        Allocator::glibc()
    };

    /// The bench target and its group as Gungraun prints them, the front of every bench key.
    const MODULE: &str = "instr::instr";

    /// The fixtures a `cargo bench` in this checkout reads.
    const CHECKOUT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/benches/instr/fixtures");

    /// The harness's config, with each workload's label, bench function and arms.
    pub fn config() -> LibraryBenchmarkConfig {
        let workloads = [
            ("W1", "w1_beats", w1::arms()),
            ("W2", "w2_user_agent", w2::arms()),
        ];
        bench_harness::config(ALLOCATOR, MODULE, &workloads, Path::new(CHECKOUT))
    }

    fn setup_w1(name: &str) -> Case {
        case("W1", &w1::arms(), name)
    }

    #[library_benchmark(setup = setup_w1, teardown = teardown)]
    #[bench::control_copy_batch_b100("control_copy_batch_b100")]
    #[bench::parse_batch_b100("parse_batch_b100")]
    #[bench::transform_batch_b100("transform_batch_b100")]
    #[bench::serialise_batch_b100("serialise_batch_b100")]
    fn w1_beats(arm: Case) -> Done {
        black_box(run(arm))
    }

    fn setup_w2(name: &str) -> Case {
        case("W2", &w2::arms(), name)
    }

    #[library_benchmark(setup = setup_w2, teardown = teardown)]
    #[bench::control_copy_uas_b100("control_copy_uas_b100")]
    #[bench::ua_hit_batch_b100("ua_hit_batch_b100")]
    #[bench::ua_miss_batch_b100("ua_miss_batch_b100")]
    fn w2_user_agent(arm: Case) -> Done {
        black_box(run(arm))
    }

    library_benchmark_group!(name = instr, benchmarks = [w1_beats, w2_user_agent]);
}

#[cfg(target_os = "linux")]
use bench_harness::gungraun::main;
#[cfg(target_os = "linux")]
use linux::instr;

#[cfg(target_os = "linux")]
main!(config = linux::config(), library_benchmark_groups = instr);

#[cfg(not(target_os = "linux"))]
fn main() {}
