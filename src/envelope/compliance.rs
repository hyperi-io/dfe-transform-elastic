// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! The compliance records of hyperi-agent and the edge integrations, laid out in ECS.
//!
//! The contract is `compliance/schema/` of hyperi-agent v0.6.1: a check or a summary (class 2003)
//! and a product record (class 6002). One that does not match it goes out as it came. A field it
//! does not have is left out, and the line the record was read from is then kept.

use std::borrow::Cow;

use dfe_runtime::Event;
use dfe_runtime::prelude::bounded_list;
use dfe_runtime::transform::PRESERVE_ORIGINAL_EVENT;
use serde_json::{Map, Value, json};

use super::hyperi_agent::{BATCH, Reader, Unread, first_of_batch, put};
use super::{RECEIVER_KEYS, event_xml, hyperi_agent, otlp, windows};

/// The reader of every compliance record.
pub(super) static READER: Reader = Reader {
    source: "filebeat.hyperi_compliance.default",
    dataset: "hyperi.compliance",
    channel: None,
};

/// The `_source` label of the source here, for which the dfe-schemas catalogue has no entry.
pub(crate) fn label(source: &str) -> Option<&'static str> {
    (source == READER.source).then_some("compliance")
}

/// Whether the source whose data stream is `dataset` reads compliance records.
pub(super) fn reads(dataset: &str) -> bool {
    dataset == READER.dataset
}

/// A detected variant, and the source that reads the record or why it can't.
type Claim = (Cow<'static, str>, Result<&'static Reader, Unread>);

/// The variant of a record that came in an event of the Windows channel.
const WINLOG: &str = "winlog";

/// The Windows channel the integration writes to.
const CHANNEL: &str = "HyperI-Compliance";

/// What a value of the contract is.
#[derive(Clone, Copy)]
enum Kind {
    /// Text that can be empty.
    Text,
    /// Text that can't.
    Filled,
    Time,
    List,
    Count,
    OneOf(&'static [u64]),
}

impl Kind {
    fn holds(self, value: &Value) -> bool {
        match self {
            Self::Text => value.is_string(),
            Self::Filled => value.as_str().is_some_and(|text| !text.is_empty()),
            Self::Time => value
                .as_str()
                .is_some_and(|time| chrono::DateTime::parse_from_rfc3339(time).is_ok()),
            Self::List => value.as_array().is_some_and(|items| {
                !items.is_empty()
                    && items.iter().all(Value::is_string)
                    && bounded_list(items).is_ok()
            }),
            Self::Count => value.is_u64(),
            Self::OneOf(known) => value.as_u64().is_some_and(|number| known.contains(&number)),
        }
    }
}

/// Whether a record can do without a value.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Need {
    Always,
    /// A value the contract lets be absent or empty.
    Never,
    /// Required of a check, which is the record that has a `target`.
    OfCheck,
}

/// One value of the contract: its path in the record, and where it goes, or `""` where it goes
/// nowhere.
struct Field {
    from: &'static str,
    kind: Kind,
    need: Need,
    to: &'static str,
}

const fn must(from: &'static str, kind: Kind, to: &'static str) -> Field {
    let need = Need::Always;
    Field {
        from,
        kind,
        need,
        to,
    }
}

const fn may(from: &'static str, kind: Kind, to: &'static str) -> Field {
    let need = Need::Never;
    Field {
        from,
        kind,
        need,
        to,
    }
}

const fn of_check(from: &'static str, kind: Kind, to: &'static str) -> Field {
    let need = Need::OfCheck;
    Field {
        from,
        kind,
        need,
        to,
    }
}

/// What both classes have.
static SHARED: &[Field] = &[
    must("class_name", Kind::Filled, ""),
    must("time", Kind::Time, "@timestamp"),
    must(
        "severity_id",
        Kind::OneOf(&[1, 2, 3, 4, 5]),
        "event.severity",
    ),
    must("message", Kind::Text, "message"),
    must("metadata.version", Kind::Filled, ""),
    must("metadata.product.vendor_name", Kind::Filled, ""),
    must("device.hostname", Kind::Filled, "host.name"),
    must("device.uid", Kind::Filled, "host.id"),
    must("device.os.name", Kind::Text, "host.os.name"),
    must("device.os.type", Kind::Filled, "host.os.type"),
];

