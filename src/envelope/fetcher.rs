// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! A record from dfe-fetcher or dfe-receiver, laid out as the agent input each
//! pipeline was written for.
//!
//! Both put a provider's record at the top level with their own stamps beside
//! it. An agent input puts the record where its pipeline reads it, and what it
//! knows of the log group, object or message on fields of its own.

use dfe_runtime::Event;
use serde_json::{Map, Value, json};

use super::{dress_graph_record, epoch_stamp, hyperi_agent};

/// The fetcher's stamps that stay on the event.
///
/// dfe-loader takes a row's table from `_source` and its tenant from `_org_id`,
/// and dfe-engine compiles a fetched source's routing rule on `_source_fetcher`.
pub const FETCHER_KEPT_KEYS: [&str; 3] = ["_source", "_source_fetcher", "_org_id"];

/// The fetcher's stamps that describe the delivery alone, so they are removed.
pub const FETCHER_DROPPED_KEYS: [&str; 2] = ["_timestamp_fetcher", "_timestamp_received"];

/// The stamps dfe-receiver writes on a record, which stay at the top level.
const RECEIVER_STAMPS: [&str; 6] = [
    "_source",
    "_org_id",
    "_timestamp_received",
    "_source_original",
    "_org_id_original",
    "_timestamp_received_original",
];

/// Where a pipeline reads the record its agent input fetched.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Payload {
    /// The record as JSON text at this path.
    Text(&'static str),
    /// The record as an object at this path.
    Object(&'static str),
    /// The record's own fields at the top level.
    Fields,
    /// The agent's own document, whose fields stay where they are.
    AsSent,
}

impl Payload {
    /// Where a line that is no record goes. A pipeline that reads an object
    /// can't parse one, so it stays readable in `message`.
    const fn line_path(self) -> &'static str {
        match self {
            Self::Text(path) => path,
            Self::Object(_) | Self::Fields | Self::AsSent => "message",
        }
    }
}

