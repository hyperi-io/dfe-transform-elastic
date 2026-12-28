// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `o365`'s audit records: name and value lists, policy matches, alert entities
//! and attachments.
//!
//! One record type's member can hold another type's text, number, list or map.
//! A member of a type its script can't read stays as it came, where
//! Elasticsearch drops the rest of the pipeline.

use std::ops::Range;
use std::{mem, slice};

use serde_json::{Map, Value, json};

use dfe_core::Event;

use super::Entry;
use crate::helpers::{members_for, names};
use crate::json_text::tokens;

const PLATFORM: &str = "o365audit.Platform";
const ACTIONS: &str = "o365audit.Actions";
const ALERT_LINKS: &str = "o365audit.AlertLinks";
const EXCEPTION: &str = "o365audit.ExceptionInfo";

/// The audit record's own member under `key`.
fn record_member<'e>(event: &'e mut Event, key: &str) -> Option<&'e mut Value> {
    event.as_value_mut().get_mut("o365audit")?.get_mut(key)
}

/// Say which member of the record was left as it came.
fn unread(event: &mut Event, key: &str) {
    let _ = event.append(
        "error.message",
        json!(format!("can't read o365audit.{key}")),
    );
}

/// `set_event_original`: the record as it arrived, for a shipper that sends it decoded.
fn event_original(event: &mut Event, _params: &Value) {
    if let Some(record) = event.get("o365audit").filter(|record| !record.is_null())
        && let Ok(text) = serde_json::to_string(record)
    {
        let _ = event.set("event.original", text);
    }
}

/// `script_normalize_numbers`: the ids and codes in `params.fields` as whole-number text.
fn numbers_as_text(event: &mut Event, params: &Value) {
    let Some(record) = event
        .as_value_mut()
        .get_mut("o365audit")
        .and_then(Value::as_object_mut)
    else {
        return;
    };
    for field in names(params, "fields") {
        if let Some(value) = record.get_mut(field)
            && let Some(text) = whole_number(value)
        {
            *value = Value::String(text);
        }
    }
}

/// A number, or text in scientific notation, without its exponent or fraction.
fn whole_number(value: &Value) -> Option<String> {
    match value {
        Value::Number(number) if number.is_f64() => {
            Some(format!("{:.0}", number.as_f64()?.trunc()))
        }
        Value::Number(number) => Some(number.to_string()),
        Value::String(text) => scientific(text).map(|number| number.to_string()),
        _ => None,
    }
}

/// The whole number that text like `1.3405E4` holds, `None` where it isn't one
/// or has more digits than any id.
fn scientific(text: &str) -> Option<i128> {
    let (mantissa, exponent) = text.split_once(['e', 'E'])?;
    let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let digits: i128 = format!("{whole}{fraction}").parse().ok()?;
    let exponent: i64 = exponent.parse().ok()?;
    let places = exponent.checked_sub(i64::try_from(fraction.len()).ok()?)?;
    let scale = 10_i128.checked_pow(u32::try_from(places.unsigned_abs()).ok()?)?;
    if places < 0 {
        (digits % scale == 0).then_some(digits / scale)
    } else {
        digits.checked_mul(scale)
    }
}

/// `script_select_string_actions`: the actions sent as JSON text, set aside to be parsed.
fn split_actions(event: &mut Event, _params: &Value) {
    let actions = match event.remove(ACTIONS) {
        Some(Value::Array(actions)) => actions,
        Some(action) => vec![action],
        None => return,
    };
    let (texts, mut records): (Vec<Value>, Vec<Value>) =
        actions.into_iter().partition(Value::is_string);
    records.retain(Value::is_object);
    let _ = event.set(ACTIONS, records);
    if !texts.is_empty() {
        let texts: Vec<String> = texts
            .iter()
            .filter_map(Value::as_str)
            .map(without_local_query_time)
            .collect();
        let _ = event.set("_tmp.action_strings", texts);
    }
}

