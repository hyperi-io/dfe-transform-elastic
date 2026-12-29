// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! edge-integration-macos's records, laid out in ECS.
//!
//! A Mac sends one JSON object for each Endpoint Security event and each unified log line. It
//! arrives as a record of its own, as the text of a syslog message, or as what hyperi-agent read
//! from the integration's spool. No Elastic pipeline reads any of them, so the layout here is the
//! whole transform.

use std::borrow::Cow;

use dfe_runtime::{Event, Transform, TransformResult};
use serde_json::{Map, Value, json};

use super::hyperi_agent::{BATCH, Reader, Unread, first_of_batch, put};

/// The reader of an Endpoint Security event.
static AUDIT: Reader = Reader {
    source: "filebeat.macos_audit.default",
    dataset: "macos.audit",
    channel: None,
};

/// The reader of a unified log line.
static LOG: Reader = Reader {
    source: "filebeat.macos_log.default",
    dataset: "macos.log",
    channel: None,
};

/// Every source that reads the integration's records.
pub(super) static READERS: [&Reader; 2] = [&AUDIT, &LOG];

/// The `_source` label of a source here, for which the dfe-schemas catalogue has no entry.
pub(crate) fn label(source: &str) -> Option<&'static str> {
    if source == AUDIT.source {
        Some("macos-audit")
    } else if source == LOG.source {
        Some("macos-log")
    } else {
        None
    }
}

/// Whether the source whose data stream is `dataset` reads the integration's records.
pub(super) fn reads(dataset: &str) -> bool {
    READERS.iter().any(|reader| reader.dataset == dataset)
}

/// The transform of a source here, by name. The envelope has already laid its record out.
pub struct LaidOut(pub &'static str);

impl Transform for LaidOut {
    fn name(&self) -> &str {
        self.0
    }

    fn transform(&self, _: &mut Event) -> dfe_runtime::Result<TransformResult> {
        Ok(TransformResult::Continue)
    }
}

/// The key of every unified log line.
const LOG_KEY: &str = "syslog";

/// The key of the record saying the unified log lost some.
const LOG_LOSS: &str = "hyperi_syslog_loss";

/// How the integration starts the key of a record about itself, such as `hyperi_audit_gap`.
const OWN_KEY: &str = "hyperi_";

/// The reader of the record with this `key`, or `None` where the integration did not write it.
fn reader_of(key: &str, audit: bool) -> Option<&'static Reader> {
    if key == LOG_KEY || key == LOG_LOSS {
        Some(&LOG)
    } else if audit || key.starts_with(OWN_KEY) {
        Some(&AUDIT)
    } else {
        None
    }
}

/// The reader of a record that is an object. A Beats document has objects at `host` and `event`,
/// where this has text.
fn of_object(record: &Map<String, Value>) -> Option<&'static Reader> {
    let key = record.get("key")?.as_str()?;
    let is_text = |name: &str| record.get(name).is_some_and(Value::is_string);
    if !is_text("time") || !is_text("host") {
        return None;
    }
    let audit = is_text("event") && record.contains_key("schema_version");
    reader_of(key, audit)
}

/// The reader of a record that is still JSON text, found without parsing it. The integration
/// writes `time`, `host` and `key` first, and `event` next in an audit record.
fn of_text(text: &str) -> Option<&'static Reader> {
    let after = |text: &'_ str, name: &str| -> Option<(usize, usize)> {
        let start = text.strip_prefix(name).map(|_| name.len())?;
        Some((start, start + text[start..].find('"')?))
    };
    let mut at = 0;
    let mut key = "";
    for name in [r#"{"time":""#, r#"","host":""#, r#"","key":""#] {
        let (start, end) = after(&text[at..], name)?;
        key = &text[at + start..at + end];
        at += end;
    }
    // A line cut short may have lost its schema version, and is still this reader's to report.
    let audit = text[at..].starts_with(r#"","event":""#)
        && (!text.trim_end().ends_with('}') || text.contains(r#""schema_version":"#));
    reader_of(key, audit)
}

/// The reader of what hyperi-agent put under `event`: the integration's object, or a spool line
/// that a file source read as text.
pub(super) fn of_body(body: &Map<String, Value>) -> Option<&'static Reader> {
    of_object(body).or_else(|| of_text(body.get("message")?.as_str()?))
}

/// The fewest keys a record can have: `time`, `host`, `key` and one that says something.
const FEWEST_KEYS: usize = 4;

/// The reader of a record that arrived with no agent around it, or `None` where the integration
/// did not send it.
fn reader(keys: &Map<String, Value>) -> Option<Result<&'static Reader, Unread>> {
    if let Some(first) = first_of_batch(keys) {
        return of_object(first).map(|_| Err(Unread::UnsplitBatch));
    }
    if keys.len() < FEWEST_KEYS {
        return None;
    }
    let found = of_object(keys).or_else(|| {
        // Text is read from what the receiver delivered alone, so no Beats document is taken.
        let delivered = keys.contains_key("_source");
        of_text(keys.get("message").filter(|_| delivered)?.as_str()?)
    });
    found.map(Ok)
}

