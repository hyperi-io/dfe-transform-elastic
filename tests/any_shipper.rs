// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! One source's log gives the same event whoever ships it.
//!
//! Every sample under `tests/fixtures/`, and every capture where `DFE_COMPAT_CORPUS` names the
//! private corpus, is sent as an Elastic agent sends it, then as dfe-receiver and dfe-fetcher
//! deliver it, and the outputs are compared field by field.

// A test asserts by panicking, which the workspace lints ban in library code.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

#[path = "detect_corpus/loader.rs"]
mod loader;
#[path = "support/receiver_syslog.rs"]
mod receiver;

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::atomic::{self, AtomicUsize};

use dfe_transform_elastic::conf::SourceConf;
use dfe_transform_elastic::envelope::{EnvelopeSetting, Resolver};
use dfe_transform_elastic::pipeline::transform_batch_resolved;
use dfe_transform_elastic::registry::{self, Framing};
use serde_json::{Map, Value, json};

/// The committed samples: the directory, the file name's start, the module that reads them and
/// where its agent input puts a record.
const FIXTURES: [(&str, &str, &str, &str); 31] = [
    (
        "synthetic/azure",
        "activitylogs",
        "azure_activitylogs",
        "message",
    ),
    ("synthetic/azure", "auditlogs", "azure_auditlogs", "message"),
    (
        "synthetic/azure",
        "signinlogs",
        "azure_signinlogs",
        "message",
    ),
    ("synthetic/cisco_ios", "", "cisco_ios", "message"),
    ("synthetic/cisco_meraki", "", "cisco_meraki", "message"),
    ("synthetic/cisco_nexus", "", "cisco_nexus", "message"),
    ("synthetic/crowdstrike", "", "crowdstrike", "message"),
    ("synthetic/fortinet", "", "fortinet", "message"),
    ("synthetic/o365", "", "o365", "o365audit"),
    ("synthetic/okta", "", "okta", "message"),
    ("synthetic/panw", "", "panw", "message"),
    (
        "unencumbered/azure",
        "otrf-aad-audit",
        "azure_auditlogs",
        "message",
    ),
    (
        "unencumbered/azure",
        "panther-azure-audit",
        "azure_auditlogs",
        "message",
    ),
    (
        "unencumbered/azure",
        "panther-azure-monitor",
        "azure_activitylogs",
        "message",
    ),
    ("unencumbered/cisco_asa", "", "cisco_asa", "message"),
    (
        "unencumbered/cisco_umbrella",
        "",
        "cisco_umbrella",
        "message",
    ),
    ("unencumbered/o365", "", "o365", "o365audit"),
    ("unencumbered/okta", "", "okta", "message"),
    ("unencumbered/panw", "", "panw", "message"),
    ("synthetic/aws_awshealth", "", "aws_awshealth", "message"),
    (
        "synthetic/gcp_vertexai_prompt_response_logs",
        "",
        "gcp_vertexai_prompt_response_logs",
        "message",
    ),
    ("synthetic/macos_audit", "", "macos_audit", "message"),
    ("synthetic/macos_log", "", "macos_log", "message"),
    (
        "synthetic/openai_audio_speeches",
        "",
        "openai_audio_speeches",
        "message",
    ),
    (
        "synthetic/openai_audio_transcriptions",
        "",
        "openai_audio_transcriptions",
        "message",
    ),
    (
        "synthetic/openai_code_interpreter_sessions",
        "",
        "openai_code_interpreter_sessions",
        "message",
    ),
    (
        "synthetic/openai_completions",
        "",
        "openai_completions",
        "message",
    ),
    (
        "synthetic/openai_embeddings",
        "",
        "openai_embeddings",
        "message",
    ),
    ("synthetic/openai_images", "", "openai_images", "message"),
    (
        "synthetic/openai_moderations",
        "",
        "openai_moderations",
        "message",
    ),
    (
        "synthetic/openai_vector_stores",
        "",
        "openai_vector_stores",
        "message",
    ),
];

/// The other committed sample directories, each read by the module of its own name.
const SAME_NAME: [&str; 9] = [
    "cisco_ios",
    "cisco_meraki",
    "cisco_nexus",
    "crowdstrike",
    "fortinet",
    "linux_endpoint",
    "osquery_manager_result",
    "system_application",
    "system_system",
];

/// Keys a capture has beside its record: the agent's metadata and the settings.
const METADATA: [&str; 19] = [
    "@metadata",
    "@timestamp",
    "_conf",
    "_config",
    "_tmp",
    "agent",
    "cloud",
    "data_stream",
    "ecs",
    "elastic_agent",
    "event",
    "fileset",
    "host",
    "input",
    "input.type",
    "log",
    "metricset",
    "service",
    "tags",
];

/// The delivery's own fields, which each shipper fills as it does.
const DELIVERY: [&str; 9] = [
    "_org_id",
    "_source",
    "_timestamp_received",
    "agent.",
    "data_stream.namespace",
    "event.ingested",
    "input.type",
    "log.file.path",
    "log.syslog.",
];

const JSON_BYTES: &str =
    "An object has no JSON text of its own, so `message`, or an `_id` hashed from it, differs.";
const ADDED_PRI: &str =
    "A sample with no header of its own reaches a pipeline that reads one with the forwarder's.";
const WHOLE_HEADER: &str =
    "The pipeline reads the time in a whole header, which `Priority` takes off.";
const OTLP_OBJECT: &str =
    "OTLP's default mode carries a JSON line as an object, so the line's spacing is lost.";
const TRIMMED: &str = "The receiver trims a line's trailing white space.";
const NO_YEAR: &str =
    "An RFC 3164 stamp has no year, so the rebuilt line's date is read in this one.";
const REBUILT: &str = "The line is rebuilt from the receiver's split of its header, which doesn't keep the original's spelling.";
const HEADER_HOST: &str = "The pipeline reads the host the syslog header names.";
const OWN_DATASET: &str = "A receiver delivery names the data stream of the pipeline that ran, not the one the document holds.";
const OWN_MESSAGE: &str = "The record has a `message` of its own, and the pipeline reads a line there as well as a record.";
const WRAPPED_LINE: &str =
    "The record is a line wrapped in `message`, which reads as that line sent in `message`.";