/// The JSON text without each `QueryTime` in AM/PM form that has an ISO 8601 one
/// beside it, because a JSON object keeps one of the two.
fn without_local_query_time(text: &str) -> String {
    const KEY: &str = "\"QueryTime\"";
    if text.matches(KEY).count() < 2 {
        return text.to_owned();
    }
    let tokens: Vec<(usize, &str)> = tokens(text).collect();
    // Each open object's times: where the member is, and whether it's in AM/PM form.
    let mut open: Vec<Vec<(Range<usize>, bool)>> = Vec::new();
    let mut cut: Vec<Range<usize>> = Vec::new();
    for (at, (start, token)) in tokens.iter().enumerate() {
        match *token {
            "{" => open.push(Vec::new()),
            "}" => {
                let times = open.pop().unwrap_or_default();
                if times.iter().any(|(_, is_local)| !is_local) {
                    cut.extend(times.into_iter().filter(|time| time.1).map(|time| time.0));
                }
            }
            KEY => {
                if let Some([(_, ":"), (value_at, value), (next_at, next)]) =
                    tokens.get(at + 1..at + 4)
                    && let Some(times) = open.last_mut()
                {
                    let end = if *next == "," {
                        next_at + 1
                    } else {
                        value_at + value.len()
                    };
                    times.push((*start..end, is_local_time(value.trim_matches('"'))));
                }
            }
            _ => {}
        }
    }
    cut.sort_by_key(|member| member.start);
    let mut out = String::with_capacity(text.len());
    let mut kept = 0;
    for member in cut {
        out.push_str(&text[kept..member.start]);
        kept = member.end;
        // The last member's comma is the one before it.
        if text[kept..].trim_start().starts_with('}') && out.trim_end().ends_with(',') {
            out.truncate(out.trim_end().len() - 1);
        }
    }
    out.push_str(&text[kept..]);
    out
}

/// Whether the text is a time like `5/14/2020 5:28:05 PM`.
fn is_local_time(text: &str) -> bool {
    let mut parts = text.split(' ');
    let (Some(date), Some(time), Some("AM" | "PM"), None) =
        (parts.next(), parts.next(), parts.next(), parts.next())
    else {
        return false;
    };
    let is_number = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
    date.split('/').all(is_number) && time.split(':').count() == 3 && time.split(':').all(is_number)
}

/// `script_9062a98b`: the `Parameters` list as one member a name.
fn parameters(event: &mut Event, _params: &Value) {
    named_values(event, "Parameters");
}

/// `script_3607a99b`: the `ExtendedProperties` list as one member a name.
fn extended_properties(event: &mut Event, _params: &Value) {
    named_values(event, "ExtendedProperties");
}

/// A list of `{Name, Value}` rows as an object, leaving out the rows with no value.
fn named_values(event: &mut Event, key: &str) {
    let Some(held) = record_member(event, key) else {
        return;
    };
    let Value::Array(rows) = held else {
        return;
    };
    let read = rows.iter().all(|row| match row {
        Value::Object(row) => is_named(row, &["Value"]),
        row => row.is_null(),
    });
    if !read {
        unread(event, key);
        return;
    }
    let mut named = Map::with_capacity(rows.len());
    for row in mem::take(rows) {
        let Value::Object(row) = row else {
            continue;
        };
        let (mut name, mut value) = (Value::Null, Value::Null);
        for (key, held) in row {
            match key.as_str() {
                "Name" => name = held,
                "Value" => value = held,
                _ => {}
            }
        }
        if let Some(name) = name_text(name)
            && !value.is_null()
        {
            named.insert(name, value);
        }
    }
    *held = named.into();
}

/// Whether a row has a name, or lacks one of the values it can't count without.
fn is_named(row: &Map<String, Value>, values: &[&str]) -> bool {
    row.iter()
        .any(|(key, held)| key == "Name" && (held.is_string() || held.is_number()))
        || values
            .iter()
            .any(|value| row.get(*value).is_none_or(Value::is_null))
}

/// A row's name, where a number's is its digits.
fn name_text(name: Value) -> Option<String> {
    match name {
        Value::String(name) => Some(name),
        Value::Number(name) => Some(name.to_string()),
        _ => None,
    }
}

/// `script_fc4d1742`: the `ModifiedProperties` list as an old and a new value for each name.
fn modified_properties(event: &mut Event, _params: &Value) {
    const KEY: &str = "ModifiedProperties";
    let Some(held) = record_member(event, KEY) else {
        return;
    };
    let Value::Array(rows) = held else {
        return;
    };
    let read = rows.iter().all(|row| match row {
        Value::Object(row) => is_named(row, &["OldValue", "NewValue"]),
        row => row.is_null(),
    });
    if !read {
        unread(event, KEY);
        return;
    }
    let mut named = Map::with_capacity(rows.len());
    for row in mem::take(rows) {
        let Value::Object(mut change) = row else {
            continue;
        };
        let mut name = Value::Null;
        change.retain(|key, held| match key.as_str() {
            "Name" => {
                name = held.take();
                false
            }
            "OldValue" | "NewValue" => !held.is_null(),
            _ => false,
        });
        if change.len() == 2
            && let Some(name) = name_text(name)
        {
            let name = if name.contains([' ', '.']) {
                name.replace([' ', '.'], "_")
            } else {
                name
            };
            named.insert(name, change.into());
        }
    }
    if named.is_empty() {
        event.remove("o365audit.ModifiedProperties");
    } else {
        *held = named.into();
    }
}

