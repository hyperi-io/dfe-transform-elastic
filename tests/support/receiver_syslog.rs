// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! The record dfe-receiver writes for a syslog line, for tests.
//!
//! The split is copied from `src/server/syslog/convert.rs` at dfe-receiver v1.15.75-rc.1 with its
//! Cisco `sequence` and `timezone` fields, read with raw capture off and UTC for a stamp with no
//! zone. A change to the receiver's split needs the same change here.

use dfe_runtime::syslog_pri::severity_name;
use jiff::civil::DateTime;
use jiff::fmt::temporal::Pieces;
use jiff::tz::{Offset, TimeZone};
use jiff::{Timestamp, ZonedDateTime};
use serde_json::{Map, Value};
use syslog_loose::{ProcId, Protocol, SyslogFacility, SyslogSeverity, Variant};

/// The byte order mark, valid only at the start of an RFC 5424 MSG.
const BOM: char = '\u{feff}';

/// `line` as the receiver's syslog listener delivers it.
pub fn record(line: &str) -> Value {
    let r = parse(line);
    let mut out = Map::new();
    let mut put = |key: &str, value: Value| {
        out.insert(key.to_owned(), value);
    };
    put("message", r.message.into());
    if let Some(facility) = r.facility {
        put("facility", facility.as_str().into());
    }
    if let Some(severity) = r.severity.and_then(|s| severity_name(s as u8)) {
        put("severity", severity.into());
    }
    for (key, value) in [
        ("timestamp", r.timestamp.as_ref().map(rfc3339)),
        ("hostname", r.hostname.map(str::to_owned)),
        ("appname", r.appname.map(str::to_owned)),
        ("procid", r.procid),
        ("msgid", r.msgid.map(str::to_owned)),
        ("sequence", r.sequence.map(str::to_owned)),
        ("timezone", r.timezone.map(str::to_owned)),
    ] {
        if let Some(value) = value {
            put(key, value.into());
        }
    }
    if !r.structured_data.is_empty() {
        put("structured_data", r.structured_data.into());
    }
    put("_source", "syslog".into());
    Value::Object(out)
}

/// The fields of one syslog line.
struct Record<'a> {
    facility: Option<SyslogFacility>,
    severity: Option<SyslogSeverity>,
    timestamp: Option<ZonedDateTime>,
    hostname: Option<&'a str>,
    appname: Option<&'a str>,
    procid: Option<String>,
    msgid: Option<&'a str>,
    sequence: Option<&'a str>,
    timezone: Option<&'a str>,
    structured_data: Vec<Value>,
    message: &'a str,
}

impl<'a> Record<'a> {
    fn body(pri: Option<u8>, message: &'a str) -> Self {
        let (facility, severity) = pri.map_or((None, None), syslog_loose::decompose_pri);
        Self {
            facility,
            severity,
            timestamp: None,
            hostname: None,
            appname: None,
            procid: None,
            msgid: None,
            sequence: None,
            timezone: None,
            structured_data: Vec::new(),
            message,
        }
    }
}

fn parse(raw: &str) -> Record<'_> {
    let line = raw
        .trim_start_matches(BOM)
        .trim_start()
        .trim_end_matches(|c: char| c == '\0' || c.is_whitespace());
    let (pri, rest) = split_pri(line);
    if pri.is_some() && rest.starts_with("1 ") {
        let msg = syslog_loose::parse_message_with_year_tz(
            line,
            |_| 0,
            Some(TimeZone::fixed(Offset::UTC)),
            Variant::RFC5424,
        );
        if matches!(msg.protocol, Protocol::RFC5424(_)) {
            return from_5424(line, msg);
        }
    }
    parse_3164(pri, rest)
}

/// The PRI value and the text after it, when `line` opens with a valid `<PRI>`.
fn split_pri(line: &str) -> (Option<u8>, &str) {
    let b = line.as_bytes();
    if b.first() != Some(&b'<') {
        return (None, line);
    }
    let digits = b[1..]
        .iter()
        .take(4)
        .take_while(|d| d.is_ascii_digit())
        .count();
    if !(1..=3).contains(&digits) || b.get(1 + digits) != Some(&b'>') {
        return (None, line);
    }
    match line[1..=digits].parse::<u8>() {
        Ok(pri) if pri <= 191 => (Some(pri), &line[digits + 2..]),
        _ => (None, line),
    }
}

