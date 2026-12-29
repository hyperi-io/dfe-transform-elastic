// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! One copy of the vendor line, never two and never none.
//!
//! The service removes `event.original` from a parsed event and puts it back
//! into `message` for one that parsed nothing. These tests hold both sides to
//! the real transforms: every shell goes back, and no real line does.

// A test asserts by panicking, which the workspace lints ban in library code.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::path::Path;

use dfe_transform_elastic::conf::SourceConf;
use dfe_transform_elastic::envelope::{EnvelopeSetting, Resolver};
use dfe_transform_elastic::pipeline::{
    MASKING_DATASETS, transform_batch, transform_batch_resolved,
};
use dfe_transform_elastic::registry;
use serde_json::{Value, json};

/// A line no transform can parse.
const GARBAGE: &str = "zzqx-probe-0042 not parseable";

/// The first word of [`GARBAGE`]. A transform whose fallback grok reads it as a
/// hostname has parsed a piece of the line, so it is not a shell.
const TOKEN: &str = "zzqx-probe-0042";

/// How many registered transforms leave a garbage line only in
/// `event.original`. One fewer means a transform now rejects or parses it, one
/// more means a new source that keeps an unparseable line nowhere else.
const SHELLS: usize = 179;

/// How many sources get the garbage line written back into `message`: the shells,
/// and those whose pipeline fails it, drops its copies or reads only a header.
const RESTORED: usize = 193;

/// The wrapper an Elastic Agent puts around a line, as `tests/broker.rs` sends
/// it, without the tag that keeps `event.original`.
fn wrapped(line: &str) -> dfe_runtime::Event {
    dfe_runtime::Event::new(json!({
        "@timestamp": "2026-02-19T00:00:00.000Z",
        "agent": { "id": "6f1c2d3e", "name": "edge-agent-01", "type": "filebeat", "version": "8.0.0" },
        "data_stream": { "dataset": "x.log", "namespace": "default", "type": "logs" },
        "elastic_agent": { "id": "6f1c2d3e", "snapshot": false, "version": "8.0.0" },
        "event": { "agent_id_status": "verified" },
        "input": { "type": "tcp" },
        "log": { "source": { "address": "192.0.2.10:46792" } },
        "tags": ["forwarded"],
        "message": line,
    }))
}

/// Run `f` on a stack big enough for every generated transform in a debug
/// build.
fn on_big_stack(f: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new()
        .stack_size(256 << 20)
        .spawn(f)
        .expect("spawns")
        .join()
        .expect("the probe ran");
}

/// Every string value in `value`, with its dotted path.
fn strings(value: &Value, path: &str, out: &mut Vec<(String, String)>) {
    match value {
        Value::Object(fields) => {
            for (key, child) in fields {
                let next = if path.is_empty() {
                    key.clone()
                } else {
                    format!("{path}.{key}")
                };
                strings(child, &next, out);
            }
        }
        Value::String(text) => out.push((path.to_owned(), text.clone())),
        _ => {}
    }
}

/// The sources whose transform, run alone, leaves the garbage in
/// `event.original` and nowhere else, without the tag that keeps it there.
fn shells() -> BTreeSet<&'static str> {
    registry::sources()
        .filter(|name| {
            let transform = registry::lookup(name).expect("registered");
            let mut event = wrapped(GARBAGE);
            let ran = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                transform.transform(&mut event)
            }));
            if !matches!(ran, Ok(Ok(dfe_runtime::TransformResult::Continue))) {
                return false;
            }
            let mut found = Vec::new();
            strings(event.as_value(), "", &mut found);
            let holders: Vec<&str> = found
                .iter()
                .filter(|(path, text)| path != "error.message" && text.contains(TOKEN))
                .map(|(path, _)| path.as_str())
                .collect();
            holders == ["event.original"] && !tagged(&event)
        })
        .collect()
}

