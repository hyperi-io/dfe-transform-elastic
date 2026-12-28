// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! Every variant the fetcher can feed, given its rows as the fetcher frames them.
//!
//! A pipeline reads its record from the one place Elastic's agent input puts it.
//! A row unwrapped to any other place parses to nothing and reports no error, so
//! each row has to come out with every field the agent's own document gives.

// A test asserts by panicking, which the workspace lints ban in library code.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

#[path = "detect_corpus/loader.rs"]
mod loader;

use std::collections::BTreeMap;

use dfe_transform_elastic::conf::SourceConf;
use dfe_transform_elastic::envelope::{EnvelopeSetting, Resolver};
use dfe_transform_elastic::pipeline::transform_batch_resolved;
use dfe_transform_elastic::registry;
use serde_json::{Map, Value, json};

/// Keys a capture has beside its record: the agent's metadata and the settings.
const METADATA: [&str; 18] = [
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
    "log",
    "metricset",
    "service",
    "tags",
];

/// The delivery's own fields, which the two routes fill differently.
const DELIVERY: [&str; 5] = [
    "agent.",
    "data_stream.",
    "event.ingested",
    "input.",
    "log.file.path",
];

/// `row` with the stamps the fetcher adds to every record.
fn stamped(source: &str, mut row: Map<String, Value>) -> Value {
    row.extend([
        ("_timestamp_fetcher".into(), json!(1_771_459_200_000_u64)),
        ("_timestamp_received".into(), json!(1_771_459_200_000_u64)),
        ("_source".into(), json!(source)),
        ("_source_fetcher".into(), json!("connection.unit")),
        ("_org_id".into(), json!("acme")),
    ]);
    Value::Object(row)
}

fn object(value: Value) -> Map<String, Value> {
    match value {
        Value::Object(object) => object,
        other => panic!("not an object: {other}"),
    }
}

/// `message` as a `CloudWatch` Logs unit delivers it, a JSON line parsed.
fn log_event(message: &Value) -> Map<String, Value> {
    object(json!({
        "logGroupName": "/aws/group",
        "logStreamName": "stream",
        "timestamp": 1_700_000_000_123_u64,
        "ingestionTime": 1_700_000_001_456_u64,
        "eventId": "37",
        "awsAccountId": "210987654321",
        "awsRegion": "ap-southeast-4",
        "message": message,
    }))
}

/// `row` as an object store unit delivers it, out of the object `key`.
fn from_object(mut row: Map<String, Value>, key: &str) -> Map<String, Value> {
    let object = json!({ "provider": "s3", "bucket": "logs", "key": key, "size": 1 });
    row.insert("_dfe_fetcher_object".into(), object);
    row
}

/// `row` as a Pub/Sub unit delivers it, `text` being the message's own.
fn from_pubsub(mut row: Map<String, Value>, text: &str) -> Map<String, Value> {
    if row.remove("line").is_some() {
        row.insert("data".into(), json!(text));
    }
    let message = json!({
        "subscription": "projects/p/subscriptions/s",
        "message_id": "42",
        "publish_time": "2023-11-14T22:13:20.123Z",
        "attributes": { "logging.googleapis.com/timestamp": "2023-11-14T22:13:20Z" },
        "ordering_key": null,
    });
    row.insert("_dfe_fetcher_pubsub".into(), message);
    row
}

/// A capture of a metric document, one pair of agent document and row a datapoint.
fn datapoints(doc: &Value) -> Vec<(Value, Map<String, Value>)> {
    let namespace = doc.pointer("/aws/cloudwatch/namespace");
    let Some(namespace) = namespace.and_then(Value::as_str) else {
        return Vec::new();
    };
    let service = namespace.rsplit('/').next().unwrap_or_default();
    let service = service.to_lowercase();
    let dimensions = doc.pointer("/aws/dimensions").cloned().unwrap_or_default();
    let pairs: Vec<Value> = dimensions
        .as_object()
        .into_iter()
        .flatten()
        .map(|(name, value)| json!({ "Name": name, "Value": value }))
        .collect();
    let metrics = doc.pointer(&format!("/aws/{service}/metrics"));
    let mut found = Vec::new();
    for (metric, statistics) in metrics.and_then(Value::as_object).into_iter().flatten() {
        for (short, stat) in [("avg", "Average"), ("sum", "Sum")] {
            let Some(value) = statistics.get(short).and_then(Value::as_f64) else {
                continue;
            };
            let mut beats = json!({ "aws": {
                "cloudwatch": { "namespace": namespace },
                "dimensions": dimensions,
            } });
            beats["aws"][&service] = json!({ "metrics": { metric: { short: value } } });
            let row = datapoint(namespace, metric, &pairs, value, stat);
            found.push((beats, object(row)));
        }
    }
    found
}

