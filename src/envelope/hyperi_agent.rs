// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! hyperi-agent's records, laid out as the Beats document each pipeline was written for.
//!
//! The agent puts what it read under `event`: a Windows event as `system`, `event_data` and
//! `message`, a file's line as `message`, `path` and `offset`. No value is ever parsed out of a
//! Windows event's `message`. A journal entry has journald's own names.
//!
//! Over OTLP a record is attributes, which `attributes.rs` puts back.
//!
//! A record no pipeline here reads keeps every field as it arrived, counted by [`Unread`].

mod attributes;
mod task_names;

use super::linux::is_vague;
use std::borrow::Cow;

use dfe_runtime::Event;
use dfe_runtime::date_formats::parse_date;
use serde_json::{Map, Value, json};

use super::{compliance, linux, macos};
pub(super) use attributes::is_ours;
use task_names::{is_task, opcode_name, task_name};

/// Why a record passed through with no transform run on it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unread {
    /// A source reads it, but not the one that is configured.
    OtherSource,
    /// A Windows record with no `event.system`: a gap, or an event that did not render.
    NoSystem,
    /// Not a Windows event, an audit line or a macOS record this build knows.
    UnknownType,
    /// A sender's whole `{"events": [...]}` body, which nothing upstream split.
    UnsplitBatch,
}

impl Unread {
    /// Every reason, in the order [`UnreadCounts`] holds them.
    pub const ALL: [Self; 4] = [
        Self::OtherSource,
        Self::NoSystem,
        Self::UnknownType,
        Self::UnsplitBatch,
    ];

    /// The `reason` label of `endpoint_unread_total`.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::OtherSource => "other_source",
            Self::NoSystem => "no_system",
            Self::UnknownType => "unknown_type",
            Self::UnsplitBatch => "unsplit_batch",
        }
    }
}

/// How many records each reason passed through.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct UnreadCounts([usize; Unread::ALL.len()]);

impl UnreadCounts {
    /// Count one record.
    pub const fn add(&mut self, reason: Unread) {
        self.0[reason as usize] += 1;
    }

    /// Each reason that passed a record through, and how many.
    pub fn seen(self) -> impl Iterator<Item = (Unread, usize)> {
        Unread::ALL
            .into_iter()
            .zip(self.0)
            .filter(|(_, count)| *count > 0)
    }
}

/// A source whose pipeline reads one kind of record.
#[derive(Debug, PartialEq, Eq)]
pub struct Reader {
    /// The registered source.
    pub source: &'static str,
    /// Its data stream.
    pub dataset: &'static str,
    /// The one Windows channel it reads, or `None` where it reads none or any.
    pub(super) channel: Option<&'static str>,
}

const fn channel(source: &'static str, dataset: &'static str, name: &'static str) -> Reader {
    Reader {
        source,
        dataset,
        channel: Some(name),
    }
}

/// The data stream of the source that reads every Windows channel.
pub(super) const FORWARDED: &str = "windows.forwarded";

/// The reader of a Windows channel with no source of its own.
static ANY_CHANNEL: Reader = Reader {
    source: "filebeat.windows_forwarded.default",
    dataset: FORWARDED,
    channel: None,
};

/// The reader of a line the Linux audit daemon wrote.
pub(super) static AUDITD: Reader = Reader {
    source: "filebeat.auditd_log.default",
    dataset: "auditd.log",
    channel: None,
};

/// The reader of each Windows channel, the busiest first.
static CHANNELS: [Reader; 11] = [
    channel(
        "filebeat.windows_sysmon_operational.default",
        "windows.sysmon_operational",
        "Microsoft-Windows-Sysmon/Operational",
    ),
    channel(
        "filebeat.system_security.default",
        "system.security",
        "Security",
    ),
    channel(
        "filebeat.windows_powershell_operational.default",
        "windows.powershell_operational",
        "Microsoft-Windows-PowerShell/Operational",
    ),
    channel("filebeat.system_system.default", "system.system", "System"),
    channel(
        "filebeat.system_application.default",
        "system.application",
        "Application",
    ),
    channel(
        "filebeat.windows_powershell.default",
        "windows.powershell",
        "Windows PowerShell",
    ),
    channel(
        "filebeat.windows_windows_defender.default",
        "windows.windows_defender",
        "Microsoft-Windows-Windows Defender/Operational",
    ),
    channel(
        "filebeat.windows_applocker_exe_and_dll.default",
        "windows.applocker_exe_and_dll",
        "Microsoft-Windows-AppLocker/EXE and DLL",
    ),
    channel(
        "filebeat.windows_applocker_msi_and_script.default",
        "windows.applocker_msi_and_script",
        "Microsoft-Windows-AppLocker/MSI and Script",
    ),
    channel(
        "filebeat.windows_applocker_packaged_app_deployment.default",
        "windows.applocker_packaged_app_deployment",
        "Microsoft-Windows-AppLocker/Packaged app-Deployment",
    ),
    channel(
        "filebeat.windows_applocker_packaged_app_execution.default",
        "windows.applocker_packaged_app_execution",
        "Microsoft-Windows-AppLocker/Packaged app-Execution",
    ),
];

/// The source of every Windows channel, of the audit log and of Sysmon for Linux.
pub(super) fn readers() -> impl Iterator<Item = &'static Reader> {
    CHANNELS
        .iter()
        .chain([&ANY_CHANNEL, &AUDITD, &linux::SYSMON])
}

/// The `source.type` of a Windows event, a gap in one or an event that did not render.
const WINDOWS_EVENT_LOG: &str = "windows_event_log";

/// The `host.name` the agent gives a forwarded event once it has named as many hosts as it keeps.
/// The event's own host is still in `system.computer`.
const UNKNOWN_FORWARDER: &str = "unknown-forwarder";

/// The key a default HTTP body holds its records under, the agent's and
/// edge-integration-macos's alike.
pub(super) const BATCH: &str = "events";

/// The keys every record has. `collected` is the one no other producer writes. A site can leave
/// out `agent` and parts of `host`.
const RECORD_KEYS: [&str; 4] = ["collected", "id", "source", "event"];

/// Which of the agent's two documents this is, as the detected variant.
///
/// The length tests come first because this runs on every event of every source, and a bare
/// Beats event is told apart by its two keys with no lookup.
pub(super) fn variant(keys: &Map<String, Value>) -> Option<Cow<'static, str>> {
    if let Some(first) = first_of_batch(keys) {
        return record_type(first).map(|_| Cow::Borrowed(BATCH));
    }
    if keys.len() < RECORD_KEYS.len() {
        return None;
    }
    record_type(keys).map(|kind| match kind {
        WINDOWS_EVENT_LOG => Cow::Borrowed(WINDOWS_EVENT_LOG),
        "file" => Cow::Borrowed("file"),
        other => super::safe_variant(other),
    })
}

