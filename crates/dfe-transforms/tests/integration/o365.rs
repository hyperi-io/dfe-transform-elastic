// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! o365: what the pipeline's scripts write, for the records a shipper sends raw.

use dfe_transforms::filebeat::o365::default::Default;
use serde_json::{Value, json};

use crate::script_effects::check;

/// One audit record as a shipper sends it.
fn record(record: Value) -> Value {
    json!({ "o365audit": record })
}

#[test]
fn numbers_become_the_text_they_are_matched_and_stored_as() {
    let of = |field: &str, value: Value| record(json!({ field: value }));
    let version = "o365.audit.Version";
    let cases = vec![
        (
            "a whole number",
            of("Version", json!(1)),
            version,
            json!("1"),
        ),
        ("a double", of("Version", json!(12.0)), version, json!("12")),
        ("a fraction", of("Version", json!(1.5)), version, json!("1")),
        (
            "past a double's digits",
            of("YammerNetworkId", json!(9_007_199_254_740_993_i64)),
            "o365.audit.YammerNetworkId",
            json!("9007199254740993"),
        ),
        (
            "scientific text",
            of("FileSize", json!("1.3405E4")),
            "file.size",
            json!("13405"),
        ),
        (
            "scientific text that isn't whole",
            of("Version", json!("15e-1")),
            version,
            json!("15e-1"),
        ),
        (
            "scientific text past a double's digits",
            of("Version", json!("9.007199254740993E15")),
            version,
            json!("9007199254740993"),
        ),
        (
            "a fraction too small for a double",
            of("Version", json!("1.0000000000000000001E1")),
            version,
            json!("1.0000000000000000001E1"),
        ),
        (
            "scientific text longer than any id",
            of("Version", json!("1e999")),
            version,
            json!("1e999"),
        ),
        (
            "a word with an e",
            of("Version", json!("preview")),
            version,
            json!("preview"),
        ),
        (
            "the record type a step matches as text",
            record(json!({ "RecordType": 50, "Folders": [{ "Path": "Inbox" }] })),
            "o365.audit.ExchangeAggregatedFolders",
            json!([{ "Path": "Inbox" }]),
        ),
    ];
    check(&Default, cases);
}

#[test]
fn name_and_value_lists_become_objects() {
    let rows = json!([
        { "Name": "Kept", "Value": "a" },
        { "Name": "Twice", "Value": "a" },
        { "Name": "Twice", "Value": "b" },
        { "Name": "Dotted.name", "Value": ["a"] },
        { "Name": "Nothing", "Value": null },
        { "Name": 7, "Value": "a" },
        null,
    ]);
    let named = json!({ "Kept": "a", "Twice": "b", "Dotted.name": ["a"], "7": "a" });
    let changes = json!([
        { "Name": "Display Name", "OldValue": "a", "NewValue": "b" },
        { "Name": "Target.Id", "OldValue": "", "NewValue": "b" },
        { "Name": "Added", "OldValue": null, "NewValue": "b" },
        null,
    ]);
    let changed = json!({
        "Display_Name": { "NewValue": "b", "OldValue": "a" },
        "Target_Id": { "NewValue": "b" },
    });
    let links = json!([
        { "AlertLinkHref": "https://example.com/1" },
        { "AlertLinkHref": 7 },
        { "Title": "no address" },
        "https://example.com/2",
    ]);
    let alert = |links: Value| record(json!({ "RecordType": 40, "AlertLinks": links }));
    let modified = "o365.audit.ModifiedProperties";
    let cases = vec![
        (
            "parameters",
            record(json!({ "Parameters": rows })),
            "o365.audit.Parameters",
            named.clone(),
        ),
        (
            "extended properties",
            record(json!({ "ExtendedProperties": rows })),
            "o365.audit.ExtendedProperties",
            named,
        ),
        (
            "parameters a later step reads",
            record(json!({ "Parameters": [{ "Name": "ForwardTo", "Value": "a@example.com" }] })),
            "email.to.address",
            json!(["a@example.com"]),
        ),
        (
            "modified properties",
            record(json!({ "ModifiedProperties": changes })),
            modified,
            changed,
        ),
        (
            "no property with both values",
            record(json!({ "ModifiedProperties": [null, { "Name": "Added" }] })),
            modified,
            Value::Null,
        ),
        (
            "a list of text stays as it came",
            record(json!({ "ModifiedProperties": ["Text"] })),
            modified,
            json!(["Text"]),
        ),
        (
            "alert links",
            alert(links),
            "rule.reference",
            json!(["https://example.com/1", "https://example.com/2"]),
        ),
        (
            "no alert link with an address",
            alert(json!([{ "Title": "no address" }])),
            "rule.reference",
            Value::Null,
        ),
    ];
    check(&Default, cases);
}

