// Project:   dfe-transform-elastic
// File:      fuzz/fuzz_targets/record_body.rs
// Purpose:   Record decode fuzz body, shared by the libFuzzer bin and the stable seed test
// Language:  Rust
//
// License:   BUSL-1.1
// Copyright: (c) 2026 HYPERI PTY LIMITED

//! A consumed payload through the decode, the envelope unwrap and the detector.

use std::sync::LazyLock;

use dfe_runtime::Event;
use dfe_transform_elastic::detect::Detector;
use dfe_transform_elastic::envelope;
use dfe_transform_elastic::pipeline::parse_batch;
use dfe_transform_elastic::registry::Framing;
use serde_json::json;

/// Events of one payload that are unwrapped, so one input stays quick.
const EVENTS_PER_PAYLOAD: usize = 16;

static DETECTOR: LazyLock<Detector> =
    LazyLock::new(|| Detector::new(&[]).expect("the detector table builds"));

/// The payload as a record off the topic, then as the line a syslog sender wrote.
pub fn record(data: &[u8]) {
    let (events, _) = parse_batch(data);
    for event in events.into_iter().take(EVENTS_PER_PAYLOAD) {
        unwrap(&event);
    }

    // A payload that is not JSON never reaches the header readers, so hand them the bytes as the
    // fields a receiver delivers: whole, and split the way a tagless line can arrive.
    let line = String::from_utf8_lossy(data);
    unwrap(&Event::new(
        json!({ "_source": "syslog", "message": &*line }),
    ));
    unwrap(&Event::new(json!({ "_source": "syslog", "_raw": &*line })));
    if let Some((first, rest)) = line.split_once(' ') {
        unwrap(&Event::new(json!({
            "_source": "syslog",
            "appname": first,
            "procid": first,
            "message": rest,
            "facility": rest,
            "severity": first,
            "timestamp": first,
            "hostname": first,
        })));
    }
}

fn unwrap(event: &Event) {
    let detected = envelope::detect(event);
    for framing in [Framing::Line, Framing::Body] {
        let mut unwrapped = event.clone();
        let _ = detected
            .family
            .unwrap_into_beats(&mut unwrapped, Some(framing), &detected.variant);
        std::hint::black_box(unwrapped);
    }
    let mut scratch = String::new();
    std::hint::black_box(DETECTOR.detect_event(event, &mut scratch));
}
