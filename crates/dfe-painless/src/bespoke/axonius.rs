// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `axonius`'s identity passes: the devices, employees and groups an identity
//! is associated with, the breach records attached to it, and its recording
//! flags.

use chrono::{NaiveDate, NaiveDateTime};
use serde_json::{Map, Value};

use super::Entry;
use crate::helpers::{names, painless_to_string, whole_number};
use dfe_core::event::Event;

/// The list of associated devices, and where each of its members goes.
const DEVICE_FIELDS: [(&str, &str); 3] = [
    ("device_id", "device.id"),
    ("device_model", "device.model.name"),
    ("device_serial", "device.serial_number"),
];

/// The instant format the breach records are written back in: UTC to the
/// millisecond, which is what `yyyy-MM-dd'T'HH:mm:ss.SSSXXX` renders there.
const OUT_FORMAT: &str = "%Y-%m-%dT%H:%M:%S%.3fZ";

/// `axonius/identity`, processor `script_process_associated_entities`:
/// `device.id`, `device.model.name`, `device.serial_number`, `related.user`,
/// and the MAC addresses normalised in place.
fn process_associated_entities(event: &mut Event, _params: &Value) {
    if event
        .get("axonius.identity.associated_devices")
        .is_some_and(Value::is_array)
    {
        for path in ["device", "device.model"] {
            if !event.has(path) {
                let _ = event.set(path, Value::Object(Map::new()));
            }
        }
        let mut devices = event
            .take_array("axonius.identity.associated_devices")
            .unwrap_or_default();
        for device in &mut devices {
            let Some(members) = device.as_object_mut() else {
                continue;
            };
            for (from, to) in DEVICE_FIELDS {
                for value in listed(members.get(from)) {
                    let _ = event.append_unique(to, value);
                }
            }
            // A MAC the vendor wrote with colons is rewritten to the dashed,
            // upper-cased spelling the rest of the package uses.
            if let Some(addresses) = members
                .get_mut("device_preferred_mac_address")
                .and_then(Value::as_array_mut)
            {
                for address in addresses.iter_mut().filter(|value| !value.is_null()) {
                    let text = painless_to_string(address).replace(':', "-").to_uppercase();
                    *address = Value::from(text);
                }
            }
        }
        event.update("axonius.identity.associated_devices", Value::Array(devices));
    }

    if let Some(employees) = event
        .get_array("axonius.identity.associated_employees")
        .cloned()
    {
        if !event.has("related") {
            let _ = event.set("related", Value::Object(Map::new()));
        }
        for employee in &employees {
            for value in listed(employee.get("username")) {
                let _ = event.append_unique("related.user", value);
            }
        }
    }

    if let Some(groups) = event
        .get_array("axonius.identity.associated_groups")
        .cloned()
    {
        if !event.has("related") {
            let _ = event.set("related", Value::Object(Map::new()));
        }
        for group in &groups {
            if let Some(name) = group.get("display_name").filter(|value| !value.is_null()) {
                let _ = event.append_unique("related.user", painless_to_string(name));
            }
        }
    }
}

/// The non-null members of a list, each as the string `toString` makes of it.
fn listed(value: Option<&Value>) -> Vec<Value> {
    value.and_then(Value::as_array).map_or_default(|items| {
        items
            .iter()
            .filter(|item| !item.is_null())
            .map(|item| Value::from(painless_to_string(item)))
            .collect()
    })
}

/// `axonius/identity`, processor `script_process_breaches_data`: every breach
/// record's dates, counts and flags, plus
/// `threat.enrichments.indicator.first_seen`.
///
/// A date the two formats cannot read is REMOVED rather than left as the
/// vendor wrote it, so nothing downstream date-parses a string twice.
fn process_breaches_data(event: &mut Event, params: &Value) {
    let Some(mut records) = event.take_array("axonius.identity.breaches_data") else {
        return;
    };
    for record in &mut records {
        let Some(members) = record.as_object_mut() else {
            continue;
        };
        for field in names(params, "dateFields") {
            let Some(raw) = members.get(field) else {
                continue;
            };
            if raw.is_null() || raw.as_str() == Some("") {
                continue;
            }
            match parse_date(&painless_to_string(raw)) {
                Some(parsed) => {
                    members.insert(field.to_owned(), Value::from(parsed));
                }
                None => {
                    members.shift_remove(field);
                }
            }
        }
        let added = members
            .get("added_date")
            .filter(|value| !value.is_null())
            .map(painless_to_string);

        coerce_count(members, "pwn_count");
        for field in names(params, "boolFields") {
            coerce_flag(members, field);
        }
        if let Some(added) = added {
            let _ = event.append_unique("threat.enrichments.indicator.first_seen", added);
        }
    }
    event.update("axonius.identity.breaches_data", Value::Array(records));
}

/// `axonius/identity`, the untagged recording processor: every
/// `axonius.identity.recording` flag as a boolean.
///
/// A value that is neither true nor false is REMOVED, which is how the
/// vendor's `auto_recording: "none"` leaves the document rather than staying
/// on as a string in a boolean field.
fn coerce_recording_flags(event: &mut Event, params: &Value) {
    coerce_fields(event, "axonius.identity.recording", params, "fields");
}

/// The flags of the meeting features, and their one count.
fn coerce_feature(event: &mut Event, params: &Value) {
    coerce_fields(event, "axonius.identity.feature", params, "boolFields");
}