const LIKE_A_TRANSPORT: &str =
    "The record's own field names are a transport's, so it is unwrapped as that transport.";
const OWN_TIME: &str =
    "With no read time written first, the pipeline moves the record's own time to `@timestamp`.";
const GRAPH_FORM: &str = "A Graph record is dressed as the Event Hub form, which the pipeline keeps where it drops the bare one.";
const AUDIT_LINE: &str =
    "The line quotes an audit record, so hyperi-agent's record of it is the Linux source's.";
const NO_LINE: &str = "An empty record has no line.";
const RAW_XML: &str = "Raw Windows XML sent in `message` has no reader, so it stays there.";
const XML_BODY: &str = "Raw Windows XML in an OpenTelemetry body is read, which the agent's line here isn't, and XML cut short is a dead letter.";
const HASHED_TIME: &str =
    "The `_id` is hashed from `@timestamp`, which OTLP writes to the nanosecond.";
const OWN_DOCUMENT: &str = "The source reads its collector's own document, so an object's fields stay at the top with no `message`.";
const NAMED_SOURCE: &str = "A macOS line is laid out by the source the delivery names, and the agent's line here names none.";

/// The sources that differ from the agent, by cause and the ways of sending them.
const DIFFERS: [(&str, &str, &str); 56] = [
    (
        XML_BODY,
        "otlp",
        "system_security windows_powershell windows_powershell_operational windows_sysmon_operational",
    ),
    (HASHED_TIME, "otlp", "mimecast_message_release_logs"),
    (
        JSON_BYTES,
        "fetched",
        "akamai_siem axonius_application axonius_compute axonius_identity axonius_network axonius_storage axonius_ticket azure_application_gateway azure_eventhub barracuda_cloudgen_firewall_log beyondinsight_password_safe_session cato_networks_audit cisco_umbrella crowdstrike crowdstrike_identity_protection_timeline elasticsearch_audit envoyproxy_log mimecast_siem_logs.v1_pipeline mimecast_siem_logs.v2_pipeline nextron_thor_thor_forwarding okta salesforce_login splunk_alert tetragon_log ti_mandiant_advantage_threat_intelligence aws_lambda_logs",
    ),
    (
        JSON_BYTES,
        "http record",
        "akamai_siem axonius_application axonius_compute axonius_identity axonius_network axonius_storage axonius_ticket azure_application_gateway azure_eventhub barracuda_cloudgen_firewall_log beyondinsight_password_safe_session cato_networks_audit cisco_umbrella crowdstrike_identity_protection_timeline elasticsearch_audit mimecast_siem_logs.v1_pipeline mimecast_siem_logs.v2_pipeline okta salesforce_login splunk_alert tetragon_log ti_mandiant_advantage_threat_intelligence",
    ),
    (
        TRIMMED,
        "syslog",
        "aws_lambda_logs awsfirehose_logs elastic_agent_elastic_agent_logs infoblox_nios_log infoblox_threat_defense_event juniper_junos_log kafka_log keycloak_log microsoft_dnsserver_analytical microsoft_sqlserver_log oracle_weblogic_admin_server pfsense_log system_security windows_applocker_msi_and_script windows_windows_defender",
    ),
    (
        NO_YEAR,
        "syslog",
        "cisco_aironet_log cisco_asa cisco_ftd iptables_log system_syslog",
    ),
    (
        REBUILT,
        "syslog",
        "aws_mq_rabbitmq_general_logs checkpoint cisco_ios cisco_ise_log citrix_adc_log citrix_waf_log claroty_ctd_event crowdstrike cyberarkpas_audit fortinet juniper_srx_log mimecast_message_release_logs panw system_auth vsphere_log",
    ),
    (HEADER_HOST, "syslog", "cisco_nexus"),
    (
        OWN_DATASET,
        "carried",
        "azure_ai_foundry_metrics azure_metrics_compute_vm azure_metrics_compute_vm_scaleset azure_metrics_container_instance azure_metrics_container_service azure_openai_metrics claude_code_events claude_cowork_events elastic_agent_elastic_agent_logs elastic_agent_status_change_logs",
    ),
    (
        OWN_MESSAGE,
        "http record",
        "aws_lambda_logs coredns_log coredns_log.json envoyproxy_log keycloak_log",
    ),
    (
        WRAPPED_LINE,
        "fetched",
        "awsfirehose_logs opencanary_events",
    ),
    (
        WRAPPED_LINE,
        "http record",
        "awsfirehose_logs opencanary_events",
    ),
    (
        LIKE_A_TRANSPORT,
        "http record",
        "darktrace_system_status_alert nextron_thor_thor_forwarding zeek_syslog",
    ),
    (OWN_TIME, "fetched", "aws_lambda_logs"),
    (OWN_TIME, "http line", "aws_lambda_logs"),
    (GRAPH_FORM, "fetched", "azure_auditlogs"),
    (GRAPH_FORM, "http record", "azure_auditlogs"),
    (NO_LINE, "http record", "crowdstrike"),
    (RAW_XML, "fetched", "windows_forwarded"),
    (RAW_XML, "http line", "windows_forwarded"),
    (RAW_XML, "syslog", "windows_forwarded"),
    (ADDED_PRI, "syslog", "pps_log zscaler_zia_alerts"),
    (HASHED_TIME, "fluent otlp", "mimecast_message_release_logs"),
    (
        LIKE_A_TRANSPORT,
        "fluent otlp",
        "nextron_thor_thor_forwarding",
    ),
    (LIKE_A_TRANSPORT, "otlp", "nextron_thor_thor_forwarding"),
    (NO_LINE, "fluent otlp", "crowdstrike"),
    (NO_LINE, "otlp", "crowdstrike"),
    (
        OTLP_OBJECT,
        "fluent otlp",
        "akamai_siem axonius_application axonius_compute axonius_identity axonius_network axonius_storage axonius_ticket azure_application_gateway azure_eventhub barracuda_cloudgen_firewall_log beyondinsight_password_safe_session cato_networks_audit cisco_umbrella crowdstrike_identity_protection_timeline elasticsearch_audit envoyproxy_log mimecast_siem_logs.v1_pipeline mimecast_siem_logs.v2_pipeline okta osquery_manager_result salesforce_login splunk_alert system_application tetragon_log ti_mandiant_advantage_threat_intelligence",
    ),
    (
        OTLP_OBJECT,
        "otlp",
        "akamai_siem axonius_application axonius_compute axonius_identity axonius_network axonius_storage axonius_ticket azure_application_gateway azure_eventhub barracuda_cloudgen_firewall_log beyondinsight_password_safe_session cato_networks_audit cisco_umbrella crowdstrike_identity_protection_timeline elasticsearch_audit envoyproxy_log mimecast_siem_logs.v1_pipeline mimecast_siem_logs.v2_pipeline okta osquery_manager_result salesforce_login splunk_alert system_application tetragon_log ti_mandiant_advantage_threat_intelligence",
    ),
    (OWN_TIME, "fluent forward", "aws_lambda_logs"),
    (OWN_TIME, "fluent http", "aws_lambda_logs"),
    (OWN_TIME, "fluent otlp", "aws_lambda_logs"),
    (OWN_TIME, "otlp", "aws_lambda_logs"),
    (AUDIT_LINE, AGENT, "cisco_ios"),
    (RAW_XML, AGENT, "windows_forwarded"),
    (RAW_XML, "fluent forward", "windows_forwarded"),
    (RAW_XML, "fluent http", "windows_forwarded"),
    (RAW_XML, "fluent otlp", "windows_forwarded"),
    (RAW_XML, "otlp", "windows_forwarded"),
    (TRIMMED, "syslog", "cef_log"),
    (WHOLE_HEADER, "syslog", "symantec_endpoint_log"),
    (WRAPPED_LINE, "fluent forward", "awsfirehose_logs"),
    (WRAPPED_LINE, "fluent http", "awsfirehose_logs"),
    (WRAPPED_LINE, "fluent otlp", "awsfirehose_logs"),
    (WRAPPED_LINE, "otlp", "awsfirehose_logs"),
    (
        XML_BODY,
        "fluent otlp",
        "system_security windows_powershell windows_powershell_operational windows_sysmon_operational",
    ),
    (
        OWN_DOCUMENT,
        "fetched",
        "aws_awshealth gcp_vertexai_prompt_response_logs osquery_manager_result system_application system_system",
    ),
    (
        OWN_DOCUMENT,
        "http record",
        "aws_awshealth gcp_vertexai_prompt_response_logs osquery_manager_result system_application system_system",
    ),
    (NAMED_SOURCE, "carried", "macos_audit macos_log"),
    (NAMED_SOURCE, "fetched", "macos_audit macos_log"),
    (NAMED_SOURCE, "fluent forward", "macos_audit macos_log"),
    (NAMED_SOURCE, "fluent http", "macos_audit macos_log"),
    (NAMED_SOURCE, "http line", "macos_audit macos_log"),
    (NAMED_SOURCE, "http record", "macos_audit macos_log"),
    (NAMED_SOURCE, "hyperi-agent", "macos_audit macos_log"),
    (NAMED_SOURCE, "syslog", "macos_audit macos_log"),
];