/// `script_fb390089`: the platform's name for its code, from `params`.
fn platform_name(event: &mut Event, params: &Value) {
    let name = match event.get(PLATFORM) {
        Some(Value::String(code)) => params.get(code),
        Some(Value::Number(code)) => params.get(code.to_string()),
        _ => None,
    };
    if let Some(name) = name {
        event.update(PLATFORM, name.clone());
    }
}

/// `script_to_set_host_os_type`: the ECS operating system a platform's name holds.
fn host_os_type(event: &mut Event, _params: &Value) {
    const TYPES: [(&str, &str); 6] = [
        ("windows", "windows"),
        ("linux", "linux"),
        ("mac", "macos"),
        ("unix", "unix"),
        ("ios", "ios"),
        ("android", "android"),
    ];
    let Some(platform) = event.get_str(PLATFORM).map(str::as_bytes) else {
        return;
    };
    let names = |part: &str| {
        platform
            .windows(part.len())
            .any(|held| held.eq_ignore_ascii_case(part.as_bytes()))
    };
    if let Some((_, kind)) = TYPES.iter().find(|(part, _)| names(part)) {
        let _ = event.set("host.os.type", *kind);
    }
}

/// `script_39009c18`: the address of each alert link, which may be sent as the link itself.
fn alert_links(event: &mut Event, _params: &Value) {
    let Some(links) = event.take_array(ALERT_LINKS) else {
        return;
    };
    let addresses: Vec<Value> = links
        .into_iter()
        .map(|mut link| match link.get_mut("AlertLinkHref") {
            Some(address) => address.take(),
            None => link,
        })
        .filter(Value::is_string)
        .collect();
    if addresses.is_empty() {
        event.remove(ALERT_LINKS);
    } else {
        event.update(ALERT_LINKS, addresses);
    }
}

/// `script_85fa2c9b`: everyone a policy match's mail went to.
fn mail_recipients(event: &mut Event, _params: &Value) {
    let Some(mail) = event.get_object("o365audit.ExchangeMetaData") else {
        return;
    };
    let mut recipients = Vec::new();
    for field in ["To", "CC", "BCC"] {
        match mail.get(field) {
            Some(Value::Array(addresses)) => recipients.extend_from_slice(addresses),
            Some(address @ Value::String(_)) => recipients.push(address.clone()),
            _ => {}
        }
    }
    let _ = event.set("destination.user.email", recipients);
}

/// The rules a policy match hit.
#[derive(Default)]
struct RulesHit {
    ids: Vec<Value>,
    names: Vec<Value>,
    severity: i64,
    blocked: bool,
    /// Whether part of the match had a type no rule comes in.
    unread: bool,
}

impl RulesHit {
    fn read(policies: &Value) -> Self {
        let mut hit = Self::default();
        for policy in hit.objects(policies, "Rules") {
            for rule in hit.objects(&policy["Rules"], "Actions") {
                hit.add(rule);
            }
        }
        hit
    }

    /// A list of objects, or the one object with a `member` sent in place of a list.
    fn objects<'a>(&mut self, held: &'a Value, member: &str) -> &'a [Value] {
        let objects: &'a [Value] = match held {
            Value::Array(items) => items,
            Value::Object(one) if one.contains_key(member) => slice::from_ref(held),
            Value::Null => &[],
            _ => {
                self.unread = true;
                &[]
            }
        };
        self.unread |= !objects
            .iter()
            .all(|held| held.is_object() || held.is_null());
        objects
    }

    fn add(&mut self, rule: &Value) {
        let (id, name) = (&rule["RuleId"], &rule["RuleName"]);
        if !id.is_null() && !name.is_null() {
            self.ids.push(id.clone());
            self.names.push(name.clone());
        }
        match &rule["Severity"] {
            Value::String(name) => self.severity = self.severity.max(severity_code(name)),
            held => self.unread |= !held.is_null(),
        }
        match &rule["Actions"] {
            Value::String(actions) => self.blocked |= actions.contains("BlockAccess"),
            Value::Array(actions) => {
                self.blocked |= actions.iter().any(|action| action == "BlockAccess");
                self.unread |= !actions.iter().all(|action| action.is_string());
            }
            held => self.unread |= !held.is_null(),
        }
    }
}

