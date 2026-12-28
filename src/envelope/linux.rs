// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! A Linux host's audit records and Sysmon events, whichever agent sent them.
//!
//! Each agent puts the same record somewhere else: in `message`, `log` or `body`, behind a syslog
//! header, or already split into fields. The form is read off each record, laid out as Elastic's
//! `auditd` or `sysmon_linux` pipeline reads it, and that pipeline runs.

use std::net::IpAddr;

use dfe_runtime::{Event, Transform, TransformResult};
use dfe_transforms::filebeat::{auditd_log, sysmon_linux_log};
use serde_json::{Map, Value, json};
use syscalls::{aarch64, x86, x86_64};

use super::event_xml;
use super::hyperi_agent::{AUDITD, Reader, put, put_origin, put_time, put_windows};

/// The source that reads both, and the reader of a Sysmon event hyperi-agent read.
pub(super) static SYSMON: Reader = Reader {
    source: "filebeat.linux_endpoint.default",
    dataset: "endpoint.linux",
    channel: None,
};

/// The Sysmon for Linux channel.
const CHANNEL: &str = "Linux-Sysmon/Operational";

/// The tag that tells Sysmon for Linux's XML from a Windows event's. No value can hold it, because
/// XML escapes its `<`.
const PROVIDER: &str = r#"<Provider Name="Linux-Sysmon""#;

/// The `_source` label of the source here, for which the detect tables have none.
pub(crate) fn label(source: &str) -> Option<&'static str> {
    (source == SYSMON.source).then_some("linux-endpoint")
}

/// Whether the source of `dataset` reads both kinds of record.
pub(super) fn reads(dataset: &str) -> bool {
    dataset == SYSMON.dataset
}

/// Where an agent puts the text of a record.
const PLACES: [&str; 3] = ["message", "body", "event.message"];

/// How a record arrived.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Form {
    /// The text at a path, whose record starts at a byte.
    AuditText(&'static str, usize),
    /// Elastic Agent's own auditd parser split it.
    AuditFields,
    /// Auditbeat merged an event's records into one document.
    AuditMerged,
    /// The text at a path, whose XML starts at a byte.
    SysmonText(&'static str, usize),
    /// Elastic Agent decoded the XML.
    SysmonFields,
}

impl Form {
    fn of(event: &Event) -> Option<Self> {
        if event.get_str("winlog.channel") == Some(CHANNEL) {
            return Some(Self::SysmonFields);
        }
        if event.has_value("auditd.log.record_type") {
            return Some(Self::AuditFields);
        }
        if event.has_value("auditd.message_type") {
            return Some(Self::AuditMerged);
        }
        PLACES.iter().find_map(|&place| {
            let (reader, start) = in_text(event.get_str(place)?)?;
            Some(if *reader == AUDITD {
                Self::AuditText(place, start)
            } else {
                Self::SysmonText(place, start)
            })
        })
    }
}

/// The record in `text` and where it starts, which leaves out a syslog header or tag before it.
///
/// Where a value holds the start of the other kind, the record is the one that starts first.
pub(super) fn in_text(text: &str) -> Option<(&'static Reader, usize)> {
    let audit = audit_start(text).map(|start| (&AUDITD, start));
    let sysmon = text
        .find("<Event")
        .filter(|&start| is_sysmon(&text[start..]))
        .map(|start| (&SYSMON, start));
    audit.into_iter().chain(sysmon).min_by_key(|(_, at)| *at)
}

/// The reader of a journal entry that is an audit record or an event of Sysmon's.
///
/// journald writes the fields that start with `_`, so another program's text is never taken.
pub(super) fn in_journal(entry: &Map<String, Value>) -> Option<&'static Reader> {
    let said = |key: &str| entry.get(key).and_then(Value::as_str);
    if said("_TRANSPORT") == Some("audit") {
        return audit_parts(entry).map(|_| &AUDITD);
    }
    let text = said("MESSAGE").filter(|_| said("_SYSTEMD_UNIT") == Some("sysmon.service"))?;
    let (reader, _) = in_text(text)?;
    (*reader == SYSMON).then_some(reader)
}

/// Put the record of a journal entry in `message`, as the file it is also written to has it.
pub(super) fn open_journal(entry: &mut Map<String, Value>) {
    let Some(reader) = in_journal(entry) else {
        return;
    };
    let line = (*reader == AUDITD).then(|| audit_line(entry)).flatten();
    let Some(text) = entry.shift_remove("MESSAGE") else {
        return;
    };
    entry.insert("message".into(), line.map_or(text, Value::String));
}

/// The type, fields, time in microseconds and id of an audit record in a journal entry.
fn audit_parts(entry: &Map<String, Value>) -> Option<(&str, &str, u64, u64)> {
    let said = |key: &str| entry.get(key).and_then(Value::as_str);
    let number = |key: &str| said(key)?.parse().ok();
    let (kind, fields) = said("MESSAGE")?.split_once(' ')?;
    let (micros, id) = (number("_SOURCE_REALTIME_TIMESTAMP")?, number("_AUDIT_ID")?);
    (!kind.is_empty()).then_some((kind, fields, micros, id))
}

/// The line auditd writes for a journal entry, whose `MESSAGE` is the line with its type's name
/// alone for a head.
fn audit_line(entry: &Map<String, Value>) -> Option<String> {
    let (kind, fields, micros, id) = audit_parts(entry)?;
    let (seconds, millis) = (micros / 1_000_000, micros / 1_000 % 1_000);
    Some(format!(
        "type={kind} msg=audit({seconds}.{millis:03}:{id}): {fields}"
    ))
}

/// Whether Sysmon for Linux wrote the event in `xml`.
pub(super) fn is_sysmon(xml: &str) -> bool {
    xml.contains(PROVIDER)
}