/// Where a delivery gives more events than the agent's, or fewer, by design.
const COUNTS_DIFFER: [(&str, &str, Ordering); 4] = [
    // `GRAPH_FORM`.
    ("azure_auditlogs", "fetched", Ordering::Greater),
    ("azure_auditlogs", "http record", Ordering::Greater),
    // `XML_BODY`.
    ("system_security", "fluent otlp", Ordering::Less),
    ("system_security", "otlp", Ordering::Less),
];

/// The module of a registered source.
fn named_in(source: &str) -> &str {
    source
        .trim_start_matches("filebeat.")
        .trim_end_matches(".default")
}

/// One event as an agent sends it, for one source.
struct Case {
    source: &'static str,
    doc: Map<String, Value>,
}

fn object(value: Value) -> Map<String, Value> {
    match value {
        Value::Object(object) => object,
        other => panic!("not an object: {other}"),
    }
}

/// The registered name of `module`'s default transform.
fn named(module: &str) -> &'static str {
    let name = format!("filebeat.{module}.default");
    registry::sources()
        .find(|source| *source == name)
        .unwrap_or_else(|| panic!("{name} is not registered"))
}

/// A case for every line of every committed sample.
fn committed() -> Vec<Case> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let mut rows: Vec<(String, &str, &str, &str)> = FIXTURES
        .iter()
        .map(|&(dir, start, module, place)| (dir.to_owned(), start, module, place))
        .collect();
    rows.extend(SAME_NAME.map(|module| (format!("unencumbered/{module}"), "", module, "message")));
    let (mut cases, mut read) = (Vec::new(), BTreeSet::new());
    for (dir, start, module, place) in rows {
        let mut files: Vec<_> = std::fs::read_dir(root.join(&dir))
            .unwrap_or_else(|e| panic!("{dir}: {e}"))
            .map(|entry| entry.expect("a directory entry").path())
            .filter(|path| {
                let name = path.file_name().expect("a file name").to_string_lossy();
                name.starts_with(start)
            })
            .collect();
        files.sort();
        assert!(!files.is_empty(), "no {start}* under {dir}");
        for file in files {
            let text = std::fs::read_to_string(&file).expect("a sample");
            read.insert(file);
            for line in text.lines().filter(|line| !line.trim().is_empty()) {
                let doc = if place == "message" {
                    json!({ "message": line })
                } else {
                    // The samples are records, some already under the input's own key.
                    match serde_json::from_str::<Value>(line) {
                        Ok(record) if record.get(place).is_some() => record,
                        Ok(record) if record.is_object() => json!({ place: record }),
                        _ => json!({ "message": line }),
                    }
                };
                cases.push(Case {
                    source: named(module),
                    doc: object(doc),
                });
            }
        }
    }
    for kind in ["synthetic", "unencumbered"] {
        for dir in std::fs::read_dir(root.join(kind)).expect("a sample tree") {
            let dir = dir.expect("a directory entry").path();
            if dir.is_dir() {
                for file in std::fs::read_dir(&dir).expect("a sample directory") {
                    let file = file.expect("a directory entry").path();
                    assert!(read.contains(&file), "{} is in no row", file.display());
                }
            }
        }
    }
    cases
}

