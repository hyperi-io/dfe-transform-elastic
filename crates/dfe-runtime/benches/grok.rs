// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! What a grok call site costs, native path against the compiled regex.
//!
//! Lives here rather than in `dfe-transforms` because it needs only
//! `grok_cache` and grippo's scanners. Benching it there meant an `opt-level=3`,
//! `codegen-units=1` build of a crate that holds one module per data stream,
//! which takes long enough that the measurement stopped being taken.
//!
//! Run with: `cargo bench -p dfe-runtime --bench grok`

// A bench that cannot build its own fixture has nothing to measure, so it
// should stop rather than report a number for the wrong thing.
#![allow(clippy::expect_used)]

use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use scalo::grippo::field::{Scan, field, validator};

/// A typical syslog body: one line, no newline in it.
const LINE: &str = "Feb 11 13:12:45 fw01 kernel: a fairly typical syslog body with some detail";

/// A value whose first line is a small part of it, which is where the two
/// paths could most easily diverge in cost.
const MULTI: &str = "first line of a stack trace\n  at frame one\n  at frame two\n";

const ADDRESS: &str = "192.168.1.100";
const PAIR: &str = "10.0.0.7:443";

/// Does a native scan actually beat a COMPILED regex?
///
/// The design rests on "grok/regex is the #1 hot-path bottleneck, replace it
/// with native parsers". That was written when every regex was rebuilt per
/// event. Now that they are compiled once, the premise deserves a measurement
/// rather than an assumption.
fn native_vs_regex(c: &mut Criterion) {
    let mut group = c.benchmark_group("native_vs_regex");

    group.bench_function("ipv4/regex", |b| {
        let compiled = dfe_runtime::grok_cache::grok("^%{IPV4:source.ip}$");
        // The fast engine specifically: both of these shapes compile on it, and
        // measuring a dispatch would not answer the question this bench asks.
        let re = compiled
            .regex
            .fast()
            .expect("an address needs no lookaround");
        b.iter(|| black_box(re.captures(black_box(ADDRESS))));
    });

    let ipv4 = field("IPV4").expect("grippo scans IPV4");
    let in_range = validator("IPV4").expect("grippo range-checks IPV4");

    group.bench_function("ipv4/native", |b| {
        b.iter(|| {
            let hay = black_box(ADDRESS).as_bytes();
            black_box(matches!((ipv4.scan)(hay, 0), Scan::Match(end) if end == hay.len() && in_range(hay)))
        });
    });

    group.bench_function("ip_port/regex", |b| {
        let compiled = dfe_runtime::grok_cache::grok("^%{IPV4:_temp.src_ip}:%{PORT:sport}$");
        let re = compiled.regex.fast().expect("a pair needs no lookaround");
        b.iter(|| black_box(re.captures(black_box(PAIR))));
    });

    group.bench_function("ip_port/native", |b| {
        b.iter(|| {
            // The composite the grok expresses: address, literal colon, port.
            let hay = black_box(PAIR).as_bytes();
            let parsed = match (ipv4.scan)(hay, 0) {
                Scan::Match(end) if in_range(&hay[..end]) => hay[end..]
                    .strip_prefix(b":")
                    .and_then(|port| std::str::from_utf8(port).ok()?.parse::<u16>().ok()),
                _ => None,
            };
            black_box(parsed)
        });
    });

    group.finish();
}

