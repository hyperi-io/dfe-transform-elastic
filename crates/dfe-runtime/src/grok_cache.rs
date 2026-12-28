// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! Grok and regex patterns, compiled once per process instead of per event.
//!
//! A grok pattern runs on grippo's grok parser in the Oniguruma dialect, which
//! is how Elasticsearch's joni reads it: `^` and `$` anchor to lines, `(?m)`
//! lets `.` cross a newline, `\<` is the bracket itself and a `$` holds before
//! a final line terminator. grippo's stock library holds the pattern names, and
//! `ALIASES` holds a name whose capture the pipeline reads as a number.
//!
//! The pattern set is FIXED at compile time -- every caller passes a string
//! literal -- so the map fills during the first batch and is read-only after
//! that. Entries are leaked deliberately: they live for the life of the
//! process anyway, and `&'static` lets callers hold the compiled form without
//! a guard or a refcount on the hot path.
//!
//! A pattern that will not compile is logged once and matches nothing, rather
//! than panicking. A malformed pattern is a defect in one processor; taking the
//! pod down over it stalls a partition.

use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::sync::{LazyLock, RwLock};

use regex_automata::nfa::thompson::NFA;
use regex_automata::util::syntax::Config as Syntax;
use scalo::grippo::Hint;
use scalo::grippo::grok::{Dialect, Grok, GrokBuildError, Library};
use scalo::grippo::parse::{FieldSink, FieldValue, Fields, SinkMark};

// The regex dispatch moved to `dfe-core` so the Painless matchers could reach a
// cached regex without depending on grok compilation. Re-exported at the
// original path.
pub use dfe_core::regex_cache::{Engine, Pattern, regex};

/// The compiled form of a grok pattern literal, looked up once per CALL SITE.
///
/// [`grok`]'s shared `RwLock` costs 29 ns a lookup on one thread and 1,522 ns
/// on eight, because every worker bounces the same reader-count atomic. A
/// per-site `OnceLock` in front of it holds at ~1 ns under the same load.
///
/// The map stays underneath, so sites sharing a pattern share one instance.
#[macro_export]
macro_rules! cached_grok {
    ($pattern:literal $(,)?) => {{
        static SITE: ::std::sync::OnceLock<&'static $crate::grok_cache::CompiledGrok> =
            ::std::sync::OnceLock::new();
        *SITE.get_or_init(|| $crate::grok_cache::grok($pattern))
    }};
}

/// As [`cached_grok`], plus capture names the pattern carries as raw groups.
///
/// A pipeline may define its own grok name and capture it into a dotted path.
/// The generator inlines the definition as a plain `(?P<a_b>...)` group, and
/// the pairs here map that group back to `a.b`.
#[macro_export]
macro_rules! cached_grok_mapped {
    ($pattern:literal, [$(($capture:literal, $path:literal)),* $(,)?] $(,)?) => {{
        static SITE: ::std::sync::OnceLock<&'static $crate::grok_cache::CompiledGrok> =
            ::std::sync::OnceLock::new();
        *SITE.get_or_init(|| $crate::grok_cache::grok_mapped($pattern, &[$(($capture, $path)),*]))
    }};
}

/// Pattern names whose capture the pipeline reads as a number and grippo's
/// stock library writes as text. Copying an Elasticsearch bug for byte parity
/// never earns a row (docs/compat-policy.md, "Correct beats bug-compatible").
const ALIAS_TABLE: &[(&str, &str)] = &[
    // `log.syslog.priority` is a number, and sophos_xg sends `<01>`.
    ("SYSLOG5424PRI", r"<(?<syslog5424_pri:int>\d{1,5})>"),
];

/// [`ALIAS_TABLE`] as a grok library.
static ALIASES: LazyLock<Library> = LazyLock::new(|| {
    let mut aliases = Library::empty();
    for (name, definition) in ALIAS_TABLE {
        aliases.add(*name, *definition);
    }
    aliases
});

/// What a name neither the library nor [`ALIASES`] defines expands to, so the
/// pattern still compiles. `unknown_grok_patterns` makes each one visible.
const UNKNOWN: &str = ".+?";

/// Whether grippo's stock library or this module's aliases define `name`.
#[must_use]
pub fn is_known_grok_pattern(name: &str) -> bool {
    static STOCK: LazyLock<Library> = LazyLock::new(Library::default);
    STOCK.get(name).is_some() || ALIASES.get(name).is_some()
}

/// How Elastic types a capture, where a type suffix names one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CaptureType {
    Number,
    Boolean,
}

/// A raw group's destination, read as Elastic reads its name:
/// `[pattern:]field[:type]`.
#[derive(Debug, Clone)]
struct Destination {
    path: String,
    kind: Option<CaptureType>,
}

impl Destination {
    fn read(name: &str) -> Self {
        let parts: Vec<&str> = name.split(':').collect();
        let (path, kind) = match parts.as_slice() {
            [_, field, ty] => (*field, capture_type_of(ty)),
            [field, ty] => match capture_type_of(ty) {
                Some(kind) => (*field, Some(kind)),
                None => (name, None),
            },
            _ => (name, None),
        };
        Self {
            path: path.to_owned(),
            kind,
        }
    }
}

/// The [`CaptureType`] a grok type suffix names.
fn capture_type_of(ty: &str) -> Option<CaptureType> {
    match ty {
        "int" | "long" | "float" | "double" => Some(CaptureType::Number),
        "boolean" => Some(CaptureType::Boolean),
        _ => None,
    }
}

/// A grok pattern in its compiled form.
pub struct CompiledGrok {
    /// The pattern as the call site wrote it.
    pattern: Box<str>,
    /// Raw group names the generator wrote, by the destination they stand for.
    renames: HashMap<String, Destination>,
    /// `None` for a pattern that didn't build, which matches nothing.
    grok: Option<Grok>,
}

impl CompiledGrok {
    /// `pattern` compiled, to match nothing where it weighs more than `limit`.
    fn new(pattern: &str, extra: &[(&str, &str)], limit: usize) -> Self {
        Self {
            pattern: pattern.into(),
            renames: extra
                .iter()
                // grippo reports `INT:a:int` as `a`.
                .map(|(capture, path)| (Destination::read(capture).path, Destination::read(path)))
                .collect(),
            grok: build(&[pattern]).filter(|grok| within_limit(pattern, grok, limit)),
        }
    }
}

static GROK: RwLock<Option<HashMap<String, &'static CompiledGrok>>> = RwLock::new(None);

/// The compiled form of a grok `pattern`, built once per distinct pattern.
#[must_use]
pub fn grok(pattern: &str) -> &'static CompiledGrok {
    grok_mapped(pattern, &[])
}

/// As [`grok`], with `extra` raw group names mapped to dotted paths. See
/// [`cached_grok_mapped`].
#[must_use]
pub fn grok_mapped(pattern: &str, extra: &[(&str, &str)]) -> &'static CompiledGrok {
    // Keyed by the pattern AND its mapping. Two sources can write the same
    // pattern text and want different destinations -- `%{SYSLOG5424PRI}` goes
    // to `syslog5424_pri` or to `log.syslog.priority` depending on the
    // processor's `ecs_compatibility`.
    let key = cache_key(pattern, extra);
    if let Some(hit) = GROK
        .read()
        .ok()
        .and_then(|g| g.as_ref().and_then(|map| map.get(&key)).copied())
    {
        return hit;
    }

    let compiled: &'static CompiledGrok =
        Box::leak(Box::new(CompiledGrok::new(pattern, extra, MAX_WEIGHT)));

    if let Ok(mut guard) = GROK.write() {
        // Another thread may have inserted the same pattern first. Keep the
        // winner so every caller shares one instance; the loser is leaked once.
        return guard
            .get_or_insert_with(HashMap::new)
            .entry(key)
            .or_insert(compiled);
    }
    compiled
}

