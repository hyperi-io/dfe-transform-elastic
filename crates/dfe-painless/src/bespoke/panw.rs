// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `panw`'s file name, decryption fingerprint and version, and the HTTP
//! headers its URL logs leave unquoted.

use serde_json::Value;

use dfe_core::Event;

use super::Entry;
use crate::helpers::{self, digest_name};

/// `script_b7379098`: the file's name, off its path.
fn file_name(event: &mut Event, _params: &Value) {
    let name = event.get_str("file.path").and_then(helpers::file_name);
    if let Some(name) = name.map(str::to_owned) {
        let _ = event.set("file.name", name);
    }
}

/// `script_74fab875`: the certificate fingerprint under its algorithm.
fn certificate_hash(event: &mut Event, _params: &Value) {
    let Some(hash) = event.get_string("_temp_.hash") else {
        return;
    };
    if let Some(algorithm) = digest_name(&hash) {
        let _ = event.set(&format!("tls.client.hash.{algorithm}"), hash);
    }
}

/// `script_3573982d`: `TLS1.2` as a protocol and a version.
fn protocol_and_version(event: &mut Event, _params: &Value) {
    let Some(tls) = event.get_str("_temp_.tls") else {
        return;
    };
    let name = tls.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.');
    let version = &tls[name.len()..];
    if !version.contains(|c: char| c.is_ascii_digit()) {
        return;
    }
    let version = version.to_owned();
    let protocol = name.trim_end_matches(['v', 'V']).to_lowercase();
    let _ = event.set("tls.version", version);
    if !protocol.is_empty() {
        let _ = event.set("tls.version_protocol", protocol);
    }
}

/// `script_0f9eeb15`: a `,Name:"a, b";` column quoted as CSV wants it, so the
/// commas inside don't shift every column after it.
fn quote_http_headers(event: &mut Event, _params: &Value) {
    let Some(message) = event.get_str("message") else {
        return;
    };
    if let Some((start, end)) = headers_column(message) {
        let headers = message[start..end].replace('"', "\"\"");
        let quoted = format!("{}\"{headers}\"{}", &message[..start], &message[end..]);
        let _ = event.set("message", quoted);
    }
}

/// Where the first column that is headers and nothing else starts and ends.
fn headers_column(message: &str) -> Option<(usize, usize)> {
    let mut from = 0;
    loop {
        let start = from + message[from..].find(',')? + 1;
        from = start;
        if let Some(rest) = after_headers(&message[start..]) {
            from = message.len() - rest.len();
            if rest.is_empty() || rest.starts_with(',') {
                return Some((start, from));
            }
        }
    }
}

/// What follows the run of headers the text opens with, if it opens with one.
fn after_headers(text: &str) -> Option<&str> {
    std::iter::successors(after_header(text), |rest| after_header(rest)).last()
}

/// What follows the one `Name: "value"; ` the text opens with.
fn after_header(text: &str) -> Option<&str> {
    let named = text
        .trim_start_matches(|c: char| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
        .strip_prefix(':')
        .filter(|_| !text.starts_with(':'))?;
    let value = named.trim_start_matches(' ').strip_prefix('"')?;
    let (_, rest) = value.split_once('"')?;
    Some(rest.strip_prefix(';')?.trim_start_matches(' '))
}

/// The script equivalents this module registers.
pub const ENTRIES: &[Entry] = &[
    Entry {
        hash: "9f980c28bb5635e008b94e0d170e411c56d49839954e6befb59d2fa4b183a1fe",
        source: "panw",
        name: "file_name",
        run: file_name,
    },
    Entry {
        hash: "df5a33b8059b90a46216563551c53aeb8cb119e0adf117adc970036be2ef5b21",
        source: "panw",
        name: "certificate_hash",
        run: certificate_hash,
    },
    Entry {
        hash: "024df5a1a89169a00f2a7612114dd28ce99024f23207859d52ead24c167a2066",
        source: "panw",
        name: "protocol_and_version",
        run: protocol_and_version,
    },
    Entry {
        hash: "44eb70af5035fe61ae63a6a39651c26beee1616e2f1a676a40a8354f49f46e92",
        source: "panw",
        name: "quote_http_headers",
        run: quote_http_headers,
    },
];
