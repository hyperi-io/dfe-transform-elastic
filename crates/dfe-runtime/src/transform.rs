// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! Transform trait and `TransformResult`.
//!
//! Every transform module implements the `Transform` trait.

use serde_json::Value;

use crate::error::Result;
use crate::event::Event;

/// Outcome of a transform: continue processing or drop the event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransformResult {
    /// Pass the event to the next transform in the chain.
    Continue,
    /// Drop the event entirely (e.g., `drop` processor).
    Drop,
}

/// A single transform step applied to an event.
///
/// Object-safe, so the registry holds every source's transform as `&dyn Transform`.
pub trait Transform: Send + Sync {
    /// Human-readable name for error context (e.g., "set", "grok").
    fn name(&self) -> &str;

    /// Apply this transform to an event.
    fn transform(&self, event: &mut Event) -> Result<TransformResult>;
}

/// The `tags` value that keeps `event.original` on an event.
///
/// Elastic's own opt-in: a user sets it in the integration, and the pipelines
/// add it themselves when they fail.
pub const PRESERVE_ORIGINAL_EVENT: &str = "preserve_original_event";

/// What [`settle_original`] did with an event's `event.original`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Original {
    /// Left as it was: the event is tagged [`PRESERVE_ORIGINAL_EVENT`], or
    /// there was no `event.original` to settle.
    Kept,
    /// Removed, because `message` still holds the line.
    Removed,
    /// Moved back to `message`, because the transform had taken `message` out
    /// and `event.original` held the only copy.
    Restored,
}

/// A field a transform writes whatever the line said, or the shipper wrote
/// before the transform ran.
enum Envelope {
    /// This field, and everything under it.
    Field,
    /// Only the named fields under this one.
    Within(&'static [(&'static str, Envelope)]),
}