/// The sources whose pipelines keep an unread line in one field of their own,
/// from any shipper.
const KEPT_ELSEWHERE: [(&str, &str); 11] = [
    ("aws_billing_cur", "aws_billing.cur.bill.type"),
    (
        "cisco_secure_email_gateway_log",
        "cisco_secure_email_gateway.log.message",
    ),
    ("citrix_adc_log", "citrix_adc.log.message"),
    ("cyberark_pta_events", "event.reason"),
    ("gcp_audit", "gcp.audit.notification"),
    // What holds no record goes out as sent.
    ("hyperi_compliance", "body"),
    ("hyperi_compliance", "_dfe_fetcher_raw_line"),
    // A record it doesn't read goes out as sent.
    ("linux_endpoint", "body"),
    ("tenable_ot_security_assets", "tenable_ot_security.assets"),
    ("tenable_ot_security_events", "tenable_ot_security.events"),
    ("ti_recordedfuture_threat", "recordedfuture.name"),
];

/// The sources that read a JSON object, keep the fields they know and leave no line: what
/// `JSON no source knows` sends them is all unknown to them.
const KNOWN_FIELDS_ONLY: [&str; 44] = [
    "abnormal_security_threat",
    "akamai_siem",
    "aws_vpcflow",
    "claroty_xdome_vulnerability",
    "cloudflare_logpush_http_request",
    "darktrace_model_breach_alert",
    "eset_protect_event",
    "gcp_firewall",
    "gcp_vpcflow",
    "istio_access_logs",
    "jamf_protect_alerts",
    "microsoft_defender_cloud_assessment",
    "prisma_cloud_misconfiguration",
    "prisma_cloud_vulnerability",
    "qualys_vmdr_asset_host_detection",
    "rapid7_insightvm_asset_vulnerability",
    "snort_log",
    "tenable_io_vulnerability",
    "ti_crowdstrike_intel",
    "ti_crowdstrike_ioc",
    "ti_google_threat_intelligence_cryptominer",
    "ti_google_threat_intelligence_first_stage_delivery_vectors",
    "ti_google_threat_intelligence_infostealer",
    "ti_google_threat_intelligence_ioc_stream",
    "ti_google_threat_intelligence_iot",
    "ti_google_threat_intelligence_linux",
    "ti_google_threat_intelligence_malicious_network_infrastructure",
    "ti_google_threat_intelligence_malware",
    "ti_google_threat_intelligence_mobile",
    "ti_google_threat_intelligence_osx",
    "ti_google_threat_intelligence_phishing",
    "ti_google_threat_intelligence_ransomware",
    "ti_google_threat_intelligence_threat_actor",
    "ti_google_threat_intelligence_trending",
    "ti_google_threat_intelligence_vulnerability_weaponization",
    "ti_greynoise_ip",
    "ti_misp_threat",
    "ti_socradar_feeds_feed",
    "ti_threatconnect_indicator",
    "traefik_access",
    "trellix_epo_cloud_device",
    "zscaler_zia_endpoint_dlp",
    "zscaler_zia_sandbox_report",
    "zscaler_zia_web",
];