/// The two whole-pattern address forms end to end, through the dispatch a call
/// site takes, including the `Event::set` it pays.
fn address_extract(c: &mut Criterion) {
    let mut group = c.benchmark_group("grok_address_extract");
    for (name, pattern, input) in [
        ("ipv4", "^%{IPV4:source.ip}$", ADDRESS),
        ("ip_port", "^%{IPV4:_temp.src_ip}:%{PORT:sport}$", PAIR),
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

/// The widest form in the tree: 194 call sites over 35 patterns spell a lone
/// `%{GREEDYDATA:field}`, which expands to `(?m)^.*$` and captures the first
/// line.
fn first_line(c: &mut Criterion) {
    let mut group = c.benchmark_group("grok_first_line");

    let compiled = dfe_runtime::grok_cache::grok("^%{GREEDYDATA:message}$");
    let re = compiled
        .regex
        .fast()
        .expect("a catch-all needs no lookaround");

    group.bench_function("single_line/regex", |b| {
        b.iter(|| black_box(re.captures(black_box(LINE))));
    });

    group.bench_function("single_line/native", |b| {
        b.iter(|| {
            let input = black_box(LINE);
            black_box(input.split_once('\n').map_or(input, |(head, _)| head))
        });
    });

    group.bench_function("multi_line/regex", |b| {
        b.iter(|| black_box(re.captures(black_box(MULTI))));
    });

    group.bench_function("multi_line/native", |b| {
        b.iter(|| {
            let input = black_box(MULTI);
            black_box(input.split_once('\n').map_or(input, |(head, _)| head))
        });
    });

    // End to end through the dispatch a call site actually takes, so the
    // figure includes the `Event::set` both paths pay.
    group.bench_function("single_line/extract_into", |b| {
        b.iter(|| {
            let mut event = dfe_runtime::Event::new(serde_json::json!({}));
            let _ = compiled.extract_into(black_box(LINE), &mut event);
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

/// What the word boundaries in `%{WORD}` cost.
///
/// `WORD` is spelled at 2,194 call sites, and a line the pattern does NOT
/// match is the common case there -- a grok list tries each alternative in
/// turn, so most attempts fail. Both are measured, because the boundaries are
/// an assertion the engine checks at every candidate start.
fn word_boundaries(c: &mut Criterion) {
    let mut group = c.benchmark_group("grok_word");

    let compiled = dfe_runtime::grok_cache::grok(
        "^%{WORD:action} %{WORD:outcome} for %{WORD:user} on %{WORD:host}$",
    );
    let re = compiled.regex.fast().expect("a word needs no lookaround");

    group.bench_function("matching", |b| {
        b.iter(|| black_box(re.captures(black_box("login success for alice on fw01"))));
    });

    group.bench_function("not_matching", |b| {
        b.iter(|| {
            black_box(re.captures(black_box(
                "Feb 11 13:12:45 fw01 kernel: nothing here looks like that pattern at all",
            )))
        });
    });

    group.finish();
}

/// `%{IPV4}` without its word boundaries, as the baseline for the shipped form.
const IPV4_BARE: &str = r"\d{1,3}\.\d{1,3}\.\d{1,3}\.\d{1,3}";

/// The shipped form, which refuses a start or an end inside a digit run.
const IPV4_BOUNDED: &str = r"\b\d{1,3}\.\d{1,3}\.\d{1,3}\.\d{1,3}\b";

/// A line carrying no address, which is the common case for any one
/// alternative of a grok list.
const NO_ADDRESS: &str = "Feb 11 13:12:45 fw01 kernel: nothing here looks like an address at all";

/// What the word boundaries on `%{IPV4}` cost, against the bare form.
///
/// Both forms are built here rather than compared across runs, so the answer
/// does not move with whatever else the machine is doing -- and the answer is
/// NOT `%{WORD}`'s. The boundaries cost on a line that matches and save almost
/// nothing on one that does not, so they are paid for the address they get
/// right rather than for throughput.
fn ipv4_boundaries(c: &mut Criterion) {
    use regex::Regex;

    let mut group = c.benchmark_group("grok_ipv4");

    for (name, pattern) in [("bare", IPV4_BARE), ("bounded", IPV4_BOUNDED)] {
        let anchored = Regex::new(&format!("^{pattern}:(?P<p>\\d+)$")).expect("a port pair");
        let scanning = Regex::new(&format!("^.*{pattern}:(?P<p>\\d+)$")).expect("a greedy prefix");

        group.bench_function(format!("{name}/matching"), |b| {
            b.iter(|| black_box(anchored.captures(black_box(PAIR))));
        });
        group.bench_function(format!("{name}/not_matching"), |b| {
            b.iter(|| black_box(anchored.captures(black_box(NO_ADDRESS))));
        });
        group.bench_function(format!("{name}/after_greedy"), |b| {
            b.iter(|| black_box(scanning.captures(black_box("[AF_INET]175.16.199.1:34745"))));
        });
    }

    group.finish();
}

criterion_group!(
    benches,
    native_vs_regex,
    address_extract,
    gsub,
    first_line,
    word_boundaries,
    ipv4_boundaries
);
criterion_main!(benches);