/// What an agent input knows beside the record, each on its own path.
type Fields = Vec<(&'static str, Value)>;

/// The most fields one row adds: a log event's nine and three for its object
/// or message.
const FIELDS_MAX: usize = 12;

/// Packages whose every data stream takes the agent's own document: the
/// pipeline reads no `message`, or the agent builds the document either way.
const AGENT_PACKAGES: &[&str] = &[
    "airflow",
    "apache_spark",
    "auditd",
    "auditd_manager",
    "azure_application_insights",
    "azure_metrics",
    "bluecoat",
    "cef",
    "cisco_meraki_metrics",
    "claude_code",
    "claude_cowork",
    "cloud_asset_inventory",
    "cloud_defend",
    "cloud_security_posture",
    "cockroachdb",
    "contrast_security",
    "couchdb",
    "cylance",
    "elastic_package_registry",
    "endace",
    "entityanalytics_ad",
    "entityanalytics_entra_id",
    "entityanalytics_okta",
    "ess_billing",
    "etcd",
    "fim",
    "fortinet_forticlient",
    "imperva",
    "influxdb",
    "juniper_junos",
    "juniper_netscreen",
    "kafka_connect",
    "keeper_security_siem_integration",
    "memcached",
    "microsoft_dnsserver",
    "netflow",
    "netscout",
    "network_traffic",
    "nvidia_gpu",
    "osquery_manager",
    "panw_metrics",
    "prisma_access",
    "prometheus",
    "radware",
    "redisenterprise",
    "syslog_router",
    "sysmon_linux",
    "system_audit",
    "thycotic_ss",
    "tomcat",
    "trendmicro",
    "varonis",
    "websphere_application_server",
    "windows",
];

/// The same, for data streams of packages that have others.
const AGENT_DATASETS: &[&str] = &[
    "activemq.broker",
    "activemq.queue",
    "activemq.topic",
    "apache_tomcat.cache",
    "apache_tomcat.connection_pool",
    "apache_tomcat.memory",
    "apache_tomcat.request",
    "apache_tomcat.session",
    "apache_tomcat.thread_pool",
    "aws.awshealth",
    "aws.billing",
    "aws.cloudwatch_metrics",
    "aws.dynamodb",
    "aws.ec2_metrics",
    "aws.kafka_metrics",
    "aws.kinesis",
    "aws.lambda",
    "aws.natgateway",
    "aws.rds",
    "aws.redshift",
    "aws.s3_daily_storage",
    "aws.s3_request",
    "aws.sqs",
    "aws.transitgateway",
    "aws.usage",
    "aws.vpn",
    "aws_bedrock.guardrails",
    "aws_bedrock.runtime",
    "aws_bedrock_agentcore.metrics",
    "aws_mq.activemq_metrics",
    "aws_mq.rabbitmq_metrics",
    "awsfirehose.metrics",
    "azure_ai_foundry.metrics",
    "azure_functions.metrics",
    "azure_openai.metrics",
    "cassandra.metrics",
    "claroty_ctd.event",
    "couchbase.bucket",
    "couchbase.cache",
    "couchbase.cbl_replication",
    "couchbase.cluster",
    "couchbase.database_stats",
    "couchbase.miscellaneous",
    "couchbase.query_index",
    "couchbase.resource",
    "couchbase.xdcr",
    "elastic_agent.status_change_logs",
    "elasticsearch.ingest_pipeline",
    "endpoint.linux",
    "envoyproxy.stats",
    "gcp.billing",
    "gcp.cloudrun_metrics",
    "gcp.cloudsql_mysql",
    "gcp.cloudsql_postgresql",
    "gcp.cloudsql_sqlserver",
    "gcp.compute",
    "gcp.dataproc",
    "gcp.firestore",
    "gcp.gke",
    "gcp.loadbalancing_metrics",
    "gcp.pubsub",
    "gcp.redis",
    "gcp.storage",
    "gcp_vertexai.metrics",
    "gcp_vertexai.prompt_response_logs",
    "grafana.metrics",
    "hadoop.cluster",
    "hadoop.datanode",
    "hadoop.namenode",
    "hadoop.node_manager",
    "hashicorp_vault.metrics",
    "hid_bravura_monitor.winlog",
    "hyperi.compliance",
    "ibmmq.qmgr",
    "istio.istiod_metrics",
    "istio.proxy_metrics",
    "kafka.consumer",
    "kafka.controller",
    "kafka.jvm",
    "kafka.log_manager",
    "kafka.network",
    "kafka.producer",
    "kafka.raft",
    "kafka.replica_manager",
    "kafka.topic",
    "kubernetes.container_logs",
    "logstash.pipeline",
    "logstash.plugins",
    "macos.audit",
    "macos.log",
    "microsoft_sqlserver.audit",
    "microsoft_sqlserver.availability_groups",
    "microsoft_sqlserver.performance",
    "microsoft_sqlserver.transaction_log",
    "mongodb_atlas.disk",
    "mongodb_atlas.hardware",
    "mongodb_atlas.process",
    "mysql.performance",
    "mysql.replica_status",
    "o365_metrics.app_registrations",
    "o365_metrics.entra_agent",
    "o365_metrics.entra_alerts",
    "o365_metrics.entra_features",
    "o365_metrics.entra_id_users",
    "o365_metrics.subscriptions",
    "o365_metrics.teams_call_quality",
    "o365_metrics.tenant_settings",
    "oracle.memory",
    "oracle.performance",
    "oracle.sysmetric",
    "oracle.system_statistics",
    "oracle.tablespace",
    "postgresql.activity",
    "spring_boot.gc",
    "spring_boot.memory",
    "spring_boot.threading",
    "system.application",
    "system.process",
    "system.security",
    "system.system",
    "vsphere.cluster",
    "vsphere.datastore",
    "vsphere.datastorecluster",
    "vsphere.host",
    "vsphere.network",
    "vsphere.resourcepool",
    "vsphere.virtualmachine",
];

/// Datasets whose line is a JSON record that can hold a `message` of its own.
const OWN_MESSAGE_DATASETS: &[&str] = &[
    "amazon_security_lake.event",
    "atlassian_cloud.audit",
    "backstage.logs",
    "beyondtrust_epm.event",
    "citrix_adc.system",
    "citrix_adc.vpn",
    "darktrace.system_status_alert",
    "ece.adminconsole",
    "elastic_security.alert",
    "gdacs.events",
    "github.audit",
    "gitlab.application",
    "gitlab.auth",
    "gitlab.sidekiq",
    "kolide.request",
    "netskope.alerts",
    "netskope.alerts_events_v2",
    "netskope.events",
    "nextron_thor.thor_forwarding",
    "symantec_endpoint_security.event",
    "symantec_endpoint_security.incident",
    "teleport.audit",
    "ti_ticura.indicator",
    "vectra_rux.audit",
    "withsecure_elements.security_events",
    "zeek.syslog",
];

/// Where the pipeline of `dataset` reads its record.
///
/// Most parse JSON out of `message`, so only the others are named.
fn payload(dataset: &str) -> Payload {
    match dataset {
        "o365.audit" => Payload::Object("o365audit"),
        "auth0.logs"
        | "bitdefender.push_notifications"
        | "carbonblack_edr.log"
        | "cisco_meraki.events"
        | "gigamon.ami"
        | "jamf_pro.events"
        | "jamf_protect.alerts"
        | "ti_anomali.intelligence"
        | "ti_anomali.threatstream"
        | "wiz.defend" => Payload::Object("json"),
        "zoom.webhook" => Payload::Object("zoom"),
        "doppler.activity" | "doppler.secret_read" => Payload::Object("doppler"),
        "jamf_pro.inventory"
        | "tenable_ot_security.assets"
        | "tenable_ot_security.events"
        | "tenable_ot_security.system_log" => Payload::Object("message"),
        "mongodb_atlas.alert" | "mongodb_atlas.organization" | "mongodb_atlas.project" => {
            Payload::Object("response")
        }
        "agentless_hello_world.mock_counter"
        | "doppel.alerts"
        | "entro.audit"
        | "ti_opencti.indicator"
        | "ti_strider.indicator" => Payload::Fields,
        "beyondinsight_password_safe.asset"
        | "beyondinsight_password_safe.managedaccount"
        | "beyondinsight_password_safe.managedsystem"
        | "beyondinsight_password_safe.session"
        | "beyondinsight_password_safe.useraudit" => Payload::Text("event.original"),
        "o365_metrics.active_users_services_user_counts" => {
            Payload::Text("active_users_services_user_counts")
        }
        "o365_metrics.mailbox_usage_detail" => Payload::Text("mailbox_usage_detail"),
        "o365_metrics.mailbox_usage_quota_status" => Payload::Text("mailbox_usage_quota_status"),
        "o365_metrics.onedrive_usage_account_counts" => {
            Payload::Text("onedrive_usage_account_counts")
        }
        "o365_metrics.onedrive_usage_file_counts" => Payload::Text("onedrive_usage_file_counts"),
        "o365_metrics.onedrive_usage_storage" => Payload::Text("onedrive_usage_storage"),
        "o365_metrics.outlook_activity" => Payload::Text("outlook_activity"),
        "o365_metrics.sharepoint_site_usage_detail" => {
            Payload::Text("sharepoint_site_usage_detail")
        }
        "o365_metrics.sharepoint_site_usage_storage" => {
            Payload::Text("sharepoint_site_usage_storage")
        }
        "o365_metrics.teams_device_usage_user_counts" => {
            Payload::Text("teams_device_usage_user_counts")
        }
        "o365_metrics.teams_user_activity_user_counts" => {
            Payload::Text("teams_user_activity_user_counts")
        }
        "o365_metrics.viva_engage_device_usage_user_counts" => {
            Payload::Text("viva_engage_device_usage_user_counts")
        }
        _ => {
            let package = dataset
                .split_once('.')
                .map_or(dataset, |(package, _)| package);
            if AGENT_PACKAGES.binary_search(&package).is_ok()
                || AGENT_DATASETS.binary_search(&dataset).is_ok()
            {
                Payload::AsSent
            } else {
                Payload::Text("message")
            }
        }
    }
}

/// Lay the row out as the pipeline of `dataset` reads it, with the kept stamps
/// beside it.
///
/// A log line is text where the pipeline reads its text, whatever framed it,
/// and a `CloudWatch` datapoint is under `aws`. Any other row is the
/// provider's record. Returns the line where it went to a field other than
/// `message` or `event.original`.
///
/// # Errors
///
/// Returns [`crate::Error`] if a field cannot be set on the event.
pub(super) fn unwrap(event: &mut Event, dataset: &str) -> crate::Result<Option<String>> {
    let payload = payload(dataset);
    let path = payload.line_path();
    let elsewhere = path != "message" && path != "event.original";
    let kept = |line: &Value| line.as_str().filter(|_| elsewhere).map(str::to_owned);
    if !event.as_value().is_object() {
        let line = text_of(event.as_value_mut().take());
        let moved = kept(&line);
        *event.as_value_mut() = Value::Object(Map::new());
        event.set(path, line)?;
        return Ok(moved);
    }
    let Some(row) = event.as_value_mut().as_object_mut() else {
        return Ok(None);
    };
    let mut moved = None;
    // The record's own keys keep their order, which is the order they are read in.
    let stamped = FETCHER_KEPT_KEYS.map(|key| row.shift_remove(key));
    for key in FETCHER_DROPPED_KEYS {
        row.shift_remove(key);
    }
    let object = row.shift_remove("_dfe_fetcher_object");
    let pubsub = row.shift_remove("_dfe_fetcher_pubsub");

    let mut fields = Vec::with_capacity(FIELDS_MAX);
    if holds_all(row, &LOG_EVENT) {
        lift_log_event(row, &mut fields);
    } else if holds_all(row, &DATAPOINT) {
        lift_datapoint(row, &mut fields);
    } else if let Some(line) = take_line(row, payload, pubsub.is_some()) {
        moved = kept(&line);
        event.set(path, line)?;
    } else {
        dress_graph_record(dataset, row);
        place(event, payload)?;
    }

    if let Some(object) = object {
        object_fields(&object, &mut fields);
    }
    if let Some(pubsub) = pubsub {
        pubsub_fields(pubsub, &mut fields);
    }
    for (path, value) in fields {
        if !value.is_null() && value.as_str() != Some("") {
            // The row's own value wins, so a field that would sit under one is left off.
            let _ = event.set_if_absent(path, value);
        }
    }
    for (key, value) in FETCHER_KEPT_KEYS.into_iter().zip(stamped) {
        if let Some(value) = value {
            event.set(key, value)?;
        }
    }
    Ok(moved)
}

/// Move what dfe-receiver left of a record to where the pipeline of `dataset`
/// reads it. One already there, or an agent's own document, stays as sent. Returns the line
/// where this moved it out of `message`.
///
/// # Errors
///
/// Returns [`crate::Error`] if a field cannot be set on the event.
pub(super) fn place_sent(
    event: &mut Event,
    dataset: &str,
    line: bool,
) -> crate::Result<Option<String>> {
    let payload = payload(dataset);
    // A line from `log`, hyperi-agent or a marked transport is never a record, and nor is
    // Filebeat's document.
    let agents = event
        .as_value()
        .as_object()
        .is_some_and(hyperi_agent::is_line);
    let filebeat = event.get_str("agent.type") == Some("filebeat") && event.has("input.type");
    let whole = !line && !agents && !filebeat && is_record(event, dataset);
    // A document an agent built keeps its fields where they are.
    let is_built = event.has_value("agent.type") && !agents;
    if payload == Payload::AsSent || (is_built && !whole) {
        return Ok(None);
    }
    if !whole {
        if let Some(Value::String(_) | Value::Object(_)) = event.get("message") {
            // Copied only where the pipeline reads another field, which few do.
            let moves = matches!(
                payload,
                Payload::Text(path) | Payload::Object(path)
                    if path != "message" && path != "event.original"
            );
            let sent = event
                .get_str("message")
                .filter(|_| moves)
                .map(str::to_owned);
            place_line(event, payload)?;
            return Ok(sent.filter(|_| !event.has("message")));
        }
        if let Payload::Text(path) | Payload::Object(path) = payload
            && event.get(path).is_some()
        {
            return Ok(None);
        }
    }
    let Some(record) = event.as_value_mut().as_object_mut() else {
        return Ok(None);
    };
    let stamps = RECEIVER_STAMPS.map(|key| record.shift_remove(key));
    if !record.is_empty() {
        dress_graph_record(dataset, record);
        place(event, payload)?;
    }
    for (key, value) in RECEIVER_STAMPS.into_iter().zip(stamps) {
        if let Some(value) = value {
            event.set(key, value)?;
        }
    }
    Ok(None)
}

/// What a shipper or an agent puts beside a line of JSON, sorted.
const SHIPPER_KEYS: [&str; 35] = [
    "@timestamp",
    "agent",
    "agent.type",
    "cloud",
    "container",
    "container_id",
    "container_name",
    "data_stream",
    "date",
    "docker",
    "ecs",
    "elastic_agent",
    "event",
    "fields",
    "file",
    "fileset",
    "host",
    "hostname",
    "input",
    "input.type",
    "kubernetes",
    "labels",
    "log",
    "observer",
    "path",
    "process",
    "service",
    "source",
    "span",
    "stream",
    "tag",
    "tags",
    "time",
    "timestamp",
    "trace",
];

/// What every record of `dataset` holds, or nothing where that is not known.
fn marks(dataset: &str) -> &'static [&'static str] {
    match dataset {
        "amazon_security_lake.event" => &["class_uid"],
        "atlassian_cloud.audit" => &["attributes", "type"],
        "backstage.logs" => &["level", "service"],
        "citrix_adc.system" | "citrix_adc.vpn" => &["errorcode"],
        "darktrace.system_status_alert" => &["alert_name"],
        "ece.adminconsole" => &["log", "process"],
        "elastic_security.alert" => &["kibana.alert.uuid"],
        "gdacs.events" => &["geometry", "properties"],
        "github.audit" => &["action"],
        "gitlab.application" => &["severity", "time"],
        "gitlab.auth" => &["correlation_id"],
        "gitlab.sidekiq" => &["jid"],
        "kolide.request" => &["data", "event"],
        "netskope.alerts" | "netskope.events" => &["netskope"],
        "netskope.alerts_events_v2" => &["record_type"],
        "nextron_thor.thor_forwarding" => &["scanid"],
        "symantec_endpoint_security.event" => &["type_id"],
        "symantec_endpoint_security.incident" => &["incident_uid"],
        "teleport.audit" => &["code", "event"],
        "ti_ticura.indicator" => &["ticura"],
        "vectra_rux.audit" => &["event_action"],
        "withsecure_elements.security_events" => &["persistenceTimestamp"],
        "zeek.syslog" => &["uid"],
        _ => &[],
    }
}

