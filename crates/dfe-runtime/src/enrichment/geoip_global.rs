// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! Global `GeoIP` enricher, shared by every transform that needs one.
//!
//! 14 of the 60 source pipelines carry a geoip processor, so this is on the
//! path for every network-device source. An [LRU cache](super::geoip_cache)
//! fronts the MMDB readers.
//!
//! The readers and their cache sit in one `GlobalGeoIp` behind an
//! [`ArcSwap`], so a lookup is one lock-free load and [`set_databases`] can
//! replace the lot while transforms run. A lookup already running finishes on
//! the databases it started with.
//!
//! Databases load lazily on the first lookup, and again on each
//! [`set_databases`], from:
//! 1. Paths [`set_databases`] was given, which is where the service puts what
//!    `scalo::geoip_download` provisioned
//! 2. `GEOIP_CITY_DB` / `GEOIP_ASN_DB` (explicit paths)
//! 3. `GEOIP_DB_DIR` (a directory of `*.mmdb`)
//! 4. `/var/lib/dfe/geoip`, which is where dfe-loader's downloader puts them
//!
//! Steps 2 to 4 stay reachable per DATABASE, not just when provisioning was
//! skipped altogether: a provider that publishes only ASN leaves city unset,
//! and an operator who mounts the city file themselves must still get it.
//!
//! Finding none is not an error: lookups return empty and the transform
//! carries on. [`enabled`] says which happened, so a deployment that expects
//! enrichment can tell it is not getting any.
//!
//! The ECS field shaping is this crate's own: dfe-loader flattens to `geo_*`
//! for `ClickHouse` columns, whereas the Elastic pipelines nest under
//! `source.geo`, `destination.geo`, `client.geo` and `server.geo`, up to four
//! per event.

use std::net::IpAddr;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};

use arc_swap::{ArcSwap, Guard};
use dfe_core::tally::Tally;
use tracing::{debug, info, warn};

use super::geoip::GeoIpEnrichment;
use super::geoip_cache::{Cache, Database, Fields, no_fields};

/// The slot of a lookup the cache answered.
const HIT: usize = 0;
/// The slot of a lookup that reached a database.
const MISS: usize = 1;

static LOOKUPS: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];

thread_local! {
    static PENDING: Tally<2> = const { Tally::new(&LOOKUPS) };
}

/// What the cache has done for the process, and what it holds now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stats {
    /// Lookups answered from the cache.
    pub hits: u64,
    /// Lookups that reached a database.
    pub misses: u64,
    /// Entries currently held.
    pub size: usize,
}

/// Global enrichers -- one per database type, and the cache in front of them.
///
/// The cache belongs here, not beside the holder: a result cached against one
/// set of databases must not be served from the next.
struct GlobalGeoIp {
    city: Option<GeoIpEnrichment>,
    asn: Option<GeoIpEnrichment>,
    cache: Cache,
}

impl GlobalGeoIp {
    /// No database, so every lookup is empty.
    fn empty() -> Self {
        Self {
            city: None,
            asn: None,
            cache: Cache::default(),
        }
    }

    fn is_loaded(&self) -> bool {
        self.city.is_some() || self.asn.is_some()
    }
}

/// The databases in effect, created on first use and replaced by [`publish`].
static GLOBAL_GEOIP: OnceLock<ArcSwap<GlobalGeoIp>> = OnceLock::new();

/// Set by [`disable`], read by [`load_databases`].
static DISABLED: AtomicBool = AtomicBool::new(false);

/// The databases in effect, loading them on first use.
fn current() -> Guard<Arc<GlobalGeoIp>> {
    GLOBAL_GEOIP
        .get_or_init(|| ArcSwap::from_pointee(init_global()))
        .load()
}

/// Serve every lookup that starts after this from `global`.
fn publish(global: GlobalGeoIp) {
    let global = Arc::new(global);
    GLOBAL_GEOIP
        .get_or_init(|| ArcSwap::new(Arc::clone(&global)))
        .store(global);
}

