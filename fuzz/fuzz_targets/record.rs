// Project:   dfe-transform-elastic
// File:      fuzz/fuzz_targets/record.rs
// Purpose:   Fuzz target for the record body
// Language:  Rust
//
// License:   BUSL-1.1
// Copyright: (c) 2026 HYPERI PTY LIMITED

#![no_main]

#[path = "record_body.rs"]
mod record_body;

libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    record_body::record(data);
});
