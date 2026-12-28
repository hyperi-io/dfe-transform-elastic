// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! `openai`'s completion tokens, counted together.

use serde_json::Value;

use dfe_core::Event;

use super::Entry;
use crate::helpers::whole_number;

/// `openai.base.usage_tokens` over text and audio, both ways.
fn completion_tokens(event: &mut Event, _params: &Value) {
    let total = [
        "openai.completions.input_tokens",
        "openai.completions.output_tokens",
        "openai.completions.input_audio_tokens",
        "openai.completions.output_audio_tokens",
    ]
    .into_iter()
    .filter_map(|path| whole_number(event.get(path)?))
    .fold(0, i64::saturating_add);
    let _ = event.set("openai.base.usage_tokens", total);
}

/// The script equivalents this module registers.
pub const ENTRIES: &[Entry] = &[Entry {
    hash: "18e1d43881f748191dda7afea1c58374402038645dcd3d146af8e785702995fb",
    source: "openai",
    name: "completion_tokens",
    run: completion_tokens,
}];
