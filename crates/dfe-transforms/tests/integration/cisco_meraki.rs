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

/// Each body as it arrives and as it is stored, `None` where it can't be kept.
fn raw_bodies() -> Vec<(&'static str, String, Option<String>)> {
    let member = |key: &str, value: &str| format!(r#""{key}": "{value}","#);
    let sent = |value: &str| member("sharedSecret", value);
    let hidden = sent("XXXXXXXX");
    let escaped = format!("\\u{:04x}{}", u32::from(SECRET.as_bytes()[0]), &SECRET[1..]);
    let key = "shared\\u0053ecret";
    let plain = body(&sent(SECRET), "up");
    let same = |body: String| (body.clone(), Some(body));
    let (none, none_kept) = same(body("", "up"));
    let (empty, empty_kept) = same(body(&sent(""), "up"));
    vec![
        ("the alert", plain.clone(), Some(body(&hidden, "up"))),
        (
            "an escaped secret",
            body(&sent(&escaped), "up"),
            Some(body(&hidden, "up")),
        ),
        (
            "an escaped key",
            body(&member(key, SECRET), "up"),
            Some(body(&member(key, "XXXXXXXX"), "up")),
        ),
        (
            "the key twice",
            body(&(sent("first") + &sent(SECRET)), "up"),
            Some(body(&(hidden.clone() + &hidden), "up")),
        ),
        ("no secret", none, none_kept),
        ("an empty secret", empty, empty_kept),
        ("the secret again", body(&sent(SECRET), SECRET), None),
        (
            "an alert in other text",
            format!("POST /hook {plain}"),
            None,
        ),
        ("a list of alerts", format!("[{plain}]"), None),
        (
            "an alert cut short",
            plain[..plain.len() - 1].to_owned(),
            None,
        ),
    ]
}

#[test]
fn the_shared_secret_is_never_stored_in_a_raw_copy() {
    let mut wrong = Vec::new();
    for (case, sent, stored) in raw_bodies() {
        for copy in ["event.original", "message"] {
            for occurred_at in ["2026-01-01T00:00:00Z", "not a date"] {
                for configured in [None, Some(SECRET)] {
                    let mut event = alert(configured.map(Value::from), configured, occurred_at);
                    event.set(copy, sent.as_str()).expect("a raw copy");
                    let tags = json!(["preserve_original_event"]);
                    event.set("tags", tags).expect("tags");
                    let (outcome, written) = run(event);
                    assert_eq!(outcome, TransformResult::Continue, "{case}");
                    let held = Event::new(serde_json::from_str(&written).expect("json"));
                    let kept = held.get_str(copy);
                    if kept != stored.as_deref() || written.contains(&SECRET[1..]) {
                        wrong.push(format!(
                            "{case} in {copy}, {occurred_at}, {configured:?}: {kept:?}"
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
