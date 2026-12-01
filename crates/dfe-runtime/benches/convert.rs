// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! What one `convert` processor call costs, per target type.
//!
//! Run with: `cargo bench -p dfe-runtime --bench convert`

use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use serde_json::{Value, json};

use dfe_runtime::codegen_api::convert_value;

fn bench_convert(c: &mut Criterion) {
    let mut group = c.benchmark_group("convert_value");
    let cases: [(&str, Value, &str); 7] = [
        ("long/decimal", json!(" 443 "), "long"),
        ("long/hex", json!("0x1F"), "long"),
        ("double/text", json!("81.25"), "double"),
        ("float/text", json!("0.1"), "float"),
        ("boolean/text", json!("TRUE"), "boolean"),
        ("ip/v4", json!("10.20.30.40"), "ip"),
        ("long/array", json!(["1", "2", "3", "4"]), "long"),
    ];
    for (name, value, kind) in cases {
        group.bench_function(name, |b| {
            b.iter(|| black_box(convert_value(black_box(&value), black_box(kind))));
        });
    }
    group.finish();
}

criterion_group!(benches, bench_convert);
criterion_main!(benches);