/// The fields that don't show the body of a line was read, down the tree.
///
/// An event holding nothing else is a shell. The entries are the fields the
/// shells of `tests/original.rs` carry, the wrapper an Elastic Agent or the
/// receiver puts around a line, what a syslog header says of its sender
/// (`host`, `process`, `observer.hostname`, `log.level`, `event.severity`), what
/// is derived from other fields (`related`) and the timestamp defaults
/// (`event.created` and the `*_time` entries). What a priority says (`log.syslog`) is header too. Any
/// key starting with `_` is internal as well.
const ENVELOPE: &[(&str, Envelope)] = &[
    ("@timestamp", Envelope::Field),
    ("agent", Envelope::Field),
    ("data_stream", Envelope::Field),
    ("ecs", Envelope::Field),
    ("elastic_agent", Envelope::Field),
    ("input", Envelope::Field),
    ("tags", Envelope::Field),
    (
        "event",
        Envelope::Within(&[
            ("action", Envelope::Field),
            ("agent_id_status", Envelope::Field),
            ("category", Envelope::Field),
            ("created", Envelope::Field),
            ("dataset", Envelope::Field),
            ("ingested", Envelope::Field),
            ("kind", Envelope::Field),
            ("module", Envelope::Field),
            ("original", Envelope::Field),
            ("outcome", Envelope::Field),
            ("provider", Envelope::Field),
            ("reference", Envelope::Field),
            ("severity", Envelope::Field),
            ("timezone", Envelope::Field),
            ("type", Envelope::Field),
        ]),
    ),
    (
        "cloud",
        Envelope::Within(&[
            ("provider", Envelope::Field),
            ("service", Envelope::Within(&[("name", Envelope::Field)])),
        ]),
    ),
    ("error", Envelope::Within(&[("message", Envelope::Field)])),
    // Scratch a pipeline tells its line formats apart by.
    ("first_char", Envelope::Field),
    (
        "log",
        Envelope::Within(&[
            ("file", Envelope::Field),
            ("level", Envelope::Field),
            ("offset", Envelope::Field),
            (
                "syslog",
                Envelope::Within(&[
                    ("facility", Envelope::Field),
                    ("priority", Envelope::Field),
                    ("severity", Envelope::Field),
                ]),
            ),
            ("source", Envelope::Field),
        ]),
    ),
    (
        "host",
        Envelope::Within(&[("hostname", Envelope::Field), ("name", Envelope::Field)]),
    ),
    (
        "process",
        Envelope::Within(&[("name", Envelope::Field), ("pid", Envelope::Field)]),
    ),
    ("related", Envelope::Field),
    (
        "fortimanager",
        Envelope::Within(&[(
            "log",
            Envelope::Within(&[("priority_number", Envelope::Field)]),
        )]),
    ),
    ("fileset", Envelope::Field),
    ("service", Envelope::Within(&[("type", Envelope::Field)])),
    (
        "email",
        Envelope::Within(&[("delivery_timestamp", Envelope::Field)]),
    ),
    (
        "nagios_xi",
        Envelope::Within(&[
            (
                "event",
                Envelope::Within(&[("entry_time", Envelope::Field)]),
            ),
            (
                "host",
                Envelope::Within(&[("status_update_time", Envelope::Field)]),
            ),
            (
                "service",
                Envelope::Within(&[("status_update_time", Envelope::Field)]),
            ),
        ]),
    ),
    (
        "observer",
        Envelope::Within(&[
            ("hostname", Envelope::Field),
            ("product", Envelope::Field),
            ("type", Envelope::Field),
            ("vendor", Envelope::Field),
        ]),
    ),
    (
        "network",
        Envelope::Within(&[("protocol", Envelope::Field)]),
    ),
    (
        "result",
        Envelope::Within(&[("evaluation", Envelope::Field)]),
    ),
    (
        "threat",
        Envelope::Within(&[
            ("feed", Envelope::Within(&[("name", Envelope::Field)])),
            (
                "indicator",
                Envelope::Within(&[(
                    "marking",
                    Envelope::Within(&[("tlp_version", Envelope::Field)]),
                )]),
            ),
        ]),
    ),
    (
        "vulnerability",
        Envelope::Within(&[
            ("classification", Envelope::Field),
            ("enumeration", Envelope::Field),
            ("scanner", Envelope::Within(&[("vendor", Envelope::Field)])),
        ]),
    ),
    (
        "aws",
        Envelope::Within(&[(
            "bedrock_agentcore",
            Envelope::Within(&[
                ("operation_name", Envelope::Field),
                ("provider_name", Envelope::Field),
                (
                    "gateway",
                    Envelope::Within(&[
                        ("operation_name", Envelope::Field),
                        ("provider_name", Envelope::Field),
                    ]),
                ),
                (
                    "memory",
                    Envelope::Within(&[
                        ("operation_name", Envelope::Field),
                        ("provider_name", Envelope::Field),
                    ]),
                ),
            ]),
        )]),
    ),
    (
        "carbon_black_cloud",
        Envelope::Within(&[("alert", Envelope::Within(&[("category", Envelope::Field)]))]),
    ),
    (
        "tenable_sc",
        Envelope::Within(&[
            (
                "plugin",
                Envelope::Within(&[
                    ("is_patch_modified", Envelope::Field),
                    ("is_patch_published", Envelope::Field),
                    ("is_plugin_modified", Envelope::Field),
                    ("is_plugin_published", Envelope::Field),
                    ("is_vulnerability_published", Envelope::Field),
                ]),
            ),
            (
                "vulnerability",
                Envelope::Within(&[
                    ("is_vulnerability_published", Envelope::Field),
                    (
                        "patch",
                        Envelope::Within(&[("is_published", Envelope::Field)]),
                    ),
                    (
                        "plugin",
                        Envelope::Within(&[
                            ("is_modified", Envelope::Field),
                            ("is_published", Envelope::Field),
                        ]),
                    ),
                ]),
            ),
        ]),
    ),
    (
        "infoblox_threat_defense",
        Envelope::Within(&[("event", Envelope::Within(&[("created", Envelope::Field)]))]),
    ),
];

/// A value that says nothing: null, an empty string, an empty list or object.
fn is_blank(value: &Value) -> bool {
    match value {
        Value::Null => true,
        Value::String(text) => text.is_empty(),
        Value::Array(items) => items.is_empty(),
        Value::Object(fields) => fields.values().all(is_blank),
        _ => false,
    }
}