/// A check or a summary.
static FINDING: &[Field] = &[
    must("class_uid", Kind::OneOf(&[2003]), "compliance.class_uid"),
    must("category_uid", Kind::OneOf(&[2]), ""),
    must("type_uid", Kind::OneOf(&[200_301, 200_302, 200_303]), ""),
    must(
        "activity_id",
        Kind::OneOf(&[1, 2, 3]),
        "compliance.activity_id",
    ),
    must(
        "metadata.product.name",
        Kind::Filled,
        "compliance.product.name",
    ),
    must(
        "metadata.product.version",
        Kind::Text,
        "compliance.product.version",
    ),
    must("finding_info.uid", Kind::Filled, "compliance.finding_uid"),
    must("finding_info.title", Kind::Text, ""),
    must("compliance.control", Kind::Text, "compliance.control"),
    must("compliance.standards", Kind::List, "compliance.standards"),
    must(
        "compliance.status_id",
        Kind::OneOf(&[0, 1, 2, 3, 99]),
        "compliance.status_id",
    ),
    must("compliance.status", Kind::Filled, ""),
    must(
        "compliance.status_code",
        Kind::Filled,
        "compliance.status_code",
    ),
    may(
        "compliance.status_detail",
        Kind::Text,
        "compliance.status_detail",
    ),
    must("profile.name", Kind::Text, "compliance.profile.name"),
    may("profile.version", Kind::Text, "compliance.profile.version"),
    may("profile.hash", Kind::Text, "compliance.profile.hash"),
    of_check("target.id", Kind::Filled, "compliance.target.id"),
    of_check("target.name", Kind::Text, "compliance.target.name"),
    of_check("target.kind", Kind::Filled, "compliance.target.kind"),
    may("target.version", Kind::Text, "compliance.target.version"),
    may("target.path", Kind::Text, "compliance.target.path"),
    may("target.role", Kind::Text, "compliance.target.role"),
    of_check("check.found", Kind::Text, "compliance.check.found"),
    of_check("check.wanted", Kind::Text, "compliance.check.wanted"),
    of_check("check.outside", Kind::Text, "compliance.check.outside"),
    of_check("check.until", Kind::Text, "compliance.check.until"),
    of_check("check.method", Kind::Text, "compliance.check.method"),
    of_check("check.live", Kind::Text, "compliance.check.live"),
    must("report.schema", Kind::OneOf(&[1]), ""),
    must("report.reason", Kind::Filled, "compliance.report.reason"),
    must("report.scan_uid", Kind::Text, "compliance.report.scan_uid"),
    may(
        "report.checker_hash",
        Kind::Text,
        "compliance.report.checker_hash",
    ),
    may(
        "report.interval_secs",
        Kind::Count,
        "compliance.report.interval_secs",
    ),
    may("report.checks", Kind::Count, "compliance.report.checks"),
    may("report.passed", Kind::Count, "compliance.report.passed"),
    may("report.warned", Kind::Count, "compliance.report.warned"),
    may("report.failed", Kind::Count, "compliance.report.failed"),
    may(
        "report.unreadable",
        Kind::Count,
        "compliance.report.unreadable",
    ),
    may(
        "report.not_in_use",
        Kind::Count,
        "compliance.report.not_in_use",
    ),
];

/// A product saying what it is.
static PRODUCT: &[Field] = &[
    must("class_uid", Kind::OneOf(&[6002]), "compliance.class_uid"),
    must("category_uid", Kind::OneOf(&[6]), ""),
    must("type_uid", Kind::OneOf(&[600_203, 600_299]), ""),
    must(
        "activity_id",
        Kind::OneOf(&[3, 99]),
        "compliance.activity_id",
    ),
    may("activity_name", Kind::Text, "compliance.activity_name"),
    must("app.name", Kind::Filled, "compliance.product.name"),
    must("app.version", Kind::Filled, "compliance.product.version"),
    must("app.vendor_name", Kind::Filled, ""),
    must("app.url_string", Kind::Filled, ""),
    must("metadata.product.name", Kind::Filled, ""),
    must("metadata.product.version", Kind::Filled, ""),
    must("metadata.product.url_string", Kind::Filled, ""),
];

