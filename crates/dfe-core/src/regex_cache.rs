// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! Regex compilation and the per-pattern cache.
//!
//! Split from grok compilation because the two layer differently: a compiled
//! pattern is a primitive carrying no vendor knowledge, while a compiled GROK
//! needs the pattern registry and the capture-type rules above it. Keeping the
//! primitive here is what lets the Painless matchers reach a cached regex
//! without depending on the grok layer.

use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::{OnceLock, RwLock};

use regex::Regex;
use scalo::grippo::strmatch::{Dialect, ReplaceSyntax, Replacement, StrMatcher};

use crate::bounds::{MAX_LIST_ITEMS, bounded_list};
use crate::error::Result;

/// A distinct pattern's compiled form, keyed by the pattern text.
type Cache = RwLock<Option<HashMap<String, &'static Pattern>>>;

/// Every distinct Java-written pattern compiled so far.
static JAVA: Cache = RwLock::new(None);

/// Every distinct Rust-written pattern compiled so far.
static RUST: Cache = RwLock::new(None);

/// Matches nothing, ever: one character that is both non-whitespace and
/// non-non-whitespace. `$^` looks like it should work and does not -- both
/// anchors hold at position 0, so it matches the empty string.
pub const NEVER_MATCHES: &str = r"[^\s\S]";

/// A site-local cache over [`fn@regex`], resolved once per call site.
///
/// The shared map underneath is the dedup layer and must not be read on the hot
/// path: its reader-count atomic bounces between cores once more than one
/// thread transforms, as the corpus scoring does.
#[macro_export]
macro_rules! cached_regex {
    ($pattern:literal $(,)?) => {{
        static SITE: ::std::sync::OnceLock<&'static $crate::regex_cache::Pattern> =
            ::std::sync::OnceLock::new();
        *SITE.get_or_init(|| $crate::regex_cache::regex($pattern))
    }};
}

/// [`cached_regex!`] over [`fn@rust_regex`], for a pattern written in the
/// `regex` crate's syntax rather than taken from a pipeline.
#[macro_export]
macro_rules! cached_rust_regex {
    ($pattern:literal $(,)?) => {{
        static SITE: ::std::sync::OnceLock<&'static $crate::regex_cache::Pattern> =
            ::std::sync::OnceLock::new();
        *SITE.get_or_init(|| $crate::regex_cache::rust_regex($pattern))
    }};
}

/// A compiled pattern, on whichever engine can express it.
///
/// A pipeline's pattern is Java's, so [`Pattern::compile_java`] reads it with
/// grippo's Java dialect. A Rust-written pattern, and a Java one using what
/// that dialect refuses (`(?m)`, `(?x)`, `(?P<`, a scoped `(?i)`), runs on
/// `regex`. `regex` refuses lookaround by design, and the vendor pipelines use
/// it -- cisco nexus formats a MAC with `(..)(?!$)`, azure excludes a literal
/// with `((?!AUTHORIZATIONRULES).)*` -- so grippo's backtracking tier takes
/// what `regex` rejects.
pub struct Pattern {
    engine: Engine,
    /// The pattern as Java's regex reads it, for `gsub`. Built on first use,
    /// and `None` when grippo can't read it that way.
    java: OnceLock<Option<JavaGsub>>,
}

/// A pattern built for `gsub`, and the first replacement it was given.
struct JavaGsub {
    matcher: StrMatcher,
    /// Read once, because a call site passes the same replacement every time.
    replacement: OnceLock<(Box<str>, Replacement)>,
}

/// The engine a [`Pattern`] compiled on.
pub enum Engine {
    /// The `regex` crate, for a Rust-written pattern that compiles on it.
    Fast(Regex),
    /// grippo: a pattern in its Java dialect, or the backtracking tier for
    /// lookaround and backreferences.
    Grippo(StrMatcher),
}

impl Pattern {
    /// Compile a pipeline's pattern as Java's regex reads it, falling back to
    /// [`Self::compile`] for what grippo's Java dialect refuses.
    #[must_use]
    pub fn compile_java(pattern: &str) -> Self {
        match StrMatcher::builder()
            .dialect(Dialect::Java)
            .backtracking(true)
            .build(pattern)
        {
            Ok(matcher) => Self {
                engine: Engine::Grippo(matcher),
                java: OnceLock::new(),
            },
            Err(_) => Self::compile(pattern, pattern),
        }
    }