/// Load no database, whatever is on disk.
///
/// For a comparison against output another engine produced with a DIFFERENT
/// MMDB. Every geoip-derived field is excluded from that comparison anyway --
/// our DB-IP Lite databases disagree with `MaxMind`'s on both city and ASN --
/// but the enrichment still has SIDE EFFECTS that are compared: gcp/vpcflow
/// renames `source.as.asn` onto `source.as.number`, and an ASN hit `MaxMind`
/// does not have makes that rename land on an occupied target, fail the
/// document, and skip the twenty-nine removes behind it.
///
/// Takes effect at any time: it replaces databases already loaded, and the
/// cache with them. Returns whether it unloaded a database that was serving
/// lookups, which says that events before this call may carry geo fields.
pub fn disable() -> bool {
    DISABLED.store(true, Ordering::Release);
    let was_serving = GLOBAL_GEOIP
        .get()
        .is_some_and(|holder| holder.load().is_loaded());
    publish(GlobalGeoIp::empty());
    was_serving
}

/// Serve lookups from the named databases from now on.
///
/// This crate does not provision: `scalo::geoip_download` resolves, freshness-
/// checks and downloads the MMDB files, and the service hands the resulting
/// paths here once they land. Keeping the download out of this crate is what
/// stops a unit test or a corpus run reaching the network -- neither calls
/// this, so both still resolve from `testdata/geoip` through the search below.
///
/// Either path may be `None`: a provider that publishes only ASN leaves city
/// unresolved, and that kind falls back to the search rather than to nothing.
///
/// The databases and the cache are replaced whole, so a result cached before
/// the swap, empty or not, is never served after it. After [`disable`] nothing
/// is replaced.
///
/// Returns whether any database is now serving lookups: false after
/// [`disable`], or when no named or searched file could be opened.
pub fn set_databases(city: Option<PathBuf>, asn: Option<PathBuf>) -> bool {
    if DISABLED.load(Ordering::Acquire) {
        return false;
    }
    let global = load_databases(city, asn);
    let loaded = global.is_loaded();
    publish(global);
    loaded
}

/// Whether any database loaded.
///
/// Forces initialisation. A service that expects enrichment can check this at
/// startup rather than discovering empty geo fields in production.
#[must_use]
pub fn enabled() -> bool {
    current().is_loaded()
}

/// Cache hits and misses since the process started, and the size of the cache
/// now in effect.
///
/// The calling thread's lookups are always in the counts, and another live
/// thread's once it calls this or exits.
#[must_use]
pub fn cache_stats() -> Stats {
    let [hits, misses] = PENDING.with(Tally::totals);
    Stats {
        hits,
        misses,
        size: current().cache.size(),
    }
}

/// Initialise the global `GeoIP` enricher.
///
/// Called lazily on first `geoip_lookup()`, with nothing named, so every
/// database comes from the standard locations.
fn init_global() -> GlobalGeoIp {
    load_databases(None, None)
}

/// Open the named databases, searching the standard locations for whichever
/// kind is `None`.
///
/// Non-fatal: if no databases found, lookups return empty results instead of
/// errors.
fn load_databases(city_named: Option<PathBuf>, asn_named: Option<PathBuf>) -> GlobalGeoIp {
    if DISABLED.load(Ordering::Acquire) {
        debug!("GeoIP enrichment disabled by request");
        return GlobalGeoIp::empty();
    }

    let city_path = city_named.or_else(|| {
        find_db(
            "GEOIP_CITY_DB",
            &["dbip-city-lite.mmdb", "GeoLite2-City.mmdb"],
        )
    });
    let asn_path =
        asn_named.or_else(|| find_db("GEOIP_ASN_DB", &["dbip-asn-lite.mmdb", "GeoLite2-ASN.mmdb"]));

    let city = city_path.and_then(|p| {
        info!(path = %p.display(), "loading GeoIP City database");
        match GeoIpEnrichment::open(&p) {
            Ok(e) => Some(e),
            Err(msg) => {
                warn!(path = %p.display(), error = %msg, "failed to load City DB");
                None
            }
        }
    });

    let asn = asn_path.and_then(|p| {
        info!(path = %p.display(), "loading GeoIP ASN database");
        match GeoIpEnrichment::open(&p) {
            Ok(e) => Some(e),
            Err(msg) => {
                warn!(path = %p.display(), error = %msg, "failed to load ASN DB");
                None
            }
        }
    });

    if city.is_none() && asn.is_none() {
        debug!("no GeoIP databases found -- enrichment disabled");
    }

    GlobalGeoIp {
        city,
        asn,
        cache: Cache::default(),
    }
}