#[test]
fn actions_sent_as_text_are_parsed() {
    let of = |actions: Value| record(json!({ "Actions": actions }));
    let path = "o365.audit.Actions";
    let text = r#"{"Id":2,"QueryTime":"5/14/2020 5:28:05 PM","QueryTime":"2020-05-14T17:28:05Z"}"#;
    let last = r#"{"QueryTime":"2020-05-14T17:28:05Z","QueryTime":"5/14/2020 5:28:05 AM"}"#;
    let parsed = json!({ "Id": 2, "QueryTime": "2020-05-14T17:28:05Z" });
    let apart = json!({
        "a": { "QueryTime": "5/14/2020 5:28:05 PM" }, "b": { "QueryTime": "2020-05-14T18:00:00Z" },
    });
    let cases = vec![
        (
            "a time in each of two objects",
            of(json!([apart.to_string()])),
            path,
            json!([apart]),
        ),
        (
            "an object",
            of(json!({ "Id": 1 })),
            path,
            json!([{ "Id": 1 }]),
        ),
        (
            "text beside an object",
            of(json!([text, { "Id": 1 }, 7])),
            path,
            json!([{ "Id": 1 }, parsed]),
        ),
        (
            "the time to drop at the end",
            of(json!([last])),
            path,
            json!([{ "QueryTime": "2020-05-14T17:28:05Z" }]),
        ),
        (
            "text that isn't JSON",
            of(json!(["{\"QueryTime\":\""])),
            path,
            json!(["{\"QueryTime\":\""]),
        ),
    ];
    check(&Default, cases);
}

#[test]
fn a_member_no_step_can_read_stays_and_is_named() {
    let match_of = |policies: Value| {
        record(json!({
            "RecordType": 13, "Operation": "DlpRuleMatch", "PolicyDetails": policies,
        }))
    };
    let block = json!({ "RuleId": "1", "Severity": "High", "Actions": ["BlockAccess"] });
    let (outcome, severity) = ("event.outcome", "event.severity");
    let error = |key: &str| json!([format!("can't read o365audit.{key}")]);
    let texts = json!(["ForwardTo=a@example.com", "x"]);
    let nameless = json!([{ "OldValue": "a", "NewValue": "b" }]);
    let lone = r#"{"QueryTime":"5/14/2020 5:28:05 PM"}"#;

    let mut cases = vec![
        (
            "a lone time",
            record(json!({ "Actions": [lone] })),
            "o365.audit.Actions",
            json!([{ "QueryTime": "5/14/2020 5:28:05 PM" }]),
        ),
        (
            "one policy, one rule",
            match_of(json!({ "Rules": block })),
            outcome,
            json!("failure"),
        ),
        (
            "the sender's own success",
            record(json!({
                "RecordType": 13, "Operation": "DlpRuleMatch",
                "PolicyDetails": "BlockAccess", "ResultStatus": "Succeeded",
            })),
            outcome,
            json!("success"),
        ),
        (
            "a block beside a policy as text",
            match_of(json!([{ "Rules": [block] }, "BlockAccess"])),
            outcome,
            json!("failure"),
        ),
        (
            "that block's severity",
            match_of(json!([{ "Rules": [block] }, "BlockAccess"])),
            severity,
            json!(4),
        ),
        (
            "their severity",
            match_of(json!({ "Rules": block })),
            severity,
            json!(4),
        ),
    ];
    for (key, path, held) in [
        ("Parameters", "o365.audit.Parameters", &texts),
        (
            "ExtendedProperties",
            "o365.audit.ExtendedProperties",
            &json!([{ "Name": "Kept", "Value": "a" }, "abc"]),
        ),
        (
            "ModifiedProperties",
            "o365.audit.ModifiedProperties",
            &nameless,
        ),
    ] {
        cases.push((key, record(json!({ key: held })), path, held.clone()));
        cases.push((
            key,
            record(json!({ key: held })),
            "error.message",
            error(key),
        ));
    }
    for (case, policies) in [
        ("policies as text", json!("BlockAccess")),
        ("a policy as text", json!(["BlockAccess"])),
        ("rules as text", json!([{ "Rules": "BlockAccess" }])),
        ("policies by number", json!({ "0": { "Rules": [block] } })),
        ("rules by number", json!([{ "Rules": { "0": block } }])),
        (
            "actions as an object",
            json!([{ "Rules": [{ "Actions": { "Name": "BlockAccess" } }] }]),
        ),
    ] {
        cases.push((case, match_of(policies.clone()), outcome, Value::Null));
        cases.push((case, match_of(policies.clone()), severity, Value::Null));
        cases.push((
            case,
            match_of(policies),
            "error.message",
            error("PolicyDetails"),
        ));
    }
    check(&Default, cases);
}