/// Where an audit record starts: at `type=`, or at the `node=` before it.
fn audit_start(text: &str) -> Option<usize> {
    let head = &text[..text.find(" msg=audit(")?];
    let word = |head: &str| head.rfind(' ').map_or(0, |space| space + 1);
    let kind = word(head);
    if !head[kind..].starts_with("type=") {
        return None;
    }
    let before = head[..kind].trim_end();
    let node = word(before);
    Some(if before[node..].starts_with("node=") {
        node
    } else {
        kind
    })
}

/// Whether the event is one this source reads.
pub(super) fn is_record(event: &Event) -> bool {
    Form::of(event).is_some()
}

/// Put the host's name where a beat has it, before the receiver's own unwrap reads or drops the
/// key it came in.
///
/// OpenTelemetry's host detection writes it in the resource. Fluent Bit's filters add `hostname`,
/// which its OTLP output puts in the attributes, and its syslog parsers read `host` from the header.
pub(super) fn settle(event: &mut Event) {
    let Some(document) = event.as_value_mut().as_object_mut() else {
        return;
    };
    let collected = [("resource", "host.name"), ("attributes", "hostname")].map(|(place, key)| {
        let held = document
            .get(place)
            .filter(|_| document.contains_key("_signal"));
        held.and_then(|held| held.get(key)).cloned()
    });
    let line = document.get("message").and_then(Value::as_str);
    let holds_record = line.is_some_and(|text| in_text(text).is_some());
    // Beside a syslog line the receiver split, `hostname` is from the header.
    let split = document.get("_source").and_then(Value::as_str) == Some("syslog")
        || super::SYSLOG_FIELDS
            .iter()
            .any(|field| *field != "hostname" && document.contains_key(*field));
    let mut take = |key: &str| {
        let text = holds_record && document.get(key).is_some_and(Value::is_string);
        text.then(|| document.shift_remove(key)).flatten()
    };
    let (filter, parser) = ((!split).then(|| take("hostname")).flatten(), take("host"));
    let own = document.shift_remove("host.name");
    // Beside a filter's name, the parser's is still the header's.
    if filter.is_some()
        && let Some(header) = &parser
        && document.get("log").is_none_or(Value::is_object)
    {
        put(document, "log", "syslog", json!({ "hostname": header }));
    }
    let named = document.get("host").and_then(|host| host.get("name"));
    let named = named.filter(|name| !name.is_null());
    let found = [own].into_iter().chain(collected).chain([filter, parser]);
    let found: Vec<Value> = found.flatten().filter(|name| name != "").collect();
    let says = |name: &Value| !name.as_str().is_some_and(is_vague);
    let real = found.iter().find(|name| says(name));
    let pick = real.or_else(|| found.first().filter(|_| named.is_none()));
    if let Some(name) = pick.filter(|_| named.is_none_or(|named| !says(named))) {
        put(document, "host", "name", name.clone());
    }
}

/// Whether `name` says nothing of which host it is, so it never replaces one that does.
pub(super) fn is_vague(name: &str) -> bool {
    let label = name.split('.').next().unwrap_or(name);
    name.is_empty() || name.parse::<IpAddr>().is_ok() || label.eq_ignore_ascii_case("localhost")
}

/// Name the host the audit record is about.
///
/// auditd's own `node` is that host, wherever the line has been since. A syslog header is the host
/// that wrote the line, or the last relay to rewrite it, and either is nearer than the shipper.
fn put_host(event: &mut Event, form: Form) {
    let text = match form {
        Form::AuditText(place, start) => event.get_str(place).map(|text| text.split_at(start)),
        _ => None,
    };
    let node = match text {
        Some((_, line)) => line
            .strip_prefix("node=")
            .and_then(|line| line.split(' ').next()),
        None => event.get_str("auditd.log.node"),
    };
    let header = text.and_then(|(head, _)| super::header_host(head));
    let header = header.or_else(|| event.get_str("log.syslog.hostname"));
    let found = [node, header].into_iter().flatten();
    let found = found.filter(|name| !name.is_empty()).map(str::to_owned);
    let (vague, real): (Vec<_>, Vec<_>) = found.partition(|name| is_vague(name));
    let Some(document) = event.as_value_mut().as_object_mut() else {
        return;
    };
    let named = document.get("host").and_then(|host| host.get("name"));
    if let Some(name) = real.first() {
        put_origin(document, name);
    } else if named.is_none_or(Value::is_null)
        && let Some(name) = vague.first()
    {
        put(document, "host", "name", json!(name));
    }
}

/// Lays the record out for its pipeline and runs that.
pub struct Endpoint;

impl Transform for Endpoint {
    fn name(&self) -> &str {
        SYSMON.source
    }

    fn transform(&self, event: &mut Event) -> dfe_runtime::Result<TransformResult> {
        let Some(form) = Form::of(event) else {
            return Ok(TransformResult::Continue);
        };
        if !matches!(form, Form::SysmonText(..) | Form::SysmonFields) {
            put_host(event, form);
        }
        match form {
            Form::AuditText(place, start) => put_line(event, place, start)?,
            Form::AuditMerged => {
                if let Some(document) = event.as_value_mut().as_object_mut() {
                    split_merged(document);
                }
            }
            Form::SysmonText(place, start) => put_xml(event, place, start)?,
            Form::AuditFields | Form::SysmonFields => {}
        }
        if matches!(form, Form::SysmonText(..) | Form::SysmonFields) {
            // The header is the daemon's own, and the pipeline would name it as the process.
            event.remove("log.syslog.appname");
            event.remove("log.syslog.procid");
            event.set_resolved("data_stream.dataset", "sysmon_linux.log")?;
            return sysmon_linux_log::default::Default.transform(event);
        }
        event.set_resolved("data_stream.dataset", AUDITD.dataset)?;
        let result = auditd_log::default::Default.transform(event)?;
        if !event.has_value("auditd.log.record_types")
            && let Some(kind) = event.get("auditd.log.record_type").cloned()
        {
            event.set("auditd.log.record_types", json!([kind]))?;
        }
        if !event.has_value("auditd.log.names")
            && let Some(name) = event.get("auditd.log.name").cloned()
        {
            event.set("auditd.log.names", json!([name]))?;
        }
        if !event.has_value("auditd.log.SYSCALL")
            && let Some(name) = call_name(event)
        {
            event.set("auditd.log.SYSCALL", name)?;
        }
        Ok(result)
    }
}