/// Every value of the contract.
fn contract() -> impl Iterator<Item = &'static Field> {
    FINDING.iter().chain(PRODUCT).chain(SHARED)
}

/// Whether `key` is a record's own, which is all that is taken from an event that is one.
fn is_key(key: &str) -> bool {
    contract().any(|field| field.from.split('.').next() == Some(key))
}

/// The value `flat`, an attribute's text, stood for at `path` of a record.
pub(super) fn typed(path: &str, flat: &Value) -> Option<Value> {
    // Both classes name `class_uid` and its kin, each with its own values.
    contract()
        .filter(|field| field.from == path)
        .find_map(|field| {
            let value = match field.kind {
                Kind::Count | Kind::OneOf(_) => flat.as_str()?.parse::<u64>().ok().map(Value::from),
                Kind::List => otlp::list(flat.as_str()?),
                Kind::Text | Kind::Filled | Kind::Time => None,
            };
            value.filter(|value| field.kind.holds(value))
        })
}

/// Take the value at the dotted `path`, and any object that leaves empty.
fn take(map: &mut Map<String, Value>, path: &str) -> Option<Value> {
    let Some((first, rest)) = path.split_once('.') else {
        return map.shift_remove(path);
    };
    let inner = map.get_mut(first)?.as_object_mut()?;
    let value = take(inner, rest)?;
    if inner.is_empty() {
        map.shift_remove(first);
    }
    Some(value)
}

/// Put `value` at the dotted `path`.
fn set(map: &mut Map<String, Value>, path: &str, value: Value) {
    let Some((first, rest)) = path.split_once('.') else {
        map.insert(path.to_owned(), value);
        return;
    };
    let slot = map.entry(first).or_insert(Value::Null);
    if !slot.is_object() {
        *slot = json!({});
    }
    if let Some(inner) = slot.as_object_mut() {
        set(inner, rest, value);
    }
}