/// The most a pattern's compiled form may weigh, in bytes.
pub const MAX_WEIGHT: usize = 32 << 20;

/// What a pattern weighs against [`MAX_WEIGHT`], read off the regex grippo
/// expands it to. `None` where the linear engine doesn't take it.
fn weight(grok: &Grok) -> Option<usize> {
    let explained = grok.explain();
    let regex = explained.split_once('\n')?.1;
    let regex = regex.strip_prefix("   ")?.trim_end_matches('\n');
    let nfa = NFA::compiler()
        .configure(NFA::config().utf8(false))
        .syntax(Syntax::new().utf8(false))
        .build(regex)
        .ok()?;
    Some(nfa.states().len() * nfa.group_info().slot_len() * 16)
}

/// Whether `pattern` weighs `limit` at most, logging one that doesn't.
fn within_limit(pattern: &str, grok: &Grok, limit: usize) -> bool {
    let over = weight(grok).is_some_and(|weight| weight > limit);
    if over {
        tracing::error!(
            pattern,
            "grok pattern is over the limit; it will match nothing"
        );
    }
    !over
}

/// The weight of `pattern`'s compiled form, for the test that holds every
/// source's patterns to their limit.
#[must_use]
pub fn pattern_weight(pattern: &str) -> Option<usize> {
    weight(&try_build(&[pattern]).ok()?)
}

/// The pattern and its mapping, as one cache key. A NUL separates the parts
/// because no grok pattern or field path holds one.
fn cache_key(pattern: &str, extra: &[(&str, &str)]) -> String {
    let mut key = String::with_capacity(pattern.len() + extra.len() * 32);
    key.push_str(pattern);
    for (capture, path) in extra {
        key.push('\0');
        key.push_str(capture);
        key.push('\0');
        key.push_str(path);
    }
    key
}

/// One grippo grok parser over `patterns`, read as joni reads them. Each may
/// fall back to the backtracking engine for lookaround or a backreference.
fn try_build(patterns: &[&str]) -> Result<Grok, GrokBuildError> {
    let mut builder = Grok::builder("grok")
        .dialect(Dialect::Oniguruma)
        .aliases(ALIASES.clone())
        .unknown(UNKNOWN);
    for pattern in patterns {
        builder = builder.backtracking_pattern(*pattern);
    }
    builder.build()
}

/// [`try_build`], logging a pattern that doesn't compile.
fn build(patterns: &[&str]) -> Option<Grok> {
    try_build(patterns)
        .inspect_err(|error| {
            tracing::error!(
                patterns = ?patterns,
                error = %error,
                "grok does not compile; this processor will match nothing"
            );
        })
        .ok()
}

/// Why `pattern` doesn't compile, or `None` when it does.
#[must_use]
pub fn compile_error(pattern: &str) -> Option<String> {
    try_build(&[pattern]).err().map(|error| error.to_string())
}

impl CompiledGrok {
    /// Extract this pattern's captures from `input` into `event`, and say
    /// whether the pattern matched.
    ///
    /// # Errors
    ///
    /// Propagates a failure to set a field on the event.
    pub fn extract_into(
        &self,
        input: impl AsRef<str>,
        event: &mut crate::Event,
    ) -> crate::Result<bool> {
        let Some(grok) = &self.grok else {
            return Ok(false);
        };
        let mut fields = Fields::new();
        // A search past the backtracking budget is no match too.
        let Ok(Some(_)) = grok.parse_indexed(input.as_ref().as_bytes(), &mut fields) else {
            return Ok(false);
        };
        write_fields(&fields, &self.renames, event)?;
        Ok(true)
    }
}

/// Write each capture to the field it names, typed as Elastic types it.
///
/// A destination captured more than once collects a list, as Elasticsearch's
/// grok gathers a name joni took twice: `eset_protect`'s `Detection type: ...
/// Detection name: ...` writes both. A name only one alternation branch
/// reached stays a scalar.
///
/// `set_resolved`, not `set`: a vendor payload that already spells the target
/// as one dotted key keeps it.
fn write_fields(
    fields: &Fields<'_>,
    renames: &HashMap<String, Destination>,
    event: &mut crate::Event,
) -> crate::Result<()> {
    let captured: Vec<(&str, FieldValue<'_>)> = fields.iter().collect();
    let resolved: Vec<(&str, Option<CaptureType>)> = captured
        .iter()
        .map(|(name, _)| {
            renames
                .get(*name)
                .map_or((*name, None), |d| (d.path.as_str(), d.kind))
        })
        .collect();
    for (i, ((path, kind), (_, value))) in resolved.iter().zip(&captured).enumerate() {
        if resolved[..i].iter().any(|(earlier, _)| earlier == path) {
            continue;
        }
        let later: Vec<serde_json::Value> = resolved[i + 1..]
            .iter()
            .zip(&captured[i + 1..])
            .filter(|((other, _), _)| other == path)
            .map(|((_, other_kind), (_, other_value))| typed(other_value, *other_kind))
            .collect();
        let first = typed(value, *kind);
        if later.is_empty() {
            event.set_resolved(path, first)?;
        } else {
            let mut values = Vec::with_capacity(later.len() + 1);
            values.push(first);
            values.extend(later);
            event.set_resolved(path, serde_json::Value::Array(values))?;
        }
    }
    Ok(())
}

/// One capture as the value its type suffix makes of it. A raw group's own
/// suffix wins over the hint grippo read from the pattern.
fn typed(value: &FieldValue<'_>, kind: Option<CaptureType>) -> serde_json::Value {
    let text = String::from_utf8_lossy(&value.bytes);
    let kind = kind.or(match value.hint {
        Hint::Int | Hint::Float => Some(CaptureType::Number),
        Hint::Bool => Some(CaptureType::Boolean),
        _ => None,
    });
    match kind {
        // A `:float` capture is numeric too, and an i64 parse alone left every
        // fractional value a string.
        Some(CaptureType::Number) => text.parse::<i64>().map_or_else(
            |_| {
                text.parse::<f64>().map_or_else(
                    |_| serde_json::Value::from(text.as_ref()),
                    serde_json::Value::from,
                )
            },
            serde_json::Value::from,
        ),
        // Grok does not invent a value it cannot read: only "true" or "false"
        // becomes a boolean.
        Some(CaptureType::Boolean) => match text.as_ref() {
            "true" => serde_json::Value::Bool(true),
            "false" => serde_json::Value::Bool(false),
            other => serde_json::Value::from(other),
        },
        None => serde_json::Value::from(text.into_owned()),
    }
}

/// One parser for each pattern of a list that compiles, and each one's place in
/// the list as written. They are searched one at a time.
struct List {
    groks: Box<[Grok]>,
    places: Box<[usize]>,
}

impl List {
    /// The pattern that wins `input`, by its place in the list as written, with
    /// its captures in `fields`.
    fn parse<'a>(&self, input: &'a str, fields: &mut Fields<'a>) -> Option<usize> {
        let (at, won) = earliest(&self.groks, input.as_bytes())?;
        *fields = won;
        self.places.get(at).copied()
    }
}

