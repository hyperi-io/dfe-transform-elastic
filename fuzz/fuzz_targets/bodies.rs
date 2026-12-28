// Project:   dfe-transform-elastic
// File:      fuzz/fuzz_targets/bodies.rs
// Purpose:   Parser fuzz bodies, shared by the libFuzzer bins and the stable seed test
// Language:  Rust
//
// License:   BUSL-1.1
// Copyright: (c) 2026 HYPERI PTY LIMITED

//! One function per target, each fed hostile bytes and required not to panic.
//!
//! Each returns which of its readers took the input, so the seed test can fail a reader no seed
//! reaches. This file uses `dfe_runtime` only, so the libFuzzer bins in `fuzz/fuzz_targets` and
//! the stable `cargo test` in `tests/fuzz_seeds.rs` compile the same bodies.

use dfe_runtime::Event;
use dfe_runtime::codegen_api::csv_close_quote_gap;
use dfe_runtime::csv_cache::CompiledCsv;
use dfe_runtime::date_formats::parse_date_out;
use serde_json::{Value, json};

/// Grok patterns the shipped pipelines and the syslog headers in front of them read with.
const GROKS: [&str; 8] = [
    "^%{SYSLOG5424PRI}%{NONNEGINT:ver} +%{TIMESTAMP_ISO8601:ts} %{SYSLOG5424SD:sd} \
     %{GREEDYDATA:message}$",
    "%{SYSLOGLINE}",
    "%{SYSLOGTIMESTAMP:ts} (?:%{IPORHOST:host} )?%{PROG:program}(?:\\[%{POSINT:pid}\\])?: \
     %{GREEDYDATA:message}",
    "^%{NOTSPACE} '%{NOTSPACE:server.user.name}' executed %{NOTSPACE} \
     %{GREEDYDATA:_temp_.cisco.command_line_arguments}",
    "User '%{NOTSPACE:server.user.name}', running %{QUOTEDSTRING} from IP %{IP:source.address}, \
     executed %{QUOTEDSTRING:_temp_.cisco.command_line_arguments}",
    "(%{NOTSPACE:source.user.name}@)?%{IP:source.address}(\\(%{DATA}\\))? %{DATA} \
     (%{NOTSPACE}@)?%{IPORHOST:destination.address}:%{GREEDYDATA:url.original}",
    "^User authentication %{DATA}:(?:\\s*IP address: %{IP:source.address},)? Uname: \
     %{DATA:server.user.name}$",
    "^%{IPV4:ip}:%{PORT:port:long} %{NUMBER:n:float} %{MAC:mac}$",
];

/// Arbitrary text through the grok patterns and the dissect patterns.
pub fn grok_dissect(data: &[u8]) -> Vec<bool> {
    let text = String::from_utf8_lossy(data);
    let mut event = Event::new(json!({}));
    let groks = GROKS.map(|pattern| {
        let grok = dfe_runtime::grok_cache::grok(pattern);
        grok.extract_into(&*text, &mut event).unwrap_or(false)
    });
    let dissects = [
        dfe_runtime::cached_dissect!(
            "%{network.direction} %{network.transport} connection denied from \
             %{source.address}/%{source.port} to %{destination.address}/%{destination.port} flags \
             %{} on interface %{_temp_.cisco.source_interface}",
            ""
        ),
        dfe_runtime::cached_dissect!("%{+a} %{+a} %{*k}=%{&k} %{b->} %{c}", " "),
        dfe_runtime::cached_dissect!("[%{a}] <%{b}>%{c}|%{d}|%{rest}", ""),
    ]
    .map(|dissect| dissect.extract_into(&text, &mut event).unwrap_or(false));
    std::hint::black_box(serialise(&event));
    groks.into_iter().chain(dissects).collect()
}

/// Arbitrary text through the CSV reader in each dialect a pipeline names.
pub fn csv(data: &[u8]) -> Vec<bool> {
    let text = String::from_utf8_lossy(data);
    [(',', '"'), ('|', '"'), (' ', '"'), ('\t', '\'')]
        .into_iter()
        .map(|(delimiter, quote)| {
            let line = csv_close_quote_gap(&text, delimiter, quote);
            let record = CompiledCsv::new(delimiter, quote).first_record(&line);
            record.get(1).is_some()
        })
        .collect()
}

/// Date formats the shipped pipelines name, and one whose text holds a two-byte character.
const DATE_FORMATS: [&str; 12] = [
    "ISO8601",
    "UNIX",
    "UNIX_MS",
    "strict_date_optional_time_nanos",
    "yyyy-MM-dd HH:mm:ss.SSS",
    "yyyy-MM-dd'T'HH:mm:ss.SSS'Z'",
    "yyyy-MM-dd'T'HH:mm:ssZ",
    "yyyy-MM-dd hh:mm:ss a",
    "MMM d, yyyy h:mm:ss a",
    "MMM dd yyyy HH:mm:ss",
    "EEE., MMM d, HH:mm:ss z yyyy",
    "'abcdefghi\u{3a9}'yyyy-MM-dd HH:mm:ss",
];

/// The output formats a pipeline can ask for, the default first.
const DATE_OUTPUTS: [Option<&str>; 5] = [
    None,
    Some("yyyy-MM-dd HH:mm:ss.SSS"),
    Some("epoch_millis"),
    Some("epoch_second"),
    Some("strict_date_optional_time_nanos"),
];

/// The first line is the value, the second the zone a `timezone` setting reads off the event.
pub fn date(data: &[u8]) -> Vec<bool> {
    let text = String::from_utf8_lossy(data);
    let (value, zone) = text.split_once('\n').unwrap_or((&text, ""));
    let zone = zone.trim_end();
    DATE_FORMATS
        .into_iter()
        .map(|format| {
            let read = parse_date_out(value, &[format], None, None);
            for output in DATE_OUTPUTS {
                std::hint::black_box(parse_date_out(value, &[format], Some(zone), output));
            }
            read.is_some()
        })
        .collect()
}

/// The event as the sink writes it, which walks every field a reader set.
fn serialise(event: &Event) -> String {
    Value::to_string(event.as_value())
}