fn captured() -> Vec<Case> {
    let documents = loader::documents().unwrap_or_default();
    let cases = documents.into_iter().filter_map(|(source, doc)| match doc {
        Value::Object(doc) => Some(Case { source, doc }),
        _ => None,
    });
    cases.collect()
}

/// The input the agent says it read with.
fn input_type(doc: &Map<String, Value>) -> Option<&Value> {
    let nested = || doc.get("input").and_then(|input| input.get("type"));
    doc.get("input.type").or_else(nested)
}

/// Where the agent's input put what was shipped, and the value: `None` for a document the agent
/// built itself.
fn shipped(doc: &Map<String, Value>) -> Option<(&str, &Value)> {
    // The journal keeps a line's header in fields of its own, so there is no line to send.
    if input_type(doc) == Some(&json!("journald")) {
        return None;
    }
    if let Some(message) = doc.get("message").filter(|m| m.is_string()) {
        return Some(("message", message));
    }
    if let Some(original) = doc.get("event").and_then(|event| event.get("original")) {
        return Some(("event.original", original));
    }
    let mut keys = doc
        .iter()
        .filter(|(key, _)| !METADATA.contains(&key.as_str()));
    match (keys.next(), keys.next()) {
        (Some((key, value)), None)
            if ["json", "o365audit", "response", "zoom", "doppler"].contains(&key.as_str()) =>
        {
            Some((key.as_str(), value))
        }
        _ => None,
    }
}

/// `doc` with the stamps dfe-receiver writes on it.
fn received(mut doc: Map<String, Value>, source: &str) -> Value {
    doc.insert("_source".into(), json!(source));
    doc.insert("_org_id".into(), json!("acme"));
    doc.insert("_timestamp_received".into(), json!(1_771_459_200_000_u64));
    Value::Object(doc)
}

/// The record dfe-fetcher delivers.
fn fetched(mut row: Map<String, Value>) -> Value {
    row.insert("_timestamp_fetcher".into(), json!(1_771_459_200_000_u64));
    row.insert("_source_fetcher".into(), json!("connection.unit"));
    received(row, "main")
}

/// The host a forwarder names in the header it adds.
const FORWARDER: &str = "shipper01";

/// When the agent read the record, the receive time the other shippers stamp.
const READ_AT: &str = "2026-02-19T00:00:00.000Z";

/// `line` as dfe-receiver's syslog listener delivers it. A line with no header of its own goes
/// under the one a forwarder adds.
fn forwarded(source: &str, line: &str) -> Value {
    let framing = registry::framing(source).expect("registered");
    let headed = !matches!(framing, Framing::Body | Framing::Priority) || line.starts_with('<');
    let mut record = if headed {
        receiver::record(line)
    } else {
        receiver::record(&format!("<134>{READ_AT} {FORWARDER} app: {line}"))
    };
    record["_org_id"] = json!("acme");
    record["_timestamp_received"] = json!(1_771_459_200_000_u64);
    record
}

/// `line` as dfe-receiver's OTLP listener writes it in its default `hyperdx` mode.
fn otlp(line: &str) -> Value {
    let record = object(json!({
        "Timestamp": "2026-02-19 00:00:00.000000000",
        "ObservedTimestamp": "2026-02-19 00:00:00.000000000",
        "TraceId": "",
        "SpanId": "",
        "SeverityText": "",
        "SeverityNumber": 0,
        "Body": line,
        "ServiceName": "",
        "LogAttributes": {},
        "ResourceAttributes": {},
        "ScopeName": "",
        "ScopeVersion": "",
    }));
    received(record, "otlp")
}

/// The file an agent tailed.
const TAILED: &str = "/var/log/app.log";

/// The form of a line hyperi-agent tailed.
const AGENT: &str = "hyperi-agent";

/// What hyperi-agent adds to a line it tailed.
const AGENTS_OWN: [&str; 4] = ["event.created", "event.id", "hyperi_agent.", "log.offset"];

/// `line` as hyperi-agent's file source sends it over HTTPS.
fn agent_line(line: &str) -> Value {
    let record = object(json!({
        "id": "0193", "time": READ_AT, "collected": READ_AT,
        "agent": { "id": "a1", "version": "0.5.1" },
        "source": { "type": "file", "name": "app" },
        "event": { "message": line, "path": TAILED, "offset": 0 },
    }));
    received(record, "main")
}

/// The same with nothing of the receiver's, as its generic OTLP mode leaves it.
fn agent_line_bare(line: &str) -> Value {
    let mut record = agent_line(line);
    if let Some(keys) = record.as_object_mut() {
        keys.retain(|key, _| !key.starts_with('_') || key == "_org_id");
    }
    record
}

/// The same over syslog, where the record is the JSON text of the message.
fn agent_line_syslog(line: &str) -> Value {
    json!({
        "_source": "syslog", "_org_id": "acme", "_timestamp_received": 1_771_459_200_000_u64,
        "appname": "hyperi-agent", "hostname": "web1", "message": agent_line_bare(line).to_string(),
    })
}

/// Fluent Bit's tail of `line` as dfe-receiver writes a Forward entry: `tag`, `timestamp` and
/// `_source` over the record.
fn fluent_forward(line: &str) -> Value {
    let record = object(json!({ "log": line, "tag": "app.log", "timestamp": 1_771_459_200.0 }));
    received(record, "fluent")
}

/// One record of Fluent Bit's HTTP output, which dfe-receiver takes as sent.
fn fluent_http(line: &str) -> Value {
    received(
        object(json!({ "date": 1_771_459_200.0, "log": line })),
        "main",
    )
}

/// Fluent Bit's OpenTelemetry output, which sends the line as the body and no observed time.
fn fluent_otlp(line: &str) -> Value {
    let mut record = otlp(line);
    record["ObservedTimestamp"] = json!("");
    record
}