/// An RFC 5424 record, keeping the text of structured data that did not parse.
fn from_5424<'a>(line: &'a str, msg: syslog_loose::Message<&'a str>) -> Record<'a> {
    let mut message = msg.msg;
    if let Some(start) = nth_field_start(line, 6)
        && let Some(end) = offset_in(line, msg.msg)
        && let Some(text) = line.get(start..end)
        && text.starts_with('[')
        && count_sd_elements(text) > msg.structured_data.len()
    {
        message = &line[start..];
    }
    let structured_data = msg
        .structured_data
        .iter()
        .map(|element| {
            let params: Map<String, Value> = element
                .params
                .iter()
                .map(|(name, value)| ((*name).to_owned(), Value::from(*value)))
                .collect();
            serde_json::json!({ "id": element.id, "params": params })
        })
        .collect();
    Record {
        facility: msg.facility,
        severity: msg.severity,
        timestamp: msg.timestamp,
        hostname: msg.hostname,
        appname: msg.appname,
        procid: msg.procid.map(|p| match p {
            ProcId::PID(n) => n.to_string(),
            ProcId::Name(s) => s.to_owned(),
        }),
        msgid: msg.msgid,
        sequence: None,
        timezone: None,
        structured_data,
        message: message.strip_prefix(BOM).unwrap_or(message),
    }
}

/// Where the field after the `n`th space starts.
fn nth_field_start(line: &str, n: usize) -> Option<usize> {
    let mut start = 0;
    for _ in 0..n {
        start += line.as_bytes()[start..].iter().position(|&b| b == b' ')? + 1;
    }
    Some(start)
}

/// Where `part`, a slice of `line`, starts in it.
fn offset_in(line: &str, part: &str) -> Option<usize> {
    let at = part.as_ptr().addr().checked_sub(line.as_ptr().addr())?;
    (at + part.len() <= line.len()).then_some(at)
}

/// The `[...]` elements in a structured-data field, honouring quoted values.
fn count_sd_elements(text: &str) -> usize {
    let (mut count, mut in_element, mut in_quote, mut escaped) = (0, false, false, false);
    for b in text.bytes() {
        if in_quote {
            match (escaped, b) {
                (true, _) => escaped = false,
                (false, b'\\') => escaped = true,
                (false, b'"') => in_quote = false,
                (false, _) => {}
            }
            continue;
        }
        match b {
            b'[' if !in_element => {
                in_element = true;
                count += 1;
            }
            b']' if in_element => in_element = false,
            b'"' if in_element => in_quote = true,
            _ => {}
        }
    }
    count
}

/// An RFC 3164 record from the text after the PRI.
fn parse_3164(pri: Option<u8>, rest: &str) -> Record<'_> {
    let whole = Record::body(pri, rest.trim_start());
    let Some((stamp_at, sequence)) = stamp_start(rest) else {
        return whole;
    };
    let Some(stamp) = read_stamp(&rest[stamp_at..]) else {
        return whole;
    };
    let mut record = Record {
        timestamp: Some(stamp.at),
        sequence,
        ..whole
    };
    let after = stamp.rest;
    if let Some(body) = after.strip_prefix(':') {
        record.message = body.trim_start();
    } else if let Some((name, body)) = zone_colon(after, stamp.fractional) {
        record.timezone = Some(name);
        record.message = body;
    } else if after.starts_with(char::is_whitespace) || after.is_empty() {
        let (hostname, tag, message) = header_fields(after.trim_start());
        record.hostname = hostname;
        if let Some((name, pid)) = tag {
            record.appname = Some(name);
            record.procid = pid.map(str::to_owned);
        }
        record.message = message;
    } else {
        record.message = after;
    }
    record.message = record.message.strip_prefix(BOM).unwrap_or(record.message);
    record
}

/// Where the stamp starts, past any Cisco sequence number and clock marker,
/// and that sequence number.
fn stamp_start(rest: &str) -> Option<(usize, Option<&str>)> {
    let b = rest.as_bytes();
    let digits = b.iter().take_while(|d| d.is_ascii_digit()).count();
    let sequence = (digits > 0 && b[digits..].starts_with(b": ")).then(|| &rest[..digits]);
    let mut at = sequence.map_or(0, |number| number.len() + 2);
    if matches!(b.get(at), Some(b'*' | b'.')) {
        at += 1;
    }
    let s = &b[at..];
    let opens = s.get(..3).and_then(month_number).is_some() && s.get(3) == Some(&b' ')
        || s.len() > 4 && s[..4].iter().all(u8::is_ascii_digit) && s[4] == b'-';
    opens.then_some((at, sequence))
}

