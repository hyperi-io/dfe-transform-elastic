// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! What one `user_agent` processor call costs, per kind of client.
//!
//! Run with: `cargo bench -p dfe-runtime --bench user_agent`

use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};

use dfe_runtime::enrichment::user_agent::parse;

fn bench_user_agent(c: &mut Criterion) {
    let mut group = c.benchmark_group("user_agent");
    for (name, ua) in [
        (
            "desktop_chrome",
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/137.0.0.0 Safari/537.36",
        ),
        (
            "iphone_safari",
            "Mozilla/5.0 (iPhone; CPU iPhone OS 14_6 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/14.1.1 Mobile/15E148 Safari/604.1",
        ),
        ("curl", "curl/7.47.0"),
        ("no_client", "a value that names no client"),
    ] {
        group.bench_function(name, |b| b.iter(|| black_box(parse(black_box(ua)))));
    }
    group.finish();
}

criterion_group!(benches, bench_user_agent);
criterion_main!(benches);