/// The integration's name for the stream a record is from, as the detected variant, and its reader.
pub(super) fn claim(
    keys: &Map<String, Value>,
) -> Option<(Cow<'static, str>, Result<&'static Reader, Unread>)> {
    let found = reader(keys)?;
    let variant = match found {
        Ok(reader) if *reader == LOG => "syslog",
        Ok(_) => "audit",
        Err(Unread::UnsplitBatch) => BATCH,
        Err(_) => super::UNNAMED,
    };
    Some((Cow::Borrowed(variant), found))
}

/// Rewrite a record that arrived with no agent around it as an ECS document.
///
/// The receiver's `_` keys stay. Its syslog fields go, because the record repeats them.
///
/// # Errors
///
/// Where the text of a syslog message was cut short, so it is not JSON.
pub(super) fn unwrap(event: &mut Event) -> crate::Result<()> {
    let Some(keys) = event.as_value_mut().as_object_mut() else {
        return Ok(());
    };
    let mut out = Map::with_capacity(keys.len() + 8);
    put(&mut out, "agent", "type", json!("edge-integration-macos"));
    let (record, beside) = record_in(std::mem::take(keys))?;
    let found = if beside.is_empty() {
        Found::Whole
    } else {
        Found::Inside
    };
    out.extend(
        beside
            .into_iter()
            .filter(|(key, _)| !super::RECEIVER_KEYS.contains(&key.as_str())),
    );
    let mut ecs = Map::new();
    lay_out(&mut out, &mut ecs, record, found);
    out.insert("event".into(), Value::Object(ecs));
    *keys = out;
    Ok(())
}

/// The integration's record in `body`, and what sits beside it where it was the text of `message`.
///
/// # Errors
///
/// Where that text is not JSON.
pub(super) fn record_in(
    mut body: Map<String, Value>,
) -> crate::Result<(Map<String, Value>, Map<String, Value>)> {
    if of_object(&body).is_some() {
        return Ok((body, Map::new()));
    }
    let text = body.shift_remove("message");
    let mut event = Event::from_json(text.as_ref().and_then(Value::as_str).unwrap_or_default())?;
    let record = match std::mem::take(event.as_value_mut()) {
        Value::Object(record) => record,
        _ => Map::new(),
    };
    Ok((record, body))
}

/// `event.category` and `event.type` of an event, or `None` where ECS has no sure place for it.
fn classes(event: &str, names_a_file: bool) -> Option<(&'static str, &'static str)> {
    Some(match event {
        "exec" => ("process", "start"),
        "authentication"
        | "login_login"
        | "lw_session_login"
        | "lw_session_unlock"
        | "openssh_login"
        | "screensharing_attach"
        | "su"
        | "sudo" => ("authentication", "start"),
        "login_logout" | "lw_session_logout" | "openssh_logout" | "screensharing_detach" => {
            ("authentication", "end")
        }
        "create" => ("file", "creation"),
        "unlink" => ("file", "deletion"),
        _ if names_a_file => ("file", "change"),
        _ => return None,
    })
}

/// Put a program's path at `executable`, and its last part at `name`.
fn put_program(process: &mut Map<String, Value>, path: Value) {
    if let Some(name) = path.as_str().and_then(|path| path.rsplit('/').next()) {
        process.insert("name".into(), json!(name));
    }
    process.insert("executable".into(), path);
}

