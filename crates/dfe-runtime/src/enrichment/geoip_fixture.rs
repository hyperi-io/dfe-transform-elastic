// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! A one-prefix MMDB written to disk, so a test loads a real database without
//! the 130 MB DB-IP download.
//!
//! Every address under `8.0.0.0/8` resolves to one record: 8 tree nodes of 24-bit
//! records, then the data section and the metadata, per the `MaxMind` DB 2.0 format.

#![allow(clippy::expect_used)]

use std::path::{Path, PathBuf};

/// Tree depth, which is also the node count of a single /8 chain.
const NODES: u32 = 8;

/// The first octet every fixture address starts with.
const OCTET: u8 = 8;

/// An address the fixtures resolve.
pub(crate) const ADDRESS: &str = "8.8.8.8";

/// A UTF-8 string. A length of 29 to 284 is a size of 29 and one byte for the rest.
fn string(text: &str) -> Vec<u8> {
    let len = u8::try_from(text.len().saturating_sub(29)).expect("under 285 bytes");
    let mut out = if text.len() < 29 {
        vec![0x40 | u8::try_from(text.len()).expect("under 29 bytes")]
    } else {
        vec![0x40 | 0x1D, len]
    };
    out.extend_from_slice(text.as_bytes());
    out
}

fn map(pairs: Vec<(&str, Vec<u8>)>) -> Vec<u8> {
    let mut out = vec![0xE0 | u8::try_from(pairs.len()).expect("a small map")];
    for (key, value) in pairs {
        out.extend(string(key));
        out.extend(value);
    }
    out
}

/// An unsigned integer of MMDB type `kind`: 5 is u16, 6 is u32, 9 is u64.
fn uint(kind: u8, value: u64) -> Vec<u8> {
    let be = value.to_be_bytes();
    let digits = &be[be.iter().take_while(|b| **b == 0).count()..];
    let len = u8::try_from(digits.len()).expect("at most eight bytes");
    // Types above 7 are extended: a zero type in the control byte, then `kind - 7`.
    let mut out = if kind > 7 {
        vec![len, kind - 7]
    } else {
        vec![(kind << 5) | len]
    };
    out.extend_from_slice(digits);
    out
}

fn write(dir: &Path, name: &str, database_type: &str, record: Vec<u8>) -> PathBuf {
    let data_pointer = NODES + 16;
    let mut file = Vec::new();
    for node in 0..NODES {
        let bit = (OCTET >> (NODES - 1 - node)) & 1;
        let onward = if node + 1 < NODES {
            node + 1
        } else {
            data_pointer
        };
        // A record equal to the node count means no data.
        let (left, right) = if bit == 0 {
            (onward, NODES)
        } else {
            (NODES, onward)
        };
        file.extend_from_slice(&left.to_be_bytes()[1..]);
        file.extend_from_slice(&right.to_be_bytes()[1..]);
    }
    file.extend_from_slice(&[0; 16]);
    file.extend(record);
    file.extend_from_slice(b"\xAB\xCD\xEFMaxMind.com");
    file.extend(map(vec![
        ("binary_format_major_version", uint(5, 2)),
        ("binary_format_minor_version", uint(5, 0)),
        ("build_epoch", uint(9, 1)),
        ("database_type", string(database_type)),
        ("description", map(vec![("en", string("test fixture"))])),
        ("ip_version", uint(5, 4)),
        ("languages", [vec![1, 4], string("en")].concat()),
        ("node_count", uint(6, u64::from(NODES))),
        ("record_size", uint(5, 24)),
    ]));
    let path = dir.join(name);
    std::fs::write(&path, file).expect("the fixture is written");
    path
}

/// A city database that puts [`ADDRESS`] in `country`.
pub(crate) fn city_db(dir: &Path, name: &str, country: &str) -> PathBuf {
    let record = map(vec![
        (
            "city",
            map(vec![("names", map(vec![("en", string("Testville"))]))]),
        ),
        ("country", map(vec![("iso_code", string(country))])),
    ]);
    write(dir, name, "Test-City", record)
}

/// An ASN database that puts [`ADDRESS`] in AS64500.
pub(crate) fn asn_db(dir: &Path, name: &str) -> PathBuf {
    let record = map(vec![
        ("autonomous_system_number", uint(6, 64500)),
        ("autonomous_system_organization", string("Test Org")),
    ]);
    write(dir, name, "Test-ASN", record)
}
