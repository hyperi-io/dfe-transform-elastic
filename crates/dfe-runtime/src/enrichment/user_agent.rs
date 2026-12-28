// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! User-Agent strings read with uap-core's rules, which Elasticsearch's
//! `user_agent` processor reads them with too.
//!
//! `data/uap-core/regexes.yaml` is uap-core v0.18.0's rule table with the
//! changes its first line lists: commit d668d6c6157db7737edfc0280adc6610c1b88029, Apache-2.0
//! (`LICENSES/uap-core-Apache-2.0.txt`). Elasticsearch 9.2.2 ships v0.10.0's,
//! which has no name for clients released since.

use std::borrow::Cow;
use std::cell::RefCell;
use std::sync::{Arc, LazyLock};

use quick_cache::Weighter;
use quick_cache::sync::Cache;
use scalo::grippo::ua::{Rules, UaParser, UaScratch};
use scalo::yaml::{self, Profile};

/// uap-core's rule table.
const RULES: &str = include_str!("../../data/uap-core/regexes.yaml");

/// The family of a browser or a device no rule names.
const OTHER: &str = "Other";

/// Bytes of a User-Agent header this parser will look at.
///
/// The value is whatever a client put in the header: 8 KiB is an order of
/// magnitude above the longest real one, and every product token that decides
/// the answer sits in the first few hundred bytes.
const UA_MAX_BYTES: usize = 8 * 1024;

/// The longest User-Agent whose answer is kept, so a few long strings can't fill the cache.
const CACHED_UA_MAX_BYTES: usize = 1024;

/// What the cache may weigh: about 7,000 browser strings.
const CACHE_MAX_BYTES: u64 = 4 * 1024 * 1024;

/// What an entry costs beside its text, taken from the resident memory a full cache adds.
const ENTRY_BYTES: usize = 448;

/// The answers already read, keyed on the whole User-Agent.
type UaCache = Cache<Box<str>, Arc<UserAgentResult>, EntryWeight>;

static CACHE: LazyLock<UaCache> = LazyLock::new(new_cache);

fn new_cache() -> UaCache {
    // The item estimate only sets how many shards the cache is split into.
    Cache::with_weighter(8 * 1024, CACHE_MAX_BYTES, EntryWeight)
}

/// An entry weighs the bytes it holds, so one cap bounds both entries and memory.
#[derive(Clone)]
struct EntryWeight;

impl Weighter<Box<str>, Arc<UserAgentResult>> for EntryWeight {
    fn weight(&self, ua: &Box<str>, read: &Arc<UserAgentResult>) -> u64 {
        let text: usize = [
            &read.name,
            &read.version,
            &read.os_name,
            &read.os_version,
            &read.device,
        ]
        .into_iter()
        .flatten()
        .map(String::len)
        .sum();
        (ua.len() + text + ENTRY_BYTES) as u64
    }
}

/// The parser over [`RULES`], built on the first User-Agent a process reads.
static PARSER: LazyLock<Option<UaParser>> = LazyLock::new(|| {
    let rules: Rules = yaml::from_str(RULES, "uap-core/regexes.yaml", Profile::Trusted)
        .inspect_err(|error| tracing::error!(%error, "the User-Agent rules do not read"))
        .ok()?;
    UaParser::new(&rules)
        .inspect_err(|error| tracing::error!(%error, "the User-Agent rules do not compile"))
        .ok()
});

thread_local! {
    static SCRATCH: RefCell<Option<UaScratch>> = const { RefCell::new(None) };
}

/// Parsed User Agent result.
#[derive(Debug, Clone, Default)]
pub struct UserAgentResult {
    pub name: Option<String>,
    pub version: Option<String>,
    pub os_name: Option<String>,
    pub os_version: Option<String>,
    pub device: Option<String>,
    device_type: Option<&'static str>,
}

impl UserAgentResult {
    /// The device TYPE, as Elastic's `extract_device_type` spells it.
    ///
    /// It is written only where the processor asks for it, because the option
    /// is experimental upstream and most pipelines leave the field out.
    #[must_use]
    pub const fn device_type(&self) -> Option<&'static str> {
        self.device_type
    }
}

/// Parse a User-Agent string into structured components.
///
/// A browser or a device no rule names is `Other`, and an operating system no
/// rule names is absent, as Elasticsearch writes them.
pub fn parse(ua: &str) -> Arc<UserAgentResult> {
    let Some(parser) = PARSER.as_ref().filter(|_| !ua.is_empty()) else {
        return Arc::default();
    };
    cached(&CACHE, ua, |ua| read_with(parser, ua))
}

