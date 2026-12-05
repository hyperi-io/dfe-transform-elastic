// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! Enrichment modules: `GeoIP`, User Agent, Community ID.

pub mod community_id;
pub mod geoip;
pub mod geoip_cache;
#[cfg(test)]
mod geoip_fixture;
pub mod geoip_global;
pub mod user_agent;
