// Project:   dfe-transform-elastic
// File:      crates/dfe-painless/tests/compiled_plans.rs
// Purpose:   Hold each plan-only runner to the plan a generated site carries
// Language:  Rust
//
// License:   BUSL-1.1
// Copyright: (c) 2026 HYPERI PTY LIMITED

//! A generated site gives these runners a plan and no script, so each row is a
//! plan as a site spells it, a document, and what the runner leaves behind.

#![allow(
    clippy::unwrap_used,
    clippy::too_many_lines,
    reason = "a test asserts by panicking, and the table holds a row a behaviour"
)]

use dfe_core::event::Event;
use dfe_painless::plan::{PainlessPlan, painless_exec_plan_params};
use dfe_painless::stats;
use serde_json::{Value, json};

/// Plan, params, document, and the document after a runner handles it. `None`
/// is a plan that declines, which leaves the document alone.
type Row = (&'static str, &'static str, Value, Value, Option<Value>);

fn rows() -> Vec<Row> {
    let copy = r#"{"params":null,"known":[{"GuardedCopy":{"literals":{"statements":[],"whole":false},"fallback":{"source":"a.b","target":"c"}}}]}"#;
    let lookup = r#"{"params":{"IndexedLookup":{"table":"levels","index":"n","offset":1,"target":"a.level"}},"known":[]}"#;
    let category = r#"{"params":null,"known":[{"AzureEventCategory":{"source":"p.category","policies":["p.policies","Policy"],"default":"Other","target":"category"}}]}"#;
    let version = r#"{"params":null,"known":[{"VersionSplit":{"source":"v","folded":true,"protocol":"name","version":"number","pads_minor":true}}]}"#;
    vec![
        (
            "guarded copy falls back to its one copy",
            copy,
            Value::Null,
            json!({"a": {"b": 1}}),
            Some(json!({"a": {"b": 1}, "c": 1})),
        ),
        (
            "guarded copy leaves a null source",
            copy,
            Value::Null,
            json!({"a": {"b": null}}),
            Some(json!({"a": {"b": null}})),
        ),
        (
            "guarded copy with no fallback declines",
            r#"{"params":null,"known":[{"GuardedCopy":{"literals":{"statements":[],"whole":false},"fallback":null}}]}"#,
            Value::Null,
            json!({"a": 1}),
            None,
        ),
        (
            "sentinels come from the named params list",
            r#"{"params":{"SentinelRemoval":{"path":"a","list":"values","sweep":null}},"known":[]}"#,
            json!({"values": ["-", null]}),
            json!({"a": {"x": "-", "y": null, "z": "kept"}}),
            Some(json!({"a": {"z": "kept"}})),
        ),
        (
            "sentinels decline without their params list",
            r#"{"params":{"SentinelRemoval":{"path":"a","list":"values","sweep":null}},"known":[]}"#,
            json!({"other": ["-"]}),
            json!({"a": {"x": "-"}}),
            None,
        ),
        (
            "indexed lookup subtracts its offset",
            lookup,
            json!({"levels": ["low", "high"]}),
            json!({"n": 2}),
            Some(json!({"n": 2, "a": {"level": "high"}})),
        ),
        (
            "indexed lookup below the offset writes nothing",
            lookup,
            json!({"levels": ["low", "high"]}),
            json!({"n": 0}),
            Some(json!({"n": 0})),
        ),
        (
            "indexed lookup declines an index that is not a number",
            lookup,
            json!({"levels": ["low", "high"]}),
            json!({"n": "two"}),
            None,
        ),
        (
            "marker replaced from the params entry",
            r#"{"params":{"Replace":{"path":"a","marker":"mark","replacement":"-"}},"known":[]}"#,
            json!({"mark": "::"}),
            json!({"a": "x::y::z"}),
            Some(json!({"a": "x-y-z"})),
        ),
        (
            "bit flags set one label a bit",
            r#"{"params":{"BitFlags":{"source":"flags","target":"labels"}},"known":[]}"#,
            json!({"one": 1, "two": "0x2", "four": 4}),
            json!({"flags": 3}),
            Some(json!({"flags": 3, "labels": {"one": true, "two": true}})),
        ),
        (
            "filetime converted in each listed field",
            r#"{"params":{"FiletimeFieldList":{"container":"a","list":"values"}},"known":[]}"#,
            json!({"values": ["t", "absent"]}),
            json!({"a": {"t": "133500000000000000", "u": "133500000000000000"}}),
            Some(json!({"a": {"t": 1_705_526_400_000_i64, "u": "133500000000000000"}})),
        ),
        (
            "value maps fold the key where the plan says so",
            r#"{"params":{"ValueMaps":{"folded":true}},"known":[]}"#,
            json!({"kind": {"map": {"host": "A"}, "target": "type"}}),
            json!({"kind": "HOST"}),
            Some(json!({"kind": "HOST", "type": "A"})),
        ),
        (
            "value maps keep the case where it does not",
            r#"{"params":{"ValueMaps":{"folded":false}},"known":[]}"#,
            json!({"kind": {"map": {"host": "A"}}}),
            json!({"kind": "HOST"}),
            Some(json!({"kind": "HOST"})),
        ),
        (
            "category named by the event wins",
            category,
            Value::Null,
            json!({"p": {"category": "Own", "policies": []}}),
            Some(json!({"p": {"category": "Own", "policies": []}, "category": "Own"})),
        ),
        (
            "category from the policies branch",
            category,
            Value::Null,
            json!({"p": {"policies": []}}),
            Some(json!({"p": {"policies": []}, "category": "Policy"})),
        ),
        (
            "category from the default",
            category,
            Value::Null,
            json!({}),
            Some(json!({"category": "Other"})),
        ),
        (
            "dots in a map's keys become underscores",
            r#"{"params":null,"known":[{"ReplaceDotsInKeys":"/a/claims"}]}"#,
            Value::Null,
            json!({"a": {"claims": {"x.y": 1, "z": 2}}}),
            Some(json!({"a": {"claims": {"x_y": 1, "z": 2}}})),
        ),
        (
            "version padded and folded",
            version,
            Value::Null,
            json!({"v": "TLSv1"}),
            Some(json!({"v": "TLSv1", "name": "tlsv", "number": "1.0"})),
        ),
        (
            "version with no digit writes nothing",
            version,
            Value::Null,
            json!({"v": "none"}),
            Some(json!({"v": "none"})),
        ),
        (
            "array keyed by position",
            r#"{"params":null,"known":[{"ArrayToIndexedObject":{"source":"rows","target":"by_index"}}]}"#,
            Value::Null,
            json!({"rows": [{"displayName": "x", "gone": null}]}),
            Some(json!({"by_index": {"0": {"display_name": "x"}}})),
        ),
        (
            "map values collected once each",
            r#"{"params":null,"known":[{"CollectMapValues":{"map":"m","leaf":"id","target":"ids"}}]}"#,
            Value::Null,
            json!({"m": {"a": {"id": "1"}, "b": {"id": "1"}, "c": {"id": ""}}}),
            Some(json!({"m": {"a": {"id": "1"}, "b": {"id": "1"}, "c": {"id": ""}}, "ids": ["1"]})),
        ),
        (
            "dns answers off the named field",
            r#"{"params":null,"known":[{"DnsRdataAnswers":"rdata"}]}"#,
            Value::Null,
            json!({"rdata": "a.example.\t300\tIN\ta\t192.0.2.1"}),
            Some(json!({
                "rdata": "a.example.\t300\tIN\ta\t192.0.2.1",
                "dns": {"answers": [
                    {"name": "a.example", "ttl": 300, "class": "IN", "type": "A", "data": "192.0.2.1"}
                ]}
            })),
        ),
        (
            "seconds scaled to nanoseconds",
            r#"{"params":null,"known":[{"DurationToNanos":"secs"}]}"#,
            Value::Null,
            json!({"secs": "3"}),
            Some(json!({"secs": "3", "event": {"duration": 3_000_000_000_i64}})),
        ),
        (
            "a query result splits into answers, addresses and hosts",
            r#"{"params":"SysmonQueryResults","known":[]}"#,
            json!({"5": "CNAME"}),
            json!({"winlog": {"event_data": {"QueryResults": "type:  5 h.example;192.0.2.1;"}}}),
            Some(json!({
                "winlog": {"event_data": {"QueryResults": "type:  5 h.example;192.0.2.1;"}},
                "dns": {"answers": [{"type": "CNAME", "data": "h.example"}], "resolved_ip": ["192.0.2.1"]},
                "related": {"hosts": ["h.example"]}
            })),
        ),
        (
            "an unread text pattern declines",
            r#"{"params":null,"known":[{"VersionSplit":null}]}"#,
            Value::Null,
            json!({"v": "TLSv1"}),
            None,
        ),
        (
            "an unread params pattern declines",
            r#"{"params":{"IndexedLookup":null},"known":[]}"#,
            json!({"levels": ["low"]}),
            json!({"n": 0}),
            None,
        ),
    ]
}

#[test]
fn a_plan_runs_without_its_script() {
    for (name, plan, params, input, expected) in rows() {
        let plan = PainlessPlan::compiled("0", plan, None);
        assert!(
            !plan.reads_text(),
            "{name}: the plan still wants the script"
        );

        let mut event = Event::new(input.clone());
        let before = stats::handled();
        painless_exec_plan_params(&mut event, &plan, &params).unwrap();

        assert_eq!(
            stats::handled() > before,
            expected.is_some(),
            "{name}: handled"
        );
        assert_eq!(event.as_value(), &expected.unwrap_or(input), "{name}");
    }
}
