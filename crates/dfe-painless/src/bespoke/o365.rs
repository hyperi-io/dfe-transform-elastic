// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `o365`'s audit records: name and value lists, policy matches, alert entities
//! and attachments.
//!
//! One record type's member can hold another type's text, number, list or map.
//! A member of a type its script can't read stays as it came, where
//! Elasticsearch drops the rest of the pipeline.

use serde_json::{Map, Value, json};

use dfe_core::Event;

use super::Entry;

const PLATFORM: &str = "o365audit.Platform";
const ACTIONS: &str = "o365audit.Actions";
const ALERT_LINKS: &str = "o365audit.AlertLinks";
const EXCEPTION: &str = "o365audit.ExceptionInfo";
const MODIFIED_PROPERTIES: &str = "o365audit.ModifiedProperties";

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
///
/// Text that isn't a whole number has no such form.
fn whole_number(value: &Value) -> Option<String> {
    let number: f64 = match value {
        Value::Number(number) if number.is_f64() => number.as_f64()?.trunc(),
        Value::Number(number) => return Some(number.to_string()),
        Value::String(text) if text.contains(['e', 'E']) => text.parse().ok()?,
        _ => return None,
    };
    (number.is_finite() && number.fract() == 0.0).then(|| format!("{number:.0}"))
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

/// The JSON text without each `QueryTime` in AM/PM form.
///
/// The record holds the same member in ISO 8601, and a JSON object keeps one of the two.
fn without_local_query_time(text: &str) -> String {
    const MEMBER: &str = "\"QueryTime\":\"";
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((before, value)) = rest.split_once(MEMBER) {
        out.push_str(before);
        match value.split_once('"') {
            Some((time, after)) if is_local_time(time) => {
                rest = if out.ends_with(',') {
                    out.pop();
                    after
                } else {
                    after.strip_prefix(',').unwrap_or(after)
                };
            }
            _ => {
                out.push_str(MEMBER);
                rest = value;
            }
        }
    }
    out.push_str(rest);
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
    named_values(event, "o365audit.Parameters");
}

/// `script_3607a99b`: the `ExtendedProperties` list as one member a name.
fn extended_properties(event: &mut Event, _params: &Value) {
    named_values(event, "o365audit.ExtendedProperties");
}

/// A list of `{Name, Value}` rows as an object, leaving out the rows with no value.
fn named_values(event: &mut Event, path: &str) {
    let Some(rows) = event.take_array(path) else {
        return;
    };
    let mut named = Map::with_capacity(rows.len());
    for row in rows {
        if let [Some(Value::String(name)), Some(value)] = members(row, ["Name", "Value"]) {
            named.insert(name, value);
        }
    }
    event.update(path, named);
}

/// A row's members under `keys`, none for a null.
fn members<const N: usize>(row: Value, keys: [&str; N]) -> [Option<Value>; N] {
    let mut found = [const { None }; N];
    if let Value::Object(row) = row {
        for (key, value) in row {
            if let Some(at) = keys.iter().position(|wanted| *wanted == key)
                && !value.is_null()
            {
                found[at] = Some(value);
            }
        }
    }
    found
}

/// `script_fc4d1742`: the `ModifiedProperties` list as an old and a new value for each name.
fn modified_properties(event: &mut Event, _params: &Value) {
    let Some(rows) = event.take_array(MODIFIED_PROPERTIES) else {
        return;
    };
    let mut named = Map::with_capacity(rows.len());
    for row in rows {
        if let [Some(Value::String(name)), Some(old), Some(new)] =
            members(row, ["Name", "OldValue", "NewValue"])
        {
            let change =
                Map::from_iter([("NewValue".to_owned(), new), ("OldValue".to_owned(), old)]);
            named.insert(name.replace([' ', '.'], "_"), change.into());
        }
    }
    if named.is_empty() {
        event.remove(MODIFIED_PROPERTIES);
    } else {
        event.update(MODIFIED_PROPERTIES, named);
    }
}

/// `script_fb390089`: the platform's name for its code, from `params`.
fn platform_name(event: &mut Event, params: &Value) {
    if let Some(code) = event.get_as_string(PLATFORM)
        && let Some(name) = params.get(&code)
    {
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
    let Some(platform) = event.get_str(PLATFORM).map(str::to_ascii_lowercase) else {
        return;
    };
    if let Some((_, kind)) = TYPES.iter().find(|(part, _)| platform.contains(part)) {
        let _ = event.set("host.os.type", *kind);
    }
}

/// `script_39009c18`: the address of each alert link.
fn alert_links(event: &mut Event, _params: &Value) {
    let Some(links) = event.take_array(ALERT_LINKS) else {
        return;
    };
    let addresses: Vec<Value> = links
        .into_iter()
        .filter_map(|mut link| link.get_mut("AlertLinkHref").map(Value::take))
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

/// `script_3a5b43dc`: the rules a policy match hit, the worst severity among
/// them and whether any blocked access.
fn policy_rules(event: &mut Event, _params: &Value) {
    let (mut ids, mut rule_names) = (Vec::new(), Vec::new());
    let (mut severity, mut blocked) = (0, false);
    let policies = event.get_array("o365audit.PolicyDetails");
    for rule in policies
        .into_iter()
        .flatten()
        .filter_map(|policy| policy.get("Rules")?.as_array())
        .flatten()
    {
        let member = |key: &str| rule.get(key).filter(|value| !value.is_null());
        if let (Some(id), Some(name)) = (member("RuleId"), member("RuleName")) {
            ids.push(id.clone());
            rule_names.push(name.clone());
        }
        severity = severity.max(member("Severity").map_or(0, severity_code));
        blocked |= match member("Actions") {
            Some(Value::Array(actions)) => actions.iter().any(|action| action == "BlockAccess"),
            Some(Value::String(actions)) => actions.contains("BlockAccess"),
            _ => false,
        };
    }
    for (path, matched) in [("rule.id", ids), ("rule.name", rule_names)] {
        for value in matched {
            let _ = event.append(path, value);
        }
    }
    let _ = event.set("event.severity", severity);

    let let_through = match event.get_str("event.action") {
        Some("DlpRuleUndo") => true,
        Some("DlpInfo") => false,
        _ => event.has_value(EXCEPTION) && !event.is_empty_container(EXCEPTION),
    };
    let outcome = if blocked && !let_through {
        "failure"
    } else {
        "success"
    };
    let _ = event.set("event.outcome", outcome);
}

/// The number a policy rule's severity ranks at, 0 for a name it doesn't know.
fn severity_code(severity: &Value) -> i64 {
    match severity.as_str().map(str::to_ascii_lowercase).as_deref() {
        Some("informational") => 1,
        Some("low") => 2,
        Some("medium") => 3,
        Some("high") => 4,
        _ => 0,
    }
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
    let Some(attachments) = event.get_str("o365audit.Item.Attachments") else {
        return;
    };
    let files: Vec<Value> = attachments.split(';').filter_map(attachment).collect();
    let _ = event.set("email.attachments", files);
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
    let Some(data) = event
        .as_value_mut()
        .pointer_mut("/o365audit/Data")
        .and_then(Value::as_object_mut)
    else {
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

/// The names a script's `params` lists under `key`.
fn names<'a>(params: &'a Value, key: &str) -> impl Iterator<Item = &'a str> + use<'a> {
    params
        .get(key)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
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