/// The parser whose match starts first, the earlier one on a tie, and its
/// captures. None wins a line that takes one past its budget, because that one
/// might have.
fn earliest<'a>(groks: &[Grok], line: &'a [u8]) -> Option<(usize, Fields<'a>)> {
    let mut best: Option<(usize, Located<'a>)> = None;
    for (at, grok) in groks.iter().enumerate() {
        let mut found = Located {
            line,
            start: line.len(),
            fields: Fields::new(),
        };
        if grok.parse_indexed(line, &mut found).ok()?.is_none() {
            continue;
        }
        let first = found.start == 0;
        if best.as_ref().is_none_or(|(_, b)| found.start < b.start) {
            best = Some((at, found));
        }
        if first {
            break;
        }
    }
    best.map(|(at, found)| (at, found.fields))
}

/// The name [`whole`] captures a match under.
const WHOLE: &str = "_whole_match";

/// `pattern` with its whole match captured too, which says where it starts.
fn whole(pattern: &str) -> String {
    format!("(?<{WHOLE}>{pattern})")
}

/// A match's captures, and where in `line` it starts.
struct Located<'a> {
    line: &'a [u8],
    start: usize,
    fields: Fields<'a>,
}

impl<'a> FieldSink<'a> for Located<'a> {
    fn field(&mut self, name: &str, value: FieldValue<'a>) {
        if name != WHOLE {
            self.fields.field(name, value);
        } else if let Cow::Borrowed(whole) = value.bytes {
            // A capture is a slice of the line.
            self.start = whole.as_ptr().addr() - self.line.as_ptr().addr();
        }
    }

    fn push_prefix(&mut self, prefix: &str) {
        self.fields.push_prefix(prefix);
    }

    fn pop_prefix(&mut self) {
        self.fields.pop_prefix();
    }

    fn mark(&self) -> SinkMark {
        self.fields.mark()
    }

    fn rollback(&mut self, mark: SinkMark) {
        self.fields.rollback(mark);
    }
}

/// One [`List`] per distinct list of patterns, shared by every thread.
static LISTS: RwLock<Option<HashMap<Box<[usize]>, &'static List>>> = RwLock::new(None);