#[test]
fn a_platform_names_the_host_system() {
    let of = |platform: Value| record(json!({ "Platform": platform }));
    let (platform, system) = ("o365.audit.Platform", "host.os.type");
    let cases = vec![
        ("a code", of(json!(5)), platform, json!("Web Browser")),
        ("a code as text", of(json!("1")), platform, json!("Windows")),
        ("a code it doesn't list", of(json!(9)), platform, json!(9)),
        ("a listed system", of(json!(3)), system, json!("ios")),
        ("macOS", of(json!("MacOS")), system, json!("macos")),
        ("no system in the name", of(json!(5)), system, Value::Null),
        ("a number with no name", of(json!(9)), system, Value::Null),
    ];
    check(&Default, cases);
}

#[test]
fn a_policy_match_carries_its_rules_and_recipients() {
    let of = |action: &str, more: Value| {
        let mut dlp = json!({ "RecordType": 13, "Operation": action });
        if let (Value::Object(dlp), Value::Object(more)) = (&mut dlp, more) {
            dlp.extend(more);
        }
        record(dlp)
    };
    let rule = |id: &str, severity: &str, actions: Value| {
        json!({
            "RuleId": id, "RuleName": format!("rule {id}"), "Severity": severity, "Actions": actions,
        })
    };
    let two = || {
        json!([
            { "Rules": [rule("1", "High", json!(["BlockAccess"])), rule("2", "Low", json!([]))] },
            { "Rules": null },
        ])
    };
    let matched = |action: &str| of(action, json!({ "PolicyDetails": two() }));
    let mail =
        json!({ "To": ["a@example.com", "b@example.com"], "CC": "c@example.com", "BCC": [] });
    let (id, outcome, severity) = ("rule.id", "event.outcome", "event.severity");
    let cases = vec![
        ("every rule", matched("DlpRuleMatch"), id, json!(["1", "2"])),
        (
            "every rule's name",
            matched("DlpRuleMatch"),
            "rule.name",
            json!(["rule 1", "rule 2"]),
        ),
        (
            "beside the policy's own id",
            of(
                "DlpRuleMatch",
                json!({ "PolicyId": "p", "PolicyDetails": two() }),
            ),
            id,
            json!(["p", "1", "2"]),
        ),
        ("the worst", matched("DlpRuleMatch"), severity, json!(4)),
        (
            "a severity it doesn't know",
            of(
                "DlpRuleMatch",
                json!({ "PolicyDetails": [{ "Rules": [{ "RuleId": "1", "Severity": null }] }] }),
            ),
            severity,
            json!(0),
        ),
        (
            "blocked",
            matched("DlpRuleMatch"),
            outcome,
            json!("failure"),
        ),
        ("undone", matched("DlpRuleUndo"), outcome, json!("success")),
        (
            "blocked but excepted",
            of(
                "DlpRuleMatch",
                json!({ "PolicyDetails": two(), "ExceptionInfo": "business need" }),
            ),
            outcome,
            json!("success"),
        ),
        (
            "an exception on a report",
            of(
                "DlpInfo",
                json!({ "PolicyDetails": two(), "ExceptionInfo": "business need" }),
            ),
            outcome,
            json!("failure"),
        ),
        (
            "the recipients",
            of("DlpRuleMatch", json!({ "ExchangeMetaData": mail })),
            "destination.user.email",
            json!(["a@example.com", "b@example.com", "c@example.com"]),
        ),
        (
            "where they also go",
            of("DlpRuleMatch", json!({ "ExchangeMetaData": mail })),
            "email.to.address",
            json!(["a@example.com", "b@example.com", "c@example.com"]),
        ),
    ];
    check(&Default, cases);
}

