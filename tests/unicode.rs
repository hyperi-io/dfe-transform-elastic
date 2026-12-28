// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! Unicode resilience of the batch pipeline.
//!
//! This service eats arbitrary log data -- Windows event logs, syslog, cloud
//! audit trails -- so non-English text and outright invalid bytes are the
//! normal case, not the edge case. A panic here is a pod restart and a stalled
//! partition, and silent mangling is worse: it corrupts the normalised output
//! everything downstream trusts.
//!
//! The rules under test:
//!
//! 1. Nothing panics, whatever the bytes.
//! 2. Valid non-ASCII text survives a round trip byte-for-byte.
//! 3. Invalid UTF-8 costs a replacement character, never a record.

// A test asserts by panicking; the workspace lints ban that in library code.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use dfe_runtime::Event;
use dfe_transform_elastic::pipeline::{Read, read_record, serialise_events, transform_batch};
use dfe_transform_elastic::registry;

/// Scripts, combining marks, emoji, RTL, and the codepoints that break naive
/// case-folding and byte slicing.
const SAMPLES: &[(&str, &str)] = &[
    ("latin-1 supplement", "Ä Ö Ü ß é à ç"),
    ("cjk", "日本語のログメッセージ"),
    ("korean", "한국어 로그"),
    ("cyrillic", "Сообщение журнала"),
    ("greek", "Μήνυμα καταγραφής"),
    ("arabic rtl", "رسالة السجل"),
    ("hebrew rtl", "הודעת יומן"),
    ("thai no-spaces", "ข้อความบันทึก"),
    ("devanagari", "लॉग संदेश"),
    ("emoji with zwj", "alert \u{1F468}\u{200D}\u{1F4BB} fired"),
    ("combining marks", "e\u{0301}e\u{0301}e\u{0301} accented"),
    (
        "turkish dotted i",
        "\u{0130}stanbul \u{0131}\u{015F}\u{0131}k",
    ),
    ("german sharp s", "STRASSE stra\u{00DF}e"),
    ("astral plane", "\u{1D400}\u{1D401}\u{1D402} maths"),
    ("bom in the middle", "before\u{FEFF}after"),
    ("zero width", "a\u{200B}b\u{200C}c\u{200D}d"),
    ("nbsp", "a\u{00A0}b"),
];

/// The event a record holds, and whether bytes in it were replaced.
fn read(payload: &[u8]) -> (Event, bool) {
    let Read { event, lossy } = read_record(payload).expect("a record");
    (event.expect("valid JSON must parse"), lossy)
}

/// `{field: value}` out of a record, and back through the serialiser.
fn round_trip(label: &str, field: &str, value: &str) -> Event {
    let payload = serde_json::json!({ field: value }).to_string();
    let (event, lossy) = read(payload.as_bytes());
    assert!(!lossy, "{label}: valid UTF-8 must not decode lossily");
    let (payloads, _) = serialise_events(&[event], usize::MAX);
    assert_eq!(payloads.len(), 1, "{label}: serialise dropped it");
    read(&payloads[0]).0
}

/// Transform `document` and say the one event was counted and what came of it
/// serialises.
fn sweep(source: &str, label: &str, document: &serde_json::Value) {
    let transform = registry::lookup(source).expect("registered source resolves");
    let (event, _) = read(document.to_string().as_bytes());
    let (out, outcome) = transform_batch(transform, vec![event]);
    assert_eq!(outcome.total(), 1, "{source} / {label}: event vanished");
    let (_, serialised) = serialise_events(&out, usize::MAX);
    assert_eq!(
        serialised.failed, 0,
        "{source} / {label}: output does not serialise"
    );
}

#[test]
fn every_sample_survives_a_round_trip_unchanged() {
    for (label, sample) in SAMPLES {
        let back = round_trip(label, "message", sample);
        let value = back
            .get_str("message")
            .unwrap_or_else(|| panic!("{label}: message field missing after round trip"));
        assert_eq!(value, *sample, "{label}: text changed in transit");
    }
}

/// Field NAMES arrive from upstream too -- a Windows event log can key on a
/// localised field name, and the path splitter must not choke on it.
#[test]
fn non_ascii_field_names_survive_a_round_trip() {
    for (label, sample) in SAMPLES {
        // Dots are path separators in this event model, so a sample containing
        // one would legitimately nest. None of these do.
        assert!(!sample.contains('.'), "{label}: sample would nest");

        assert_eq!(
            round_trip(label, sample, "value").get_str(sample),
            Some("value"),
            "{label}: field name changed in transit"
        );
    }
}

