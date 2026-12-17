// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! Dissect patterns, compiled once per call site and run on grippo's dissect
//! parser.
//!
//! A key takes the text up to its delimiter's first match, `%{key->}` eats
//! repeats of that delimiter, `%{+key}` appends and `%{*k}` with `%{&k}` names
//! a field from the input. Nothing is written unless the whole pattern
//! matches. The generator hands over the pattern as grippo has to read it to
//! agree with Elasticsearch.
//!
//! A pattern that won't compile is logged once and matches nothing, rather
//! than panicking, as a grok pattern does.
//!
//! grippo trims a trailing line break off its input and Elasticsearch doesn't,
//! so an input ending in one gets a U+FFFF appended and is read whole.

use std::borrow::Cow;

use scalo::grippo::format::dissect::{Dissect, DissectConfig};
use scalo::grippo::parse::{Fields, Parsed, Parser};
use scalo::grippo::path;

/// Ends the pattern and the input when the input ends in a line break. Unicode
/// reserves U+FFFF for internal use. An input holding one keeps grippo's trim.
const SENTINEL: char = '\u{FFFF}';

/// The compiled form of a dissect pattern literal and its append separator,
/// built the first time its call site runs.
#[macro_export]
macro_rules! cached_dissect {
    ($pattern:literal, $separator:literal $(,)?) => {{
        static SITE: ::std::sync::OnceLock<$crate::dissect_cache::CompiledDissect> =
            ::std::sync::OnceLock::new();
        SITE.get_or_init(|| $crate::dissect_cache::CompiledDissect::new($pattern, $separator))
    }};
}

/// A dissect pattern in its compiled form.
pub struct CompiledDissect {
    /// `None` for a pattern that didn't build, which matches nothing.
    dissect: Option<Dissect>,
    /// The pattern ending in [`SENTINEL`], for an input ending in a line break.
    whole: Option<Dissect>,
}

impl CompiledDissect {
    /// Compile `pattern`, joining appended values with `separator`.
    #[must_use]
    pub fn new(pattern: &str, separator: &str) -> Self {
        let mut config = DissectConfig::default();
        pattern.clone_into(&mut config.pattern);
        separator.clone_into(&mut config.append_separator);
        let dissect = Dissect::from_config(&config)
            .inspect_err(|error| {
                tracing::error!(
                    pattern,
                    error = %error,
                    "dissect does not compile; this processor will match nothing"
                );
            })
            .ok();
        config.pattern.push(SENTINEL);
        let whole = dissect
            .as_ref()
            .and_then(|_| Dissect::from_config(&config).ok());
        Self { dissect, whole }
    }

    /// Write the fields this pattern reads from `input` into `event`, and say
    /// whether it matched.
    ///
    /// # Errors
    ///
    /// Propagates a failure to set a field on the event.
    pub fn extract_into(&self, input: &str, event: &mut crate::Event) -> crate::Result<bool> {
        let line: String;
        let (dissect, bytes) = match (&self.whole, &self.dissect) {
            (Some(whole), _) if input.ends_with(['\n', '\r']) && !input.contains(SENTINEL) => {
                line = format!("{input}{SENTINEL}");
                (whole, line.as_bytes())
            }
            (_, Some(dissect)) => (dissect, input.as_bytes()),
            (_, None) => return Ok(false),
        };
        let mut fields = Fields::new();
        if !matches!(dissect.parse(bytes, &mut fields), Ok(Parsed::Done)) {
            return Ok(false);
        }
        for (name, value) in fields.iter() {
            let text = String::from_utf8_lossy(&value.bytes);
            event.set(&event_path(name), text.as_ref())?;
        }
        Ok(true)
    }
}