/// One `CloudWatch` metric reading as its unit delivers it.
fn datapoint(namespace: &str, metric: &str, dimensions: &[Value], value: f64, stat: &str) -> Value {
    json!({
        "namespace": namespace,
        "metric_name": metric,
        "dimensions": dimensions,
        "unit": "None",
        "timestamp": 1_700_000_000_123_u64,
        "value": value,
        "stat": stat,
    })
}

/// What the agent's input hands the pipeline for one capture, beside each row
/// the fetcher can deliver the same record as.
fn deliveries(source: &str, doc: &Value) -> Vec<(Value, Map<String, Value>)> {
    if doc.pointer("/aws/dimensions").is_some() {
        return datapoints(doc);
    }
    // Firehose's metric document, which no unit of the fetcher sends.
    if doc.get("agent.type").is_some() {
        return Vec::new();
    }
    let record: Map<String, Value> = doc
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(key, _)| !METADATA.contains(&key.as_str()))
        .map(|(key, value)| (key.clone(), value.clone()))
        .collect();
    let place = place(doc);
    let value = match place {
        "" if record.is_empty() => return Vec::new(),
        "" => return vec![(Value::Object(record.clone()), record)],
        "event.original" => doc["event"]["original"].clone(),
        _ => record[place].clone(),
    };
    let at_place = |value: Value| match place.split_once('.') {
        Some((parent, child)) => json!({ parent: { child: value } }),
        None => json!({ place: value }),
    };
    let text = match &value {
        Value::String(text) => text.as_str(),
        Value::Object(row) => return vec![(at_place(value.clone()), row.clone())],
        _ => return Vec::new(),
    };

    let object_path = doc.pointer("/log/file/path").and_then(Value::as_str);
    let path = object_path.unwrap_or("s3://logs/key");
    let (line, row, mut beats) = match serde_json::from_str::<Value>(text) {
        Ok(line) if line.is_object() => {
            let beats = at_place(json!(line.to_string()));
            (line.clone(), object(line), beats)
        }
        Err(_) if place == "message" => (
            value.clone(),
            object(json!({ "line": text })),
            at_place(value.clone()),
        ),
        _ => return Vec::new(),
    };
    let key = path.splitn(4, '/').last().unwrap_or(path);
    beats["log"] = json!({ "file": { "path": format!("s3://logs/{key}") } });
    let mut found = vec![(beats.clone(), from_object(row.clone(), key))];
    // A pipeline that reads the path has its records from objects alone.
    if object_path.is_some() {
        return found;
    }
    found.push((beats.clone(), row.clone()));
    beats["@timestamp"] = json!("2023-11-14T22:13:20.123Z");
    if source.starts_with("filebeat.gcp_") {
        let mut beats = beats.clone();
        beats["event"] = json!({ "id": "42" });
        found.push((beats, from_pubsub(row, text)));
    }
    if source.starts_with("filebeat.aws_") {
        beats["cloud"] = json!({ "region": "ap-southeast-4" });
        // `rows.content` on the unit says whether a JSON line comes parsed.
        if line.is_object() {
            found.push((beats.clone(), log_event(&json!(line.to_string()))));
        }
        found.push((beats, log_event(&line)));
    }
    found
}

/// Where a capture has its record: `message`, `event.original`, the one key an
/// agent's input made for it, or nowhere, for a record's own fields.
fn place(doc: &Value) -> &str {
    if doc.get("message").is_some_and(|message| !message.is_null()) {
        return "message";
    }
    if doc.pointer("/event/original").is_some() {
        return "event.original";
    }
    let mut keys = doc
        .as_object()
        .into_iter()
        .flatten()
        .filter(|(key, _)| !METADATA.contains(&key.as_str()));
    match (keys.next(), keys.next()) {
        (Some((key, value)), None)
            if value.is_string() || ["json", "o365audit", "response"].contains(&key.as_str()) =>
        {
            key
        }
        _ => "",
    }
}