/// The answer `cache` holds for `ua`, else what `read` gives, kept if `ua` is short enough.
fn cached(
    cache: &UaCache,
    ua: &str,
    read: impl FnOnce(&str) -> UserAgentResult,
) -> Arc<UserAgentResult> {
    if ua.len() > CACHED_UA_MAX_BYTES {
        return Arc::new(read(ua));
    }
    if let Some(hit) = cache.get(ua) {
        return hit;
    }
    let result = Arc::new(read(ua));
    cache.insert(ua.into(), Arc::clone(&result));
    result
}

/// What `parser`'s rules make of `ua`.
fn read_with(parser: &UaParser, ua: &str) -> UserAgentResult {
    // Cut on a character boundary, so an oversized value is truncated rather
    // than rejected and a real browser at the front is still recognised.
    let ua = &ua[..ua.floor_char_boundary(UA_MAX_BYTES)];

    SCRATCH.with_borrow_mut(|scratch| {
        let scratch = scratch.get_or_insert_with(|| parser.scratch());
        let client = parser.parse_with(ua, scratch);

        let (name, version) = client.user_agent.map_or((None, None), |browser| {
            (
                named(browser.family),
                dotted([
                    browser.major,
                    browser.minor,
                    browser.patch,
                    browser.patch_minor,
                ]),
            )
        });
        let (os_name, os_version) = client.os.map_or((None, None), |os| {
            (
                named(os.family),
                dotted([
                    os.major.as_deref(),
                    os.minor.as_deref(),
                    os.patch.as_deref(),
                    os.patch_minor.as_deref(),
                ]),
            )
        });
        let device = client
            .device
            .and_then(|device| named(device.family))
            .unwrap_or_else(|| OTHER.to_owned());

        UserAgentResult {
            device_type: Some(device_type(ua, os_name.as_deref(), &device)),
            name: name.or_else(|| Some(OTHER.to_owned())),
            version,
            os_name,
            os_version,
            device: Some(device),
        }
    })
}

/// A family a rule gave, or `None` where its text came out empty.
fn named(family: Cow<'_, str>) -> Option<String> {
    (!family.is_empty()).then(|| family.into_owned())
}

/// The version's parts up to the first one missing, joined by dots.
fn dotted(parts: [Option<&str>; 4]) -> Option<String> {
    let parts: Vec<&str> = parts
        .into_iter()
        .map_while(|part| part.filter(|text| !text.is_empty()))
        .collect();
    (!parts.is_empty()).then(|| parts.join("."))
}