#[test]
fn an_alert_carries_its_data_and_entities() {
    let data = json!({
        "etype": "User", "eid": "a@example.com", "op": null, "other": "x",
        "Entities": [
            { "Recipient": "a@example.com", "PhishConfidenceLevel": "High",
              "ThreatDetectionMethods": ["UrlReputation", "Fingerprint"] },
            { "Recipient": "b@example.com", "SenderIP": "192.0.2.1", "Subject": null,
              "ThreatDetectionMethods": "FileDetonation" },
            "text",
        ],
    });
    let alert = || record(json!({ "RecordType": 40, "Data": data.to_string() }));
    let titled = json!({ "Entities": [{ "Subject": "Invoice" }] }).to_string();
    let cases = vec![
        (
            "a subject",
            record(json!({ "RecordType": 40, "Data": titled })),
            "email.subject",
            json!(["Invoice"]),
        ),
        (
            "a known member",
            alert(),
            "o365.audit.Data.etype",
            json!("User"),
        ),
        (
            "any other member",
            alert(),
            "o365.audit.Data.other",
            Value::Null,
        ),
        (
            "the recipients",
            alert(),
            "email.to.address",
            json!(["a@example.com", "b@example.com"]),
        ),
        (
            "the recipients as related users",
            alert(),
            "related.user",
            json!(["a@example.com", "b@example.com"]),
        ),
        (
            "the sender's address",
            alert(),
            "related.ip",
            json!(["192.0.2.1"]),
        ),
        ("no subject", alert(), "email.subject", Value::Null),
        (
            "a member with no ECS field",
            alert(),
            "o365.audit.PhishConfidenceLevel",
            json!(["High"]),
        ),
        (
            "the methods as one list",
            alert(),
            "o365.audit.ThreatDetectionMethods",
            json!(["UrlReputation", "Fingerprint", "FileDetonation"]),
        ),
        ("nothing left behind", alert(), "_tmp", Value::Null),
    ];
    check(&Default, cases);
}

#[test]
fn the_rest_of_the_record_keeps_its_detail() {
    let mail = |attachments: &str| record(json!({ "Item": { "Attachments": attachments } }));
    let files = "report (v2).pdf (598b); README (12b);broken; none (xb); (5b)";
    let members = json!([{ "UPN": "a@example.com" }, { "UPN": "" }, { "Role": 1 }, "text"]);
    let kept =
        json!({ "tags": ["preserve_original_event"], "o365audit": { "Id": "1", "Kind": 2 } });
    let cases = vec![
        (
            "attachments",
            mail(files),
            "email.attachments",
            json!([
                { "file": { "name": "report (v2).pdf", "size": 598, "extension": "pdf" } },
                { "file": { "name": "README", "size": 12 } },
            ]),
        ),
        (
            "no attachment it can read",
            mail("broken"),
            "email.attachments",
            Value::Null,
        ),
        (
            "team members",
            record(json!({ "RecordType": 25, "Members": members })),
            "related.user",
            json!(["a@example.com"]),
        ),
        (
            "the record a shipper sent decoded",
            kept,
            "event.original",
            json!("{\"Id\":\"1\",\"Kind\":2}"),
        ),
    ];
    check(&Default, cases);
}
