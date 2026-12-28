// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! The compat corpus as syslog lines, shared by the detector's test and bench.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use dfe_transform_elastic::registry;
use serde_json::Value;

/// One captured event and the source whose capture it came from.
// Each test and bench that shares this file reads a part of it.
#[allow(dead_code)]
pub struct Line {
    pub source: &'static str,
    pub text: String,
    /// The integration settings the capture ran with, as `source.conf` sets them.
    pub conf: Option<Value>,
}

/// The registered sources `sources.yaml` records `intake` for: `receiver` where
/// a device pushes the data, `fetcher` where the integration pulls it.
#[allow(dead_code)]
pub fn declaring(intake: &str) -> BTreeSet<&'static str> {
    #[derive(serde::Deserialize)]
    struct Declaration {
        laid_out: BTreeMap<String, Declared>,
        sources: BTreeMap<String, Declared>,
    }
    #[derive(serde::Deserialize)]
    struct Declared {
        intakes: Vec<String>,
    }
    const PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/sources.yaml");
    let text = std::fs::read_to_string(PATH).expect("read sources.yaml");
    let declared: Declaration =
        scalo::yaml::from_str(&text, "sources.yaml", scalo::yaml::Profile::Trusted)
            .expect("parse sources.yaml");
    registry::sources()
        .filter(|source| {
            let module = source
                .split('.')
                .nth(1)
                .expect("filebeat.<module>.<pipeline>");
            let held = declared
                .sources
                .get(module)
                .or_else(|| declared.laid_out.get(module));
            held.expect("declared").intakes.iter().any(|i| i == intake)
        })
        .collect()
}

/// What a device would have put on the wire: the vendor payload as a string.
fn text_of(doc: &Value) -> Option<String> {
    let original = doc.pointer("/event/original").and_then(Value::as_str);
    if doc.get("cef").is_some() && original.is_some() {
        return original.map(str::to_owned);
    }
    if let Some(message) = doc.get("message").and_then(Value::as_str) {
        return Some(message.to_owned());
    }
    if let Some(original) = original {
        return Some(original.to_owned());
    }
    doc.get("json")
        .filter(|j| j.is_object())
        .map(Value::to_string)
}

/// Every `<fixture>-expected.json` under `dir`, however deep.
fn capture_files(dir: &Path, found: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir)
        .expect("a corpus directory")
        .flatten()
    {
        let path = entry.path();
        if path.is_dir() {
            capture_files(&path, found);
        } else if path.to_string_lossy().ends_with("-expected.json") {
            found.push(path);
        }
    }
}

/// Every captured event as a line, for the sources that have one.
#[allow(dead_code)]
pub fn load() -> Option<Vec<Line>> {
    let lines = documents()?.into_iter().filter_map(|(source, doc)| {
        let conf = doc.get("_conf").cloned();
        text_of(&doc).map(|text| Line { source, text, conf })
    });
    Some(lines.collect())
}

/// Every captured event beside each source that reads its data stream, or
/// `None` where `DFE_COMPAT_CORPUS` names no corpus. One that is named and holds
/// nothing panics, so a run that sets it can't pass on nothing.
pub fn documents() -> Option<Vec<(&'static str, Value)>> {
    let root = std::env::var_os("DFE_COMPAT_CORPUS").filter(|root| !root.is_empty())?;
    let root = PathBuf::from(root);
    let mut files = Vec::new();
    capture_files(&root, &mut files);
    files.sort();

    let mut documents = BTreeMap::<String, Vec<Value>>::new();
    for file in files {
        let text = std::fs::read(&file).expect("a capture file");
        let mut capture: Value = serde_json::from_slice(&text).expect("a capture is JSON");
        let named = |member: &str| capture.pointer(member).and_then(Value::as_str);
        if let (Some(package), Some(stream)) = (named("/meta/package"), named("/meta/data_stream"))
        {
            let dataset = format!("{package}.{stream}");
            if let Some(Value::Array(sent)) = capture.get_mut("input").map(Value::take) {
                documents.entry(dataset).or_default().extend(sent);
            }
        }
    }

    let mut by_dataset: Vec<_> = registry::sources()
        .filter_map(|name| registry::dataset(name).map(|d| (d, name)))
        .collect();
    by_dataset.sort_unstable();
    let sent: Vec<_> = by_dataset
        .into_iter()
        .flat_map(|(dataset, source)| {
            let sent = documents.get(dataset).into_iter().flatten();
            sent.map(move |doc| (source, doc.clone()))
        })
        .collect();
    assert!(!sent.is_empty(), "no capture under {}", root.display());
    Some(sent)
}
