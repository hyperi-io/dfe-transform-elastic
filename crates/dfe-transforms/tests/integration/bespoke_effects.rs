// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! What each hand-written runner writes, run on its own.
//!
//! No recorded sample reaches most of these, so the corpus can't hold them.

use dfe_runtime::{Event, painless_bespoke as bespoke};
use serde_json::{Value, json};

/// Each row is a source, a runner, its `params`, an event, a path and what the
/// path holds after, null being no field at all.
#[rustfmt::skip]
fn rows() -> Vec<Value> {
    let long = "a".repeat(1025);
    let cut = format!("{}\u{2026}", "a".repeat(1023));
    let template = json!({ "data_stream": "dns-log", "expect": { "fields": "a|b", "version": "v1" } });
    let sets = json!({ "data_stream": "tunnel-log", "expect": { "fields": { "a|c": true, "b|a": true }, "version": "v1" } });
    let dlp = json!({ "data_stream": "email_dlp", "expect": { "version": "v1" } });
    let fields = json!({ "fields": ["f"] });
    let digests = |field: &str, length: usize| json!({ field: "0".repeat(length) });
    let wrong_set = "the dns-log feed's field set is not the one its template sends: a|c";
    let wrong_version = "the dns-log feed's template version is not the one its template sends: v2";
    let no_version = "the email_dlp feed's template version is not the one its template sends: none";
    vec![
        json!(["airflow", "airflow_timers", null, { "airflow": { "t": { "count": 1, "p99_9": 2, "15m_rate": 3 } } }, "airflow.t", { "count": 1 }]),
        json!(["apache_spark", "application_name", null, { "apache_spark": { "mbean": "m:name=application.job.17.cores,type=g" } }, "apache_spark.application.name", "job.17"]),
        json!(["apache_spark", "application_name", null, { "apache_spark": { "mbean": "m:name=application.my.job.17.cores,type=g" } }, "apache_spark.application.name", "my.job.17"]),
        json!(["apache_spark", "application_name", null, { "apache_spark": { "mbean": "m:name=application.job,type=g.x" } }, "apache_spark.application", null]),
        json!(["apache_spark", "driver_application", null, { "apache_spark": { "mbean": "m:name=app-1.2,type=g" } }, "apache_spark.executors", { "id": "2", "application_name": "app-1" }]),
        json!(["apache_spark", "driver_application", null, { "apache_spark": { "mbean": "m:name=app-1.driver.jvm,type=g" } }, "apache_spark.driver.application_name", "app-1"]),
        json!(["apache_spark", "driver_application", null, { "apache_spark": { "mbean": "m:name=app-1.2.jvm,type=g" } }, "apache_spark.executors", { "id": "2", "application_name": "app-1" }]),
        json!(["apache_spark", "executor_application", null, { "apache_spark": { "mbean": "m:name=app-1.2.jvm,type=g" } }, "apache_spark.executor", { "id": "2", "application_name": "app-1" }]),
        json!(["auth0", "initiated_at", null, { "auth0": { "logs": { "data": { "details": { "initiatedAt": "1.635971160045E12" } } } } }, "auth0.logs.data.details.initiatedAt", 1_635_971_160_045_i64]),
        json!(["auth0", "completed_at", null, { "auth0": { "logs": { "data": { "details": { "completedAt": "soon" } } } } }, "auth0.logs.data.details.completedAt", "soon"]),
        json!(["aws_bedrock_agentcore", "agent_and_endpoint", null, { "aws": { "dimensions": { "Name": "agent::live" } } }, "aws.bedrock_agentcore", { "agent_name": "agent", "endpoint_name": "live" }]),
        json!(["aws_bedrock_agentcore", "agent_and_endpoint", null, { "aws": { "dimensions": { "Name": "a::b::c" } } }, "aws.bedrock_agentcore", null]),
        json!(["aws_bedrock_agentcore", "agent_and_endpoint", null, { "aws": { "dimensions": { "Name": "a::" } } }, "aws.bedrock_agentcore", null]),
        json!(["aws_securityhub", "related_from_osint", null, { "aws_securityhub": { "finding": { "osint": [{ "type_id": 1, "value": "192.0.2.1" }, { "type_id": "3", "value": "h.example" }, { "type_id": "9", "value": "a@b.example" }, { "type_id": 9, "value": 7 }, { "type_id": 9, "value": { "a": 1 } }, { "type_id": "99", "value": "x" }] } } }, "related", { "ip": ["192.0.2.1"], "hosts": ["h.example"], "user": ["a@b.example", "7"] }]),
        json!(["axonius", "coerce_recording_flags", fields, { "axonius": { "identity.recording": { "f": "1" } } }, "axonius.identity.recording.f", true]),
        json!(["axonius", "coerce_feature", { "longFields": ["f"] }, { "axonius": { "identity": { "feature": [{ "f": 12.0 }, { "f": 1.5 }, { "f": u64::MAX }] } } },"axonius.identity.feature", [{ "f": 12 }, {}, {}]]),
        json!(["axonius", "coerce_feature", { "boolFields": ["webinar", "zoom_phone"], "longFields": ["meeting_capacity", "seats"] }, { "axonius": { "identity": { "feature": { "webinar": "1", "zoom_phone": "maybe", "meeting_capacity": "300", "seats": "many" } } } }, "axonius.identity.feature", { "webinar": true, "meeting_capacity": 300 }]),
        json!(["axonius", "coerce_in_meeting_flags", fields, { "axonius": { "identity": { "in_meeting": { "f": "" } } } }, "axonius.identity.in_meeting.f", false]),
        json!(["axonius", "coerce_identity_flags", fields, { "axonius": { "identity": { "f": "TRUE" } } }, "axonius.identity.f", true]),
        json!(["axonius", "coerce_schedule_flags", fields, { "axonius": { "identity": { "schedule_meeting": { "f": 0 } } } }, "axonius.identity.schedule_meeting.f", false]),
        json!(["axonius", "coerce_app_flags", fields, { "axonius": { "identity": { "user_apps": [{ "f": 1 }, { "f": "x" }] } } }, "axonius.identity.user_apps", [{ "f": true }, {}]]),
        json!(["box_events", "confidence_from_priority", null, { "box": { "additional_details": { "shield_alert": { "priority": "medium" } } } }, "threat.indicator.confidence", "Medium"]),
        json!(["box_events", "confidence_from_priority", null, { "box": { "additional_details": { "shield_alert": { "priority": "HIGH" } } } }, "threat.indicator.confidence", "High"]),
        json!(["canva", "related_users", null, { "related": { "user": ["u-1"] }, "json": { "action": { "changes": [{ "user": { "id": "u-1", "email": "a@b.example" } }, { "new_owner": { "email": "c@d.example" } }, { "recipient": "e@f.example" }, { "recipient": { "a": 1 } }, { "user": { "id": 7, "email": "" } }] } } }, "related.user", ["u-1", "a@b.example", "c@d.example", "e@f.example", "7"]]),
        json!(["carbon_black_cloud", "unique_related", null, { "related": { "user": ["b", "a", "b"], "hash": ["2", "1", "2"] } }, "related", { "user": ["b", "a"], "hash": ["1", "2"] }]),
        json!(["cisco_ftd", "failover_reason", null, { "message": "Failover", "_temp_": { "cisco": { "message_id": "105005" } } }, "event.reason", "Failover"]),
        json!(["cisco_ftd", "failover_reason", null, { "message": "Built", "_temp_": { "cisco": { "message_id": "302013" } } }, "event.reason", null]),
        json!(["cisco_ise", "categorise_nac", null, { "cisco_ise": { "log": { "message": { "code": "91004", "description": "Adapter: started" } } } }, "event", { "action": "adapter", "category": ["configuration"] }]),
        json!(["cisco_ise", "categorise_audit", null, { "cisco_ise": { "log": { "message": { "code": "52002", "description": "Deleted" } } } }, "event", { "action": "deleted", "category": ["iam", "configuration"], "type": ["deletion", "info"] }]),
        json!(["citrix_adc", "trim_time_fields", fields, { "_tmp": { "f": " 1 " } }, "_tmp.f", "1"]),
        json!(["cockroachdb", "describe_up", null, { "cockroachdb": { "status": { "up": { "value": 1.0 } } } }, "cockroachdb.status.up.value_description", "up"]),
        json!(["cockroachdb", "describe_up", null, { "cockroachdb": { "status": { "up": { "value": 0 } } } }, "cockroachdb.status.up.value_description", "down"]),
        json!(["coredns", "response_code_name", { "codes": ["NOERROR", "FORMERR"] }, { "dns": { "response_code": 1 } }, "dns.response_code", "FORMERR"]),
        json!(["coredns", "response_code_name", { "codes": ["NOERROR"] }, { "dns": { "response_code": 23 } }, "dns.response_code", 23]),
        json!(["coredns", "response_code_name", { "codes": ["NOERROR", "FORMERR"] }, { "dns": { "response_code": "1" } }, "dns.response_code", "FORMERR"]),
        json!(["crowdstrike", "users", null, { "user": { "name": "" }, "crowdstrike": { "alert": { "users": [{ "user_name": "a", "sid": "" }, { "user_name": "b", "sid": "S-1" }] } } }, "user", { "name": "a" }]),
        json!(["crowdstrike", "users", null, { "user": { "name": "b" }, "crowdstrike": { "alert": { "users": [{ "user_name": "a", "sid": "S-1" }, { "user_name": "b", "sid": "S-2" }] } } }, "user", { "name": "b", "id": "S-2" }]),
        json!(["crowdstrike", "users", null, { "user": { "name": 7 }, "crowdstrike": { "alert": { "users": [{ "user_name": "a", "sid": "S-1" }] } } }, "user", { "name": 7 }]),
        json!(["crowdstrike", "users", null, { "crowdstrike": { "alert": { "users": [{ "sid": "S-1" }, { "sid": "S-2" }] } } }, "user", { "id": "S-1" }]),
        json!(["cyberark_epm", "process_hash", null, { "cyberark_epm": { "raw_event": { "source_process_hash": "z".repeat(40) } } }, "process", null]),
        json!(["cyberark_epm","process_hash", null, { "cyberark_epm": { "raw_event": digests("source_process_hash", 40) } }, "process.hash", digests("sha1", 40)]),
        json!(["doppel", "flatten_tags", null, { "tags": [{ "name": "a" }, "b", 3, null, { "name": 7 }, { "name": null }] }, "tags", ["a", "b", "3", "7"]]),
        json!(["entityanalytics_entra_id", "keep_original", null, { "id": 1, "_conf": { "secret": "s" } }, "event.original", "{\"id\":1}"]),
        json!(["envoyproxy", "envoy_metrics", { "special_cases": ["cluster_manager"] }, { "envoy": { "envoy_cluster_manager_warming": { "value": 1 }, "envoy_cluster_cx": { "count": 1, "p95": 2 }, "envoy_uptime": 3, "envoy_uptime_s": 4 } }, "envoy", { "cluster_manager": { "warming": { "value": 1 } }, "cluster": { "cx": { "count": 1 } }, "uptime": 3, "envoy_uptime_s": 4 }]),
        json!(["envoyproxy", "envoy_metrics", { "special_cases": ["tls_inspector"] }, { "envoy": { "envoy_http_a": 1, "envoy_http": 2, "envoy_http_b": 3, "envoy_up": 4, "up": 5, "envoy_tls_inspectors_x": 6, "envoy_tls_inspector": 7, "envoy_a_": 8, "envoy_b__c": 9 } }, "envoy", { "envoy_http_a": 1, "http": 2, "envoy_http_b": 3, "envoy_up": 4, "up": 5, "tls": { "inspectors_x": 6 }, "tls_inspector": 7, "envoy_a_": 8, "b": { "_c": 9 } }]),
        json!(["fortinet", "map_timezone", null, { "fortinet": { "firewall": { "timezone": "" } }, "event": { "timezone": "AEST" }, "_conf": { "tz_map": [{ "tz_match_value": "AEST", "tz_replace_value": null }] } }, "event.timezone", "AEST"]),
        json!(["fortinet", "map_timezone", null, { "fortinet": { "firewall": { "timezone": "" } }, "event": { "timezone": "AEST" }, "_conf": { "tz_map": [{ "tz_short": "AEST", "tz_long": "Australia/Brisbane" }] } }, "event.timezone", "Australia/Brisbane"]),
        json!(["fortinet", "map_timezone", null, { "event": { "timezone": "AEST" }, "_conf": { "tz_map": [{ "tz_match_value": "AEST", "tz_replace_value": "Australia/Brisbane" }] } }, "event.timezone", "Australia/Brisbane"]),
        json!(["fortinet", "map_timezone", null, { "event": { "timezone": "UTC" }, "_conf": { "tz_map": [{ "tz_match_value": "AEST", "tz_replace_value": "Australia/Brisbane" }] } }, "event.timezone", "UTC"]),
        json!(["google_workspace", "spam_classified_at", null, { "google_workspace": { "gmail": { "message_info": { "spam_info": { "classification_timestamp_usec": 1_700_000_000_123_456_i64 } } } } }, "google_workspace.gmail.message_info.spam_info.classification_timestamp_usec", 1_700_000_000_123_i64]),
        json!(["google_workspace", "spam_classified_at", null, { "google_workspace": { "gmail": { "message_info": { "spam_info": { "classification_timestamp_usec": true } } } } }, "google_workspace.gmail.message_info.spam_info.classification_timestamp_usec", true]),
        json!(["google_workspace", "calendar_start_time", null, { "google_workspace": { "calendar": { "start_time": "9223372036854775807" } } }, "google_workspace.calendar.start_time", "9223372036854775807"]),
        json!(["google_workspace", "calendar_end_time", null, { "google_workspace": { "calendar": { "end_time": "-9223372036854775808" } } }, "google_workspace.calendar.end_time", "-9223372036854775808"]),
        json!(["google_workspace", "journalled_at",null, { "google_workspace": { "gmail": { "message_info": { "structured_policy_log_info": { "exchange_journal_info": { "timestamp": 1_700_000_000 } } } } } }, "google_workspace.gmail.message_info.structured_policy_log_info.exchange_journal_info.timestamp", 1_700_000_000_000_i64]),
        json!(["hid_bravura_monitor", "lowercase_perf", null, { "hid_bravura_monitor": { "perf": { "Kind": "PerfExe" } } }, "hid_bravura_monitor.perf", { "kind": "PerfExe" }]),
        json!(["kafka", "topic", null, { "kafka": { "topic": { "net": { "out": 2, "in": 1 }, "mbean": "m" } } }, "kafka_topic_metric_fingerprint", ["kafka.topic.mbean", "kafka.topic.net.in", "kafka.topic.net.out"]]),
        json!(["kafka", "topic", null, { "kafka": { "topic": null } }, "kafka_topic_metric_fingerprint", null]),
        json!(["kolide", "usernames", null, { "json": { "usernames": [null, "", 7, "a"] } }, "user.name", "7"]),
        json!(["kolide", "usernames", null, { "json": { "usernames": [null, 7, "a"] } }, "json.usernames", ["7", "a"]]),
        json!(["logstash", "action_text", null, { "logstash": { "log": { "log_event": { "action": ["a", null, 1] } } } }, "logstash.log.log_event.action", ["a", "1"]]),
        json!(["lyve_cloud", "drop_failed_ips", null, { "_failed_ips": ["x"], "related": { "ip": ["192.0.2.1", "x"] } }, "related.ip", ["192.0.2.1"]]),
        json!(["mysql", "statement_query", null, { "mysql": { "performance": { "events_statements": { "digest": { "text": "SELECT ?" } } } } }, "mysql.performance.events_statements.query", "SELECT ?"]),
        json!(["network_traffic", "nfs_host_name", null, { "host.hostname": "h" }, "network_traffic.nfs.host.hostname", "h"]),
        json!(["network_traffic", "nfs_host_name", null, { "host": { "hostname": "h" } }, "host.hostname", "h"]),
        json!(["network_traffic", "nfs_host_name", null, { "host.hostname": "h", "network_traffic": { "nfs": "v3" } }, "host.hostname", "h"]),
        json!(["openai", "completion_tokens", null, { "openai": { "completions": { "input_tokens": 3.0, "output_tokens": true, "output_audio_tokens": 4 } } }, "openai.base.usage_tokens", 7]),
        json!(["oracle_weblogic", "deployment_state", null, { "oracle_weblogic": { "deployed_application": { "deployment": { "state": { "value": true } } } } }, "oracle_weblogic.deployed_application.deployment.state.name", null]),
        json!(["oracle_weblogic", "deployment_state", null, { "oracle_weblogic": { "deployed_application": { "deployment": { "state": { "value": 2 } } } } }, "oracle_weblogic.deployed_application.deployment.state.name", "Running"]),
        json!(["osquery_manager", "name_from_sql", null, { "action_data": { "query": "select 1" } }, "query.name", "select 1"]),
        json!(["osquery_manager", "name_from_sql", null, { "action_data": { "query": long } }, "query.name", cut]),
        json!(["panw", "certificate_hash", null, { "_temp_": digests("hash", 64) }, "tls.client.hash", digests("sha256", 64)]),
        json!(["panw", "protocol_and_version", null, { "_temp_": { "tls": "TLS1.2" } }, "tls", { "version": "1.2", "version_protocol": "tls" }]),
        json!(["panw", "protocol_and_version", null, { "_temp_": { "tls": "TLSv1.3" } }, "tls", { "version": "1.3", "version_protocol": "tls" }]),
        json!(["panw", "protocol_and_version", null, { "_temp_": { "tls": "Unknown" } }, "tls", null]),
        json!(["panw", "protocol_and_version", null, { "_temp_": { "tls": "Unknown." } }, "tls", null]),
        json!(["panw", "protocol_and_version", null, { "_temp_": { "tls": "1.2" } }, "tls", { "version": "1.2" }]),
        json!(["panw", "quote_http_headers", null, { "message": "1,a:\"b\"; c,Host: \"d, e\";,3" }, "message", "1,a:\"b\"; c,\"Host: \"\"d, e\"\";\",3"]),
        json!(["panw", "quote_http_headers", null, { "message": "1,2,Host: \"a, b\"; X-F:\"c\";,3" }, "message", "1,2,\"Host: \"\"a, b\"\"; X-F:\"\"c\"\";\",3"]),
        json!(["panw", "quote_http_headers", null, { "message": "1,\"Host: \"\"a, b\"\";\",3,X: \"open" }, "message", "1,\"Host: \"\"a, b\"\";\",3,X: \"open"]),
        json!(["salesforce", "login_api_type", { "api_type_map": { "f": "Feed" } }, { "salesforce": { "login": { "api": { "type": "f" } } } }, "salesforce.login.api.type", "Feed"]),
        json!(["salesforce", "login_request_status", { "request_status_map": { "S": "Success" } }, { "salesforce": { "login": { "request": { "status": "Z" } } } }, "salesforce.login.request.status", "Z"]),
        json!(["salesforce", "logout_platform", { "platforms": { "4000": "Linux" } }, { "salesforce": { "logout": { "platform_type": 4000 } } }, "salesforce.logout.platform_type", "Linux"]),
        json!(["salesforce", "logout_application", { "appTypes": { "1014": "Chat" } }, { "salesforce": { "logout": { "app_type": "1014" } } }, "salesforce.logout.app_type", "Chat"]),
        json!(["salesforce", "logout_api_type", { "apiTypes": { "f": "Feed" } }, { "salesforce": { "logout": { "api": { "type": "f" } } } }, "salesforce.logout.api.type", "Feed"]),
        json!(["salesforce", "logout_roles", { "userRoles": { "S": "Standard" } }, { "salesforce": { "logout": { "user": { "roles": "S" } } } }, "salesforce.logout.user.roles", ["Standard"]]),
        json!(["sublime_security", "url_query", null, { "sublime_security": { "audit": { "data": { "request": { "query": { "a": "1&b=3", "b": [2, "x%"], "c": null } } } } } }, "url.query", "a=1%26b%3D3&b=2&b=x%25"]),
        json!(["suricata", "host_macs", null, { "host": { "mac": ["aa:bb:cc:dd:ee:ff"] } }, "host.mac", ["AA-BB-CC-DD-EE-FF"]]),
        json!(["suricata", "top_level_domain", null, { "dns": { "question": { "registered_domain": "a.co.uk" } } }, "dns.question.top_level_domain", "co.uk"]),
        json!(["suricata", "top_level_domain", null, { "dns": { "question": { "registered_domain": "com." } } }, "dns.question.top_level_domain", null]),
        json!(["sysmon_linux", "process_names", null, { "process": { "name": "sysmon", "executable": "/usr/bin/a\\b" } }, "process.name", "a\\b"]),
        json!(["sysmon_linux", "process_names", null, { "process": { "name": "sysmon", "executable": "(null)", "parent": { "executable": "init" } } }, "process", { "name": "sysmon", "executable": "(null)", "parent": { "executable": "init", "name": "init" } }]),
        json!(["sysmon_linux", "process_names", null, { "process": { "executable": "/usr/bin/id", "parent": { "executable": "C:\\sh.exe" } } }, "process.parent.name", "sh.exe"]),
        json!(["thycotic_ss", "categorise", { "USER - LOGIN": { "category": ["iam"], "type": ["user"] } }, { "cef": { "name": "USER - LOGIN" } }, "event", { "category": ["iam"], "type": ["user"] }]),
        json!(["thycotic_ss", "categorise", { "USER \u{2013} LOCKOUT": { "category": ["authentication"] } }, { "cef": { "name": "USER - LOCKOUT" } }, "event.category", ["authentication"]]),
        json!(["ti_eset", "email_addresses", null, { "threat": { "indicator": { "email": { "address": "a@b.example c@d.example" } } } }, "threat.indicator.email.address", ["a@b.example", "c@d.example"]]),
        json!(["ti_misp", "decayed_by_score", null, { "_tmp": { "event_ingested": "2026-01-01T00:02:00.000Z" }, "misp": { "attribute": { "decay_score": [{ "decayed": true }, { "decayed": false }] } } }, "misp.attribute.decayed_at", "2026-01-01T00:00:00.000Z"]),
        json!(["ti_misp", "decayed_by_score", null, { "misp": { "attribute": { "decay_score": [{ "decayed": false }] } } }, "misp.attribute.decayed", false]),
        json!(["ti_opencti", "drop_blank_urls", null, { "_tmp_found_urls": [null, "u", ""] }, "_tmp_found_urls", ["u"]]),
        json!(["ti_opencti", "drop_blank_names", null, { "_tmp_file": { "name": [""] } }, "_tmp_file", {}]),
        json!(["ti_opencti", "drop_blank_artifact_names", null, { "_tmp_file": { "name": ["a", null] } }, "_tmp_file.name", "a"]),
        json!(["ti_opencti", "drop_blank_related", null, { "related": { "ip": [null], "user": ["u", ""] } }, "related", { "user": ["u"] }]),
        json!(["ti_threatconnect", "default_expiry", null, { "_conf": { "ioc_expiration_duration": "2d" }, "json": { "lastModified": "2026-01-01T00:00:00Z" } }, "json.deleted_at", "2026-01-03T00:00:00.000Z"]),
        json!(["trend_micro_vision_one", "telemetry_offset", null, { "trend_micro_vision_one": { "telemetry": { "timezone": "UTC+10:00" } } }, "_tmp_timezone", "+10:00"]),
        json!(["trend_micro_vision_one", "telemetry_offset", null, {}, "_tmp_timezone", "UTC"]),
        json!(["trend_micro_vision_one", "telemetry_offset", null, { "trend_micro_vision_one": { "telemetry": { "timezone": "UTC+18:30" } } }, "_tmp_timezone", "UTC"]),
        json!(["trend_micro_vision_one", "telemetry_offset", null, { "trend_micro_vision_one": { "telemetry": { "timezone": "UTC-09:75" } } }, "_tmp_timezone", "UTC"]),
        json!(["zscaler_zia", "check_template", template, { "json": { "b": 1, "a": 2 } }, "error", null]),
        json!(["zscaler_zia", "check_template", template, { "json": { "c": 1, "a": 2 } }, "error.message", [wrong_set]]),
        json!(["zscaler_zia", "check_template", template, { "json": {}, "resp": { "version": "v2" } }, "error.message", [wrong_version]]),
        json!(["zscaler_zia", "check_template", sets, { "json": { "b": 1, "a": 2 } }, "error", null]),
        json!(["zscaler_zia", "check_record_version", dlp, { "zscaler_zia": { "email_dlp": { "version": "v1" } } }, "error", null]),
        json!(["zscaler_zia", "check_record_version", dlp, { "zscaler_zia": { "email_dlp": {} } }, "error.message", [no_version]]),
        json!(["zscaler_zia", "escape_bare_percents", fields, { "json": { "f": "5% off%20now%" } }, "json.f", "5%25 off%20now%25"]),
    ]
}

#[test]
fn a_registered_runner_writes_its_scripts_fields() {
    let wrong: Vec<String> = rows()
        .iter()
        .filter_map(|row| {
            let [source, name, params, event, path, expected] = row.as_array()?.as_slice() else {
                panic!("a row of six: {row}");
            };
            let entry = bespoke::entries()
                .find(|entry| source == entry.source && name == entry.name)
                .unwrap_or_else(|| panic!("no runner {source} {name}"));
            let mut event = Event::new(event.clone());
            (entry.run)(&mut event, params);
            let held = path
                .as_str()
                .and_then(|path| event.get(path).or_else(|| event.as_value().get(path)));
            (held != Some(expected).filter(|expected| !expected.is_null()))
                .then(|| format!("{source} {name}: {path} is {held:?}, not {expected}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
