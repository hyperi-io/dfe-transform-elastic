// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! Every corpus line a syslog source can receive, parsed off Beats and after dfe-receiver's split.
//!
//! The corpus is not in the repository, so the corpus test passes with nothing to read where it
//! is missing. Set `DFE_COMPAT_CORPUS`, or run it where `testdata/compat` is checked out.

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
        pattern.starts_with("<%{") || pattern.starts_with(r"<\\d+>")
    })
}

/// Read off the generated pipelines, so a body source is not listed by hand. A source with one
/// transform may hold its sub-pipelines in more files, and one with several reads a `<PRI>`
/// only where every one of them does.
#[test]
fn a_body_source_keeps_its_pri_only_where_its_pipeline_reads_one() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("crates/dfe-transforms/src/filebeat");
    let mut modules = BTreeMap::<&str, Vec<(&str, Framing)>>::new();
    for source in registry::sources() {
        let framing = registry::intake(source).and_then(|i| i.framing);
        if let Some(framing @ (Framing::Body | Framing::Priority)) = framing
            && let Some((module, variant)) = source
                .strip_prefix("filebeat.")
                .and_then(|name| name.split_once('.'))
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
const BELOW: [(&str, usize, usize, &str); 11] = [
    ("filebeat.barracuda_waf.default", 2, 0, ELASTICSEARCH_FAILS),
    ("filebeat.carbonblack_edr_log.default", 99, 0, DECODED_JSON),
    ("filebeat.cisco_nexus.default", 27, 0, ELASTICSEARCH_FAILS),
    ("filebeat.cyberark_pta_events.default", 4, 0, DECODED_CEF),
    ("filebeat.jamf_pro_events.default", 22, 0, DECODED_JSON),
    ("filebeat.panw.decryption", 379, 0, ONE_LOG_TYPE),
    ("filebeat.panw.traffic", 202, 0, ONE_LOG_TYPE),
    ("filebeat.panw.userid", 23, 0, ONE_LOG_TYPE),
    (
        "filebeat.ti_anomali_threatstream.default",
        102,
        0,
        DECODED_JSON,
    ),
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
const DECODED_JSON: &str = "the pipeline reads a `json` object the agent decodes, not a line";
const DECODED_CEF: &str = "the pipeline reads the `cef` object the agent decodes from the line";
/// `sources.yaml` says the per-type `panw` entries suit a feed narrowed to one log type.
const ONE_LOG_TYPE: &str = "a per-type entry run over every PAN-OS log type, without the converts \
                            `panw.default` runs, and `panw.default` parses every line";

/// Whether `source`'s transform reports an error for `record` delivered in `envelope`.
fn fails(source: &str, envelope: Envelope, mut record: Value) -> bool {
    if envelope == Envelope::Receiver {
        record["_source"] = json!(source);
    }
    let event = dfe_runtime::Event::new(record);
    let delivery = Delivery {
        envelope,
        variant: envelope::detect(&event).variant,
        framing: registry::intake(source).and_then(|i| i.framing),
        dataset: registry::dataset(source).expect("source is registered"),
    };
    let transform = registry::lookup(source).expect("source is registered");
    let (out, outcome) = transform_batch_with(transform, &delivery, vec![event]);
    outcome.errored > 0
        || out
            .iter()
            .any(|e| e.as_value().pointer("/error/message").is_some())
}

#[test]
fn every_corpus_line_parses_after_the_receivers_split_as_it_does_off_beats() {
    let Some(lines) = loader::load() else {
        println!("no corpus at {}", loader::corpus_root().display());
        return;
    };
    // Per source: lines, failing off Beats, failing after the split, on both, on the split alone.
    let mut rows = BTreeMap::<&str, [usize; 5]>::new();
    for line in &lines {
        if registry::intake(line.source)
            .and_then(|i| i.framing)
            .is_none()
        {
            continue;
        }
        let configured = |mut record: Value| {
            if let Some(conf) = &line.conf {
                record["_conf"] = conf.clone();
            }
            record
        };
        let beats = fails(
            line.source,
            Envelope::Beats,
            configured(json!({ "message": line.text })),
        );
        let split = fails(
            line.source,
            Envelope::Receiver,
            configured(receiver::record(&line.text)),
        );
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
