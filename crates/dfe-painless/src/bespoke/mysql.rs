// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `mysql`'s statement digest, whose text is the query.

use serde_json::Value;

use dfe_core::Event;

use super::Entry;

/// The query a statement summary is for.
fn statement_query(event: &mut Event, _params: &Value) {
    let text = event.get("mysql.performance.events_statements.digest.text");
    if let Some(text) = text.filter(|text| !text.is_null()).cloned() {
        let _ = event.set("mysql.performance.events_statements.query", text);
    }
}

/// The script equivalents this module registers.
pub const ENTRIES: &[Entry] = &[Entry {
    hash: "d20f5cf7c014a69edfa9e4d9d189efce78f0ea7d444fcf5bcc0e15cd81d1694e",
    source: "mysql",
    name: "statement_query",
    run: statement_query,
}];
