// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `ti_misp`'s microsecond-to-millisecond trim on the attribute sighting
//! stamps, and the attribute's decay.

use serde_json::Value;

use dfe_core::Event;
use dfe_core::date_formats::iso8601_plus;

use super::Entry;

/// The two stamps the vendor sends in microseconds.
const SIGHTINGS: [&str; 2] = ["misp.attribute.first_seen", "misp.attribute.last_seen"];

/// The `threat_attributes` pipeline's untagged trim: a SIXTEEN-character epoch
/// loses its last three digits.
///
/// The date processor behind this reads milliseconds, so an untrimmed stamp
/// parses a thousand times too far out -- 2020 becomes the year 52101.
fn microseconds_to_milliseconds(event: &mut Event, _params: &Value) {
    for path in SIGHTINGS {
        let Some(stamp) = event.get_str(path) else {
            continue;
        };
        if stamp.chars().count() != 16 {
            continue;
        }
        let trimmed: String = stamp.chars().take(13).collect();
        let _ = event.update(path, trimmed);
    }
}

/// `script-misp_decayed`: whether at least half the decaying models call the
/// attribute decayed, and since when.
///
/// The date is two minutes before ingest, so a job that drops indicators past
/// their date takes this one on its next run.
fn decayed_by_score(event: &mut Event, _params: &Value) {
    let Some(scores) = event.get_array("misp.attribute.decay_score") else {
        return;
    };
    let count = scores
        .iter()
        .filter(|score| score.get("decayed") == Some(&Value::Bool(true)))
        .count();
    let decayed = count * 2 >= scores.len();
    let _ = event.set("misp.attribute.decayed", decayed);
    if !decayed {
        return;
    }
    let since = event
        .get_str("_tmp.event_ingested")
        .and_then(|ingested| iso8601_plus(ingested, 'm', 0, 120));
    if let Some(since) = since {
        let _ = event.set("misp.attribute.decayed_at", since);
    }
}

/// Every `ti_misp` script this module runs.
pub const ENTRIES: &[Entry] = &[
    Entry {
        hash: "c251879607a2bf21fb4980093185015f81bf2490a5544787546735df6fe0ce0d",
        source: "ti_misp",
        name: "microseconds_to_milliseconds",
        run: microseconds_to_milliseconds,
    },
    Entry {
        hash: "fdb09ae59fea4c1e7d57733b484c05c55acb9bc5d3a83f8cf5351d8d062500f7",
        source: "ti_misp",
        name: "decayed_by_score",
        run: decayed_by_score,
    },
];