/// `script_3a5b43dc`: the rules a policy match hit, the worst severity among
/// them and whether any blocked access.
fn policy_rules(event: &mut Event, _params: &Value) {
    let Some(hit) = event.get("o365audit.PolicyDetails").map(RulesHit::read) else {
        return;
    };
    for (path, matched) in [("rule.id", hit.ids), ("rule.name", hit.names)] {
        for value in matched {
            let _ = event.append(path, value);
        }
    }
    let let_through = match event.get_str("event.action") {
        Some("DlpRuleUndo") => true,
        Some("DlpInfo") => false,
        _ => event.has_value(EXCEPTION) && !event.is_empty_container(EXCEPTION),
    };
    if hit.blocked && !let_through {
        let _ = event.set("event.outcome", "failure");
    } else if let_through || !hit.unread {
        let _ = event.set("event.outcome", "success");
    } else if event.get_str("event.outcome") == Some("success") && !reports_success(event) {
        // An earlier step writes success for a record that gives no result.
        event.remove("event.outcome");
    }
    if !hit.unread || hit.severity > 0 {
        let _ = event.set("event.severity", hit.severity);
    }
    if hit.unread {
        unread(event, "PolicyDetails");
    }
}

/// Whether the record itself says the operation succeeded.
fn reports_success(event: &Event) -> bool {
    const SUCCESS: [&str; 4] = ["succeeded", "success", "partiallysucceeded", "true"];
    event
        .get_str("o365audit.ResultStatus")
        .is_some_and(|status| SUCCESS.iter().any(|word| status.eq_ignore_ascii_case(word)))
}

/// The number a policy rule's severity ranks at, 0 for a name it doesn't know.
fn severity_code(severity: &str) -> i64 {
    const RANKED: [&str; 4] = ["informational", "low", "medium", "high"];
    (1..)
        .zip(RANKED)
        .find_map(|(code, name)| severity.eq_ignore_ascii_case(name).then_some(code))
        .unwrap_or(0)
}

/// `script_ee9fc2d4`: each team member's address as a related user.
fn team_members(event: &mut Event, _params: &Value) {
    let members: Vec<Value> = event
        .get_array("o365audit.Members")
        .into_iter()
        .flatten()
        .filter_map(|member| member.get("UPN"))
        .filter(|upn| upn.as_str().is_some_and(|upn| !upn.is_empty()))
        .cloned()
        .collect();
    for member in members {
        let _ = event.append("related.user", member);
    }
}

/// `script_item_attachments`: a mail item's `name (598b); name (12b)` list as file records.
///
/// Elasticsearch leaves out a file whose name has no extension.
fn item_attachments(event: &mut Event, _params: &Value) {
    let Some(attachments) = event.get_string("o365audit.Item.Attachments") else {
        return;
    };
    let files = attachments.split(';').filter_map(attachment);
    if let Some(files) = members_for(event, "email.attachments", files) {
        let _ = event.set("email.attachments", files);
    }
}

/// One `name (598b)` entry as a file record.
fn attachment(entry: &str) -> Option<Value> {
    let (name, size) = entry.trim().strip_suffix("b)")?.rsplit_once(" (")?;
    let size: i64 = size.parse().ok()?;
    let name = name.trim();
    if name.is_empty() {
        return None;
    }
    let mut attached = json!({ "file": { "name": name, "size": size } });
    if let Some((_, extension)) = name.rsplit_once('.') {
        attached["file"]["extension"] = extension.into();
    }
    Some(attached)
}

/// `script_known_Data`: the members of an alert's data that have a mapped field of their own.
fn known_data(event: &mut Event, params: &Value) {
    let data = event.get_mut("o365audit.Data");
    let Some(data) = data.and_then(Value::as_object_mut) else {
        return;
    };
    let Some(flattened) = data.get("flattened") else {
        return;
    };
    let known: Vec<(String, Value)> = names(params, "knownKeys")
        .filter_map(|key| Some((key.to_owned(), flattened.get(key)?.clone())))
        .collect();
    data.extend(known);
}

