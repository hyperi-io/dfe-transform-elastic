// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `zscaler_zia`'s check that a feed uses the documented template, and the
//! percent signs its hex encoding leaves bare.

use serde_json::Value;

use dfe_core::Event;

use super::Entry;
use crate::helpers::{names, painless_to_string};

/// The most of a feed's own text an `error.message` quotes, in bytes.
const QUOTED_MAX: usize = 512;

/// The feed's version, or its field names where it sends no version, against
/// what the template expects.
fn check_template(event: &mut Event, params: &Value) {
    if event.has_value("resp.version") {
        return check_version(event, params, "resp.version");
    }
    let Some(record) = event.get_object("json") else {
        return;
    };
    let mut names: Vec<&str> = record.keys().map(String::as_str).collect();
    names.sort_unstable();
    let names = names.join("|");
    let expected = match params.pointer("/expect/fields") {
        Some(Value::String(fields)) => *fields == names,
        Some(Value::Object(sets)) => {
            sets.contains_key(&names) || sets.keys().any(|set| same_names(set, &names))
        }
        _ => return,
    };
    if !expected {
        report(event, params, "field set", &names);
    }
}

/// Whether a set the template lists out of order is these sorted names.
fn same_names(set: &str, sorted: &str) -> bool {
    if set.len() != sorted.len() {
        return false;
    }
    let mut names: Vec<&str> = set.split('|').collect();
    names.sort_unstable();
    names.into_iter().eq(sorted.split('|'))
}

/// The version a feed stamps on its own record.
fn check_record_version(event: &mut Event, params: &Value) {
    if let Some(stream) = params.get("data_stream").and_then(Value::as_str) {
        check_version(event, params, &format!("zscaler_zia.{stream}.version"));
    }
}

/// The version at `path` against the one the template carries.
fn check_version(event: &mut Event, params: &Value, path: &str) {
    let held = event.get(path);
    if held != params.pointer("/expect/version") {
        let held = held.map_or_else(|| "none".to_owned(), painless_to_string);
        report(event, params, "template version", &held);
    }
}

/// Say which part of the feed isn't what the template sends.
fn report(event: &mut Event, params: &Value, part: &str, held: &str) {
    let quoted = &held[..held.floor_char_boundary(QUOTED_MAX)];
    let stream = params
        .get("data_stream")
        .and_then(Value::as_str)
        .unwrap_or_default();
    let _ = event.append(
        "error.message",
        format!("the {stream} feed's {part} is not the one its template sends: {quoted}"),
    );
}

/// Each named field with a `%` that opens no escape written as `%25`, which
/// lets the URL decoder after it read the rest.
fn escape_bare_percents(event: &mut Event, params: &Value) {
    let Some(record) = event.as_value_mut().get_mut("json") else {
        return;
    };
    for field in names(params, "fields") {
        if let Some(Value::String(text)) = record.get_mut(field)
            && let bare = text.split('%').skip(1).filter(|part| is_bare(part)).count()
            && bare > 0
        {
            *text = percents_escaped(text, bare);
        }
    }
}

/// Whether the text after a `%` makes no escape of it.
fn is_bare(after: &str) -> bool {
    !matches!(
        after.as_bytes(),
        [high, low, ..] if high.is_ascii_hexdigit() && low.is_ascii_hexdigit()
    )
}

/// The text with each of its `bare` percent signs escaped.
fn percents_escaped(text: &str, bare: usize) -> String {
    let mut escaped = String::with_capacity(text.len() + 2 * bare);
    let mut parts = text.split('%');
    escaped.push_str(parts.next().unwrap_or_default());
    for part in parts {
        escaped.push_str(if is_bare(part) { "%25" } else { "%" });
        escaped.push_str(part);
    }
    escaped
}

/// The script equivalents this module registers.
pub const ENTRIES: &[Entry] = &[
    Entry {
        hash: "663ee170a7e45b0896c17a09fcd5b3ed75fd71a28429a61100eaeffcae38faea",
        source: "zscaler_zia",
        name: "check_template",
        run: check_template,
    },
    Entry {
        hash: "484c250d7872083e9f504042c3cb3828e7533f319d8f2a828da182656eca1b55",
        source: "zscaler_zia",
        name: "check_template",
        run: check_template,
    },
    Entry {
        hash: "5a5e1684572e6ad224a2d0aa33d40692fbc412de1301ab92fbbfa01afe5db504",
        source: "zscaler_zia",
        name: "check_template",
        run: check_template,
    },
    Entry {
        hash: "eac69c357994430f131924bdde2a467b47e7f3a75f4d90df8f1d6e11d6a9f74e",
        source: "zscaler_zia",
        name: "check_record_version",
        run: check_record_version,
    },
    Entry {
        hash: "6406c8f6f2fdd073640f4fedbc1d0685a2e2dff78226904933ee7ca91f51a217",
        source: "zscaler_zia",
        name: "check_record_version",
        run: check_record_version,
    },
    Entry {
        hash: "4469538e5aa7579923bd035a93b59943eae253dbbd44c32b5704991bcb0d3ab4",
        source: "zscaler_zia",
        name: "check_record_version",
        run: check_record_version,
    },
    Entry {
        hash: "fc3ea656ec07f100855b3bdfcbd39f97076697f532280ca2b7d5a78a502c1067",
        source: "zscaler_zia",
        name: "check_record_version",
        run: check_record_version,
    },
    Entry {
        hash: "614b5e0c5a596b1b499a3cd03b6b70717cf826ee7e3cc5e3e3f456b733380d1c",
        source: "zscaler_zia",
        name: "escape_bare_percents",
        run: escape_bare_percents,
    },
];