/// The events `source` makes of `record`.
fn run(source: &str, conf: &SourceConf, setting: EnvelopeSetting, record: Value) -> Vec<Value> {
    let event = dfe_runtime::Event::new(record);
    let transform = registry::lookup(source).expect("registered");
    let resolver = resolver(source, setting);
    let (out, _, _) = transform_batch_resolved(transform, &resolver, conf, vec![event]);
    out.iter().map(|event| event.as_value().clone()).collect()
}

fn resolver(source: &str, setting: EnvelopeSetting) -> Resolver {
    let framing = registry::framing(source).expect("registered");
    Resolver::new(
        setting,
        framing,
        registry::dataset(source).expect("dataset"),
    )
}

fn leaves(prefix: &str, value: &Value, out: &mut BTreeMap<String, Value>) {
    match value {
        Value::Object(map) if !map.is_empty() => {
            for (key, child) in map {
                leaves(&format!("{prefix}{key}."), child, out);
            }
        }
        Value::Object(_) => {}
        leaf => {
            out.insert(prefix.trim_end_matches('.').to_owned(), leaf.clone());
        }
    }
}

/// The fields of the agent's events that the fetched ones lack or differ on,
/// with both values, and any error or framing key the fetched ones alone have.
fn lost(beats: &[Value], fetched: &[Value]) -> BTreeMap<String, String> {
    if beats.len() != fetched.len() {
        let counts = format!("{} not {}", fetched.len(), beats.len());
        return BTreeMap::from([("events".to_owned(), counts)]);
    }
    let mut lost = BTreeMap::new();
    for (beats, fetched) in beats.iter().zip(fetched) {
        let (mut want, mut got) = (BTreeMap::new(), BTreeMap::new());
        leaves("", beats, &mut want);
        leaves("", fetched, &mut got);
        for (path, value) in &got {
            let framing = ["_timestamp_", "_dfe_fetcher"]
                .iter()
                .any(|key| path.starts_with(key));
            let failed = path == "error.message" && !want.contains_key(path);
            if framing || failed {
                lost.insert(path.clone(), format!("{value:.60} not none"));
            }
        }
        want.retain(|path, _| !DELIVERY.iter().any(|ours| path.starts_with(ours)));
        for stamp in ["_source", "_source_fetcher", "_org_id"] {
            if !got.contains_key(stamp) {
                lost.insert(stamp.to_owned(), "gone".to_owned());
            }
        }
        for (path, value) in want {
            let found = got.get(&path);
            if found != Some(&value) {
                let found = found.map_or_else(|| "none".to_owned(), Value::to_string);
                lost.insert(path, format!("{found:.60} not {value:.60}"));
            }
        }
    }
    lost
}

/// `row` with every string that holds a JSON object or list parsed, as the
/// fetcher sends one unless its unit keeps the text.
fn opened(value: &Value) -> Value {
    match value {
        Value::Object(map) => Value::Object(
            map.iter()
                .map(|(key, value)| (key.clone(), opened(value)))
                .collect(),
        ),
        Value::Array(items) => items.iter().map(opened).collect(),
        Value::String(text) if text.trim_start().starts_with(['{', '[']) => {
            serde_json::from_str(text).map_or_else(|_| value.clone(), |inner| opened(&inner))
        }
        other => other.clone(),
    }
}