/// The read time a shipper sent goes out as `@timestamp` where nothing else writes one, and a
/// sender's own `_read_at` is neither read as a time nor sent on.
#[test]
fn a_shippers_read_time_goes_out_as_the_time_alone() {
    const SENT: &str = "2099-01-01T00:00:00.000Z";
    let conf = SourceConf::default();
    let endpoint = "filebeat.linux_endpoint.default";
    let unread = json!({ "log": "no audit record", "date": 1_771_459_200.0, "_read_at": SENT });
    let out = run(endpoint, &conf, unread);
    assert_eq!(out[0].get("_read_at"), None);
    assert_eq!(out[0]["@timestamp"], "2026-02-19T00:00:00.000Z");

    for sent in [json!(SENT), json!({ "x": 1 }), Value::Null] {
        let held = object(json!({ "message": "no audit record", "_read_at": sent }));
        let record = received(held, "main");
        let out = run("filebeat.github_audit.default", &conf, record);
        assert_eq!(out[0].get("_read_at"), None, "{sent}");
        assert_ne!(out[0].get("@timestamp"), Some(&json!(SENT)), "{sent}");
    }
}

#[test]
fn a_bare_system_line_is_parsed_as_a_files_line() {
    let line = "Jan  2 03:04:05 web1 sshd[12]: hello";
    for record in [json!({ "message": line }), json!({ "log": line })] {
        let out = run(
            "filebeat.system_syslog.default",
            &SourceConf::default(),
            record,
        );
        assert_eq!(out[0]["process"]["name"], "sshd");
    }
}

#[test]
fn a_line_no_pattern_matches_stays_wherever_it_was_put_to_be_read() {
    let conf = SourceConf::default();
    let line = "zzqx an invented line zzqx";
    let source = "filebeat.o365_metrics_mailbox_usage_detail.default";
    let out = run(
        source,
        &conf,
        received(object(json!({ "message": line })), "main"),
    );
    assert_eq!(out[0]["event"]["original"], line, "{}", out[0]);
}

/// A line the receiver split, left in `_raw` or had moved for the pipeline is still on the event.
#[test]
fn a_line_stays_however_the_receiver_hands_it_on() {
    let epoch = "1970-01-01T00:00:00Z boot started";
    let auth0 = r#"{"unexpected":"line"}"#;
    let sd = r#"<134>1 2026-02-19T00:00:00Z edge app 42 ID47 [meta@32473 ticket="X42"]"#;
    let mut header_only = syslog_split("app", "");
    header_only["_raw"] = json!(sd);
    for (module, record, line) in [
        (
            "snort_log",
            json!({"_source": "syslog", "_raw": "<165>a full line"}),
            "<165>a full line",
        ),
        ("snort_log", json!({"_signal": "log", "body": epoch}), epoch),
        (
            "auth0_logs",
            received(object(json!({"message": auth0})), "main"),
            auth0,
        ),
        ("cef_log", header_only, sd),
    ] {
        let source = format!("filebeat.{module}.default");
        let out = run(&source, &SourceConf::default(), record);
        let held = [&out[0]["message"], &out[0]["event"]["original"]];
        assert!(
            held.iter().any(|held| **held == json!(line)),
            "{module}: {}",
            out[0]
        );
    }
}

/// Snort's syslog alert, split by the receiver, parses as the whole line does.
#[test]
fn a_split_snort_alert_is_read_behind_its_header() {
    let alert = "[1:1000001:1] Test [Classification: Test] [Priority: 1] {TCP} \
                 192.0.2.1:1234 -> 192.0.2.2:80";
    let out = run(
        "filebeat.snort_log.default",
        &SourceConf::default(),
        syslog_split("snort", alert),
    );
    assert_eq!(out[0]["source"]["ip"], "192.0.2.1", "{}", out[0]);
}

/// A syslog line as dfe-receiver splits it, tagged `app`.
fn syslog_split(app: &str, body: &str) -> Value {
    json!({
        "_source": "syslog", "hostname": "ids01", "appname": app, "procid": "42",
        "facility": "local0", "severity": "info", "timestamp": "2026-03-12T03:04:05+00:00",
        "message": body,
    })
}

/// An Elasticsearch JSON log record posted as its own object is the line its file holds.
#[test]
fn an_elasticsearch_record_is_its_own_line() {
    let line = json!({
        "@timestamp": "2026-02-19T00:00:00.000Z", "log.level": "INFO", "message": "started",
        "ecs.version": "1.2.0", "event.dataset": "elasticsearch.server",
    });
    let conf = SourceConf::default();
    let source = "filebeat.elasticsearch_server.default";
    let wrapped = run(
        source,
        &conf,
        json!({ "message": line.to_string(), "_source": "main" }),
    );
    let posted = run(source, &conf, received(object(line), "main"));
    assert_eq!(posted.len(), 1, "{posted:?}");
    assert_eq!(wrapped.len(), 1, "{wrapped:?}");
    assert_eq!(posted[0]["log"]["level"], wrapped[0]["log"]["level"]);
}

/// The events `source` makes of `event`.
fn run(source: &str, conf: &SourceConf, event: Value) -> Vec<Value> {
    outcome(source, conf, event).0
}

/// The events `source` makes of `event`, and how many records it failed.
fn outcome(source: &str, conf: &SourceConf, event: Value) -> (Vec<Value>, usize) {
    let transform = registry::lookup(source).expect("registered");
    let framing = registry::framing(source).expect("registered");
    let dataset = registry::dataset(source).expect("registered");
    let resolver = Resolver::new(EnvelopeSetting::Auto, framing, dataset);
    let event = dfe_runtime::Event::new(event);
    let (out, outcome, _) = transform_batch_resolved(transform, &resolver, conf, vec![event]);
    let out = out.iter().map(|event| event.as_value().clone()).collect();
    (out, outcome.errored)
}

fn leaves(prefix: &str, value: &Value, out: &mut BTreeMap<String, Value>) {
    match value {
        Value::Object(map) => {
            for (key, child) in map {
                leaves(&format!("{prefix}{key}."), child, out);
            }
        }
        leaf => {
            out.insert(prefix.trim_end_matches('.').to_owned(), leaf.clone());
        }
    }
}