/// Whether `record` holds every one of its dataset's `marks`, where they are known.
fn holds(record: &Map<String, Value>, marks: &[&str]) -> bool {
    !marks.is_empty() && marks.iter().all(|key| record.contains_key(*key))
}

/// The datasets whose pipelines read only a JSON line, so a record with plain text in
/// `message` is that line.
const JSON_LINE_DATASETS: [&str; 4] = [
    "elasticsearch.audit",
    "elasticsearch.deprecation",
    "elasticsearch.server",
    "elasticsearch.slowlog",
];

/// Whether the event is a whole record whose `message` is one of its fields.
fn is_record(event: &Event, dataset: &str) -> bool {
    let json_line = JSON_LINE_DATASETS.contains(&dataset);
    if !json_line && OWN_MESSAGE_DATASETS.binary_search(&dataset).is_err() {
        return false;
    }
    // JSON text beside nothing but a shipper's fields is the line, and beside any other it is text.
    let json = match event.get("message") {
        Some(Value::String(line)) => line.trim_start().starts_with('{'),
        Some(Value::Object(_)) if !json_line => false,
        _ => return false,
    };
    if json && json_line {
        return false;
    }
    let Some(record) = event.as_value().as_object() else {
        return false;
    };
    // A line that is itself the source's record says so, whatever a shipper put beside it.
    let marks = marks(dataset);
    // A shipper can write every mark some datasets have.
    let is_marked = holds(record, marks)
        && marks
            .iter()
            .any(|key| SHIPPER_KEYS.binary_search(key).is_err());
    if json && !is_marked && record_in_message(event).is_some_and(|line| holds(&line, marks)) {
        return false;
    }
    Some(record).is_some_and(|record| {
        record.keys().any(|key| {
            let key = key.as_str();
            key != "message"
                && !RECEIVER_STAMPS.contains(&key)
                && key != "@timestamp"
                && !(json && SHIPPER_KEYS.binary_search(&key).is_ok())
        })
    })
}