/// The name of the record's system call, which auditd adds only under `log_format = ENRICHED`.
fn call_name(event: &Event) -> Option<String> {
    let call = event.get_str("auditd.log.syscall")?;
    let Ok(number) = call.parse() else {
        return Some(call.to_owned());
    };
    // Where the pipeline moves `arch`, whose kernel code it turns into a name for x86_64 alone.
    call_name_of(event.get_str("host.architecture")?, number).map(str::to_owned)
}

fn call_name_of(arch: &str, number: usize) -> Option<&'static str> {
    Some(match arch {
        "x86_64" => x86_64::Sysno::new(number)?.name(),
        "c00000b7" => aarch64::Sysno::new(number)?.name(),
        "40000003" => x86::Sysno::new(number)?.name(),
        _ => return None,
    })
}

/// Take the text at `place` out of `event`, from `start` on.
fn take(event: &mut Event, place: &str, start: usize) -> String {
    match event.remove(place) {
        Some(Value::String(mut text)) => text.split_off(start),
        _ => String::new(),
    }
}

/// Leave the audit record alone in `message`, where the pipeline reads it.
fn put_line(event: &mut Event, place: &str, start: usize) -> dfe_runtime::Result<()> {
    if start == 0 && place == "message" && !event.has_value("event.original") {
        return Ok(());
    }
    let line = take(event, place, start);
    // The pipeline reads this one where an agent has set it.
    event.remove("event.original");
    event.set("message", line)
}

/// Decode the XML into the fields Elastic Agent decodes it into.
fn put_xml(event: &mut Event, place: &str, start: usize) -> dfe_runtime::Result<()> {
    let body = event_xml::body(&take(event, place, start))?;
    let Some(document) = event.as_value_mut().as_object_mut() else {
        return Ok(());
    };
    let computer = body.get("system").and_then(|system| system.get("computer"));
    let computer = computer.and_then(Value::as_str).map(str::to_owned);
    let mut ecs = match document.get_mut("event").map(Value::take) {
        Some(Value::Object(ecs)) => ecs,
        _ => Map::new(),
    };
    put_windows(document, &mut ecs, body);
    document.insert("event".into(), Value::Object(ecs));
    put_time(document);
    if let Some(computer) = computer {
        put_origin(document, &computer);
    }
    Ok(())
}

/// The audit fields the pipeline converts to a number, failing the record where one is not.
/// Auditbeat names an error in `exit`, as `EACCES`.
const NUMBERS: [&str; 9] = [
    "argc",
    "dst_prefixlen",
    "entries",
    "exit",
    "ksize",
    "lport",
    "rport",
    "size",
    "src_prefixlen",
];

/// The tags Elastic Agent's integrations add beside an audit rule's keys.
const INTEGRATION_TAGS: [&str; 3] = [
    "auditd_manager-auditd",
    "forwarded",
    "preserve_original_event",
];

/// Put Auditbeat's one document of an event under `auditd.log`, named as the records it merged
/// name each field.
///
/// auditd writes a SYSCALL, an EXECVE and a PATH record of one event. Here they are one row, so
/// `record_types` lists them all and `record_type` is the one that says most.
fn split_merged(document: &mut Map<String, Value>) {
    let Some(Value::Object(mut auditd)) = document.get_mut("auditd").map(Value::take) else {
        return;
    };
    let mut log = Map::new();
    let kind = match auditd.shift_remove("message_type") {
        Some(Value::String(kind)) => kind.to_uppercase(),
        _ => String::new(),
    };
    for (from, to) in [("sequence", "sequence"), ("session", "ses")] {
        if let Some(value) = auditd.shift_remove(from) {
            log.insert(to.into(), value);
        }
    }
    let data = match auditd.shift_remove("data") {
        Some(Value::Object(data)) => data,
        _ => Map::new(),
    };

    let has = |parent: &str, key: &str| document.get(parent).is_some_and(|p| p.get(key).is_some());
    let executed = has("process", "args")
        && data
            .get("syscall")
            .and_then(Value::as_str)
            .is_some_and(|name| name.starts_with("execve"));
    let path = path_of(&auditd, data.get("name"));
    let mut kinds = vec![kind.clone()];
    for (name, present) in [
        ("SYSCALL", data.contains_key("syscall")),
        ("EXECVE", executed),
        ("CWD", has("process", "working_directory")),
        ("PATH", path.is_some()),
        ("PROCTITLE", has("process", "title")),
    ] {
        if present && kind != name {
            kinds.push(name.to_owned());
        }
    }
    let main = match (executed, path.is_some() && kind == "SYSCALL") {
        (true, _) => "EXECVE",
        (false, true) => "PATH",
        (false, false) => kind.as_str(),
    };
    log.insert("record_type".into(), json!(main));
    log.insert("record_types".into(), json!(kinds));

    let mut rest = Map::new();
    for (key, value) in data {
        // An EXECVE record's `a0` is an argument, and these are the call's registers.
        let register = executed && ["a0", "a1", "a2", "a3"].contains(&key.as_str());
        let named = NUMBERS.contains(&key.as_str())
            && value
                .as_str()
                .is_some_and(|text| text.parse::<i64>().is_err());
        if register || named || value.is_object() {
            rest.insert(key, value);
        } else {
            log.insert(key, value);
        }
    }
    if !rest.is_empty() {
        auditd.insert("data".into(), Value::Object(rest));
    }
    log.extend(path.unwrap_or_default());
    if log.contains_key("syscall")
        && let Some(result) = auditd.get("result").and_then(Value::as_str)
    {
        let succeeded = if result == "success" { "yes" } else { "no" };
        log.insert("success".into(), json!(succeeded));
    }
    if let Some(key) = rule_keys(document.get("tags")) {
        log.insert("key".into(), key);
    }
    put_users(document, &mut log);
    auditd.insert("log".into(), Value::Object(log));
    document.insert("auditd".into(), Value::Object(auditd));
}