    /// Whether grippo reads the pattern in its Java dialect.
    fn is_java(&self) -> bool {
        matches!(&self.engine, Engine::Grippo(m) if m.dialect() == Dialect::Java)
    }

    /// Compile on the fast engine, falling back to the backtracking one.
    ///
    /// `source` is what the author wrote -- the grok, or the pattern itself --
    /// and only reaches the log line, so a reader is told which call site to
    /// go and look at rather than the expansion they never typed.
    #[must_use]
    pub fn compile(expanded: &str, source: &str) -> Self {
        let engine = match Regex::new(expanded) {
            Ok(re) => Engine::Fast(re),
            Err(fast_err) => match StrMatcher::builder().backtracking(true).build(expanded) {
                Ok(matcher) => Engine::Grippo(matcher),
                Err(slow_err) => {
                    tracing::error!(
                        source = source,
                        expanded = expanded,
                        error = %fast_err,
                        backtracking_error = %slow_err,
                        "pattern does not compile on either engine; this processor will match nothing"
                    );
                    #[allow(clippy::expect_used)]
                    Engine::Fast(
                        Regex::new(NEVER_MATCHES).expect("the never-matching pattern is valid"),
                    )
                }
            },
        };
        Self {
            engine,
            java: OnceLock::new(),
        }
    }

    /// The engine the pattern compiled on.
    #[must_use]
    pub const fn engine(&self) -> &Engine {
        &self.engine
    }

    /// The fast engine's regex, when the pattern compiled on it.
    ///
    /// For benchmarks that must measure one engine and not a dispatch.
    #[must_use]
    pub fn fast(&self) -> Option<&Regex> {
        match &self.engine {
            Engine::Fast(re) => Some(re),
            Engine::Grippo(_) => None,
        }
    }

    /// Every capture group's name, in group order, `None` for the unnamed.
    #[must_use]
    pub fn capture_names(&self) -> Vec<Option<&str>> {
        match &self.engine {
            Engine::Fast(re) => re.capture_names().collect(),
            Engine::Grippo(m) => m.group_names().collect(),
        }
    }