/// A stamp read off the front of a header.
struct Stamp<'a> {
    at: ZonedDateTime,
    /// The stamp carried fractional seconds.
    fractional: bool,
    /// The header after the stamp.
    rest: &'a str,
}

/// An RFC 3339 stamp, or `MMM DD [YYYY] HH:MM:SS[.frac]` read in UTC.
fn read_stamp(s: &str) -> Option<Stamp<'_>> {
    let b = s.as_bytes();
    if b.first().is_some_and(u8::is_ascii_digit) {
        let end = b
            .iter()
            .position(u8::is_ascii_whitespace)
            .unwrap_or(b.len());
        let at = parse_rfc3339(&s[..end])?;
        return Some(Stamp {
            at,
            fractional: false,
            rest: &s[end..],
        });
    }
    let month = month_number(b.get(..3)?)?;
    let at = skip_spaces(b, 3)?;
    let (day, at) = number(b, at, 2)?;
    let at = skip_spaces(b, at)?;
    let (first, end) = number(b, at, 4)?;
    let (year, hour, at) = if end - at == 4 {
        let at = skip_spaces(b, end)?;
        let (hour, at) = number(b, at, 2)?;
        (Some(first), hour, at)
    } else {
        (None, first, end)
    };
    let (minute, at) = number(b, expect(b, at, b':')?, 2)?;
    let (second, mut at) = number(b, expect(b, at, b':')?, 2)?;
    let mut nanos = 0;
    let fractional = b.get(at) == Some(&b'.') && b.get(at + 1).is_some_and(u8::is_ascii_digit);
    if fractional {
        let digits = b[at + 1..]
            .iter()
            .take_while(|d| d.is_ascii_digit())
            .count();
        for (i, d) in b[at + 1..at + 1 + digits].iter().take(9).enumerate() {
            nanos += u32::from(d - b'0') * 10u32.pow(8 - u32::try_from(i).ok()?);
        }
        at += 1 + digits;
    }
    let zone = TimeZone::fixed(Offset::UTC);
    let year = match year {
        Some(year) => i32::try_from(year).ok()?,
        None => year_for(month, &Timestamp::now().to_zoned_datetime(zone.clone())),
    };
    let civil = DateTime::new(
        i16::try_from(year).ok()?,
        i8::try_from(month).ok()?,
        i8::try_from(day).ok()?,
        i8::try_from(hour).ok()?,
        i8::try_from(minute).ok()?,
        i8::try_from(second).ok()?,
        i32::try_from(nanos).ok()?,
    )
    .ok()?;
    Some(Stamp {
        at: civil.to_zoned_datetime(zone).ok()?,
        fractional,
        rest: &s[at..],
    })
}

/// A stamp with a date, a time and a `Z` or numeric offset, in that offset.
fn parse_rfc3339(s: &str) -> Option<ZonedDateTime> {
    let pieces = Pieces::parse(s).ok()?;
    let civil = pieces.date().to_datetime(pieces.time()?);
    let zone = TimeZone::fixed(pieces.offset()?.to_numeric_offset());
    civil.to_zoned_datetime(zone).ok()
}

/// RFC 3339 in the stamp's own offset, with the fewest of 3, 6 or 9 fraction digits.
fn rfc3339(at: &ZonedDateTime) -> String {
    let civil = at.datetime();
    let nanos = civil.subsec_nanosecond();
    let fraction = match nanos {
        0 => String::new(),
        n if n % 1_000_000 == 0 => format!(".{:03}", n / 1_000_000),
        n if n % 1_000 == 0 => format!(".{:06}", n / 1_000),
        n => format!(".{n:09}"),
    };
    let seconds = at.offset().seconds();
    let sign = if seconds < 0 { '-' } else { '+' };
    let minutes = seconds.unsigned_abs() / 60;
    format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}{fraction}{sign}{:02}:{:02}",
        civil.year(),
        civil.month(),
        civil.day(),
        civil.hour(),
        civil.minute(),
        civil.second(),
        minutes / 60,
        minutes % 60
    )
}

/// The year of a stamp in `month` with none of its own, received at `now`.
fn year_for(month: u32, now: &ZonedDateTime) -> i32 {
    let year = i32::from(now.year());
    match (month, now.month()) {
        (12, 1) => year - 1,
        (1, 12) => year + 1,
        _ => year,
    }
}