/// The PATH record of the file the event made, else of the first that is not a directory it is in.
///
/// Its `names` are those of every PATH record, because a rename has the old one and the new, and
/// `own`, the name an AVC record has.
fn path_of(auditd: &Map<String, Value>, own: Option<&Value>) -> Option<Map<String, Value>> {
    let paths = auditd.get("paths")?.as_array()?;
    let is = |path: &Value, kind: &str| path.get("nametype").is_some_and(|own| own == kind);
    let made = paths.iter().find(|path| is(path, "CREATE"));
    let mut found = made
        .or_else(|| paths.iter().find(|path| !is(path, "PARENT")))
        .or(paths.first())?
        .as_object()?
        .clone();
    let names: Vec<&str> = paths
        .iter()
        .filter_map(|path| path.get("name"))
        .chain(own)
        .filter_map(Value::as_str)
        .filter(|name| !name.is_empty() && *name != "(null)")
        .collect();
    if !names.is_empty() {
        found.insert("names".into(), json!(names));
    }
    Some(found)
}

/// The keys of the audit rules that matched, which Auditbeat writes as `tags`.
fn rule_keys(tags: Option<&Value>) -> Option<Value> {
    let keys: Vec<&Value> = tags?
        .as_array()?
        .iter()
        .filter(|tag| !INTEGRATION_TAGS.iter().any(|known| tag == known))
        .collect();
    match keys.as_slice() {
        [] => None,
        [key] => Some((*key).clone()),
        keys => Some(json!(keys)),
    }
}