/// Find a database file by env var or by searching standard directories.
fn find_db(env_var: &str, filenames: &[&str]) -> Option<PathBuf> {
    // 1. Explicit env var
    if let Ok(path) = std::env::var(env_var) {
        let p = PathBuf::from(path);
        if p.exists() {
            return Some(p);
        }
    }

    // 2. GEOIP_DB_DIR env var
    if let Ok(dir) = std::env::var("GEOIP_DB_DIR") {
        for name in filenames {
            let p = PathBuf::from(&dir).join(name);
            if p.exists() {
                return Some(p);
            }
        }
    }

    // 3. Default search paths. `/var/lib/dfe/geoip` is where dfe-loader's
    //    downloader puts them, so a shared volume needs no configuration.
    let workspace_testdata = concat!(env!("CARGO_MANIFEST_DIR"), "/../../testdata/geoip");
    let search_dirs = [
        "testdata/geoip",
        workspace_testdata,
        "/var/lib/dfe/geoip",
        "/usr/share/GeoIP",
    ];

    for dir in &search_dirs {
        for name in filenames {
            let p = PathBuf::from(dir).join(name);
            if p.exists() {
                return Some(p);
            }
        }
    }

    None
}

/// Perform a `GeoIP` lookup using the global enricher.
///
/// `db_name` selects the database: "`geoip_city`" or "`geoip_asn`".
/// Returns a flat map of field names to values, or an empty map if
/// the database is not loaded or the IP is private.
///
/// The map is shared, not copied: 14 of the source pipelines carry a geoip
/// processor and several call it four or more times per event, so a hit is a
/// refcount bump rather than nine allocations.
pub fn geoip_lookup(db_name: &str, ip: &str) -> Fields {
    // One snapshot for the whole lookup: the cache and the readers it fronts
    // must come from the same databases even if a swap lands midway.
    let global = current();

    // Parse FIRST. `ip` is whatever the vendor put in the field, and an
    // unparseable value has no data in any database -- caching it would let a
    // vendor string of arbitrary length become a cache key.
    let Ok(address) = ip.parse::<IpAddr>() else {
        debug!(ip = ip, "not an IP address, no enrichment");
        return no_fields();
    };

    // Private ranges have no data anywhere, so they never reach the cache or
    // a database.
    if is_private(address) {
        return no_fields();
    }

    let database = database_for(db_name);
    let cached = global.cache.get(database, address);
    PENDING.with(|pending| pending.bump(if cached.is_some() { HIT } else { MISS }));
    if let Some(cached) = cached {
        return cached;
    }

    let enricher = match database {
        Database::City => global.city.as_ref(),
        Database::Asn => global.asn.as_ref(),
    };

    let fields: Fields = match enricher {
        Some(e) => match e.lookup_addr(address) {
            Ok(result) => Arc::new(result),
            Err(msg) => {
                debug!(ip = ip, error = %msg, "GeoIP lookup failed");
                no_fields()
            }
        },
        None => no_fields(),
    };

    global.cache.put(database, address, Arc::clone(&fields));
    fields
}

/// Which database a processor's `database_file` names.
///
/// The pipelines spell it several ways, and anything unrecognised is city:
/// that is what Elastic's own default is.
fn database_for(db_name: &str) -> Database {
    match db_name {
        "geoip_asn" | "GeoLite2-ASN.mmdb" | "dbip-asn-lite.mmdb" => Database::Asn,
        other if other.contains("ASN") || other.contains("asn") => Database::Asn,
        _ => Database::City,
    }
}

/// Check whether an address is in a private or internal range.
fn is_private(address: IpAddr) -> bool {
    match address {
        IpAddr::V4(v4) => {
            v4.is_private()
                || v4.is_loopback()
                || v4.is_link_local()
                || v4.is_broadcast()
                || v4.is_documentation()
                // CGNAT range 100.64.0.0/10
                || (v4.octets()[0] == 100 && (v4.octets()[1] & 0xC0) == 64)
        }
        IpAddr::V6(v6) => v6.is_loopback() || v6.is_multicast(),
    }
}