/// `value` without the forwarder's own name, which only its header holds.
fn unforwarded(value: Option<&Value>) -> Option<Value> {
    match value? {
        Value::String(host) if host == FORWARDER => None,
        Value::Array(items) => {
            let kept: Vec<Value> = items
                .iter()
                .filter(|item| *item != FORWARDER)
                .cloned()
                .collect();
            // An array that was empty as sent is no header's doing.
            (!kept.is_empty() || items.is_empty()).then_some(Value::Array(kept))
        }
        other => Some(other.clone()),
    }
}

fn instant(value: Option<&Value>) -> Option<jiff::Timestamp> {
    value?.as_str()?.parse().ok()
}

/// A date and time with no zone, read as UTC, which is how some products write theirs.
fn civil(text: &str) -> Option<jiff::Timestamp> {
    let held: jiff::civil::DateTime = text.parse().ok()?;
    jiff::tz::TimeZone::UTC.to_timestamp(held).ok()
}

/// Whether `value` holds the time `own` anywhere, as text or as epoch seconds or milliseconds.
fn names(value: &Value, own: jiff::Timestamp) -> bool {
    match value {
        Value::Object(fields) => fields.values().any(|child| names(child, own)),
        Value::Array(items) => items.iter().any(|child| names(child, own)),
        // A line of JSON holds its times as its own values do.
        Value::String(text) => {
            text.parse().ok().or_else(|| civil(text)) == Some(own)
                || serde_json::from_str::<Map<String, Value>>(text)
                    .is_ok_and(|held| held.values().any(|child| names(child, own)))
        }
        Value::Number(number) => number.as_f64().is_some_and(|number| {
            let own = own.as_duration().as_secs_f64();
            [number, number / 1000.0]
                .iter()
                .any(|held| (held - own).abs() < 0.001)
        }),
        _ => false,
    }
}

/// The paths where `got` isn't `want`, with both values, leaving out the delivery's own fields.
/// `sent` is what the other shipper delivered, with the time its wrapper names.
fn differences(
    want: &[Value],
    got: &[Value],
    sent: &Value,
    form: &str,
) -> BTreeMap<String, String> {
    if want.len() != got.len() {
        let counts = format!("{} events not {}", got.len(), want.len());
        return BTreeMap::from([("events".to_owned(), counts)]);
    }
    let read_at = instant(Some(&json!(READ_AT)));
    let wrapped_at = instant(sent.get("timestamp"));
    let mut found = BTreeMap::new();
    for (want, got) in want.iter().zip(got) {
        let (mut left, mut right) = (BTreeMap::new(), BTreeMap::new());
        leaves("", want, &mut left);
        leaves("", got, &mut right);
        let paths: BTreeSet<&String> = left.keys().chain(right.keys()).collect();
        for path in paths {
            let a = left.get(path);
            let b = match form {
                "syslog" => unforwarded(right.get(path)),
                _ => right.get(path).cloned(),
            };
            let same = a == b.as_ref()
                || DELIVERY.iter().any(|ours| path.starts_with(ours))
                // The header's time, where the pipeline takes it from the wrapper.
                || (instant(a).is_some()
                    && (instant(a) == instant(b.as_ref())
                        || (instant(a) == read_at
                            && instant(b.as_ref()).is_some()
                            && instant(b.as_ref()) == wrapped_at)))
                // The record's own time, where the agent's is only when it read it.
                || (path == "@timestamp"
                    && instant(a) == read_at
                    && instant(b.as_ref()).is_some_and(|own| names(sent, own)))
                // The host in the syslog header, which the line never had.
                || (path == "host.hostname" && a.is_none() && form == "syslog")
                // When a collector read the line, which the agent's event need not name.
                || (path == "event.created" && a.is_none() && form == "otlp" && instant(b.as_ref()) == read_at)
                // What the agent says of the line and its host.
                || (form == AGENT && a.is_none() && AGENTS_OWN.iter().any(|ours| path.starts_with(ours)))
                // The Forward protocol's own tag, which dfe-receiver writes beside the record.
                || (path == "tag" && a.is_none() && form == "fluent forward");
            if !same {
                let show =
                    |v: Option<&Value>| v.map_or_else(|| "none".to_owned(), Value::to_string);
                let both = format!("{:.90} not {:.90}", show(b.as_ref()), show(a));
                found.insert(path.clone(), both);
            }
        }
    }
    found
}