/// Name the users as the records do.
fn put_users(document: &mut Map<String, Value>, log: &mut Map<String, Value>) {
    let Some(Value::Object(user)) = document.get_mut("user") else {
        return;
    };
    // Auditbeat leaves the effective user out where it is the user.
    if !user.contains_key("effective") {
        let same: Map<String, Value> = ["id", "name"]
            .iter()
            .filter_map(|key| Some(((*key).to_owned(), user.get(*key)?.clone())))
            .collect();
        if !same.is_empty() {
            user.insert("effective".into(), Value::Object(same));
        }
    }
    // `acct` is the account the event is about, and the pipeline names it `user.name`.
    if log.contains_key("acct")
        && let Some(name) = user.shift_remove("name")
    {
        log.entry("UID").or_insert(name);
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::envelope::hyperi_agent::Unread;
    use crate::envelope::hyperi_agent::tests::{fields, over_otlp, run};
    use crate::envelope::receiver;

    #[derive(serde::Deserialize)]
    struct Cases {
        audit: Vec<Audit>,
        sysmon: Vec<Sysmon>,
        merged: Vec<Merged>,
    }

    /// A line of the audit log.
    #[derive(serde::Deserialize)]
    struct Audit {
        name: String,
        line: String,
        expect: Map<String, Value>,
    }

    /// An event as Sysmon writes it, and the `winlog` Elastic Agent decodes it into.
    #[derive(serde::Deserialize)]
    struct Sysmon {
        name: String,
        xml: String,
        decoded: Value,
        expect: Map<String, Value>,
    }

    /// An event as Auditbeat merges it.
    #[derive(serde::Deserialize)]
    struct Merged {
        name: String,
        document: Value,
        expect: Map<String, Value>,
    }

    fn cases() -> Cases {
        serde_json::from_str(include_str!("../../tests/linux/records.json"))
            .expect("the records are cases")
    }

    /// What `event` says of the host's own record, less what its shipper adds.
    fn said(event: &Event) -> BTreeMap<String, Value> {
        const RECORD: [&str; 10] = [
            "@timestamp",
            "auditd.",
            "event.action",
            "event.category",
            "event.code",
            "event.type",
            "process.",
            "source.",
            "user.",
            "winlog.",
        ];
        let mut said = fields(event);
        said.retain(|path, _| RECORD.iter().any(|part| path.starts_with(part)));
        said
    }

    /// hyperi-agent's record of a line of a file.
    fn agent(text: &str) -> Value {
        json!({
            "id": "0a1b", "collected": "2026-01-02T03:04:06Z", "time": "2026-01-02T03:04:05Z",
            "host": {"name": "web1", "os": "linux"},
            "agent": {"id": "a1", "version": "0.4.0"},
            "source": {"type": "journal", "name": "default"},
            "event": {"message": text},
        })
    }

    /// A syslog line as the receiver hands it on, once a rule has labelled it.
    fn received(line: &str) -> Value {
        let mut record = receiver::record(line);
        record["_source"] = json!("linux-endpoint");
        record
    }

    /// A line an OpenTelemetry collector read, as the receiver's OTLP converter hands it on. Its
    /// resource names the host only with host detection on.
    fn collected(text: &str, host: Option<&str>) -> Value {
        let mut record = json!({
            "_signal": "log", "_timestamp": "",
            "_observed_timestamp": "2026-10-21T23:57:41.000000000Z", "trace_id": "",
            "span_id": "", "severity_text": "", "severity_number": 0, "body": text,
            "attributes": {"log.file.name": "audit.log"}, "resource": {}, "scope_name": "",
            "scope_version": "",
        });
        if let Some(host) = host {
            record["resource"] = json!({"host.name": host, "os.type": "linux"});
        }
        record
    }

    /// `text` as each shipper sends it.
    fn forms(text: &str) -> Vec<(&'static str, Value)> {
        let headed = format!("Jan  2 03:04:05 web1 app[1]: {text}");
        let mut forms = vec![
            (
                "Filebeat",
                json!({
                    "message": text, "input": {"type": "filestream"}, "host": {"name": "web1"},
                    "agent": {"type": "filebeat", "name": "web1"},
                    "log": {"file": {"path": "/var/log/the.log"}, "offset": 0},
                }),
            ),
            (
                "Filebeat on a file with syslog headers",
                json!({
                    "message": headed, "event": {"original": headed},
                    "agent": {"type": "filebeat", "name": "web1"},
                }),
            ),
            (
                "Fluent Bit, no name",
                json!({"log": text, "_source": "linux-endpoint", "date": 1.5}),
            ),
            (
                "Fluent Bit",
                json!({
                    "log": text, "_source": "linux-endpoint", "date": 1.5, "hostname": "web1",
                }),
            ),
            (
                "Fluent Bit over Forward",
                json!({
                    "message": text, "_source": "fluent", "tag": "audit", "timestamp": 1.5,
                    "hostname": "web1",
                }),
            ),
            (
                "Fluent Bit's syslog parser",
                json!({
                    "message": text, "_source": "linux-endpoint", "date": 1.5, "pri": "134",
                    "host": "web1", "ident": "app", "pid": "-", "msgid": "-", "extradata": "-",
                }),
            ),
            ("OpenTelemetry, no name", collected(text, None)),
            ("OpenTelemetry", collected(text, Some("web1"))),
            (
                "rsyslog",
                received(&format!("<134>Jan  2 03:04:05 web1 app: {text}")),
            ),
            (
                "rsyslog, RFC 5424",
                received(&format!(
                    "<134>1 2026-01-02T03:04:05Z web1 app - - - {text}"
                )),
            ),
            ("hyperi-agent", agent(text)),
            (
                "hyperi-agent over syslog",
                received(&format!(
                    "<134>1 2026-01-02T03:04:05Z web1 hyperi-agent - linux.audit - {}",
                    agent(text)
                )),
            ),
        ];
        let host = &agent(text)["host"];
        let [log, row] = over_otlp(&agent(text), host);
        forms.extend([("hyperi-agent over OTLP", log), ("the same as a row", row)]);
        if let Some(entry) = journal(text) {
            let [log, row] = over_otlp(&entry, host);
            forms.extend([
                ("hyperi-agent from the journal", entry),
                ("hyperi-agent from the journal, over OTLP", log),
                ("hyperi-agent from the journal, as a row", row),
            ]);
        }
        forms
    }

    /// hyperi-agent's record of the entry journald makes of the same event, or `None` for a line
    /// auditd put a `node=` in. The field names are those of systemd's `journald-audit.c`.
    fn journal(text: &str) -> Option<Value> {
        let mut record = agent("");
        record["source"]["type"] = json!("journald");
        record["event"] = if text.starts_with("<Event") {
            json!({
                "MESSAGE": text, "_TRANSPORT": "syslog", "SYSLOG_IDENTIFIER": "sysmon",
                "_SYSTEMD_UNIT": "sysmon.service", "__REALTIME_TIMESTAMP": "1767323045000000",
            })
        } else {
            let (kind, rest) = text.strip_prefix("type=")?.split_once(" msg=audit(")?;
            let (stamp, fields) = rest.split_once("): ")?;
            let (time, id) = stamp.split_once(':')?;
            json!({
                "MESSAGE": format!("{kind} {fields}"), "_TRANSPORT": "audit",
                "SYSLOG_FACILITY": "4", "SYSLOG_IDENTIFIER": "audit", "_AUDIT_TYPE_NAME": kind,
                "_AUDIT_ID": id, "_SOURCE_REALTIME_TIMESTAMP": time.replace('.', "") + "000",
                "__REALTIME_TIMESTAMP": "1767323045000000",
            })
        };
        Some(record)
    }

    /// A program can log the text of any record, and only journald can say who logged it.
    #[test]
    fn a_journal_entry_is_known_by_what_journald_says_of_it() {
        let cases = cases();
        let (line, xml) = (&cases.audit[0].line, &cases.sysmon[0].xml);
        for (text, change) in [
            (line, json!({"MESSAGE": line, "_TRANSPORT": "syslog"})),
            (line, json!({"_TRANSPORT": "stdout"})),
            (line, json!({"_AUDIT_ID": "x"})),
            (line, json!({"_SOURCE_REALTIME_TIMESTAMP": null})),
            (line, json!({"MESSAGE": "SYSCALL"})),
            (line, json!({"MESSAGE": ""})),
            (line, json!({"MESSAGE": " arch=c000003e"})),
            (line, json!({"MESSAGE": 5})),
            (xml, json!({"_SYSTEMD_UNIT": "app.service"})),
            (xml, json!({"MESSAGE": line})),
            (xml, json!({"MESSAGE": "sysmon started"})),
        ] {
            let mut entry = journal(text).unwrap();
            let change = change.as_object().unwrap().clone();
            entry["event"].as_object_mut().unwrap().extend(change);
            let (out, unread) = run(SYSMON.source, entry.clone());
            assert_eq!(unread, [(Unread::UnknownType, 1)], "{entry}");
            assert_eq!(out.as_value(), &entry);
        }
    }

    #[test]
    fn a_line_made_from_a_journal_entry_holds_every_byte_of_its_message() {
        for fields in [
            "arch=c000003e  syscall=59 ",
            "pid=1 msg='op=login  acct=\"a b\" '\u{1d}UID=\"root\"",
            "a0=\"caf\u{e9}\"\ta1=\"\" msg=audit(1.000:2): type=X\n",
            "",
        ] {
            let mut entry = journal("type=USER_CMD msg=audit(1767323045.562:77): x").unwrap();
            entry["event"]["MESSAGE"] = json!(format!("USER_CMD {fields}"));
            let mut want = entry["event"].as_object().unwrap().clone();
            want.shift_remove("MESSAGE");
            let line = format!("type=USER_CMD msg=audit(1767323045.562:77): {fields}");
            want.insert("message".into(), json!(line));
            open_journal(entry["event"].as_object_mut().unwrap());
            assert_eq!(entry["event"], json!(want));
        }
    }

    fn assert_holds(name: &str, event: &Event, expect: &Map<String, Value>) {
        assert_ne!(
            event.get_str("event.kind"),
            Some("pipeline_error"),
            "{name}: {:?}",
            event.get("error")
        );
        for (path, want) in expect {
            assert_eq!(event.get(path), Some(want), "{name}: {path}");
        }
    }

    /// Whichever agent sent it, and whether auditd names the host in the line.
    #[test]
    fn an_audit_line_lands_the_same_from_every_shipper() {
        for case in cases().audit {
            for node in ["", "node=web1 "] {
                let line = format!("{node}{}", case.line);
                let mut sent = forms(&line);
                // An rsyslog template can write its tag with no colon.
                let tagged = format!("<134>Jan  2 03:04:05 web1 auditd {line}");
                sent.push(("rsyslog, no colon", received(&tagged)));
                let mut first = None;
                for (shipper, record) in sent {
                    let name = format!("{node}{} from {shipper}", case.name);
                    let (out, unread) = run(SYSMON.source, record);
                    assert_eq!(unread, [], "{name}");
                    assert_holds(&name, &out, &case.expect);
                    assert_eq!(out.get_str("data_stream.dataset"), Some("auditd.log"));
                    let unnamed = node.is_empty() && shipper.ends_with(", no name");
                    let host = (!unnamed).then_some("web1");
                    assert_eq!(out.get_str("host.name"), host, "{name}");
                    let got = said(&out);
                    assert_eq!(&got, first.get_or_insert_with(|| got.clone()), "{name}");
                }
            }
        }
    }

    /// As text or as Elastic Agent decodes it, which cuts the time to milliseconds.
    #[test]
    fn a_sysmon_event_lands_the_same_from_every_shipper() {
        for case in cases().sysmon {
            let (decoded, _) = run(
                SYSMON.source,
                json!({
                    "@timestamp": case.decoded["time_created"], "winlog": case.decoded,
                    "log": {"syslog": {"appname": "sysmon", "procid": "3638", "hostname": "web1"}},
                    "host": {"name": "web1"}, "event": {"provider": "Linux-Sysmon"},
                    "data_stream": {"type": "logs", "dataset": "sysmon_linux.log"},
                }),
            );
            assert_holds(&case.name, &decoded, &case.expect);
            let record = |event: &Event| {
                let mut said = said(event);
                said.retain(|path, _| path != "@timestamp" && path != "winlog.time_created");
                said
            };
            let namespace =
                r#"<Event xmlns="http://schemas.microsoft.com/win/2004/08/events/event">"#;
            let named = case.xml.replacen("<Event>", namespace, 1);
            assert_ne!(named, case.xml);
            for (shipper, sent) in forms(&case.xml).into_iter().chain(forms(&named)) {
                let name = format!("{} from {shipper}", case.name);
                let (out, unread) = run(SYSMON.source, sent);
                assert_eq!(unread, [], "{name}");
                assert_holds(&name, &out, &case.expect);
                assert_eq!(out.get_str("data_stream.dataset"), Some("sysmon_linux.log"));
                assert_eq!(record(&out), record(&decoded), "{name}");
            }
        }
    }

    #[test]
    fn a_sysmon_time_that_cannot_be_read_costs_the_time_alone() {
        for case in cases().sysmon {
            let (head, rest) = case.xml.split_once("SystemTime=\"").unwrap();
            let (_, rest) = rest.split_once('"').unwrap();
            let timed = |time: &str| format!("{head}SystemTime=\"{time}\"{rest}");
            let good = forms(&timed("2026-01-02T03:04:05.499152Z"));
            let utc = forms(&timed("2026-01-02 03:04:05.499152 UTC"));
            let bad = forms(&timed("yesterday"));
            for (((shipper, good), (_, utc)), (_, bad)) in good.into_iter().zip(utc).zip(bad) {
                let name = format!("{} from {shipper}", case.name);
                let (good, _) = run(SYSMON.source, good);
                let (utc, _) = run(SYSMON.source, utc);
                assert_eq!(said(&utc), said(&good), "{name}");

                let mut bad = bad;
                bad["@timestamp"] = json!("2026-01-02T03:04:06Z");
                let (bad, _) = run(SYSMON.source, bad);
                assert_holds(&name, &bad, &case.expect);
                assert!(bad.has_value("@timestamp"), "{name}");
                assert_eq!(
                    bad.get_str("winlog.time_created_text"),
                    Some("yesterday"),
                    "{name}"
                );
                let but_time = |event: &Event| {
                    let mut said = said(event);
                    said.retain(|path, _| {
                        path != "@timestamp" && !path.starts_with("winlog.time_created")
                    });
                    said
                };
                assert_eq!(but_time(&bad), but_time(&good), "{name}");
            }
        }
    }

    #[test]
    fn an_auditbeat_document_has_the_fields_of_the_records_it_merged() {
        for case in cases().merged {
            let (out, unread) = run(SYSMON.source, case.document.clone());
            assert_eq!(unread, [], "{}", case.name);
            assert_holds(&case.name, &out, &case.expect);

            let mut received = case.document;
            received["_source"] = json!("linux-endpoint");
            let (received, _) = run(SYSMON.source, received);
            assert_eq!(said(&received), said(&out), "{} received", case.name);
        }
    }

    /// `text` as each shipper sends it from a log server that took it from another host.
    fn central(text: &str) -> Vec<(&'static str, Value)> {
        let mut agent = agent(text);
        agent["host"]["name"] = json!("loghost");
        vec![
            (
                "Filebeat",
                json!({
                    "message": text, "agent": {"type": "filebeat"},
                    "host": {"name": "loghost", "ip": ["192.0.2.1"], "architecture": "arm64"},
                }),
            ),
            (
                "Fluent Bit",
                json!({"log": text, "_source": "linux-endpoint", "hostname": "loghost"}),
            ),
            (
                "Fluent Bit over Forward",
                json!({"message": text, "_source": "fluent", "hostname": "loghost"}),
            ),
            (
                "Fluent Bit's syslog parser",
                json!({
                    "message": text, "_source": "linux-endpoint", "hostname": "loghost",
                    "host": "web1", "ident": "app",
                }),
            ),
            ("OpenTelemetry", collected(text, Some("loghost"))),
            ("hyperi-agent", agent),
            (
                "rsyslog",
                received(&format!("<134>Jan  2 03:04:05 loghost app: {text}")),
            ),
        ]
    }

    #[test]
    fn a_real_name_wins_over_an_address_or_localhost() {
        let line = &cases().audit[0].line;
        for (name, mut record) in [
            (
                "a shipper that says LOCALHOST",
                json!({"host": {"name": "LOCALHOST"}, "hostname": "web1"}),
            ),
            (
                "a shipper that says localhost",
                json!({"host": {"name": "localhost"}, "hostname": "web1"}),
            ),
            (
                "a resource that holds an address",
                json!({
                    "_signal": "log", "resource": {"host.name": "192.0.2.9"},
                    "attributes": {"hostname": "web1"},
                }),
            ),
            (
                "a resource that says localhost",
                json!({
                    "_signal": "log", "resource": {"host.name": "localhost.localdomain"},
                    "attributes": {"hostname": "web1"},
                }),
            ),
            (
                "a text log beside a null message",
                json!({"message": null, "log": line, "hostname": "web1"}),
            ),
            (
                "an agent marker beside a split header",
                json!({
                    "_source": "linux-endpoint", "agent": {"type": "filebeat"},
                    "host": {"name": "loghost"}, "hostname": "web1", "facility": "local0",
                }),
            ),
        ] {
            if record.get("log").is_none() {
                record["message"] = json!(line);
            }
            let (out, unread) = run(SYSMON.source, record);
            assert_eq!(unread, [], "{name}");
            assert_eq!(out.get_str("host.name"), Some("web1"), "{name}");
        }
    }

    #[test]
    fn a_records_own_address_never_replaces_the_hosts_name() {
        for computer in ["192.0.2.9", "localhost"] {
            let mut record = json!({ "host": { "name": "web1" } });
            put_origin(record.as_object_mut().unwrap(), computer);
            assert_eq!(record["host"]["name"], "web1", "{computer}");
        }
    }

    #[test]
    fn a_fetched_audit_line_is_read() {
        let line = &cases().audit[0].line;
        let record = json!({ "_source_fetcher": "audit.unit", "_dfe_fetcher_raw_line": line });
        let (out, unread) = run(SYSMON.source, record);
        assert_eq!(unread, []);
        assert_eq!(out.get_str("data_stream.dataset"), Some("auditd.log"));
    }

    #[test]
    fn a_central_log_server_does_not_name_the_event() {
        let cases = cases();
        let call = &cases.audit[0].line;
        let fields = json!({
            "host": {"name": "loghost"}, "agent": {"type": "filebeat"},
            "auditd": {"log": {"record_type": "SYSCALL", "node": "web1", "sequence": 1}},
        });
        let decoded = json!({
            "host": {"name": "loghost"}, "agent": {"type": "filebeat"},
            "winlog": cases.sysmon[0].decoded,
        });
        let sent = central(&format!("node=web1 {call}"))
            .into_iter()
            .chain([("Elastic Agent", fields), ("Elastic Agent", decoded)])
            .chain(central(&format!("Jan  2 03:04:05 web1 app: {call}")))
            .chain(central(&cases.sysmon[0].xml));
        for (shipper, record) in sent {
            let (out, unread) = run(SYSMON.source, record);
            assert_eq!(unread, [], "{shipper}");
            assert_eq!(out.get_str("host.name"), Some("web1"), "{shipper}");
            assert_eq!(out.get("host.ip"), None, "{shipper}");
            assert_ne!(out.get_str("host.architecture"), Some("arm64"), "{shipper}");
            // The receiver took rsyslog's line, so no agent named the server.
            let server = (shipper != "rsyslog").then_some("loghost");
            assert_eq!(out.get_str("agent.name"), server, "{shipper}");
            assert_eq!(out.get_str("observer.name"), server, "{shipper}");
            if shipper == "Filebeat" {
                assert_eq!(out.get("observer.ip"), Some(&json!(["192.0.2.1"])));
            }
        }
    }

    #[test]
    fn the_host_of_an_audit_line_is_the_nearest_one_named() {
        let line = &cases().audit[0].line;
        for (name, head, shipper, want) in [
            (
                "the same host",
                "node=web1 ",
                "web1.example.com",
                "web1.example.com",
            ),
            ("an address", "node=192.0.2.9 ", "web1", "web1"),
            ("an address alone", "node=192.0.2.9 ", "", "192.0.2.9"),
            ("a header", "Jan  2 03:04:05 web2 auditd: ", "", "web2"),
            (
                "a header and a PRI",
                "<13>Jan  2 03:04:05 web2 ",
                "",
                "web2",
            ),
            (
                "a dated header",
                "2026-01-02T03:04:05.1+10:00 web2 app[1]: ",
                "",
                "web2",
            ),
            (
                "a 5424 header",
                "<13>1 2026-01-02T03:04:05Z web2 app - - - ",
                "",
                "web2",
            ),
            (
                "a header and a shipper",
                "Jan  2 03:04:05 web2 app: ",
                "web1",
                "web2",
            ),
            (
                "a header of the same host",
                "Jan  2 03:04:05 web1 app: ",
                "web1.example.com",
                "web1.example.com",
            ),
            (
                "an address in a header",
                "Jan  2 03:04:05 192.0.2.9 app: ",
                "web1",
                "web1",
            ),
            (
                "an address in a header alone",
                "Jan  2 03:04:05 192.0.2.9 app: ",
                "",
                "192.0.2.9",
            ),
            (
                "a header that says localhost",
                "Jan  2 03:04:05 localhost app: ",
                "web1",
                "web1",
            ),
            (
                "a header and a node",
                "Jan  2 03:04:05 relay1 app: node=web1 ",
                "",
                "web1",
            ),
            (
                "a header and an address",
                "Jan  2 03:04:05 web2 app: node=192.0.2.9 ",
                "",
                "web2",
            ),
            (
                "two full names",
                "node=web1.prod.example ",
                "web1.dev.example",
                "web1.prod.example",
            ),
            (
                "a header over a shipper that says localhost",
                "Jan  2 03:04:05 web2 app: ",
                "localhost",
                "web2",
            ),
            ("an empty node", "node= ", "web1", "web1"),
            ("a header with no host", "Jan  2 03:04:05 app[1]: ", "", ""),
        ] {
            let mut record = json!({"message": format!("{head}{line}")});
            if !shipper.is_empty() {
                record["host"] = json!({ "name": shipper });
            }
            let (out, _) = run(SYSMON.source, record);
            assert_eq!(out.get_str("host.name").unwrap_or_default(), want, "{name}");
        }
    }

    #[test]
    fn another_record_passes_through_whole_and_is_counted() {
        for record in [
            json!({"message": "Invalid user root from 192.0.2.1"}),
            json!({"message": "x type= y msg=audit(1.0:1): "}),
            json!({"message": "a msg=audit(1.0:1): type=EXECVE"}),
            json!({"message": r#"<Event><System><Provider Name="Eventlog"/></System></Event>"#}),
            json!({"log": {"level": "info"}, "message": null}),
        ] {
            let (out, unread) = run(SYSMON.source, record.clone());
            assert_eq!(out.as_value(), &record);
            assert_eq!(unread, [(Unread::UnknownType, 1)], "{record}");
        }
    }

    /// `log_format = RAW` writes the numbers alone.
    #[test]
    fn a_system_call_is_named_from_its_number_and_architecture() {
        for (arch, number, want) in [
            ("c000003e", "59", Some("execve")),
            ("c00000b7", "221", Some("execve")),
            ("40000003", "11", Some("execve")),
            ("40000003", "59", Some("oldolduname")),
            ("c000003e", "99999", None),
            ("80000016", "11", None),
        ] {
            let line =
                format!("type=SYSCALL msg=audit(1.0:1): arch={arch} syscall={number} success=yes");
            let name = format!("{arch} {number}");
            let (out, _) = run(SYSMON.source, json!({"message": line}));
            assert_eq!(out.get_str("auditd.log.SYSCALL"), want, "{name}");

            let enriched = format!("{line}\u{1d}ARCH=any SYSCALL=its_own");
            let (out, _) = run(SYSMON.source, json!({ "message": enriched }));
            assert_eq!(out.get_str("auditd.log.SYSCALL"), Some("its_own"), "{name}");
        }
    }

    #[test]
    fn a_record_is_the_one_its_text_starts_with() {
        let xml = r#"<Event><System><Provider Name="Linux-Sysmon"/></System></Event>"#;
        let audit = "type=EXECVE msg=audit(1.0:1): a0=x";
        let windows = r#"<Event><System><Provider Name="Microsoft-Windows-Sysmon"/></System><EventData><Data Name="CommandLine">find "Linux-Sysmon"</Data></EventData></Event>"#;
        for (text, want) in [
            (format!("{audit} {xml}"), Some((&AUDITD, 0))),
            (format!("auditd: node=web1 {audit}"), Some((&AUDITD, 8))),
            (format!("web1 {audit}"), Some((&AUDITD, 5))),
            (format!("sysmon: {xml} {audit}"), Some((&SYSMON, 8))),
            ("msg=audit(1.0:1): ".to_owned(), None),
            (windows.to_owned(), None),
        ] {
            assert_eq!(in_text(&text), want, "{text}");
        }
    }

    #[test]
    fn xml_cut_short_fails_and_says_why() {
        let case = cases().sysmon.remove(0);
        let mut event = Event::new(json!({ "message": &case.xml[..300] }));
        let error = Endpoint.transform(&mut event).expect_err("cut short");
        assert!(error.to_string().contains("event XML"), "{error}");
    }
}