/// One lock over the process-global cache and its counters.
///
/// Every test that reads the counters or the size takes it, wherever in the
/// crate it lives -- `codegen_api` reaches the same global through its own
/// wrapper, and without this the two race.
#[cfg(test)]
pub(crate) fn test_guard() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    LOCK.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::super::geoip_fixture as fixture;
    use super::*;
    use serde_json::json;

    fn addr(ip: &str) -> IpAddr {
        ip.parse().unwrap_or_else(|e| panic!("{ip} parses: {e}"))
    }

    #[test]
    fn private_ip_detection() {
        assert!(is_private(addr("10.0.0.1")));
        assert!(is_private(addr("172.16.0.1")));
        assert!(is_private(addr("192.168.1.1")));
        assert!(is_private(addr("127.0.0.1")));
        assert!(is_private(addr("169.254.0.1")));
        assert!(is_private(addr("100.64.0.1")));
        assert!(!is_private(addr("8.8.8.8")));
        assert!(!is_private(addr("175.16.199.1")));
    }

    #[test]
    fn private_ip_returns_empty() {
        let _guard = serialised();
        let result = geoip_lookup("geoip_city", "192.168.1.1");
        assert!(result.is_empty());
    }

    #[test]
    fn invalid_ip_returns_empty() {
        let _guard = serialised();
        let result = geoip_lookup("geoip_city", "not-an-ip");
        assert!(result.is_empty());
    }

    #[test]
    fn public_ip_lookup() {
        let _guard = serialised();
        // 8.8.8.8 (Google DNS) should have GeoIP data if DB is loaded
        let result = geoip_lookup("geoip_city", "8.8.8.8");
        eprintln!("GeoIP 8.8.8.8 result: {result:?}");
        // Don't assert on specific values -- DB may or may not be present
        // This test verifies the lookup path doesn't panic
    }

    use super::test_guard as serialised;

    /// A repeated address must not reach the database twice. Asserted on the
    /// delta, because other tests have already moved the counters.
    #[test]
    fn a_repeated_lookup_is_served_from_the_cache() {
        let _guard = serialised();
        // Globally routable and used by no other test. The documentation
        // ranges are not an option: Rust classes them as private, so they
        // never reach the cache.
        let ip = "93.184.216.34";

        let first = geoip_lookup("geoip_city", ip);
        let after_first = cache_stats();
        let second = geoip_lookup("geoip_city", ip);
        let after_second = cache_stats();

        assert_eq!(first, second, "the cache must return the same fields");
        assert_eq!(
            after_second.hits - after_first.hits,
            1,
            "the second lookup must be served from the cache"
        );
        assert_eq!(
            after_second.misses, after_first.misses,
            "the second lookup must not reach a database"
        );
    }

    /// The city and ASN databases answer differently, so a city hit must not
    /// satisfy an ASN lookup.
    #[test]
    fn city_and_asn_lookups_are_cached_separately() {
        let _guard = serialised();
        let ip = "208.67.222.222";
        let _ = geoip_lookup("geoip_city", ip);

        let before = cache_stats();
        let _ = geoip_lookup("geoip_asn", ip);
        assert_eq!(
            cache_stats().misses - before.misses,
            1,
            "the ASN lookup must not be served by the city entry"
        );
    }

    #[test]
    fn database_names_map_to_the_right_database() {
        assert_eq!(database_for("geoip_asn"), Database::Asn);
        assert_eq!(database_for("GeoLite2-ASN.mmdb"), Database::Asn);
        assert_eq!(database_for("dbip-asn-lite.mmdb"), Database::Asn);
        assert_eq!(database_for("geoip_city"), Database::City);
        assert_eq!(database_for("GeoLite2-City.mmdb"), Database::City);
        // Elastic's own default is the city database.
        assert_eq!(database_for("anything-else"), Database::City);
    }

    /// A private address must not reach the cache at all -- it has no data in
    /// any database, and caching it would fill the map with RFC 1918 space.
    #[test]
    fn private_addresses_never_reach_the_cache() {
        let _guard = serialised();
        let before = cache_stats();
        let _ = geoip_lookup("geoip_city", "10.11.12.13");
        let after = cache_stats();

        assert_eq!(after.hits, before.hits);
        assert_eq!(after.misses, before.misses);
    }

    /// `source.ip` carries whatever the vendor put there. A value that is not
    /// an address must not become a cache key: the cache is bounded by ENTRY
    /// COUNT, so an arbitrary-length key is an arbitrary-length memory leak,
    /// and junk keys evict the real ones on the way.
    #[test]
    fn an_unparseable_address_never_reaches_the_cache() {
        let _guard = serialised();
        let before = cache_stats();

        for junk in [
            "not-an-ip",
            "10.0.0.1, 10.0.0.2",
            "example.com",
            "",
            "999.999.999.999",
        ] {
            assert!(geoip_lookup("geoip_city", junk).is_empty(), "{junk}");
        }

        let after = cache_stats();
        assert_eq!(after.size, before.size, "junk was stored in the cache");
        assert_eq!(after.hits, before.hits);
        assert_eq!(after.misses, before.misses);
    }

    /// Puts the global back as a fresh process finds it, whatever a test did.
    ///
    /// Declared after the `serialised()` guard, so it drops first.
    struct Restore;

    impl Drop for Restore {
        fn drop(&mut self) {
            DISABLED.store(false, Ordering::Release);
            publish(init_global());
        }
    }

    fn country() -> Option<serde_json::Value> {
        geoip_lookup("geoip_city", fixture::ADDRESS)
            .get("country_iso_code")
            .cloned()
    }

    /// The service consumes before the download lands, so a lookup starts with
    /// no database. The swap must carry the databases AND a fresh cache: the
    /// empty answer cached before it would otherwise outlive the download.
    #[test]
    fn a_lookup_is_empty_before_set_databases_and_enriched_after() {
        let _guard = serialised();
        let _restore = Restore;
        let dir = tempfile::tempdir().unwrap();
        publish(GlobalGeoIp::empty());
        let before = cache_stats();

        assert!(geoip_lookup("geoip_city", fixture::ADDRESS).is_empty());
        assert_eq!(cache_stats().size, 1, "the empty answer is cached");

        let city = fixture::city_db(dir.path(), "city.mmdb", "AU");
        let asn = fixture::asn_db(dir.path(), "asn.mmdb");
        assert!(set_databases(Some(city), Some(asn)));
        let swapped = cache_stats();
        assert_eq!(swapped.size, 0, "the swap drops what was cached");
        assert_eq!(swapped.misses, before.misses + 1, "and keeps the counts");

        let city_fields = geoip_lookup("geoip_city", fixture::ADDRESS);
        assert_eq!(city_fields.get("country_iso_code"), Some(&json!("AU")));
        assert_eq!(city_fields.get("city_name"), Some(&json!("Testville")));
        let asn_fields = geoip_lookup("geoip_asn", fixture::ADDRESS);
        assert_eq!(asn_fields.get("asn"), Some(&json!(64500)));
    }

    /// A later set swaps the databases again, and the answer the first one
    /// cached is not served from the second.
    #[test]
    fn a_second_set_replaces_the_first() {
        let _guard = serialised();
        let _restore = Restore;
        let dir = tempfile::tempdir().unwrap();
        publish(GlobalGeoIp::empty());

        let au = fixture::city_db(dir.path(), "au.mmdb", "AU");
        assert!(set_databases(Some(au), None));
        assert_eq!(country(), Some(json!("AU")));

        let nz = fixture::city_db(dir.path(), "nz.mmdb", "NZ");
        assert!(set_databases(Some(nz), None));
        assert_eq!(country(), Some(json!("NZ")));
    }

    /// `geoip.enabled: false` outranks a database that was already serving and
    /// one that lands afterwards.
    #[test]
    fn a_disabled_global_stays_empty() {
        let _guard = serialised();
        let _restore = Restore;
        let dir = tempfile::tempdir().unwrap();
        let city = fixture::city_db(dir.path(), "city.mmdb", "AU");
        publish(GlobalGeoIp::empty());
        assert!(set_databases(Some(city.clone()), None));
        assert_eq!(country(), Some(json!("AU")));

        assert!(disable(), "a serving database was unloaded");
        assert_eq!(country(), None);
        assert!(!enabled());
        assert!(!disable(), "nothing was left to unload");

        assert!(!set_databases(Some(city), None));
        assert_eq!(country(), None);
    }

    /// A file that will not open leaves that kind empty and does not fall back
    /// to the search, which is what an unprovisioned kind does.
    #[test]
    fn an_unreadable_database_leaves_its_kind_empty() {
        let _guard = serialised();
        let _restore = Restore;
        let dir = tempfile::tempdir().unwrap();
        let missing = || Some(PathBuf::from("/nonexistent.mmdb"));
        publish(GlobalGeoIp::empty());

        assert!(!set_databases(missing(), missing()), "nothing loaded");
        assert_eq!(country(), None);

        let asn = Some(fixture::asn_db(dir.path(), "asn.mmdb"));
        assert!(set_databases(missing(), asn), "the ASN database loaded");
        assert_eq!(country(), None);
        let asn_fields = geoip_lookup("geoip_asn", fixture::ADDRESS);
        assert_eq!(asn_fields.get("asn"), Some(&json!(64500)));
    }

    #[test]
    fn db_auto_detection() {
        // Force init and check if databases were found
        let global = current();
        eprintln!(
            "City DB loaded: {}, ASN DB loaded: {}",
            global.city.is_some(),
            global.asn.is_some()
        );
    }
}
