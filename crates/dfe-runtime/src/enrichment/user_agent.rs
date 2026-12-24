// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! User-Agent strings read with uap-core's rules, which Elasticsearch's
//! `user_agent` processor reads them with too.
//!
//! `data/uap-core/regexes.yaml` is uap-core v0.18.0's rule table less one device
//! rule: commit d668d6c6157db7737edfc0280adc6610c1b88029, Apache-2.0
//! (`LICENSES/uap-core-Apache-2.0.txt`). Elasticsearch 9.2.2 ships v0.10.0's,
//! which has no name for clients released since.

use std::borrow::Cow;
use std::cell::RefCell;
use std::sync::LazyLock;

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
pub fn parse(ua: &str) -> UserAgentResult {
    let Some(parser) = PARSER.as_ref().filter(|_| !ua.is_empty()) else {
        return UserAgentResult::default();
    };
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
        ("iPad" | "Generic Tablet", _) => "Tablet",
        ("Generic Smartphone" | "Generic Feature Phone", _)
        | (_, Some("iOS" | "Windows Phone")) => "Phone",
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

    /// The rows are uap-core v0.18.0's own cases, each string one that
    /// `tests/test_ua.yaml`, `tests/test_os.yaml` and `tests/test_device.yaml`
    /// all carry, with the versions joined as Elasticsearch joins them. The
    /// device type is ours.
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
                "PostmanRuntime/7.20.1",
                ("PostmanRuntime", Some("7.20.1")),
                (None, None),
                "Other",
                "Other",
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
    }

    /// The cut lands inside a two-byte character, and the browser ahead of it
    /// still reads.
    #[test]
    fn an_oversized_value_is_cut_on_a_character_boundary() {
        let read = parse(&format!("curl/7.29.0 {}", "\u{e9}".repeat(UA_MAX_BYTES)));
        assert_eq!(read.name.as_deref(), Some("curl"));
        assert_eq!(read.version.as_deref(), Some("7.29.0"));
    }
}