/// The agent's event and each other shipper's delivery of the same thing.
fn deliveries(case: &Case) -> Vec<(&'static str, Value, Value)> {
    let source = case.source;
    let dataset = registry::dataset(source).expect("registered");
    let mut doc = case.doc.clone();
    doc.remove("_conf");

    let labels = json!({ "type": "logs", "dataset": dataset, "namespace": "default" });
    // What every agent stamps, where the sample or capture doesn't have it.
    let mut whole = doc.clone();
    for (key, value) in [
        ("@timestamp", json!(READ_AT)),
        ("agent", json!({ "type": "filebeat" })),
        ("input", json!({ "type": "log" })),
        ("data_stream", labels.clone()),
    ] {
        whole.entry(key).or_insert(value);
    }
    if let Some(held) = whole.get_mut("data_stream").and_then(Value::as_object_mut) {
        for (key, value) in object(labels.clone()) {
            held.entry(key).or_insert(value);
        }
    }
    let agent = Value::Object(whole.clone());
    let carried = received(whole, "main");
    let mut found = vec![("carried", agent, carried)];

    // Only a string or an object is one line a shipper can send.
    let line_like = |value: &Value| value.is_string() || value.is_object();
    let Some((place, value)) = shipped(&doc).filter(|(_, value)| line_like(value)) else {
        return found;
    };
    let input = input_type(&doc).cloned();
    let mut bare = object(json!({
        "@timestamp": READ_AT,
        "agent": { "type": "filebeat" },
        "input": { "type": input.unwrap_or_else(|| json!("log")) },
        "data_stream": labels,
    }));
    match place.split_once('.') {
        Some((parent, child)) => bare.insert(parent.into(), json!({ child: value })),
        None => bare.insert(place.into(), value.clone()),
    };
    let bare = Value::Object(bare);

    let line = value
        .as_str()
        .map_or_else(|| value.to_string(), str::to_owned);
    let record = match value {
        Value::Object(record) => Some(record.clone()),
        _ => serde_json::from_str::<Map<String, Value>>(&line).ok(),
    };

    found.push(("syslog", bare.clone(), forwarded(source, &line)));
    let posted = received(object(json!({ "message": line })), "main");
    found.push(("http line", bare.clone(), posted));
    found.push(("otlp", bare.clone(), otlp(&line)));
    // An agent that tails a file says which, and some pipelines read it.
    let mut tailed = bare.clone();
    tailed["agent"]["id"] = json!("a1");
    tailed["log"]["file"]["path"] = json!(TAILED);
    found.push((AGENT, tailed.clone(), agent_line(&line)));
    found.push((AGENT, tailed.clone(), agent_line_bare(&line)));
    found.push((AGENT, tailed, agent_line_syslog(&line)));
    found.push(("fluent forward", bare.clone(), fluent_forward(&line)));
    found.push(("fluent http", bare.clone(), fluent_http(&line)));
    found.push(("fluent otlp", bare.clone(), fluent_otlp(&line)));
    if let Some(record) = record {
        found.push((
            "http record",
            bare.clone(),
            received(record.clone(), "main"),
        ));
        found.push(("fetched", bare, fetched(record)));
    } else {
        let row = object(json!({
            "_dfe_fetcher_raw_line": line,
            "_dfe_fetcher_parse_error": "not JSON",
        }));
        found.push(("fetched", bare, fetched(row)));
    }
    found
}

/// Each source and way of sending it.
type Rows = BTreeMap<(&'static str, &'static str), Row>;

/// What came of one source sent one way.
#[derive(Default)]
struct Row {
    sent: usize,
    differ: usize,
    first: BTreeMap<String, String>,
    /// The first sample with more events, one with fewer, and one with other failures alone.
    counts: BTreeMap<Ordering, String>,
}

/// Compare every delivery of one case.
fn compare_one(case: &Case, rows: &mut Rows) {
    let conf = case.doc.get("_conf").and_then(Value::as_object);
    let conf = conf.map_or_else(SourceConf::default, SourceConf::new);
    for (form, agent, other) in deliveries(case) {
        let (want, want_failed) = outcome(case.source, &conf, agent.clone());
        let (got, got_failed) = outcome(case.source, &conf, other.clone());
        let count = (want.len(), want_failed) != (got.len(), got_failed);
        let mut differ = differences(&want, &got, &other, form);
        if !differ.is_empty() {
            // A field the pipeline takes off the clock differs between two runs.
            std::thread::sleep(std::time::Duration::from_millis(2));
            let again = run(case.source, &conf, agent);
            let clock = differences(&want, &again, &other, form);
            // A field the delivery lacks is no drift of the clock.
            differ.retain(|path, both| !clock.contains_key(path) || both.starts_with("none not"));
        }
        let row = rows.entry((case.source, form)).or_default();
        row.sent += 1;
        if count {
            let (got, want) = (got.len(), want.len());
            row.counts.entry(got.cmp(&want)).or_insert_with(|| {
                format!("{got} events and {got_failed} failed, not {want} and {want_failed}")
            });
        }
        if !differ.is_empty() {
            row.differ += 1;
            if row.first.is_empty() {
                row.first = differ;
            }
        }
    }
}

/// Compare every case, one worker a core. The largest pipelines recurse past a
/// test thread's stack in a debug build.
fn compare(cases: &[Case]) -> Rows {
    let next = AtomicUsize::new(0);
    // Each worker reserves a large stack, so a wide host gets no more than this many.
    let workers = std::thread::available_parallelism().map_or(1, |cores| cores.get().min(8));
    let mut rows = Rows::new();
    std::thread::scope(|scope| {
        let handles: Vec<_> = (0..workers)
            .map(|_| {
                std::thread::Builder::new()
                    .stack_size(256 << 20)
                    .spawn_scoped(scope, || {
                        let mut mine = Rows::new();
                        while let Some(case) =
                            cases.get(next.fetch_add(1, atomic::Ordering::Relaxed))
                        {
                            compare_one(case, &mut mine);
                        }
                        mine
                    })
                    .expect("spawns")
            })
            .collect();
        for handle in handles {
            for (key, part) in handle.join().expect("the comparison ran") {
                let row = rows.entry(key).or_default();
                row.sent += part.sent;
                row.differ += part.differ;
                for (order, count) in part.counts {
                    row.counts.entry(order).or_insert(count);
                }
                if row.first.is_empty() {
                    row.first = part.first;
                }
            }
        }
    });
    rows
}

/// Sources and ways of sending them.
type Listed = BTreeSet<(&'static str, &'static str)>;

/// Every source and way of sending it that [`DIFFERS`] names.
fn listed() -> Listed {
    let mut listed = BTreeSet::new();
    for (_, forms, names) in DIFFERS {
        for (form, name) in forms
            .split('|')
            .flat_map(|form| names.split(' ').map(move |n| (form, n)))
        {
            let full = format!("filebeat.{name}");
            let default = format!("{full}.default");
            let source = registry::sources()
                .find(|source| *source == full || *source == default)
                .unwrap_or_else(|| panic!("{name} is not registered"));
            listed.insert((source, form));
        }
    }
    listed
}

