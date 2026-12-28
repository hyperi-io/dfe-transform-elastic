// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! Cisco Meraki webhook alerts: the shared secret is checked and never stored.
//!
//! Elastic's own expected output stores it under `cisco_meraki.event.sharedSecret`,
//! where anyone who can read the events can read it.

use dfe_runtime::{Event, Transform, TransformResult};
use dfe_transforms::filebeat::cisco_meraki_events;
use serde_json::{Value, json};

const SECRET: &str = "synthetic-shared-value";

/// One alert as a deployment passes it, with `source.conf`'s secret in `_conf`.
fn alert(sent: Option<Value>, configured: Option<&str>, occurred_at: &str) -> Event {
    let mut event = json!({
        "json": {
            "version": "0.1",
            "deviceSerial": "Q2XX-0000-0001",
            "alertId": "1",
            "alertTypeId": "cellular_up",
            "alertType": "Cellular came up",
            "occurredAt": occurred_at,
        },
    });
    if let Some(sent) = sent {
        event["json"]["sharedSecret"] = sent;
    }
    if let Some(configured) = configured {
        event["_conf"] = json!({ "secret": configured });
    }
    Event::new(event)
}

/// The outcome, and the event as it would be written.
fn run(mut event: Event) -> (TransformResult, String) {
    let outcome = cisco_meraki_events::default::Default
        .transform(&mut event)
        .expect("the transform handles its own failures");
    let written = serde_json::to_string(event.as_value()).expect("json");
    (outcome, written)
}