/// What kind of machine sent `ua`, whose rules gave it `os` and `device`.
///
/// uap-core names every phone, tablet, console and television, so a machine
/// with an operating system and no device name of its own is a desktop.
fn device_type(ua: &str, os: Option<&str>, device: &str) -> &'static str {
    match (device, os) {
        ("Spider", _) => "Robot",
        ("iPad" | "Generic Tablet", _) | (_, Some("BlackBerry Tablet OS")) => "Tablet",
        ("Generic Smartphone" | "Generic Feature Phone", _)
        | (
            _,
            Some(
                "iOS"
                | "Windows Phone"
                | "Windows Mobile"
                | "BlackBerry OS"
                | "Symbian OS"
                | "Symbian^3"
                | "Symbian^3 Anna"
                | "Symbian^3 Belle"
                | "Nokia Series 30 Plus"
                | "Nokia Series 40"
                | "Firefox OS"
                | "KaiOS"
                | "Bada",
            ),
        ) => "Phone",
        // Chrome on Android says `Mobile` on a phone and leaves it out on a tablet.
        (_, Some("Android")) if ua.contains("Mobile") => "Phone",
        (_, Some("Android")) => "Tablet",
        (OTHER | "Mac", Some(_)) => "Desktop",
        _ => OTHER,
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    /// What the rules give with no cache in the way, as text so two answers compare.
    fn uncached(ua: &str) -> String {
        format!("{:?}", read_with(PARSER.as_ref().unwrap(), ua))
    }

    /// The strings are from uap-core v0.18.0's own `tests/`, bar the
    /// `QuestPlatform`, `Quest 3` and `MyApp` rows, with the versions joined as
    /// Elasticsearch joins them. The device type is ours.
    #[test]
    fn a_user_agent_reads_as_uap_core_expects() {
        for (ua, browser, os, device, device_type) in [
            (
                "Mozilla/5.0 (iPad; U; CPU OS 3_2 like Mac OS X; en-us) AppleWebKit/531.21.10 (KHTML, like Gecko) Version/4.0.4 Mobile/7B367 Safari/531.21.10",
                ("Mobile Safari", Some("4.0.4")),
                (Some("iOS"), Some("3.2")),
                "iPad",
                "Tablet",
            ),
            (
                "Mozilla/5.0 (iPhone; CPU iPhone OS 14_3 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/14.3 Mobile/15E148 DuckDuckGo/7 Safari/605.1.15",
                ("DuckDuckGo Mobile", Some("7")),
                (Some("iOS"), Some("14.3")),
                "iPhone",
                "Phone",
            ),
            (
                "Mozilla/5.0 (Linux; Android 4.2; Galaxy Nexus Build/JOP40C) AppleWebKit/535.19 (KHTML, like Gecko) Chrome/18.0.1025.166 Mobile Safari/535.19",
                ("Chrome Mobile", Some("18.0.1025.166")),
                (Some("Android"), Some("4.2")),
                "Samsung Galaxy Nexus",
                "Phone",
            ),
            (
                "Mozilla/5.0 (Linux; U; Android 3.0.1; en-us; GT-P7510 Build/HRI83) AppleWebKit/534.13 (KHTML, like Gecko) Version/4.0 Safari/534.13",
                ("Android", Some("3.0.1")),
                (Some("Android"), Some("3.0.1")),
                "Samsung GT-P7510",
                "Tablet",
            ),
            (
                "Mozilla/5.0 (Windows; U; Windows NT 6.1; zh_CN) AppleWebKit/534.7 (KHTML, like Gecko) Chrome/7.0 baidubrowser/1.x Safari/534.7",
                ("Baidu Browser", Some("1")),
                (Some("Windows"), Some("7")),
                "Other",
                "Desktop",
            ),
            (
                "Mozilla/5.0 (compatible; Googlebot/2.1; +http://www.google.com/bot.html)",
                ("Googlebot", Some("2.1")),
                (None, None),
                "Spider",
                "Robot",
            ),
            (
                "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/137.0.0.0 Safari/537.36 QuestPlatform/1.0",
                ("Chrome", Some("137.0.0.0")),
                (Some("Windows"), Some("10")),
                "Other",
                "Desktop",
            ),
            (
                "Mozilla/5.0 (X11; Linux x86_64; Quest 3) AppleWebKit/537.36 (KHTML, like Gecko) OculusBrowser/33.0.0.1.0 Chrome/124.0.0.0 VR Safari/537.36",
                ("Chrome", Some("124.0.0.0")),
                (Some("Android"), None),
                "Quest",
                "Tablet",
            ),
            (
                "Mozilla/5.0 (Linux; Android 10; K) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/137.0.0.0 Mobile Safari/537.36 MyApp/android/4.2.1",
                ("Chrome Mobile", Some("137.0.0.0")),
                (Some("Android"), Some("10")),
                "K",
                "Phone",
            ),
            (
                "PostmanRuntime/7.20.1",
                ("PostmanRuntime", Some("7.20.1")),
                (None, None),
                "Other",
                "Other",
            ),
            (
                "Mozilla/5.0 (BlackBerry; U; BlackBerry 9800; en-GB) AppleWebKit/534.1+ (KHTML, like Gecko) Version/6.0.0.141 Mobile Safari/534.1+",
                ("BlackBerry WebKit", Some("6.0.0")),
                (Some("BlackBerry OS"), Some("6.0.0.141")),
                "BlackBerry 9800",
                "Phone",
            ),
            (
                "Mozilla/5.0 (PlayBook; U; RIM Tablet OS 1.0.0; en-US) AppleWebKit/534.8+ (KHTML, like Gecko) Version/0.0.1 Safari/534.8+",
                ("BlackBerry WebKit", Some("1.0.0")),
                (Some("BlackBerry Tablet OS"), Some("1.0.0")),
                "BlackBerry Playbook",
                "Tablet",
            ),
            (
                "Mozilla/5.0 (PLAYSTATION 3; 3.55)",
                ("NetFront", None),
                (None, None),
                "PlayStation 3",
                "Other",
            ),
        ] {
            let read = parse(ua);
            assert_eq!(
                (read.name.as_deref(), read.version.as_deref()),
                (Some(browser.0), browser.1),
                "{ua}"
            );
            assert_eq!(
                (read.os_name.as_deref(), read.os_version.as_deref()),
                os,
                "{ua}"
            );
            assert_eq!(read.device.as_deref(), Some(device), "{ua}");
            assert_eq!(read.device_type(), Some(device_type), "{ua}");
            assert!(CACHE.get(ua).is_some(), "{ua}");
            assert_eq!(format!("{:?}", parse(ua)), uncached(ua), "{ua}");
        }
    }

    /// A desktop has no device name of its own except a Mac, and the version
    /// keeps all four parts.
    #[test]
    fn a_desktop_browser_keeps_its_whole_version() {
        let read = parse(
            "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/137.0.0.0 Safari/537.36",
        );
        assert_eq!(read.name.as_deref(), Some("Chrome"));
        assert_eq!(read.version.as_deref(), Some("137.0.0.0"));
        assert_eq!(read.os_version.as_deref(), Some("10.15.7"));
        assert_eq!(read.device.as_deref(), Some("Mac"));
        assert_eq!(read.device_type(), Some("Desktop"));
    }

    #[test]
    fn an_empty_string_names_nothing() {
        let read = parse("");
        assert!(read.name.is_none());
        assert!(read.os_name.is_none());
        assert!(read.device.is_none());
        assert!(read.device_type().is_none());
        assert!(CACHE.get("").is_none());
    }

    #[test]
    fn a_string_seen_before_is_not_read_again() {
        let cache = new_cache();
        let mut reads = 0;
        for _ in 0..2 {
            let answer = cached(&cache, "curl/7.47.0", |ua| {
                reads += 1;
                read_with(PARSER.as_ref().unwrap(), ua)
            });
            assert_eq!(answer.name.as_deref(), Some("curl"));
        }
        assert_eq!(reads, 1);
    }

    #[test]
    fn a_flood_of_distinct_strings_stays_inside_the_cap() {
        let cache = new_cache();
        for i in 0..100_000 {
            let ua = format!("{i:0>CACHED_UA_MAX_BYTES$}");
            cached(&cache, &ua, |_| UserAgentResult::default());
        }
        assert!(cache.weight() <= CACHE_MAX_BYTES, "{}", cache.weight());
        let key_bytes = cache.len() * CACHED_UA_MAX_BYTES;
        assert!(key_bytes as u64 <= CACHE_MAX_BYTES, "{key_bytes}");
        assert!(!cache.is_empty());
    }

    #[test]
    fn an_entry_weighs_its_key_its_text_and_its_fixed_cost() {
        let ua = "curl/7.47.0";
        let read = Arc::new(read_with(PARSER.as_ref().unwrap(), ua));
        // "curl", "7.47.0" and "Other".
        assert_eq!(
            EntryWeight.weight(&ua.into(), &read),
            (ua.len() + 15 + ENTRY_BYTES) as u64
        );
    }

    #[test]
    fn a_long_user_agent_reads_right_and_is_not_kept() {
        let at_limit = format!("curl/7.29.0 {}", "a".repeat(CACHED_UA_MAX_BYTES - 12));
        let over = format!("{at_limit}a");
        for ua in [&at_limit, &over] {
            assert_eq!(parse(ua).name.as_deref(), Some("curl"));
        }
        assert!(CACHE.get(at_limit.as_str()).is_some());
        assert!(CACHE.get(over.as_str()).is_none());

        // The parser cuts at 8 KiB, so what follows changes neither answer.
        let shared = format!("curl/7.29.0 {}", "a".repeat(UA_MAX_BYTES));
        for tail in [" Firefox/1.0", " Chrome/2.0"] {
            let ua = format!("{shared}{tail}");
            assert_eq!(parse(&ua).name.as_deref(), Some("curl"));
            assert_eq!(format!("{:?}", parse(&ua)), uncached(&ua));
            assert!(CACHE.get(ua.as_str()).is_none());
        }
    }

    #[test]
    fn threads_agree_with_the_rules_on_shared_and_distinct_strings() {
        std::thread::scope(|scope| {
            for thread in 0..8 {
                scope.spawn(move || {
                    for i in 0..50 {
                        for ua in [
                            format!("curl/7.{i}.0"),
                            format!("curl/8.{i}.0 thread/{thread}"),
                        ] {
                            assert_eq!(format!("{:?}", parse(&ua)), uncached(&ua), "{ua}");
                        }
                    }
                });
            }
        });
    }

    /// The cut lands inside a two-byte character, and the browser ahead of it
    /// still reads.
    #[test]
    fn an_oversized_value_is_cut_on_a_character_boundary() {
        let ua = format!("curl/7.29.0  {}", "\u{e9}".repeat(UA_MAX_BYTES));
        assert!(!ua.is_char_boundary(UA_MAX_BYTES));
        let read = parse(&ua);
        assert_eq!(read.name.as_deref(), Some("curl"));
        assert_eq!(read.version.as_deref(), Some("7.29.0"));
    }
}