/// The event path for a field name grippo wrote. A reference name holding a
/// dot comes back quoted, `["a.b"]`, and Elasticsearch writes it as `a.b`.
fn event_path(name: &str) -> Cow<'_, str> {
    if name.contains("[\"") {
        Cow::Owned(path::keys(name).collect::<Vec<_>>().join("."))
    } else {
        Cow::Borrowed(name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    fn run(pattern: &str, separator: &str, input: &str) -> Option<Value> {
        let mut event = crate::Event::new(json!({}));
        let matched = CompiledDissect::new(pattern, separator)
            .extract_into(input, &mut event)
            .ok()?;
        matched.then(|| event.as_value().clone())
    }

    /// Elasticsearch's results for each pattern shape the pipelines use. The
    /// cisco rows are the ASA and FTD 419002 and FTD 750003 patterns, and the
    /// `\r\n\r\n` rows `f5_bigip`'s ASM request header.
    #[test]
    fn reads_as_elasticsearch_does() {
        let rows: &[(&str, &str, &str, Option<Value>)] = &[
            (
                "%{a} %{b}",
                "",
                "1 2 3",
                Some(json!({"a": "1", "b": "2 3"})),
            ),
            (
                "%{a}|%{b}|%{}",
                "",
                "1|2|rest",
                Some(json!({"a": "1", "b": "2"})),
            ),
            (
                "%{a}|%{b}|%{}",
                "",
                "1|2|",
                Some(json!({"a": "1", "b": "2"})),
            ),
            ("[%{a}] %{b}", "", "x 1", None),
            (
                "%{a->} %{b}",
                "",
                "1     2",
                Some(json!({"a": "1", "b": "2"})),
            ),
            (
                "%{} urls %{*src}=%{&src} %{*dst}=%{&dst}",
                "",
                "1 urls src=10.0.0.1:1 dst=10.0.0.2:2",
                Some(json!({"src": "10.0.0.1:1", "dst": "10.0.0.2:2"})),
            ),
            ("%{*k}=%{&k}", "", "a.b=1", Some(json!({"a": {"b": "1"}}))),
            (
                "%{event.reason}from %{_temp_.cisco.source_interface}:%{source.address}/%{source.port} to %{_temp_.cisco.destination_interface}:%{destination.address}/%{destination.port} %{+event.reason}",
                "",
                "Duplicate TCP SYN from inside:10.0.0.1/1234 to outside:10.0.0.2/80 with different initial sequence number",
                Some(json!({
                    "event": {"reason": "Duplicate TCP SYN with different initial sequence number"},
                    "_temp_": {"cisco": {"source_interface": "inside", "destination_interface": "outside"}},
                    "source": {"address": "10.0.0.1", "port": "1234"},
                    "destination": {"address": "10.0.0.2", "port": "80"},
                })),
            ),
            (
                "Local:%{source.address}:%{source.port} Remote:%{destination.address}:%{destination.port} Username:%{user.name} %{event.reason} ERROR:%{+event.reason}",
                "",
                "Local:10.0.0.1:500 Remote:10.0.0.2:500 Username:bob Negotiation aborted due to ERROR: Failed to locate an item in the database",
                Some(json!({
                    "source": {"address": "10.0.0.1", "port": "500"},
                    "destination": {"address": "10.0.0.2", "port": "500"},
                    "user": {"name": "bob"},
                    "event": {"reason": "Negotiation aborted due to Failed to locate an item in the database"},
                })),
            ),
            ("%{a} %{+a}", ", ", "x y", Some(json!({"a": "x, y"}))),
            (
                "%{a} %{b}\r\n\r\n%{}",
                "",
                "GET /x\r\n\r\n",
                Some(json!({"a": "GET", "b": "/x"})),
            ),
            ("%{a} %{b}\r\n\r\n%{}", "", "GET /x\r\n", None),
            (
                "%{a} %{b}",
                "",
                "1 2\r\n",
                Some(json!({"a": "1", "b": "2\r\n"})),
            ),
        ];
        for (pattern, separator, input, want) in rows {
            assert_eq!(
                &run(pattern, separator, input),
                want,
                "{pattern} on {input}"
            );
        }
    }

    #[test]
    fn a_pattern_that_does_not_compile_matches_nothing() {
        assert_eq!(run("%{a}%{b}", "", "12"), None);
    }
}