/// Whether the object `fields` holds anything the `names` list does not cover.
fn holds_content(fields: &serde_json::Map<String, Value>, names: &[(&str, Envelope)]) -> bool {
    fields.iter().any(|(key, child)| {
        if is_blank(child) {
            return false;
        }
        match names.iter().find(|(name, _)| name == key) {
            None => true,
            Some((_, Envelope::Field)) => false,
            Some((_, Envelope::Within(inner))) => match child {
                Value::Object(fields) => holds_content(fields, inner),
                _ => true,
            },
        }
    })
}

/// Whether a top-level field is content: outside [`ENVELOPE`], not internal and not blank.
fn is_content(key: &str, child: &Value) -> bool {
    if key.starts_with('_') || is_blank(child) {
        return false;
    }
    match ENVELOPE.iter().find(|(name, _)| *name == key) {
        None => true,
        Some((_, Envelope::Field)) => false,
        Some((_, Envelope::Within(inner))) => match child {
            Value::Object(fields) => holds_content(fields, inner),
            _ => true,
        },
    }
}

/// How many of a sender's own fields [`Sent`] tells apart.
const SENT_FIELDS: usize = 16;

/// The top-level fields that held content before a pipeline ran, as hashes of their names.
///
/// A field the sender put beside a line says nothing about whether the line was parsed.
/// Past `SENT_FIELDS` of them none can be told from the sender's, so the line is kept.
/// Allocates nothing.
#[derive(Debug, Clone, Copy, Default)]
pub struct Sent {
    names: [u64; SENT_FIELDS],
    count: usize,
    /// The hash of the `error.message` it held, which is no failure of the pipeline's.
    error: Option<u64>,
    /// Whether it held an `event.original` of its own.
    original: bool,
    /// Whether that copy was not its `message`.
    differs: bool,
}

impl Sent {
    /// Mark the fields `event` holds before its pipeline runs.
    #[must_use]
    pub fn mark(event: &Event) -> Self {
        let mut sent = Self::default();
        let Value::Object(fields) = event.as_value() else {
            return sent;
        };
        sent.error = error_hash(event.as_value());
        let own = said(event.as_value(), "event", "original");
        sent.original = own.is_some();
        sent.differs = own.is_some_and(|own| event.as_value().get("message") != Some(own));
        for (key, child) in fields {
            // `message` is the line, so it counts whoever wrote it.
            if key != "message" && is_content(key, child) {
                if let Some(slot) = sent.names.get_mut(sent.count) {
                    *slot = name_hash(key);
                }
                sent.count += 1;
            }
        }
        sent
    }

    fn holds(&self, key: &str) -> bool {
        match self.names.get(..self.count) {
            Some([]) => false,
            Some(names) => names.contains(&name_hash(key)),
            None => key != "message",
        }
    }
}

/// The value at `field` under `object`, where it says anything. A direct lookup,
/// because it runs on every event and a path is split to be read.
fn said<'a>(value: &'a Value, object: &str, field: &str) -> Option<&'a Value> {
    value.get(object)?.get(field).filter(|held| !is_blank(held))
}

