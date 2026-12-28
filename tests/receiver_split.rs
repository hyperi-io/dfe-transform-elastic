// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! Every corpus line a syslog source can receive, parsed off Beats and after dfe-receiver's split.
//!
//! The corpus is not in this repository. The private corpus workflow sets `DFE_COMPAT_CORPUS` to
//! it, and without that the corpus test measures nothing.

// A test asserts by panicking, which the workspace lints ban in library code.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

#[path = "detect_corpus/loader.rs"]
mod loader;
#[path = "support/receiver_syslog.rs"]
mod receiver;

use std::collections::BTreeMap;
use std::path::Path;

use dfe_transform_elastic::envelope::{self, Delivery, Envelope};
use dfe_transform_elastic::pipeline::transform_batch_with;
use dfe_transform_elastic::registry::{self, Framing};
use serde_json::{Value, json};

/// Whether a grok or dissect in the Rust file at `path` opens with a `<PRI>`.
fn file_reads_pri(path: &Path) -> bool {
    let code = std::fs::read_to_string(path).expect("a transform source");
    code.split('"').any(|literal| {
        let pattern = literal.strip_prefix('^').unwrap_or(literal);
        let pattern = pattern.trim_start_matches("(?:");
        ["<%{", r"<\\d+>", "%{SYSLOG5424PRI", "%{SYSLOGPRI"]
            .iter()
            .any(|opens| pattern.starts_with(opens))
    })
}

/// Read off the generated pipelines, so a body source is not listed by hand. A source with one
/// transform may hold its sub-pipelines in more files, and one with several reads a `<PRI>`
/// only where every one of them does.
#[test]
fn a_body_source_keeps_its_pri_only_where_its_pipeline_reads_one() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("crates/dfe-transforms/src/filebeat");
    let mut modules = BTreeMap::<&str, Vec<(&str, Framing)>>::new();
    for source in loader::declaring("receiver") {
        let framing = registry::framing(source).expect("registered");
        if let framing @ (Framing::Body | Framing::Priority) = framing
            && let Some((module, variant)) = source
                .strip_prefix("filebeat.")
                .and_then(|name| name.split_once('.'))
            // The envelope lays this one out, so it has no generated file.
            && module != "linux_endpoint"
        {
            modules.entry(module).or_default().push((variant, framing));
        }
    }
    let mut wrong = Vec::new();
    for (module, transforms) in &modules {
        let dir = root.join(module);
        let reads = if let [_] = transforms.as_slice() {
            std::fs::read_dir(&dir)
                .expect("the module's directory")
                .any(|entry| file_reads_pri(&entry.expect("a directory entry").path()))
        } else {
            transforms
                .iter()
                .all(|(variant, _)| file_reads_pri(&dir.join(format!("{variant}.rs"))))
        };
        if transforms
            .iter()
            .any(|(_, framing)| (*framing == Framing::Priority) != reads)
        {
            wrong.push((*module, reads));
        }
    }
    assert!(!modules.is_empty());
    assert_eq!(wrong, [], "(source, whether its pipeline reads a <PRI>)");
}

/// The sources with a line that fails after the split: how many fail off Beats too, how many
/// fail only after it, and why.
const BELOW: [(&str, usize, usize, &str); 6] = [
    ("filebeat.barracuda_waf.default", 2, 0, ELASTICSEARCH_FAILS),
    ("filebeat.panw.decryption", 379, 0, ONE_LOG_TYPE),
    ("filebeat.panw.traffic", 202, 0, ONE_LOG_TYPE),
    ("filebeat.panw.userid", 23, 0, ONE_LOG_TYPE),
    ("filebeat.varonis_logs.default", 2, 0, DECODED_CEF),
    (
        "filebeat.vsphere_log.default",
        0,
        2,
        "two captures are the indented tail of a wrapped message, with no `<PRI>`, and the \
         receiver trims the indent",
    ),
];

const ELASTICSEARCH_FAILS: &str = "Elasticsearch's own capture fails the same lines";
const DECODED_CEF: &str = "the pipeline reads the `cef` object the agent decodes from the line";
/// `sources.yaml` says the per-type `panw` entries suit a feed narrowed to one log type.
const ONE_LOG_TYPE: &str = "a per-type entry run over every PAN-OS log type, without the converts \
                            `panw.default` runs, and `panw.default` parses every line";