#[test]
fn an_alert_is_kept_only_when_its_secret_matches_the_configured_one() {
    use TransformResult::{Continue, Drop};
    let configured = Some(SECRET);
    let cases = [
        ("right", Some(json!(SECRET)), configured, Continue),
        ("wrong", Some(json!("someone-else")), configured, Drop),
        (
            "a character short",
            Some(json!(SECRET[1..])),
            configured,
            Drop,
        ),
        (
            "a character short at the end",
            Some(json!(SECRET[..SECRET.len() - 1])),
            configured,
            Drop,
        ),
        (
            "a character over",
            Some(json!(format!("{SECRET}x"))),
            configured,
            Drop,
        ),
        ("absent", None, configured, Drop),
        ("null", Some(Value::Null), configured, Drop),
        ("empty string", Some(json!("")), configured, Drop),
        ("a number", Some(json!(1)), configured, Drop),
        (
            "a list of the right one",
            Some(json!([SECRET])),
            configured,
            Drop,
        ),
        ("sent, nothing configured", Some(json!(SECRET)), None, Drop),
        ("absent, nothing configured", None, None, Continue),
        ("empty, nothing configured", Some(json!("")), None, Continue),
        (
            "sent, an empty one configured",
            Some(json!(SECRET)),
            Some(""),
            Drop,
        ),
        ("absent, an empty one configured", None, Some(""), Continue),
    ];
    let wrong: Vec<_> = cases
        .into_iter()
        .filter_map(|(case, sent, configured, expected)| {
            let (outcome, _) = run(alert(sent, configured, "2026-01-01T00:00:00Z"));
            (outcome != expected).then(|| format!("{case}: {outcome:?}, not {expected:?}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn the_shared_secret_is_never_stored() {
    let cases = [
        ("an alert that parses", "2026-01-01T00:00:00Z", false),
        ("an alert that fails on its date", "not a date", true),
    ];
    for (case, occurred_at, fails) in cases {
        let (outcome, written) = run(alert(Some(json!(SECRET)), Some(SECRET), occurred_at));
        assert_eq!(outcome, TransformResult::Continue, "{case}");
        assert_eq!(
            written.contains("pipeline_error"),
            fails,
            "{case}: {written}"
        );
        assert!(!written.contains(SECRET), "{case} stored the secret");
        assert!(written.contains("cellular_up"), "{case} lost the alert");
    }
}

/// An alert's JSON body, `secret` being the member that holds one.
fn body(secret: &str, note: &str) -> String {
    format!(
        r#"{{"version" : "0.1", {secret} "alertType":"Cellular came up", "alertData":{{"note":"{note}"}}}}"#
    )
}

/// What is stored of a raw copy.
enum Stored {
    /// The text as it came.
    Whole,
    /// This text.
    As(String),
    /// Nothing: it can't be shown free of the secret.
    Dropped,
    /// The text as it came, unless a secret is configured.
    UnlessConfigured,
}

fn raw_bodies() -> Vec<(&'static str, String, Stored)> {
    use Stored::{As, Dropped, UnlessConfigured, Whole};
    let member = |key: &str, value: &str| format!(r#""{key}": "{value}","#);
    let sent = |value: &str| member("sharedSecret", value);
    let hidden = sent("XXXXXXXX");
    let escaped = format!("\\u{:04x}{}", u32::from(SECRET.as_bytes()[0]), &SECRET[1..]);
    let key = "shared\\u0053ecret";
    let plain = body(&sent(SECRET), "up");
    let repeated = member("note", SECRET) + &member("note", "up");
    let nested = format!(r#""alertData": {{{repeated} "id": 1}},"#);
    let deep = format!(r#""deep": {}{},"#, "[".repeat(5000), "]".repeat(5000));
    vec![
        ("the alert", plain.clone(), As(body(&hidden, "up"))),
        (
            "an escaped secret",
            body(&sent(&escaped), "up"),
            As(body(&hidden, "up")),
        ),
        (
            "an escaped key",
            body(&member(key, SECRET), "up"),
            As(body(&member(key, "XXXXXXXX"), "up")),
        ),
        (
            "the key twice",
            body(&(sent("first") + &sent(SECRET)), "up"),
            As(body(&(hidden.clone() + &hidden), "up")),
        ),
        ("no secret", body("", "up"), Whole),
        ("an empty secret", body(&sent(""), "up"), Whole),
        (
            "the key's name in a note",
            body("", "no sharedSecret set"),
            Whole,
        ),
        (
            "the key and a value in a note",
            body("", "sharedSecret=hunter"),
            Dropped,
        ),
        ("the secret again", body(&sent(SECRET), SECRET), Dropped),
        ("it again, escaped", body(&sent(SECRET), &escaped), Dropped),
        (
            "it again, second in a list",
            body(
                &(sent(SECRET) + &format!(r#""list": ["up", "{SECRET}"],"#)),
                "up",
            ),
            Dropped,
        ),
        (
            "it again, as a key",
            body(&(sent(SECRET) + &member(SECRET, "up")), "up"),
            Dropped,
        ),
        (
            "the secret under a repeated key",
            body(&(sent(SECRET) + &repeated), "up"),
            Dropped,
        ),
        (
            "the secret under a repeated key further down",
            body(&(sent(SECRET) + &nested), "up"),
            Dropped,
        ),
        ("an alert too deep to read", body(&deep, "up"), Dropped),
        (
            "an alert in other text",
            format!("POST /hook {plain}"),
            Dropped,
        ),
        ("a list of alerts", format!("[{plain}]"), Dropped),
        (
            "an alert cut short",
            plain[..plain.len() - 1].to_owned(),
            Dropped,
        ),
        (
            "an escape in text that isn't JSON",
            format!("{key} x"),
            Dropped,
        ),
        ("other text", "uplink down".to_owned(), UnlessConfigured),
    ]
}

#[test]
fn the_shared_secret_is_never_stored_in_a_raw_copy() {
    let mut wrong = Vec::new();
    for (case, sent, stored) in raw_bodies() {
        for copies in [
            &["event.original"][..],
            &["message"],
            &["event.original", "message"],
        ] {
            for occurred_at in ["2026-01-01T00:00:00Z", "not a date"] {
                for configured in [None, Some(SECRET)] {
                    let mut event = alert(configured.map(Value::from), configured, occurred_at);
                    for copy in copies {
                        event.set(copy, sent.as_str()).expect("a raw copy");
                    }
                    let tags = json!(["preserve_original_event"]);
                    event.set("tags", tags).expect("tags");
                    let (outcome, written) = run(event);
                    assert_eq!(outcome, TransformResult::Continue, "{case}");
                    let held = Event::new(serde_json::from_str(&written).expect("json"));
                    let expected = match &stored {
                        Stored::Whole => Some(sent.as_str()),
                        Stored::As(text) => Some(text.as_str()),
                        Stored::Dropped => None,
                        Stored::UnlessConfigured => configured.is_none().then_some(sent.as_str()),
                    };
                    let kept: Vec<_> = copies.iter().map(|copy| held.get_str(copy)).collect();
                    let right = kept.iter().all(|kept| *kept == expected);
                    if !right || written.contains(&SECRET[1..]) {
                        wrong.push(format!(
                            "{case} in {copies:?}, {occurred_at}, {configured:?}: {kept:?}"
                        ));
                    }
                }
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "{} wrong:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}