#[test]
fn every_shipper_gives_the_agents_event() {
    let mut cases = committed();
    let sampled: BTreeSet<_> = cases.iter().map(|case| case.source).collect();
    let captures = captured();
    let corpus = !captures.is_empty();
    // A partial corpus answers only for the sources it holds.
    let captured_sources: BTreeSet<_> = captures.iter().map(|case| case.source).collect();
    cases.extend(captures);
    let proven: BTreeSet<_> = cases.iter().map(|case| case.source).collect();
    println!(
        "sources: {}, committed samples: {}, samples or captures: {}",
        registry::sources().count(),
        sampled.len(),
        proven.len()
    );

    let listed = listed();
    let rows = compare(&cases);
    let mut unlisted = Vec::new();
    for (key, row) in &rows {
        if row.differ > 0 && !listed.contains(key) {
            let first: BTreeMap<_, _> = row.first.iter().take(5).collect();
            unlisted.push(format!(
                "{} {}: {}/{} {first:?}",
                key.0, key.1, row.differ, row.sent
            ));
        }
    }
    assert!(unlisted.is_empty(), "differ: {unlisted:#?}");
    let counts: Vec<_> = rows
        .iter()
        .flat_map(|(key, row)| {
            row.counts
                .iter()
                .map(move |(order, count)| (key, order, count))
        })
        .filter(|(key, order, _)| !COUNTS_DIFFER.contains(&(named_in(key.0), key.1, **order)))
        .collect();
    assert!(counts.is_empty(), "counts: {counts:#?}");
    // Only the whole corpus sends every listed source the event that differs.
    if corpus {
        let same: Vec<_> = listed
            .iter()
            .filter(|key| captured_sources.contains(&key.0))
            .filter(|key| rows.get(*key).is_none_or(|row| row.differ == 0))
            .collect();
        assert!(same.is_empty(), "listed but the same: {same:?}");
    }
}

/// A made-up line of each product that writes no syslog header of its own.
const HEADERLESS: [(&str, &str); 6] = [
    (
        "cef_log",
        "CEF:0|Invented|Gateway|1.0|100|File opened|3|src=192.0.2.10 act=open",
    ),
    (
        "cyberark_pta_events",
        "CEF:0|CyberArk|PTA|14.2|1|Suspected credentials theft|8|suser=alice duser=bob",
    ),
    (
        "snort_log",
        "01/02-03:04:05.000006 ,1,1000001,0,\"Invented rule\",TCP,192.0.2.12,1000,192.0.2.13,2000,00:00:5E:00:53:01,00:00:5E:00:53:02,0x3C,***AP***,0x1,0x2,,0x200,64,0,1,40,40,0,,,,,",
    ),
    (
        "sophos_xg",
        "device=\"SFW\" date=2026-01-02 time=03:04:05 timezone=\"UTC\" device_name=\"fw1\" device_id=F1 log_id=010101600001 log_type=\"Firewall\" log_component=\"Firewall Rule\" log_subtype=\"Allowed\" src_ip=192.0.2.14 dst_ip=192.0.2.15",
    ),
    (
        "symantec_endpoint_log",
        "Site: Site1,Server: server1,Domain: domain1,Admin: alice,Administrator log on succeeded",
    ),
    (
        "trendmicro_deep_security",
        "CEF:0|Trend Micro|Deep Security Manager|12.0|600|User Signed In|3|src=192.0.2.16 suser=alice target=bob msg=signed in",
    ),
];

#[test]
fn a_forwarder_header_never_reaches_a_product_that_writes_none() {
    for (module, line) in HEADERLESS {
        let source = registry::sources()
            .find(|source| *source == format!("filebeat.{module}.default"))
            .expect("registered");
        let case = Case {
            source,
            doc: object(json!({ "message": line })),
        };
        let found = deliveries(&case);
        let forwarded: Vec<_> = found
            .iter()
            .filter(|(form, ..)| *form == "syslog")
            .collect();
        assert_eq!(forwarded.len(), 1, "{module}");
        for (form, agent, sent) in forwarded {
            let conf = SourceConf::default();
            let want = run(source, &conf, agent.clone());
            let got = run(source, &conf, sent.clone());
            assert!(
                sent["message"] == line && !want.is_empty(),
                "{module}: {sent}"
            );
            let differ = differences(&want, &got, sent, form);
            assert!(differ.is_empty(), "{module}: {differ:#?}");
        }
    }
}

#[test]
fn a_field_beside_a_line_never_costs_it() {
    const UNPARSED: &str = "an invented line";
    const PARSED: &str = "<190>1: Jan  2 03:04:05.123: %SYS-5-CONFIG_I: Configured from console \
                          by admin on vty0 (192.0.2.7)";
    let beside = [
        ("none", json!({})),
        ("an unknown text field", json!({ "shift": "night" })),
        (
            "an unknown object",
            json!({ "labels_in": { "rack": "r1" } }),
        ),
        (
            "a field named like ours",
            json!({ "source": { "zone": "dmz" } }),
        ),
    ];
    let forms: [(&str, fn(&str) -> Value); 4] = [
        ("forward", fluent_forward),
        ("http", fluent_http),
        ("beats", |line| json!({ "message": line })),
        ("filebeat", |line| {
            json!({
                "message": line,
                "agent": { "type": "filebeat", "version": "9.3.0" },
                "log": { "offset": 42, "file": { "path": "/var/log/app.log" } },
                "host": { "name": "h1", "hostname": "h1" },
            })
        }),
    ];
    let conf = SourceConf::default();
    for (line, module) in [(UNPARSED, "ping_federate_audit"), (PARSED, "cisco_ios")] {
        let source = registry::sources()
            .find(|source| *source == format!("filebeat.{module}.default"))
            .expect("registered");
        for (form, sent) in forms {
            let bare = run(source, &conf, sent(line));
            for (name, extra) in &beside {
                let case = format!("{module} {form} {name}");
                let mut event = sent(line);
                for (key, value) in extra.as_object().into_iter().flatten() {
                    event[key] = value.clone();
                }
                let out = run(source, &conf, event);
                assert_eq!(out.len(), 1, "{case}");
                let got = &out[0];
                assert!(got["event"]["original"].is_null(), "{case}: {got}");
                if line == UNPARSED {
                    assert_eq!(got["message"], line, "{case}: {got}");
                    continue;
                }
                assert!(got["message"] != line, "{case}: {got}");
                assert_eq!(got["message"], bare[0]["message"], "{case}");
                assert_eq!(got["cisco"], bare[0]["cisco"], "{case}");
                assert!(!got["cisco"].is_null(), "{case}: {got}");
            }
        }
    }
}