/// `Jan` to `Dec` in any case, as 1 to 12.
fn month_number(name: &[u8]) -> Option<u32> {
    const MONTHS: [&[u8; 3]; 12] = [
        b"jan", b"feb", b"mar", b"apr", b"may", b"jun", b"jul", b"aug", b"sep", b"oct", b"nov",
        b"dec",
    ];
    let name: [u8; 3] = name.try_into().ok()?;
    let lower = name.map(|c| c.to_ascii_lowercase());
    let index = MONTHS.iter().position(|m| **m == lower)?;
    u32::try_from(index + 1).ok()
}

/// The index past one or more spaces at `at`.
fn skip_spaces(b: &[u8], at: usize) -> Option<usize> {
    let n = b.get(at..)?.iter().take_while(|&&c| c == b' ').count();
    (n > 0).then_some(at + n)
}

/// The index past `want` at `at`.
fn expect(b: &[u8], at: usize, want: u8) -> Option<usize> {
    (b.get(at) == Some(&want)).then_some(at + 1)
}

/// A number of 1 to `max` digits at `at`, and the index past it.
fn number(b: &[u8], at: usize, max: usize) -> Option<(u32, usize)> {
    let digits = b
        .get(at..)?
        .iter()
        .take_while(|d| d.is_ascii_digit())
        .count();
    if !(1..=max).contains(&digits) {
        return None;
    }
    let value = b[at..at + digits]
        .iter()
        .fold(0, |n, d| n * 10 + u32::from(d - b'0'));
    Some((value, at + digits))
}

/// The zone name and body after a Cisco stamp: ` EST: body`.
///
/// With no fraction a token closing in a colon is as likely a host, so it is a
/// zone only when spelt like one and followed by a `%` mnemonic.
fn zone_colon(after: &str, fractional: bool) -> Option<(&str, &str)> {
    let rest = after.strip_prefix(' ')?;
    let len = rest.bytes().take_while(u8::is_ascii_alphanumeric).count();
    let (name, tail) = rest.split_at_checked(len)?;
    let body = tail.strip_prefix(':').filter(|_| len > 0)?;
    if !(body.is_empty() || body.starts_with(char::is_whitespace)) {
        return None;
    }
    let body = body.trim_start();
    (fractional || (spelt_as_a_zone(name) && body.starts_with('%'))).then_some((name, body))
}

/// Three to five capitals ending in `T`, as most zone names do, or `UTC` or `MSK`.
fn spelt_as_a_zone(name: &str) -> bool {
    matches!(name, "UTC" | "MSK")
        || (3..=5).contains(&name.len())
            && name.ends_with('T')
            && name.bytes().all(|b| b.is_ascii_uppercase())
}

/// A tag: its name and any pid.
type Tag<'a> = (&'a str, Option<&'a str>);

/// The hostname, tag and message of the header after the stamp.
fn header_fields(fields: &str) -> (Option<&str>, Option<Tag<'_>>, &str) {
    if let Some(body) = fields.strip_prefix(':') {
        return (None, None, body.trim_start());
    }
    let (first, after) = token(fields);
    if first.is_empty() {
        return (None, None, "");
    }
    // No host name opens a JSON value, so the line has none and its body is whole.
    if first.starts_with(['{', '[']) {
        return (None, None, fields);
    }
    if let Some(host) = first.strip_suffix(':') {
        if host.contains('[') {
            return match parse_tag(first) {
                Some(tag) => (None, Some(tag), after.trim_start()),
                None => (None, None, fields),
            };
        }
        return (Some(host), None, after.trim_start());
    }
    let hostname = (first != "-").then_some(first);
    let rest = after.trim_start();
    let (second, after) = token(rest);
    match parse_tag(second) {
        Some(tag) => (hostname, Some(tag), after.trim_start()),
        None => (hostname, None, rest),
    }
}

/// The token up to the first whitespace, and the text after it.
fn token(s: &str) -> (&str, &str) {
    s.split_at(s.find(char::is_whitespace).unwrap_or(s.len()))
}

/// RFC 3164 tag grammar: `name:` or `name[pid]:`.
fn parse_tag(token: &str) -> Option<Tag<'_>> {
    let tag = token.strip_suffix(':')?;
    let (name, pid) = match tag.strip_suffix(']').and_then(|t| t.split_once('[')) {
        Some((name, pid)) if !pid.is_empty() && !pid.contains(['[', ']']) => (name, Some(pid)),
        Some(_) => return None,
        None => (tag, None),
    };
    let valid = !name.is_empty()
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'/'));
    valid.then_some((name, pid))
}