/// A datapoint for each metric variant, and where its value comes out.
const DATAPOINTS: [(&str, &str, &str, &str); 23] = [
    (
        "aws_rds",
        "AWS/RDS",
        "CPUUtilization",
        "/aws/rds/cpu/total/pct",
    ),
    (
        "aws_cloudwatch_metrics",
        "Shop/CloudWatch",
        "Latency",
        "/aws/cloudwatch/metrics/Latency/avg",
    ),
    (
        "aws_cloudwatch_metrics",
        "Shop/Dimensions",
        "Latency",
        "/aws/dimensions/metrics/Latency/avg",
    ),
    (
        "aws_bedrock_agentcore_metrics",
        "AWS/Bedrock-AgentCore",
        "Latency",
        "/aws/bedrock_agentcore/metrics/Latency/avg",
    ),
    (
        "aws_bedrock_guardrails",
        "AWS/Bedrock/Guardrails",
        "InvocationLatency",
        "/aws_bedrock/guardrails/invocation_latency",
    ),
    (
        "aws_bedrock_runtime",
        "AWS/Bedrock",
        "InvocationLatency",
        "/aws_bedrock/runtime/invocation_latency",
    ),
    (
        "aws_cloudwatch_metrics",
        "Shop/Checkout",
        "Latency",
        "/aws/checkout/metrics/Latency/avg",
    ),
    (
        "aws_dynamodb",
        "AWS/DynamoDB",
        "AccountMaxReads",
        "/aws/dynamodb/metrics/AccountMaxReads/avg",
    ),
    (
        "aws_ec2_metrics",
        "AWS/EC2",
        "CPUCreditUsage",
        "/aws/ec2/metrics/CPUCreditUsage/avg",
    ),
    (
        "aws_kafka_metrics",
        "AWS/Kafka",
        "BytesInPerSec",
        "/aws/kafka/metrics/BytesInPerSec/avg",
    ),
    (
        "aws_kinesis",
        "AWS/Kinesis",
        "GetRecords.Latency",
        "/aws/kinesis/metrics/GetRecords_Latency/avg",
    ),
    (
        "aws_lambda",
        "AWS/Lambda",
        "Duration",
        "/aws/lambda/metrics/Duration/avg",
    ),
    (
        "aws_mq_activemq_metrics",
        "AWS/AmazonMQ",
        "CpuUtilization",
        "/aws/amazonmq/metrics/CpuUtilization/avg",
    ),
    (
        "aws_mq_rabbitmq_metrics",
        "AWS/AmazonMQ",
        "QueueCount",
        "/aws/amazonmq/metrics/QueueCount/avg",
    ),
    (
        "aws_natgateway",
        "AWS/NATGateway",
        "PacketsInFromSource",
        "/aws/natgateway/metrics/PacketsInFromSource/avg",
    ),
    (
        "aws_rds",
        "AWS/RDS",
        "FreeableMemory",
        "/aws/rds/freeable_memory/bytes",
    ),
    (
        "aws_redshift",
        "AWS/Redshift",
        "HealthStatus",
        "/aws/redshift/metrics/HealthStatus/avg",
    ),
    (
        "aws_s3_daily_storage",
        "AWS/S3",
        "BucketSizeBytes",
        "/aws/s3_daily_storage/bucket/size/bytes",
    ),
    (
        "aws_s3_request",
        "AWS/S3",
        "FirstByteLatency",
        "/aws/s3_request/latency/first_byte/ms",
    ),
    (
        "aws_sqs",
        "AWS/SQS",
        "ApproximateNumberOfMessagesDelayed",
        "/aws/sqs/messages/delayed",
    ),
    (
        "aws_transitgateway",
        "AWS/TransitGateway",
        "BytesIn",
        "/aws/transitgateway/metrics/BytesIn/avg",
    ),
    (
        "aws_usage",
        "AWS/Usage",
        "CallCount",
        "/aws/usage/metrics/CallCount/avg",
    ),
    (
        "aws_vpn",
        "AWS/VPN",
        "TunnelState",
        "/aws/vpn/metrics/TunnelState/avg",
    ),
];