/// Move a `message` the pipeline doesn't read to the place it does.
fn place_line(event: &mut Event, payload: Payload) -> crate::Result<()> {
    match payload {
        Payload::Text("message") => {
            // A structured body is the record, which the pipeline reads as text.
            if let Some(Value::Object(_)) = event.get("message")
                && let Some(record) = event.remove("message")
            {
                event.set("message", text_of(record))?;
            }
        }
        Payload::Text(path) => {
            if event.get(path).is_none()
                && let Some(line) = event.remove("message")
            {
                event.set(path, text_of(line))?;
            }
        }
        Payload::Object(path) => {
            if (path == "message" || event.get(path).is_none())
                && let Some(record) = record_in_message(event)
            {
                event.remove("message");
                event.set(path, Value::Object(record))?;
            }
        }
        Payload::Fields => {
            if let Some(mut record) = record_in_message(event) {
                drop_scalar_parents(&mut record);
                event.remove("message");
                if let Some(held) = event.as_value_mut().as_object_mut() {
                    held.extend(record);
                }
            }
        }
        Payload::AsSent => {}
    }
    Ok(())
}

/// The object `message` holds, as sent or as JSON text.
fn record_in_message(event: &Event) -> Option<Map<String, Value>> {
    match event.get("message")? {
        Value::Object(record) => Some(record.clone()),
        Value::String(line) if line.trim_start().starts_with('{') => {
            match Event::from_json(line).ok()?.into_value() {
                Value::Object(record) => Some(record),
                _ => None,
            }
        }
        _ => None,
    }
}