/// Whether `source`'s transform reports an error for `record` delivered in `envelope`, and
/// whether it drops it.
fn lands(source: &str, envelope: Envelope, mut record: Value) -> (bool, bool) {
    if envelope == Envelope::Receiver {
        record["_source"] = json!(source);
    }
    let event = dfe_runtime::Event::new(record);
    let delivery = Delivery {
        envelope,
        variant: envelope::detect(&event).variant,
        framing: registry::framing(source).expect("source is registered"),
        dataset: registry::dataset(source).expect("source is registered"),
    };
    let transform = registry::lookup(source).expect("source is registered");
    let (out, outcome) = transform_batch_with(transform, &delivery, vec![event]);
    let failed = outcome.errored > 0
        || out
            .iter()
            .any(|e| e.as_value().pointer("/error/message").is_some());
    (failed, outcome.dropped > 0)
}

/// Whether `text` fails off Beats, and after the split. A line only the split drops fails there.
fn fails(source: &str, text: &str, conf: Option<&Value>) -> (bool, bool) {
    let configured = |mut record: Value| {
        if let Some(conf) = conf {
            record["_conf"] = conf.clone();
        }
        record
    };
    let beats = configured(json!({ "message": text }));
    let (beats, dropped) = lands(source, Envelope::Beats, beats);
    let split = configured(receiver::record(text));
    let (split, split_dropped) = lands(source, Envelope::Receiver, split);
    (beats, split || (split_dropped && !dropped))
}

/// The samples in the repository, for a checkout with no corpus. A line with no `<PRI>` was
/// copied off a console, so no receiver splits one.
#[test]
fn every_sample_line_that_parses_off_beats_parses_after_the_split() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let mut lines = 0;
    let mut worse = Vec::new();
    for kind in ["synthetic", "unencumbered"] {
        for module in [
            "cisco_asa",
            "cisco_ios",
            "cisco_meraki",
            "cisco_nexus",
            "fortinet",
            "panw",
        ] {
            let source = format!("filebeat.{module}.default");
            let Ok(samples) = std::fs::read_dir(root.join(kind).join(module)) else {
                continue;
            };
            for sample in samples {
                let path = sample.expect("a directory entry").path();
                let text = std::fs::read_to_string(&path).expect("the sample reads");
                for line in text.lines().filter(|line| line.starts_with('<')) {
                    lines += 1;
                    if let (false, true) = fails(&source, line, None) {
                        worse.push(format!("{source}: {line}"));
                    }
                }
            }
        }
    }
    assert!(lines > 0, "no sample under {}", root.display());
    assert!(worse.is_empty(), "{lines} lines\n{}", worse.join("\n"));
}

#[test]
fn every_corpus_line_parses_after_the_receivers_split_as_it_does_off_beats() {
    let Some(lines) = loader::load() else {
        println!("DFE_COMPAT_CORPUS is not set, measured nothing");
        return;
    };
    // Per source: lines, failing off Beats, failing after the split, on both, on the split alone.
    let mut rows = BTreeMap::<&str, [usize; 5]>::new();
    let pushed = loader::declaring("receiver");
    for line in &lines {
        if !pushed.contains(line.source) {
            continue;
        }
        let (beats, split) = fails(line.source, &line.text, line.conf.as_ref());
        let row = rows.entry(line.source).or_default();
        for (count, hit) in
            row.iter_mut()
                .zip([true, beats, split, beats && split, split && !beats])
        {
            *count += usize::from(hit);
        }
    }

    let mut total = [0; 5];
    let mut below = Vec::new();
    for (source, row) in &rows {
        let [lines, beats, split, both, only] = *row;
        println!(
            "{source}: {lines} lines, {} pass off Beats, {} after the split",
            lines - beats,
            lines - split
        );
        for (sum, count) in total.iter_mut().zip(row) {
            *sum += count;
        }
        if split > 0 {
            below.push((*source, both, only));
        }
    }
    let [lines, beats, split, ..] = total;
    println!("all: {lines} lines, {beats} fail off Beats, {split} after the split");

    let table: Vec<(&str, usize, usize)> = BELOW
        .iter()
        .map(|&(source, both, only, _)| (source, both, only))
        .collect();
    assert_eq!(below, table, "sources below 100% after the split");
}
