// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `google_secops`'s place for each address of an alert.

use serde_json::Value;

use dfe_core::Event;

use super::Entry;

/// `map_host_geo_location`: the coordinates of each address that has them.
fn host_locations(event: &mut Event, _params: &Value) {
    let locations: Vec<Value> = event
        .get_array("google_secops.alert.event.principal.ipGeoArtifact")
        .into_iter()
        .flatten()
        .filter_map(|address| address.pointer("/location/regionCoordinates"))
        .filter(|place| place.as_object().is_some_and(|place| !place.is_empty()))
        .cloned()
        .collect();
    if !locations.is_empty() {
        let _ = event.set("host.geo.location", locations);
    }
}

/// The script equivalents this module registers.
pub const ENTRIES: &[Entry] = &[Entry {
    hash: "b989f3bfa923ac4d89dee6c74d6f73f1d54476a71c14e8dd4cafaa3c087b2d61",
    source: "google_secops",
    name: "host_locations",
    run: host_locations,
}];