/// A record that matches the contract.
struct Read {
    /// Each field it lands with.
    fields: Vec<(&'static str, Value)>,
    /// What the contract does not have.
    unknown: Map<String, Value>,
}

/// Read a record, or `None` where it does not match the contract.
fn read(mut record: Map<String, Value>) -> Option<Read> {
    if !is_record(&record) {
        return None;
    }
    let own = match record.get("class_uid")?.as_u64()? {
        2003 => FINDING,
        6002 => PRODUCT,
        _ => return None,
    };
    let is_finding = record.get("class_uid")? == 2003;
    let is_check = is_finding && record.contains_key("target");
    if is_finding && is_check != record.contains_key("check") {
        return None;
    }
    let status = record
        .get("compliance")
        .and_then(|result| result.get("status_id")?.as_u64());

    let mut out = Vec::with_capacity(SHARED.len() + own.len());
    for field in SHARED.iter().chain(own) {
        match take(&mut record, field.from) {
            Some(value) if field.kind.holds(&value) => {
                if !field.to.is_empty() && value != "" {
                    out.push((field.to, value));
                }
            }
            None if field.need == Need::Never || (field.need == Need::OfCheck && !is_check) => {}
            _ => return None,
        }
    }
    out.push(("event.kind", json!("state")));
    out.push(("event.category", json!(["configuration"])));
    if is_check {
        let outcome = match status {
            Some(1 | 2) => "success",
            Some(3) => "failure",
            _ => "unknown",
        };
        out.push(("event.outcome", json!(outcome)));
    }
    Some(Read {
        fields: out,
        unknown: record,
    })
}

/// Keep the `line` of a record that had a field left out, tagged so that no pipeline drops it.
fn keep_line(out: &mut Map<String, Value>, line: String) {
    set(out, "event.original", Value::String(line));
    let tags = out.entry("tags").or_insert(Value::Null);
    let mut held = match tags.take() {
        Value::Null => Vec::new(),
        Value::Array(held) => held,
        held => vec![held],
    };
    if !held.iter().any(|tag| tag == PRESERVE_ORIGINAL_EVENT) {
        held.push(json!(PRESERVE_ORIGINAL_EVENT));
    }
    *tags = Value::Array(held);
}

/// The JSON of a record that is the whole event, where it has a field the contract does not.
fn line_of_whole(keys: &Map<String, Value>, unknown: &Map<String, Value>) -> Option<String> {
    // The receiver's own stamps and the event's tags are not the record's.
    let sent = |key: &str| !key.starts_with('_') && key != "tags";
    let has_more = !unknown.is_empty() || keys.keys().any(|key| sent(key) && !is_key(key));
    has_more.then(|| {
        let mut whole = keys.clone();
        whole.retain(|key, _| !key.starts_with('_'));
        Value::Object(whole).to_string()
    })
}

/// Write the record's fields into `out`, over what the delivery said of the same ones.
fn lay_out(out: &mut Map<String, Value>, fields: Vec<(&'static str, Value)>) {
    // Where nothing on the way named an agent, the product that reports is the one.
    let is_named = out
        .get("agent")
        .and_then(|agent| agent.get("type")?.as_str())
        .is_some_and(|kind| !kind.is_empty());
    // All three are the record's alone, and it can leave each one out.
    out.shift_remove("host");
    out.shift_remove("message");
    take(out, "event.outcome");
    for (path, value) in fields {
        if !is_named {
            match path {
                "compliance.product.name" => put(out, "agent", "type", value.clone()),
                "compliance.product.version" => put(out, "agent", "version", value.clone()),
                _ => {}
            }
        }
        set(out, path, value);
    }
}

fn parse(text: &str) -> Option<Map<String, Value>> {
    match std::mem::take(Event::from_json(text).ok()?.as_value_mut()) {
        Value::Object(record) => Some(record),
        _ => None,
    }
}

fn verdict(record: Map<String, Value>) -> Result<&'static Reader, Unread> {
    read(record).map(|_| &READER).ok_or(Unread::UnknownType)
}

/// Whether `keys` claims to be a record. Another vendor's OCSF finding does not.
pub(super) fn is_record(keys: &Map<String, Value>) -> bool {
    keys.contains_key("class_uid")
        && keys
            .get("metadata")
            .and_then(|metadata| metadata.get("product")?.get("vendor_name"))
            .is_some_and(|vendor| vendor == "HyperI")
}

/// Whether `name` is the integration's Windows channel, in any letter case.
fn is_channel(name: &str) -> bool {
    name.eq_ignore_ascii_case(CHANNEL)
}

/// Whether `event`, a `winlog` object or an agent's `system`, is of the integration's channel.
fn is_of_channel(event: Option<&Value>) -> bool {
    event
        .and_then(|event| event.get("channel")?.as_str())
        .is_some_and(is_channel)
}

/// Where an event holds its record.
#[derive(Clone, Copy)]
enum Carrier {
    /// The event is the record.
    Itself,
    /// The text of a syslog message, or the object the receiver parsed from it.
    Syslog,
    /// The first data value of an event of the Windows channel.
    Winlog,
    /// The same in the XML dfe-receiver sends a forwarded event as.
    Forwarded,
}

/// The text of a syslog message that may be a record, or the object parsed from it.
fn syslog_line(keys: &Map<String, Value>) -> Option<&Value> {
    let is_line = |line: &&Value| line.as_str().is_some_and(|text| text.starts_with('{'));
    keys.get("message")
        .filter(is_line)
        .or_else(|| keys.get("json").filter(|parsed| parsed.is_object()))
}

/// The text of the first data value of a `winlog` document.
fn param(keys: &Map<String, Value>) -> Option<&str> {
    let data = keys.get("winlog")?.get("event_data")?;
    data.get("param1")?.as_str()
}

/// The first data value of the event dfe-receiver sent as XML.
fn forwarded_param(keys: &Map<String, Value>) -> Option<String> {
    let text = keys.get("message")?.as_str()?;
    let body = event_xml::body(text.starts_with("<Event ").then_some(text)?).ok()?;
    Some(body.get("data")?.get(0)?.as_str()?.to_owned())
}

/// Where `keys` says its record is, found without parsing it.
fn carrier(keys: &Map<String, Value>) -> Option<Carrier> {
    if is_record(keys) {
        return Some(Carrier::Itself);
    }
    let text = |name: &str| keys.get(name).and_then(Value::as_str);
    // The tag edge-integration-linux writes, and the one and message id of a Mac's.
    let is_ours = match text("appname") {
        Some("hyperi-tls") => true,
        Some("hyperi-audit") => text("msgid") == Some("hyperi_report"),
        _ => false,
    };
    if is_ours {
        return Some(Carrier::Syslog);
    }
    if is_of_channel(keys.get("winlog")) {
        let has_param = param(keys).is_some();
        return Some(if has_param {
            Carrier::Winlog
        } else {
            Carrier::Forwarded
        });
    }
    None
}

/// Whether another shipper sent `keys` as an event of the integration's channel.
fn is_shipped(keys: &Map<String, Value>) -> bool {
    windows::claim(keys).is_some_and(|(_, channel)| is_channel(channel))
}

/// Run `find` without counting what it leaves unread, which the unwrap counts.
fn uncounted<T>(find: impl FnOnce() -> T) -> T {
    metrics::with_local_recorder(&metrics::NoopRecorder, find)
}

/// The record `keys` holds at `carrier`, or `None` where what is there is no record of ours.
fn record_at(keys: &Map<String, Value>, carrier: Carrier) -> Option<Map<String, Value>> {
    let record = match carrier {
        Carrier::Itself => keys
            .iter()
            .filter(|(key, _)| is_key(key))
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect(),
        Carrier::Syslog => match syslog_line(keys)? {
            Value::String(text) => parse(text)?,
            parsed => parsed.as_object()?.clone(),
        },
        Carrier::Winlog => parse(param(keys)?)?,
        Carrier::Forwarded => parse(&forwarded_param(keys)?)?,
    };
    is_record(&record).then_some(record)
}

/// The text of the record `keys` holds at `carrier`, or `None` where the event is the record.
fn line_at(keys: &Map<String, Value>, carrier: Carrier) -> Option<String> {
    match carrier {
        Carrier::Itself => None,
        Carrier::Syslog => Some(match syslog_line(keys)? {
            Value::String(text) => text.clone(),
            parsed => parsed.to_string(),
        }),
        Carrier::Winlog => param(keys).map(str::to_owned),
        Carrier::Forwarded => uncounted(|| forwarded_param(keys)),
    }
}

/// How the record in `keys` arrived, as the detected variant, and the source that reads it.
///
/// `None` where `keys` holds no record of ours. An event of the Windows channel whose record does
/// not match the contract is a Windows event like any other.
pub(super) fn claim(keys: &Map<String, Value>) -> Option<Claim> {
    if let Some(first) = first_of_batch(keys) {
        let carrier = carrier(first)?;
        uncounted(|| record_at(first, carrier))?;
        return Some((Cow::Borrowed(BATCH), Err(Unread::UnsplitBatch)));
    }
    let carrier = carrier(keys)?;
    let found = verdict(uncounted(|| record_at(keys, carrier))?);
    let variant = match carrier {
        Carrier::Itself => "record",
        Carrier::Syslog => "syslog",
        Carrier::Winlog | Carrier::Forwarded => found.ok().map(|_| WINLOG)?,
    };
    Some((Cow::Borrowed(variant), found))
}

/// The same for the event of `channel` another shipper sent in `keys`.
pub(super) fn claim_shipped(keys: &Map<String, Value>, channel: &str) -> Option<Claim> {
    if !is_channel(channel) {
        return None;
    }
    let mut copy = Event::new(Value::Object(keys.clone()));
    uncounted(|| windows::unwrap(&mut copy)).ok()?;
    let found = verdict(record_at(copy.as_value().as_object()?, Carrier::Winlog)?);
    found.ok().map(|_| (Cow::Borrowed(WINLOG), found))
}

/// Rewrite an event that holds a record as the ECS document of it.
///
/// # Errors
///
/// Where another shipper's XML of the event was cut short.
pub(super) fn unwrap(event: &mut Event) -> crate::Result<()> {
    if event.as_value().as_object().is_some_and(is_shipped) {
        windows::unwrap(event)?;
    }
    let Some(keys) = event.as_value_mut().as_object_mut() else {
        return Ok(());
    };
    let Some(carrier) = carrier(keys) else {
        return Ok(());
    };
    let Some(Read {
        fields,
        mut unknown,
    }) = record_at(keys, carrier).and_then(read)
    else {
        return Ok(());
    };
    let line = match carrier {
        Carrier::Itself => line_of_whole(keys, &unknown),
        _ if unknown.is_empty() => None,
        _ => line_at(keys, carrier),
    };
    match carrier {
        Carrier::Itself => {
            keys.retain(|key, _| !is_key(key));
            // A sender's own copy would pass for a field the record lands with.
            for field in contract().filter(|field| field.to.starts_with("compliance.")) {
                take(&mut unknown, field.to);
            }
            keys.append(&mut unknown);
        }
        Carrier::Syslog => keys.retain(|key, _| key != "message" && key != "json"),
        Carrier::Winlog => {
            take(keys, "winlog.event_data.param1");
        }
        Carrier::Forwarded => {
            keys.shift_remove("message");
        }
    }
    keys.retain(|key, _| !RECEIVER_KEYS.contains(&key.as_str()));
    lay_out(keys, fields);
    if let Some(line) = line {
        keep_line(keys, line);
    }
    Ok(())
}

/// The source that reads what hyperi-agent put under `event`, where it claims to be a record.
pub(super) fn of_body(body: &Map<String, Value>) -> Option<Result<&'static Reader, Unread>> {
    is_record(body).then(|| verdict(body.clone()))
}