    /// Replace every match, leaving the input untouched when there are none.
    ///
    /// The replacement is read the way Java reads it, because that is what the
    /// vendor wrote it for: `$1` followed by another digit is group 1 and a
    /// LITERAL digit unless a group of the longer number exists. Rust takes the
    /// longest run of word characters as the name, so checkpoint's
    /// `$10$2:$3` over three groups asked for group 10, got nothing, and
    /// dropped the sign off every offset it normalised.
    #[must_use]
    pub fn replace_all<'t>(&self, text: &'t str, replacement: &str) -> Cow<'t, str> {
        if let Engine::Grippo(m) = &self.engine
            && self.is_java()
        {
            let rep = m.replacement(replacement.as_bytes(), ReplaceSyntax::Java);
            return m.replace_all_str(text, &rep);
        }
        let bounded = self.bind_replacement(replacement);
        match &self.engine {
            Engine::Fast(re) => re.replace_all(text, bounded.as_ref()),
            Engine::Grippo(m) => {
                let rep = m.replacement(bounded.as_bytes(), ReplaceSyntax::Rust);
                m.replace_all_str(text, &rep)
            }
        }
    }

    /// Replace every match as Java's `Matcher.replaceAll` does, which is what
    /// Elastic's `gsub` runs.
    ///
    /// Java's `$` holds before a final line terminator, its `.` stops at `\r`,
    /// its `\d`, `\w` and `\s` are ASCII, and it takes an empty match where the
    /// last one ended, so `\d+$` turns `12\n` into `X\n`. A pattern grippo
    /// can't read that way keeps [`Self::replace_all`]'s reading.
    #[must_use]
    pub fn replace_all_java<'t>(&self, text: &'t str, replacement: &str) -> Cow<'t, str> {
        if self.is_java() {
            return self.replace_all(text, replacement);
        }
        let Some(java) = self.java.get_or_init(|| self.java_matcher()) else {
            return self.replace_all(text, replacement);
        };
        let read = |text: &str| java.matcher.replacement(text, ReplaceSyntax::Java);
        let other;
        let rep = match java
            .replacement
            .get_or_init(|| (replacement.into(), read(replacement)))
        {
            (first, rep) if **first == *replacement => rep,
            _ => {
                other = read(replacement);
                &other
            }
        };
        java.matcher.replace_all_str(text, rep)
    }

    /// The pattern built with every Java reading grippo has.
    fn java_matcher(&self) -> Option<JavaGsub> {
        let source = match &self.engine {
            Engine::Fast(re) => re.as_str(),
            Engine::Grippo(m) => m.pattern(),
        };
        StrMatcher::builder()
            .ascii_classes(true)
            .java_line_end(true)
            .java_dot(true)
            .java_empty_matches(true)
            .backtracking(true)
            .build(source)
            .inspect_err(|error| {
                tracing::warn!(
                    pattern = source,
                    error = %error,
                    "pattern has no Java reading; gsub keeps the regex crate's"
                );
            })
            .ok()
            .map(|matcher| JavaGsub {
                matcher,
                replacement: OnceLock::new(),
            })
    }

    /// The replacement as Rust's engine has to read it to mean what Java's
    /// `Matcher.replaceAll` means by it.
    ///
    /// Two spellings differ. Java braces nothing, so a `$N` whose digits run
    /// past the groups the pattern has needs bracing here. And Java treats a
    /// backslash as an ESCAPE that yields the next character as itself, where
    /// Rust's engine has no escape at all and writes the backslash out -- so
    /// `cisco_ftd`'s `\\` collapsed two backslashes to two rather than to one and
    /// corrupted every `DOMAIN\user` it split.
    ///
    /// Borrows when neither applies, which is every replacement bar a handful
    /// in the whole catalogue.
    fn bind_replacement<'r>(&self, replacement: &'r str) -> std::borrow::Cow<'r, str> {
        let ambiguous = |bytes: &[u8], at: usize| {
            bytes.get(at + 1).is_some_and(u8::is_ascii_digit)
                && bytes.get(at + 2).is_some_and(|b| b.is_ascii_alphanumeric())
        };
        let bytes = replacement.as_bytes();
        if !replacement.contains('\\')
            && !replacement
                .match_indices('$')
                .any(|(at, _)| ambiguous(bytes, at))
        {
            return std::borrow::Cow::Borrowed(replacement);
        }

        let groups = self.capture_names().len();
        let mut out = String::with_capacity(replacement.len() + 8);
        let mut rest = replacement;
        while let Some(at) = rest.find(['$', '\\']) {
            out.push_str(&rest[..at]);
            let escape = rest.as_bytes()[at] == b'\\';
            rest = &rest[at + 1..];
            if escape {
                let mut escaped = rest.chars();
                match escaped.next() {
                    // An escaped `$` is text, and text is how Rust's engine
                    // reads a doubled one.
                    Some('$') => out.push_str("$$"),
                    Some(c) => out.push(c),
                    // Java throws on a trailing backslash; keeping it is the
                    // narrower answer.
                    None => out.push('\\'),
                }
                rest = escaped.as_str();
                continue;
            }
            let digits = rest
                .find(|c: char| !c.is_ascii_digit())
                .unwrap_or(rest.len());
            if digits == 0 {
                out.push('$');
                continue;
            }
            // Java keeps taking digits while the number is still a group it
            // has; the rest of them are text.
            let mut take = 0;
            while take < digits
                && rest[..=take]
                    .parse::<usize>()
                    .is_ok_and(|number| number < groups)
            {
                take += 1;
            }
            let taken = take.max(1);
            out.push_str("${");
            out.push_str(&rest[..taken]);
            out.push('}');
            rest = &rest[taken..];
        }
        out.push_str(rest);
        std::borrow::Cow::Owned(out)
    }

    /// Split on every match.
    ///
    /// # Errors
    ///
    /// Past [`MAX_LIST_ITEMS`] pieces.
    pub fn split(&self, text: &str) -> Result<Vec<String>> {
        bounded_list(self.splitn(text, MAX_LIST_ITEMS + 1))
    }

    /// Split on the first `limit - 1` matches, keeping the rest whole.
    ///
    /// A backtracking search that passes its step limit gives the text as one
    /// piece, the same answer a pattern that never matched gives.
    #[must_use]
    pub fn splitn(&self, text: &str, limit: usize) -> Vec<String> {
        match &self.engine {
            Engine::Fast(re) => re.splitn(text, limit).map(str::to_string).collect(),
            Engine::Grippo(m) => m
                .splitn(text.as_bytes(), limit)
                .map(|piece| String::from_utf8_lossy(piece).into_owned())
                .collect(),
        }
    }

    /// Whether the pattern matches anywhere in the text.
    #[must_use]
    pub fn is_match(&self, text: &str) -> bool {
        match &self.engine {
            Engine::Fast(re) => re.is_match(text),
            Engine::Grippo(m) => m.is_match(text.as_bytes()),
        }
    }
}

