// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! A cache in front of the MMDB readers, bounded by the memory it takes.
//!
//! Ported from dfe-loader's `GeoIpEnricher`, which owns IP enrichment for the
//! platform. The two repos keep independent copies.
//!
//! Worth having because the miss path walks an MMDB B-tree and log data
//! repeats addresses heavily: a firewall talks to the same handful of
//! neighbours for hours. A source pipeline with a geoip processor often has
//! four or more, so this runs several times per event.
//!
//! The key is a parsed [`IpAddr`], never the event string it came from: a
//! 17-byte key cannot be grown by whatever a vendor decided to put in
//! `source.ip`.
//!
//! A hit hands back an `Arc`, so it costs a refcount bump rather than a deep
//! clone of the nine-field city result. The enrichers only ever read it.

use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};

use quick_cache::Weighter;
use serde_json::Value;

/// A lookup result, shared rather than copied.
pub type Fields = Arc<HashMap<String, Value>>;

/// What the cache may weigh: about 20,000 addresses in the city database.
const MAX_BYTES: u64 = 32 * 1024 * 1024;

/// What an entry costs beside its fields, and what each field costs, taken from
/// the resident memory a full cache adds.
const ENTRY_BYTES: usize = 128;
const FIELD_BYTES: usize = 256;

/// The one empty result every miss hands back.
///
/// A private address has no data in any database and is the commonest input in
/// log data, so minting an `Arc` for each would put an allocation on the path
/// this cache exists to keep free.
#[must_use]
pub fn no_fields() -> Fields {
    static EMPTY: OnceLock<Fields> = OnceLock::new();
    Arc::clone(EMPTY.get_or_init(|| Arc::new(HashMap::new())))
}

/// Which database a lookup went to. Part of the cache key, because the city
/// and ASN databases answer differently for the same address.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Database {
    /// City, country and location.
    City,
    /// Autonomous system number and organisation.
    Asn,
}

/// Hits, misses and current size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stats {
    /// Lookups answered from the cache.
    pub hits: u64,
    /// Lookups that reached a database.
    pub misses: u64,
    /// Entries currently held.
    pub size: usize,
}

/// Lookups counted since the process started.
#[derive(Debug, Default)]
struct Counts {
    hits: AtomicU64,
    misses: AtomicU64,
}

/// Weighs an entry by its fields, so one cap bounds both entries and memory.
#[derive(Clone)]
struct EntryWeight;

impl Weighter<(Database, IpAddr), Fields> for EntryWeight {
    fn weight(&self, _key: &(Database, IpAddr), fields: &Fields) -> u64 {
        (ENTRY_BYTES + fields.len() * FIELD_BYTES) as u64
    }
}

/// A bounded cache of lookup results.
pub struct Cache {
    entries: quick_cache::sync::Cache<(Database, IpAddr), Fields, EntryWeight>,
    counts: Arc<Counts>,
}

impl Default for Cache {
    fn default() -> Self {
        Self {
            // The item estimate only sets how many shards the cache is split into.
            entries: quick_cache::sync::Cache::with_weighter(16 * 1024, MAX_BYTES, EntryWeight),
            counts: Arc::default(),
        }
    }
}

impl Cache {
    /// Go on counting where `previous` is, and with it while both are in use.
    pub fn share_counts(&mut self, previous: &Self) {
        self.counts = Arc::clone(&previous.counts);
    }

    /// The cached fields for `ip` in `database`, if any.
    #[must_use]
    pub fn get(&self, database: Database, ip: IpAddr) -> Option<Fields> {
        let hit = self.entries.get(&(database, ip));
        let count = if hit.is_some() {
            &self.counts.hits
        } else {
            &self.counts.misses
        };
        count.fetch_add(1, Ordering::Relaxed);
        hit
    }

    /// Store `fields` for `ip`, evicting entries where they pass the cap.
    ///
    /// An empty result is cached too: a miss in the database is as worth
    /// remembering as a hit.
    pub fn put(&self, database: Database, ip: IpAddr, fields: Fields) {
        self.entries.insert((database, ip), fields);
    }

    /// Hits, misses and current size.
    #[must_use]
    pub fn stats(&self) -> Stats {
        Stats {
            hits: self.counts.hits.load(Ordering::Relaxed),
            misses: self.counts.misses.load(Ordering::Relaxed),
            size: self.entries.len(),
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use serde_json::json;

    fn fields(country: &str) -> Fields {
        let mut map = HashMap::new();
        map.insert("country_iso_code".to_string(), json!(country));
        Arc::new(map)
    }

    fn addr(ip: &str) -> IpAddr {
        ip.parse().expect("test address parses")
    }

    #[test]
    fn a_miss_then_a_hit() {
        let cache = Cache::default();

        assert!(cache.get(Database::City, addr("8.8.8.8")).is_none());
        cache.put(Database::City, addr("8.8.8.8"), fields("US"));
        assert_eq!(
            cache.get(Database::City, addr("8.8.8.8")),
            Some(fields("US"))
        );

        let stats = cache.stats();
        assert_eq!(stats.misses, 1);
        assert_eq!(stats.hits, 1);
        assert_eq!(stats.size, 1);
    }

    /// The two databases answer differently for the same address, so the
    /// database has to be part of the key.
    #[test]
    fn city_and_asn_do_not_share_an_entry() {
        let cache = Cache::default();
        cache.put(Database::City, addr("8.8.8.8"), fields("US"));

        assert!(cache.get(Database::Asn, addr("8.8.8.8")).is_none());
        assert!(cache.get(Database::City, addr("8.8.8.8")).is_some());
    }

    /// IPv4 and IPv6 are distinct keys, and a v4-mapped v6 address is the one
    /// place that could collide by accident.
    #[test]
    fn address_families_do_not_collide() {
        let cache = Cache::default();
        cache.put(Database::City, addr("8.8.8.8"), fields("US"));

        assert!(
            cache
                .get(Database::City, addr("2001:4860:4860::8888"))
                .is_none()
        );
        assert!(cache.get(Database::City, addr("::ffff:8.8.8.8")).is_none());
    }

    /// An address with no data is worth remembering: private ranges and
    /// unallocated space are the common case in log data.
    #[test]
    fn an_empty_result_is_cached() {
        let cache = Cache::default();
        cache.put(Database::City, addr("203.0.113.1"), no_fields());

        assert_eq!(
            cache.get(Database::City, addr("203.0.113.1")),
            Some(no_fields())
        );
        assert_eq!(cache.stats().hits, 1);
    }

    /// A hit hands back a HANDLE, not a copy. A second hit that allocated a
    /// fresh map would be the deep clone this cache was measured to be paying.
    #[test]
    fn two_hits_share_one_result() {
        let cache = Cache::default();
        cache.put(Database::City, addr("8.8.8.8"), fields("US"));

        let first = cache.get(Database::City, addr("8.8.8.8")).expect("a hit");
        let second = cache.get(Database::City, addr("8.8.8.8")).expect("a hit");
        assert!(Arc::ptr_eq(&first, &second));
    }

    #[test]
    fn a_flood_of_distinct_addresses_stays_inside_the_cap() {
        let cache = Cache::default();
        for ip in 0..100_000_u32 {
            cache.put(Database::City, IpAddr::V4(ip.into()), fields("AU"));
        }
        let weight = cache.entries.weight();
        assert!(weight <= MAX_BYTES, "{weight}");
        assert!(cache.stats().size > 10_000, "{:?}", cache.stats());
    }
}