/// The sources that also drop a JSON object holding nothing of their product's.
const JSON_DROPS: [&str; 80] = [
    "1password_audit_events",
    "1password_item_usages",
    "1password_signin_attempts",
    "azure_ai_foundry_logs",
    "azure_auditlogs",
    "azure_identity_protection",
    "azure_openai_logs",
    "azure_provisioning",
    "azure_signinlogs",
    "google_workspace_admin",
    "google_workspace_drive",
    "google_workspace_groups",
    "google_workspace_login",
    "google_workspace_rules",
    "google_workspace_saml",
    "google_workspace_user_accounts",
    "mimecast_archive_search_logs",
    "mimecast_audit_events",
    "mimecast_cloud_integrated_logs",
    "mimecast_dlp_logs",
    "mimecast_siem_logs",
    "mimecast_threat_intel_malware_customer",
    "mimecast_threat_intel_malware_grid",
    "mimecast_ttp_ap_logs",
    "mimecast_ttp_ip_logs",
    "mimecast_ttp_url_logs",
    "proofpoint_365totalprotection_email",
    "ti_anyrun_ioc",
    "ti_cybersixgill_threat",
    "ti_eset_apt",
    "ti_eset_botnet",
    "ti_eset_cc",
    "ti_eset_domains",
    "ti_eset_files",
    "ti_eset_ip",
    "ti_eset_url",
    "ti_socradar_taxii_indicator",
    "zeek_capture_loss",
    "zeek_connection",
    "zeek_dce_rpc",
    "zeek_dhcp",
    "zeek_dnp3",
    "zeek_dns",
    "zeek_dpd",
    "zeek_files",
    "zeek_ftp",
    "zeek_http",
    "zeek_intel",
    "zeek_irc",
    "zeek_kerberos",
    "zeek_known_certs",
    "zeek_known_hosts",
    "zeek_known_services",
    "zeek_modbus",
    "zeek_mysql",
    "zeek_notice",
    "zeek_ntlm",
    "zeek_ntp",
    "zeek_ocsp",
    "zeek_pe",
    "zeek_radius",
    "zeek_rdp",
    "zeek_rfb",
    "zeek_signature",
    "zeek_sip",
    "zeek_smb_cmd",
    "zeek_smb_files",
    "zeek_smb_mapping",
    "zeek_smtp",
    "zeek_snmp",
    "zeek_socks",
    "zeek_software",
    "zeek_ssh",
    "zeek_ssl",
    "zeek_stats",
    "zeek_syslog",
    "zeek_traceroute",
    "zeek_tunnel",
    "zeek_weird",
    "zeek_x509",
];

/// The sources whose pipeline drops a line that is not their product's.
const DROPS: [&str; 30] = [
    "azure_springcloudlogs",
    "cisco_duo_telephony_v2",
    "coredns_log",
    "elasticsearch_audit",
    "elasticsearch_deprecation",
    "elasticsearch_querylog",
    "elasticsearch_server",
    "elasticsearch_slowlog",
    "ess_billing_billing",
    "gcp_cloudsql_mysql",
    "gcp_cloudsql_postgresql",
    "gcp_cloudsql_sqlserver",
    "google_workspace_access_transparency",
    "google_workspace_context_aware_access",
    "google_workspace_device",
    "google_workspace_gcp",
    "google_workspace_group_enterprise",
    "google_workspace_token",
    "istio_access_logs",
    "lyve_cloud_audit",
    "microsoft_exchange_server_httpproxy",
    "microsoft_exchange_server_imap4_pop3",
    "microsoft_exchange_server_messagetracking",
    "microsoft_exchange_server_smtp",
    "swimlane_audit_logs",
    "swimlane_swimlane_api",
    "swimlane_tenant_api",
    "swimlane_turbine_api",
    "ti_eclecticiq_threat",
    "ti_ticura_indicator",
];

/// The sources whose pipeline fails such a line, which is dead-lettered as it
/// came: the macOS four read it as JSON, and the Teams one needs a call id.
const DEAD_LETTERS: [&str; 5] = [
    "macos_file_read_write",
    "macos_process_execution_monitoring",
    "macos_system_change",
    "macos_user_and_account_management",
    "o365_metrics_teams_call_quality",
];

/// A line no pattern matches.
const LINE: &str = "zzqx an invented line zzqx";

