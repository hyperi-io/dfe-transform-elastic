// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! Every corpus line a syslog source can receive, parsed off Beats and after dfe-receiver's split.
//!
//! The corpus is not in the repository, so the test passes with nothing to read where it is
//! missing. Set `DFE_COMPAT_CORPUS`, or run it where `testdata/compat` is checked out.

// A test asserts by panicking, which the workspace lints ban in library code.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

#[path = "detect_corpus/loader.rs"]
mod loader;
#[path = "support/receiver_syslog.rs"]
mod receiver;

use std::collections::BTreeMap;

use dfe_transform_elastic::envelope::{self, Delivery, Envelope};
use dfe_transform_elastic::pipeline::transform_batch_with;
use dfe_transform_elastic::registry;
use serde_json::{Value, json};

/// The sources with a line that fails after the split: how many fail off Beats too, how many
/// fail only after it, and why.
const BELOW: [(&str, usize, usize, &str); 13] = [
    (
        "filebeat.barracuda_waf.default",
        2,
        0,
        "one capture is the tail of a wrapped line, one an access line the access grok misses",
    ),
    ("filebeat.carbonblack_edr_log.default", 99, 0, DECODED_JSON),
    (
        "filebeat.cisco_aironet_log.default",
        62,
        0,
        "the date step rejects the zone name `SGT`",
    ),
    (
        "filebeat.cisco_nexus.default",
        27,
        0,
        "the date step rejects a zone name such as `AEST`",
    ),
    (
        "filebeat.citrix_adc_log.default",
        18,
        0,
        "the date step rejects the native format's `dd/MM/yyyy:HH:mm:ss` stamp",
    ),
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
        let beats = fails(
            line.source,
            Envelope::Beats,
            json!({ "message": line.text }),
        );
        let split = fails(
            line.source,
            Envelope::Receiver,
            receiver::record(&line.text),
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