/// The same for a Windows event hyperi-agent read, where it holds a record that can be read.
pub(super) fn of_windows_body(body: &Value) -> Option<&'static Reader> {
    if !is_of_channel(body.get("system")) {
        return None;
    }
    let data = body.get("data")?.get(0)?;
    verdict(parse(data.as_str()?)?).ok()
}

/// Whether `event` is a Windows event of the integration's channel, from any shipper.
pub(super) fn is_windows_event(event: &Event) -> bool {
    event.as_value().as_object().is_some_and(|keys| {
        is_of_channel(keys.get("winlog"))
            || is_shipped(keys)
            || is_of_channel(hyperi_agent::windows_body(keys).and_then(|body| body.get("system")))
    })
}

/// Lay out the record hyperi-agent sent as `body` into its document.
pub(super) fn lay_out_body(out: &mut Map<String, Value>, body: Map<String, Value>) {
    let whole = body.clone();
    if let Some(Read { fields, unknown }) = read(body) {
        lay_out(out, fields);
        if !unknown.is_empty() {
            keep_line(out, Value::Object(whole).to_string());
        }
    }
}

/// Lay out the record in a Windows document of the integration's channel.
pub(super) fn lay_out_winlog(out: &mut Map<String, Value>) {
    if !is_of_channel(out.get("winlog")) {
        return;
    }
    if let Some(Read { fields, unknown }) = record_at(out, Carrier::Winlog).and_then(read) {
        let line = take(out, "winlog.event_data.param1");
        lay_out(out, fields);
        if let Some(Value::String(line)) = line.filter(|_| !unknown.is_empty()) {
            keep_line(out, line);
        }
    }
}

#[cfg(test)]
mod tests;