/// Put a file's path at `path`, and its parts beside it.
fn put_file(file: &mut Map<String, Value>, path: Value) {
    if let Some((directory, name)) = path.as_str().and_then(|path| path.rsplit_once('/')) {
        let directory = if directory.is_empty() { "/" } else { directory };
        file.insert("directory".into(), json!(directory));
        file.insert("name".into(), json!(name));
        // `.zshrc` is a name with no extension.
        if let Some((stem, extension)) = name.rsplit_once('.')
            && !stem.is_empty()
            && !extension.is_empty()
        {
            file.insert("extension".into(), json!(extension));
        }
    }
    file.insert("path".into(), path);
}

/// ECS holds an id as text.
fn as_text(id: Value) -> Value {
    if id.is_number() {
        Value::String(id.to_string())
    } else {
        id
    }
}

/// A unified log level, named as Elastic's macOS pipelines name it. They call a `Fault` a warning,
/// and it is the level above `Error`, so it keeps its name.
fn level(level: Value) -> Value {
    match level.as_str() {
        Some("Default" | "Info") => json!("info"),
        Some("Debug") => json!("debug"),
        Some("Error") => json!("error"),
        Some("Fault") => json!("fault"),
        _ => level,
    }
}

/// Where a record was found, which says who wrote its `_` keys.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Found {
    /// The event itself, so the receiver stamped it.
    Whole,
    /// Inside a syslog message or an agent's record. The receiver never read a `_source` or
    /// `_org_id` there, so neither may pick the table or the tenant.
    Inside,
}

/// Put every field of `record` at its ECS place in `out`, or in `ecs` where that is under `event`.
///
/// What ECS has no place for goes under `macos`. A time, host name, `_tags` or `threat` already in
/// `out` is the agent's, and stays.
pub(super) fn lay_out(
    out: &mut Map<String, Value>,
    ecs: &mut Map<String, Value>,
    record: Map<String, Value>,
    found: Found,
) {
    let text = |name: &str| record.get(name).and_then(Value::as_str).unwrap_or_default();
    let marker = text("key").starts_with(OWN_KEY) && !record.contains_key("event");
    // A rename, a hard link or a clone, whose `TargetPath` is the old file.
    let has_new_path = record.contains_key("DestinationPath");
    let class = classes(text("event"), record.contains_key("TargetPath"));
    ecs.insert(
        "kind".into(),
        json!(if marker { "metric" } else { "event" }),
    );
    if let Some((category, kind)) = class {
        ecs.insert("category".into(), json!([category]));
        ecs.insert("type".into(), json!([kind]));
    }

    let [
        mut process,
        mut parent,
        mut signature,
        mut file,
        mut user,
        mut macos,
    ] = std::array::from_fn(|_| Map::new());
    for (key, value) in record {
        match key.as_str() {
            "time" => {
                out.entry("@timestamp").or_insert(value);
            }
            "host" => put_host(out, value),
            "key" => put_tag(out, value),
            "event" => {
                ecs.insert("action".into(), value);
            }
            "seq" => {
                ecs.insert("sequence".into(), value);
            }
            "Image" | "processImagePath" => put_program(&mut process, value),
            "process" => {
                process.insert("name".into(), value);
            }
            "CommandLine" => {
                process.insert("command_line".into(), value);
            }
            "pid" => {
                process.insert(key, value);
            }
            "ParentImage" => put_program(&mut parent, value),
            "ppid" => {
                parent.insert("pid".into(), value);
            }
            "signing_id" | "team_id" => {
                signature.insert(key, value);
            }
            "TargetPath" if has_new_path => {
                file.insert("Ext".into(), json!({ "original": { "path": value } }));
            }
            "TargetPath" | "DestinationPath" => put_file(&mut file, value),
            "uid" => {
                user.insert("id".into(), as_text(value));
            }
            "ruid" => {
                process.insert("real_user".into(), json!({ "id": as_text(value) }));
            }
            "level" => put(out, "log", "level", level(value)),
            "message" => {
                out.insert(key, value);
            }
            "_tags" | "threat" if !out.contains_key(&key) => {
                out.insert(key, value);
            }
            _ if found == Found::Whole && key.starts_with('_') => {
                out.insert(key, value);
            }
            _ => {
                macos.insert(key, value);
            }
        }
    }

    let place = |out: &mut Map<String, Value>, key: &str, fields: Map<String, Value>| {
        if !fields.is_empty() {
            out.insert(key.to_owned(), Value::Object(fields));
        }
    };
    place(&mut process, "parent", parent);
    place(&mut process, "code_signature", signature);
    place(out, "process", process);
    place(out, "file", file);
    place(out, "user", user);
    place(out, "macos", macos);
}