/// A line as the text its pipeline parses.
fn text_of(line: Value) -> Value {
    match line {
        Value::String(_) => line,
        parsed => Value::String(parsed.to_string()),
    }
}

/// Move the record to where its pipeline reads it.
fn place(event: &mut Event, payload: Payload) -> crate::Result<()> {
    let record = event.as_value_mut();
    let (path, value) = match payload {
        Payload::AsSent => return Ok(()),
        Payload::Fields => {
            if let Some(row) = record.as_object_mut() {
                drop_scalar_parents(row);
            }
            return Ok(());
        }
        // A provider that sends a bare line has it in `message` already.
        Payload::Text("message") if holds_only(record, "message") => return Ok(()),
        Payload::Text(path) => (path, Value::String(record.to_string())),
        Payload::Object(path) => (path, record.take()),
    };
    *record = Value::Object(Map::new());
    event.set(path, value)?;
    Ok(())
}

/// Drop a scalar under a name an agent writes its own object to.
fn drop_scalar_parents(record: &mut Map<String, Value>) {
    for key in ["agent", "data_stream", "event", "input"] {
        if record.get(key).is_some_and(|held| !held.is_object()) {
            record.shift_remove(key);
        }
    }
}

/// Whether `value` is an object with the string `key` and nothing else.
fn holds_only(value: &Value, key: &str) -> bool {
    value
        .as_object()
        .is_some_and(|row| row.len() == 1 && row.get(key).is_some_and(Value::is_string))
}