/// A lone 0x80..0xFF byte is what a latin-1 log line looks like once it
/// reaches Kafka. It must cost a replacement character, not the record.
#[test]
fn invalid_utf8_costs_a_replacement_not_the_record() {
    // {"message":"caf<0xE9>"} -- latin-1 e-acute, invalid as UTF-8.
    let mut payload = b"{\"message\":\"caf".to_vec();
    payload.push(0xE9);
    payload.extend_from_slice(b"\"}");

    let (event, lossy) = read(&payload);
    assert!(lossy, "the substitution must be visible in the count");

    let message = event.get_str("message").expect("message survives");
    assert!(
        message.starts_with("caf"),
        "the decodable prefix must survive: {message:?}"
    );
    assert!(
        message.contains('\u{FFFD}'),
        "the undecodable byte must show as U+FFFD: {message:?}"
    );
}

/// A truncated multibyte sequence at the end of a payload is what a
/// byte-sliced upstream buffer produces.
#[test]
fn truncated_multibyte_sequence_does_not_fail_the_payload() {
    let mut payload = b"{\"message\":\"\xe6\x97\xa5\xe6\x9c".to_vec();
    payload.extend_from_slice(b"\"}");

    assert!(read(&payload).1, "read, with the codepoint replaced");
}

/// Every registered transform, fed non-ASCII text in the fields it is most
/// likely to slice: `message`, and the identity fields the dissect
/// code splits on a delimiter.
///
/// A transform may drop or error -- neither is a failure here. The only
/// failure is a panic, which in production takes the pod and stalls the
/// partition.
#[test]
fn no_transform_panics_on_non_ascii_input() {
    dfe_runtime::testutil::on_a_deep_stack(non_ascii_input_sweep);
}

fn non_ascii_input_sweep() {
    for source in registry::sources() {
        for (label, sample) in SAMPLES {
            // Fields chosen because the transforms split, slice or case-fold
            // them: message text, a domain-prefixed user, an email-shaped
            // value, and a URL.
            let event = serde_json::json!({
                "message": sample,
                "event": { "original": sample, "action": sample, "code": sample },
                "user": { "name": format!("DOMAIN\\{sample}"), "email": format!("{sample}@{sample}.example") },
                "url": { "original": format!("https://{sample}.example/{sample}?q={sample}") },
                "source": { "ip": "10.0.0.1", "address": sample },
                "host": { "name": sample, "hostname": sample },
                "process": { "command_line": format!("C:\\{sample}\\{sample}.exe --flag {sample}") },
                "winlog": { "event_data": { sample.to_string(): sample } },
                "tags": [sample, sample],
            });

            sweep(source, label, &event);
        }
    }
}

/// The same sweep over degenerate DOCUMENTS rather than degenerate values.
///
/// The two sweeps above always hand a transform a fully-populated structure
/// and vary only the strings inside it, so a field being ABSENT, the document
/// being empty, or a field being explicitly null is never exercised -- and an
/// explicit null is a shape several pipelines write themselves, which is why
/// `Event::has_value` exists.
#[test]
fn no_transform_panics_on_a_degenerate_document() {
    dfe_runtime::testutil::on_a_deep_stack(degenerate_document_sweep);
}

fn degenerate_document_sweep() {
    let documents = [
        ("empty", serde_json::json!({})),
        ("minimal message", serde_json::json!({ "message": "{}" })),
        (
            "null fields",
            serde_json::json!({ "message": null, "event": null }),
        ),
    ];

    for source in registry::sources() {
        for (label, document) in &documents {
            sweep(source, label, document);
        }
    }
}

/// The same sweep with the fields EMPTY and with lone surrogual escapes and
/// control characters, which is what a truncated upstream buffer produces.
#[test]
fn no_transform_panics_on_degenerate_input() {
    dfe_runtime::testutil::on_a_deep_stack(degenerate_input_sweep);
}

fn degenerate_input_sweep() {
    let degenerate = [
        ("empty", ""),
        ("single space", " "),
        ("lone backslash", "\\"),
        ("trailing backslash", "domain\\"),
        ("leading backslash", "\\user"),
        ("only separators", "\\\\\\"),
        ("replacement char", "\u{FFFD}"),
        ("nul-ish escape", "a\u{0000}b"),
        ("del", "a\u{007F}b"),
        ("combining only", "\u{0301}\u{0301}"),
        ("bare at", "@"),
        ("dot only", "\u{FF0E}"),
    ];

    for source in registry::sources() {
        for (label, sample) in degenerate {
            let event = serde_json::json!({
                "message": sample,
                "event": { "original": sample, "action": sample },
                "user": { "name": sample, "email": sample },
                "url": { "original": sample },
                "host": { "name": sample },
                "process": { "command_line": sample },
            });

            sweep(source, label, &event);
        }
    }
}
