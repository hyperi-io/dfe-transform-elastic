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
    let severity = r#"{"params":null,"known":[{"CaseInsensitiveLadder":{"subject":"level","arms":[{"literals":["low","info"],"target":"severity","value":21}],"passthrough":"severity"}}]}"#;
    let join = r#"{"params":null,"known":[{"JoinOptional":{"first":"a","second":"b","target":"out","joined":["First",{"Literal":" ("},"Second",{"Literal":")"}]}}]}"#;
    let contained = r#"{"params":{"FirstContainedMember":{"subjects":[["absent",false],["os",true]],"list":"names","target":"type","tail":[[["centos","rhel"],"linux"]],"renamed":[["mac","macos"]]}},"known":[]}"#;
    let reversible = r#"{"params":{"ReversibleLookup":{"source":"t","forward":"number","reverse":[["number",true],["t",false]]}},"known":[]}"#;
    let row_columns = r#"{"params":{"RowColumns":{"key":"act","columns":[["event.kind","kind"],["event.type","type"]],"tail":{"statements":[],"whole":false},"removes":["act"]}},"known":[]}"#;
    let scale = r#"{"params":{"Scale":{"source":"took","target":"event.duration","factor":"ns","end":{"start":"start","target":"end"}}},"known":[]}"#;
    let rounded = r#"{"params":{"Scale":{"source":"took","target":"took","factor":"ns","end":null}},"known":[]}"#;
    let merge = r#"{"params":{"LookupMerge":{"literals":{"statements":[],"whole":false},"keys":[["code","None"],["result","Lower"]],"fallback":null,"target":"event","routes":[["name",{"At":"rule.name"}],["group",{"Under":"user"}],["type",{"Collect":{"seed":["info"],"target":"event.type"}}]],"absent":[["event.outcome","unknown"]]}},"known":[]}"#;
    let columns = r#"{"params":{"LookupColumns":{"table":"map","key":["sub","None"],"columns":[{"column":"action","target":"event.action","appends":false},{"column":"type","target":"event.type","appends":true}],"fallback":"event.action"}},"known":[]}"#;
    let flow = r#"{"params":null,"known":[{"FlowDuration":{"source":"took","arms":{"Test":{"guard":[[{"Compare":{"path":"start","wanted":"Null","negated":false,"lowered":false}}]],"holds":{"Writes":[["event.duration","Nanos"],["event.end","Anchor"],["event.start","Before"]]},"fails":{"Writes":[["event.end","After"]]}}}}}]}"#;
    let row_lookup = r#"{"params":null,"known":[{"RowLookupWithFallback":{"table":"zones","key":"abbr","subject":"tz","value_col":"offset","target":"zone","fallbacks":[{"path":"tz","present":true,"target":"zone","value":{"Field":"tz"}}],"default":{"target":"zone","literal":"UTC","guards":["tz"]}}}]}"#;
    let concat = r#"{"params":null,"known":[{"ConcatMessage":{"target":"message","fallback":"nothing","locals":{"who":["user","host"],"what":["action"]},"parts":[{"Local":"who"},{"Literal":" did "},{"Local":"what"}]}}]}"#;
    let decide = r#"{"params":null,"known":[{"FlattenedDuplicates":"Decide"}]}"#;
    let rendered = r#"{"params":null,"known":[{"FlattenedDuplicates":{"Copy":[{"source":"raw","target":"t.x","flattened":"t.flattened.x"}]}}]}"#;
    let framework = r#"{"params":{"FrameworkPreference":[{"path":"ids","prefixes":[["TA","mitre"]],"lists":[["known","falcon"]]}]},"known":[]}"#;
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
            "indexed lookup names an index that is not a number",
            lookup,
            json!({"levels": ["low", "high"]}),
            json!({"n": "two"}),
            Some(json!({"n": "two", "error": {"message": ["field [n] is not a number"]}})),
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
            "category with no policies in it",
            category,
            Value::Null,
            json!({"p": {"category": null, "policies": null}}),
            Some(json!({"p": {"category": null, "policies": null}, "category": "Other"})),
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
            json!({"rdata": "a.example.\t300\tIN\ta\t192.0.2.1\textra\n\n"}),
            Some(json!({
                "rdata": "a.example.\t300\tIN\ta\t192.0.2.1\textra\n\n",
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
            "a long multiplied past its range wraps",
            r#"{"params":null,"known":[{"PlainAssignments":{"statements":[{"Literal":{"Set":{"path":"n","value":{"Scaled":{"path":"n","factor":1000000,"divide":false}}}}}],"whole":false}}]}"#,
            Value::Null,
            json!({"n": 10_000_000_000_000_i64}),
            Some(json!({"n": -8_446_744_073_709_551_616_i64})),
        ),
        (
            "literal sentinels, nulls, empties and odd keys pruned one level deep",
            r#"{"params":null,"known":[{"SentinelRemovalLiteral":{"paths":["a","a.deep"],"sentinels":["-"],"drops_null":true,"drops_odd_keys":true,"empty":{"nulls":false,"empty_strings":true,"empty_collections":false}}}]}"#,
            Value::Null,
            json!({"a": {"x": "-", "y": null, "z": "", "o d": 1, "deep": {"x": "-", "k": {"x": "-"}}}}),
            Some(json!({"a": {"deep": {"k": {"x": "-"}}}})),
        ),
        (
            "a case-insensitive arm writes its number",
            severity,
            Value::Null,
            json!({"level": "INFO"}),
            Some(json!({"level": "INFO", "severity": 21})),
        ),
        (
            "a value no arm names passes through",
            severity,
            Value::Null,
            json!({"level": "Odd"}),
            Some(json!({"level": "Odd", "severity": "Odd"})),
        ),
        (
            "a collecting arm with two matches writes a list",
            r#"{"params":null,"known":[{"CollectingLadder":{"subject":"d","target":"out","arms":[["0","one"],["2",["one","two"]],["3",null]]}}]}"#,
            Value::Null,
            json!({"d": 2}),
            Some(json!({"d": 2, "out": ["one", "two"]})),
        ),
        (
            "both fields joined",
            join,
            Value::Null,
            json!({"a": "x", "b": "y"}),
            Some(json!({"a": "x", "b": "y", "out": "x (y)"})),
        ),
        (
            "the one field there is",
            join,
            Value::Null,
            json!({"b": "y"}),
            Some(json!({"b": "y", "out": "y"})),
        ),
        (
            "subtrees swap, and a kept key stays",
            r#"{"params":null,"known":[{"SwapSubtrees":{"first":"s","second":"d","kept":["user"]}}]}"#,
            Value::Null,
            json!({"s": {"ip": 1, "user": "u"}, "d": {"ip": 2}}),
            Some(json!({"s": {"ip": 2, "user": "u"}, "d": {"ip": 1}})),
        ),
        (
            "members sorted by the first test they meet",
            r#"{"params":null,"known":[{"ClassifyMembers":[{"source":"ids","arms":[[[[{"StartsWith":"svc:"}],[{"Contains":"@"},{"Not":{"Contains":"bot"}}]],"named"],[[["Never"]],"never"],[[[{"Contains":"@"}]],"later"]],"otherwise":"rest"}]}]}"#,
            Value::Null,
            json!({"ids": ["svc:a", "u@h", "bot@h", "x", 7]}),
            Some(json!({
                "ids": ["svc:a", "u@h", "bot@h", "x", 7],
                "named": ["svc:a", "u@h"], "later": ["bot@h"], "rest": ["x"]
            })),
        ),
        (
            "the keep flag comes off the deployment's setting",
            decide,
            Value::Null,
            json!({"_conf": {"retain": "none"}}),
            Some(json!({"_conf": {"retain": "none", "keep_flattened_duplicates": false}})),
        ),
        (
            "the keep flag where the setting asks for the flattened copy",
            decide,
            Value::Null,
            json!({"_conf": {"retain": "flattened"}}),
            Some(json!({"_conf": {"retain": "flattened", "keep_flattened_duplicates": true}})),
        ),
        (
            "the keep flag with no setting",
            decide,
            Value::Null,
            json!({"_conf": {}}),
            Some(json!({"_conf": {"keep_flattened_duplicates": true}})),
        ),
        (
            "an object rendered alone where the flag is not set",
            rendered,
            Value::Null,
            json!({"_conf": {"keep_flattened_duplicates": false}, "raw": {"k": 1}}),
            Some(json!({
                "_conf": {"keep_flattened_duplicates": false},
                "raw": {"k": 1},
                "t": {"x": "{k=1}"}
            })),
        ),
        (
            "an object rendered, and kept whole where the flag is set",
            rendered,
            Value::Null,
            json!({"_conf": {"keep_flattened_duplicates": true}, "raw": {"k": 1}}),
            Some(json!({
                "_conf": {"keep_flattened_duplicates": true},
                "raw": {"k": 1},
                "t": {"x": "{k=1}", "flattened": {"x": {"k": 1}}}
            })),
        ),
        (
            "parallel arrays dispatched by kind",
            r#"{"params":null,"known":[{"ParallelDispatch":{"kinds":"kinds","values":"values","rules":[{"kinds":["host"],"target":"h","appends":false},{"kinds":["net","lan"],"target":"n","appends":true}]}}]}"#,
            Value::Null,
            json!({"kinds": ["host", "host", "net", "lan", "other"], "values": ["a", "b", "c", "c"]}),
            Some(
                json!({"kinds": ["host", "host", "net", "lan", "other"], "values": ["a", "b", "c", "c"], "h": "a", "n": ["c"]}),
            ),
        ),
        (
            "fields split, trimmed and collected once each",
            r#"{"params":null,"known":[{"SplitTrimCollect":{"separator":";","seed":"to","target":"to","fields":["f","absent","g"]}}]}"#,
            Value::Null,
            json!({"to": "a", "f": "b; a", "g": ""}),
            Some(json!({"to": ["a", "b"], "f": "b; a", "g": ""})),
        ),
        (
            "the first listed member the subject contains",
            contained,
            json!({"names": ["linux", "windows"]}),
            json!({"os": "Windows 11"}),
            Some(json!({"os": "Windows 11", "type": "windows"})),
        ),
        (
            "the tail catches what the list misses",
            contained,
            json!({"names": ["linux", "windows"]}),
            json!({"os": "CentOS 9"}),
            Some(json!({"os": "CentOS 9", "type": "linux"})),
        ),
        (
            "a member the script writes under another name",
            contained,
            json!({"names": ["linux", "mac"]}),
            json!({"os": "Mac OS X"}),
            Some(json!({"os": "Mac OS X", "type": "macos"})),
        ),
        (
            "a table read by key",
            reversible,
            json!({"tcp": 6}),
            json!({"t": "tcp"}),
            Some(json!({"t": "tcp", "number": 6})),
        ),
        (
            "a table read by value",
            reversible,
            json!({"tcp": 6}),
            json!({"t": 6}),
            Some(json!({"t": "tcp", "number": "6"})),
        ),
        (
            "a row's columns written, then the key removed",
            row_columns,
            json!({"allow": {"kind": "event", "type": ["info"]}}),
            json!({"act": "allow"}),
            Some(json!({"event": {"kind": "event", "type": ["info"]}})),
        ),
        (
            "a row holding none of the columns declines",
            row_columns,
            json!({"allow": {"other": 1}}),
            json!({"act": "allow"}),
            None,
        ),
        (
            "a row's list columns united into the event's",
            r#"{"params":{"AddUniqueRow":{"subject":"act","columns":[["event.type","type"],["event.gone","gone"]]}},"known":[]}"#,
            json!({"login": {"type": ["start", "info"]}}),
            json!({"act": "login", "event": {"type": "info"}}),
            Some(json!({"act": "login", "event": {"type": ["info", "start"]}})),
        ),
        (
            "the preferred framework of the two found",
            framework,
            json!({"framework_preference": ["B", "A"], "mitre": "A", "falcon": "B", "known": ["malware"]}),
            json!({"ids": ["TA01", "Malware"]}),
            Some(json!({"ids": ["TA01", "Malware"], "threat": {"framework": "B"}})),
        ),
        (
            "the preferred framework, found first",
            framework,
            json!({"framework_preference": ["A", "B"], "mitre": "A", "falcon": "B", "known": ["malware"]}),
            json!({"ids": ["TA01", "Malware"]}),
            Some(json!({"ids": ["TA01", "Malware"], "threat": {"framework": "A"}})),
        ),
        (
            "a message fanned out, and its id voted on",
            r#"{"params":{"KeyedMessageTable":{"source":"m","listed":["ip"],"listed_path":"a","other_path":"b","decided":"id"}},"known":[]}"#,
            json!({
                "Ip": {"target": "ip", "id": ["1", "2"], "ecs": ["source.ip"]},
                "Port": {"target": "port", "id": ["2"]}
            }),
            json!({"m": {"Ip": "192.0.2.1", "Port": "80", "Unlisted": "x"}}),
            Some(json!({
                "m": {"Ip": "192.0.2.1", "Port": "80", "Unlisted": "x"},
                "source": {"ip": "192.0.2.1"},
                "a": {"ip": "192.0.2.1"},
                "b": {"port": "80"},
                "id": "2"
            })),
        ),
        (
            "a field scaled into another, and the end it implies",
            scale,
            json!({"ns": 1_000_000}),
            json!({"took": "1.5", "start": "2026-01-01T00:00:00Z"}),
            Some(json!({
                "took": "1.5", "start": "2026-01-01T00:00:00Z",
                "event": {"duration": 1_500_000}, "end": "2026-01-01T00:00:00.001+00:00"
            })),
        ),
        (
            "a scaled half rounds up",
            rounded,
            json!({"ns": 1}),
            json!({"took": -2.5}),
            Some(json!({"took": -2})),
        ),
        (
            "a product just short of a whole number is that number",
            rounded,
            json!({"ns": 1_000_000_000}),
            json!({"took": 1.001}),
            Some(json!({"took": 1_001_000_000})),
        ),
        (
            "text that is no number goes, and is named",
            rounded,
            json!({"ns": 1}),
            json!({"took": "soon"}),
            Some(json!({"error": {"message": ["field [took] is not a number"]}})),
        ),
        (
            "a scale without its factor declines",
            rounded,
            json!({}),
            json!({"took": 1}),
            None,
        ),
        (
            "a row two levels down merged by its routes",
            merge,
            json!({"4": {"ok": {"action": "login", "name": "n", "group": "g", "type": ["start"]}}}),
            json!({"code": 4, "result": "OK"}),
            Some(json!({
                "code": 4, "result": "OK", "rule": {"name": "n"}, "user": {"group": "g"},
                "event": {"action": "login", "type": ["info", "start"]}
            })),
        ),
        (
            "no row writes what the script writes for none",
            merge,
            json!({"4": {}}),
            json!({"code": 4, "result": "OK"}),
            Some(json!({"code": 4, "result": "OK", "event": {"outcome": "unknown"}})),
        ),
        (
            "a key the event lacks leaves it alone",
            merge,
            json!({"4": {}}),
            json!({"code": 4}),
            Some(json!({"code": 4})),
        ),
        (
            "a row's columns set and appended",
            columns,
            json!({"map": {"up": {"action": "vpn-up", "type": ["start"]}}}),
            json!({"sub": "up", "event": {"type": ["info"]}}),
            Some(json!({"sub": "up", "event": {"type": ["info", "start"], "action": "vpn-up"}})),
        ),
        (
            "a table without the row falls back to its key",
            columns,
            json!({"map": {}}),
            json!({"sub": "up"}),
            Some(json!({"sub": "up", "event": {"action": "up"}})),
        ),
        (
            "a duration counted back from the timestamp",
            flow,
            Value::Null,
            json!({"took": "1:07", "@timestamp": "2026-01-01T00:02:00Z"}),
            Some(json!({
                "took": "1:07", "@timestamp": "2026-01-01T00:02:00Z",
                "event": {
                    "duration": 67_000_000_000_i64,
                    "end": "2026-01-01T00:02:00Z", "start": "2026-01-01T00:00:53.000Z"
                }
            })),
        ),
        (
            "a duration counted on where the start is known",
            flow,
            Value::Null,
            json!({"took": "1:07.25", "@timestamp": "2026-01-01T00:02:00Z", "start": 1}),
            Some(json!({
                "took": "1:07.25", "@timestamp": "2026-01-01T00:02:00Z", "start": 1,
                "event": {"end": "2026-01-01T00:03:07.250Z"}
            })),
        ),
        (
            "the row an event table holds",
            row_lookup,
            Value::Null,
            json!({"tz": "AEST", "zones": [{"abbr": "AEST", "offset": "+10:00"}]}),
            Some(
                json!({"tz": "AEST", "zones": [{"abbr": "AEST", "offset": "+10:00"}], "zone": "+10:00"}),
            ),
        ),
        (
            "a missed row takes the fallback field",
            row_lookup,
            Value::Null,
            json!({"tz": "AEST"}),
            Some(json!({"tz": "AEST", "zone": "AEST"})),
        ),
        (
            "nothing to look up takes the default",
            row_lookup,
            Value::Null,
            json!({"a": 1}),
            Some(json!({"a": 1, "zone": "UTC"})),
        ),
        (
            "a sentence built from the first field that is set",
            concat,
            Value::Null,
            json!({"user": "", "host": "h1", "action": "login"}),
            Some(json!({"user": "", "host": "h1", "action": "login", "message": "h1 did login"})),
        ),
        (
            "a sentence with none of its fields",
            concat,
            Value::Null,
            json!({"a": 1}),
            Some(json!({"a": 1, "message": "nothing"})),
        ),
        (
            "entities sorted and listed once",
            r#"{"params":null,"known":[{"CollectEntities":{"target":"entity","sources":[{"Field":"user"},{"Members":{"list":"people","pointer":"/id"}}]}}]}"#,
            Value::Null,
            json!({"user": "b", "people": [{"id": "c"}, {"id": "a"}, {"id": "b"}, {"id": ""}]}),
            Some(json!({
                "user": "b", "people": [{"id": "c"}, {"id": "a"}, {"id": "b"}, {"id": ""}],
                "entity": ["a", "b", "c"]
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
        let plan = PainlessPlan::compiled("0", plan);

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