/// The line of a row that the fetcher could not read as JSON, or that holds
/// nothing else where the pipeline reads text.
fn take_line(row: &mut Map<String, Value>, payload: Payload, from_pubsub: bool) -> Option<Value> {
    if let Some(line) = row.shift_remove("_dfe_fetcher_raw_line") {
        row.shift_remove("_dfe_fetcher_parse_error");
        return Some(line);
    }
    let key = if from_pubsub { "data" } else { "line" };
    let alone = matches!(payload, Payload::Text(_) | Payload::AsSent)
        && row.len() == 1
        && row.get(key).is_some_and(Value::is_string);
    alone.then(|| row.shift_remove(key)).flatten()
}

/// What every `CloudWatch` Logs `FilterLogEvents` event holds. A provider's own
/// record shares two or three of these names.
const LOG_EVENT: [&str; 5] = [
    "eventId",
    "ingestionTime",
    "logStreamName",
    "message",
    "timestamp",
];

/// What every `CloudWatch` metric datapoint holds.
const DATAPOINT: [&str; 7] = [
    "dimensions",
    "metric_name",
    "namespace",
    "stat",
    "timestamp",
    "unit",
    "value",
];

/// Whether the row has every one of `keys`.
fn holds_all(row: &Map<String, Value>, keys: &[&str]) -> bool {
    row.len() >= keys.len() && keys.iter().all(|key| row.contains_key(*key))
}