/// What each record holds beside [`LINE`], then the record.
fn records_of_one_line() -> [(&'static str, Value); 13] {
    let filebeat = |line: &str| {
        json!({
            "@timestamp": "2026-02-19T00:00:00.000Z",
            "message": line,
            "agent": { "type": "filebeat", "version": "9.3.0", "name": "h1", "id": "a1" },
            "ecs": { "version": "8.0.0" },
            "input": { "type": "filestream" },
            "log": { "offset": 42, "file": { "path": "/var/log/app.log" } },
            "host": { "name": "h1", "hostname": "h1" },
        })
    };
    [
        ("bare", json!({ "message": LINE })),
        ("filebeat", filebeat(LINE)),
        (
            "broken JSON",
            json!({ "message": format!("{{\"a\": \"{LINE}") }),
        ),
        (
            "JSON no source knows",
            json!({ "message": format!("{{\"a\": \"{LINE}\"}}") }),
        ),
        (
            "a priority alone",
            json!({ "message": format!("<13>{LINE}") }),
        ),
        (
            "white space round it",
            json!({ "message": format!("  {LINE}  ") }),
        ),
        (
            "a null original",
            json!({ "message": LINE, "event": { "original": null } }),
        ),
        (
            "a blank original",
            json!({ "message": LINE, "event": { "original": "  " } }),
        ),
        (
            "another original",
            json!({ "message": LINE, "event": { "original": "theirs" } }),
        ),
        (
            "an HTTP line",
            json!({ "_source": "main", "_timestamp_received": 1, "message": LINE }),
        ),
        (
            "a split syslog line",
            json!({
                "_source": "syslog", "hostname": "h1", "appname": "app", "procid": "1",
                "facility": "local0", "severity": "info", "message": LINE,
            }),
        ),
        (
            "an OpenTelemetry body",
            json!({ "_source": "otlp", "_signal": "log", "body": LINE }),
        ),
        (
            "a fetched line",
            json!({
                "_source_fetcher": "a.unit", "_dfe_fetcher_raw_line": LINE,
                "_dfe_fetcher_parse_error": "not JSON",
            }),
        ),
    ]
}

/// A line no pattern matches comes out of every source that emits it, from a
/// bare record and from a stock Filebeat one.
#[test]
fn no_source_loses_a_line_no_pattern_matches() {
    let records = records_of_one_line();
    on_big_stack(move || {
        let mut problems = Vec::new();
        let used = RefCell::new(BTreeSet::new());
        for (record, document) in records {
            let (mut lost, mut dropped, mut failed) = (Vec::new(), Vec::new(), Vec::new());
            let sent = document.get("message").and_then(Value::as_str);
            // The line as sent, trimmed of a header or white space, or behind the header
            // made again from a split one.
            let holds = |held: Option<&Value>| {
                held.and_then(Value::as_str).is_some_and(|held| {
                    held == LINE
                        || Some(held) == sent
                        || (record == "a split syslog line" && held.ends_with(LINE))
                })
            };
            let keeps = |source: &str, event: &Value| {
                let at = |path: &str| path.split('.').try_fold(event, |held, key| held.get(key));
                holds(at("message"))
                    || holds(at("event.original"))
                    || KEPT_ELSEWHERE.iter().any(|(name, path)| {
                        let kept = *name == source && holds(at(path));
                        if kept {
                            used.borrow_mut().insert((*name, *path));
                        }
                        kept
                    })
                    // A JSON object's values are the product's to lay out.
                    || record == "JSON no source knows" && {
                        let mut found = Vec::new();
                        strings(event, "", &mut found);
                        found
                            .iter()
                            .any(|(path, text)| !path.starts_with("error.") && text == LINE)
                    }
            };
            for name in registry::sources() {
                let resolver = Resolver::new(
                    EnvelopeSetting::Auto,
                    registry::framing(name).expect("registered"),
                    registry::dataset(name).expect("registered"),
                );
                let (out, outcome, _) = transform_batch_resolved(
                    registry::lookup(name).expect("registered"),
                    &resolver,
                    &SourceConf::default(),
                    vec![dfe_runtime::Event::new(document.clone())],
                );
                let short = name
                    .trim_start_matches("filebeat.")
                    .trim_end_matches(".default");
                if outcome.errored > 0 {
                    failed.push(short);
                } else if out.is_empty() {
                    dropped.push(short);
                } else if !matches!(out.as_slice(), [event] if keeps(short, event.as_value())) {
                    lost.push(short);
                }
            }
            dropped.sort_unstable();
            failed.sort_unstable();
            let listed: &[&str] = match record {
                "JSON no source knows" => &KNOWN_FIELDS_ONLY,
                // It takes any six words for a flow record, and these are six.
                "broken JSON" => &["aws_vpcflow"],
                _ => &[],
            };
            lost.sort_unstable();
            if lost != listed {
                problems.push(format!("{record}: lost {lost:?}"));
            }
            for (what, got, want) in [
                ("dropped", &dropped, &DROPS[..]),
                ("dead-lettered", &failed, &DEAD_LETTERS[..]),
            ] {
                let json_drop = |name: &str| {
                    record == "JSON no source knows"
                        && what == "dropped"
                        && JSON_DROPS.contains(&name)
                };
                let more: Vec<_> = got
                    .iter()
                    .filter(|name| !want.contains(name) && !json_drop(name))
                    .collect();
                let fewer: Vec<_> = want.iter().filter(|name| !got.contains(name)).collect();
                // A record that isn't a bare line may be kept where a bare line is not.
                let bare = record == "bare" || record == "filebeat";
                if !more.is_empty() || (bare && !fewer.is_empty()) {
                    problems.push(format!("{record}: {what} more {more:?}, fewer {fewer:?}"));
                }
            }
        }
        assert!(problems.is_empty(), "{problems:#?}");
        assert_eq!(used.into_inner(), BTreeSet::from(KEPT_ELSEWHERE));
    });
}

/// A record sent as JSON, as an object or as text, keeps the receiver's fields and adds none.
#[test]
fn a_record_sent_as_json_keeps_the_receivers_fields() {
    const STAMPS: [&str; 8] = [
        "_org_id",
        "_source",
        "_source_fetcher",
        "_timestamp_received",
        "_timestamp_fetcher",
        "_org_id_original",
        "_source_original",
        "_timestamp_received_original",
    ];
    let mut record = json!({ "message": "inside", "name": "inside" });
    for key in STAMPS {
        record[key] = json!("inside");
    }
    let mut every = json!({});
    for key in STAMPS {
        every[key] = json!("own");
    }
    every["_source"] = json!("main");
    let bases = [
        every,
        json!({ "_org_id": "own", "_source": "main", "_timestamp_received": 1 }),
        json!({ "_source": "main" }),
    ];
    let mut events: Vec<(Value, Value)> = bases
        .iter()
        .flat_map(|base| {
            [record.clone(), Value::String(record.to_string())].map(|message| {
                let mut event = base.clone();
                event["message"] = message;
                (base.clone(), event)
            })
        })
        .collect();
    // A compliance record is read, so it goes by HTTPS and by syslog with every stamp set.
    let fixture: Value = serde_json::from_str(include_str!("envelopes/compliance/record.json"))
        .expect("fixture parses");
    let mut ours = fixture["event"].clone();
    let fields = ours.as_object_mut().expect("an object");
    fields.remove("_source");
    // The fetcher's stamps name another delivery.
    let mut stamped = bases[0].clone();
    let receiver = stamped.as_object_mut().expect("an object");
    receiver.remove("_source_fetcher");
    receiver.remove("_timestamp_fetcher");
    let mut direct = stamped.clone();
    for (key, value) in fields.iter() {
        direct[key] = value.clone();
    }
    for key in STAMPS {
        ours[key] = json!("inside");
    }
    let mut line = stamped.clone();
    line["appname"] = json!("hyperi-tls");
    line["message"] = Value::String(ours.to_string());
    let compliance = [direct, line];
    events.extend(
        compliance
            .iter()
            .map(|event| (stamped.clone(), event.clone())),
    );
    on_big_stack(move || {
        for event in &compliance {
            let name = "filebeat.hyperi_compliance.default";
            let resolver = Resolver::new(
                EnvelopeSetting::Auto,
                registry::framing(name).expect("registered"),
                registry::dataset(name).expect("registered"),
            );
            let (out, _, _) = transform_batch_resolved(
                registry::lookup(name).expect("registered"),
                &resolver,
                &SourceConf::default(),
                vec![dfe_runtime::Event::new(event.clone())],
            );
            assert_eq!(out.len(), 1, "{event}");
            assert_eq!(out[0].get_str("compliance.control"), Some("tls-versions"));
        }
        for name in registry::sources() {
            let resolver = Resolver::new(
                EnvelopeSetting::Auto,
                registry::framing(name).expect("registered"),
                registry::dataset(name).expect("registered"),
            );
            for (base, event) in &events {
                let (out, _, _) = transform_batch_resolved(
                    registry::lookup(name).expect("registered"),
                    &resolver,
                    &SourceConf::default(),
                    vec![dfe_runtime::Event::new(event.clone())],
                );
                for event in &out {
                    for key in STAMPS {
                        let got = event.as_value().get(key);
                        assert!(
                            got.is_none() || got == base.get(key),
                            "{name} {key}: {got:?} from {base}"
                        );
                    }
                }
            }
        }
    });
}

/// Every generated pipeline that writes a mask is one the batch knows.
#[test]
fn every_masking_pipeline_is_listed() {
    // The masks a pipeline writes, and the hash of the Meraki script that writes one.
    const MASKS: [&str; 5] = [
        r#"json!("REDACTED")"#,
        r#"json!("[REDACTED]")"#,
        r#"json!("XXXXXXXX")"#,
        "<REDACTED>",
        "3370748e08f39713982f99eec10ab322b924a6be9c307d9bc0f6d23d1db0fd47",
    ];
    assert!(
        MASKING_DATASETS.is_sorted(),
        "the batch searches it by halves"
    );
    let entries = |dir: &Path| {
        std::fs::read_dir(dir)
            .into_iter()
            .flatten()
            .flatten()
            .map(|entry| entry.path())
            .collect::<Vec<_>>()
    };
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("crates");
    let mut found = BTreeSet::new();
    for package in entries(&root) {
        for source in entries(&package.join("src/filebeat")) {
            let writes = entries(&source).iter().any(|file| {
                let code = std::fs::read_to_string(file).unwrap_or_default();
                MASKS.iter().any(|mask| code.contains(mask))
            });
            if writes {
                let module = source.file_name().unwrap().to_string_lossy();
                let name = format!("filebeat.{module}.default");
                found.insert(registry::dataset(&name).expect("registered"));
            }
        }
    }
    assert_eq!(found, MASKING_DATASETS.into_iter().collect::<BTreeSet<_>>());
}

/// With the garbage line through every transform, every shell gets it back in
/// `message`, and so does every other source that would have come out without it.
#[test]
fn every_shell_gets_its_line_back_and_no_output_lacks_it() {
    on_big_stack(|| {
        let shells = shells();
        assert_eq!(shells.len(), SHELLS, "{shells:?}");

        let mut restored = BTreeSet::new();
        for name in registry::sources() {
            let transform = registry::lookup(name).expect("registered");
            let ran = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                transform_batch(transform, vec![wrapped(GARBAGE)])
            }));
            let Ok((out, outcome)) = ran else { continue };
            if outcome.restored == 1 {
                restored.insert(name);
                assert_eq!(out[0].get_str("message"), Some(GARBAGE), "{name}");
            }
            for event in &out {
                let mut found = Vec::new();
                strings(event.as_value(), "", &mut found);
                assert!(
                    found
                        .iter()
                        .any(|(path, text)| path != "error.message" && text.contains(TOKEN)),
                    "{name} came out without its line"
                );
                assert!(
                    tagged(event) || event.has("error.message") || !event.has("event.original"),
                    "{name} kept event.original"
                );
            }
        }
        let missed: Vec<_> = shells.difference(&restored).collect();
        assert!(missed.is_empty(), "shells not restored: {missed:?}");
        assert_eq!(restored.len(), RESTORED, "{restored:?}");
    });
}