/// `script_known_Data.Entities`: the values an alert's entities hold for each known key.
fn alert_entities(event: &mut Event, params: &Value) {
    let mut found: Map<String, Value> = Map::new();
    let entities = event.get_array("o365audit.Data.flattened.Entities");
    for entity in entities.into_iter().flatten() {
        for key in names(params, "knownEntityKeys") {
            if let Some(value) = entity.get(key).filter(|value| !value.is_null())
                && let Value::Array(held) = found.entry(key).or_insert_with(|| json!([]))
            {
                held.push(value.clone());
            }
        }
    }
    if !found.is_empty() {
        let _ = event.set("_tmp.entities", found);
    }
}

/// `script_tmp.entities.ThreatDetectionMethods`: the detection methods as one list.
fn detection_methods(event: &mut Event, _params: &Value) {
    let Some(held) = event.take_array("_tmp.entities.ThreatDetectionMethods") else {
        return;
    };
    let mut methods = Vec::with_capacity(held.len());
    for method in held {
        match method {
            Value::Array(several) => methods.extend(several),
            one @ Value::String(_) => methods.push(one),
            _ => {}
        }
    }
    let _ = event.set("o365audit.ThreatDetectionMethods", methods);
}

/// The script equivalents this module registers.
pub const ENTRIES: &[Entry] = &[
    Entry {
        hash: "a3d0726d34bed0ebb2771c2c574b301ea25a2523f32b64874dcd574d126d7cee",
        source: "o365",
        name: "event_original",
        run: event_original,
    },
    Entry {
        hash: "8309192897f1cb0ca96bdc0a1ac7a74a13878d404257d6edba67911a75022bad",
        source: "o365",
        name: "numbers_as_text",
        run: numbers_as_text,
    },
    Entry {
        hash: "83df451c436faa86f3e81e65d8747283deeb176f3248466d52afe8c84a9bcdd3",
        source: "o365",
        name: "split_actions",
        run: split_actions,
    },
    Entry {
        hash: "ba72ebdc9b2b595d01ae76e6a6cb0fd34e59a563f7edac1da6c99467102c1ca3",
        source: "o365",
        name: "parameters",
        run: parameters,
    },
    Entry {
        hash: "89947a9278e2440c1b0b631d0c340156d6efc56f8e544113d66f9e73a2fca6ca",
        source: "o365",
        name: "platform_name",
        run: platform_name,
    },
    Entry {
        hash: "56ea5b28b39437a63c8654e30562afd09edfb70893bbf60b60116d80e929a5b6",
        source: "o365",
        name: "host_os_type",
        run: host_os_type,
    },
    Entry {
        hash: "ef1e518d2fcc787043b799cc234ef0401f67840b318755354448c1aed7fd95e9",
        source: "o365",
        name: "extended_properties",
        run: extended_properties,
    },
    Entry {
        hash: "6a9b4ffd86f6e865c1c765cbc69f46fa2cead31ee96092f8046cef3f89f8c264",
        source: "o365",
        name: "modified_properties",
        run: modified_properties,
    },
    Entry {
        hash: "35346429fd988d261bdd7937d6295c2446e224fcf0290550a777e6eaf1c2ff50",
        source: "o365",
        name: "alert_links",
        run: alert_links,
    },
    Entry {
        hash: "336c9043f1efcc54e2a67ea3bee403a11e07f5128c1eefc618ba924c279c33dd",
        source: "o365",
        name: "mail_recipients",
        run: mail_recipients,
    },
    Entry {
        hash: "79f2762a57048664cf94400eddbd91b345df6c04e0f70639489bd18290816fc0",
        source: "o365",
        name: "policy_rules",
        run: policy_rules,
    },
    Entry {
        hash: "c8ded392dbd97084acf49673d8a17df7e612a4e287c3668bcd13fc715b8357ee",
        source: "o365",
        name: "team_members",
        run: team_members,
    },
    Entry {
        hash: "f292a6b2377f95e21c1aff26236dcdee1a2a075afb03b0845d05d53e653de003",
        source: "o365",
        name: "item_attachments",
        run: item_attachments,
    },
    Entry {
        hash: "dcc60a769c431bb2d48e3c3d995b1b5a36553b3dcc02649754a27c5a7789c48b",
        source: "o365",
        name: "known_data",
        run: known_data,
    },
    Entry {
        hash: "d87fe80dc9d6017d6e188cec968b41449d5568636658da8dd16cb6269f4337ca",
        source: "o365",
        name: "alert_entities",
        run: alert_entities,
    },
    Entry {
        hash: "d76ad891040eb33802c207260c7858d539274beaf36c2d8ab8bb27299c1817bb",
        source: "o365",
        name: "detection_methods",
        run: detection_methods,
    },
];
