// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `nginx_ingress_controller`'s event time, off an error line with no year.

use serde_json::Value;

use dfe_core::Event;
use dfe_core::date_formats::{iso8601_is_before, iso8601_plus, parse_date};

use super::Entry;

/// The error pipeline's script: the line's date in the latest year that puts it no
/// more than a day after it was read, or a complaint where it can't be read.
fn error_time(event: &mut Event, _params: &Value) {
    let _ = if let Some(at) = line_time(event) {
        event.set("timestamp", at)
    } else {
        let zone = event.get_as_string("event.timezone").unwrap_or_default();
        event.append(
            "error.message",
            format!("can't read the line's time in time zone [{zone}]"),
        )
    };
}

fn line_time(event: &Event) -> Option<String> {
    let zone = event.get_str("event.timezone")?;
    let latest = iso8601_plus(event.get_str("event.created")?, 'd', 1, 0)?;
    let part = |name: &str| event.get_as_i64(&format!("timestamp_{name}"));
    let date = format!(
        "{:02}-{:02}T{:02}:{:02}:{:02}.{:06}",
        part("month")?,
        part("day")?,
        part("hour")?,
        part("minute")?,
        part("second")?,
        part("nano")?,
    );
    let year: i64 = latest.get(..4)?.parse().ok()?;
    let format = ["yyyy-MM-dd'T'HH:mm:ss.SSSSSS"];
    [year, year - 1].iter().find_map(|year| {
        parse_date(&format!("{year}-{date}"), &format, Some(zone))
            .filter(|at| iso8601_is_before(&latest, at) == Some(false))
    })
}

/// The script equivalents this module registers.
pub const ENTRIES: &[Entry] = &[Entry {
    hash: "a948230537b6983b331b047ee94865be63a0fd09e3ee603dfff30b907d4ca88a",
    source: "nginx_ingress_controller",
    name: "error_time",
    run: error_time,
}];
