// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! Names the source of a syslog line by what is written in it.
//!
//! Agentless mode serves one dfe-receiver stream that carries many device
//! types, so each event is matched against the marker table in `markers`
//! and the winner's transform runs. grippo's `SignatureSet` finds every
//! literal in one overlapping pass over the line. No regex runs.
//!
//! Re-derive the cost with `cargo bench --bench detect`.

mod labels;
mod markers;
mod signatures;
mod verify;

use std::cell::RefCell;
use std::sync::LazyLock;

use dfe_runtime::event::Event;
use scalo::grippo::strmatch::{self, SignatureScratch, SignatureSet};
use serde_json::Value;

use crate::envelope::{compliance, linux, macos};
use markers::{CEF, SIGNATURES};
use signatures::Signature;

/// The `_source` label of a transform's output: its name in the dfe-schemas catalogue, or ours for
/// a source the catalogue has no entry for.
#[must_use]
pub fn label(variant: &str) -> Option<&'static str> {
    labels::label(variant)
        .or_else(|| macos::label(variant))
        .or_else(|| compliance::label(variant))
        .or_else(|| linux::label(variant))
}

/// The text of one event a marker may appear in.
///
/// The receiver splits a syslog line, so a marker that was in the header on the
/// wire is in `head` here. Both are searched with the same table.
#[derive(Debug, Clone, Copy, Default)]
pub struct Haystacks<'a> {
    /// The message body, or the whole raw line when the receiver kept it.
    pub body: &'a [u8],
    /// ` hostname appname msgid `, the structured data as `[id key="value"]`, then
    /// the tag joined back to the start of the body. The spaces keep a marker such as ` vpxd ` as separate from its neighbours
    /// as it was on the line.
    pub head: &'a [u8],
}

/// Why a [`Detector`] could not be built.
#[derive(Debug, thiserror::Error)]
pub enum DetectError {
    /// A `candidates` entry names no detectable source.
    #[error("source.detect.candidates names {0:?}, which no marker detects")]
    UnknownCandidate(String),
    /// The automaton refused the marker table.
    #[error("the marker table does not build: {0}")]
    Build(String),
}

/// Every source the table can name, sorted.
pub fn detectable() -> &'static [&'static str] {
    static NAMES: LazyLock<Vec<&'static str>> = LazyLock::new(|| {
        let mut names: Vec<&'static str> = SIGNATURES
            .iter()
            .map(|s| s.source)
            .chain(CEF.iter().map(|c| c.source))
            .collect();
        names.sort_unstable();
        names.dedup();
        names
    });
    &NAMES
}

/// Where `source` sits in [`detectable`].
fn rank(source: &str) -> usize {
    detectable().binary_search(&source).unwrap_or_default()
}

thread_local! {
    /// The set's per-line scratch, reused across events on this thread.
    static SCRATCH: RefCell<Option<SignatureScratch>> = const { RefCell::new(None) };
}

/// The opener of a CEF or LEEF header, and its length.
const HEADERS: [(&[u8], usize); 2] = [(b"CEF:", 4), (b"LEEF:", 5)];

/// The marker table, built once from the candidates.
pub struct Detector {
    set: SignatureSet,
    /// The retained signatures, in the set's order.
    slots: Vec<&'static Signature>,
    /// Position in [`detectable`] of each slot's source, then of each retained CEF entry's.
    ranks: Vec<usize>,
    cef: Vec<&'static signatures::CefMarker>,
    /// The longest literal, which is as far into the body as a marker starting in the tag reaches.
    reach: usize,
}