#[test]
fn a_metric_datapoint_reaches_each_pipeline_that_reads_one() {
    let mut wrong = Vec::new();
    for (module, namespace, metric, pointer) in DATAPOINTS {
        let source = format!("filebeat.{module}.default");
        let stage = [json!({ "Name": "Stage", "Value": "prod" })];
        let out = fetch(
            &source,
            datapoint(namespace, metric, &stage, 3.0, "Average"),
        );
        let value = out.pointer(pointer).and_then(Value::as_f64);
        // The pipeline is what turns `CloudWatch`'s percentage into a fraction.
        let want = if metric == "CPUUtilization" {
            0.03
        } else {
            3.0
        };
        if value != Some(want)
            || out["aws"]["dimensions"]["Stage"] != "prod"
            || (module == "aws_cloudwatch_metrics"
                && out["aws"]["cloudwatch"]["namespace"] != namespace)
        {
            wrong.push(format!("{source}: no {pointer} in {out}"));
        }
        assert_eq!(out["@timestamp"], "2023-11-14T22:13:20.123Z", "{source}");
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// `row` off the fetcher and through `source`.
fn fetch(source: &str, row: Value) -> Value {
    let row = stamped(source, object(row));
    let out = run(source, &SourceConf::default(), EnvelopeSetting::Auto, row);
    let [event] = &out[..] else {
        panic!("{source}: {} events", out.len());
    };
    event.clone()
}

/// Variants whose pipeline reads a record and leaves it, or a field it doesn't
/// know, where it was. The corpus test shows each one parses.
const LEAVE_IT: [&str; 18] = [
    "filebeat.agentless_hello_world_mock_counter.default",
    "filebeat.aws_cloudwatch_logs.default",
    "filebeat.aws_lambda_logs.default",
    "filebeat.azure_eventhub.default",
    "filebeat.azure_events.default",
    "filebeat.beyondinsight_password_safe_asset.default",
    "filebeat.beyondinsight_password_safe_managedaccount.default",
    "filebeat.beyondinsight_password_safe_managedsystem.default",
    "filebeat.beyondinsight_password_safe_session.default",
    "filebeat.beyondinsight_password_safe_useraudit.default",
    "filebeat.doppel_alerts.default",
    "filebeat.entro_audit.default",
    "filebeat.lumos_activity_logs.default",
    // It drops a record that came from no `/S3` object.
    "filebeat.lyve_cloud_audit.default",
    "filebeat.mimecast_siem_logs.v1_pipeline",
    "filebeat.mimecast_siem_logs.v2_pipeline",
    "filebeat.ti_opencti_indicator.default",
    "filebeat.ti_strider_indicator.default",
];

/// A pipeline takes its record out of the place it reads, so one that comes out
/// where it went in was never read. A new source that reads another place fails
/// here until `src/envelope/fetcher.rs` names that place.
#[test]
fn every_fetched_variant_reads_the_place_its_record_is_put() {
    let (mut unread, mut failed) = (Vec::new(), Vec::new());
    for source in loader::declaring("fetcher") {
        let module = source.split('.').nth(1).expect("a module");
        if DATAPOINTS.iter().any(|(name, ..)| *name == module) {
            continue;
        }
        let row = stamped(source, object(json!({ "zz_probe": "fetched" })));
        let mut event = dfe_runtime::Event::new(row);
        resolver(source, EnvelopeSetting::Auto)
            .resolve(&event)
            .delivery
            .apply(&mut event)
            .expect("unwraps");
        let (mut put, mut out) = (BTreeMap::new(), BTreeMap::new());
        leaves("", event.as_value(), &mut put);
        let transform = registry::lookup(source).expect("registered");
        if let Err(error) = transform.transform(&mut event) {
            failed.push(format!("{source}: {error}"));
            continue;
        }
        leaves("", event.as_value(), &mut out);
        put.retain(|path, value| {
            path.contains("zz_probe") || value.as_str().is_some_and(|v| v.contains("zz_probe"))
        });
        assert_eq!(put.len(), 1, "{source}: {put:?}");
        if put.iter().all(|(path, value)| out.get(path) == Some(value)) {
            unread.push(source);
        }
    }
    assert_eq!(unread, LEAVE_IT);
    assert_eq!(failed, Vec::<String>::new());
}

/// A module, one of its rows, and fields that come out of it by JSON pointer.
type Case = (&'static str, Value, &'static [(&'static str, &'static str)]);

/// Hold each row to the fields it should fill and the stamps it should keep.
fn fills(cases: Vec<Case>) {
    let mut wrong = Vec::new();
    for (module, row, want) in cases {
        let source = format!("filebeat.{module}.default");
        let out = fetch(&source, row);
        let stamps = [("/_source", source.as_str()), ("/_org_id", "acme")];
        for (pointer, value) in want.iter().copied().chain(stamps) {
            if out.pointer(pointer).and_then(Value::as_str) != Some(value) {
                wrong.push(format!("{module}: {pointer} is not {value:?} in {out}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// What the fetcher makes of a line that isn't JSON.
fn unread(line: &str) -> Value {
    json!({ "_dfe_fetcher_raw_line": line, "_dfe_fetcher_parse_error": "expected value" })
}

/// An AWS record for each framing and place, and fields that come out of it.
#[test]
fn a_fetched_record_fills_the_fields_its_pipeline_parses() {
    let waf = json!({
        "timestamp": 1_700_000_000_123_u64,
        "formatVersion": 1,
        "webaclId": "arn:aws:wafv2:us-east-1:123456789012:regional/webacl/example/a1b2",
        "action": "BLOCK",
        "httpRequest": { "clientIp": "203.0.113.12", "country": "AU", "uri": "/login", "httpMethod": "GET" },
    });
    let platform = json!({
        "time": "2026-01-01T00:00:00.000Z",
        "type": "platform.report",
        "record": { "requestId": "8f507cfc", "status": "success", "metrics": { "durationMs": 12.5 } },
    });
    let flow = "2 123456789012 eni-0a1b2c3d 203.0.113.12 10.0.0.5 49152 443 6 20 4249 \
                1767225600 1767225660 ACCEPT OK";
    let access = "79a5 example-bucket [06/Feb/2026:00:00:38 +0000] 192.0.2.3 79a5 3E57427F3EXAMPLE \
                  REST.GET.VERSIONING - \"GET /example-bucket?versioning HTTP/1.1\" 200 - 113 - 7 - \
                  \"-\" \"S3Console/0.4\" - s9lzHYrFp76ZVxRcpX9= SigV4 ECDHE-RSA-AES128-GCM-SHA256 \
                  AuthHeader example-bucket.s3.us-west-1.amazonaws.com TLSv1.2 - -";
    let lambda = "REPORT RequestId: 8f507cfc-xmpl-4697-b07a-ac58fc914c95\tDuration: 12.34 ms\t\
                  Billed Duration: 13 ms\tMemory Size: 128 MB\tMax Memory Used: 70 MB\t\n";
    let line = |text: &str| Value::Object(from_object(object(json!({ "line": text })), "a/b.gz"));
    let logged = |message: Value| Value::Object(log_event(&message));
    let mut other_store = line(flow);
    other_store["_dfe_fetcher_object"]["provider"] = json!("gcs");
    fills(vec![
        (
            "aws_waf",
            logged(waf.clone()),
            &[("/source/ip", "203.0.113.12"), ("/event/action", "BLOCK")],
        ),
        (
            "aws_waf",
            logged(json!(waf.to_string())),
            &[("/source/ip", "203.0.113.12"), ("/event/action", "BLOCK")],
        ),
        (
            "aws_vpcflow",
            logged(json!(flow)),
            &[
                ("/aws/vpcflow/version", "2"),
                ("/aws/cloudwatch/log_group", "/aws/group"),
                ("/aws/cloudwatch/account_id", "210987654321"),
                ("/aws/cloudwatch/event_id", "37"),
                ("/cloud/region", "ap-southeast-4"),
            ],
        ),
        (
            "aws_vpcflow",
            line(flow),
            &[
                ("/aws/vpcflow/version", "2"),
                ("/log/file/path", "s3://logs/a/b.gz"),
            ],
        ),
        (
            "aws_lambda_logs",
            logged(json!(lambda)),
            &[("/aws/lambda/event_type", "REPORT")],
        ),
        (
            "aws_lambda_logs",
            logged(platform.clone()),
            &[("/aws/lambda/request_id", "8f507cfc")],
        ),
        (
            "aws_lambda_logs",
            logged(json!(platform.to_string())),
            &[("/aws/lambda/request_id", "8f507cfc")],
        ),
        (
            "aws_s3access",
            line(access),
            &[
                ("/aws/s3access/bucket", "example-bucket"),
                ("/aws/s3/object/key", "a/b.gz"),
            ],
        ),
        (
            "aws_cloudtrail",
            json!({
                "eventVersion": "1.08", "eventTime": "2026-02-19T00:00:00Z", "eventSource": "iam.amazonaws.com",
                "eventName": "PutRolePolicy", "awsRegion": "us-east-1", "eventID": "e-1", "recipientAccountId": "123456789012",
                "requestParameters": { "roleName": "r", "policyDocument": "{\"Version\":\"2012-10-17\"}" },
            }),
            &[
                ("/event/id", "e-1"),
                (
                    "/aws/cloudtrail/flattened/request_parameters/policyDocument",
                    "{\"Version\":\"2012-10-17\"}",
                ),
            ],
        ),
        (
            "aws_guardduty",
            json!({
                "id": "f-1", "type": "Recon:EC2/PortProbeUnprotectedPort", "accountId": "123456789012", "region": "us-east-1",
                "severity": 2, "createdAt": "2026-02-19T00:00:00.000Z", "updatedAt": "2026-02-19T00:00:00.000Z",
                "service": { "additionalInfo": { "type": "default", "value": "{\"sample\":true}" } },
            }),
            &[
                ("/event/id", "f-1"),
                (
                    "/aws/guardduty/service/additional_info/value",
                    "{\"sample\":true}",
                ),
            ],
        ),
        (
            "aws_vpcflow",
            unread(flow),
            &[("/aws/vpcflow/version", "2")],
        ),
        (
            "aws_vpcflow",
            other_store,
            &[
                ("/aws/vpcflow/version", "2"),
                ("/log/file/path", "gcs://logs/a/b.gz"),
            ],
        ),
    ]);
}

/// The same for the providers beside AWS.
#[test]
fn another_providers_record_fills_the_fields_its_pipeline_parses() {
    fills(vec![
        (
            "o365",
            json!({
                "CreationTime": "2026-05-21T13:35:00", "Id": "6e7f8091", "Operation": "UserLoggedIn",
                "RecordType": 15, "UserId": "alex@example.com", "Workload": "AzureActiveDirectory",
            }),
            &[("/event/id", "6e7f8091"), ("/user/id", "alex@example.com")],
        ),
        (
            "beyondinsight_password_safe_asset",
            json!({ "AssetID": 7, "AssetName": "db-01" }),
            &[("/beyondinsight_password_safe/asset/asset_name", "db-01")],
        ),
        (
            "beyondinsight_password_safe_asset",
            unread("NOT JSON"),
            &[("/message", "NOT JSON")],
        ),
        (
            "jamf_pro_inventory",
            json!({ "udid": "u-1", "general": { "report_date": "2026-01-01T00:00:00Z" } }),
            &[("/jamf_pro/inventory/udid", "u-1")],
        ),
        (
            "mongodb_atlas_alert",
            json!({ "id": "a-1", "status": "OPEN", "created": "2026-01-01T00:00:00Z" }),
            &[("/event/id", "a-1")],
        ),
        (
            "ti_anomali_intelligence",
            json!({ "id": 7, "itype": "mal_ip", "ip": "192.0.2.1", "created_ts": "2026-01-01T00:00:00Z" }),
            &[("/event/created", "2026-01-01T00:00:00Z")],
        ),
        (
            "o365_metrics_outlook_activity",
            json!({ "User Principal Name": "a@b.example", "Zz Probe": "x" }),
            &[("/o365/metrics/outlook/activity/zz_probe", "x")],
        ),
        (
            "gcp_dns",
            Value::Object(from_pubsub(
                object(
                    json!({ "insertId": "i-1", "jsonPayload": { "queryName": "example.com." } }),
                ),
                "",
            )),
            &[
                ("/event/id", "i-1"),
                (
                    "/labels/logging.googleapis.com~1timestamp",
                    "2023-11-14T22:13:20Z",
                ),
            ],
        ),
        // A provider's own record shares these names with an AWS one.
        (
            "okta",
            json!({ "uuid": "7", "eventType": "a.b", "message": "m", "logStreamName": "s", "ingestionTime": 1 }),
            &[("/okta/uuid", "7")],
        ),
        (
            "okta",
            json!({ "uuid": "7", "namespace": "n", "metric_name": "m", "stat": "s", "value": 1 }),
            &[("/okta/uuid", "7")],
        ),
        (
            "ti_strider_indicator",
            json!({ "md5": "0cc175b9c0f1b6a831c399e269772661", "agent": "a", "event": "e", "input": null }),
            &[(
                "/ti_strider/indicator/md5",
                "0cc175b9c0f1b6a831c399e269772661",
            )],
        ),
        (
            "ti_strider_indicator",
            json!({
                "md5": "0cc175b9c0f1b6a831c399e269772661",
                "log": "l",
                "aws": { "s3": "a" },
                "_dfe_fetcher_object": { "provider": "s3", "bucket": "b", "key": "k" },
            }),
            &[(
                "/ti_strider/indicator/md5",
                "0cc175b9c0f1b6a831c399e269772661",
            )],
        ),
        (
            "ti_strider_indicator",
            json!({ "md5": "0cc175b9c0f1b6a831c399e269772661", "itemType": "Malware" }),
            &[(
                "/ti_strider/indicator/md5",
                "0cc175b9c0f1b6a831c399e269772661",
            )],
        ),
    ]);
}

/// The variants the corpus has a fetched record for. It grows with the corpus
/// and falls only with a source's claim to read the fetcher's rows.
const CAPTURED: usize = 548;

#[test]
fn every_corpus_record_parses_off_the_fetcher_as_it_does_off_the_agent() {
    let Some(documents) = loader::documents() else {
        println!("DFE_COMPAT_CORPUS is not set, measured nothing");
        return;
    };
    // A few captures are a finished event rather than what the agent sent, so
    // each source is read from the place most of its captures have the record.
    let mut places = BTreeMap::<&str, BTreeMap<&str, usize>>::new();
    for (source, doc) in &documents {
        *places
            .entry(source)
            .or_default()
            .entry(place(doc))
            .or_default() += 1;
    }
    // Per variant and whether its nested JSON is parsed: rows, rows that differ,
    // and what the first of those lost.
    let mut rows = BTreeMap::<(&str, bool), (usize, usize, BTreeMap<String, String>)>::new();
    let pulled = loader::declaring("fetcher");
    for (source, doc) in &documents {
        let usual = places[source].iter().max_by_key(|(_, count)| **count);
        if !pulled.contains(source) || usual.is_some_and(|(usual, _)| *usual != place(doc)) {
            continue;
        }
        let conf = doc.get("_conf").and_then(Value::as_object);
        let conf = conf.map_or_else(SourceConf::default, SourceConf::new);
        for (mut record, fetched) in deliveries(source, doc) {
            // An agent stamps when it read a record, which this pipeline's `_id` covers.
            if source.contains("mimecast_message_release_logs") {
                record["@timestamp"] = json!("2026-02-19T00:00:00.000Z");
            }
            let fetched = stamped(source, fetched);
            let parsed = opened(&fetched);
            let mut sent = vec![(false, fetched)];
            if parsed != sent[0].1 {
                sent.push((true, parsed));
            }
            let beats = || run(source, &conf, EnvelopeSetting::Beats, record.clone());
            let first = beats();
            for (parsed, fetched) in sent {
                let fetched = run(source, &conf, EnvelopeSetting::Auto, fetched);
                let mut lost = lost(&first, &fetched);
                if !lost.is_empty() {
                    // A field the pipeline takes off the clock differs between two runs.
                    std::thread::sleep(std::time::Duration::from_millis(2));
                    let clock = self::lost(&first, &beats());
                    lost.retain(|path, both| {
                        !clock.contains_key(path)
                            || path.starts_with('_')
                            || both.starts_with("none ")
                    });
                }
                let row = rows.entry((source, parsed)).or_default();
                row.0 += 1;
                if !lost.is_empty() {
                    row.1 += 1;
                    if row.2.is_empty() {
                        row.2 = lost;
                    }
                }
            }
        }
    }
    let (mut failed, mut opened) = (0, 0);
    for ((source, parsed), (sent, differ, lost)) in &rows {
        *(if *parsed { &mut opened } else { &mut failed }) += usize::from(*differ > 0);
        let first: BTreeMap<_, _> = lost.iter().take(4).collect();
        println!(
            "ROW {source} {parsed} {sent} {differ} {} {first:?}",
            lost.len()
        );
    }
    let variants = rows.keys().filter(|(_, parsed)| !parsed).count();
    println!("{variants} variants, {failed} differ, {opened} with their nested JSON parsed");
    assert!(
        variants >= CAPTURED,
        "{variants} fetched variants, not {CAPTURED}"
    );
    let unshown: Vec<_> = LEAVE_IT
        .iter()
        .filter(|source| !rows.contains_key(&(**source, false)))
        .collect();
    assert_eq!(unshown, Vec::<&&str>::new(), "no capture shows these parse");
    // Which strings the fetcher parsed can't be told from its row, so a unit
    // that feeds one of `opened` has to keep them with `rows.content`.
    assert_eq!(failed, 0, "variants whose fetched rows parse differently");
}
