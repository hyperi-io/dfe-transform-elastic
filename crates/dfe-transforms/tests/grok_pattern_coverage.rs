// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! Which grok pattern names the transforms use that the registry does not know.
//!
//! The grok cache answers an unknown name with `.+?`. That is a
//! catch-all: the capture SUCCEEDS and takes arbitrary text, so the field ends
//! up holding the wrong value and nothing reports it. It is indistinguishable
//! from a correct extraction, which is what makes it worth a test.
//!
//! `%{SPACE}` was the worst of them -- 152 sites expecting whitespace and
//! matching any text instead.
//!
//! Lower the ceiling as patterns are defined. Never raise it.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// Total uses of pattern names the registry does not define. Only goes down.
///
/// Was 391 before `SPACE`, `PORT`, `TIME`, `QS` and the syslog names were
/// defined; `%{SPACE}` alone accounted for 152 of them.
const CEILING: usize = 0;

/// Names that may still fall through, because their definitions live in the
/// upstream pipelines' `pattern_definitions` and have not been carried across.
/// A name NOT on this list falling through is a regression.
///
/// Empty: the generator inlines every `pattern_definitions` entry, so a
/// vendor name never reaches the emitted Rust.
const ALLOWED: &[&str] = &[];

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// The scan has to actually find the pattern references.
///
/// Not a property of the code under test -- a property of these tests. Both
/// of them filter this map and assert the result is empty or zero, so an
/// empty map passes both, and `rust_files` returns nothing whenever
/// `read_dir` fails. A ceiling of zero is indistinguishable from finding
/// nothing, which is precisely how `skipped_processors.rs` read zero for a
/// fortnight.
///
/// The floor lives in the PRODUCER so a third caller inherits it rather than
/// having to remember.
const MIN_USES: usize = 20_000;

/// `text` with the pattern argument of every `cached_dissect!` call removed.
/// Dissect writes field names as `%{name}`, which are not grok pattern names.
fn without_dissect_patterns(text: &str) -> String {
    const CALL: &str = "cached_dissect!(";
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find(CALL) {
        let after = at + CALL.len();
        out.push_str(&rest[..after]);
        rest = &rest[after..];
        let Some(open) = rest.find('"') else { break };
        out.push_str(&rest[..=open]);
        rest = &rest[open + 1..];
        let mut escaped = false;
        let close = rest.char_indices().find_map(|(i, c)| {
            if escaped {
                escaped = false;
                None
            } else if c == '\\' {
                escaped = true;
                None
            } else {
                (c == '"').then_some(i)
            }
        });
        let Some(close) = close else { break };
        rest = &rest[close..];
    }
    out.push_str(rest);
    out
}

/// Every `%{NAME}` and `%{NAME:field}` used in a grok pattern, counted.
fn used_pattern_names() -> BTreeMap<String, usize> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    rust_files(&root, &mut files);
    let scanned = files.len();

    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for path in files {
        let text = without_dissect_patterns(&std::fs::read_to_string(&path).unwrap_or_default());
        let mut rest = text.as_str();
        while let Some(start) = rest.find("%{") {
            rest = &rest[start + 2..];
            let Some(end) = rest.find('}') else { break };
            let body = &rest[..end];
            let name = body.split(':').next().unwrap_or(body);
            if !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                *counts.entry(name.to_string()).or_default() += 1;
            }
            rest = &rest[end + 1..];
        }
    }

    let uses: usize = counts.values().sum();
    assert!(
        uses >= MIN_USES,
        "the scan found {uses} grok pattern references over {scanned} files, \
         under the {MIN_USES} floor -- it is not reading the generated tree, so \
         every check built on this passes on nothing"
    );
    counts
}

#[test]
fn unknown_grok_patterns_do_not_increase() {
    let used = used_pattern_names();
    let unknown: BTreeMap<&String, usize> = used
        .iter()
        .filter(|(name, _)| !dfe_runtime::grok_cache::is_known_grok_pattern(name))
        .map(|(name, count)| (name, *count))
        .collect();

    let total: usize = unknown.values().sum();
    for (name, count) in &unknown {
        println!("{count:5}  %{{{name}}}");
    }
    println!(
        "{total} use(s) of {} undefined pattern name(s)",
        unknown.len()
    );

    assert_eq!(
        total, CEILING,
        "uses of undefined grok patterns moved off {CEILING} to {total} -- \
         a pattern name was used that neither grippo nor the aliases define, so \
         it silently captures arbitrary text. Lower the ceiling if it FELL."
    );
}

/// A name falling through that is not on the allow-list means someone used a
/// pattern nobody has defined, and the capture is quietly wrong.
#[test]
fn only_known_gaps_fall_through_to_the_catch_all() {
    let allowed: BTreeSet<&str> = ALLOWED.iter().copied().collect();

    let unexpected: Vec<String> = used_pattern_names()
        .into_keys()
        .filter(|name| !dfe_runtime::grok_cache::is_known_grok_pattern(name))
        .filter(|name| !allowed.contains(name.as_str()))
        .collect();

    assert!(
        unexpected.is_empty(),
        "these pattern names are undefined and not on the allow-list, so they \
         capture arbitrary text: {unexpected:?}"
    );
}

/// The definitions added for the common names have to actually be right, or
/// they are worse than the catch-all -- a wrong pattern fails to match where
/// the catch-all at least matched something.
#[test]
fn the_defined_patterns_match_what_they_name() {
    for (name, should_match, should_not) in [
        ("SPACE", vec!["", " ", "   "], vec![]),
        ("PORT", vec!["443", "0", "65535"], vec!["", "http"]),
        (
            "TIME",
            vec!["10:30", "10:30:00", "10:30:00.5"],
            vec!["1030"],
        ),
        ("SYSLOG5424PRI", vec!["<134>"], vec!["134", "<>"]),
        (
            "CISCOMAC",
            vec!["0011.2233.4455"],
            vec!["00:11:22:33:44:55"],
        ),
        ("QS", vec!["\"quoted\"", "\"\""], vec!["unquoted"]),
    ] {
        let compiled = dfe_runtime::grok_cache::grok(&format!("^%{{{name}:v}}$"));
        let matches = |input: &str| {
            let mut event = dfe_runtime::Event::new(serde_json::json!({}));
            compiled
                .extract_into(input, &mut event)
                .unwrap_or_else(|e| panic!("%{{{name}}} on {input:?}: {e}"))
        };

        for input in should_match {
            assert!(matches(input), "%{{{name}}} should match {input:?}");
        }
        for input in should_not {
            assert!(!matches(input), "%{{{name}}} should NOT match {input:?}");
        }
    }
}