/// Leave the log event's line in `message`, and add what the `CloudWatch`
/// input knows about it to `fields`.
///
/// The fetcher has parsed a JSON line, and every pipeline parses its own.
fn lift_log_event(log: &mut Map<String, Value>, fields: &mut Fields) {
    match log.get_mut("message") {
        Some(Value::Null) => {
            log.shift_remove("message");
        }
        Some(line) => *line = text_of(line.take()),
        None => {}
    }
    fields.push(("cloud.provider", json!("aws")));
    let named = |key: &str| log.get(key).and_then(Value::as_str);
    if let (Some(group), Some(stream)) = (named("logGroupName"), named("logStreamName")) {
        fields.push(("log.file.path", json!(format!("{group}/{stream}"))));
    }
    for (key, path) in [
        ("timestamp", "@timestamp"),
        ("ingestionTime", "aws.cloudwatch.ingestion_time"),
    ] {
        let stamp = log.shift_remove(key);
        let stamp = stamp.and_then(|at| epoch_stamp(&at, 1.0));
        fields.extend(stamp.map(|stamp| (path, stamp)));
    }
    // Pipelines rename the record's own id and account onto `event.id` and
    // `cloud.account.id`, and a rename onto a field that is there fails.
    for (key, path) in [
        ("eventId", "aws.cloudwatch.event_id"),
        ("logGroupName", "aws.cloudwatch.log_group"),
        ("logStreamName", "aws.cloudwatch.log_stream"),
        ("awsAccountId", "aws.cloudwatch.account_id"),
        ("awsRegion", "cloud.region"),
    ] {
        fields.extend(log.shift_remove(key).map(|value| (path, value)));
    }
}

/// Add the datapoint to `fields` as the agent's `cloudwatch` metricset writes
/// one: `aws.<service>.metrics.<name>.<statistic>`.
fn lift_datapoint(row: &mut Map<String, Value>, fields: &mut Fields) {
    let point: Map<String, Value> = DATAPOINT
        .iter()
        .filter_map(|key| row.shift_remove_entry(*key))
        .collect();
    let text = |key: &str| point.get(key).and_then(Value::as_str).unwrap_or_default();
    let namespace = text("namespace");
    let service = namespace.rsplit('/').next().unwrap_or_default();
    let statistic = match text("stat") {
        "Average" => "avg",
        "Sum" => "sum",
        "Maximum" => "max",
        "Minimum" => "min",
        "SampleCount" => "count",
        other => other,
    };
    let metric = text("metric_name").replace('.', "_");
    let value = point.get("value").cloned().unwrap_or_default();

    let dimensions: Map<String, Value> = point
        .get("dimensions")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|pair| Some((pair.get("Name")?.as_str()?, pair.get("Value")?)))
        .map(|(name, value)| (name.to_owned(), value.clone()))
        .collect();
    let mut aws = json!({
        "cloudwatch": { "namespace": namespace },
        "dimensions": dimensions,
    });
    // A namespace of the operator's own can end in either name above.
    aws[service.to_lowercase()]["metrics"] = json!({ metric: { statistic: value } });
    let stamp = point.get("timestamp").and_then(|at| epoch_stamp(at, 1.0));
    fields.extend([("aws", aws), ("cloud.provider", json!("aws"))]);
    fields.extend(stamp.map(|stamp| ("@timestamp", stamp)));
}

/// Add what an object store input knows about the object a row came out of.
fn object_fields(object: &Value, fields: &mut Fields) {
    let named = |key: &str| object.get(key).and_then(Value::as_str);
    let (Some(bucket), Some(key)) = (named("bucket"), named("key")) else {
        return;
    };
    let provider = named("provider").unwrap_or("s3");
    let path = format!("{provider}://{bucket}/{key}");
    fields.push(("log.file.path", json!(path)));
    if provider == "s3" {
        fields.push(("aws.s3.bucket.name", json!(bucket)));
        fields.push(("aws.s3.object.key", json!(key)));
    }
}

