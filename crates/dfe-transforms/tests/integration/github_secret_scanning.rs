// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! GitHub secret scanning: with `hide_secret` set, no part of the leaked secret is stored.

use dfe_runtime::{Event, Transform, TransformResult};
use dfe_transforms::filebeat::github_secret_scanning;
use serde_json::{Value, json};

/// The event one alert leaves as, serialised the way it would be written.
fn written(message: &str, tags: &[&str]) -> String {
    stored(json!({ "message": message, "tags": tags }))
}

fn stored(event: Value) -> String {
    let mut event = Event::new(event);
    let outcome = github_secret_scanning::default::Default
        .transform(&mut event)
        .expect("the transform handles its own failures");
    assert_eq!(outcome, TransformResult::Continue);
    serde_json::to_string(event.as_value()).expect("json")
}

fn alert(secret: &str, updated_at: &str) -> String {
    json!({
        "number": 7, "created_at": "2026-01-01T00:00:00Z", "updated_at": updated_at,
        "secret_type": "example_token", "secret": secret,
    })
    .to_string()
}

#[test]
fn hide_secret_leaves_no_copy_of_the_secret() {
    const LONG: &str = "synthetic-example-value";
    let good = "2026-01-01T00:05:00Z";
    let cases = [
        ("a long one", alert(LONG, good), LONG, false),
        ("a short one", alert("abQ9", good), "abQ9", false),
        (
            "a quoted one",
            alert("syn\"thetic\nvalue", good),
            "thetic",
            false,
        ),
        (
            "an alert that fails on its date",
            alert(LONG, "noon"),
            LONG,
            true,
        ),
        (
            "an alert that is not JSON",
            format!("{{\"secret\":\"{LONG}\""),
            LONG,
            true,
        ),
        (
            "an alert in an array",
            format!("[{}]", alert(LONG, good)),
            LONG,
            true,
        ),
        (
            "an alert in a string",
            json!(alert(LONG, good)).to_string(),
            LONG,
            true,
        ),
    ];
    for (case, message, secret, fails) in cases {
        let stored = written(&message, &["preserve_original_event", "hide_secret"]);
        assert!(!stored.contains(secret), "{case} stored it: {stored}");
        assert_eq!(stored.contains("pipeline_error"), fails, "{case}: {stored}");
    }
    let both = stored(json!({
        "message": alert(LONG, good), "event": { "original": alert(LONG, good) },
        "tags": ["preserve_original_event", "hide_secret"],
    }));
    assert!(!both.contains(LONG), "a second copy stored it: {both}");
}

#[test]
fn a_secret_nobody_asked_to_hide_is_kept() {
    let message = alert("synthetic-example-value", "2026-01-01T00:05:00Z");
    let stored = written(&message, &["preserve_original_event"]);
    assert!(
        stored.contains("\"secret\":\"synthetic-example-value\""),
        "{stored}"
    );
}