/// The Mac's name, at `host.hostname` where the agent has already named the host otherwise.
fn put_host(out: &mut Map<String, Value>, name: Value) {
    let named = out.get("host").and_then(|host| host.get("name"));
    if named.is_none() {
        put(out, "host", "name", name);
    } else if named != Some(&name) {
        put(out, "host", "hostname", name);
    }
    put(out, "host", "os", json!({ "type": "macos" }));
}

/// The rule's key, beside any tag the site has set.
fn put_tag(out: &mut Map<String, Value>, key: Value) {
    if let Some(Value::Array(tags)) = out.get_mut("tags") {
        if !tags.contains(&key) {
            tags.push(key);
        }
    } else {
        out.insert("tags".into(), Value::Array(vec![key]));
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::conf::SourceConf;
    use crate::envelope::hyperi_agent::tests::{attack_label, fields, run, tag};
    use crate::envelope::{Envelope, EnvelopeSetting, Resolver, detect};
    use crate::pipeline::Batch;
    use crate::registry;

    /// One record as the integration writes it, and every field it lands with.
    #[derive(serde::Deserialize)]
    struct Case {
        name: String,
        dataset: String,
        record: Value,
        fields: BTreeMap<String, Value>,
    }

    #[test]
    fn an_audit_line_as_text_needs_the_schema_version_its_object_does() {
        let line = r#"{"time":"t","host":"h","key":"custom","event":"exec"}"#;
        assert!(of_text(line).is_none());
        assert!(of_text(&line.replace('}', r#","schema_version":1}"#)).is_some());
    }

    fn cases() -> Vec<Case> {
        serde_json::from_str(include_str!("../../tests/macos/records.json"))
            .expect("the records are cases")
    }

    /// `event`, as hyperi-agent sends what a source of `kind` read.
    fn from_agent(kind: &str, event: &Value) -> Value {
        json!({
            "id": "0a1b", "time": "2026-01-02T03:04:09Z", "collected": "2026-01-02T03:04:10Z",
            "host": {"name": "mac01", "id": "h1", "os": "macos"},
            "agent": {"id": "a1", "version": "0.4.0"},
            "source": {"type": kind, "name": "default"},
            "event": event,
        })
    }

    /// `record` in each form it can arrive in, and the family that carries it.
    fn forms(record: &Value) -> [(&'static str, Envelope, Value); 4] {
        let line = record.to_string();
        let mut direct = record.clone();
        direct["_source"] = json!("default");
        direct["_timestamp_received"] = json!(1_767_323_046_000_u64);
        let syslog = json!({
            "message": line, "facility": "local5", "severity": "info", "hostname": "mac01",
            "timestamp": "2026-01-02T03:04:05Z", "appname": "hyperi-audit",
            "msgid": record["key"], "_source": "syslog",
        });
        let spool = json!({"message": line, "path": "/var/spool/a.ndjson", "offset": 512});
        let of_mac = Envelope::EdgeIntegrationMacos;
        let of_agent = Envelope::HyperiAgent;
        [
            ("a record", of_mac, direct),
            ("syslog text", of_mac, syslog),
            (
                "the agent's object",
                of_agent,
                from_agent("hyperi_audit", record),
            ),
            (
                "the agent's file line",
                of_agent,
                from_agent("file", &spool),
            ),
        ]
    }

    #[test]
    fn every_form_of_a_record_lands_with_the_same_fields() {
        for case in cases() {
            for (form, family, event) in forms(&case.record) {
                assert_eq!(detect(&Event::new(event.clone())).family, family);
                for source in READERS.map(|reader| reader.source) {
                    let name = format!("{} as {form} through {source}", case.name);
                    let (out, unread) = run(source, event.clone());
                    assert_eq!(unread, [], "{name}");
                    let dataset = out.get_str("data_stream.dataset");
                    assert_eq!(dataset, Some(case.dataset.as_str()), "{name}");
                    assert_eq!(out.get_str("agent.type"), Some(family.producer()), "{name}");

                    let mut left = fields(&out);
                    let of_the_way = |path: &str| {
                        path.starts_with('_')
                            || path == "event.created"
                            || path.starts_with("log.file.")
                            || path == "log.offset"
                    };
                    left.retain(|path, _| !of_the_way(path));
                    let mut want = case.fields.clone();
                    if family == Envelope::HyperiAgent {
                        // The agent has read the record's time, and its envelope's is the one kept.
                        want.insert("@timestamp".into(), json!("2026-01-02T03:04:09Z"));
                    }
                    assert_eq!(left, want, "{name}");
                }
            }
        }
    }

    /// What says who sent a record, or which site it is from, is not the envelope's to move.
    #[test]
    fn what_sits_beside_a_record_stays() {
        let sudo = cases().remove(7).record;
        let tags = json!(["site-syd", sudo["key"]]);

        let mut agent = from_agent("hyperi_audit", &sudo);
        agent["host"]["name"] = json!("mac01.example.com");
        agent["tags"] = json!(["site-syd"]);
        agent["_org_id"] = json!("acme");
        let (out, _) = run(AUDIT.source, agent);
        assert_eq!(out.get_str("host.name"), Some("mac01.example.com"));
        assert_eq!(out.get_str("host.hostname"), Some("mac01"));
        assert_eq!(out.get("tags"), Some(&tags));
        assert_eq!(out.get_str("_org_id"), Some("acme"));

        let [_, (_, _, mut syslog), ..] = forms(&sudo);
        syslog["tags"] = json!(["site-syd"]);
        let (out, _) = run(AUDIT.source, syslog);
        assert_eq!(out.get("tags"), Some(&tags));
        assert_eq!(out.get_str("_source"), Some("syslog"));
        assert_eq!(out.get("facility"), None);
        assert_eq!(out.get("message"), None);
    }

    /// Both streams keep the ATT&CK arrays and the `_tags` they were sent with, whether the record
    /// holds them or they sit around it.
    #[test]
    fn a_label_stays_as_it_was_sent() {
        for case in cases() {
            for (key, label) in [("threat", attack_label()), ("_tags", tag("macos.audit"))] {
                let mut record = case.record.clone();
                record[key] = label.clone();
                let plain = forms(&case.record);
                for ((form, _, mut around), (_, _, within)) in plain.into_iter().zip(forms(&record))
                {
                    let name = format!("{key} on {} as {form}", case.name);
                    let want = fields(&run(AUDIT.source, around.clone()).0);
                    around[key] = label.clone();
                    for event in [around, within] {
                        let (out, _) = run(AUDIT.source, event);
                        assert_eq!(out.get(key), Some(&label), "{name}");
                        let mut left = fields(&out);
                        left.retain(|path, _| path.split('.').next() != Some(key));
                        assert_eq!(left, want, "{name}");
                    }
                }
            }
        }
    }

    /// A `_` key inside a record picks no table and no tenant, because the receiver never read it.
    #[test]
    fn a_stamp_within_a_record_is_not_the_receivers() {
        let mut record = cases().remove(7).record;
        record["_org_id"] = json!("other");
        record["_source"] = json!("other");
        record["_tags"] = tag("macos.audit");
        for (form, _, mut event) in forms(&record).into_iter().skip(1) {
            event["_tags"] = tag("agent.own");
            let stamp = event.get("_source").cloned();
            for org in [None, Some(json!("acme"))] {
                if let Some(org) = &org {
                    event["_org_id"] = org.clone();
                }
                let (out, _) = run(AUDIT.source, event.clone());
                assert_eq!(out.get("_org_id"), org.as_ref(), "{form}");
                assert_eq!(out.get("_source"), stamp.as_ref(), "{form}");
                assert_eq!(out.get("_tags"), Some(&tag("agent.own")), "{form}");
                assert_eq!(out.get("macos._org_id"), Some(&json!("other")), "{form}");
                assert_eq!(out.get("macos._tags"), Some(&tag("macos.audit")), "{form}");
            }
        }
    }

    /// The agent can leave out who it is, and the record names its own host.
    #[test]
    fn a_record_from_an_agent_that_names_nothing_is_read() {
        for case in cases() {
            for (form, _, mut event) in forms(&case.record).into_iter().skip(2) {
                let name = format!("{} as {form}", case.name);
                let keys = event.as_object_mut().unwrap();
                keys.remove("agent");
                keys.remove("host");
                let (out, unread) = run(AUDIT.source, event);
                assert_eq!(unread, [], "{name}");
                assert_eq!(out.get_str("host.name"), Some("mac01"), "{name}");
                assert_eq!(out.get_str("host.os.type"), Some("macos"), "{name}");
            }
        }
    }

    /// A record no source reads is emitted as it came, with the reason counted.
    #[test]
    fn a_record_nothing_reads_passes_through_whole() {
        const OKTA: &str = "filebeat.okta.default";
        let sudo = cases().remove(7).record;
        let batch = json!({"events": [sudo, sudo], "_timestamp_received": 1_767_323_046_000_u64});
        let elsewhere =
            forms(&sudo).map(|(form, _, event)| (form, OKTA, event, Unread::OtherSource));
        for (form, source, event, reason) in elsewhere.into_iter().chain([(
            "the whole body",
            LOG.source,
            batch,
            Unread::UnsplitBatch,
        )]) {
            let (out, unread) = run(source, event.clone());
            assert_eq!(out.as_value(), &event, "{form} through {source}");
            assert_eq!(unread, [(reason, 1)], "{form} through {source}");
        }
    }

    #[test]
    fn another_senders_document_is_not_taken() {
        let sudo = cases().remove(7).record;
        let text = sudo.to_string();
        let with = |key: &str, value: Value| {
            let mut event = sudo.clone();
            event[key] = value;
            event
        };
        for (name, event) in [
            (
                "a key of its own",
                json!({"time": "t", "host": "h", "key": "abc", "n": 1}),
            ),
            (
                "no schema",
                json!({"time": "t", "host": "h", "key": "abc", "event": "exec"}),
            ),
            ("an ECS host", with("host", json!({"name": "mac01"}))),
            ("an ECS event", with("event", json!({"action": "sudo"}))),
            ("a time that is a number", with("time", json!(1))),
            (
                "text the receiver did not deliver",
                json!({"message": text, "a": 1, "b": 2, "c": 3}),
            ),
            (
                "text in another order",
                json!({"message": r#"{"host":"h","time":"t","key":"syslog"}"#, "_source": "syslog", "a": 1, "b": 2}),
            ),
            (
                "text that ends early",
                json!({"message": r#"{"time":"t","host":"h","key":"sys"#, "_source": "syslog", "a": 1, "b": 2}),
            ),
        ] {
            let read = crate::envelope::reader(&Event::new(event));
            assert_eq!(read, None, "{name}");
        }
    }

    /// Syslog over UDP cuts a long record short, so its text is no longer JSON.
    #[test]
    fn a_record_cut_short_fails_and_says_why() {
        let line = cases().remove(0).record.to_string();
        let cut = &line[..line.len() - 20];
        let spool = json!({"message": cut, "path": "/var/spool/a.ndjson", "offset": 0});
        for event in [
            json!({"message": cut, "_source": "syslog", "hostname": "mac01", "msgid": "x"}),
            from_agent("file", &spool),
        ] {
            let source = registry::source(AUDIT.source).expect("registered");
            let resolver = Resolver::new(EnvelopeSetting::Auto, source.framing, source.dataset);
            let conf = SourceConf::default();
            let mut batch = Batch::default();
            let why = batch
                .transform(source.transform, &resolver, &conf, Event::new(event))
                .expect("not dropped")
                .expect_err("cut short");
            assert_eq!(batch.outcome.errored, 1);
            assert!(why.starts_with("did not unwrap: "), "{why}");
        }
    }
}