impl Detector {
    /// Build over `candidates`, or over every detectable source when it is empty.
    ///
    /// # Errors
    ///
    /// [`DetectError::UnknownCandidate`] when a name is not one of [`detectable`].
    pub fn new(candidates: &[String]) -> Result<Self, DetectError> {
        if let Some(bad) = candidates
            .iter()
            .find(|c| !detectable().contains(&c.as_str()))
        {
            return Err(DetectError::UnknownCandidate(bad.clone()));
        }
        let keep = |source: &str| candidates.is_empty() || candidates.iter().any(|c| c == source);
        let failed = |e: strmatch::SignatureError| DetectError::Build(e.to_string());

        let slots: Vec<&'static Signature> = SIGNATURES.iter().filter(|s| keep(s.source)).collect();
        let cef: Vec<_> = CEF.iter().filter(|c| keep(c.source)).collect();
        let mut ranks: Vec<usize> = slots.iter().map(|s| rank(s.source)).collect();
        ranks.extend(cef.iter().map(|c| rank(c.source)));

        let mut built = Vec::with_capacity(slots.len() + 1);
        for sig in &slots {
            let builder = strmatch::Signature::builder().priority(sig.priority);
            let builder = if sig.all {
                builder.all_of(sig.markers)
            } else {
                // Every hit is checked, so a marker fires only where its check holds.
                let builder = builder.any_of(sig.markers).verify_cap(None);
                if let Some(verify) = sig.verify {
                    builder.verify(verify)
                } else {
                    builder
                }
            };
            built.push(builder.build().map_err(failed)?);
        }
        // Each CEF or LEEF opener, for the vendor and product read after it.
        if !cef.is_empty() {
            built.push(
                strmatch::Signature::builder()
                    .any_of(HEADERS.map(|(opener, _)| opener))
                    .every_hit(true)
                    .build()
                    .map_err(failed)?,
            );
        }
        let set = SignatureSet::new(&built).map_err(failed)?;
        let reach = slots
            .iter()
            .flat_map(|sig| sig.markers.iter())
            .map(|marker| marker.len())
            .max()
            .unwrap_or_default();
        Ok(Self {
            set,
            slots,
            ranks,
            cef,
            reach,
        })
    }

    /// The source `h` came from, as a position in [`detectable`], or `None`
    /// when no marker fires.
    ///
    /// The highest priority wins, and the earlier table entry wins a tie.
    #[must_use]
    pub fn detect(&self, h: &Haystacks<'_>) -> Option<usize> {
        let mut best: Option<(u8, usize)> = None;
        let mut offer = |priority: u8, index: usize| {
            if best.is_none_or(|(p, i)| priority > p || (priority == p && index < i)) {
                best = Some((priority, index));
            }
        };
        let spans = [h.body, h.head];
        SCRATCH.with_borrow_mut(|scratch| {
            let scratch = scratch.get_or_insert_with(|| self.set.scratch());
            self.set.for_each_match_spans(&spans, scratch, |m| {
                if let Some(sig) = self.slots.get(m.index) {
                    offer(sig.priority, m.index);
                } else {
                    let span = spans[m.span];
                    let len = HEADERS
                        .iter()
                        .find(|(opener, _)| span[m.at..].starts_with(opener))
                        .map_or(0, |(_, len)| *len);
                    self.header(span, m.at + len, &mut offer);
                }
            });
        });
        best.map(|(_, index)| self.ranks[index])
    }

    /// The source of a dfe-receiver syslog event.
    ///
    /// The body is `_raw` when the receiver kept the line and `message`
    /// otherwise, and the header fields are searched as well. `scratch` holds
    /// the rendered header and is reused across events.
    #[must_use]
    pub fn detect_event(&self, event: &Event, scratch: &mut String) -> Option<usize> {
        let bytes = |path| event.get_str(path).unwrap_or_default();
        scratch.clear();
        for field in ["hostname", "appname", "msgid"] {
            scratch.push(' ');
            scratch.push_str(bytes(field));
        }
        scratch.push(' ');
        if let Some(data) = event.get("structured_data") {
            render_structured(data, scratch);
        }
        let body = if let Some(raw) = event.get_str("_raw").filter(|raw| !raw.is_empty()) {
            raw
        } else {
            // OpenTelemetry's line is in `body` until the envelope is unwrapped.
            let message = match bytes("message") {
                "" if event.has("_signal") => bytes("body"),
                message => message,
            };
            // The receiver drops the `: ` after a tag, and reads a tag with no host before it as
            // the host.
            if let Some(tag) = event
                .get_str("appname")
                .or_else(|| event.get_str("hostname"))
            {
                scratch.push(' ');
                scratch.push_str(tag);
                if let Some(pid) = event.get_str("procid") {
                    scratch.push('[');
                    scratch.push_str(pid);
                    scratch.push(']');
                }
                scratch.push_str(": ");
                scratch.push_str(&message[..message.floor_char_boundary(self.reach)]);
            }
            message
        };
        self.detect(&Haystacks {
            body: body.as_bytes(),
            head: scratch.as_bytes(),
        })
    }