/// A pipeline's regex literal, read as Java's regex reads it and compiled
/// once per distinct pattern.
///
/// Prefer a `str` operation where one exists -- splitting on a character does
/// not need a regex engine.
#[must_use]
pub fn regex(pattern: &str) -> &'static Pattern {
    cached(&JAVA, pattern, Pattern::compile_java)
}

/// A Rust-written regex literal, compiled once per distinct pattern.
#[must_use]
pub fn rust_regex(pattern: &str) -> &'static Pattern {
    cached(&RUST, pattern, |text| Pattern::compile(text, text))
}

fn cached(cache: &'static Cache, pattern: &str, compile: fn(&str) -> Pattern) -> &'static Pattern {
    if let Some(hit) = cache
        .read()
        .ok()
        .and_then(|g| g.as_ref().and_then(|map| map.get(pattern)).copied())
    {
        return hit;
    }

    // Compiled outside the write lock, so two threads racing the same pattern
    // both build one and the loser's copy is leaked. Bounded by the number of
    // distinct patterns times the threads that race them during warm-up, and
    // never on the steady-state path -- holding the lock across a compile would
    // park every transform thread instead.
    let compiled: &'static Pattern = Box::leak(Box::new(compile(pattern)));

    if let Ok(mut guard) = cache.write() {
        return guard
            .get_or_insert_with(HashMap::new)
            .entry(pattern.to_string())
            .or_insert(compiled);
    }
    compiled
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Verbatim from `pipelines/cisco_ftd/default.yml`, which collapses a run
    /// of backslashes before splitting `DOMAIN\user`. Java reads the `\\` in
    /// the replacement as ONE backslash; writing both out left the run intact
    /// and the split saw a name it could not cut.
    #[test]
    fn a_backslash_in_the_replacement_escapes_the_character_after_it() {
        let pattern = Pattern::compile(r"\\{2,}", r"\\{2,}");
        assert_eq!(pattern.replace_all(r"CORP\\\user", r"\\"), r"CORP\user");

        // Verbatim from `ti_opencti_indicator`, which halves a doubled
        // registry separator.
        let doubled = Pattern::compile(r"\\\\", r"\\\\");
        assert_eq!(
            doubled.replace_all(r"HKLM\\SOFTWARE\\Bad", r"\\"),
            r"HKLM\SOFTWARE\Bad"
        );

        // Verbatim from `sentinel_one_cloud_funnel_event`, which halves four
        // to two.
        let quadrupled = Pattern::compile(r"\\\\\\\\", r"\\\\\\\\");
        assert_eq!(quadrupled.replace_all(r"a\\\\b", r"\\\\"), r"a\\b");
    }

    /// An escaped `$` is TEXT in Java, so it must not become a group
    /// reference once the replacement reaches Rust's engine.
    #[test]
    fn an_escaped_dollar_stays_text() {
        let pattern = Pattern::compile("(a)", "(a)");
        assert_eq!(pattern.replace_all("a", r"\$1"), "$1");
        // An unescaped one is still the group.
        assert_eq!(pattern.replace_all("a", "$1"), "a");
    }

    /// Java keeps taking digits while the number is still a group it has, so a
    /// `$10` over three groups is group 1 followed by a literal zero.
    ///
    /// Verbatim from the checkpoint offset normaliser, which asked for group
    /// 10, got nothing, and dropped the sign off every offset.
    #[test]
    fn a_group_number_binds_only_as_far_as_the_pattern_has_groups() {
        let pattern = Pattern::compile(r"([+-])(\d):(\d\d)", r"([+-])(\d):(\d\d)");
        assert_eq!(pattern.replace_all("-5:00", "$10$2:$3"), "-05:00");
    }

    /// `gsub` against Elasticsearch 9.2.2's output from
    /// `_ingest/pipeline/_simulate`, bar the last two rows.
    #[test]
    fn gsub_writes_what_elasticsearch_writes() {
        let rows: [(&str, &str, &str, &str); 11] = [
            // Java's `$` holds before a final newline.
            (r"\d+$", "X", "12\n", "X\n"),
            (r"\d+$", "X", "12", "X"),
            // A group number stops where the groups do.
            ("(a)", "$1_x", "a", "a_x"),
            (r"([+-])(\d):(\d\d)", "$10$2:$3", "-5:00", "-05:00"),
            (r"([+-][0-9]{2})([0-9]{2})", "$1:$2", "-0500", "-05:00"),
            ("(a)", "$1$1", "a", "aa"),
            // A backslash writes the next character as text.
            ("(a)", r"\$1", "a", "$1"),
            (r"\\{2,}", r"\\", r"CORP\\\user", r"CORP\user"),
            ("x*", "-", "abc", "-a-b-c-"),
            // Lookaround runs on the backtracking tier.
            ("(..)(?!$)", "$1:", "aabbcc", "aa:bb:cc"),
            ("nothing", "-", "abc", "abc"),
        ];
        for (pattern, replacement, input, elastic) in rows {
            let compiled = Pattern::compile(pattern, pattern);
            assert_eq!(
                compiled.replace_all_java(input, replacement),
                elastic,
                "{pattern} / {replacement} / {input:?}"
            );
        }

        // Two call sites sharing a pattern with different replacements.
        let shared = Pattern::compile("(a)", "(a)");
        assert_eq!(shared.replace_all_java("a", "$1_x"), "a_x");
        assert_eq!(shared.replace_all_java("a", "<$1>"), "<a>");
        assert_eq!(shared.replace_all_java("a", "$1_x"), "a_x");
    }

    /// The backtracking tier answers what fancy-regex did for each lookaround
    /// shape the catalogue uses.
    #[test]
    fn lookaround_runs_on_the_backtracking_tier() {
        let mac = Pattern::compile("(..)(?!$)", "(..)(?!$)");
        assert!(matches!(mac.engine(), Engine::Grippo(_)));
        assert!(mac.fast().is_none());
        assert_eq!(mac.replace_all("aabbcc", "$1:"), "aa:bb:cc");
        assert!(mac.is_match("abc"));
        assert!(!mac.is_match("ab"));

        let excluded = Pattern::compile(
            "^((?!AUTHORIZATIONRULES).)*$",
            "^((?!AUTHORIZATIONRULES).)*$",
        );
        assert!(excluded.is_match("listkeys"));
        assert!(!excluded.is_match("x/AUTHORIZATIONRULES/y"));

        let split = Pattern::compile("(?<=,) ", "(?<=,) ");
        assert_eq!(split.split("a, b, c").unwrap(), ["a,", "b,", "c"]);
        assert_eq!(split.splitn("a, b, c", 2), ["a,", "b, c"]);
        assert_eq!(split.capture_names(), [None]);

        let backref = Pattern::compile(r"(?P<w>\w)\k<w>", r"(?P<w>\w)\k<w>");
        assert_eq!(backref.capture_names(), [None, Some("w")]);
        assert_eq!(backref.replace_all("aabc", "<$w>"), "<a>bc");
    }

    /// A pipeline's pattern reads as Java's, and what grippo's Java dialect
    /// refuses falls back to the `regex` crate.
    #[test]
    fn a_pipeline_pattern_reads_as_java() {
        let space = regex(r"\s+");
        assert!(space.is_java());
        assert_eq!(space.split("a\u{a0}b c").unwrap(), ["a\u{a0}b", "c"]);

        let end = regex(r"\d+$");
        assert_eq!(end.replace_all("12\n", "X"), "X\n");
        assert_eq!(end.replace_all("-5:00", "$0"), "-5:00");

        let groups = regex(r"([+-])(\d):(\d\d)");
        assert_eq!(groups.replace_all("-5:00", "$10$2:$3"), "-05:00");
        assert_eq!(groups.replace_all("-5:00", r"\$1"), "$1");

        let lookaround = regex("(..)(?!$)");
        assert_eq!(lookaround.replace_all("aabbcc", "$1:"), "aa:bb:cc");

        for refused in ["(?P<w>a)", "(?m)^a$", "(?x) a"] {
            let pattern = regex(refused);
            assert!(!pattern.is_java(), "{refused}");
            assert!(pattern.fast().is_some(), "{refused}");
        }
        assert!(rust_regex(r"\s+").fast().is_some());
    }

    /// A replacement with neither an escape nor an ambiguous group reference
    /// is handed to the engine as it arrived.
    #[test]
    fn an_ordinary_replacement_is_not_rebuilt() {
        let pattern = Pattern::compile("(a)(b)", "(a)(b)");
        assert!(matches!(
            pattern.bind_replacement("${1}_${2}"),
            std::borrow::Cow::Borrowed(_)
        ));
    }
}