/// The lists one hash of pattern addresses holds: each list's addresses, and
/// its parser when one built.
type Bucket = Vec<(Box<[usize]>, Option<&'static List>)>;

thread_local! {
    /// This thread's lists, by a hash of their patterns' addresses, so a hit
    /// takes no shared lock.
    static LOCAL_LISTS: RefCell<HashMap<u64, Bucket>> = RefCell::new(HashMap::new());
}

/// Where a compiled pattern lives, which names it for the life of the process.
fn address(pattern: &CompiledGrok) -> usize {
    std::ptr::from_ref(pattern).addr()
}

/// A list's parser over the patterns in it that compile, so one broken
/// pattern matches nothing and leaves the rest of its list working.
fn build_list(patterns: &[&'static CompiledGrok]) -> Option<List> {
    let (places, groks): (Vec<usize>, Vec<Grok>) = patterns
        .iter()
        .enumerate()
        .filter(|(_, pattern)| pattern.grok.is_some())
        .filter_map(|(at, pattern)| Some((at, build(&[&whole(&pattern.pattern)])?)))
        .unzip();
    (!groks.is_empty()).then(|| List {
        groks: groks.into(),
        places: places.into(),
    })
}

/// The parsers for `patterns` as one list, built once.
fn list(patterns: &[&'static CompiledGrok]) -> Option<&'static List> {
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    for pattern in patterns {
        address(pattern).hash(&mut hasher);
    }
    let hash = hasher.finish();
    let same = |key: &[usize]| {
        key.len() == patterns.len() && key.iter().zip(patterns).all(|(a, p)| *a == address(p))
    };
    if let Some(hit) = LOCAL_LISTS.with_borrow(|local| {
        local
            .get(&hash)
            .and_then(|bucket| bucket.iter().find(|(key, _)| same(key)).map(|(_, g)| *g))
    }) {
        return hit;
    }
    let key: Box<[usize]> = patterns.iter().map(|p| address(p)).collect();
    let shared = LISTS
        .read()
        .ok()
        .and_then(|g| g.as_ref().and_then(|map| map.get(&key)).copied());
    let built = shared.or_else(|| {
        let built: &'static List = Box::leak(Box::new(build_list(patterns)?));
        Some(match LISTS.write() {
            Ok(mut guard) => *guard
                .get_or_insert_with(HashMap::new)
                .entry(key.clone())
                .or_insert(built),
            Err(_) => built,
        })
    });
    LOCAL_LISTS.with_borrow_mut(|local| local.entry(hash).or_default().push((key, built)));
    built
}

/// The pattern Elastic's grok would have used, by place in the list, with its
/// captures in `fields`.
///
/// A grok processor's several patterns are ONE regex there, searched
/// unanchored, so the winner is the pattern whose match starts EARLIEST and
/// only a tie is broken by list order: an ALB access log's classic-ELB prefix
/// matches from column 5, while the ALB pattern matches from column 0.
fn first_match<'a>(
    patterns: &[&'static CompiledGrok],
    input: &'a str,
    fields: &mut Fields<'a>,
) -> Option<usize> {
    match patterns {
        [] => None,
        [only] => only
            .grok
            .as_ref()?
            .parse_indexed(input.as_bytes(), fields)
            .ok()
            .flatten(),
        _ => list(patterns)?.parse(input, fields),
    }
}

/// Extract the captures of whichever of `patterns` Elastic would have used,
/// and say whether any matched.
///
/// # Errors
///
/// Propagates a failure to set a field on the event.
pub fn extract_first_match(
    patterns: &[&'static CompiledGrok],
    input: &str,
    event: &mut crate::Event,
) -> crate::Result<bool> {
    let mut fields = Fields::new();
    let Some(index) = first_match(patterns, input, &mut fields) else {
        return Ok(false);
    };
    write_fields(&fields, &patterns[index].renames, event)?;
    Ok(true)
}

/// [`extract_first_match`], recording WHICH pattern won.
///
/// Elastic's `trace_match: true` puts the winning index in
/// `_ingest._grok_match_index`, and a pipeline that asks for it BRANCHES on it:
/// `cisco_secure_email_gateway`'s AMP stream splits the same field with two
/// different `kv` field separators depending on which pattern matched. The
/// index is ingest metadata, and the generated transform clears it before
/// returning.
///
/// # Errors
///
/// Propagates a failure to set a field on the event.
pub fn extract_first_match_traced(
    patterns: &[&'static CompiledGrok],
    input: &str,
    event: &mut crate::Event,
) -> crate::Result<bool> {
    let mut fields = Fields::new();
    let Some(index) = first_match(patterns, input, &mut fields) else {
        return Ok(false);
    };
    event.set("_ingest._grok_match_index", index)?;
    write_fields(&fields, &patterns[index].renames, event)?;
    Ok(true)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    fn extract(compiled: &CompiledGrok, input: &str) -> (bool, crate::Event) {
        let mut event = crate::Event::new(serde_json::json!({}));
        let matched = compiled
            .extract_into(input, &mut event)
            .expect("extraction");
        (matched, event)
    }

    /// Verbatim from `pipelines/checkpoint/firewall/default.yml`: the offset
    /// normaliser writes group 1 and a literal zero. A `gsub` pattern is a
    /// plain regex, not a grok, so its groups keep their numbers.
    #[test]
    fn a_group_reference_stops_where_the_groups_do() {
        let compiled = regex("([+-])([0-9]):?([0-9]{2})");
        assert_eq!(compiled.replace_all("-5:00", "$10$2:$3"), "-05:00");
        assert_eq!(compiled.replace_all("+5:30", "$10$2:$3"), "+05:30");
        let pair = regex("([+-][0-9]{2})([0-9]{2})");
        assert_eq!(pair.replace_all("-0500", "$1:$2"), "-05:00");
    }

    /// Verbatim from `pipelines/checkpoint/firewall/default.yml`: the RFC5424
    /// timestamp carries its offset behind an extra `-`.
    #[test]
    fn a_doubled_dash_leaves_the_offset_in_its_own_field() {
        let (matched, event) = extract(
            grok(
                "%{SYSLOG5424PRI}%{NONNEGINT:syslog5424_ver} +(?:(?:(?P<syslog5424_ts>\
                 (?:%{YEAR}-%{MONTHNUM}-%{MONTHDAY}[T ]%{HOUR}:?%{MINUTE}(?::?%{SECOND})?))\
                 (?:-?%{ISO8601_TIMEZONE:_temp_.tz})?)|-) +(?:%{SYSLOG5424PRINTASCII:syslog5424_host}|-)",
            ),
            "<85>1 2023-01-13T10:10:16--5:00 172.16.2.9",
        );
        assert!(matched);
        assert_eq!(event.get_str("syslog5424_ts"), Some("2023-01-13T10:10:16"));
        assert_eq!(event.get_str("_temp_.tz"), Some("-5:00"));
    }

    /// joni's `$` matches before a final line terminator. One `cisco_nexus`
    /// event arrives with its newline attached.
    #[test]
    fn an_anchored_pattern_tolerates_a_trailing_newline() {
        let compiled = grok("^<%{NUMBER:pri:long}>%{GREEDYDATA:body}$");
        for input in [
            "<186>switchname: a duplicate host",
            "<186>switchname: a duplicate host\n",
            "<186>switchname: a duplicate host\r\n",
        ] {
            let (matched, event) = extract(compiled, input);
            assert!(matched, "{input:?}");
            assert_eq!(event.get_i64("pri"), Some(186), "{input:?}");
        }
    }

    /// `%{NONNEGINT}` can't enter a digit run part-way: pfsense reads its vlan
    /// with `%{DATA}.%{NONNEGINT:...}`, and the lazy `%{DATA}` would otherwise
    /// stop at the `1` of `igb1`.
    #[test]
    fn nonnegint_takes_a_whole_digit_run_or_none() {
        let compiled = grok("%{DATA}.%{NONNEGINT:observer.ingress.vlan.id}");
        for (interface, vlan) in [
            ("igb1.12", Some("12")),
            ("vtnet0.27", Some("27")),
            ("em0", None),
            ("lan", None),
        ] {
            let (_, event) = extract(compiled, interface);
            assert_eq!(
                event.get_str("observer.ingress.vlan.id"),
                vlan,
                "{interface}"
            );
        }
    }

    /// A capture that did not participate writes nothing. Three of pfsense's
    /// filterlog fields are optional and usually empty.
    #[test]
    fn an_optional_capture_that_did_not_participate_writes_nothing() {
        let compiled = grok(
            "%{BASE16NUM:pfsense.ip.tos},%{WORD:pfsense.ip.ecn}?,\
             %{NONNEGINT:pfsense.ip.ttl:long}",
        );
        let (matched, event) = extract(compiled, "0x0,,63");
        assert!(matched);
        assert_eq!(event.get_str("pfsense.ip.tos"), Some("0x0"));
        assert_eq!(event.get_i64("pfsense.ip.ttl"), Some(63));
        assert!(!event.has("pfsense.ip.ecn"));

        let (matched, event) = extract(compiled, "0x0,ce,63");
        assert!(matched);
        assert_eq!(event.get_str("pfsense.ip.ecn"), Some("ce"));
    }

    /// A capture that CAN match empty keeps its empty string, which is what
    /// Elasticsearch writes for one.
    #[test]
    fn a_capture_that_matched_nothing_still_writes_the_empty_string() {
        let (matched, event) = extract(grok("%{BASE16NUM:tos},%{DATA:rest}$"), "0x0,");
        assert!(matched);
        assert_eq!(event.get_str("rest"), Some(""));
    }

    /// Verbatim from `pipelines/pfsense/log/firewall.yml`: Elasticsearch
    /// declines the optional capture and reads the whole run into the unnamed
    /// group, so the field is never written.
    #[test]
    fn an_optional_number_does_not_split_the_run_behind_it() {
        let (matched, event) = extract(
            grok(
                "%{NONNEGINT:pfsense.tcp.length:long},%{WORD:pfsense.tcp.flags}?,\
                 %{NONNEGINT:pfsense.tcp.seq:long}?:?%{NONNEGINT},",
            ),
            "0,S,1891286705,",
        );
        assert!(matched);
        assert_eq!(event.get_i64("pfsense.tcp.length"), Some(0));
        assert_eq!(event.get_str("pfsense.tcp.flags"), Some("S"));
        assert!(!event.has("pfsense.tcp.seq"));
    }

    /// `BASE10NUM` wants a digit AFTER the dot. `cisco_asa`'s 313005 closes
    /// with `dst 175.16.199.1/10872.` and the pattern's own `[.]?` reads it.
    #[test]
    fn a_number_does_not_take_a_trailing_dot() {
        let (matched, event) = extract(
            grok(r"dst %{IP:destination.address}(/%{NUMBER:destination.port:long})?[.]?$"),
            "dst 175.16.199.1/10872.",
        );
        assert!(matched);
        assert_eq!(event.get_i64("destination.port"), Some(10872));

        let (matched, event) = extract(grok(r"^%{NUMBER:n}$"), "81.2");
        assert!(matched);
        assert_eq!(event.get_str("n"), Some("81.2"));
    }

    /// The IPv6 zone id stops at a space, so an iis access line's
    /// `fe81::64ae:95c0:196e:8adf%3` leaves the user agent after it alone.
    #[test]
    fn an_ipv6_zone_id_stops_at_the_space() {
        let (matched, event) = extract(
            grok("%{IPORHOST:source.address} %{NOTSPACE:user_agent.original}"),
            "fe81::64ae:95c0:196e:8adf%3 Mozilla/4.0",
        );
        assert!(matched);
        assert_eq!(
            event.get_str("source.address"),
            Some("fe81::64ae:95c0:196e:8adf%3")
        );
        assert_eq!(event.get_str("user_agent.original"), Some("Mozilla/4.0"));
    }

    /// `WORD` carries word boundaries, so `.*.%{WORD}` reads the last word whole.
    #[test]
    fn a_word_is_entered_at_its_boundary() {
        let (matched, event) = extract(grok("^.*%{WORD:event.action}$"), "message.flagged");
        assert!(matched);
        assert_eq!(event.get_str("event.action"), Some("flagged"));
    }

    /// Joni takes the same capture name twice and Elasticsearch's grok gathers
    /// both values.
    #[test]
    fn a_capture_named_twice_collects_a_list() {
        let (matched, event) = extract(
            grok(
                "Detection type: %{DATA:json.threat_name} Detection name: %{DATA:json.threat_name} Computer name: %{HOSTNAME:json.hostname}",
            ),
            "Detection type: Trojan Detection name: JS/Downloader.A Computer name: host.local",
        );
        assert!(matched);
        assert_eq!(
            event.get("json.threat_name"),
            Some(&serde_json::json!(["Trojan", "JS/Downloader.A"]))
        );
        assert_eq!(event.get_str("json.hostname"), Some("host.local"));
    }

    /// `YEAR` takes two digits or four. `eset_protect`'s detection grok reads
    /// `2/20/25`.
    #[test]
    fn a_year_takes_two_digits_or_four() {
        let compiled = grok("^%{MONTHNUM:m}/%{MONTHDAY:d}/%{YEAR:y}$");
        let (matched, short) = extract(compiled, "2/20/25");
        assert!(matched);
        assert_eq!(short.get_str("y"), Some("25"));
        let (matched, long) = extract(compiled, "2/20/2025");
        assert!(matched);
        assert_eq!(long.get_str("y"), Some("2025"));
    }

    /// A name repeated across ALTERNATION branches stays a scalar: only one
    /// branch ever participates.
    #[test]
    fn a_name_repeated_across_branches_stays_a_scalar() {
        let (matched, event) = extract(
            grok("(?:in %{WORD:direction}|out %{WORD:direction})"),
            "out west",
        );
        assert!(matched);
        assert_eq!(event.get("direction"), Some(&serde_json::json!("west")));
    }

    /// A duplicate VALUE is collected too: `watchguard_firebox` reads `from N
    /// seconds to M seconds` through one capture name.
    #[test]
    fn the_same_value_captured_twice_collects_both() {
        let (matched, event) = extract(
            grok("^from %{DATA:n} %{DATA:unit} to %{DATA:m} %{DATA:unit}$"),
            "from 30 seconds to 60 seconds",
        );
        assert!(matched);
        assert_eq!(
            event.get("unit"),
            Some(&serde_json::json!(["seconds", "seconds"]))
        );
    }

    /// Ruby has no word-start escape, so rabbitmq's `\<...\>` is a pair of
    /// literal brackets round an Erlang pid.
    #[test]
    fn an_escaped_angle_bracket_is_the_bracket_itself() {
        let (matched, event) = extract(
            grok(
                "%{TIMESTAMP_ISO8601:timestamp} \\[%{WORD:level}\\] \
                 (?P<pid>(?:\\<%{INT}+\\.%{INT}+\\.%{INT}+\\>)) (?P<msg>(?:(.|\n)*))",
            ),
            "2021-05-13 09:00:00.000000+00:00 [info] <0.222.0> Server startup complete",
        );
        assert!(matched);
        assert_eq!(event.get_str("pid"), Some("<0.222.0>"));
        assert_eq!(event.get_str("msg"), Some("Server startup complete"));
    }

    /// joni anchors to lines, so a catch-all matches the first line of a
    /// multi-line value rather than failing the whole processor.
    #[test]
    fn an_anchored_pattern_matches_a_line_of_a_multiline_value() {
        let (matched, event) = extract(
            grok("^%{GREEDYDATA:first}$"),
            "Following entries\n\nttyS0\n",
        );
        assert!(matched);
        assert_eq!(event.get_str("first"), Some("Following entries"));
    }

    /// joni reads the vendor's `m` flag as Ruby does: `.` crosses a newline.
    /// oracle's first pattern needs it for an SQL statement that wraps.
    #[test]
    fn the_vendors_m_flag_is_the_dotall_one() {
        let (matched, event) = extract(
            grok(
                "LENGTH : '%{GREEDYDATA:length}'\\nACTION :\\[\\d+\\] (?m)%{GREEDYDATA:action}\
                 (DATABASE USER):\\S+ '(?P<db_user>(?:[^']+))'\\n(?m)%{GREEDYDATA:audit}",
            ),
            "LENGTH : '392'\nACTION :[151] 'select /*+ opt_param('a',\n   'false') */'\n\
             DATABASE USER:[1] '/'\nDBID:[10] '2824230686'\nSESSIONID:[1] '0'",
        );
        assert!(matched);
        assert_eq!(event.get_str("length"), Some("392"));
        assert_eq!(event.get_str("db_user"), Some("/"));
        assert_eq!(
            event.get_str("audit"),
            Some("DBID:[10] '2824230686'\nSESSIONID:[1] '0'")
        );
    }

    /// kafka's header grok takes the whole multi-line event under the vendor's
    /// `(?m)`, and the re-capture after it puts `message` back to one line.
    #[test]
    fn a_stack_trace_stays_out_of_the_message() {
        let event_text = "[2020-01-20 01:32:00,705] [ERROR] [controller-event-thread] \
             [state.change.logger] - [Controller id=1 epoch=25] Controller 1 epoch 25 failed\n\
             kafka.common.StateChangeFailedException: Failed to elect leader\n    \
             at kafka.controller.PartitionStateMachine.doElect(PartitionStateMachine.scala:390)";
        let (matched, mut event) = extract(
            grok(
                "(?m)\\[%{TIMESTAMP_ISO8601:kafka.log.timestamp}\\] \\[%{LOGLEVEL:log.level} ?\\] \
                 \\[%{NOTSPACE:kafka.log.thread}\\] \\[%{NOTSPACE:kafka.log.class}\\] \\- \
                 %{GREEDYDATA:message}",
            ),
            event_text,
        );
        assert!(matched);
        assert_eq!(
            event.get_str("kafka.log.class"),
            Some("state.change.logger")
        );
        assert!(
            event
                .get_str("message")
                .is_some_and(|m| m.contains("StateChangeFailedException"))
        );

        let held = event.get_string("message").expect("the header set message");
        assert!(
            grok("\\[(?P<component>(?:[^\\]]*))\\][,:.]? +%{JAVALOGMESSAGE:message}")
                .extract_into(&held, &mut event)
                .expect("extraction")
        );
        assert_eq!(event.get_str("component"), Some("Controller id=1 epoch=25"));
        assert_eq!(
            event.get_str("message"),
            Some("Controller 1 epoch 25 failed")
        );
    }

    /// An ALB access log begins with the load-balancer type, so the classic-ELB
    /// pattern matches from column 5 and the ALB pattern from column 0. Elastic
    /// takes the earlier start rather than the earlier pattern.
    #[test]
    fn the_earliest_match_wins_over_the_earliest_pattern() {
        let classic = grok("%{TIMESTAMP_ISO8601:ts} %{NOTSPACE:name}");
        let v2 = grok("%{WORD:kind} %{TIMESTAMP_ISO8601:ts} %{NOTSPACE:name}");
        let mut event = crate::Event::new(serde_json::json!({}));
        assert!(
            extract_first_match(
                &[classic, v2],
                "http 2018-07-02T22:23:00.186641Z app/my-loadbalancer",
                &mut event,
            )
            .expect("extraction")
        );
        assert_eq!(event.get_str("kind"), Some("http"));
    }

    /// Order still decides a tie, and a line no pattern matches says so.
    #[test]
    fn a_tie_goes_to_the_earlier_pattern() {
        let first = grok("%{WORD:first_hit}");
        let second = grok("%{NOTSPACE:second_hit}");
        let mut event = crate::Event::new(serde_json::json!({}));
        assert!(extract_first_match(&[first, second], "alpha", &mut event).expect("extraction"));
        assert_eq!(event.get_str("first_hit"), Some("alpha"));
        assert!(event.get_str("second_hit").is_none());

        let mut traced = crate::Event::new(serde_json::json!({}));
        assert!(
            extract_first_match_traced(&[second, first], "alpha", &mut traced).expect("traced")
        );
        assert_eq!(traced.get_i64("_ingest._grok_match_index"), Some(0));

        let mut empty = crate::Event::new(serde_json::json!({}));
        assert!(!extract_first_match(&[grok("^%{IP:ip}$")], "not-an-ip", &mut empty).unwrap());
    }

    /// The winner's own mapping applies, not the first pattern's.
    #[test]
    fn a_list_maps_through_the_winning_pattern() {
        let a = grok_mapped("^a (?P<x_y>\\d+)$", &[("x_y", "x.y")]);
        let b = grok_mapped("^b (?P<x_y>\\d+)$", &[("x_y", "p.q:long")]);
        let mut event = crate::Event::new(serde_json::json!({}));
        assert!(extract_first_match(&[a, b], "b 7", &mut event).expect("extraction"));
        assert_eq!(event.get_i64("p.q"), Some(7));
        assert!(!event.has("x.y"));
    }

    /// A list gives each line the pattern and the captures the joined pattern
    /// gives it.
    #[test]
    fn a_list_answers_as_the_joined_pattern_does() {
        let list = [
            grok("%{TIMESTAMP_ISO8601:ts} %{NOTSPACE:name}"),
            grok_mapped("^(?P<a_b>\\w+) \\[(?<rest>[^\\]]*)\\]$", &[("a_b", "a.b")]),
            grok("%{IPORHOST:host} (?:-|%{NUMBER:n:long})(?<! 7)( %{DATA:tail})?$"),
            grok("%{WORD:kind} %{TIMESTAMP_ISO8601:ts} %{NOTSPACE:name}"),
        ];
        let texts: Vec<&str> = list.iter().map(|pattern| &*pattern.pattern).collect();
        let joined = build(&texts).expect("the joined pattern builds");
        for line in [
            "http 2018-07-02T22:23:00Z app/one",
            "2018-07-02T22:23:00Z app/one",
            "abc [def]",
            "h.example 12 tail",
            "h.example 7",
            "http 2018-07-02T22:23:00Z caf\u{e9}",
            "2018-07-02T22:23:00Z caf\u{e9}",
            "abc [caf\u{e9}]",
            "\u{e9} h.example 12 tail",
            "\u{e9} h.example 7",
            "\u{e9}",
            "",
        ] {
            let (mut one, mut other) = (Fields::new(), Fields::new());
            let place = joined.parse_indexed(line.as_bytes(), &mut one);
            let place = place.expect("within budget");
            assert_eq!(first_match(&list, line, &mut other), place, "{line}");
            let held = |fields: &Fields<'_>| format!("{:?}", fields.iter().collect::<Vec<_>>());
            if place.is_some() {
                assert_eq!(held(&other), held(&one), "{line}");
            }
        }
    }

    #[test]
    fn a_pattern_is_held_to_its_limit_and_a_list_goes_on_without_one() {
        let pattern = "%{WORD:kind}";
        let weight = pattern_weight(pattern).expect("the linear engine takes it");
        assert!(CompiledGrok::new(pattern, &[], weight).grok.is_some());
        let refused = CompiledGrok::new(pattern, &[], weight - 1);
        assert!(refused.grok.is_none());
        let refused: &'static CompiledGrok = Box::leak(Box::new(refused));
        let mut fields = Fields::new();
        let list = [refused, grok("%{NOTSPACE:rest}")];
        assert_eq!(first_match(&list, "alpha", &mut fields), Some(1));
    }

    /// A line that takes a pattern past its budget is no later pattern's either, because the
    /// one that gave up might have won it.
    #[test]
    fn a_list_ends_at_a_pattern_past_its_budget() {
        let slow = grok(r"^(?:(?:a|a)*)*(?=b)%{NOTSPACE:kind}$");
        let line = "a".repeat(64);
        let mut fields = Fields::new();
        let list = [slow, grok("%{NOTSPACE:rest}")];
        assert_eq!(
            first_match(&list, "ab", &mut fields),
            Some(0),
            "it can match"
        );
        assert_eq!(first_match(&list, &line, &mut Fields::new()), None);
        let list = [grok("%{NOTSPACE:rest}"), slow];
        assert_eq!(first_match(&list, &line, &mut Fields::new()), Some(0));
    }

    /// `TIMESTAMP_ISO8601`'s seconds are OPTIONAL, and SECOND's fraction takes
    /// a colon as well as a dot and a comma.
    #[test]
    fn an_iso8601_timestamp_reads_optional_seconds_and_every_fraction_mark() {
        for (line, expected) in [
            ("2024-04-03T21:02:19.168Z x", "2024-04-03T21:02:19.168Z"),
            ("2024-04-03T21:02:19,168 x", "2024-04-03T21:02:19,168"),
            ("2024-04-03T21:02:19:168 x", "2024-04-03T21:02:19:168"),
            ("2024-04-03T21:02 x", "2024-04-03T21:02"),
            ("2024-04-03 21:02:19+05:30 x", "2024-04-03 21:02:19+05:30"),
        ] {
            let (matched, event) =
                extract(grok("^%{TIMESTAMP_ISO8601:ts} %{NOTSPACE:rest}$"), line);
            assert!(matched, "{line}");
            assert_eq!(event.get_str("ts"), Some(expected), "{line}");
        }
    }

    #[test]
    fn the_same_pattern_returns_the_same_instance() {
        assert!(std::ptr::eq(
            grok("%{USER:user.name}"),
            grok("%{USER:user.name}")
        ));
        assert!(!std::ptr::eq(grok("%{WORD:a.b}"), grok("%{WORD:c.d}")));
    }

    /// A dotted reference writes the nested path.
    #[test]
    fn a_dotted_capture_writes_the_nested_path() {
        let (matched, event) = extract(grok("%{USER:user.name}"), "alice");
        assert!(matched);
        assert_eq!(event.get_str("user.name"), Some("alice"));
    }

    /// Elastic's `:long` and `:boolean` are types, not part of the field name.
    /// Grok does not invent a value it cannot read.
    #[test]
    fn a_typed_capture_lands_as_its_type() {
        let (matched, event) = extract(
            grok("^%{NUMBER:network.bytes:long} %{WORD:event.action}$"),
            "2282 blocked",
        );
        assert!(matched);
        assert_eq!(event.get_i64("network.bytes"), Some(2282));
        assert_eq!(event.get_str("event.action"), Some("blocked"));

        let compiled = grok("^%{WORD:coredns.log.dnssec_ok:boolean} %{WORD:event.action}$");
        for (word, want) in [
            ("true", Some(true)),
            ("false", Some(false)),
            ("maybe", None),
        ] {
            let (matched, event) = extract(compiled, &format!("{word} blocked"));
            assert!(matched, "{word}");
            assert_eq!(event.get_bool("coredns.log.dnssec_ok"), want, "{word}");
        }
        let (_, event) = extract(compiled, "maybe blocked");
        assert_eq!(event.get_str("coredns.log.dnssec_ok"), Some("maybe"));
    }

    /// `%{SYSLOG5424PRI}` carries its own destination, `syslog5424_pri`, as a
    /// number, and the generator maps it to `log.syslog.priority` where the
    /// processor asks for ECS names.
    #[test]
    fn a_bare_pri_still_captures_its_priority() {
        let (matched, event) = extract(
            grok("%{SYSLOG5424PRI}%{GREEDYDATA:rest}$"),
            "<188>date=2020-04-23",
        );
        assert!(matched);
        assert_eq!(event.get_i64("syslog5424_pri"), Some(188));

        let (matched, ecs) = extract(
            grok_mapped(
                "%{SYSLOG5424PRI}%{GREEDYDATA:rest}$",
                &[("syslog5424_pri", "log.syslog.priority")],
            ),
            "<188>date=2020-04-23",
        );
        assert!(matched);
        assert_eq!(ecs.get_i64("log.syslog.priority"), Some(188));

        let (matched, typed) = extract(
            grok_mapped(
                "%{SYSLOG5424PRI}%{GREEDYDATA:rest}$",
                &[("syslog5424_pri", "INT:log.syslog.priority:long")],
            ),
            "<188>date=2020-04-23",
        );
        assert!(matched);
        assert_eq!(typed.get_i64("log.syslog.priority"), Some(188));
    }

    /// Verbatim from `sophos_xg`'s `test-sophos-xg.log`: a priority with a
    /// leading zero still parses, and so does one past 191, up to five digits.
    #[test]
    fn a_pri_takes_up_to_five_digits_with_any_leading_zero() {
        let compiled = grok("^%{SYSLOG5424PRI}%{GREEDYDATA:message}$");
        for (input, pri, message) in [
            (r#"<01>device="SFW""#, Some(1), Some(r#"device="SFW""#)),
            ("<999>x", Some(999), Some("x")),
            ("<12345>x", Some(12345), Some("x")),
            ("<123456>x", None, None),
            ("<>x", None, None),
        ] {
            let (matched, event) = extract(compiled, input);
            assert_eq!(matched, pri.is_some(), "{input}");
            assert_eq!(event.get_i64("syslog5424_pri"), pri, "{input}");
            assert_eq!(event.get_str("message"), message, "{input}");
        }
    }

    /// Stock names read as the pipelines mean them. `PROG` takes a `:` and
    /// `MONGO3_SEVERITY` any word character. `SYSLOG5424SD` is RFC 5424's, so a
    /// `\]` in a value doesn't end the element.
    #[test]
    fn stock_names_read_as_the_pipelines_mean_them() {
        for (pattern, input, field, want) in [
            ("^%{PROG:p}%{GREEDYDATA:r}$", "a:b c", "p", "a:b"),
            ("^%{PROG:p}%{GREEDYDATA:r}$", "::1", "p", "::1"),
            ("^%{MONGO3_SEVERITY:s} %{GREEDYDATA:r}$", "X msg", "s", "X"),
            (
                "^%{SYSLOG5424SD:sd} %{GREEDYDATA:r}$",
                r#"[a m="foo\] bar"] msg"#,
                "sd",
                r#"[a m="foo\] bar"]"#,
            ),
            (
                "^%{SYSLOG5424SD:sd} %{GREEDYDATA:r}$",
                r#"[a x="1"][b y="2"] msg"#,
                "sd",
                r#"[a x="1"][b y="2"]"#,
            ),
        ] {
            let (matched, event) = extract(grok(pattern), input);
            assert!(matched, "{pattern} / {input}");
            assert_eq!(event.get_str(field), Some(want), "{pattern} / {input}");
        }

        let (matched, _) = extract(
            grok("^%{SYSLOG5424SD:sd} %{GREEDYDATA:r}$"),
            "[not rfc text] msg",
        );
        assert!(!matched, "RFC 5424 structured data is name=\"value\" pairs");
    }

    /// Each alias earns its row: it writes a number where grippo's own pattern
    /// writes text.
    #[test]
    fn every_alias_holds_to_its_reason() {
        let stock = Library::default();
        for (name, _) in ALIAS_TABLE {
            let (matched, event) = extract(grok(&format!("^%{{{name}}}$")), "<188>");
            assert!(matched, "{name} alias rejects <188>");
            assert_eq!(event.get_i64("syslog5424_pri"), Some(188), "{name}");
            let theirs = stock.get(name).expect("grippo defines it");
            assert!(
                !theirs.contains(":int"),
                "grippo's {name} types its capture, so the alias can go"
            );
        }
    }

    /// A pattern that doesn't compile matches nothing and leaves the rest of
    /// its list working.
    #[test]
    fn a_broken_pattern_leaves_its_list_working() {
        let broken = grok("%{GREEDYDATA:x\\]");
        let word = grok("^%{WORD:w}$");
        let mut event = crate::Event::new(serde_json::json!({}));
        assert!(
            extract_first_match_traced(&[broken, word], "alpha", &mut event).expect("extraction")
        );
        assert_eq!(event.get_str("w"), Some("alpha"));
        assert_eq!(event.get_i64("_ingest._grok_match_index"), Some(1));
    }

    /// `cisco_ios` wraps its whole syslog preamble in an optional group.
    #[test]
    fn a_capture_inside_an_optional_group_is_written() {
        let (matched, event) = extract(
            grok(
                "^(?:<%{NONNEGINT:log.syslog.priority:long}>(?:%{NONNEGINT:cisco.ios.message_count})?(?:: )?)?%{WORD:event.action}$",
            ),
            "<190>3132517: blocked",
        );
        assert!(matched);
        assert_eq!(event.get_i64("log.syslog.priority"), Some(190));
        assert_eq!(event.get_str("event.action"), Some("blocked"));

        let (matched, event) = extract(
            grok("^(?:<%{NONNEGINT:log.syslog.priority:long}>)?%{WORD:event.action}$"),
            "blocked",
        );
        assert!(matched);
        assert!(!event.has("log.syslog.priority"));
    }

    /// The `cisco_ios` header pattern, exactly as the generator emits it,
    /// against lines from its own fixtures: a v4 and a v6 host.
    #[test]
    fn the_cisco_ios_header_pattern_captures_its_preamble() {
        let compiled = grok_mapped(
            r"^(?:<%{NONNEGINT:log.syslog.priority:long}>(?:%{NONNEGINT:cisco.ios.message_count})?(?:: )?)?%{SYSLOGTIMESTAMP} %{IP} (?:(?P<log_syslog_hostname>(?:[0-9a-zA-Z][.0-9a-zA-Z_-]{0,253}[0-9a-zA-Z]?)): )?(?:%{NUMBER:cisco.ios.sequence}: )?(?:(?P<cisco_ios_uptime>(?:(?:\d{1,4}:\d{2}:\d{2}|(?:(\d+)y)?(?:(\d+)w)?(?:(\d+)d)?(?:(\d+)h)?(?:(\d+)m)?(?:(\d+)s)?)))|(?:[*]?(?P<_temp__cisco_timestamp>(?:(%{CISCOTIMESTAMP})|(%{YEAR} %{MONTH} %{MONTHDAY} %{TIME})))(?: (?P<_temp__tz>(?:[a-zA-Z]{1,7}([+-]\d{1,2}|[+-]\d{2}:\d{2})?)))?)): %{GREEDYDATA:_temp_.message}$",
            &[
                ("log_syslog_hostname", "log.syslog.hostname"),
                ("cisco_ios_uptime", "cisco.ios.uptime"),
                ("_temp__cisco_timestamp", "_temp_.cisco_timestamp"),
                ("_temp__tz", "_temp_.tz"),
            ],
        );
        let (matched, event) = extract(
            compiled,
            "<190>3132517: Jul 13 08:23:43 192.168.100.2 sw01: 3132779: Jul 14 2023 08:23:43.398 UTC: %FOO-6-BAR: Test header format",
        );
        assert!(matched);
        assert_eq!(event.get_i64("log.syslog.priority"), Some(190));
        assert_eq!(event.get_str("log.syslog.hostname"), Some("sw01"));
        assert_eq!(event.get_str("cisco.ios.sequence"), Some("3132779"));

        let v6 = grok_mapped(
            r"^(?:<%{NONNEGINT:log.syslog.priority:long}>(?:%{NONNEGINT:cisco.ios.message_count})?(?:: )?)?(?:(?:%{IP}|(?P<log_syslog_hostname>(?:[0-9a-zA-Z][.0-9a-zA-Z_-]{0,253}[0-9a-zA-Z]?)))(?:: \*%{DATA}:|:?)? )?(?:%{NUMBER:cisco.ios.sequence}: )?(?:(?P<cisco_ios_uptime>(?:(?:\d{1,4}:\d{2}:\d{2}|(?:(\d+)y)?(?:(\d+)w)?(?:(\d+)d)?(?:(\d+)h)?(?:(\d+)m)?(?:(\d+)s)?)))|(?P<_temp__timestamp>(?:[*]?(?P<_temp__cisco_timestamp>(?:(%{CISCOTIMESTAMP})|(%{YEAR} %{MONTH} %{MONTHDAY} %{TIME})))(?: (?P<_temp__tz>(?:[a-zA-Z]{1,7}([+-]\d{1,2}|[+-]\d{2}:\d{2})?)))?))): %{GREEDYDATA:_temp_.message}$",
            &[
                ("log_syslog_hostname", "log.syslog.hostname"),
                ("cisco_ios_uptime", "cisco.ios.uptime"),
                ("_temp__timestamp", "_temp_.timestamp"),
                ("_temp__cisco_timestamp", "_temp_.cisco_timestamp"),
                ("_temp__tz", "_temp_.tz"),
            ],
        );
        let (matched, event) = extract(
            v6,
            "<190>3132783: 2a02:cf40::: 3132779: Jul 14 2023 08:23:43.398 UTC: %FOO-6-BAR: Test header format",
        );
        assert!(matched);
        assert_eq!(event.get_str("cisco.ios.message_count"), Some("3132783"));
        assert_eq!(event.get_str("cisco.ios.sequence"), Some("3132779"));
        assert!(!event.has("cisco.ios.uptime"));
        assert_eq!(
            event.get_str("_temp_.cisco_timestamp"),
            Some("Jul 14 2023 08:23:43.398")
        );
    }

    #[test]
    fn ip_matches_v6_as_well_as_v4() {
        for address in [
            "2a02:cf40::",
            "::1",
            "fe80::16a2:a0ff:fe09:f6a8",
            "2001:db8:0:0:1:0:0:1",
            "81.2.69.192",
        ] {
            let (matched, event) = extract(grok("^%{IP:source.ip}$"), address);
            assert!(matched, "{address}");
            assert_eq!(event.get_str("source.ip"), Some(address));
        }
    }

    /// `QUOTEDSTRING` takes any of the three quote characters, or
    /// `cisco_meraki`'s `ssid=''` fails its whole key-value grok.
    #[test]
    fn a_quoted_string_takes_any_of_the_three_quotes() {
        for (input, expected) in [
            (r#"ssid="home""#, r#""home""#),
            ("ssid='home'", "'home'"),
            ("ssid=`home`", "`home`"),
            ("ssid=''", "''"),
        ] {
            let (matched, event) = extract(grok("^ssid=%{QS:network.name}$"), input);
            assert!(matched, "{input}");
            assert_eq!(event.get_str("network.name"), Some(expected), "{input}");
        }
    }

    /// `^%{IPV4:x}$` against Elasticsearch 9.2.2's grok, from
    /// `_ingest/pipeline/_simulate`: each octet is range-checked to 255 and
    /// may carry leading zeros.
    #[test]
    fn an_address_matches_what_elasticsearch_matches() {
        let compiled = grok("^%{IPV4:x}$");
        for (input, elastic) in [
            ("999.1.1.1", None),
            ("256.0.0.1", None),
            ("01.2.3.4", Some("01.2.3.4")),
            ("001.002.003.004", Some("001.002.003.004")),
            ("0.0.0.0", Some("0.0.0.0")),
            ("255.255.255.255", Some("255.255.255.255")),
            ("1.2.3", None),
            ("1.2.3.4.5", None),
            ("1.2.3.4x", None),
            ("1..2.3", None),
            ("10.0.0.7:443", None),
            (" 1.2.3.4", None),
            ("1.2.3.4 ", None),
            ("", None),
        ] {
            let (matched, event) = extract(compiled, input);
            assert_eq!(matched, elastic.is_some(), "{input:?}");
            assert_eq!(event.get_str("x"), elastic, "{input:?}");
        }

        let pair = grok("^%{IPV4:_temp.src_ip}:%{PORT:sport:long}$");
        let (matched, event) = extract(pair, "10.0.0.7:0");
        assert!(matched);
        assert_eq!(event.get_i64("sport"), Some(0));
        let (matched, _) = extract(pair, "256.0.0.1:80");
        assert!(!matched);
    }

    /// A pattern that doesn't compile matches nothing rather than panicking.
    #[test]
    fn a_malformed_pattern_matches_nothing_instead_of_panicking() {
        let (matched, _) = extract(grok("(unclosed %{WORD:w}"), "unclosed word");
        assert!(!matched);
        assert!(!regex("(unclosed").is_match("unclosed"));
    }

    /// A name no library defines still compiles, on the lazy catch-all.
    #[test]
    fn an_unknown_name_compiles_on_the_catch_all() {
        assert!(!is_known_grok_pattern("NO_SUCH_NAME"));
        assert!(is_known_grok_pattern("IPV4"));
        assert!(is_known_grok_pattern("ISO8601_HOUR"));
        let (matched, event) = extract(grok("^%{NO_SUCH_NAME:x}$"), "abc");
        assert!(matched);
        assert_eq!(event.get_str("x"), Some("abc"));
    }
}