/// The first record of a body nothing has split.
pub(super) fn first_of_batch(keys: &Map<String, Value>) -> Option<&Map<String, Value>> {
    // The receiver adds up to three stamps beside the one key.
    if keys.len() > 4 || !keys.keys().any(|key| key == BATCH) {
        return None;
    }
    keys.get(BATCH)?.as_array()?.first()?.as_object()
}

/// The `source.type` of a record, or `None` where `keys` is not one.
fn record_type(keys: &Map<String, Value>) -> Option<&str> {
    if !RECORD_KEYS.iter().all(|key| keys.contains_key(*key)) || !keys.get("event")?.is_object() {
        return None;
    }
    keys.get("source")?.get("type")?.as_str()
}

/// The Windows event of a record that holds one.
pub(super) fn windows_body(keys: &Map<String, Value>) -> Option<&Value> {
    let kind = record_type(keys)?;
    keys.get("event").filter(|_| kind == WINDOWS_EVENT_LOG)
}

/// The detected variant of `keys` and the source that reads it, or `None` where the agent did not
/// write it. A compliance record is looked for only where `reads_records` says to.
pub(super) fn claim(
    keys: &Map<String, Value>,
    reads_records: bool,
) -> Option<(Cow<'static, str>, Result<&'static Reader, Unread>)> {
    let variant = variant(keys)?;
    let found = if variant == BATCH {
        Err(Unread::UnsplitBatch)
    } else {
        reader(keys, reads_records)?
    };
    Some((variant, found))
}

/// The source that reads the agent's record in `keys`.
fn reader(
    keys: &Map<String, Value>,
    reads_records: bool,
) -> Option<Result<&'static Reader, Unread>> {
    let body = keys.get("event")?;
    if let Some(body) = windows_body(keys) {
        let ours = reads_records.then(|| compliance::of_windows_body(body));
        return Some(ours.flatten().map_or_else(|| channel_reader(body), Ok));
    }
    if reads_records && let Some(found) = body.as_object().and_then(compliance::of_body) {
        return Some(found);
    }
    if let Some(reader) = body.as_object().and_then(macos::of_body) {
        return Some(Ok(reader));
    }
    // Read off the line, because the source that tails it can have any name and path.
    let line = body.get("message").and_then(Value::as_str);
    let found = line.and_then(linux::in_text).map(|(reader, _)| reader);
    let found = found.or_else(|| linux::in_journal(body.as_object()?));
    Some(found.ok_or(Unread::UnknownType))
}

fn channel_reader(body: &Value) -> Result<&'static Reader, Unread> {
    let system = body.get("system").ok_or(Unread::NoSystem)?;
    let name = system.get("channel").and_then(Value::as_str);
    Ok(reader_of(name.unwrap_or_default()))
}

/// The source that reads the Windows channel with this `name`.
pub(super) fn reader_of(name: &str) -> &'static Reader {
    let own = CHANNELS.iter().find(|reader| {
        reader
            .channel
            .is_some_and(|channel| channel.eq_ignore_ascii_case(name))
    });
    own.unwrap_or(&ANY_CHANNEL)
}

/// Put `value` at `key` of the object at `parent`, which is made where there is none.
pub(super) fn put(map: &mut Map<String, Value>, parent: &str, key: &str, value: Value) {
    let slot = map.entry(parent).or_insert(Value::Null);
    if let Value::Object(object) = slot {
        object.insert(key.to_owned(), value);
    } else {
        *slot = json!({ key: value });
    }
}

/// The APP-NAME the agent's syslog output writes, and its `agent.type`.
const APP_NAME: &str = "hyperi-agent";

/// The key of what the agent says of a record that ECS has no field for.
const OWN: &str = "hyperi_agent";

/// Open a record the agent sent over OTLP or over syslog, and lay out one whose line no endpoint
/// source reads as any shipper's line.
///
/// # Errors
///
/// Where the text of a syslog message was cut short, so it is not JSON.
pub(super) fn open(event: &mut Event) -> crate::Result<()> {
    if let Some(log) = event.as_value_mut().as_object_mut() {
        attributes::open(log)?;
    }
    open_message(event)?;
    if event.as_value().as_object().is_some_and(is_any_line) {
        unwrap(event)?;
    }
    Ok(())
}

/// Whether `record` is one of the agent's with a line that names no endpoint source.
fn is_any_line(record: &Map<String, Value>) -> bool {
    let line = || record.get("event")?.get("message")?.as_str();
    record_type(record).is_some_and(|kind| !attributes::NO_MESSAGE.contains(&kind))
        && line().is_some()
        // A record that does not match its contract stays as it came.
        && !is_compliance(record)
        && matches!(reader(record, false), Some(Err(Unread::UnknownType)))
}

/// Whether what the agent read is a compliance record.
fn is_compliance(record: &Map<String, Value>) -> bool {
    record
        .get("event")
        .and_then(Value::as_object)
        .is_some_and(compliance::is_record)
}

/// Whether an opened `event` is a record of the agent's that holds a compliance record.
pub(super) fn holds_record(event: &Event) -> bool {
    let record = event.as_value().as_object();
    record.is_some_and(|record| record_type(record).is_some() && is_compliance(record))
}