/// Add what the Pub/Sub input knows about the message a row came out of.
fn pubsub_fields(mut message: Value, fields: &mut Fields) {
    for (key, path) in [
        ("message_id", "event.id"),
        ("publish_time", "@timestamp"),
        ("attributes", "labels"),
    ] {
        let Some(value) = message.get_mut(key).map(Value::take) else {
            continue;
        };
        if value.as_object().is_none_or(|members| !members.is_empty()) {
            fields.push((path, value));
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::registry;

    #[test]
    fn json_text_is_decoded_within_the_records_budget() {
        let text = format!("{{\"a\":[{}0]}}", "0,".repeat(2_000_000));
        let event = Event::new(serde_json::json!({ "message": text }));
        let _budget = dfe_runtime::Budget::start();
        assert!(record_in_message(&event).is_none());
        assert!(dfe_runtime::Budget::kept().is_err());
    }

    #[test]
    fn a_providers_own_record_keeps_its_json_message_as_text() {
        let dataset = "github.audit";
        for (name, sent, whole) in [
            (
                "a record with a JSON message",
                serde_json::json!({ "actor": "alice", "message": "{\"actor\":\"bob\"}" }),
                true,
            ),
            (
                "a record with an object message",
                serde_json::json!({ "attributes": {}, "message": { "format": "simple" } }),
                true,
            ),
            (
                "the source's own line beside a field no list names",
                serde_json::json!({ "cluster": "a", "message": "{\"action\":\"x\"}" }),
                false,
            ),
            (
                "a record of the source whose message is another",
                serde_json::json!({ "action": "a", "message": "{\"action\":\"b\"}" }),
                true,
            ),
            (
                "a line a shipper wrapped",
                serde_json::json!({ "message": "{}", "stream": "stdout", "tag": "a" }),
                false,
            ),
        ] {
            assert_eq!(is_record(&Event::new(sent), dataset), whole, "{name}");
        }
    }

    #[test]
    fn a_line_beside_a_field_no_list_names_is_still_the_line() {
        let line = serde_json::json!({"process": {"pid": 1}, "log": {"level": "INFO"}});
        for (dataset, message) in [
            ("ece.adminconsole", serde_json::json!(line.to_string())),
            ("elasticsearch.server", line.clone()),
            ("elasticsearch.server", serde_json::json!(line.to_string())),
        ] {
            let sent = serde_json::json!({
                "cluster": "a", "log": {"file": {"path": "/x"}}, "process": {"pid": 2},
                "message": message,
            });
            assert!(
                !is_record(&Event::new(sent), dataset),
                "{dataset}: {message}"
            );
        }
        let own = serde_json::json!({"cluster": "a", "log": {}, "process": {}, "message": "{}"});
        assert!(is_record(&Event::new(own), "ece.adminconsole"));
    }

    #[test]
    fn an_agents_document_is_never_moved_whole() {
        let sent = serde_json::json!({
            "agent": { "type": "filebeat" }, "input": { "type": "log" }, "message": "plain",
        });
        let mut event = Event::new(sent.clone());
        place_sent(&mut event, "github.audit", false).expect("placed");
        assert_eq!(event.as_value(), &sent);
    }

    /// The generated transform of `source`, with every file beside it.
    fn code_of(source: &str) -> String {
        let module = source
            .split('.')
            .nth(1)
            .expect("filebeat.<module>.<pipeline>");
        let root = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/crates/dfe-transforms/src/filebeat"
        );
        let plain = std::path::Path::new(root).join(module);
        let dir = if plain.is_dir() {
            plain
        } else {
            std::path::Path::new(root).join(format!("_{module}"))
        };
        std::fs::read_dir(&dir)
            .unwrap_or_else(|e| panic!("{source}: {e}"))
            .map(|entry| std::fs::read_to_string(entry.expect("an entry").path()).expect("code"))
            .collect()
    }

    /// Serialising a record into `message` would destroy an agent's document for
    /// a pipeline that never reads it.
    #[test]
    fn a_pipeline_that_reads_no_message_never_has_a_record_serialised_there() {
        for source in registry::sources() {
            let dataset = registry::dataset(source).expect("dataset");
            // Its script reads `message`, and is compiled, so no literal names it.
            let scripted = dataset == "awsfirehose.logs";
            if !scripted && payload(dataset) == Payload::Text("message") {
                assert!(code_of(source).contains("\"message\""), "{source}");
            }
        }
    }

    /// Both tables are searched by halves, and a name no source has places nothing.
    #[test]
    fn the_agent_tables_are_sorted_and_name_registered_sources() {
        assert!(AGENT_PACKAGES.is_sorted() && AGENT_DATASETS.is_sorted());
        assert!(OWN_MESSAGE_DATASETS.is_sorted() && SHIPPER_KEYS.is_sorted());
        let datasets: Vec<&str> = registry::sources().filter_map(registry::dataset).collect();
        for name in AGENT_DATASETS.iter().chain(OWN_MESSAGE_DATASETS) {
            assert!(datasets.contains(name), "{name}");
        }
        for package in AGENT_PACKAGES {
            let prefix = format!("{package}.");
            assert!(datasets.iter().any(|d| d.starts_with(&prefix)), "{package}");
        }
    }
}
