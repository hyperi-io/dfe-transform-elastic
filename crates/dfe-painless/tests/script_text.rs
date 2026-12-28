// Project:   dfe-transform-elastic
// File:      crates/dfe-painless/tests/script_text.rs
// Purpose:   Fail when pipeline script text comes back into this repository
// Language:  Rust
//
// License:   BUSL-1.1
// Copyright: (c) 2026 HYPERI PTY LIMITED

//! No Rust file here holds the text of a pipeline's script.
//!
//! A plan carries what a script resolved to, so script syntax belongs in this
//! crate's matchers alone, in needles too short to be a script.

// The script-based tests are laid over a checkout from outside it.
#![cfg(not(dfe_script_tests))]
#![allow(
    clippy::unwrap_used,
    reason = "a test asserts by panicking, and every pattern here is a constant"
)]

use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use regex::Regex;

/// The one directory whose literals may hold script syntax.
const MATCHERS: &str = "crates/dfe-painless/src/";

/// The longest needle a matcher looks for.
const NEEDLE: usize = 80;

/// The comment lines in a row that may quote script syntax.
const QUOTED_LINES: usize = 2;

/// Literals that spell a `ctx.` path and are no script: a file, and how the
/// literal opens.
const PATHS: [(&str, &str); 5] = [
    // Keys of a lookup table.
    (
        "cisco_asa/default.rs",
        r#"{\"ctx._temp_.cisco.message_id\":"#,
    ),
    (
        "cisco_ftd/default.rs",
        r#"{\"ctx._temp_.cisco.message_id\":"#,
    ),
    // Fields the vendor pipeline itself names with the prefix.
    (
        "beyondinsight_password_safe_useraudit/default.rs",
        "ctx.beyondinsight_password_safe.useraudit.audit_id",
    ),
    (
        "o365_metrics_mailbox_usage_detail/default.rs",
        "ctx.o365.metrics?.mailbox?.usage?.detail?.is_deleted",
    ),
    (
        "sailpoint_identity_sc_events/default.rs",
        "ctx.sailpoint_identity_sc.events.id",
    ),
];

/// A comment, a string literal, a character literal or a word, whichever starts
/// first, so a quote inside one never opens another.
static TOKEN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?s)(?<comment>//[^\n]*|/\*.*?\*/)",
        r#"|b?r"(?<raw>[^"]*)""#,
        r##"|b?r#"(?<raw1>.*?)"#"##,
        r###"|b?r##"(?<raw2>.*?)"##"###,
        r#"|b?"(?<text>(?:[^"\\]|\\.)*)""#,
        r"|'(?:[^'\\]|\\[^']{1,8}|\\')'|\w+",
    ))
    .unwrap()
});

/// What a Painless script spells and Rust doesn't.
static SYNTAX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(concat!(
        r"(?m)(?:^|[^.\w])ctx\??[.\[]",
        r"|\bparams\??\.(?:get|contains|containsKey)\(",
        r"|\.(?:containsKey|entrySet|equalsIgnoreCase|forEach|getValue|removeIf|splitOnToken)\(",
        r"|\binstanceof\b|\bdef \w+ ?=",
    ))
    .unwrap()
});

/// White space as a string literal escapes it.
static SPACE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\\[nrt]").unwrap());