/// fortinet is one of the shells, so an unparseable line comes out in
/// `message`, once.
#[test]
fn an_unparseable_fortinet_line_lands_in_message() {
    on_big_stack(|| {
        let transform = registry::lookup("filebeat.fortinet.default").expect("registered");
        let (out, outcome) = transform_batch(transform, vec![wrapped(GARBAGE)]);

        assert_eq!((outcome.emitted, outcome.restored), (1, 1));
        assert_eq!(out[0].get_str("message"), Some(GARBAGE));
        assert!(!out[0].has("event.original"));
        let mut found = Vec::new();
        strings(out[0].as_value(), "", &mut found);
        let copies = found.iter().filter(|(_, t)| t.contains(TOKEN)).count();
        assert_eq!(copies, 1, "{found:?}");
    });
}

/// The committed vendor samples: the sample directory, the transform it feeds,
/// the text a line must hold to be in the shape that transform reads (empty for
/// every line), and whether the test asserts that nothing is restored.
///
/// okta's sample also holds lines in another schema, o365's and crowdstrike's
/// samples are not in the shape their transforms read, and meraki's have no
/// priority or a relay's prefix, which its pipeline fails on. Those restore,
/// correctly, and are reported rather than asserted.
const SAMPLES: &[(&str, &str, &str, bool)] = &[
    ("azure", "azure_activitylogs", "", true),
    ("cisco_ios", "cisco_ios", "", true),
    ("cisco_meraki", "cisco_meraki", "", false),
    ("cisco_nexus", "cisco_nexus", "", false),
    ("crowdstrike", "crowdstrike", "", false),
    ("fortinet", "fortinet", "", true),
    ("o365", "o365", "", false),
    ("okta", "okta", "\"eventType\"", true),
    ("panw", "panw", "", true),
];

