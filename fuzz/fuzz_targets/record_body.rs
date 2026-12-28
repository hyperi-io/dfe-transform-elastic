// Project:   dfe-transform-elastic
// File:      fuzz/fuzz_targets/record_body.rs
// Purpose:   Record decode fuzz body, shared by the libFuzzer bin and the stable seed test
// Language:  Rust
//
// License:   BUSL-1.1
// Copyright: (c) 2026 HYPERI PTY LIMITED

//! A consumed payload through the decode, the delivery unwrap, the detector and two transforms
//! that split a sender's `key=value` text.

use std::sync::LazyLock;

use dfe_runtime::Event;
use dfe_transform_elastic::detect::Detector;
use dfe_transform_elastic::envelope::{self, Delivery, Envelope};
use dfe_transform_elastic::pipeline::read_record;
use dfe_transform_elastic::registry::{self, Framing};
use serde_json::json;

/// Every framing a source is registered with, and the datasets whose records are dressed first.
const DELIVERIES: [(Framing, &str); 8] = [
    (Framing::Line, "fortinet.log"),
    (Framing::Rfc5424, "fortinet.log"),
    (Framing::Mixed, "fortinet.log"),
    (Framing::Bsd5424, "fortinet.log"),
    (Framing::Body, "fortinet.log"),
    (Framing::Priority, "fortinet.log"),
    (Framing::Body, "azure.auditlogs"),
    (Framing::Body, "azure.provisioning"),
];

static DETECTOR: LazyLock<Detector> =
    LazyLock::new(|| Detector::new(&[]).expect("the detector table builds"));

/// The payload as a record off the topic, then as the line a syslog sender wrote.
///
/// Returns which of a decoded event, a fetcher's record and each key-value transform read it.
pub fn record(data: &[u8]) -> Vec<bool> {
    let event = read_record(data).and_then(|read| read.event.ok());
    let decoded = event.is_some();
    let fetched = event.is_some_and(|event| deliver(&event) == Envelope::Fetcher);

    // A payload that is not JSON never reaches the header readers, so hand them the bytes as the
    // fields a receiver delivers: whole, and split the way a tagless line can arrive.
    let line = String::from_utf8_lossy(data);
    deliver(&Event::new(
        json!({ "_source": "syslog", "message": &*line }),
    ));
    deliver(&Event::new(json!({ "_source": "syslog", "_raw": &*line })));
    if let Some((first, rest)) = line.split_once(' ') {
        deliver(&Event::new(json!({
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

    let audit = format!("type=USER_CMD msg=audit(1772494200.123:42): {line}");
    vec![
        decoded,
        fetched,
        transform("filebeat.fortinet.default", &line, "fortinet.firewall"),
        transform("filebeat.auditd_log.default", &audit, "auditd.log.devname"),
    ]
}

/// The event through every delivery the service can resolve for it, and the detector.
fn deliver(event: &Event) -> Envelope {
    let detected = envelope::detect(event);
    for (framing, dataset) in DELIVERIES {
        let mut unwrapped = event.clone();
        let delivery = Delivery {
            envelope: detected.family,
            variant: detected.variant.clone(),
            framing,
            dataset,
        };
        let _ = delivery.apply(&mut unwrapped);
        std::hint::black_box(unwrapped);
    }
    let mut scratch = String::new();
    std::hint::black_box(DETECTOR.detect_event(event, &mut scratch));
    detected.family
}

/// Whether a shipped transform read `field` out of `message`.
fn transform(source: &str, message: &str, field: &str) -> bool {
    let transform = registry::lookup(source).expect("a registered source");
    let mut event = Event::new(json!({ "message": message }));
    let _ = transform.transform(&mut event);
    event.has_value(field)
}