/// Every line in `source` where script text starts, for the file at `path`.
fn script_text(path: &str, source: &str) -> Vec<usize> {
    // Most files spell none of it, and splitting a file is the slow half.
    if !SYNTAX.is_match(source) && !SYNTAX.is_match(&SPACE.replace_all(source, "\n")) {
        return Vec::new();
    }
    let line_at = |at: usize| source[..at].matches('\n').count() + 1;

    let mut found = Vec::new();
    let mut quoted: Vec<usize> = Vec::new();
    for token in TOKEN.captures_iter(source) {
        let at = token.get_match().start();
        if let Some(comment) = token.name("comment") {
            for (offset, text) in comment.as_str().lines().enumerate() {
                if !SYNTAX.is_match(text) {
                    continue;
                }
                let line = line_at(at) + offset;
                if quoted.last() != Some(&(line - 1)) {
                    quoted.clear();
                }
                quoted.push(line);
                if quoted.len() == QUOTED_LINES + 1 {
                    found.push(quoted[0]);
                }
            }
        }
        let literal = ["raw", "raw1", "raw2", "text"]
            .iter()
            .find_map(|kind| token.name(kind));
        // An escaped line end or tab puts a letter where the text has white space.
        if let Some(literal) = literal.map(|held| held.as_str())
            && (SYNTAX.is_match(literal) || SYNTAX.is_match(&SPACE.replace_all(literal, "\n")))
            && !(path.starts_with(MATCHERS) && literal.len() <= NEEDLE)
            && !PATHS
                .iter()
                .any(|(file, opens)| path.ends_with(file) && literal.starts_with(opens))
        {
            found.push(line_at(at));
        }
    }
    found
}

/// Every Rust file under `dir`, less what a build wrote.
fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() && !path.ends_with("target") {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            out.push(path);
        }
    }
}

#[test]
fn no_file_holds_script_text() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = Vec::new();
    for dir in ["benches", "crates", "fuzz", "src", "tests"] {
        rust_files(&root.join(dir), &mut files);
    }
    assert!(files.len() > 1_000, "found only {} files", files.len());

    let mut found = Vec::new();
    // The cases below are the one place script syntax is the point.
    for file in files.iter().filter(|file| !file.ends_with(file!())) {
        let source = std::fs::read_to_string(file).unwrap();
        let path = file.strip_prefix(&root).unwrap().to_string_lossy();
        for line in script_text(&path, &source) {
            found.push(format!("{path}:{line}"));
        }
    }
    assert!(found.is_empty(), "script text at:\n{}", found.join("\n"));
}

#[test]
fn script_text_is_found_where_it_starts() {
    let matcher = "crates/dfe-painless/src/common.rs";
    let site = "crates/dfe-transforms/src/filebeat/a/default.rs";
    let needle = r#"let at = text.find("ctx.a = ");"#;
    let long = format!("\nlet script = \"ctx.a = {}\";", "1".repeat(NEEDLE));
    let block = "/// ctx.a = 1;\n".repeat(QUOTED_LINES + 1);
    let short_block = "/// ctx.a = 1;\n".repeat(QUOTED_LINES);
    let scattered = "/// ctx.a = 1;\nlet a = 1;\n".repeat(QUOTED_LINES + 1);
    for (name, path, source, expected) in [
        ("a needle in a matcher", matcher, needle, vec![]),
        ("the same needle at a site", site, needle, vec![1]),
        ("a needle too long for a matcher", matcher, &long, vec![2]),
        ("a raw literal", site, r##"f(r#"ctx["a"]"#)"##, vec![1]),
        ("a block that quotes a script", matcher, &block, vec![1]),
        ("a comment that names a path", site, &short_block, vec![]),
        (
            "a path with a member called ctx",
            site,
            r#""a.ctx.b""#,
            vec![],
        ),
        (
            "a quote inside a comment",
            site,
            "// it's \"\nlet a = \"ctx.a\";",
            vec![2],
        ),
        ("comments apart that name paths", site, &scattered, vec![]),
        ("after an escaped line end", site, r#""a;\nctx.a""#, vec![1]),
        ("after an escaped tab", site, r#""{\tdef a = 1""#, vec![1]),
        ("a params read", site, r#""params.get('a')""#, vec![1]),
        ("a call Rust lacks", site, r#""a.forEach(b)""#, vec![1]),
        ("a type test", site, r#""a instanceof Map""#, vec![1]),
        ("a declaration", site, r#""def a = 1""#, vec![1]),
    ] {
        assert_eq!(script_text(path, source), expected, "{name}");
    }
}
