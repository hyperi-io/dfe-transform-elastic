// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `osquery_manager`'s name for a live query nobody named.

use serde_json::Value;

use dfe_core::Event;

use super::Entry;

/// The longest name a query's text gives, and what a longer one ends with.
const NAME_CHARS: usize = 1024;
const CUT: char = '\u{2026}';

/// `query.name` as the query's own SQL.
fn name_from_sql(event: &mut Event, _params: &Value) {
    let Some(sql) = event.get_str("action_data.query") else {
        return;
    };
    let name = if sql.chars().nth(NAME_CHARS).is_some() {
        sql.chars().take(NAME_CHARS - 1).chain([CUT]).collect()
    } else {
        sql.to_owned()
    };
    let _ = event.set("query.name", name);
}

/// The script equivalents this module registers.
pub const ENTRIES: &[Entry] = &[Entry {
    hash: "ce59db65ac3b5e6d60a78bfa70bf4989f27155d70b1ae6e3c2b2eca28dd53f9c",
    source: "osquery_manager",
    name: "name_from_sql",
    run: name_from_sql,
}];