/// Real lines are parsed, so none is restored and every one drops
/// `event.original`.
#[test]
fn real_lines_are_removed_and_never_restored() {
    on_big_stack(|| {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/unencumbered");
        let mut totals = Vec::new();
        let mut wrongly_restored = Vec::new();
        for (directory, source, shape, asserted) in SAMPLES {
            let transform =
                registry::lookup(&format!("filebeat.{source}.default")).expect("registered");
            let mut files: Vec<_> = std::fs::read_dir(root.join(directory))
                .expect("sample directory")
                .flatten()
                .map(|entry| entry.path())
                .collect();
            files.sort();

            let (mut emitted, mut restored, mut kept) = (0, 0, 0);
            for file in files {
                let text = std::fs::read_to_string(&file).unwrap_or_default();
                let events: Vec<_> = text
                    .lines()
                    .filter(|line| !line.trim().is_empty() && line.contains(shape))
                    .take(200)
                    .map(wrapped)
                    .collect();
                let (out, outcome) = transform_batch(transform, events);
                emitted += outcome.emitted;
                restored += outcome.restored;
                for event in &out {
                    if tagged(event) {
                        kept += 1;
                    } else {
                        assert!(
                            !event.has("event.original"),
                            "{directory}: {} kept event.original",
                            file.display()
                        );
                    }
                }
            }
            assert!(emitted > 0, "{directory} emitted nothing");
            totals.push((*directory, emitted, kept, restored));
            if *asserted && restored > 0 {
                wrongly_restored.push((*directory, restored));
            }
        }
        println!("(source, emitted, tagged by the transform and kept, restored): {totals:?}");
        assert!(
            wrongly_restored.is_empty(),
            "lines in the shape the transform reads were treated as unparsed: {wrongly_restored:?}"
        );
    });
}