/// FNV-1a, because two names that collide only keep a line that could have gone.
fn name_hash(key: &str) -> u64 {
    key.bytes().fold(0xcbf2_9ce4_8422_2325, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// Whether the pipeline added a field of content, or `message` holds the line.
///
/// One pass over the top-level keys that stops at the first such field.
/// Allocates nothing.
fn is_parsed(event: &Event, sent: &Sent) -> bool {
    let Value::Object(fields) = event.as_value() else {
        return true;
    };
    fields
        .iter()
        .any(|(key, child)| is_content(key, child) && !sent.holds(key))
}

/// Whether the event holds a field of content at all.
#[must_use]
pub fn keeps_content(event: &Event) -> bool {
    is_parsed(event, &Sent::default())
}

/// The hash of what `error.message` says.
fn error_hash(value: &Value) -> Option<u64> {
    said(value, "error", "message").map(|error| name_hash(&error.to_string()))
}

/// Leave the event holding the vendor line, once where the pipeline read it.
///
/// Most generated transforms copy `message` to `event.original` and keep both,
/// or move `message` there. Elastic keeps the copy, but the suite's default
/// output is the extracted JSON alone. `line` is `message` as the pipeline was
/// given it, and empty where there was none.
///
/// - Parsed: `event.original` is a second copy and is removed, unless the event
///   is tagged [`PRESERVE_ORIGINAL_EVENT`]. Parsed is `message` set, or a field
///   of content the sender did not send, with no `error.message` of the pipeline's.
/// - Otherwise the event has to hold all of the line, in `message` or
///   `event.original`. Where neither does, it is written to `message`, or to
///   `event.original` beside what a failed pipeline left in `message`.
/// - An `event.original` the sender sent is never written over here. A parsed event loses
///   it with any other copy, unless tagged, as under Elastic's pipelines.
///
/// Allocates nothing where the event parsed.
pub fn settle_original(event: &mut Event, sent: &Sent, line: &str) -> Original {
    let preserved = match event.get("tags") {
        Some(Value::Array(tags)) => tags
            .iter()
            .any(|tag| tag.as_str() == Some(PRESERVE_ORIGINAL_EVENT)),
        Some(Value::String(tag)) => tag == PRESERVE_ORIGINAL_EVENT,
        _ => false,
    };
    let error = error_hash(event.as_value());
    let failed = error.is_some() && error != sent.error;
    let parsed = !failed && is_parsed(event, sent);
    // Some pipelines read the sender's copy and drop `message`, which leaves the line nowhere.
    if parsed
        && sent.differs
        && !line.is_empty()
        && event.as_value().get("message").is_none_or(is_blank)
        && event.set("message", line).is_ok()
    {
        if !preserved {
            event.remove("event.original");
        }
        return Original::Restored;
    }
    if parsed && !preserved {
        event.remove("event.original");
        return Original::Removed;
    }
    let original = said(event.as_value(), "event", "original");
    let has_original = original.is_some();
    if parsed && has_original {
        return Original::Kept;
    }
    let original_is_line = original.and_then(Value::as_str) == Some(line);
    let message = event
        .as_value()
        .get("message")
        .filter(|held| !is_blank(held));
    let has_message = message.is_some();
    let message_is_line = message.and_then(Value::as_str) == Some(line);
    if !line.is_empty() {
        if message_is_line {
            if preserved || sent.original {
                return Original::Kept;
            }
            event.remove("event.original");
            return Original::Removed;
        }
        if !original_is_line {
            if has_message {
                if failed {
                    let beside = if sent.original {
                        "message"
                    } else {
                        "event.original"
                    };
                    // Fails only where `event` is not an object, which holds nothing.
                    let _ = event.set(beside, line);
                }
                return Original::Kept;
            }
            // A preserved event with no copy keeps the line where the tag says.
            if preserved && !has_original {
                let _ = event.set("event.original", line);
                return Original::Kept;
            }
            if !preserved && !sent.original {
                event.remove("event.original");
            }
            return match event.set("message", line) {
                Ok(()) => Original::Restored,
                Err(_) => Original::Kept,
            };
        }
    }
    // The line is in `event.original`, or there was none to copy.
    if !has_message
        && !preserved
        && has_original
        && event.rename_over("event.original", "message").is_ok()
    {
        return Original::Restored;
    }
    Original::Kept
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use serde_json::json;

    struct SetField {
        path: &'static str,
        value: &'static str,
    }

    impl Transform for SetField {
        fn name(&self) -> &'static str {
            "set"
        }

        fn transform(&self, event: &mut Event) -> Result<TransformResult> {
            event.set(self.path, self.value)?;
            Ok(TransformResult::Continue)
        }
    }

    #[test]
    fn single_transform() {
        let mut event = Event::new(json!({}));
        let t = SetField {
            path: "event.kind",
            value: "event",
        };
        let result = t.transform(&mut event).unwrap();
        assert_eq!(result, TransformResult::Continue);
        assert_eq!(event.get_str("event.kind"), Some("event"));
    }

    #[test]
    fn a_field_the_sender_sent_never_costs_the_line() {
        let many: serde_json::Map<String, Value> = (0..=SENT_FIELDS)
            .map(|at| (format!("field_{at}"), json!("x")))
            .collect();
        let few = json!({"source": "x", "labels": {"a": "b"}});
        for (sent, told_apart) in [(few, true), (Value::Object(many), false)] {
            let mut event = Event::new(sent.clone());
            let marked = Sent::mark(&event);
            event.set("event.original", "vendor line").unwrap();
            let mut parsed = event.clone();
            assert_eq!(settle_original(&mut event, &marked, ""), Original::Restored);
            assert_eq!(event.get_str("message"), Some("vendor line"), "{sent}");
            // Past the limit nothing is told apart, so the line stays.
            parsed.set("observer.ip", "192.0.2.1").unwrap();
            let outcome = if told_apart {
                Original::Removed
            } else {
                Original::Restored
            };
            assert_eq!(settle_original(&mut parsed, &marked, ""), outcome, "{sent}");
        }
    }

    #[test]
    fn a_line_the_pipeline_removed_or_failed_on_stays() {
        let line = "vendor line";
        let cases = [
            // (name, document, outcome, message after, event.original after)
            (
                "a header read and its body dropped",
                json!({
                    "host": {"hostname": "fw1"},
                    "observer": {"hostname": "fw1"},
                    "process": {"name": "sshd", "pid": 7},
                    "log": {"level": "debug"},
                    "related": {"hosts": ["fw1"]},
                    "event": {"severity": 7, "original": line},
                }),
                Original::Restored,
                Some(line),
                None,
            ),
            (
                "the original left null",
                json!({"event": {"original": null}}),
                Original::Restored,
                Some(line),
                None,
            ),
            (
                "the original left blank",
                json!({"event": {"original": ""}}),
                Original::Restored,
                Some(line),
                None,
            ),
            (
                "both copies removed",
                json!({"event": {"kind": "event"}}),
                Original::Restored,
                Some(line),
                None,
            ),
            (
                "failed with fields read",
                json!({"source": {"ip": "192.0.2.1"}, "error": {"message": "x"}, "event": {"original": line}}),
                Original::Restored,
                Some(line),
                None,
            ),
            (
                "failed with part of the line left",
                json!({"message": "line", "error": {"message": "x"}}),
                Original::Kept,
                Some("line"),
                Some(line),
            ),
            (
                "failed with the whole line left",
                json!({"message": line, "error": {"message": "x"}, "event": {"original": line}}),
                Original::Removed,
                Some(line),
                None,
            ),
            (
                "kept by tag but removed",
                json!({"tags": [PRESERVE_ORIGINAL_EVENT], "event": {"kind": "event"}}),
                Original::Kept,
                None,
                Some(line),
            ),
        ];
        for (name, doc, outcome, message, original) in cases {
            let mut event = Event::new(doc);
            assert_eq!(
                settle_original(&mut event, &Sent::default(), line),
                outcome,
                "{name}"
            );
            assert_eq!(event.get_str("message"), message, "{name}: message");
            assert_eq!(
                event.get_str("event.original"),
                original,
                "{name}: original"
            );
        }
    }

    #[test]
    fn what_the_sender_sent_is_no_sign_of_the_pipeline() {
        let line = "vendor line";
        let sent =
            json!({"message": line, "event": {"original": "theirs"}, "error": {"message": "x"}});
        let marked = Sent::mark(&Event::new(sent));

        let mut shell =
            Event::new(json!({"event": {"original": "theirs"}, "error": {"message": "x"}}));
        assert_eq!(
            settle_original(&mut shell, &marked, line),
            Original::Restored
        );
        assert_eq!(shell.get_str("message"), Some(line));
        assert_eq!(shell.get_str("event.original"), Some("theirs"));

        let mut parsed =
            Event::new(json!({"source": {"ip": "192.0.2.1"}, "error": {"message": "x"}}));
        // Its own copy was not the line, so the line goes back beside what was read.
        assert_eq!(
            settle_original(&mut parsed, &marked, line),
            Original::Restored
        );
        assert_eq!(parsed.get_str("message"), Some(line));

        // An error the pipeline adds beside the sender's is its own failure.
        let mut failed =
            Event::new(json!({"message": "part", "error": {"message": ["x", "bad date"]}}));
        assert_eq!(settle_original(&mut failed, &marked, line), Original::Kept);
        assert_eq!(failed.get_str("message"), Some(line));
    }

    #[test]
    fn one_copy_of_the_line_never_two_and_never_none() {
        let line = "vendor line";
        let cases = [
            // (name, document, outcome, message after, event.original after)
            (
                "message present, untagged",
                json!({"message": "parsed rest", "event": {"original": line}}),
                Original::Removed,
                Some("parsed rest"),
                None,
            ),
            (
                "message gone, untagged",
                json!({"event": {"original": line, "kind": "event"}}),
                Original::Restored,
                Some(line),
                None,
            ),
            (
                "message empty, untagged",
                json!({"message": "", "event": {"original": line}}),
                Original::Restored,
                Some(line),
                None,
            ),
            (
                "message null, untagged",
                json!({"message": null, "event": {"original": line}}),
                Original::Restored,
                Some(line),
                None,
            ),
            (
                "tagged in a list, message present",
                json!({"tags": ["forwarded", PRESERVE_ORIGINAL_EVENT], "message": "m", "event": {"original": line}}),
                Original::Kept,
                Some("m"),
                Some(line),
            ),
            (
                "tagged as a scalar, message gone",
                json!({"tags": PRESERVE_ORIGINAL_EVENT, "event": {"original": line}}),
                Original::Kept,
                None,
                Some(line),
            ),
            (
                "other tags, message present",
                json!({"tags": ["forwarded"], "message": "m", "event": {"original": line}}),
                Original::Removed,
                Some("m"),
                None,
            ),
            (
                "tags of the wrong type, message gone",
                json!({"tags": 7, "event": {"original": line}}),
                Original::Restored,
                Some(line),
                None,
            ),
            (
                "a Filebeat record whose line parsed to nothing",
                json!({
                    "log": {"offset": 42, "file": {"path": "/var/log/app.log"}},
                    "host": {"name": "h1"},
                    "fileset": {"name": "audit"},
                    "service": {"type": "app"},
                    "event": {"original": line},
                }),
                Original::Restored,
                Some(line),
                None,
            ),
            (
                "parsed fields, message gone",
                json!({"source": {"ip": "192.0.2.1"}, "event": {"original": line}}),
                Original::Removed,
                None,
                None,
            ),
            (
                "content beside envelope fields under event",
                json!({"event": {"original": line, "kind": "event", "code": "5"}}),
                Original::Removed,
                None,
                None,
            ),
            (
                "a syslog priority alone",
                json!({"log": {"syslog": {"priority": 189}}, "event": {"original": line}}),
                Original::Restored,
                Some(line),
                None,
            ),
            (
                "shell inside the shipper wrapper",
                json!({
                    "@timestamp": "2026-02-19T00:00:00.000Z",
                    "agent": {"type": "filebeat"},
                    "data_stream": {"dataset": "x.log"},
                    "input": {"type": "tcp"},
                    "log": {"source": {"address": "192.0.2.10:46792"}},
                    "tags": ["forwarded"],
                    "_source": "x",
                    "ecs": {"version": "8.17.0"},
                    "observer": {"vendor": "Acme", "product": ""},
                    "event": {"original": line, "kind": "event", "agent_id_status": "verified"},
                }),
                Original::Restored,
                Some(line),
                None,
            ),
            (
                "a failed parse and nothing else",
                json!({"error": {"message": ["expected value"]}, "event": {"original": line, "kind": "pipeline_error"}}),
                Original::Restored,
                Some(line),
                None,
            ),
            (
                "nothing to settle",
                json!({"event": {"kind": "event"}}),
                Original::Kept,
                None,
                None,
            ),
        ];
        for (name, doc, outcome, message, original) in cases {
            let mut event = Event::new(doc);
            assert_eq!(
                settle_original(&mut event, &Sent::default(), ""),
                outcome,
                "{name}"
            );
            assert_eq!(event.get_str("message"), message, "{name}: message");
            assert_eq!(
                event.get_str("event.original"),
                original,
                "{name}: original"
            );
        }
    }
}