    /// Offer the CEF entry whose vendor and product follow a `CEF:` or `LEEF:` opener.
    fn header(&self, hay: &[u8], from: usize, offer: &mut impl FnMut(u8, usize)) {
        let Some(rest) = hay.get(from..) else { return };
        // Looked at first, so an opener with no version costs no scan of the line.
        let version = rest
            .iter()
            .take_while(|b| b.is_ascii_digit() || **b == b'.')
            .count();
        if version == 0 || rest.get(version) != Some(&b'|') {
            return;
        }
        let mut fields = rest.splitn(4, |&b| b == b'|');
        let (Some(_), Some(vendor), Some(product), Some(_)) =
            (fields.next(), fields.next(), fields.next(), fields.next())
        else {
            return;
        };
        for (i, c) in self.cef.iter().enumerate() {
            if vendor.eq_ignore_ascii_case(c.vendor.as_bytes())
                && product.eq_ignore_ascii_case(c.product.as_bytes())
            {
                offer(c.priority, self.slots.len() + i);
            }
        }
    }
}

/// Render RFC 5424 structured data as `[id key="value"]` text.
///
/// The receiver delivers it as an array of `{id, params}` objects.
pub(crate) fn render_structured(data: &Value, out: &mut String) {
    let Some(elements) = data.as_array() else {
        return;
    };
    for element in elements {
        out.push('[');
        out.push_str(
            element
                .get("id")
                .and_then(Value::as_str)
                .unwrap_or_default(),
        );
        if let Some(params) = element.get("params").and_then(Value::as_object) {
            for (key, value) in params {
                out.push(' ');
                out.push_str(key);
                out.push_str("=\"");
                out.push_str(value.as_str().unwrap_or_default());
                out.push('"');
            }
        }
        out.push(']');
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::registry;

    fn detector(candidates: &[&str]) -> Detector {
        let owned: Vec<String> = candidates.iter().map(|c| (*c).to_owned()).collect();
        Detector::new(&owned).expect("candidates are detectable")
    }

    fn body(line: &str) -> Haystacks<'_> {
        Haystacks {
            body: line.as_bytes(),
            ..Haystacks::default()
        }
    }

    const ASA: &str = "filebeat.cisco_asa.default";
    const FTD: &str = "filebeat.cisco_ftd.default";

    /// Each row is a candidates list, a line and the source it must name, with
    /// `None` for a line nothing in the filtered table claims.
    #[test]
    fn names_the_source_and_honours_candidates() {
        const IOS: &str = "filebeat.cisco_ios.default";
        const ADC: &str = "filebeat.citrix_adc_log.default";
        const WAF: &str = "filebeat.citrix_waf_log.default";
        let asa_line = "%ASA-6-302013: Built inbound TCP connection 1 for outside:1.2.3.4/80";
        let cef = |vendor: &str, product: &str| {
            format!("CEF:0|{vendor}|{product}|1.0|100|x|5|src=1.2.3.4")
        };
        let rows: Vec<(&str, Vec<&str>, String, Option<&str>)> = vec![
            ("asa", vec![], asa_line.into(), Some(ASA)),
            ("asa out, ftd alone", vec![FTD], asa_line.into(), None),
            (
                "asa out, ios catches it",
                vec![FTD, IOS],
                asa_line.into(),
                Some(IOS),
            ),
            (
                "ftd owns its marker",
                vec![],
                "%FTD-6-430003: x".into(),
                Some(FTD),
            ),
            (
                "ftd beats asa on a shared id",
                vec![],
                "%ASA-6-430003: x".into(),
                Some(FTD),
            ),
            (
                "ios catch-all",
                vec![],
                "Jan 1 00:00:00 r: %SYS-5-CONFIG_I: Configured".into(),
                Some(IOS),
            ),
            ("ios needs a severity", vec![], "100% sure".into(), None),
            (
                "a CEF header after openers with no version",
                vec![],
                format!(
                    "CEF: CEF:x|a|b| {}",
                    cef("Trend Micro", "Deep Security Manager")
                ),
                Some("filebeat.trendmicro_deep_security.default"),
            ),
            (
                "cef vendor and product",
                vec![],
                cef("Infoblox", "NIOS"),
                Some("filebeat.infoblox_nios_log.default"),
            ),
            (
                "cef case",
                vec![],
                cef("INFOBLOX", "nios"),
                Some("filebeat.infoblox_nios_log.default"),
            ),
            (
                "cef unknown pair",
                vec![],
                cef("Acme", "Widget"),
                Some("filebeat.cef_log.default"),
            ),
            (
                "cef citrix goes to adc",
                vec![],
                cef("Citrix", "NetScaler"),
                Some(ADC),
            ),
            (
                "cef citrix goes to waf without adc",
                vec![WAF],
                cef("Citrix", "NetScaler"),
                Some(WAF),
            ),
            (
                "a key set needs every key",
                vec![],
                "IN=eth0 OUT= SRC=1.2.3.4".into(),
                Some("filebeat.iptables_log.default"),
            ),
            (
                "a key set missing one",
                vec![],
                "IN=eth0 SRC=1.2.3.4".into(),
                None,
            ),
            ("empty", vec![], String::new(), None),
        ];
        for (name, candidates, line, want) in rows {
            let got = detector(&candidates)
                .detect(&body(&line))
                .map(|i| detectable()[i]);
            assert_eq!(got, want, "{name}");
        }
    }

    #[test]
    fn an_unknown_candidate_is_refused() {
        let err = Detector::new(&["filebeat.nope.default".to_owned()]).err();
        assert!(
            matches!(err, Some(DetectError::UnknownCandidate(name)) if name == "filebeat.nope.default")
        );
    }

    #[test]
    fn a_marker_is_found_in_any_haystack() {
        let d = detector(&[]);
        let h = Haystacks {
            body: b"x",
            head: b" web01 PulseSecure: - ",
        };
        assert_eq!(
            d.detect(&h).map(|i| detectable()[i]),
            Some("filebeat.pulse_connect_secure_log.default")
        );
    }

    #[test]
    fn every_detectable_source_is_registered_and_labelled() {
        for source in detectable() {
            assert!(
                registry::lookup(source).is_some(),
                "{source} is not a registered transform"
            );
            assert!(label(source).is_some(), "{source} has no catalogue label");
        }
    }

    /// A key-set entry holds no more literals than a grippo signature takes.
    #[test]
    fn every_key_set_fits_a_signature() {
        assert!(
            SIGNATURES
                .iter()
                .all(|s| !s.all || s.markers.len() <= strmatch::MAX_ALL_OF)
        );
        assert!(Detector::new(&[]).is_ok());
    }

    /// A marker whose check refuses its first hits still fires on a later one
    /// it accepts, however many come before it.
    #[test]
    fn a_checked_marker_reads_every_hit() {
        let d = detector(&[]);
        let refused = "100% sure ".repeat(12);
        let line = format!("{refused}Jan 1 00:00:00 r: %SYS-5-CONFIG_I: Configured");
        assert_eq!(
            d.detect(&body(&line)).map(|i| detectable()[i]),
            Some("filebeat.cisco_ios.default")
        );
    }
}