/// Whether a transform tagged the event to keep `event.original`, as its own
/// failure handler does.
fn tagged(event: &dfe_runtime::Event) -> bool {
    event
        .get("tags")
        .is_some_and(|tags| tags.to_string().contains("preserve_original_event"))
}

/// A record that fails after another in its batch gets no part of the other's line back.
#[test]
fn a_batch_never_gives_a_record_another_records_line() {
    const FIRST: &str = "zzqx first line of the batch zzqx";
    on_big_stack(|| {
        for name in registry::sources() {
            let resolver = Resolver::new(
                EnvelopeSetting::Auto,
                registry::framing(name).expect("registered"),
                registry::dataset(name).expect("registered"),
            );
            let run = |records: &[Value]| {
                let events = records.iter().cloned().map(dfe_runtime::Event::new);
                let (out, _, _) = transform_batch_resolved(
                    registry::lookup(name).expect("registered"),
                    &resolver,
                    &SourceConf::default(),
                    events.collect(),
                );
                out
            };
            let first = json!({ "_source": "main", "message": FIRST });
            let second = json!({ "_source": "main", "zzqx": "a record with no line" });
            let alone = run(std::slice::from_ref(&first)).len();
            let out = run(&[first, second]);
            for event in out.iter().skip(alone) {
                assert!(
                    !event.as_value().to_string().contains(FIRST),
                    "{name}: {event:?}"
                );
            }
        }
    });
}