/// Whether the agent sent `keys` in a form [`open`] changes, and it may hold a compliance record.
/// With `any`, whatever it holds.
pub(super) fn may_hold_record(keys: &Map<String, Value>, any: bool) -> bool {
    if keys.get("appname").is_some_and(|name| name == APP_NAME) {
        return any
            || match said(keys) {
                Some(text) => text.contains(r#""class_uid""#),
                None => keys
                    .get("json")
                    .and_then(Value::as_object)
                    .is_some_and(is_compliance),
            };
    }
    any && record_type(keys).is_some() || attributes::may_hold_record(keys, any)
}

/// The text of a syslog message, or `None` where it is blank.
fn said(keys: &Map<String, Value>) -> Option<&str> {
    let text = keys.get("message")?.as_str()?;
    (!text.trim().is_empty()).then_some(text)
}

/// Whether [`open`] laid out `record` as a line.
pub(super) fn is_line(record: &Map<String, Value>) -> bool {
    record.contains_key(OWN)
        && record
            .get("agent")
            .and_then(|agent| agent.get("type"))
            .is_some_and(|kind| kind == APP_NAME)
}

/// Open a record sent over syslog: the JSON text of `message`, or the object under `json` where
/// the receiver parsed it.
///
/// The `_` keys beside it are the receiver's and stay. The record's own, less `_tags`, go: the
/// receiver never read them, so none of them may pick the table or the tenant.
fn open_message(event: &mut Event) -> crate::Result<()> {
    if event.get_str("appname") != Some(APP_NAME) {
        return Ok(());
    }
    let Some(keys) = event.as_value().as_object() else {
        return Ok(());
    };
    let mut record = match said(keys) {
        Some(text) if text.starts_with('{') => Event::from_json(text)?,
        Some(_) => return Ok(()),
        None => match keys.get("json") {
            Some(Value::Object(parsed)) if record_type(parsed).is_some() => {
                Event::new(Value::Object(parsed.clone()))
            }
            _ => return Ok(()),
        },
    };
    let (Some(record), Some(delivery)) = (
        record.as_value_mut().as_object_mut(),
        event.as_value_mut().as_object_mut(),
    ) else {
        return Ok(());
    };
    if record_type(record).is_none() {
        return Ok(());
    }
    record.retain(|key, _| !key.starts_with('_') || key == "_tags");
    delivery.retain(|key, _| key.starts_with('_') && !super::RECEIVER_KEYS.contains(&key.as_str()));
    delivery.append(record);
    Ok(())
}

/// Rewrite a record as the Beats document of the same event.
///
/// Every top-level key not named here stays where it is, `threat`, `tags`, `fields`, `_source`
/// and `_org_id` among them.
///
/// # Errors
///
/// Where a macOS record a file source read as text is not JSON.
pub(super) fn unwrap(event: &mut Event) -> crate::Result<()> {
    let Some(record) = event.as_value_mut().as_object_mut() else {
        return Ok(());
    };
    let Some(windows) = record_type(record).map(|kind| kind == WINDOWS_EVENT_LOG) else {
        return Ok(());
    };

    let mut out = Map::with_capacity(record.len() + 8);
    let mut ecs = Map::new();
    let mut own = Map::new();
    let mut body = Map::new();
    let mut time = None;
    for (key, value) in std::mem::take(record) {
        match (key.as_str(), value) {
            ("id", value) => {
                ecs.insert(key, value);
            }
            ("time", value) => time = Some(value),
            ("collected", value) => {
                ecs.insert("created".into(), value);
            }
            ("host", Value::Object(host)) => put_host(&mut out, host),
            ("agent", Value::Object(agent)) => {
                for (name, value) in agent {
                    put(&mut out, "agent", &name, value);
                }
            }
            // ECS's `source` is the sender of a network event.
            ("source" | "stream" | "seq", value) => {
                own.insert(key, value);
            }
            ("event", Value::Object(event)) => body = event,
            (_, value) => {
                out.insert(key, value);
            }
        }
    }
    put(&mut out, "agent", "type", json!(APP_NAME));
    if let Some(time) = time.or_else(|| ecs.get("created").cloned()) {
        out.insert("@timestamp".into(), time);
    }

    let mut record_body = None;
    if windows {
        put_windows(&mut out, &mut ecs, body);
    } else if compliance::is_record(&body) {
        record_body = Some(body);
    } else if macos::of_body(&body).is_some() {
        let (record, line) = macos::record_in(body)?;
        put_line(&mut out, &mut own, line);
        macos::lay_out(&mut out, &mut ecs, record, macos::Found::Inside);
    } else {
        linux::open_journal(&mut body);
        put_line(&mut out, &mut own, body);
    }
    out.insert("event".into(), Value::Object(ecs));
    out.insert(OWN.into(), Value::Object(own));
    if let Some(body) = record_body {
        compliance::lay_out_body(&mut out, body);
    }
    *record = out;
    Ok(())
}

/// The host the event belongs to, and in `agent.name`, as Beats has it, the host that sent it.
fn put_host(out: &mut Map<String, Value>, host: Map<String, Value>) {
    let mut origin = Map::new();
    let mut via = None;
    for (key, value) in host {
        match (key.as_str(), value) {
            ("via", value) => via = Some(value),
            ("os", Value::String(os)) => {
                origin.insert(key, json!({ "type": os }));
            }
            (_, value) => {
                origin.insert(key, value);
            }
        }
    }
    if let Some(sender) = via.or_else(|| origin.get("name").cloned()) {
        put(out, "agent", "name", sender);
    }
    out.insert("host".into(), Value::Object(origin));
}

/// A line of a file, laid out as the log input does.
fn put_line(out: &mut Map<String, Value>, own: &mut Map<String, Value>, body: Map<String, Value>) {
    let mut log = Map::new();
    for (key, value) in body {
        match key.as_str() {
            "message" => {
                out.insert(key, value);
            }
            "path" => {
                log.insert("file".into(), json!({ "path": value }));
            }
            "offset" => {
                log.insert(key, value);
            }
            _ => {
                own.insert(key, value);
            }
        }
    }
    if !log.is_empty() {
        out.insert("log".into(), Value::Object(log));
    }
}

/// The level names of `winmeta.xml`, by number. Windows shows zero, "always logged", as
/// information.
const LEVELS: [&str; 6] = [
    "information",
    "critical",
    "error",
    "warning",
    "information",
    "verbose",
];

/// The opcode names of `winmeta.xml`, by number.
const OPCODES: [&str; 10] = [
    "Info",
    "Start",
    "Stop",
    "DCStart",
    "DCStop",
    "Extension",
    "Reply",
    "Resume",
    "Suspend",
    "Send",
];

const AUDIT_FAILURE: u64 = 0x0010_0000_0000_0000;
const AUDIT_SUCCESS: u64 = 0x0020_0000_0000_0000;

/// The keyword names of `winmeta.xml`, by bit.
const KEYWORDS: [(u64, &str); 7] = [
    (0x0001_0000_0000_0000, "Response Time"),
    (0x0002_0000_0000_0000, "WDI Context"),
    (0x0004_0000_0000_0000, "WDI Diag"),
    (0x0008_0000_0000_0000, "SQM"),
    (AUDIT_FAILURE, "Audit Failure"),
    (AUDIT_SUCCESS, "Audit Success"),
    (0x0080_0000_0000_0000, "Classic"),
];

/// Name the host an event came from, where a collector sent it.
///
/// The collector is in `agent.name`, as Beats has it, and what it said of itself goes to
/// `observer`, because its addresses are not the event's host's.
pub(super) fn put_origin(out: &mut Map<String, Value>, computer: &str) {
    // A short name is its FQDN's host, and two different FQDNs are two hosts.
    let short_of = |short: &str, long: &str| {
        !short.contains('.') && short.eq_ignore_ascii_case(long.split('.').next().unwrap_or(long))
    };
    let host = out.get("host").and_then(|host| host.get("name"));
    let Some(collector) = host.and_then(Value::as_str) else {
        put(out, "host", "name", json!(computer));
        return;
    };
    // An address or localhost never replaces a name.
    if is_vague(computer) && !is_vague(collector) {
        return;
    }
    if collector.eq_ignore_ascii_case(computer)
        || short_of(collector, computer)
        || short_of(computer, collector)
    {
        return;
    }
    let collector = json!(collector);
    if out
        .get("agent")
        .is_none_or(|agent| agent.get("name").is_none())
    {
        put(out, "agent", "name", collector);
    }
    let host = out.insert("host".into(), json!({ "name": computer }));
    out.entry("observer").or_insert(host.unwrap_or_default());
}

/// A Windows event, laid out as the winlog input does.
pub(super) fn put_windows(
    out: &mut Map<String, Value>,
    ecs: &mut Map<String, Value>,
    body: Map<String, Value>,
) {
    let mut winlog = Map::new();
    let mut data = Map::new();
    ecs.insert("kind".into(), json!("event"));
    for (key, value) in body {
        match (key.as_str(), value) {
            ("system", Value::Object(system)) => {
                if let Some(level) = put_system(&mut winlog, ecs, system) {
                    put(out, "log", "level", level);
                }
            }
            ("message", Value::String(text)) => {
                out.insert(key, Value::String(unix_lines(text)));
            }
            ("event_data", Value::Object(named)) => {
                data.extend(named.into_iter().filter_map(present));
            }
            ("data", Value::Array(unnamed)) => {
                let numbered = (1..).zip(unnamed);
                data.extend(
                    numbered.filter_map(|(n, value)| present((format!("param{n}"), value))),
                );
            }
            ("binary", value) => data.extend(present(("Binary".into(), value))),
            ("user_data", value) => {
                winlog.insert(key, user_data(value));
            }
            (_, value) => {
                winlog.insert(key, value);
            }
        }
    }
    if !data.is_empty() {
        winlog.insert("event_data".into(), Value::Object(data));
    }
    let host = out.get("host").and_then(|host| host.get("name"));
    if let Some(computer) = winlog.get("computer_name")
        && host.is_none_or(|name| name == UNKNOWN_FORWARDER)
    {
        put(out, "host", "name", computer.clone());
    }
    settle_time(&mut winlog);
    out.insert("winlog".into(), Value::Object(winlog));
}

/// Leave in `winlog.time_created` only a time the pipelines can read, because they end on any other.
///
/// The text of one that can't be read goes to `winlog.time_created_text`.
pub(super) fn settle_time(winlog: &mut Map<String, Value>) {
    let is_read = |time: &str| parse_date(time, &["ISO8601"], None).is_some();
    let said = match winlog.get("time_created") {
        None | Some(Value::Null) => return,
        Some(Value::String(said)) if is_read(said) => return,
        Some(said) => text(said.clone()),
    };
    winlog.shift_remove("time_created");
    // An exported log can have `2026-01-02 03:04:05.499152 UTC`.
    let utc = said.strip_suffix(" UTC");
    let time = utc.map(|time| format!("{}Z", time.replacen(' ', "T", 1)));
    let (key, time) = match time.filter(|time| is_read(time)) {
        Some(time) => ("time_created", time),
        None => ("time_created_text", said),
    };
    winlog.insert(key.into(), Value::String(time));
}

/// Put the time of the event in `winlog` where Beats has it, or where it has none that can be
/// read, the time the record has, else when it was collected.
pub(super) fn put_time(document: &mut Map<String, Value>) {
    let time = |object: &str, key: &str| document.get(object)?.get(key).cloned();
    if let Some(time) = time("winlog", "time_created") {
        document.insert("@timestamp".into(), time);
    } else if let Some(read) = time("event", "created").or_else(|| time("event", "ingested")) {
        document.entry("@timestamp").or_insert(read);
    }
}

/// The `System` block, returning what `log.level` is.
fn put_system(
    winlog: &mut Map<String, Value>,
    ecs: &mut Map<String, Value>,
    system: Map<String, Value>,
) -> Option<Value> {
    let number = |key: &str| system.get(key).and_then(Value::as_u64);
    let provider = system.get("provider").and_then(Value::as_str);
    let provider = provider.unwrap_or_default();
    let task = task_name(provider, number("event_id"), number("task"));
    let opcode = system.get("opcode").and_then(|number| {
        let own = || opcode_name(provider, number.as_u64()?).map(|name| json!(name));
        named(&OPCODES, number).or_else(own)
    });
    let mut level = None;
    // The agent writes each number before its text, which replaces it.
    for (key, value) in system {
        match key.as_str() {
            "provider" => {
                ecs.insert("provider".into(), value.clone());
                winlog.insert("provider_name".into(), value);
            }
            "event_id" => {
                let code = Value::String(text(value));
                ecs.insert("code".into(), code.clone());
                winlog.insert(key, code);
            }
            "level" => level = named(&LEVELS, &value),
            "level_text" => {
                level = level.or_else(|| Some(json!(value.as_str()?.to_lowercase())));
            }
            "task" | "opcode" => {
                winlog.insert(key, Value::String(text(value)));
            }
            "task_text" => {
                ecs.insert("action".into(), value.clone());
                winlog.insert("task".into(), value);
            }
            "opcode_text" => {
                winlog.insert("opcode".into(), value);
            }
            "keywords" => put_keywords(winlog, ecs, &value),
            "process_id" => put(winlog, "process", "pid", value),
            "thread_id" => put(winlog, "process", "thread", json!({ "id": value })),
            "user_id" => put(winlog, "user", "identifier", value),
            "computer" => {
                winlog.insert("computer_name".into(), value);
            }
            _ => {
                winlog.insert(key, value);
            }
        }
    }
    // A text is in the host's language and can be another event's, so a number's name wins.
    if let Some(name) = task {
        ecs.insert("action".into(), json!(name));
        winlog.insert("task".into(), json!(name));
    }
    if let Some(name) = opcode {
        winlog.insert("opcode".into(), name);
    }
    level
}

/// The names of the mask's bits, and the outcome its two audit bits give.
fn put_keywords(winlog: &mut Map<String, Value>, ecs: &mut Map<String, Value>, mask: &Value) {
    let Some(bits) = mask.as_str().and_then(keyword) else {
        return;
    };
    let names: Vec<Value> = KEYWORDS
        .iter()
        .filter(|(bit, _)| bits & bit != 0)
        .map(|(_, name)| json!(name))
        .collect();
    if !names.is_empty() {
        winlog.insert("keywords".into(), Value::Array(names));
    }
    if bits & AUDIT_FAILURE != 0 {
        ecs.insert("outcome".into(), json!("failure"));
    } else if bits & AUDIT_SUCCESS != 0 {
        ecs.insert("outcome".into(), json!("success"));
    }
}

/// The bits of a keyword sent by its name, or of a mask sent in hex.
pub(super) fn keyword(text: &str) -> Option<u64> {
    if let Some(hex) = text.strip_prefix("0x") {
        return u64::from_str_radix(hex, 16).ok();
    }
    let found = KEYWORDS.iter().find(|(_, name)| *name == text);
    found.map(|(bit, _)| *bit)
}

/// Whether `text` is a name the tables have for the `level`, `task` or `opcode` of an event of
/// `provider`'s.
pub(super) fn is_name(provider: &str, key: &str, text: &str) -> bool {
    match key {
        "level" => LEVELS.iter().any(|name| name.eq_ignore_ascii_case(text)),
        "task" => is_task(provider, text),
        "opcode" => {
            let is_own = |opcode| opcode_name(provider, opcode) == Some(text);
            OPCODES.contains(&text) || (10..=255).any(is_own)
        }
        _ => false,
    }
}

/// The name `number` has in `names`.
fn named(names: &[&str], number: &Value) -> Option<Value> {
    let at = usize::try_from(number.as_u64()?).ok()?;
    names.get(at).map(|name| json!(name))
}

/// `value` as text, a string's own.
pub(super) fn text(value: Value) -> String {
    match value {
        Value::String(text) => text,
        other => other.to_string(),
    }
}

/// An `EventData` pair, `None` for the empty value the winlog input leaves out.
fn present((name, value): (String, Value)) -> Option<(String, Value)> {
    match value {
        Value::Null => None,
        Value::String(text) if text.is_empty() => None,
        Value::String(text) => Some((name, Value::String(unix_lines(text)))),
        value => Some((name, value)),
    }
}

/// `text` with `\n` line ends, and none at the end of it.
fn unix_lines(mut text: String) -> String {
    if text.contains("\r\n") {
        text = text.replace("\r\n", "\n");
    }
    text.truncate(text.trim_end_matches('\n').len());
    text
}

/// `UserData`'s one element as the winlog input flattens it: its children, and its own name in
/// `xml_name`.
fn user_data(value: Value) -> Value {
    let is_attribute = |name: &str| name.starts_with('@');
    let Value::Object(outer) = value else {
        return value;
    };
    let elements = outer.keys().filter(|name| !is_attribute(name)).count();
    let mut flat = Map::new();
    for (name, value) in &outer {
        if let (1, false, Value::Object(children)) = (elements, is_attribute(name), value) {
            flat.insert("xml_name".into(), json!(name));
            flat.extend(
                children
                    .iter()
                    .filter(|(name, _)| !is_attribute(name))
                    .map(|(name, value)| (name.clone(), value.clone())),
            );
        }
    }
    Value::Object(if flat.is_empty() { outer } else { flat })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
pub(super) mod tests {
    use std::collections::BTreeMap;

    pub use super::attributes::tests::over_otlp;
    use super::*;
    use crate::conf::SourceConf;
    use crate::envelope::{EnvelopeSetting, Resolver};
    use crate::pipeline::transform_batch_resolved;
    use crate::registry;

    /// One event as the agent sends it and as a beat does, and the source that reads both.
    #[derive(serde::Deserialize)]
    pub struct Case {
        pub name: String,
        pub source: String,
        pub record: Value,
        pub beats: Value,
        /// What the pipeline has to make of it, so the two never agree on nothing.
        pub expect: Map<String, Value>,
    }

    pub fn cases() -> Vec<Case> {
        serde_json::from_str(include_str!("../../tests/hyperi_agent/records.json"))
            .expect("the records are cases")
    }

    /// `event` through `source` as the service runs it, and why it was passed through.
    pub fn run(source: &str, event: Value) -> (Event, Vec<(Unread, usize)>) {
        let source = registry::source(source).expect("registered");
        let resolver = Resolver::new(EnvelopeSetting::Auto, source.framing, source.dataset);
        let (mut out, outcome, envelopes) = transform_batch_resolved(
            source.transform,
            &resolver,
            &SourceConf::default(),
            vec![Event::new(event)],
        );
        assert_eq!(outcome.emitted, 1, "{outcome:?}");
        (out.remove(0), envelopes.unread.seen().collect())
    }

    /// Every leaf of `event` by its path, less what names the sender rather than the event.
    pub fn fields(event: &Event) -> BTreeMap<String, Value> {
        const SENDER: [&str; 7] = [
            "agent.",
            "data_stream.",
            "input.",
            "hyperi_agent.",
            "event.id",
            "event.ingested",
            "host.id",
        ];
        fn walk(path: &str, value: &Value, out: &mut BTreeMap<String, Value>) {
            match value {
                Value::Object(map) if !map.is_empty() => {
                    for (key, value) in map {
                        let dot = if path.is_empty() { "" } else { "." };
                        walk(&format!("{path}{dot}{key}"), value, out);
                    }
                }
                leaf => {
                    out.insert(path.to_owned(), leaf.clone());
                }
            }
        }
        let mut out = BTreeMap::new();
        walk("", event.as_value(), &mut out);
        out.retain(|path, _| !SENDER.iter().any(|prefix| path.starts_with(prefix)));
        out
    }

    /// An ATT&CK label as hyperi-agent writes one, a parent apart from its sub-technique.
    pub fn attack_label() -> Value {
        json!({
            "framework": "MITRE ATT&CK",
            "technique": {
                "id": ["T1053", "T1033"],
                "name": ["Scheduled Task/Job", "System Owner/User Discovery"],
                "subtechnique": {"id": ["T1053.003"], "name": ["Cron"]},
            },
            "tactic": {"id": ["TA0002", "TA0007"], "name": ["Execution", "Discovery"]},
        })
    }

    /// What a sender says of itself on every record.
    pub fn tag(dataset: &str) -> Value {
        json!({"hyperi": {"product": "hyperi-agent", "dataset": dataset}})
    }

    #[test]
    fn a_record_gives_the_fields_its_beats_form_gives() {
        let forwarded = "filebeat.windows_forwarded.default";
        for case in cases() {
            let windows = case.source != AUDITD.source;
            for source in [Some(case.source.as_str()), windows.then_some(forwarded)]
                .into_iter()
                .flatten()
            {
                let name = format!("{} through {source}", case.name);
                let (ours, unread) = run(source, case.record.clone());
                let (theirs, _) = run(source, case.beats.clone());
                assert_eq!(unread, [], "{name}");
                assert_eq!(fields(&ours), fields(&theirs), "{name}");
                assert_ne!(
                    ours.get_str("event.kind"),
                    Some("pipeline_error"),
                    "{name}: {:?}",
                    ours.get("error")
                );
            }
            let (ours, _) = run(&case.source, case.record);
            for (path, want) in &case.expect {
                assert_eq!(ours.get(path), Some(want), "{}: {path}", case.name);
            }
            assert_eq!(ours.get_str("agent.type"), Some("hyperi-agent"));
        }
    }

    /// A channel no pipeline here reads still comes out as the winlog input lays it out.
    #[test]
    fn a_channel_with_no_pipeline_gives_the_fields_its_beats_form_gives() {
        for channel in ["PowerShellCore/Operational", "Vendor-App/Operational"] {
            for mut case in cases().into_iter().filter(|c| c.source != AUDITD.source) {
                let name = format!("{} on {channel}", case.name);
                case.record["event"]["system"]["channel"] = json!(channel);
                case.beats["winlog"]["channel"] = json!(channel);
                let (ours, unread) = run(ANY_CHANNEL.source, case.record);
                let (theirs, _) = run(ANY_CHANNEL.source, case.beats);
                assert_eq!(unread, [], "{name}");
                assert_eq!(fields(&ours), fields(&theirs), "{name}");
                assert_eq!(ours.get_str("winlog.channel"), Some(channel), "{name}");
                assert_eq!(
                    ours.get("event.code"),
                    ours.get("winlog.event_id"),
                    "{name}"
                );
            }
        }
    }

    /// Windows can give an event the task and opcode text of another, with its numbers right.
    #[test]
    fn a_wrong_task_or_opcode_text_gives_way_to_the_number() {
        const CREATE: &str = "Process Create (rule: ProcessCreate)";
        const REMOTE: &str = "Execute a Remote Command";
        // What the Sysmon pipeline gives an event 1.
        const CREATED: &str = "Process creation";
        for (case, changes, task, action, opcode) in [
            (
                0,
                json!({"task_text": "Process terminated (rule: ProcessTerminate)"}),
                CREATE,
                CREATED,
                "Info",
            ),
            (0, json!({"task_text": null}), CREATE, CREATED, "Info"),
            (0, json!({"opcode_text": "Stop"}), CREATE, CREATED, "Info"),
            (
                1,
                json!({"task_text": "Logon"}),
                "Process Creation",
                "created-process",
                "Info",
            ),
            // The Security pipeline names no action for this id, so it is the task's in lower case.
            (
                1,
                json!({"event_id": 4999, "task": 14339, "task_text": "Logon"}),
                "Kerberos Authentication Service",
                "kerberos authentication service",
                "Info",
            ),
            (
                3,
                json!({"task_text": "Starting Command"}),
                REMOTE,
                REMOTE,
                "On create calls",
            ),
            // No name is known for these, so their own text is the best there is.
            (
                0,
                json!({"event_id": 27, "task_text": "New"}),
                "New",
                "FileBlockExecutable",
                "Info",
            ),
            (
                0,
                json!({"event_id": 0, "task_text": "New"}),
                "New",
                "New",
                "Info",
            ),
            (
                1,
                json!({"event_id": 4999, "task": 13318, "task_text": "New"}),
                "New",
                "new",
                "Info",
            ),
            (
                1,
                json!({"event_id": 4999, "task": 1, "task_text": "New"}),
                "New",
                "new",
                "Info",
            ),
            (
                1,
                json!({"event_id": 4999, "task": 14592, "task_text": "New"}),
                "New",
                "new",
                "Info",
            ),
            (
                3,
                json!({"task": 3, "task_text": "New"}),
                "New",
                "New",
                "On create calls",
            ),
        ] {
            let case = cases().remove(case);
            let name = format!("{} with {changes}", case.name);
            let mut record = case.record;
            let system = record["event"]["system"].as_object_mut().unwrap();
            for (key, value) in changes.as_object().unwrap() {
                match value {
                    Value::Null => system.remove(key),
                    value => system.insert(key.clone(), value.clone()),
                };
            }
            let (out, unread) = run(&case.source, record);
            assert_eq!(unread, [], "{name}");
            assert_eq!(out.get_str("winlog.task"), Some(task), "{name}");
            assert_eq!(out.get_str("event.action"), Some(action), "{name}");
            assert_eq!(out.get_str("winlog.opcode"), Some(opcode), "{name}");
        }
    }

    /// Over syslog the record is the text of the message, and only the receiver says whose it is.
    #[test]
    fn a_record_over_syslog_gives_the_fields_it_gives_over_https() {
        let sent = |text: &str| {
            let line = format!("<134>1 2026-01-02T03:04:05Z web1 hyperi-agent - - - {text}");
            let mut event = crate::envelope::receiver::record(&line);
            event["_source"] = json!("endpoints");
            event["_org_id"] = json!("acme");
            event
        };
        // With autoparse on, the receiver sends a JSON message as an object under `json`.
        let parsed = |text: &str| {
            let mut event = sent(text);
            event.as_object_mut().unwrap().shift_remove("message");
            event["json"] = serde_json::from_str(text).unwrap();
            event
        };
        for case in cases() {
            let (https, _) = run(&case.source, case.record.clone());
            let mut record = case.record;
            record["_source"] = json!("another");
            record["_org_id"] = json!("another");
            record["_tags"] = tag("linux.audit");
            let text = record.to_string();
            for (form, event) in [("text", sent(&text)), ("parsed", parsed(&text))] {
                let name = format!("{} as {form}", case.name);
                let (syslog, unread) = run(&case.source, event);
                assert_eq!(unread, [], "{name}");
                assert_eq!(syslog.get_str("_source"), Some("endpoints"), "{name}");
                assert_eq!(syslog.get_str("_org_id"), Some("acme"), "{name}");
                assert_eq!(syslog.get("_tags"), Some(&tag("linux.audit")), "{name}");
                let mut left = fields(&syslog);
                left.retain(|path, _| !path.starts_with('_'));
                assert_eq!(left, fields(&https), "{name}");
            }

            let mut cut = Event::new(sent(&text[..text.len() - 1]));
            open(&mut cut).expect_err("cut short");
        }
        for event in [
            sent("agent started"),
            sent(r#"{"level": "info"}"#),
            parsed(r#"{"level": "info"}"#),
            parsed("[1]"),
        ] {
            let mut own = Event::new(event.clone());
            open(&mut own).unwrap();
            assert_eq!(own.as_value(), &event);
        }
    }

    /// What the receiver, the site or the agent's own labels put beside the record is not the
    /// envelope's to move, and changes nothing else.
    #[test]
    fn what_sits_beside_a_record_stays_where_it_is() {
        let beside = json!({
            "_source": "windows-endpoints",
            "_org_id": "acme",
            "_tags": tag("windows.security"),
            "_timestamp_received": 1_767_323_046_000_u64,
            "tags": ["site-syd"],
            "fields": {"site": "syd"},
            "threat": attack_label(),
            "later": {"key": true},
        });
        for case in cases() {
            let (plain, _) = run(&case.source, case.record.clone());
            let mut record = case.record;
            let stamps = beside.as_object().unwrap().clone();
            record.as_object_mut().unwrap().extend(stamps);
            let (stamped, _) = run(&case.source, record);
            for (key, value) in beside.as_object().unwrap() {
                assert_eq!(stamped.get(key), Some(value), "{}: {key}", case.name);
            }
            let mut left = fields(&stamped);
            left.retain(|path, _| {
                let top = path.split('.').next().unwrap_or_default();
                beside.get(top).is_none()
            });
            assert_eq!(left, fields(&plain), "{}", case.name);

            let mut beats = case.beats;
            beats["_tags"] = tag("windows.security");
            let (out, _) = run(&case.source, beats);
            assert_eq!(out.get("_tags"), beside.get("_tags"), "{}", case.name);
        }
    }

    /// A line the receiver took off syslog has its tag beside it, and no source here reads the
    /// receiver's envelope, so the line is read as it stands.
    #[test]
    fn a_linux_syslog_line_keeps_its_tag() {
        let audit = cases().remove(8).record["event"]["message"].clone();
        let login = json!("Accepted publickey for alex from 192.0.2.7 port 50022 ssh2");
        for (name, line) in [
            (AUDITD.source, audit),
            ("filebeat.system_auth.default", login),
        ] {
            let source = registry::source(name).expect("registered");
            let resolver = Resolver::new(EnvelopeSetting::Auto, source.framing, source.dataset);
            let event = json!({
                "_source": "syslog", "hostname": "web01", "appname": "sshd", "message": line,
                "_tags": tag("linux.audit"),
            });
            let (out, outcome, _) = transform_batch_resolved(
                source.transform,
                &resolver,
                &SourceConf::default(),
                vec![Event::new(event)],
            );
            assert_eq!(outcome.emitted, 1, "{name}");
            assert_eq!(out[0].get("_tags"), Some(&tag("linux.audit")), "{name}");
        }
    }

    /// The agent can leave out `agent` and `host`, and `collected` is what no other sender writes.
    #[test]
    fn a_record_is_known_by_the_keys_every_one_has() {
        for case in cases() {
            for gone in [
                &["agent"][..],
                &["host"],
                &["agent", "host", "stream", "seq"],
            ] {
                let name = format!("{} without {gone:?}", case.name);
                let mut record = case.record.clone();
                record
                    .as_object_mut()
                    .unwrap()
                    .retain(|key, _| !gone.contains(&key.as_str()));
                let (out, unread) = run(&case.source, record.clone());
                assert_eq!(unread, [], "{name}");
                assert_eq!(out.get_str("agent.type"), Some("hyperi-agent"), "{name}");
                if case.source != AUDITD.source {
                    // As the winlog input does, with no name but the event's own.
                    let host = case.record["host"]["name"].as_str();
                    let computer = case.record["event"]["system"]["computer"].as_str();
                    let want = if gone.contains(&"host") {
                        computer
                    } else {
                        host
                    };
                    let named = want.filter(|name| *name != UNKNOWN_FORWARDER).or(computer);
                    assert_eq!(out.get_str("host.name"), named, "{name}");
                }

                let batch = json!({
                    "events": [record], "_source": "default", "_org_id": "acme", "_tags": {},
                });
                let (_, unread) = run(&case.source, batch);
                assert_eq!(unread, [(Unread::UnsplitBatch, 1)], "{name}");

                record.as_object_mut().unwrap().remove("collected");
                let read = crate::envelope::reader(&Event::new(record));
                assert_eq!(read, None, "{name}");
            }
        }
    }

    /// A record this source does not read is emitted byte for byte, with the reason counted.
    #[test]
    fn a_record_nothing_reads_passes_through_whole() {
        const SECURITY: &str = "filebeat.system_security.default";
        const SYSMON: &str = "filebeat.windows_sysmon_operational.default";
        let mut sysmon = cases().remove(0).record;
        sysmon["_tags"] = tag("windows.sysmon");
        let with = |path: &str, value: Value| {
            let mut event = Event::new(sysmon.clone());
            event.set(path, value).unwrap();
            event.as_value().clone()
        };
        let journal = with("source.type", json!("journald"));
        let gap = json!({"message": "events were lost", "gap": true, "channel": "Security"});
        for (name, source, event, reason) in [
            (
                "a new channel",
                SYSMON,
                with("event.system.channel", json!("Vendor-App/Operational")),
                Unread::OtherSource,
            ),
            (
                "another channel",
                SECURITY,
                sysmon.clone(),
                Unread::OtherSource,
            ),
            (
                "an agent-only source",
                "filebeat.okta.default",
                sysmon.clone(),
                Unread::OtherSource,
            ),
            (
                "audit's source",
                AUDITD.source,
                sysmon.clone(),
                Unread::OtherSource,
            ),
            (
                "no channel",
                SYSMON,
                with("event.system", json!({})),
                Unread::OtherSource,
            ),
            ("a gap", SYSMON, with("event", gap), Unread::NoSystem),
            ("the journal", AUDITD.source, journal, Unread::UnknownType),
            (
                "the whole body",
                SYSMON,
                json!({"events": [sysmon, sysmon], "_source": "default"}),
                Unread::UnsplitBatch,
            ),
        ] {
            let (out, unread) = run(source, event.clone());
            assert_eq!(out.as_value(), &event, "{name}");
            assert_eq!(unread, [(reason, 1)], "{name}");
        }
    }

    /// The line of any file is read as another shipper's is, whatever it came over and whether or
    /// not the receiver is pinned.
    #[test]
    fn a_line_no_endpoint_source_reads_runs_the_configured_pipeline() {
        const NGINX: &str = "filebeat.nginx_access.default";
        let line = r#"192.0.2.7 - alice [02/Jan/2026:03:04:05 +0000] "GET /a HTTP/1.1" 200 12 "-" "curl/8""#;
        let own = json!({"name": "web1", "id": "m1", "os": "linux"});
        let record = json!({
            "id": "a1", "time": "2026-01-02T03:04:05Z", "collected": "2026-01-02T03:04:06Z",
            "agent": {"id": "a1", "version": "0.5.1"}, "host": own,
            "source": {"type": "file", "name": "web"},
            "event": {"message": line, "path": "/var/log/nginx/access.log", "offset": 7},
        });
        let mut posted = record.clone();
        posted["_source"] = json!("main");
        let syslog = json!({
            "_source": "syslog", "appname": APP_NAME, "hostname": "web1", "message": record.to_string(),
        });
        let [generic, row] = over_otlp(&record, &own);
        let source = registry::source(NGINX).expect("registered");
        for (name, sent) in [
            ("bare", record),
            ("HTTPS", posted),
            ("syslog", syslog),
            ("OTLP", generic),
            ("OTLP as a row", row),
        ] {
            for setting in [EnvelopeSetting::Auto, EnvelopeSetting::Receiver] {
                let resolver = Resolver::new(setting, source.framing, source.dataset);
                let conf = SourceConf::default();
                let events = vec![Event::new(sent.clone())];
                let (out, _, seen) =
                    transform_batch_resolved(source.transform, &resolver, &conf, events);
                assert_eq!(seen.unread.seen().count(), 0, "{name}");
                for (path, want) in [
                    ("source.ip", json!("192.0.2.7")),
                    ("user.name", json!("alice")),
                    ("http.response.status_code", json!(200)),
                    ("host.name", json!("web1")),
                    ("agent.type", json!(APP_NAME)),
                    ("log.file.path", json!("/var/log/nginx/access.log")),
                    ("data_stream.dataset", json!("nginx.access")),
                    ("hyperi_agent.source.name", json!("web")),
                    ("event.id", json!("a1")),
                ] {
                    assert_eq!(out[0].get(path), Some(&want), "{name}, {setting:?}: {path}");
                }
            }
        }
    }

    /// The receiver delivers the agent's records, so pinning it hides none of them.
    #[test]
    fn a_pinned_receiver_still_reads_the_records_that_name_their_source() {
        for case in cases() {
            let source = registry::source(&case.source).expect("registered");
            let read = |setting| {
                let resolver = Resolver::new(setting, source.framing, source.dataset);
                let conf = SourceConf::default();
                let events = vec![Event::new(case.record.clone())];
                let (out, _, seen) =
                    transform_batch_resolved(source.transform, &resolver, &conf, events);
                assert!(!seen.contradicted, "{}", case.name);
                fields(&out[0])
            };
            let pinned = read(EnvelopeSetting::Receiver);
            assert_eq!(pinned, read(EnvelopeSetting::Auto), "{}", case.name);
        }
    }

    /// The agent masks a credential wherever it finds one, a field a pipeline reads as a number
    /// among them. The rest of the event has to come out as it would have.
    #[test]
    fn a_masked_number_costs_its_own_field_alone() {
        for (case, value, field) in [
            (0, "\"2\"", "winlog.event_data.TerminalSessionId"),
            (0, "\"5584\"", "process.parent.pid"),
            (0, "\"5996\"", "process.pid"),
            (1, "\"0x176c\"", "process.pid"),
            (1, "\"0x15d0\"", "process.parent.pid"),
            (3, "\"MessageNumber\":\"1\"", "powershell.sequence"),
            (3, "\"MessageTotal\":\"1\"", "powershell.total"),
            (6, "\"41864\"", "winlog.user_data.TargetProcessId"),
            (8, " pid=5502", "process.pid"),
            (8, " ppid=5501", "process.parent.pid"),
            (8, " exit=0", "process.exit_code"),
            (8, " ses=175", "auditd.log.ses"),
        ] {
            const MASK: &str = "[CREDENTIAL_FIELD_REDACTED]";
            let case = cases().remove(case);
            let name = format!("{}: {value}", case.name);
            let (plain, _) = run(&case.source, case.record.clone());

            let text = case.record.to_string();
            assert_eq!(text.matches(value).count(), 1, "{name}");
            let (head, quote) = match value.split_once(['=', ':']) {
                Some((head, tail)) => (&value[..=head.len()], tail.starts_with('"')),
                None => ("", true),
            };
            let quote = if quote { "\"" } else { "" };
            let text = text.replace(value, &format!("{head}{quote}{MASK}{quote}"));
            let (masked, _) = run(&case.source, serde_json::from_str(&text).unwrap());

            let (mut plain, mut masked) = (fields(&plain), fields(&masked));
            // The mask may stay where the number was read from.
            plain.retain(|path, _| path != field && masked.get(path) != Some(&json!(MASK)));
            masked.retain(|path, left| path != field && left != MASK);
            assert_eq!(masked, plain, "{name}");
        }
    }

    /// Both forms of every row name one producer, so neither is read as the other.
    #[test]
    fn detection_tells_the_two_forms_apart() {
        for case in cases() {
            let detected = crate::envelope::detect(&Event::new(case.record));
            assert_eq!(detected.family, crate::envelope::Envelope::HyperiAgent);
            let detected = crate::envelope::detect(&Event::new(case.beats));
            assert_eq!(detected.family, crate::envelope::Envelope::Beats);
        }
    }

    /// An audit rule's keys, each one, where the kernel wrote them as one bare hex value.
    #[test]
    fn an_audit_key_is_read_as_its_rules_were_written() {
        for (record_type, written, want) in [
            ("SYSCALL", r#""T1078_mount""#, json!("T1078_mount")),
            ("SYSCALL", "(null)", Value::Null),
            // `cafe` in quotes is a key, not two bytes.
            ("SYSCALL", r#""cafe""#, json!("cafe")),
            ("SYSCALL", "6D792072756C65", json!("my rule")),
            ("SYSCALL", "6101620161", json!(["a", "b"])),
            ("SYSCALL", "610161", json!("a")),
            // Not UTF-8, so it stays as the kernel wrote it.
            ("SYSCALL", "FF01FF", json!("FF01FF")),
            // Loading a rule names its key without the rule having matched.
            ("CONFIG_CHANGE", "6101622063", json!(["a", "b c"])),
        ] {
            let mut record = Event::new(cases().remove(8).record);
            let line = format!(
                "type={record_type} msg=audit(1767323045.562:1006): op=add_rule key={written} \
                 list=4 res=1\u{1d}AUID=\"unset\""
            );
            record.set("event.message", json!(line)).unwrap();
            let (out, _) = run(AUDITD.source, record.as_value().clone());
            let key = out.get("auditd.log.key").cloned().unwrap_or_default();
            assert_eq!(key, want, "{record_type} {written}");
            assert_eq!(out.get("threat"), None, "{record_type} {written}");
        }
    }
}
