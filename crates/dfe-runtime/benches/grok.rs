// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! What a grok call site costs, end to end through the `Event` it writes.
//!
//! Lives here rather than in `dfe-transforms` because it needs only
//! `grok_cache`. Benching it there meant an `opt-level=3`, `codegen-units=1`
//! build of a crate that holds one module per data stream, which takes long
//! enough that the measurement stopped being taken.
//!
//! Run with: `cargo bench -p dfe-runtime --bench grok`

use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};

/// A typical syslog body: one line, no newline in it.
const LINE: &str = "Feb 11 13:12:45 fw01 kernel: a fairly typical syslog body with some detail";

/// A value whose first line is a small part of it.
const MULTI: &str = "first line of a stack trace\n  at frame one\n  at frame two\n";

/// A line carrying no address, which is the common case for any one
/// alternative of a grok list.
const NO_ADDRESS: &str = "Feb 11 13:12:45 fw01 kernel: nothing here looks like an address at all";

/// One pattern on one line, through `extract_into` and the `Event` it writes.
fn extract(c: &mut Criterion) {
    let mut group = c.benchmark_group("grok_extract");
    for (name, pattern, input) in [
        ("ipv4", "^%{IPV4:source.ip}$", "192.168.1.100"),
        (
            "ip_port",
            "^%{IPV4:_temp.src_ip}:%{PORT:sport}$",
            "10.0.0.7:443",
        ),
        ("first_line", "^%{GREEDYDATA:message}$", LINE),
        ("first_line/multi", "^%{GREEDYDATA:message}$", MULTI),
        (
            "words",
            "^%{WORD:action} %{WORD:outcome} for %{WORD:user} on %{WORD:host}$",
            "login success for alice on fw01",
        ),
        (
            "words/not_matching",
            "^%{WORD:action} %{WORD:outcome} for %{WORD:user} on %{WORD:host}$",
            NO_ADDRESS,
        ),
        (
            "after_greedy",
            "^.*%{IPV4:a}:%{PORT:p}$",
            "[AF_INET]175.16.199.1:34745",
        ),
    ] {
        let compiled = dfe_runtime::grok_cache::grok(pattern);
        group.bench_function(name, |b| {
            b.iter(|| {
                let mut event = dfe_runtime::Event::new(serde_json::json!({}));
                let _ = compiled.extract_into(black_box(input), &mut event);
                black_box(event)
            });
        });
    }
    group.finish();
}

/// A grok processor's list, where the earliest match wins.
fn first_match(c: &mut Criterion) {
    let mut group = c.benchmark_group("grok_first_match");
    let patterns = [
        dfe_runtime::grok_cache::grok("%{TIMESTAMP_ISO8601:ts} %{NOTSPACE:name}"),
        dfe_runtime::grok_cache::grok("%{WORD:kind} %{TIMESTAMP_ISO8601:ts} %{NOTSPACE:name}"),
    ];
    group.bench_function("alb", |b| {
        b.iter(|| {
            let mut event = dfe_runtime::Event::new(serde_json::json!({}));
            let _ = dfe_runtime::grok_cache::extract_first_match(
                &patterns,
                black_box("http 2018-07-02T22:23:00.186641Z app/my-loadbalancer"),
                &mut event,
            );
            black_box(event)
        });
    });
    group.finish();
}

/// One `gsub` processor call, on the linear engine and on the backtracking one.
fn gsub(c: &mut Criterion) {
    let mut group = c.benchmark_group("gsub");
    for (name, pattern, replacement, input) in [
        ("strip_brackets", "[<>]", "", "<alice@example.com>"),
        ("trailing_digits", r"\d+$", "X", "connection 12345"),
        ("mac_lookaround", "(..)(?!$)", "$1:", "001122aabbcc"),
    ] {
        let compiled = dfe_runtime::grok_cache::regex(pattern);
        let event = dfe_runtime::Event::new(serde_json::json!({ "f": input }));
        group.bench_function(name, |b| {
            b.iter(|| {
                let mut event = event.clone();
                let _ = dfe_runtime::codegen_api::gsub_field(
                    &mut event,
                    "f",
                    "f",
                    compiled,
                    black_box(replacement),
                );
                black_box(event)
            });
        });
    }
    group.finish();
}

criterion_group!(benches, extract, first_match, gsub);
criterion_main!(benches);
