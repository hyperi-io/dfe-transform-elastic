// Project:   dfe-transform-elastic
// File:      fuzz/fuzz_targets/bodies.rs
// Purpose:   Parser fuzz bodies, shared by the libFuzzer bins and the stable seed test
// Language:  Rust
//
// License:   BUSL-1.1
// Copyright: (c) 2026 HYPERI PTY LIMITED

//! One function per target, each fed hostile bytes and required not to panic.
//!
//! This file uses `dfe_runtime` only, so the libFuzzer bins in `fuzz/fuzz_targets` and the stable
//! `cargo test` in `tests/fuzz_seeds.rs` compile the same bodies.

use dfe_runtime::Event;
use dfe_runtime::codegen_api::{csv_close_quote_gap, kv_put};
use dfe_runtime::csv_cache::CompiledCsv;
use dfe_runtime::date_formats::parse_date_out;
use dfe_runtime::prelude::{compiled_painless, painless_exec_plan};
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
pub fn grok_dissect(data: &[u8]) {
    let text = String::from_utf8_lossy(data);
    let mut event = Event::new(json!({}));
    for pattern in GROKS {
        let _ = dfe_runtime::grok_cache::grok(pattern).extract_into(&*text, &mut event);
    }
    let dissects = [
        dfe_runtime::cached_dissect!(
            "%{network.direction} %{network.transport} connection denied from \
             %{source.address}/%{source.port} to %{destination.address}/%{destination.port} flags \
             %{} on interface %{_temp_.cisco.source_interface}",
            ""
        ),
        dfe_runtime::cached_dissect!("%{+a} %{+a} %{*k}=%{&k} %{b->} %{c}", " "),
        dfe_runtime::cached_dissect!("[%{a}] <%{b}>%{c}|%{d}|%{rest}", ""),
    ];
    for dissect in dissects {
        let _ = dissect.extract_into(&text, &mut event);
    }
    std::hint::black_box(event);
}

/// Arbitrary text through the CSV readers and both key-value readers.
pub fn kv_csv(data: &[u8]) {
    let text = String::from_utf8_lossy(data);

    for (delimiter, quote) in [(',', '"'), ('|', '"'), (' ', '"'), ('\t', '\'')] {
        let line = csv_close_quote_gap(&text, delimiter, quote);
        std::hint::black_box(CompiledCsv::new(delimiter, quote).first_record(&line));
    }

    // The fortinet body reader, on the field its grok hands it.
    let mut event = Event::new(json!({ "syslog5424_msg": &*text }));
    let plan = compiled_painless!(
        "616465a14303f1c9021d087478f6982e6619a6c387a0914901e5e01a65f8d8b1",
        r#"{"params":null,"known":[{"SplitUnquotedKv":{"source":"syslog5424_msg","target":"fortinet.firewall","field_sep":" ","pair_sep":"="}}]}"#
    );
    let _ = painless_exec_plan(&mut event, plan);

    // A pipeline's `kv` processor writes each key the sender spelled as a field path.
    for pair in text.split(' ') {
        if let Some((key, value)) = pair.split_once('=')
            && !key.is_empty()
        {
            let _ = kv_put(&mut event, &format!("kv.{key}"), value);
        }
    }
    std::hint::black_box(serialise(&event));
}

/// Date formats the shipped pipelines name.
const DATE_FORMATS: [&str; 12] = [
    "ISO8601",
    "UNIX",
    "UNIX_MS",
    "TAI64N",
    "strict_date_optional_time_nanos",
    "yyyy-MM-dd HH:mm:ss.SSS",
    "yyyy-MM-dd'T'HH:mm:ss.SSS'Z'",
    "yyyy-MM-dd'T'HH:mm:ssZ",
    "yyyy-MM-dd hh:mm:ss a",
    "MMM d, yyyy h:mm:ss a",
    "MMM dd yyyy HH:mm:ss",
    "EEE., MMM d, HH:mm:ss z yyyy",
];

/// The first line is the value, the second the zone a `timezone` setting reads off the event.
pub fn date(data: &[u8]) {
    let text = String::from_utf8_lossy(data);
    let (value, zone) = text.split_once('\n').unwrap_or((&text, ""));
    for format in DATE_FORMATS {
        std::hint::black_box(parse_date_out(value, &[format], None, None));
        std::hint::black_box(parse_date_out(
            value,
            &[format],
            Some(zone),
            Some("yyyy-MM-dd HH:mm:ss.SSS"),
        ));
    }
}

/// The event as the sink writes it, which walks every field a reader set.
fn serialise(event: &Event) -> String {
    Value::to_string(event.as_value())
}