/// The in-meeting settings' flags.
fn coerce_in_meeting_flags(event: &mut Event, params: &Value) {
    coerce_fields(event, "axonius.identity.in_meeting", params, "fields");
}

/// The identity's own flags.
fn coerce_identity_flags(event: &mut Event, params: &Value) {
    coerce_fields(event, "axonius.identity", params, "fields");
}

/// The meeting scheduling flags.
fn coerce_schedule_flags(event: &mut Event, params: &Value) {
    coerce_fields(event, "axonius.identity.schedule_meeting", params, "fields");
}

/// Each of the user's apps' flags.
fn coerce_app_flags(event: &mut Event, params: &Value) {
    coerce_fields(event, "axonius.identity.user_apps", params, "fields");
}

/// The flags `params` lists under `flags` as booleans, and those under
/// `longFields` as counts, in the object at `path` or in every object of the
/// list there.
fn coerce_fields(event: &mut Event, path: &str, params: &Value, flags: &str) {
    let held = match event.get_mut(path) {
        Some(Value::Array(items)) => items.as_mut_slice(),
        Some(held) => std::slice::from_mut(held),
        None => return,
    };
    for members in held.iter_mut().filter_map(Value::as_object_mut) {
        for field in names(params, flags) {
            coerce_flag(members, field);
        }
        for field in names(params, "longFields") {
            coerce_count(members, field);
        }
    }
}

/// One breach date in either spelling the vendor uses, as a UTC instant.
///
/// The day-of-week prefix is dropped before parsing because the vendor is
/// known to send one that disagrees with the date behind it.
fn parse_date(input: &str) -> Option<String> {
    let stripped = if input.chars().count() > 4 && input.find(',') == Some(3) {
        input[4..].trim()
    } else {
        input
    };
    if let Ok(stamp) = NaiveDateTime::parse_from_str(stripped, "%d %b %Y %H:%M:%S GMT") {
        return Some(stamp.format(OUT_FORMAT).to_string());
    }
    let date = NaiveDate::parse_from_str(stripped, "%Y-%m-%d").ok()?;
    Some(date.and_hms_opt(0, 0, 0)?.format(OUT_FORMAT).to_string())
}

/// One count as a Java long, or gone where it is not one.
fn coerce_count(members: &mut Map<String, Value>, field: &str) {
    let Some(value) = members.get(field) else {
        return;
    };
    if value.is_null() || value.is_i64() {
        return;
    }
    match whole_number(value) {
        Some(count) => {
            members.insert(field.to_owned(), Value::from(count));
        }
        None => {
            members.shift_remove(field);
        }
    }
}

/// One flag as a boolean, or gone where the vendor sent something that is
/// neither true nor false.
fn coerce_flag(members: &mut Map<String, Value>, field: &str) {
    let Some(value) = members.get(field) else {
        return;
    };
    if value.is_null() || value.is_boolean() {
        return;
    }
    match painless_to_string(value).to_lowercase().as_str() {
        "1" | "true" => {
            members.insert(field.to_owned(), Value::Bool(true));
        }
        "" | "0" | "false" => {
            members.insert(field.to_owned(), Value::Bool(false));
        }
        _ => {
            members.shift_remove(field);
        }
    }
}

/// The script equivalents this module registers.
pub const ENTRIES: &[Entry] = &[
    Entry {
        hash: "006e09306a16955e39ef85a98ebcc9c9edbc51a826e36678c65ece0f53b2cedb",
        source: "axonius",
        name: "process_associated_entities",
        run: process_associated_entities,
    },
    Entry {
        hash: "dcaba314277f19ce2a5cb9a2169c58ce7b72a9c89facb866fe4f9b2b431272d3",
        source: "axonius",
        name: "process_breaches_data",
        run: process_breaches_data,
    },
    Entry {
        hash: "33a62b6a59917cc495fb67627e3cbc9222c350d934727524adc09ab477abbfc3",
        source: "axonius",
        name: "coerce_recording_flags",
        run: coerce_recording_flags,
    },
    Entry {
        hash: "11aa8d8455dd0d7d710dac881821b4a4a33442f4f51f1df79f2dc8cdde78d604",
        source: "axonius",
        name: "coerce_feature",
        run: coerce_feature,
    },
    Entry {
        hash: "93211c26d8f42c73d849e588b2c9dc37217997309043cd8a4ad5d3f4d5035a06",
        source: "axonius",
        name: "coerce_in_meeting_flags",
        run: coerce_in_meeting_flags,
    },
    Entry {
        hash: "1e8faaa8c7e1dad0af4a5f7e8a5011f2bf1c76f5c8d4654e7f80f1911044d2cc",
        source: "axonius",
        name: "coerce_identity_flags",
        run: coerce_identity_flags,
    },
    Entry {
        hash: "fdc3b65b5ee125beefacfa3645d3828b8c1c67226a3434d13fe2400c060d99bd",
        source: "axonius",
        name: "coerce_schedule_flags",
        run: coerce_schedule_flags,
    },
    Entry {
        hash: "437876d949624956a7aee880cf9e324a88765e670b3e955d8be93f5d407ead76",
        source: "axonius",
        name: "coerce_app_flags",
        run: coerce_app_flags,
    },
];
