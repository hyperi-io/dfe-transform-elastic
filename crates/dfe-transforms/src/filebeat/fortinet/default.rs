// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED
//
// Generated file. Do not edit by hand.

use dfe_runtime::prelude::*;

/// Transform for the `default` pipeline.
pub struct Default;

impl Transform for Default {
    fn name(&self) -> &str {
        "default"
    }

    fn transform(&self, event: &mut dfe_runtime::Event) -> Result<TransformResult> {
        // A `drop` returns through here, so the closure carries the outcome.
        let outcome = (|event: &mut dfe_runtime::Event| -> Result<TransformResult> {
            {
                let mut ran_to_end = false;
                let outcome = steps_1(event, &mut ran_to_end)?;
                if !ran_to_end {
                    return Ok(outcome);
                }
            }
            {
                let mut ran_to_end = false;
                let outcome = steps_2(event, &mut ran_to_end)?;
                if !ran_to_end {
                    return Ok(outcome);
                }
            }
            Ok(TransformResult::Continue)
        })(event);

        match outcome {
            Ok(TransformResult::Drop) => return Ok(TransformResult::Drop),
            Ok(_) => {}
            Err(err) => {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("event.kind", json!("pipeline_error"))?;
                event.append(
                    "error.message",
                    json!(format!(
                        "Processor '{}' {}in pipeline '{}' failed with message '{}'",
                        event
                            .get("_ingest.on_failure_processor_type")
                            .map_or_else(String::new, template_to_string),
                        if event
                            .get("_ingest.on_failure_processor_tag")
                            .is_some_and(|v| !v.is_null()
                                && v.as_str() != Some("")
                                && !matches!(v, Value::Bool(false))
                                && !v.as_array().is_some_and(Vec::is_empty))
                        {
                            format!(
                                "with tag '{}' ",
                                event
                                    .get("_ingest.on_failure_processor_tag")
                                    .map_or_else(String::new, template_to_string)
                            )
                        } else {
                            String::new()
                        },
                        event
                            .get("_ingest.pipeline")
                            .map_or_else(String::new, template_to_string),
                        event
                            .get("_ingest.on_failure_message")
                            .map_or_else(String::new, template_to_string)
                    )),
                )?;
                event.append_unique("tags", json!("preserve_original_event"))?;
                event.remove("_ingest.on_failure_message");
            }
        }

        Ok(TransformResult::Continue)
    }
}

// `transform` runs these in order. One that stops early on a `drop` or
// `terminate` leaves `ran_to_end` false, and its caller returns the outcome.

fn steps_1(event: &mut dfe_runtime::Event, ran_to_end: &mut bool) -> Result<TransformResult> {
    event.set("ecs.version", json!("8.17.0"))?;

    if let Some(v) = event.get("message").cloned() {
        event.set("event.original", v)?;
    }

    if event.remove("message").is_none() {
        return Err(TransformError::FieldNotFound {
            path: "message".into(),
        });
    }

    if let Some(input) = event.get_string("event.original") {
        // Grok pattern: ^(?:%{SYSLOG5424PRI}%{NONNEGINT} )+(?:%{TIMESTAMP_ISO8601}|-) +(?:%{HOSTNAME:syslog5424_host}|-) +(-|%{SYSLOG5424PRINTASCII}) +(-|%{SYSLOG5424PRINTASCII}) +(-|%{SYSLOG5424PRINTASCII}) +(-|%{SYSLOG5424PRINTASCII}) +(?:%{GREEDYDATA:syslog5424_msg}|-|)
        // Grok pattern: ^(?:%{SYSLOG5424PRI} *)?%{GREEDYDATA:syslog5424_msg}$
        if !extract_first_match(
            &[
                cached_grok_mapped!(
                    "^(?:%{SYSLOG5424PRI}%{NONNEGINT} )+(?:%{TIMESTAMP_ISO8601}|-) +(?:%{HOSTNAME:syslog5424_host}|-) +(-|%{SYSLOG5424PRINTASCII}) +(-|%{SYSLOG5424PRINTASCII}) +(-|%{SYSLOG5424PRINTASCII}) +(-|%{SYSLOG5424PRINTASCII}) +(?:%{GREEDYDATA:syslog5424_msg}|-|)",
                    [("syslog5424_pri", "log.syslog.priority")]
                ),
                cached_grok_mapped!(
                    "^(?:%{SYSLOG5424PRI} *)?%{GREEDYDATA:syslog5424_msg}$",
                    [("syslog5424_pri", "log.syslog.priority")]
                ),
            ],
            &input,
            event,
        )? {
            return Err(TransformError::GrokNoMatch { value: input });
        }
    }

    // The pipeline's script, emitted as the runtime's equivalent
    syslog_priority(event, &SyslogPriorityScript::new(None, true, true, false));

    gsub_field(
        event,
        "syslog5424_msg",
        "syslog5424_msg",
        cached_regex!("[\u{0}-\u{1f}\u{7f}]"),
        "",
    )?;

    let _cond = { event.has_value("syslog5424_msg") };
    if _cond {
        // The pipeline's script, run by the runtime's equivalent
        painless_exec_plan(
            event,
            compiled_painless!(
                "616465a14303f1c9021d087478f6982e6619a6c387a0914901e5e01a65f8d8b1",
                r#"{"params":null,"known":[{"SplitUnquotedKv":{"source":"syslog5424_msg","target":"fortinet.firewall","field_sep":" ","pair_sep":"="}}]}"#
            ),
        )?;
    }

    // The pipeline's script, run by the runtime's equivalent
    painless_exec_plan(
        event,
        compiled_painless!(
            "9d0078471c88b8c92ce27e5af7a6b2e220eba9b5a2d229ac410ec0373269c3da",
            r#"{"params":"SentinelRemoval","known":["SentinelRemovalLiteral"]}"#,
            r#"def fw = ctx.fortinet?.firewall;\nif (fw != null) {\n    // We will remove any keys that are non-words to avoid polluting documents\n    def pat = /\\W+/; \n    fw.entrySet().removeIf(entry -> entry.getValue() == \"N/A\" || pat.matcher(entry.getKey()).find());\n}\n"#
        ),
    )?;

    event.set("observer.vendor", json!("Fortinet"))?;

    event.set("observer.product", json!("Fortigate"))?;

    event.set("observer.type", json!("firewall"))?;

    let _cond = {
        event.has_value("fortinet.firewall.tz")
            && !(event
                .get("fortinet.firewall.tz")
                .is_some_and(|v| v.is_array()))
    };
    if _cond {
        if let Some(v) = event.get("fortinet.firewall.tz").cloned() {
            event.set("event.timezone", v)?;
        }
    }

    let _cond = {
        event.get("fortinet.firewall.tz").is_some_and(|v| v.is_array()) && event.get("fortinet.firewall.tz").is_some_and(|v| match v { serde_json::Value::Array(a) => a.len(), serde_json::Value::Object(o) => o.len(), serde_json::Value::String(s) => s.chars().count(), _ => 0 } != 0)
    };
    if _cond {
        if let Some(v) = event.get("fortinet.firewall.tz.0").cloned() {
            event.set("event.timezone", v)?;
        }
    }

    // ignore_failure: true
    let _ = (|| -> Result<()> {
        if event.has_value("event.timezone") {
            gsub_field(
                event,
                "event.timezone",
                "event.timezone",
                cached_regex!("^(?:[A-Z]{1,4})([+-])([0-9]):?([0-9]{2})$"),
                "$10$2$3",
            )?;
        }
        Ok(())
    })();

    // ignore_failure: true
    let _ = (|| -> Result<()> {
        if event.has_value("event.timezone") {
            gsub_field(
                event,
                "event.timezone",
                "event.timezone",
                cached_regex!("^(?:[A-Z]{1,4})([+-][0-9]{2}):?([0-9]{2})$"),
                "$1$2",
            )?;
        }
        Ok(())
    })();

    let _cond = {
        !event.has_value("event.timezone")
            && event.has_value("_conf.tz_offset")
            && event.get_str("_conf.tz_offset") != Some("local")
    };
    if _cond {
        if let Some(v) = event
            .get("_conf.tz_offset")
            .filter(|v| !painless_is_empty_value(v))
            .cloned()
        {
            event.set("event.timezone", v)?;
        }
    }

    let _cond = {
        (event.has_value("fortinet.firewall.timezone")
            && event.get_str("fortinet.firewall.timezone") != Some(""))
            || (event.has_value("event.timezone") && event.get_str("event.timezone") != Some(""))
                && event.has_value("_conf.tz_map")
    };
    if _cond {
        // The pipeline's script, run by the runtime's equivalent
        painless_exec_plan(
            event,
            compiled_painless!(
                "10ca6d1b6bc6e45fc7303fe93ba98839b32d33b856940f22afb3f39637960de3",
                r#"{"params":null,"known":[]}"#
            ),
        )?;
    }

    let _cond = {
        event.has_value("fortinet.firewall.date")
            && event.has_value("fortinet.firewall.time")
            && event.has_value("event.timezone")
    };
    if _cond {
        event.set(
            "_temp.time",
            json!(format!(
                "{} {} {}",
                event
                    .get("fortinet.firewall.date")
                    .map_or_else(String::new, template_to_string),
                event
                    .get("fortinet.firewall.time")
                    .map_or_else(String::new, template_to_string),
                event
                    .get("event.timezone")
                    .map_or_else(String::new, template_to_string)
            )),
        )?;
    }

    let _cond = {
        event.has_value("fortinet.firewall.date")
            && event.has_value("fortinet.firewall.time")
            && !event.has_value("event.timezone")
    };
    if _cond {
        event.set(
            "_temp.time",
            json!(format!(
                "{} {}",
                event
                    .get("fortinet.firewall.date")
                    .map_or_else(String::new, template_to_string),
                event
                    .get("fortinet.firewall.time")
                    .map_or_else(String::new, template_to_string)
            )),
        )?;
    }

    let _cond = { event.has_value("_temp.time") && event.has_value("event.timezone") };
    if _cond {
        if let Some(date_str) = event.get_as_string("_temp.time") {
            match parse_date_out(
                &date_str,
                &[
                    "yyyy-MM-dd HH:mm:ss",
                    "yyyy-MM-dd HH:mm:ss Z",
                    "yyyy-MM-dd HH:mm:ss z",
                    "ISO8601",
                ],
                event.get_str("event.timezone"),
                None,
            ) {
                Some(parsed) => event.set("@timestamp", parsed)?,
                None => {
                    return Err(TransformError::ParseError {
                        path: "_temp.time".into(),
                        message: format!("unable to parse date [{date_str}]"),
                    });
                }
            }
        }
    }

    let _cond = { event.has_value("_temp.time") && !event.has_value("event.timezone") };
    if _cond {
        if let Some(date_str) = event.get_as_string("_temp.time") {
            match parse_date_out(
                &date_str,
                &[
                    "yyyy-MM-dd HH:mm:ss",
                    "yyyy-MM-dd HH:mm:ss Z",
                    "yyyy-MM-dd HH:mm:ss z",
                    "ISO8601",
                ],
                None,
                None,
            ) {
                Some(parsed) => event.set("@timestamp", parsed)?,
                None => {
                    return Err(TransformError::ParseError {
                        path: "_temp.time".into(),
                        message: format!("unable to parse date [{date_str}]"),
                    });
                }
            }
        }
    }

    let _cond = {
        event.has_value("fortinet.firewall.eventtime")
            && event
                .get_as_string("fortinet.firewall.eventtime")
                .is_some_and(|s| s.len() > 18)
    };
    if _cond {
        gsub_field(
            event,
            "fortinet.firewall.eventtime",
            "fortinet.firewall.eventtime",
            cached_regex!("\\d{6}$"),
            "",
        )?;
    }

    let _cond = {
        event.has_value("fortinet.firewall.eventtime")
            && event.has_value("event.timezone")
            && event
                .get_as_string("fortinet.firewall.eventtime")
                .is_some_and(|s| s.len() > 11)
    };
    if _cond {
        if let Some(date_str) = event.get_as_string("fortinet.firewall.eventtime") {
            match parse_date_out(
                &date_str,
                &["UNIX_MS"],
                event.get_str("event.timezone"),
                None,
            ) {
                Some(parsed) => event.set("event.start", parsed)?,
                None => {
                    return Err(TransformError::ParseError {
                        path: "fortinet.firewall.eventtime".into(),
                        message: format!("unable to parse date [{date_str}]"),
                    });
                }
            }
        }
    }

    let _cond = {
        event.has_value("fortinet.firewall.eventtime")
            && event.has_value("event.timezone")
            && event
                .get_as_string("fortinet.firewall.eventtime")
                .is_some_and(|s| s.len() <= 11)
    };
    if _cond {
        if let Some(date_str) = event.get_as_string("fortinet.firewall.eventtime") {
            match parse_date_out(&date_str, &["UNIX"], event.get_str("event.timezone"), None) {
                Some(parsed) => event.set("event.start", parsed)?,
                None => {
                    return Err(TransformError::ParseError {
                        path: "fortinet.firewall.eventtime".into(),
                        message: format!("unable to parse date [{date_str}]"),
                    });
                }
            }
        }
    }

    let _cond = {
        event.has_value("fortinet.firewall.eventtime")
            && !event.has_value("event.timezone")
            && event
                .get_as_string("fortinet.firewall.eventtime")
                .is_some_and(|s| s.len() > 11)
    };
    if _cond {
        if let Some(date_str) = event.get_as_string("fortinet.firewall.eventtime") {
            match parse_date_out(&date_str, &["UNIX_MS"], None, None) {
                Some(parsed) => event.set("event.start", parsed)?,
                None => {
                    return Err(TransformError::ParseError {
                        path: "fortinet.firewall.eventtime".into(),
                        message: format!("unable to parse date [{date_str}]"),
                    });
                }
            }
        }
    }

    let _cond = {
        event.has_value("fortinet.firewall.eventtime")
            && !event.has_value("event.timezone")
            && event
                .get_as_string("fortinet.firewall.eventtime")
                .is_some_and(|s| s.len() <= 11)
    };
    if _cond {
        if let Some(date_str) = event.get_as_string("fortinet.firewall.eventtime") {
            match parse_date_out(&date_str, &["UNIX"], None, None) {
                Some(parsed) => event.set("event.start", parsed)?,
                None => {
                    return Err(TransformError::ParseError {
                        path: "fortinet.firewall.eventtime".into(),
                        message: format!("unable to parse date [{date_str}]"),
                    });
                }
            }
        }
    }

    if event.has_value("fortinet.firewall.devname") {
        event.rename("fortinet.firewall.devname", "observer.name")?;
    }

    let _cond = { !event.has_value("observer.name") && event.has_value("syslog5424_host") };
    if _cond {
        if event.has_value("syslog5424_host") {
            event.rename("syslog5424_host", "observer.name")?;
        }
    }

    event.remove("syslog5424_host");
    event.remove("syslog5424_msg");

    let _cond = { event.has_value("fortinet.firewall.duration") };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            // The pipeline's script, run by the runtime's equivalent
            painless_exec_plan(
                event,
                compiled_painless!(
                    "b6f9821e6023cf5e170e4d447123bd79fff054d1eef1bb3b58dce6e0861660cc",
                    r#"{"params":null,"known":["DurationToNanos"]}"#,
                    r#"ctx.event.duration = Long.parseLong(ctx.fortinet.firewall.duration) * 1000000000"#
                ),
            )?;
            Ok(())
        })();
    }

    if event.has_value("fortinet.firewall.devid") {
        event.rename("fortinet.firewall.devid", "observer.serial_number")?;
    }

    let _cond = { !event.has_value("observer.egress.interface.name") };
    if _cond {
        if event.has_value("fortinet.firewall.dstintf") {
            event.rename(
                "fortinet.firewall.dstintf",
                "observer.egress.interface.name",
            )?;
        }
    }

    let _cond = { !event.has_value("observer.ingress.interface.name") };
    if _cond {
        if event.has_value("fortinet.firewall.srcintf") {
            event.rename(
                "fortinet.firewall.srcintf",
                "observer.ingress.interface.name",
            )?;
        }
    }

    if event.has_value("fortinet.firewall.dst_int") {
        event.rename(
            "fortinet.firewall.dst_int",
            "observer.egress.interface.name",
        )?;
    }

    if event.has_value("fortinet.firewall.src_int") {
        event.rename(
            "fortinet.firewall.src_int",
            "observer.ingress.interface.name",
        )?;
    }

    if event.has_value("fortinet.firewall.level") {
        event.rename("fortinet.firewall.level", "log.level")?;
    }

    let _cond = { event.has_value("fortinet.cc.address") };
    if _cond {
        event.append(
            "email.cc.address",
            json!(
                event
                    .get("fortinet.firewall.cc")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    let _cond = { event.has_value("fortinet.firewall.subject") };
    if _cond {
        if let Some(v) = event.get("fortinet.firewall.subject").cloned() {
            event.set("email.subject", v)?;
        }
    }

    let _cond = { event.has_value("fortinet.firewall.srcname") };
    if _cond {
        map_strings(
            event,
            "fortinet.firewall.srcname",
            "host.name",
            str::to_lowercase,
        )?;
    }

    let _cond = { event.has_value("source.user.name") && !event.has_value("user.name") };
    if _cond {
        if let Some(v) = event.get("source.user.name").cloned() {
            event.set("user.name", v)?;
        }
    }

    if event.has_value("fortinet.firewall.msg") {
        event.rename("fortinet.firewall.msg", "message")?;
    }

    if event.has_value("fortinet.firewall.dstmac") {
        event.rename("fortinet.firewall.dstmac", "destination.mac")?;
    }

    if event.has_value("destination.mac") {
        gsub_field(
            event,
            "destination.mac",
            "destination.mac",
            cached_regex!(":"),
            "-",
        )?;
    }

    if event.has_value("destination.mac") {
        map_strings(
            event,
            "destination.mac",
            "destination.mac",
            str::to_uppercase,
        )?;
    }

    let _cond = { event.get_str("fortinet.firewall.type") == Some("event") };
    if _cond {
        // Begin nested pipeline: "event"
        event.set("event.kind", json!("event"))?;
        let _cond = {
            event.get_str("fortinet.firewall.result") == Some("ERROR")
                || event.get_str("fortinet.firewall.status") == Some("negotiate_error")
        };
        if _cond {
            event.set("event.outcome", json!("failure"))?;
        }
        let _cond = {
            event.get_str("fortinet.firewall.result") == Some("OK")
                || ["FSSO-logon", "auth-logon", "FSSO-logoff", "auth-logout"]
                    .contains(&event.get_str("fortinet.firewall.action").unwrap_or(""))
        };
        if _cond {
            event.set("event.outcome", json!("success"))?;
        }
        let _cond = {
            ["FSSO-logon", "auth-logon"]
                .contains(&event.get_str("fortinet.firewall.action").unwrap_or(""))
        };
        if _cond {
            event.append("event.type", json!("start"))?;
        }
        let _cond = {
            ["FSSO-logoff", "auth-logout"]
                .contains(&event.get_str("fortinet.firewall.action").unwrap_or(""))
        };
        if _cond {
            event.append("event.type", json!("end"))?;
        }
        let _cond = { event.get_str("fortinet.firewall.subtype") == Some("vpn") };
        if _cond {
            event.append("event.type", json!("connection"))?;
        }
        let _cond = { event.get_str("fortinet.firewall.subtype") == Some("vpn") };
        if _cond {
            event.append("event.category", json!("network"))?;
        }
        let _cond = { event.get_str("fortinet.firewall.action") == Some("perf-stats") };
        if _cond {
            event.append("event.type", json!("info"))?;
        }
        let _cond = { event.get_str("fortinet.firewall.action") == Some("perf-stats") };
        if _cond {
            event.append("event.category", json!("host"))?;
        }
        let _cond = { event.get_str("fortinet.firewall.subtype") == Some("update") };
        if _cond {
            event.append("event.type", json!("info"))?;
        }
        let _cond = { event.get_str("fortinet.firewall.subtype") == Some("update") };
        if _cond {
            event.append("event.category", json!("host"))?;
            event.append("event.category", json!("malware"))?;
        }
        let _cond = { event.get_str("fortinet.firewall.subtype") == Some("user") };
        if _cond {
            event.append("event.category", json!("authentication"))?;
        }
        if event.has_value("fortinet.firewall.dstip") {
            event.rename("fortinet.firewall.dstip", "destination.ip")?;
        }
        let _cond = { !event.has_value("destination.ip") };
        if _cond {
            if event.has_value("fortinet.firewall.remip") {
                event.rename("fortinet.firewall.remip", "destination.ip")?;
            }
        }
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if event.has_value("fortinet.firewall.dstport") {
                if let Some(val) = event.get("fortinet.firewall.dstport") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "fortinet.firewall.dstport".into(),
                            message,
                        }
                    })?;
                    event.set("destination.port", converted)?;
                }
            }
            Ok(())
        })();
        let _cond = { !event.has_value("destination.port") };
        if _cond {
            // ignore_failure: true
            let _ = (|| -> Result<()> {
                if event.has_value("fortinet.firewall.remport") {
                    if let Some(val) = event.get("fortinet.firewall.remport") {
                        let converted = convert_value(val, "long").map_err(|message| {
                            TransformError::ParseError {
                                path: "fortinet.firewall.remport".into(),
                                message,
                            }
                        })?;
                        event.set("destination.port", converted)?;
                    }
                }
                Ok(())
            })();
        }
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if event.has_value("fortinet.firewall.rcvdbyte") {
                if let Some(val) = event.get("fortinet.firewall.rcvdbyte") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "fortinet.firewall.rcvdbyte".into(),
                            message,
                        }
                    })?;
                    event.set("destination.bytes", converted)?;
                }
            }
            Ok(())
        })();
        if event.has_value("fortinet.firewall.daddr") {
            event.rename("fortinet.firewall.daddr", "destination.address")?;
        }
        let _cond = { !event.has_value("destination.address") };
        if _cond {
            if event.has_value("fortinet.firewall.dst_host") {
                event.rename("fortinet.firewall.dst_host", "destination.address")?;
            }
        }
        let _cond = { !event.has_value("destination.address") };
        if _cond {
            if event.has_value("fortinet.firewall.dst_host") {
                event.rename("fortinet.firewall.dst_host", "destination.domain")?;
            }
        }
        if event.has_value("fortinet.firewall.group") {
            event.rename("fortinet.firewall.group", "source.user.group.name")?;
        }
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if event.has_value("fortinet.firewall.sentbyte") {
                if let Some(val) = event.get("fortinet.firewall.sentbyte") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "fortinet.firewall.sentbyte".into(),
                            message,
                        }
                    })?;
                    event.set("source.bytes", converted)?;
                }
            }
            Ok(())
        })();
        if event.has_value("fortinet.firewall.srcip") {
            event.rename("fortinet.firewall.srcip", "source.ip")?;
        }
        let _cond = { !event.has_value("source.ip") };
        if _cond {
            if event.has_value("fortinet.firewall.locip") {
                event.rename("fortinet.firewall.locip", "source.ip")?;
            }
        }
        if event.has_value("fortinet.firewall.srcmac") {
            event.rename("fortinet.firewall.srcmac", "source.mac")?;
        }
        let _cond = { !event.has_value("source.mac") };
        if _cond {
            if event.has_value("fortinet.firewall.source_mac") {
                event.rename("fortinet.firewall.source_mac", "source.mac")?;
            }
        }
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if event.has_value("fortinet.firewall.srcport") {
                if let Some(val) = event.get("fortinet.firewall.srcport") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "fortinet.firewall.srcport".into(),
                            message,
                        }
                    })?;
                    event.set("source.port", converted)?;
                }
            }
            Ok(())
        })();
        let _cond = { !event.has_value("source.port") };
        if _cond {
            // ignore_failure: true
            let _ = (|| -> Result<()> {
                if event.has_value("fortinet.firewall.locport") {
                    if let Some(val) = event.get("fortinet.firewall.locport") {
                        let converted = convert_value(val, "long").map_err(|message| {
                            TransformError::ParseError {
                                path: "fortinet.firewall.locport".into(),
                                message,
                            }
                        })?;
                        event.set("source.port", converted)?;
                    }
                }
                Ok(())
            })();
        }
        if event.has_value("fortinet.firewall.user") {
            event.rename("fortinet.firewall.user", "source.user.name")?;
        }
        if event.has_value("fortinet.firewall.saddr") {
            event.rename("fortinet.firewall.saddr", "source.address")?;
        }
        if event.has_value("fortinet.firewall.agent") {
            event.rename("fortinet.firewall.agent", "user_agent.original")?;
        }
        if event.has_value("fortinet.firewall.file") {
            event.rename("fortinet.firewall.file", "file.name")?;
        }
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if event.has_value("fortinet.firewall.filesize") {
                if let Some(val) = event.get("fortinet.firewall.filesize") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "fortinet.firewall.filesize".into(),
                            message,
                        }
                    })?;
                    event.set("file.size", converted)?;
                }
            }
            Ok(())
        })();
        if event.has_value("fortinet.firewall.level") {
            event.rename("fortinet.firewall.level", "log.level")?;
        }
        let _cond = { !event.has_value("event.code") };
        if _cond {
            if event.has_value("fortinet.firewall.logid") {
                event.rename("fortinet.firewall.logid", "event.code")?;
            }
        }
        if event.has_value("fortinet.firewall.msg") {
            event.rename("fortinet.firewall.msg", "message")?;
        }
        if event.has_value("fortinet.firewall.policyid") {
            event.rename("fortinet.firewall.policyid", "rule.id")?;
        }
        if event.has_value("fortinet.firewall.proto") {
            event.rename("fortinet.firewall.proto", "network.iana_number")?;
        }
        if event.has_value("fortinet.firewall.service") {
            event.rename("fortinet.firewall.service", "network.protocol")?;
        }
        if event.has_value("network.protocol") {
            map_strings(
                event,
                "network.protocol",
                "network.protocol",
                str::to_lowercase,
            )?;
        }
        if event.has_value("fortinet.firewall.error_num") {
            event.rename("fortinet.firewall.error_num", "error.code")?;
        }
        if event.has_value("fortinet.firewall.logdesc") {
            event.rename("fortinet.firewall.logdesc", "rule.description")?;
        }
        let _cond = {
            event.has_value("fortinet.firewall.addr")
                && !event.has_value("fortinet.firewall.addrgrp")
        };
        if _cond {
            // on_failure: 1 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if let Some(val) = event.get("fortinet.firewall.addr") {
                    let converted =
                        convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                            path: "fortinet.firewall.addr".into(),
                            message,
                        })?;
                    event.set("fortinet.firewall.addr", converted)?;
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "convert")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "convert_fortinet_firewall_addr_e65b2bfc",
                )?;
                event.rename("fortinet.firewall.addr", "fortinet.firewall.addrgrp")?;
                event.remove("_ingest.on_failure_message");
                event.remove("_ingest.on_failure_processor_type");
                event.remove("_ingest.on_failure_processor_tag");
                if event.get_object("_ingest").is_some_and(|m| m.is_empty()) {
                    event.remove("_ingest");
                }
            }
        }
        let _cond = { event.has_value("fortinet.firewall.url") };
        if _cond {
            // on_failure: 1 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if !uri_parts(event, "fortinet.firewall.url", "url", false, false)?
                    && event
                        .get_str("fortinet.firewall.url")
                        .is_some_and(|value| !value.is_empty())
                {
                    return Err(TransformError::ParseError {
                        path: "fortinet.firewall.url".into(),
                        message: "uri_parts: not a parseable URI".into(),
                    });
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "uri_parts")?;
                if let Some(v) = event.get("fortinet.firewall.url").cloned() {
                    event.set("url.original", v)?;
                }
                event.remove("_ingest.on_failure_message");
                event.remove("_ingest.on_failure_processor_type");
                event.remove("_ingest.on_failure_processor_tag");
                if event.get_object("_ingest").is_some_and(|m| m.is_empty()) {
                    event.remove("_ingest");
                }
            }
        }
        if let Some(v) = event
            .get("fortinet.firewall.hostname")
            .filter(|v| !painless_is_empty_value(v))
            .cloned()
        {
            event.set("url.domain", v)?;
        }
        event.remove("fortinet.firewall.hostname");
        event.remove("fortinet.firewall.url");
        let _cond = { !event.has_value("event.duration") };
        if _cond {
            // ignore_failure: true
            let _ = (|| -> Result<()> {
                if event.has_value("fortinet.firewall.sess_duration") {
                    if let Some(val) = event.get("fortinet.firewall.sess_duration") {
                        let converted = convert_value(val, "long").map_err(|message| {
                            TransformError::ParseError {
                                path: "fortinet.firewall.sess_duration".into(),
                                message,
                            }
                        })?;
                        event.set("event.duration", converted)?;
                    }
                }
                Ok(())
            })();
        }
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if event.has_value("fortinet.firewall.mem") {
                if let Some(val) = event.get("fortinet.firewall.mem") {
                    let converted = convert_value(val, "integer").map_err(|message| {
                        TransformError::ParseError {
                            path: "fortinet.firewall.mem".into(),
                            message,
                        }
                    })?;
                    event.set("fortinet.firewall.mem", converted)?;
                }
            }
            Ok(())
        })();
        if event.has_value("fortinet.firewall.jitter") {
            if let Some(val) = event.get("fortinet.firewall.jitter") {
                let converted =
                    convert_value(val, "float").map_err(|message| TransformError::ParseError {
                        path: "fortinet.firewall.jitter".into(),
                        message,
                    })?;
                event.set("fortinet.firewall.jitter", converted)?;
            }
        }
        if event.has_value("fortinet.firewall.latency") {
            if let Some(val) = event.get("fortinet.firewall.latency") {
                let converted =
                    convert_value(val, "float").map_err(|message| TransformError::ParseError {
                        path: "fortinet.firewall.latency".into(),
                        message,
                    })?;
                event.set("fortinet.firewall.latency", converted)?;
            }
        }
        let _cond = {
            event.get_str("fortinet.firewall.subtype") == Some("vpn")
                && event.has_value("fortinet.firewall.xauthuser")
        };
        if _cond {
            if let Some(v) = event.get("fortinet.firewall.xauthuser").cloned() {
                event.set("source.user.name", v)?;
            }
        }
        // The pipeline's script, run by the runtime's equivalent
        painless_exec_plan(
            event,
            compiled_painless!(
                "60d1d9a241c76fd269ee68a641e14746423eb6124e27cfeaca41e4627b5bab8a",
                r#"{"params":null,"known":[{"GuardedCopy":{"literals":{"statements":[{"If":{"test":[[{"Compare":{"path":"fortinet.firewall.advpnsc","wanted":"Null","negated":true,"lowered":false}}]],"then":[{"Literal":{"Set":{"path":"fortinet.firewall.advpnsc","value":{"Test":[[{"Compare":{"path":"fortinet.firewall.advpnsc","wanted":{"Text":"0"},"negated":true,"lowered":false}}]]}}}}],"alt":[]}}],"whole":true},"fallback":null}}]}"#
            ),
        )?;
        event.remove("fortinet.firewall.dstport");
        event.remove("fortinet.firewall.remport");
        event.remove("fortinet.firewall.rcvdbyte");
        event.remove("fortinet.firewall.sentbyte");
        event.remove("fortinet.firewall.srcport");
        event.remove("fortinet.firewall.locport");
        event.remove("fortinet.firewall.filesize");
        event.remove("fortinet.firewall.sess_duration");
        let _cond = { event.get_str("fortinet.firewall.subtype") == Some("vpn") };
        if _cond {
            // The pipeline's script, run by the runtime's equivalent
            painless_exec_plan(
                event,
                compiled_painless!(
                    "cc05dd074aca0a18e177668b06d68ee80724a7dd1b0b7e51a800673817af8a39",
                    r#"{"params":null,"known":["SwapSubtrees",{"GuardedCopy":{"literals":{"statements":[{"Literal":{"Set":{"path":"source","value":{"Field":"destination"}}}},{"If":{"test":[[{"Compare":{"path":"source","wanted":"Null","negated":false,"lowered":false}}]],"then":[],"alt":[]}},{"If":{"test":[[{"Compare":{"path":"source.user","wanted":"Null","negated":true,"lowered":false}}]],"then":[{"Literal":{"Set":{"path":"source.user","value":{"Field":"source.user"}}}},{"Literal":{"Remove":{"path":"source.user"}}}],"alt":[]}},{"Literal":{"Set":{"path":"destination","value":{"Field":"source"}}}}],"whole":false},"fallback":null}}]}"#,
                    r#"def tmp = ctx.source;\nctx.source = ctx.destination;\nif (ctx.source == null) { ctx.source = [:]; }\nif ( tmp?.user != null ) {\n    ctx.source.user = tmp.user;\n    tmp.remove(\"user\");\n}\nctx.destination = tmp;\n"#
                ),
            )?;
        }
        // End nested pipeline: "event"
    }

    let _cond = {
        (event.get("message").is_some_and(|v| v.is_string()))
            && (event
                .get_str("message")
                .is_some_and(|s| s.to_lowercase().contains("login"))
                || event
                    .get_str("message")
                    .is_some_and(|s| s.to_lowercase().contains("logged in")))
    };
    if _cond {
        // Begin nested pipeline: "login"
        event.set("event.kind", json!("event"))?;
        if !event.has("event.action") {
            event.set("event.action", json!("login"))?;
        }
        event.append("event.category", json!("authentication"))?;
        let _cond = { event.has_value("source.user.name") };
        if _cond {
            event.set(
                "user.name",
                json!(
                    event
                        .get("source.user.name")
                        .map_or_else(String::new, template_to_string)
                ),
            )?;
        }
        let _cond = { event.has_value("fortinet.firewall.adminprof") };
        if _cond {
            event.append(
                "user.roles",
                json!(
                    event
                        .get("fortinet.firewall.adminprof")
                        .map_or_else(String::new, template_to_string)
                ),
            )?;
        }
        let _cond = { event.has_value("fortinet.firewall.adminprof") };
        if _cond {
            event.append(
                "source.user.roles",
                json!(
                    event
                        .get("fortinet.firewall.adminprof")
                        .map_or_else(String::new, template_to_string)
                ),
            )?;
        }
        let _cond = {
            event.has_value("fortinet.firewall.userfrom")
                && event
                    .get_str("fortinet.firewall.userfrom")
                    .is_some_and(|s| s.starts_with("JSON("))
        };
        if _cond {
            // on_failure: 1 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if let Some(input) = event.get_string("fortinet.firewall.userfrom") {
                    if !cached_dissect!("JSON(%{source.ip})%{}", "").extract_into(&input, event)? {
                        return Err(TransformError::ParseError {
                            path: "fortinet.firewall.userfrom".into(),
                            message: "dissect pattern did not match".into(),
                        });
                    }
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "dissect")?;
                event.set("_ingest.on_failure_processor_tag", "userfrom")?;
                event.append(
                    "error.message",
                    json!(format!(
                        "Processor {} with tag {} in pipeline {} failed with message: {}",
                        event
                            .get("_ingest.on_failure_processor_type")
                            .map_or_else(String::new, template_to_string),
                        event
                            .get("_ingest.on_failure_processor_tag")
                            .map_or_else(String::new, template_to_string),
                        event
                            .get("_ingest.pipeline")
                            .map_or_else(String::new, template_to_string),
                        event
                            .get("_ingest.on_failure_message")
                            .map_or_else(String::new, template_to_string)
                    )),
                )?;
                event.remove("_ingest.on_failure_message");
                event.remove("_ingest.on_failure_processor_type");
                event.remove("_ingest.on_failure_processor_tag");
                if event.get_object("_ingest").is_some_and(|m| m.is_empty()) {
                    event.remove("_ingest");
                }
            }
        }
        let _cond = {
            event.has_value("message")
                && event
                    .get_str("message")
                    .is_some_and(|s| s.starts_with("user"))
        };
        if _cond {
            // on_failure: 1 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if let Some(input) = event.get_string("fortinet.firewall.desc") {
                    if !cached_dissect!("User login/logout %{event.outcome}", "")
                        .extract_into(&input, event)?
                    {
                        return Err(TransformError::ParseError {
                            path: "fortinet.firewall.desc".into(),
                            message: "dissect pattern did not match".into(),
                        });
                    }
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "dissect")?;
                event.set("_ingest.on_failure_processor_tag", "event outcome")?;
                event.append(
                    "error.message",
                    json!(format!(
                        "Processor {} with tag {} in pipeline {} failed with message: {}",
                        event
                            .get("_ingest.on_failure_processor_type")
                            .map_or_else(String::new, template_to_string),
                        event
                            .get("_ingest.on_failure_processor_tag")
                            .map_or_else(String::new, template_to_string),
                        event
                            .get("_ingest.pipeline")
                            .map_or_else(String::new, template_to_string),
                        event
                            .get("_ingest.on_failure_message")
                            .map_or_else(String::new, template_to_string)
                    )),
                )?;
                event.remove("_ingest.on_failure_message");
                event.remove("_ingest.on_failure_processor_type");
                event.remove("_ingest.on_failure_processor_tag");
                if event.get_object("_ingest").is_some_and(|m| m.is_empty()) {
                    event.remove("_ingest");
                }
            }
        }
        let _cond = {
            event.has_value("message")
                && event
                    .get_str("message")
                    .is_some_and(|s| s.starts_with("Login from ssh:"))
        };
        if _cond {
            // on_failure: 1 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if let Some(input) = event.get_string("message") {
                    if !cached_dissect!("Login from ssh: %{event.outcome} for %{user.name} from %{source.ip} port %{source.port}", "").extract_into(&input, event)? {
                return Err(TransformError::ParseError {
                path: "message".into(),
                message: "dissect pattern did not match".into(),
                });
                }
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "dissect")?;
                event.set("_ingest.on_failure_processor_tag", "ssh login 1")?;
                event.append(
                    "error.message",
                    json!(format!(
                        "Processor {} with tag {} in pipeline {} failed with message: {}",
                        event
                            .get("_ingest.on_failure_processor_type")
                            .map_or_else(String::new, template_to_string),
                        event
                            .get("_ingest.on_failure_processor_tag")
                            .map_or_else(String::new, template_to_string),
                        event
                            .get("_ingest.pipeline")
                            .map_or_else(String::new, template_to_string),
                        event
                            .get("_ingest.on_failure_message")
                            .map_or_else(String::new, template_to_string)
                    )),
                )?;
                event.remove("_ingest.on_failure_message");
                event.remove("_ingest.on_failure_processor_type");
                event.remove("_ingest.on_failure_processor_tag");
                if event.get_object("_ingest").is_some_and(|m| m.is_empty()) {
                    event.remove("_ingest");
                }
            }
        }
        let _cond = {
            event.has_value("message")
                && event
                    .get_str("message")
                    .is_some_and(|s| s.starts_with("Administrator"))
                && !(event
                    .get_str("message")
                    .is_some_and(|s| s.to_lowercase().contains("logged in")))
        };
        if _cond {
            // on_failure: 1 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if let Some(input) = event.get_string("message") {
                    if !cached_dissect!("%{_tmp.user.roles} %{user.name} login %{event.outcome} from %{}(%{source.ip}) %{}", "").extract_into(&input, event)? {
                return Err(TransformError::ParseError {
                path: "message".into(),
                message: "dissect pattern did not match".into(),
                });
                }
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "dissect")?;
                event.set("_ingest.on_failure_processor_tag", "ssh login 2")?;
                event.append(
                    "error.message",
                    json!(format!(
                        "Processor {} with tag {} in pipeline {} failed with message: {}",
                        event
                            .get("_ingest.on_failure_processor_type")
                            .map_or_else(String::new, template_to_string),
                        event
                            .get("_ingest.on_failure_processor_tag")
                            .map_or_else(String::new, template_to_string),
                        event
                            .get("_ingest.pipeline")
                            .map_or_else(String::new, template_to_string),
                        event
                            .get("_ingest.on_failure_message")
                            .map_or_else(String::new, template_to_string)
                    )),
                )?;
                event.remove("_ingest.on_failure_message");
                event.remove("_ingest.on_failure_processor_type");
                event.remove("_ingest.on_failure_processor_tag");
                if event.get_object("_ingest").is_some_and(|m| m.is_empty()) {
                    event.remove("_ingest");
                }
            }
        }
        let _cond = {
            event.has_value("message")
                && event
                    .get_str("message")
                    .is_some_and(|s| s.starts_with("Administrator"))
                && event
                    .get_str("message")
                    .is_some_and(|s| s.to_lowercase().contains("logged in"))
        };
        if _cond {
            // on_failure: 1 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if let Some(input) = event.get_string("message") {
                    // Grok pattern: %{WORD:_tmp.user.roles} %{NOTSPACE:user.name} logged in %{WORD:event.outcome} from (?:jsconsole|%{WORD}(?:\\(%{IP:source.ip}\\))?)
                    if !cached_grok!("%{WORD:_tmp.user.roles} %{NOTSPACE:user.name} logged in %{WORD:event.outcome} from (?:jsconsole|%{WORD}(?:\\(%{IP:source.ip}\\))?)").extract_into(&input, event)? {
                return Err(TransformError::GrokNoMatch { value: input });
                }
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "grok")?;
                event.set("_ingest.on_failure_processor_tag", "ssh login 3")?;
                event.append(
                    "error.message",
                    json!(format!(
                        "Processor {} with tag {} in pipeline {} failed with message: {}",
                        event
                            .get("_ingest.on_failure_processor_type")
                            .map_or_else(String::new, template_to_string),
                        event
                            .get("_ingest.on_failure_processor_tag")
                            .map_or_else(String::new, template_to_string),
                        event
                            .get("_ingest.pipeline")
                            .map_or_else(String::new, template_to_string),
                        event
                            .get("_ingest.on_failure_message")
                            .map_or_else(String::new, template_to_string)
                    )),
                )?;
                event.remove("_ingest.on_failure_message");
                event.remove("_ingest.on_failure_processor_type");
                event.remove("_ingest.on_failure_processor_tag");
                if event.get_object("_ingest").is_some_and(|m| m.is_empty()) {
                    event.remove("_ingest");
                }
            }
        }
        let _cond = {
            event.has_value("event.outcome")
                && event
                    .get_str("event.outcome")
                    .is_some_and(|s| s.to_lowercase().starts_with("fail"))
        };
        if _cond {
            event.set("event.outcome", json!("failure"))?;
        }
        let _cond = {
            event.has_value("event.outcome")
                && event
                    .get_str("event.outcome")
                    .is_some_and(|s| s.to_lowercase().starts_with("success"))
        };
        if _cond {
            event.set("event.outcome", json!("success"))?;
        }
        if event.has_value("fortinet.firewall.log_id") {
            event.rename("fortinet.firewall.log_id", "event.id")?;
        }
        if event.has_value("fortinet.firewall.pri") {
            event.rename("fortinet.firewall.pri", "log.level")?;
        }
        if event.has_value("fortinet.firewall.device_id") {
            event.rename("fortinet.firewall.device_id", "observer.serial_number")?;
        }
        let _cond = { event.has_value("_tmp.user.roles") };
        if _cond {
            event.append_unique(
                "user.roles",
                json!(
                    event
                        .get("_tmp.user.roles")
                        .map_or_else(String::new, template_to_string)
                ),
            )?;
        }
        let _cond = { event.has_value("_tmp.user.roles") };
        if _cond {
            event.append_unique(
                "source.user.roles",
                json!(
                    event
                        .get("_tmp.user.roles")
                        .map_or_else(String::new, template_to_string)
                ),
            )?;
        }
        let _cond = { event.has_value("source.port") };
        if _cond {
            // on_failure: 1 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if let Some(val) = event.get("source.port") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "source.port".into(),
                            message,
                        }
                    })?;
                    event.set("source.port", converted)?;
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "convert")?;
                event.set("_ingest.on_failure_processor_tag", "convert source.port")?;
                event.append(
                    "error.message",
                    json!(format!(
                        "Processor {} with tag {} in pipeline {} failed with message: {}",
                        event
                            .get("_ingest.on_failure_processor_type")
                            .map_or_else(String::new, template_to_string),
                        event
                            .get("_ingest.on_failure_processor_tag")
                            .map_or_else(String::new, template_to_string),
                        event
                            .get("_ingest.pipeline")
                            .map_or_else(String::new, template_to_string),
                        event
                            .get("_ingest.on_failure_message")
                            .map_or_else(String::new, template_to_string)
                    )),
                )?;
                event.remove("_ingest.on_failure_message");
                event.remove("_ingest.on_failure_processor_type");
                event.remove("_ingest.on_failure_processor_tag");
                if event.get_object("_ingest").is_some_and(|m| m.is_empty()) {
                    event.remove("_ingest");
                }
            }
        }
        let _cond = { event.has_value("fortinet.firewall.valid") };
        if _cond {
            // on_failure: 1 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if let Some(val) = event.get("fortinet.firewall.valid") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "fortinet.firewall.valid".into(),
                            message,
                        }
                    })?;
                    event.set("fortinet.firewall.valid", converted)?;
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "convert")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "convert fortinet.firewall.valid",
                )?;
                event.append(
                    "error.message",
                    json!(format!(
                        "Processor {} with tag {} in pipeline {} failed with message: {}",
                        event
                            .get("_ingest.on_failure_processor_type")
                            .map_or_else(String::new, template_to_string),
                        event
                            .get("_ingest.on_failure_processor_tag")
                            .map_or_else(String::new, template_to_string),
                        event
                            .get("_ingest.pipeline")
                            .map_or_else(String::new, template_to_string),
                        event
                            .get("_ingest.on_failure_message")
                            .map_or_else(String::new, template_to_string)
                    )),
                )?;
                event.remove("_ingest.on_failure_message");
                event.remove("_ingest.on_failure_processor_type");
                event.remove("_ingest.on_failure_processor_tag");
                if event.get_object("_ingest").is_some_and(|m| m.is_empty()) {
                    event.remove("_ingest");
                }
            }
        }
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            event.remove("fortinet.firewall.adminprof");
            event.remove("fortinet.firewall.userfrom");
            event.remove("fortinet.firewall.remote_ip");
            event.remove("fortinet.firewall.remote_port");
            event.remove("fortinet.firewall.ui");
            event.remove("fortinet.firewall.status");
            event.remove("_tmp.user.roles");
            Ok(())
        })();
        // End nested pipeline: "login"
    }

    let _cond = { event.get_str("fortinet.firewall.type") == Some("traffic") };
    if _cond {
        // Begin nested pipeline: "traffic"
        event.set("event.kind", json!("event"))?;
        let v = json!(
            event
                .get("fortinet.firewall.action")
                .map_or_else(String::new, template_to_string)
        );
        if !painless_is_empty_value(&v) {
            event.set("event.action", v)?;
        }
        let _cond = { event.has_value("fortinet.firewall.action") };
        if _cond {
            event.set("event.outcome", json!("success"))?;
        }
        event.append("event.category", json!("network"))?;
        event.append("event.type", json!("connection"))?;
        let _cond = { event.get_str("fortinet.firewall.action") == Some("start") };
        if _cond {
            event.append("event.type", json!("start"))?;
        }
        let _cond = {
            event.has_value("fortinet.firewall.action")
                && event.get_str("fortinet.firewall.action") != Some("start")
        };
        if _cond {
            event.append("event.type", json!("end"))?;
        }
        let _cond = {
            event.has_value("fortinet.firewall.app")
                && event.get_str("fortinet.firewall.action") != Some("deny")
        };
        if _cond {
            event.append("event.type", json!("protocol"))?;
        }
        let _cond = {
            !event.has_value("fortinet.firewall.utmaction")
                && event.get_str("fortinet.firewall.action") != Some("deny")
        };
        if _cond {
            event.append("event.type", json!("allowed"))?;
        }
        let _cond = {
            event.get_str("fortinet.firewall.utmaction") == Some("block")
                || event.get_str("fortinet.firewall.action") == Some("deny")
        };
        if _cond {
            event.append("event.type", json!("denied"))?;
        }
        if event.has_value("fortinet.firewall.dstip") {
            event.rename("fortinet.firewall.dstip", "destination.ip")?;
        }
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("fortinet.firewall.tranip") {
                if let Some(val) = event.get("fortinet.firewall.tranip") {
                    let converted =
                        convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                            path: "fortinet.firewall.tranip".into(),
                            message,
                        })?;
                    event.set("destination.nat.ip", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_fortinet_firewall_tranip_to_destination_nat_ip_7b6fb54b",
            )?;
            if event.remove("fortinet.firewall.tranip").is_none() {
                return Err(TransformError::FieldNotFound {
                    path: "fortinet.firewall.tranip".into(),
                });
            }
            event.append(
                "error.message",
                json!(
                    event
                        .get("_ingest.on_failure_message")
                        .map_or_else(String::new, template_to_string)
                ),
            )?;
            event.remove("_ingest.on_failure_message");
            event.remove("_ingest.on_failure_processor_type");
            event.remove("_ingest.on_failure_processor_tag");
            if event.get_object("_ingest").is_some_and(|m| m.is_empty()) {
                event.remove("_ingest");
            }
        }
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if event.has_value("fortinet.firewall.dstport") {
                if let Some(val) = event.get("fortinet.firewall.dstport") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "fortinet.firewall.dstport".into(),
                            message,
                        }
                    })?;
                    event.set("destination.port", converted)?;
                }
            }
            Ok(())
        })();
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if event.has_value("fortinet.firewall.tranport") {
                if let Some(val) = event.get("fortinet.firewall.tranport") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "fortinet.firewall.tranport".into(),
                            message,
                        }
                    })?;
                    event.set("destination.nat.port", converted)?;
                }
            }
            Ok(())
        })();
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if event.has_value("fortinet.firewall.rcvddelta") {
                if let Some(val) = event.get("fortinet.firewall.rcvddelta") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "fortinet.firewall.rcvddelta".into(),
                            message,
                        }
                    })?;
                    event.set("fortinet.firewall.rcvddelta", converted)?;
                }
            }
            Ok(())
        })();
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if event.has_value("fortinet.firewall.rcvdbyte") {
                if let Some(val) = event.get("fortinet.firewall.rcvdbyte") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "fortinet.firewall.rcvdbyte".into(),
                            message,
                        }
                    })?;
                    event.set("destination.bytes", converted)?;
                }
            }
            Ok(())
        })();
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if event.has_value("fortinet.firewall.rcvdpkt") {
                if let Some(val) = event.get("fortinet.firewall.rcvdpkt") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "fortinet.firewall.rcvdpkt".into(),
                            message,
                        }
                    })?;
                    event.set("destination.packets", converted)?;
                }
            }
            Ok(())
        })();
        let _cond = { event.has_value("fortinet.firewall.dstcollectedemail") };
        if _cond {
            event.append(
                "email.to.address",
                json!(
                    event
                        .get("fortinet.firewall.dstcollectedemail")
                        .map_or_else(String::new, template_to_string)
                ),
            )?;
        }
        if event.has_value("fortinet.firewall.dstname") {
            event.rename("fortinet.firewall.dstname", "destination.address")?;
        }
        if event.has_value("fortinet.firewall.dstunauthuser") {
            event.rename("fortinet.firewall.dstunauthuser", "destination.user.name")?;
        }
        if event.has_value("fortinet.firewall.group") {
            event.rename("fortinet.firewall.group", "source.user.group.name")?;
        }
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if event.has_value("fortinet.firewall.sentdelta") {
                if let Some(val) = event.get("fortinet.firewall.sentdelta") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "fortinet.firewall.sentdelta".into(),
                            message,
                        }
                    })?;
                    event.set("fortinet.firewall.sentdelta", converted)?;
                }
            }
            Ok(())
        })();
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if event.has_value("fortinet.firewall.sentbyte") {
                if let Some(val) = event.get("fortinet.firewall.sentbyte") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "fortinet.firewall.sentbyte".into(),
                            message,
                        }
                    })?;
                    event.set("source.bytes", converted)?;
                }
            }
            Ok(())
        })();
        if event.has_value("fortinet.firewall.srcdomain") {
            event.rename("fortinet.firewall.srcdomain", "source.domain")?;
        }
        if event.has_value("fortinet.firewall.srcip") {
            event.rename("fortinet.firewall.srcip", "source.ip")?;
        }
        if event.has_value("fortinet.firewall.srcmac") {
            event.rename("fortinet.firewall.srcmac", "source.mac")?;
        }
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if event.has_value("fortinet.firewall.srcport") {
                if let Some(val) = event.get("fortinet.firewall.srcport") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "fortinet.firewall.srcport".into(),
                            message,
                        }
                    })?;
                    event.set("source.port", converted)?;
                }
            }
            Ok(())
        })();
        if event.has_value("fortinet.firewall.unauthuser") {
            event.rename("fortinet.firewall.unauthuser", "source.user.name")?;
        }
        let _cond = { !event.has_value("source.user.name") };
        if _cond {
            if event.has_value("fortinet.firewall.user") {
                event.rename("fortinet.firewall.user", "source.user.name")?;
            }
        }
        let _cond = { event.has_value("fortinet.firewall.collectedemail") };
        if _cond {
            event.append(
                "email.from.address",
                json!(
                    event
                        .get("fortinet.firewall.collectedemail")
                        .map_or_else(String::new, template_to_string)
                ),
            )?;
        }
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if event.has_value("fortinet.firewall.sentpkt") {
                if let Some(val) = event.get("fortinet.firewall.sentpkt") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "fortinet.firewall.sentpkt".into(),
                            message,
                        }
                    })?;
                    event.set("source.packets", converted)?;
                }
            }
            Ok(())
        })();
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("fortinet.firewall.transip") {
                if let Some(val) = event.get("fortinet.firewall.transip") {
                    let converted =
                        convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                            path: "fortinet.firewall.transip".into(),
                            message,
                        })?;
                    event.set("source.nat.ip", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_fortinet_firewall_transip_to_source_nat_ip_c36fcafa",
            )?;
            if event.remove("fortinet.firewall.transip").is_none() {
                return Err(TransformError::FieldNotFound {
                    path: "fortinet.firewall.transip".into(),
                });
            }
            event.append(
                "error.message",
                json!(
                    event
                        .get("_ingest.on_failure_message")
                        .map_or_else(String::new, template_to_string)
                ),
            )?;
            event.remove("_ingest.on_failure_message");
            event.remove("_ingest.on_failure_processor_type");
            event.remove("_ingest.on_failure_processor_tag");
            if event.get_object("_ingest").is_some_and(|m| m.is_empty()) {
                event.remove("_ingest");
            }
        }
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if event.has_value("fortinet.firewall.transport") {
                if let Some(val) = event.get("fortinet.firewall.transport") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "fortinet.firewall.transport".into(),
                            message,
                        }
                    })?;
                    event.set("source.nat.port", converted)?;
                }
            }
            Ok(())
        })();
        if event.has_value("fortinet.firewall.app") {
            event.rename("fortinet.firewall.app", "network.application")?;
        }
        if event.has_value("fortinet.firewall.filename") {
            event.rename("fortinet.firewall.filename", "file.name")?;
        }
        let _cond = { !event.has_value("event.code") };
        if _cond {
            if event.has_value("fortinet.firewall.logid") {
                event.rename("fortinet.firewall.logid", "event.code")?;
            }
        }
        if event.has_value("fortinet.firewall.msg") {
            event.rename("fortinet.firewall.msg", "message")?;
        }
        if event.has_value("fortinet.firewall.comment") {
            event.rename("fortinet.firewall.comment", "rule.description")?;
        }
        let _cond = { !event.has_value("rule.id") };
        if _cond {
            if event.has_value("fortinet.firewall.policyid") {
                event.rename("fortinet.firewall.policyid", "rule.id")?;
            }
        }
        if event.has_value("fortinet.firewall.poluuid") {
            event.rename("fortinet.firewall.poluuid", "rule.uuid")?;
        }
        if event.has_value("fortinet.firewall.policytype") {
            event.rename("fortinet.firewall.policytype", "rule.ruleset")?;
        }
        if event.has_value("fortinet.firewall.policyname") {
            event.rename("fortinet.firewall.policyname", "rule.name")?;
        }
        if event.has_value("fortinet.firewall.appcat") {
            event.rename("fortinet.firewall.appcat", "rule.category")?;
        }
        if event.has_value("rule.category") {
            gsub_field(
                event,
                "rule.category",
                "rule.category",
                cached_regex!("\\."),
                "-",
            )?;
        }
        if event.has_value("fortinet.firewall.proto") {
            event.rename("fortinet.firewall.proto", "network.iana_number")?;
        }
        if event.has_value("fortinet.firewall.service") {
            event.rename("fortinet.firewall.service", "network.protocol")?;
        }
        if event.has_value("fortinet.firewall.srcthreatfeed") {
            event.rename("fortinet.firewall.srcthreatfeed", "threat.feed.name")?;
        }
        if event.has_value("network.protocol") {
            map_strings(
                event,
                "network.protocol",
                "network.protocol",
                str::to_lowercase,
            )?;
        }
        let _cond = { event.has_value("fortinet.firewall.url") };
        if _cond {
            // on_failure: 1 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if !uri_parts(event, "fortinet.firewall.url", "url", false, false)?
                    && event
                        .get_str("fortinet.firewall.url")
                        .is_some_and(|value| !value.is_empty())
                {
                    return Err(TransformError::ParseError {
                        path: "fortinet.firewall.url".into(),
                        message: "uri_parts: not a parseable URI".into(),
                    });
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "uri_parts")?;
                if let Some(v) = event.get("fortinet.firewall.url").cloned() {
                    event.set("url.original", v)?;
                }
                event.remove("_ingest.on_failure_message");
                event.remove("_ingest.on_failure_processor_type");
                event.remove("_ingest.on_failure_processor_tag");
                if event.get_object("_ingest").is_some_and(|m| m.is_empty()) {
                    event.remove("_ingest");
                }
            }
        }
        let _cond = {
            event
                .get("fortinet.firewall.rcvddelta")
                .is_some_and(|v| v.is_number())
                && event
                    .get("fortinet.firewall.sentdelta")
                    .is_some_and(|v| v.is_number())
        };
        if _cond {
            // The pipeline's script, run by the runtime's equivalent
            painless_exec_plan(
                event,
                compiled_painless!(
                    "2c86175f73f346ca64dd4d4f3932b00aec208b2a6311094103143638b9ba9d40",
                    r#"{"params":null,"known":[{"CombineFields":{"target":"fortinet.firewall.deltabytes","op":"Add","left":{"path":"fortinet.firewall.rcvddelta","divisor":null},"right":{"path":"fortinet.firewall.sentdelta","divisor":null}}},{"ScalarExpression":{"target":"fortinet.firewall.deltabytes","expr":{"Binary":[{"Field":"fortinet.firewall.rcvddelta"},"Add",{"Field":"fortinet.firewall.sentdelta"}]}}}]}"#
                ),
            )?;
        }
        event.remove("fortinet.firewall.url");
        event.remove("fortinet.firewall.dstport");
        event.remove("fortinet.firewall.tranport");
        event.remove("fortinet.firewall.rcvdbyte");
        event.remove("fortinet.firewall.rcvdpkt");
        event.remove("fortinet.firewall.sentbyte");
        event.remove("fortinet.firewall.srcport");
        event.remove("fortinet.firewall.sentpkt");
        event.remove("fortinet.firewall.transport");
        // End nested pipeline: "traffic"
    }

    *ran_to_end = true;
    Ok(TransformResult::Continue)
}

fn steps_2(event: &mut dfe_runtime::Event, ran_to_end: &mut bool) -> Result<TransformResult> {
    let _cond = {
        event.get_str("fortinet.firewall.type") == Some("utm")
            || event.get_str("fortinet.firewall.type") == Some("dns")
    };
    if _cond {
        // Begin nested pipeline: "utm"
        event.set("event.kind", json!("event"))?;
        let _cond = {
            ["block", "blocked"].contains(&event.get_str("fortinet.firewall.action").unwrap_or(""))
        };
        if _cond {
            event.append("event.type", json!("denied"))?;
        }
        let _cond = { event.get_str("fortinet.firewall.subtype") == Some("dns") };
        if _cond {
            event.append("event.type", json!("info"))?;
        }
        let _cond = {
            ["pass", "passthrough"]
                .contains(&event.get_str("fortinet.firewall.action").unwrap_or(""))
        };
        if _cond {
            event.append("event.type", json!("allowed"))?;
        }
        let _cond = { event.has_value("fortinet.firewall.action") };
        if _cond {
            event.set("event.outcome", json!("success"))?;
        }
        event.append("event.category", json!("network"))?;
        if event.has_value("fortinet.firewall.dstip") {
            event.rename("fortinet.firewall.dstip", "destination.ip")?;
        }
        let _cond = { !event.has_value("destination.ip") };
        if _cond {
            if event.has_value("fortinet.firewall.remip") {
                event.rename("fortinet.firewall.remip", "destination.ip")?;
            }
        }
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if event.has_value("fortinet.firewall.dst_port") {
                if let Some(val) = event.get("fortinet.firewall.dst_port") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "fortinet.firewall.dst_port".into(),
                            message,
                        }
                    })?;
                    event.set("destination.port", converted)?;
                }
            }
            Ok(())
        })();
        let _cond = { !event.has_value("destination.port") };
        if _cond {
            // ignore_failure: true
            let _ = (|| -> Result<()> {
                if event.has_value("fortinet.firewall.remport") {
                    if let Some(val) = event.get("fortinet.firewall.remport") {
                        let converted = convert_value(val, "long").map_err(|message| {
                            TransformError::ParseError {
                                path: "fortinet.firewall.remport".into(),
                                message,
                            }
                        })?;
                        event.set("destination.port", converted)?;
                    }
                }
                Ok(())
            })();
        }
        let _cond = { !event.has_value("destination.port") };
        if _cond {
            // ignore_failure: true
            let _ = (|| -> Result<()> {
                if event.has_value("fortinet.firewall.dstport") {
                    if let Some(val) = event.get("fortinet.firewall.dstport") {
                        let converted = convert_value(val, "long").map_err(|message| {
                            TransformError::ParseError {
                                path: "fortinet.firewall.dstport".into(),
                                message,
                            }
                        })?;
                        event.set("destination.port", converted)?;
                    }
                }
                Ok(())
            })();
        }
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if event.has_value("fortinet.firewall.rcvdbyte") {
                if let Some(val) = event.get("fortinet.firewall.rcvdbyte") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "fortinet.firewall.rcvdbyte".into(),
                            message,
                        }
                    })?;
                    event.set("destination.bytes", converted)?;
                }
            }
            Ok(())
        })();
        if event.has_value("fortinet.firewall.recipient") {
            event.rename("fortinet.firewall.recipient", "email.to.address")?;
        }
        let _cond = { event.has_value("fortinet.firewall.recipient") };
        if _cond {
            event.append(
                "email.to.address",
                json!(
                    event
                        .get("fortinet.firewall.recipient")
                        .map_or_else(String::new, template_to_string)
                ),
            )?;
        }
        if event.has_value("fortinet.firewall.group") {
            event.rename("fortinet.firewall.group", "source.user.group.name")?;
        }
        if event.has_value("fortinet.firewall.locip") {
            event.rename("fortinet.firewall.locip", "source.ip")?;
        }
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if event.has_value("fortinet.firewall.locport") {
                if let Some(val) = event.get("fortinet.firewall.locport") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "fortinet.firewall.locport".into(),
                            message,
                        }
                    })?;
                    event.set("source.port", converted)?;
                }
            }
            Ok(())
        })();
        let _cond = { !event.has_value("source.port") };
        if _cond {
            // ignore_failure: true
            let _ = (|| -> Result<()> {
                if event.has_value("fortinet.firewall.src_port") {
                    if let Some(val) = event.get("fortinet.firewall.src_port") {
                        let converted = convert_value(val, "long").map_err(|message| {
                            TransformError::ParseError {
                                path: "fortinet.firewall.src_port".into(),
                                message,
                            }
                        })?;
                        event.set("source.port", converted)?;
                    }
                }
                Ok(())
            })();
        }
        let _cond = { !event.has_value("source.port") };
        if _cond {
            // ignore_failure: true
            let _ = (|| -> Result<()> {
                if event.has_value("fortinet.firewall.srcport") {
                    if let Some(val) = event.get("fortinet.firewall.srcport") {
                        let converted = convert_value(val, "long").map_err(|message| {
                            TransformError::ParseError {
                                path: "fortinet.firewall.srcport".into(),
                                message,
                            }
                        })?;
                        event.set("source.port", converted)?;
                    }
                }
                Ok(())
            })();
        }
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if event.has_value("fortinet.firewall.sentbyte") {
                if let Some(val) = event.get("fortinet.firewall.sentbyte") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "fortinet.firewall.sentbyte".into(),
                            message,
                        }
                    })?;
                    event.set("source.bytes", converted)?;
                }
            }
            Ok(())
        })();
        if event.has_value("fortinet.firewall.srcdomain") {
            event.rename("fortinet.firewall.srcdomain", "source.domain")?;
        }
        let _cond = { !event.has_value("source.ip") };
        if _cond {
            if event.has_value("fortinet.firewall.srcip") {
                event.rename("fortinet.firewall.srcip", "source.ip")?;
            }
        }
        if event.has_value("fortinet.firewall.httpmethod") {
            event.rename("fortinet.firewall.httpmethod", "http.request.method")?;
        }
        if event.has_value("fortinet.firewall.referralurl") {
            event.rename("fortinet.firewall.referralurl", "http.request.referrer")?;
        }
        if event.has_value("fortinet.firewall.srcmac") {
            event.rename("fortinet.firewall.srcmac", "source.mac")?;
        }
        if event.has_value("fortinet.firewall.unauthuser") {
            event.rename("fortinet.firewall.unauthuser", "source.user.name")?;
        }
        let _cond = { !event.has_value("source.user.name") };
        if _cond {
            if event.has_value("fortinet.firewall.user") {
                event.rename("fortinet.firewall.user", "source.user.name")?;
            }
        }
        let _cond = { event.has_value("fortinet.firewall.sender") };
        if _cond {
            event.append(
                "email.sender.address",
                json!(
                    event
                        .get("fortinet.firewall.sender")
                        .map_or_else(String::new, template_to_string)
                ),
            )?;
        }
        let _cond = { event.has_value("fortinet.firewall.from") };
        if _cond {
            event.append(
                "email.from.address",
                json!(
                    event
                        .get("fortinet.firewall.from")
                        .map_or_else(String::new, template_to_string)
                ),
            )?;
        }
        if event.has_value("fortinet.firewall.agent") {
            event.rename("fortinet.firewall.agent", "user_agent.original")?;
        }
        if event.has_value("fortinet.firewall.app") {
            event.rename("fortinet.firewall.app", "network.application")?;
        }
        if event.has_value("fortinet.firewall.appcat") {
            event.rename("fortinet.firewall.appcat", "rule.category")?;
        }
        if event.has_value("fortinet.firewall.applist") {
            event.rename("fortinet.firewall.applist", "rule.ruleset")?;
        }
        let _cond = { !event.has_value("rule.category") };
        if _cond {
            if event.has_value("fortinet.firewall.catdesc") {
                event.rename("fortinet.firewall.catdesc", "rule.category")?;
            }
        }
        let _cond = { event.has_value("rule.category") };
        if _cond {
            if event.has_value("rule.category") {
                gsub_field(
                    event,
                    "rule.category",
                    "rule.category",
                    cached_regex!("\\."),
                    "-",
                )?;
            }
        }
        if event.has_value("fortinet.firewall.error") {
            event.rename("fortinet.firewall.error", "event.message")?;
        }
        if event.has_value("fortinet.firewall.errorcode") {
            event.rename("fortinet.firewall.errorcode", "event.code")?;
        }
        if event.has_value("fortinet.firewall.event_id") {
            event.rename("fortinet.firewall.event_id", "event.id")?;
        }
        let _cond = { !event.has_value("event.id") };
        if _cond {
            if event.has_value("fortinet.firewall.eventid") {
                event.rename("fortinet.firewall.eventid", "event.id")?;
            }
        }
        if event.has_value("fortinet.firewall.filename") {
            event.rename("fortinet.firewall.filename", "file.name")?;
        }
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if event.has_value("fortinet.firewall.filesize") {
                if let Some(val) = event.get("fortinet.firewall.filesize") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "fortinet.firewall.filesize".into(),
                            message,
                        }
                    })?;
                    event.set("file.size", converted)?;
                }
            }
            Ok(())
        })();
        if event.has_value("fortinet.firewall.filetype") {
            event.rename("fortinet.firewall.filetype", "file.extension")?;
        }
        let _cond = { !event.has_value("file.name") };
        if _cond {
            if event.has_value("fortinet.firewall.infectedfilename") {
                event.rename("fortinet.firewall.infectedfilename", "file.name")?;
            }
        }
        let _cond = { !event.has_value("file.size") };
        if _cond {
            if event.has_value("fortinet.firewall.infectedfilesize") {
                event.rename("fortinet.firewall.infectedfilesize", "file.size")?;
            }
        }
        let _cond = { !event.has_value("file.extension") };
        if _cond {
            if event.has_value("fortinet.firewall.infectedfiletype") {
                event.rename("fortinet.firewall.infectedfiletype", "file.extension")?;
            }
        }
        let _cond = { !event.has_value("file.name") };
        if _cond {
            if event.has_value("fortinet.firewall.matchedfilename") {
                event.rename("fortinet.firewall.matchedfilename", "file.name")?;
            }
        }
        let _cond = { !event.has_value("file.extension") };
        if _cond {
            if event.has_value("fortinet.firewall.matchedfiletype") {
                event.rename("fortinet.firewall.matchedfiletype", "file.extension")?;
            }
        }
        if event.has_value("fortinet.firewall.ipaddr") {
            event.rename("fortinet.firewall.ipaddr", "dns.resolved_ip")?;
        }
        if event.has_value("dns.resolved_ip") {
            if let Some(s) = event.get_string("dns.resolved_ip") {
                let mut parts: Vec<Value> = s.split(", ").map(|p| json!(p)).collect();
                if parts.len() > 1 {
                    while parts.last().and_then(Value::as_str) == Some("") {
                        parts.pop();
                    }
                }
                event.set("dns.resolved_ip", Value::Array(parts))?;
            }
        }
        if event.has_value("fortinet.firewall.level") {
            event.rename("fortinet.firewall.level", "log.level")?;
        }
        let _cond = { !event.has_value("event.code") };
        if _cond {
            if event.has_value("fortinet.firewall.logid") {
                event.rename("fortinet.firewall.logid", "event.code")?;
            }
        }
        if event.has_value("fortinet.firewall.msg") {
            event.rename("fortinet.firewall.msg", "message")?;
        }
        let _cond = { !event.has_value("rule.id") };
        if _cond {
            if event.has_value("fortinet.firewall.policy_id") {
                event.rename("fortinet.firewall.policy_id", "rule.id")?;
            }
        }
        let _cond = { !event.has_value("rule.id") };
        if _cond {
            if event.has_value("fortinet.firewall.policyid") {
                event.rename("fortinet.firewall.policyid", "rule.id")?;
            }
        }
        let _cond = { !event.has_value("rule.ruleset") };
        if _cond {
            if event.has_value("fortinet.firewall.profile") {
                event.rename("fortinet.firewall.profile", "rule.ruleset")?;
            }
        }
        if event.has_value("fortinet.firewall.proto") {
            event.rename("fortinet.firewall.proto", "network.iana_number")?;
        }
        if event.has_value("fortinet.firewall.qclass") {
            event.rename("fortinet.firewall.qclass", "dns.question.class")?;
        }
        if event.has_value("fortinet.firewall.qname") {
            event.rename("fortinet.firewall.qname", "dns.question.name")?;
        }
        if event.has_value("fortinet.firewall.qtype") {
            event.rename("fortinet.firewall.qtype", "dns.question.type")?;
        }
        if event.has_value("fortinet.firewall.service") {
            event.rename("fortinet.firewall.service", "network.protocol")?;
        }
        if event.has_value("network.protocol") {
            map_strings(
                event,
                "network.protocol",
                "network.protocol",
                str::to_lowercase,
            )?;
        }
        let _cond = { event.has_value("fortinet.firewall.url") };
        if _cond {
            // on_failure: 1 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if !uri_parts(event, "fortinet.firewall.url", "url", false, false)?
                    && event
                        .get_str("fortinet.firewall.url")
                        .is_some_and(|value| !value.is_empty())
                {
                    return Err(TransformError::ParseError {
                        path: "fortinet.firewall.url".into(),
                        message: "uri_parts: not a parseable URI".into(),
                    });
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "uri_parts")?;
                if let Some(v) = event.get("fortinet.firewall.url").cloned() {
                    event.set("url.original", v)?;
                }
                event.remove("_ingest.on_failure_message");
                event.remove("_ingest.on_failure_processor_type");
                event.remove("_ingest.on_failure_processor_tag");
                if event.get_object("_ingest").is_some_and(|m| m.is_empty()) {
                    event.remove("_ingest");
                }
            }
        }
        if let Some(v) = event
            .get("fortinet.firewall.hostname")
            .filter(|v| !painless_is_empty_value(v))
            .cloned()
        {
            event.set("url.domain", v)?;
        }
        let _cond = {
            !event.has_value("url.scheme")
                && ["http", "https"].contains(&event.get_str("network.protocol").unwrap_or(""))
                && (event.has_value("url.domain") || event.has_value("fortinet.firewall.url"))
        };
        if _cond {
            if let Some(v) = event
                .get("network.protocol")
                .filter(|v| !painless_is_empty_value(v))
                .cloned()
            {
                event.set("url.scheme", v)?;
            }
        }
        let _cond = {
            !event.has_value("url.full")
                && event
                    .get("fortinet.firewall.url")
                    .is_some_and(|v| v.is_string())
                && (event
                    .get_str("fortinet.firewall.url")
                    .is_some_and(|s| s.starts_with("http://"))
                    || event
                        .get_str("fortinet.firewall.url")
                        .is_some_and(|s| s.starts_with("https://")))
        };
        if _cond {
            if let Some(v) = event
                .get("fortinet.firewall.url")
                .filter(|v| !painless_is_empty_value(v))
                .cloned()
            {
                event.set("url.full", v)?;
            }
        }
        let _cond = {
            event.has_value("url.scheme")
                && event.has_value("url.domain")
                && event.has_value("url.path")
                && !event.has_value("url.full")
                && event.has_value("url.query")
        };
        if _cond {
            event.set(
                "url.full",
                json!(format!(
                    "{}://{}{}?{}",
                    event
                        .get("url.scheme")
                        .map_or_else(String::new, template_to_string),
                    event
                        .get("url.domain")
                        .map_or_else(String::new, template_to_string),
                    event
                        .get("url.path")
                        .map_or_else(String::new, template_to_string),
                    event
                        .get("url.query")
                        .map_or_else(String::new, template_to_string)
                )),
            )?;
        }
        let _cond = {
            event.has_value("url.scheme")
                && event.has_value("url.domain")
                && event.has_value("url.path")
                && !event.has_value("url.full")
                && !event.has_value("url.query")
        };
        if _cond {
            event.set(
                "url.full",
                json!(format!(
                    "{}://{}{}",
                    event
                        .get("url.scheme")
                        .map_or_else(String::new, template_to_string),
                    event
                        .get("url.domain")
                        .map_or_else(String::new, template_to_string),
                    event
                        .get("url.path")
                        .map_or_else(String::new, template_to_string)
                )),
            )?;
        }
        event.remove("fortinet.firewall.hostname");
        event.remove("fortinet.firewall.url");
        if event.has_value("fortinet.firewall.xid") {
            event.rename("fortinet.firewall.xid", "dns.id")?;
        }
        let _cond = { event.has_value("fortinet.firewall.scertcname") };
        if _cond {
            event.append(
                "tls.server.x509.subject.common_name",
                json!(
                    event
                        .get("fortinet.firewall.scertcname")
                        .map_or_else(String::new, template_to_string)
                ),
            )?;
        }
        if event.has_value("fortinet.firewall.scertissuer") {
            event.rename("fortinet.firewall.scertissuer", "tls.server.issuer")?;
        }
        let _cond = { event.has_value("tls.server.issuer") };
        if _cond {
            event.append(
                "tls.server.x509.issuer.common_name",
                json!(
                    event
                        .get("tls.server.issuer")
                        .map_or_else(String::new, template_to_string)
                ),
            )?;
        }
        if event.has_value("fortinet.firewall.ccertissuer") {
            event.rename("fortinet.firewall.ccertissuer", "tls.client.issuer")?;
        }
        let _cond = { event.has_value("tls.client.issuer") };
        if _cond {
            event.append(
                "tls.client.x509.issuer.common_name",
                json!(
                    event
                        .get("tls.client.issuer")
                        .map_or_else(String::new, template_to_string)
                ),
            )?;
        }
        if event.has_value("fortinet.firewall.sender") {
            event.rename("fortinet.firewall.sender", "tls.server.issuer")?;
        }
        let _cond = { !event.has_value("tls.server.issuer") };
        if _cond {
            if event.has_value("fortinet.firewall.issuer") {
                event.rename("fortinet.firewall.issuer", "tls.server.issuer")?;
            }
        }
        if event.has_value("fortinet.firewall.authalgo") {
            event.rename(
                "fortinet.firewall.authalgo",
                "tls.server.x509.public_key_algorithm",
            )?;
        }
        let _cond = { !event.has_value("tls.server.x509.public_key_algorithm") };
        if _cond {
            if event.has_value("fortinet.firewall.keyalgo") {
                event.rename(
                    "fortinet.firewall.keyalgo",
                    "tls.server.x509.public_key_algorithm",
                )?;
            }
        }
        let _cond = { !event.has_value("tls.server.not_before") };
        if _cond {
            if event.has_value("fortinet.firewall.notbefore") {
                event.rename("fortinet.firewall.notbefore", "tls.server.not_before")?;
            }
        }
        let _cond = { !event.has_value("tls.server.not_after") };
        if _cond {
            if event.has_value("fortinet.firewall.notafter") {
                event.rename("fortinet.firewall.notafter", "tls.server.not_after")?;
            }
        }
        let _cond = { !event.has_value("tls.server.x509.public_key_size") };
        if _cond {
            if event.has_value("fortinet.firewall.keysize") {
                event.rename(
                    "fortinet.firewall.keysize",
                    "tls.server.x509.public_key_size",
                )?;
            }
        }
        if event.has_value("tls.server.x509.public_key_size") {
            if let Some(val) = event.get("tls.server.x509.public_key_size") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "tls.server.x509.public_key_size".into(),
                        message,
                    })?;
                event.set("tls.server.x509.public_key_size", converted)?;
            }
        }
        let _cond = { !event.has_value("tls.server.x509.serial_number") };
        if _cond {
            if event.has_value("fortinet.firewall.sn") {
                event.rename("fortinet.firewall.sn", "tls.server.x509.serial_number")?;
            }
        }
        let _cond = { !event.has_value("tls.server.hash.sha1") };
        if _cond {
            if event.has_value("fortinet.firewall.certhash") {
                event.rename("fortinet.firewall.certhash", "tls.server.hash.sha1")?;
            }
        }
        let _cond = { event.has_value("tls.server.hash.sha1") };
        if _cond {
            event.append_unique(
                "related.hash",
                json!(
                    event
                        .get("tls.server.hash.sha1")
                        .map_or_else(String::new, template_to_string)
                ),
            )?;
        }
        if let Some(v) = event
            .get("tls.server.not_after")
            .filter(|v| !painless_is_empty_value(v))
            .cloned()
        {
            event.set("tls.server.x509.not_after", v)?;
        }
        if let Some(v) = event
            .get("tls.server.not_before")
            .filter(|v| !painless_is_empty_value(v))
            .cloned()
        {
            event.set("tls.server.x509.not_before", v)?;
        }
        if event.has_value("fortinet.firewall.san") {
            if let Some(s) = event.get_string("fortinet.firewall.san") {
                let mut parts: Vec<Value> = s.split(";").map(|p| json!(p)).collect();
                if parts.len() > 1 {
                    while parts.last().and_then(Value::as_str) == Some("") {
                        parts.pop();
                    }
                }
                event.set("tls.server.x509.alternative_names", Value::Array(parts))?;
            }
        }
        let _cond = { event.has_value("fortinet.firewall.cn") };
        if _cond {
            event.append_unique(
                "tls.server.x509.alternative_names",
                json!(
                    event
                        .get("fortinet.firewall.cn")
                        .map_or_else(String::new, template_to_string)
                ),
            )?;
        }
        if let Some(v) = event
            .get("tls.server.x509.public_key_algorithm")
            .filter(|v| !painless_is_empty_value(v))
            .cloned()
        {
            event.set("tls.client.x509.public_key_algorithm", v)?;
        }
        if event.has_value("fortinet.firewall.kxcurve") {
            event.rename("fortinet.firewall.kxcurve", "tls.curve")?;
        }
        if event.has_value("fortinet.firewall.cipher") {
            event.rename("fortinet.firewall.cipher", "tls.cipher")?;
        }
        if event.has_value("fortinet.firewall.sni") {
            event.rename("fortinet.firewall.sni", "tls.client.server_name")?;
        }
        let _cond = { !event.has_value("destination.domain") };
        if _cond {
            if let Some(v) = event
                .get("tls.client.server_name")
                .filter(|v| !painless_is_empty_value(v))
                .cloned()
            {
                event.set("destination.domain", v)?;
            }
        }
        let _cond = { event.get_str("fortinet.firewall.handshake") == Some("full") };
        if _cond {
            event.set("tls.established", json!(true))?;
        }
        let _cond = {
            event
                .get("fortinet.firewall.tlsver")
                .is_some_and(|v| v.is_string())
        };
        if _cond {
            // The pipeline's script, run by the runtime's equivalent
            painless_exec_plan(
                event,
                compiled_painless!(
                    "da86adf9db7024617db26734f65d3ae8c01582baa8d12a52d532dc46b329f155",
                    r#"{"params":null,"known":["VersionSplit"]}"#,
                    r#"def pat = /\\d+/; def tlsver = ctx.fortinet.firewall.tlsver.toLowerCase(); def matcher = pat.matcher(tlsver); if (!matcher.find()) {\n    return;\n} if (ctx.tls == null) {\n    ctx.tls = new HashMap();\n} ctx.tls.version_protocol = tlsver.substring(0, matcher.start()); ctx.tls.version = tlsver.substring(matcher.start(), tlsver.length()); if (!ctx.tls.version.contains(\".\")) {\n    ctx.tls.version += \".0\";\n}"#
                ),
            )?;
        }
        let _cond = {
            event
                .get("fortinet.firewall.dtype")
                .is_some_and(|v| v.is_string())
        };
        if _cond {
            event.append_unique(
                "vulnerability.category",
                json!(
                    event
                        .get("fortinet.firewall.dtype")
                        .map_or_else(String::new, template_to_string)
                ),
            )?;
        }
        if event.has_value("fortinet.firewall.ref") {
            event.rename("fortinet.firewall.ref", "event.reference")?;
        }
        if event.has_value("fortinet.firewall.filehash") {
            event.rename("fortinet.firewall.filehash", "fortinet.file.hash.crc32")?;
        }
        let _cond = { event.has_value("fortinet.file.hash.crc32") };
        if _cond {
            event.append(
                "related.hash",
                json!(
                    event
                        .get("fortinet.file.hash.crc32")
                        .map_or_else(String::new, template_to_string)
                ),
            )?;
        }
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if event.has_value("dns.question.name") {
                if let Some(domain) = event.get_string("dns.question.name") {
                    // Public suffix list lookup for registered domain extraction.
                    // A failed lookup writes NO target field, which is what
                    // Elasticsearch does.
                    if let Some(rd) = registered_domain_lookup(&domain) {
                        event.set("dns.question.domain", json!(domain))?;
                        if let Some(registered) = rd.registered_domain {
                            event.set("dns.question.registered_domain", json!(registered))?;
                        }
                        event.set("dns.question.top_level_domain", json!(rd.top_level_domain))?;
                        if let Some(sub) = rd.subdomain {
                            event.set("dns.question.subdomain", json!(sub))?;
                        }
                    }
                }
            }
            Ok(())
        })();
        event.remove("dns.question.domain");
        event.remove("fortinet.firewall.cn");
        event.remove("fortinet.firewall.san");
        event.remove("fortinet.firewall.dst_port");
        event.remove("fortinet.firewall.remport");
        event.remove("fortinet.firewall.dstport");
        event.remove("fortinet.firewall.rcvdbyte");
        event.remove("fortinet.firewall.locport");
        event.remove("fortinet.firewall.scertcname");
        event.remove("fortinet.firewall.src_port");
        event.remove("fortinet.firewall.srcport");
        event.remove("fortinet.firewall.sentbyte");
        event.remove("fortinet.firewall.filesize");
        event.remove("fortinet.firewall.dtype");
        event.remove("fortinet.firewall.tlsver");
        // End nested pipeline: "utm"
    }

    let _cond = {
        event.has_value("url.scheme")
            && event.has_value("url.domain")
            && event.has_value("url.path")
            && !event.has_value("url.full")
            && !event.has_value("url.query")
    };
    if _cond {
        event.set(
            "url.full",
            json!(format!(
                "{}://{}{}",
                event
                    .get("url.scheme")
                    .map_or_else(String::new, template_to_string),
                event
                    .get("url.domain")
                    .map_or_else(String::new, template_to_string),
                event
                    .get("url.path")
                    .map_or_else(String::new, template_to_string)
            )),
        )?;
    }

    let _cond = {
        event.has_value("url.scheme")
            && event.has_value("url.domain")
            && event.has_value("url.path")
            && !event.has_value("url.full")
            && event.has_value("url.query")
    };
    if _cond {
        event.set(
            "url.full",
            json!(format!(
                "{}://{}{}?{}",
                event
                    .get("url.scheme")
                    .map_or_else(String::new, template_to_string),
                event
                    .get("url.domain")
                    .map_or_else(String::new, template_to_string),
                event
                    .get("url.path")
                    .map_or_else(String::new, template_to_string),
                event
                    .get("url.query")
                    .map_or_else(String::new, template_to_string)
            )),
        )?;
    }

    let _cond = { !event.has_value("event.action") };
    if _cond {
        if event.has_value("fortinet.firewall.eventtype") {
            event.rename("fortinet.firewall.eventtype", "event.action")?;
        }
    }

    let _cond = { !event.has_value("event.reason") };
    if _cond {
        if event.has_value("fortinet.firewall.reason") {
            event.rename("fortinet.firewall.reason", "event.reason")?;
        }
    }

    let _cond = { !event.has_value("event.reason") };
    if _cond {
        if event.has_value("fortinet.firewall.eventsubtype") {
            event.rename("fortinet.firewall.eventsubtype", "event.reason")?;
        }
    }

    let _cond = { !event.has_value("network.direction") };
    if _cond {
        if event.has_value("fortinet.firewall.dir") {
            event.rename("fortinet.firewall.dir", "network.direction")?;
        }
    }

    let _cond = { !event.has_value("network.direction") };
    if _cond {
        if event.has_value("fortinet.firewall.direction") {
            event.rename("fortinet.firewall.direction", "network.direction")?;
        }
    }

    // on_failure: 1 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("source.ip") {
            if let Some(val) = event.get("source.ip") {
                let converted =
                    convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                        path: "source.ip".into(),
                        message,
                    })?;
                event.set("source.ip", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set(
            "_ingest.on_failure_processor_tag",
            "convert_source_ip_d1d4ef25",
        )?;
        event.remove("source.ip");
        event.remove("_ingest.on_failure_message");
        event.remove("_ingest.on_failure_processor_type");
        event.remove("_ingest.on_failure_processor_tag");
        if event.get_object("_ingest").is_some_and(|m| m.is_empty()) {
            event.remove("_ingest");
        }
    }

    // on_failure: 1 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("destination.ip") {
            if let Some(val) = event.get("destination.ip") {
                let converted =
                    convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                        path: "destination.ip".into(),
                        message,
                    })?;
                event.set("destination.ip", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set(
            "_ingest.on_failure_processor_tag",
            "convert_destination_ip_3561ff45",
        )?;
        event.remove("destination.ip");
        event.remove("_ingest.on_failure_message");
        event.remove("_ingest.on_failure_processor_type");
        event.remove("_ingest.on_failure_processor_tag");
        if event.get_object("_ingest").is_some_and(|m| m.is_empty()) {
            event.remove("_ingest");
        }
    }

    let _cond = { !event.has_value("network.direction") };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if event.has_value("source.ip") {
                // Classify network direction against the internal network ranges
                if let (Some(src), Some(dst)) = (
                    event.get_string("source.ip"),
                    event.get_string("destination.ip"),
                ) {
                    if let Some(listed) = event.get_array("_temp.internal_networks") {
                        let listed: Vec<String> = listed
                            .iter()
                            .filter_map(|v| v.as_str().map(str::to_string))
                            .collect();
                        let networks: Vec<&str> = listed.iter().map(String::as_str).collect();
                        let direction = match (
                            ip_in_networks(&src, &networks),
                            ip_in_networks(&dst, &networks),
                        ) {
                            (true, false) => "outbound",
                            (false, true) => "inbound",
                            (true, true) => "internal",
                            (false, false) => "external",
                        };
                        event.set("network.direction", json!(direction))?;
                    }
                }
            }
            Ok(())
        })();
    }

    let _cond = {
        event.has_value("_temp.external_interfaces")
            && event.has_value("_temp.internal_interfaces")
            && event.has_value("observer.ingress.interface.name")
            && event.has_value("observer.egress.interface.name")
            && event.get("_temp.external_interfaces").is_some_and(|v| {
                match (v, event.get("observer.ingress.interface.name")) {
                    (serde_json::Value::Array(a), Some(n)) => a.iter().any(|x| x == n),
                    (serde_json::Value::String(s), Some(serde_json::Value::String(n))) => {
                        s.contains(n.as_str())
                    }
                    _ => false,
                }
            })
            && event.get("_temp.internal_interfaces").is_some_and(|v| {
                match (v, event.get("observer.egress.interface.name")) {
                    (serde_json::Value::Array(a), Some(n)) => a.iter().any(|x| x == n),
                    (serde_json::Value::String(s), Some(serde_json::Value::String(n))) => {
                        s.contains(n.as_str())
                    }
                    _ => false,
                }
            })
    };
    if _cond {
        event.set("network.direction", json!("inbound"))?;
    }

    let _cond = {
        event.has_value("_temp.external_interfaces")
            && event.has_value("_temp.internal_interfaces")
            && event.has_value("observer.ingress.interface.name")
            && event.has_value("observer.egress.interface.name")
            && event.get("_temp.external_interfaces").is_some_and(|v| {
                match (v, event.get("observer.egress.interface.name")) {
                    (serde_json::Value::Array(a), Some(n)) => a.iter().any(|x| x == n),
                    (serde_json::Value::String(s), Some(serde_json::Value::String(n))) => {
                        s.contains(n.as_str())
                    }
                    _ => false,
                }
            })
            && event.get("_temp.internal_interfaces").is_some_and(|v| {
                match (v, event.get("observer.ingress.interface.name")) {
                    (serde_json::Value::Array(a), Some(n)) => a.iter().any(|x| x == n),
                    (serde_json::Value::String(s), Some(serde_json::Value::String(n))) => {
                        s.contains(n.as_str())
                    }
                    _ => false,
                }
            })
    };
    if _cond {
        event.set("network.direction", json!("outbound"))?;
    }

    let _cond = {
        event.has_value("_temp.external_interfaces")
            && event.has_value("_temp.internal_interfaces")
            && event.has_value("observer.ingress.interface.name")
            && event.has_value("observer.egress.interface.name")
            && event.get("_temp.internal_interfaces").is_some_and(|v| {
                match (v, event.get("observer.egress.interface.name")) {
                    (serde_json::Value::Array(a), Some(n)) => a.iter().any(|x| x == n),
                    (serde_json::Value::String(s), Some(serde_json::Value::String(n))) => {
                        s.contains(n.as_str())
                    }
                    _ => false,
                }
            })
            && event.get("_temp.internal_interfaces").is_some_and(|v| {
                match (v, event.get("observer.ingress.interface.name")) {
                    (serde_json::Value::Array(a), Some(n)) => a.iter().any(|x| x == n),
                    (serde_json::Value::String(s), Some(serde_json::Value::String(n))) => {
                        s.contains(n.as_str())
                    }
                    _ => false,
                }
            })
    };
    if _cond {
        event.set("network.direction", json!("internal"))?;
    }

    let _cond = {
        event.has_value("_temp.external_interfaces")
            && event.has_value("_temp.internal_interfaces")
            && event.has_value("observer.ingress.interface.name")
            && event.has_value("observer.egress.interface.name")
            && event.get("_temp.external_interfaces").is_some_and(|v| {
                match (v, event.get("observer.egress.interface.name")) {
                    (serde_json::Value::Array(a), Some(n)) => a.iter().any(|x| x == n),
                    (serde_json::Value::String(s), Some(serde_json::Value::String(n))) => {
                        s.contains(n.as_str())
                    }
                    _ => false,
                }
            })
            && event.get("_temp.external_interfaces").is_some_and(|v| {
                match (v, event.get("observer.ingress.interface.name")) {
                    (serde_json::Value::Array(a), Some(n)) => a.iter().any(|x| x == n),
                    (serde_json::Value::String(s), Some(serde_json::Value::String(n))) => {
                        s.contains(n.as_str())
                    }
                    _ => false,
                }
            })
    };
    if _cond {
        event.set("network.direction", json!("external"))?;
    }

    let _cond =
        {
            event.has_value("_temp.external_interfaces")
                && event.has_value("_temp.internal_interfaces")
                && event.has_value("observer.egress.interface.name")
                && event.has_value("observer.ingress.interface.name")
                && ((!(event.get("_temp.external_interfaces").is_some_and(|v| {
                    match (v, event.get("observer.egress.interface.name")) {
                        (serde_json::Value::Array(a), Some(n)) => a.iter().any(|x| x == n),
                        (serde_json::Value::String(s), Some(serde_json::Value::String(n))) => {
                            s.contains(n.as_str())
                        }
                        _ => false,
                    }
                })) && !(event.get("_temp.internal_interfaces").is_some_and(|v| {
                    match (v, event.get("observer.egress.interface.name")) {
                        (serde_json::Value::Array(a), Some(n)) => a.iter().any(|x| x == n),
                        (serde_json::Value::String(s), Some(serde_json::Value::String(n))) => {
                            s.contains(n.as_str())
                        }
                        _ => false,
                    }
                }))) || (!(event.get("_temp.external_interfaces").is_some_and(|v| {
                    match (v, event.get("observer.ingress.interface.name")) {
                        (serde_json::Value::Array(a), Some(n)) => a.iter().any(|x| x == n),
                        (serde_json::Value::String(s), Some(serde_json::Value::String(n))) => {
                            s.contains(n.as_str())
                        }
                        _ => false,
                    }
                })) && !(event.get("_temp.internal_interfaces").is_some_and(
                    |v| match (v, event.get("observer.ingress.interface.name")) {
                        (serde_json::Value::Array(a), Some(n)) => a.iter().any(|x| x == n),
                        (serde_json::Value::String(s), Some(serde_json::Value::String(n))) => {
                            s.contains(n.as_str())
                        }
                        _ => false,
                    },
                ))))
        };
    if _cond {
        event.set("network.direction", json!("unknown"))?;
    }

    let _cond = {
        event
            .get("network.direction")
            .is_some_and(|v| v.is_string())
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            // The pipeline's script, run by the runtime's equivalent
            painless_exec_plan_params(
                event,
                compiled_painless!(
                    "d9f3b6f0d43bac3da659e4f1e031c3f2cff93934d375b70037a4cb119f958f4e",
                    r#"{"params":{"LookupNormalise":[{"key":"network.direction","fold":"Lower","target":"network.direction"},{"statements":[{"If":{"test":[["Never"]],"then":["Return"],"alt":[]}}],"whole":false}]},"known":[]}"#
                ),
                cached_params!("{\"outgoing\":\"outbound\",\"incoming\":\"inbound\"}"),
            )?;
            Ok(())
        })();
    }

    let _cond = {
        event.has_value("network.direction")
            && !([
                "ingress", "egress", "inbound", "outbound", "internal", "external",
            ]
            .contains(&event.get_str("network.direction").unwrap_or("")))
    };
    if _cond {
        event.set("network.direction", json!("unknown"))?;
    }

    let _cond = {
        !event.has_value("observer.ingress.interface.name")
            && (["ingress", "inbound", "internal"]
                .contains(&event.get_str("network.direction").unwrap_or("")))
    };
    if _cond {
        if event.has_value("fortinet.firewall.interface") {
            event.rename(
                "fortinet.firewall.interface",
                "observer.ingress.interface.name",
            )?;
        }
    }

    let _cond = {
        !event.has_value("observer.egress.interface.name")
            && (["egress", "outbound", "external"]
                .contains(&event.get_str("network.direction").unwrap_or("")))
    };
    if _cond {
        if event.has_value("fortinet.firewall.interface") {
            event.rename(
                "fortinet.firewall.interface",
                "observer.egress.interface.name",
            )?;
        }
    }

    if event.has_value("fortinet.firewall.auditid") {
        if let Some(val) = event.get("fortinet.firewall.auditid") {
            let converted =
                convert_value(val, "long").map_err(|message| TransformError::ParseError {
                    path: "fortinet.firewall.auditid".into(),
                    message,
                })?;
            event.set("fortinet.firewall.auditid", converted)?;
        }
    }

    if event.has_value("fortinet.firewall.audittime") {
        if let Some(val) = event.get("fortinet.firewall.audittime") {
            let converted =
                convert_value(val, "long").map_err(|message| TransformError::ParseError {
                    path: "fortinet.firewall.audittime".into(),
                    message,
                })?;
            event.set("fortinet.firewall.audittime", converted)?;
        }
    }

    if event.has_value("fortinet.firewall.quotamax") {
        if let Some(val) = event.get("fortinet.firewall.quotamax") {
            let converted =
                convert_value(val, "long").map_err(|message| TransformError::ParseError {
                    path: "fortinet.firewall.quotamax".into(),
                    message,
                })?;
            event.set("fortinet.firewall.quotamax", converted)?;
        }
    }

    if event.has_value("fortinet.firewall.quotaused") {
        if let Some(val) = event.get("fortinet.firewall.quotaused") {
            let converted =
                convert_value(val, "long").map_err(|message| TransformError::ParseError {
                    path: "fortinet.firewall.quotaused".into(),
                    message,
                })?;
            event.set("fortinet.firewall.quotaused", converted)?;
        }
    }

    if event.has_value("fortinet.firewall.size") {
        if let Some(val) = event.get("fortinet.firewall.size") {
            let converted =
                convert_value(val, "long").map_err(|message| TransformError::ParseError {
                    path: "fortinet.firewall.size".into(),
                    message,
                })?;
            event.set("fortinet.firewall.size", converted)?;
        }
    }

    if event.has_value("fortinet.firewall.disklograte") {
        if let Some(val) = event.get("fortinet.firewall.disklograte") {
            let converted =
                convert_value(val, "long").map_err(|message| TransformError::ParseError {
                    path: "fortinet.firewall.disklograte".into(),
                    message,
                })?;
            event.set("fortinet.firewall.disklograte", converted)?;
        }
    }

    if event.has_value("fortinet.firewall.fazlograte") {
        if let Some(val) = event.get("fortinet.firewall.fazlograte") {
            let converted =
                convert_value(val, "long").map_err(|message| TransformError::ParseError {
                    path: "fortinet.firewall.fazlograte".into(),
                    message,
                })?;
            event.set("fortinet.firewall.fazlograte", converted)?;
        }
    }

    if event.has_value("fortinet.firewall.lanin") {
        if let Some(val) = event.get("fortinet.firewall.lanin") {
            let converted =
                convert_value(val, "long").map_err(|message| TransformError::ParseError {
                    path: "fortinet.firewall.lanin".into(),
                    message,
                })?;
            event.set("fortinet.firewall.lanin", converted)?;
        }
    }

    if event.has_value("fortinet.firewall.lanout") {
        if let Some(val) = event.get("fortinet.firewall.lanout") {
            let converted =
                convert_value(val, "long").map_err(|message| TransformError::ParseError {
                    path: "fortinet.firewall.lanout".into(),
                    message,
                })?;
            event.set("fortinet.firewall.lanout", converted)?;
        }
    }

    if event.has_value("fortinet.firewall.setuprate") {
        if let Some(val) = event.get("fortinet.firewall.setuprate") {
            let converted =
                convert_value(val, "long").map_err(|message| TransformError::ParseError {
                    path: "fortinet.firewall.setuprate".into(),
                    message,
                })?;
            event.set("fortinet.firewall.setuprate", converted)?;
        }
    }

    if event.has_value("fortinet.firewall.wanin") {
        if let Some(val) = event.get("fortinet.firewall.wanin") {
            let converted =
                convert_value(val, "long").map_err(|message| TransformError::ParseError {
                    path: "fortinet.firewall.wanin".into(),
                    message,
                })?;
            event.set("fortinet.firewall.wanin", converted)?;
        }
    }

    if event.has_value("fortinet.firewall.wanout") {
        if let Some(val) = event.get("fortinet.firewall.wanout") {
            let converted =
                convert_value(val, "long").map_err(|message| TransformError::ParseError {
                    path: "fortinet.firewall.wanout".into(),
                    message,
                })?;
            event.set("fortinet.firewall.wanout", converted)?;
        }
    }

    let _cond = { !event.has_value("source.geo") };
    if _cond {
        if event.has_value("source.ip") {
            if let Some(ip_str) = event.get_string("source.ip") {
                let ip_str = ip_str.to_string();
                // GeoIP enrichment (GeoLite2-City.mmdb)
                if let Ok(geo) = geoip_lookup("geoip_city", &ip_str) {
                    if let Some(v) = geo.get("country_iso_code") {
                        event.set("source.geo.country_iso_code", v.clone())?;
                    }
                    if let Some(v) = geo.get("country_name") {
                        event.set("source.geo.country_name", v.clone())?;
                    }
                    if let Some(v) = geo.get("continent_name") {
                        event.set("source.geo.continent_name", v.clone())?;
                    }
                    if let Some(v) = geo.get("region_iso_code") {
                        event.set("source.geo.region_iso_code", v.clone())?;
                    }
                    if let Some(v) = geo.get("region_name") {
                        event.set("source.geo.region_name", v.clone())?;
                    }
                    if let Some(v) = geo.get("city_name") {
                        event.set("source.geo.city_name", v.clone())?;
                    }
                    if let Some(v) = geo.get("timezone") {
                        event.set("source.geo.timezone", v.clone())?;
                    }
                    if let Some(v) = geo.get("location") {
                        event.set("source.geo.location", v.clone())?;
                    }
                }
            }
        }
    }

    let _cond = { !event.has_value("destination.geo") };
    if _cond {
        if event.has_value("destination.ip") {
            if let Some(ip_str) = event.get_string("destination.ip") {
                let ip_str = ip_str.to_string();
                // GeoIP enrichment (GeoLite2-City.mmdb)
                if let Ok(geo) = geoip_lookup("geoip_city", &ip_str) {
                    if let Some(v) = geo.get("country_iso_code") {
                        event.set("destination.geo.country_iso_code", v.clone())?;
                    }
                    if let Some(v) = geo.get("country_name") {
                        event.set("destination.geo.country_name", v.clone())?;
                    }
                    if let Some(v) = geo.get("continent_name") {
                        event.set("destination.geo.continent_name", v.clone())?;
                    }
                    if let Some(v) = geo.get("region_iso_code") {
                        event.set("destination.geo.region_iso_code", v.clone())?;
                    }
                    if let Some(v) = geo.get("region_name") {
                        event.set("destination.geo.region_name", v.clone())?;
                    }
                    if let Some(v) = geo.get("city_name") {
                        event.set("destination.geo.city_name", v.clone())?;
                    }
                    if let Some(v) = geo.get("timezone") {
                        event.set("destination.geo.timezone", v.clone())?;
                    }
                    if let Some(v) = geo.get("location") {
                        event.set("destination.geo.location", v.clone())?;
                    }
                }
            }
        }
    }

    if event.has_value("source.ip") {
        if let Some(ip_str) = event.get_string("source.ip") {
            let ip_str = ip_str.to_string();
            // GeoIP enrichment (GeoLite2-ASN.mmdb)
            if let Ok(geo) = geoip_lookup("geoip_asn", &ip_str) {
                if let Some(v) = geo.get("asn") {
                    event.set("source.as.asn", v.clone())?;
                }
                if let Some(v) = geo.get("organization_name") {
                    event.set("source.as.organization_name", v.clone())?;
                }
            }
        }
    }

    if event.has_value("destination.ip") {
        if let Some(ip_str) = event.get_string("destination.ip") {
            let ip_str = ip_str.to_string();
            // GeoIP enrichment (GeoLite2-ASN.mmdb)
            if let Ok(geo) = geoip_lookup("geoip_asn", &ip_str) {
                if let Some(v) = geo.get("asn") {
                    event.set("destination.as.asn", v.clone())?;
                }
                if let Some(v) = geo.get("organization_name") {
                    event.set("destination.as.organization_name", v.clone())?;
                }
            }
        }
    }

    let _cond = { !event.has_value("source.geo") };
    if _cond {
        if event.has_value("source.nat.ip") {
            if let Some(ip_str) = event.get_string("source.nat.ip") {
                let ip_str = ip_str.to_string();
                // GeoIP enrichment (GeoLite2-City.mmdb)
                if let Ok(geo) = geoip_lookup("geoip_city", &ip_str) {
                    if let Some(v) = geo.get("country_iso_code") {
                        event.set("source.geo.country_iso_code", v.clone())?;
                    }
                    if let Some(v) = geo.get("country_name") {
                        event.set("source.geo.country_name", v.clone())?;
                    }
                    if let Some(v) = geo.get("continent_name") {
                        event.set("source.geo.continent_name", v.clone())?;
                    }
                    if let Some(v) = geo.get("region_iso_code") {
                        event.set("source.geo.region_iso_code", v.clone())?;
                    }
                    if let Some(v) = geo.get("region_name") {
                        event.set("source.geo.region_name", v.clone())?;
                    }
                    if let Some(v) = geo.get("city_name") {
                        event.set("source.geo.city_name", v.clone())?;
                    }
                    if let Some(v) = geo.get("timezone") {
                        event.set("source.geo.timezone", v.clone())?;
                    }
                    if let Some(v) = geo.get("location") {
                        event.set("source.geo.location", v.clone())?;
                    }
                }
            }
        }
    }

    let _cond = { !event.has_value("destination.geo") };
    if _cond {
        if event.has_value("destination.nat.ip") {
            if let Some(ip_str) = event.get_string("destination.nat.ip") {
                let ip_str = ip_str.to_string();
                // GeoIP enrichment (GeoLite2-City.mmdb)
                if let Ok(geo) = geoip_lookup("geoip_city", &ip_str) {
                    if let Some(v) = geo.get("country_iso_code") {
                        event.set("destination.geo.country_iso_code", v.clone())?;
                    }
                    if let Some(v) = geo.get("country_name") {
                        event.set("destination.geo.country_name", v.clone())?;
                    }
                    if let Some(v) = geo.get("continent_name") {
                        event.set("destination.geo.continent_name", v.clone())?;
                    }
                    if let Some(v) = geo.get("region_iso_code") {
                        event.set("destination.geo.region_iso_code", v.clone())?;
                    }
                    if let Some(v) = geo.get("region_name") {
                        event.set("destination.geo.region_name", v.clone())?;
                    }
                    if let Some(v) = geo.get("city_name") {
                        event.set("destination.geo.city_name", v.clone())?;
                    }
                    if let Some(v) = geo.get("timezone") {
                        event.set("destination.geo.timezone", v.clone())?;
                    }
                    if let Some(v) = geo.get("location") {
                        event.set("destination.geo.location", v.clone())?;
                    }
                }
            }
        }
    }

    let _cond = { !event.has_value("source.as") };
    if _cond {
        if event.has_value("source.nat.ip") {
            if let Some(ip_str) = event.get_string("source.nat.ip") {
                let ip_str = ip_str.to_string();
                // GeoIP enrichment (GeoLite2-ASN.mmdb)
                if let Ok(geo) = geoip_lookup("geoip_asn", &ip_str) {
                    if let Some(v) = geo.get("asn") {
                        event.set("source.as.asn", v.clone())?;
                    }
                    if let Some(v) = geo.get("organization_name") {
                        event.set("source.as.organization_name", v.clone())?;
                    }
                }
            }
        }
    }

    let _cond = { !event.has_value("destination.as") };
    if _cond {
        if event.has_value("destination.nat.ip") {
            if let Some(ip_str) = event.get_string("destination.nat.ip") {
                let ip_str = ip_str.to_string();
                // GeoIP enrichment (GeoLite2-ASN.mmdb)
                if let Ok(geo) = geoip_lookup("geoip_asn", &ip_str) {
                    if let Some(v) = geo.get("asn") {
                        event.set("destination.as.asn", v.clone())?;
                    }
                    if let Some(v) = geo.get("organization_name") {
                        event.set("destination.as.organization_name", v.clone())?;
                    }
                }
            }
        }
    }

    if event.has_value("source.as.asn") {
        event.rename("source.as.asn", "source.as.number")?;
    }

    if event.has_value("source.as.organization_name") {
        event.rename("source.as.organization_name", "source.as.organization.name")?;
    }

    if event.has_value("destination.as.asn") {
        event.rename("destination.as.asn", "destination.as.number")?;
    }

    if event.has_value("destination.as.organization_name") {
        event.rename(
            "destination.as.organization_name",
            "destination.as.organization.name",
        )?;
    }

    let _cond = { event.has_value("source.bytes") && event.has_value("destination.bytes") };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            // The pipeline's script, emitted as the runtime's equivalent
            sum_directions_into_existing(event, &["bytes"]);
            Ok(())
        })();
    }

    let _cond = { event.has_value("source.packets") && event.has_value("destination.packets") };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            // The pipeline's script, emitted as the runtime's equivalent
            sum_directions_into_existing(event, &["packets"]);
            Ok(())
        })();
    }

    let _cond = { event.has_value("network.iana_number") };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            // The pipeline's script, run by the runtime's equivalent
            painless_exec_plan(
                event,
                compiled_painless!(
                    "545279c4d643ce7d4d0abdf23cb5da7630f5a05e1c60d163acfd1103faf4785f",
                    r#"{"params":null,"known":[{"EqualityLadder":{"subject":"network.iana_number","fold_case":false,"test":"Equals","arms":[{"literals":["0"],"writes":[["network.transport","hopopt"]],"removes":[]},{"literals":["1"],"writes":[["network.transport","icmp"]],"removes":[]},{"literals":["2"],"writes":[["network.transport","igmp"]],"removes":[]},{"literals":["6"],"writes":[["network.transport","tcp"]],"removes":[]},{"literals":["8"],"writes":[["network.transport","egp"]],"removes":[]},{"literals":["17"],"writes":[["network.transport","udp"]],"removes":[]},{"literals":["47"],"writes":[["network.transport","gre"]],"removes":[]},{"literals":["50"],"writes":[["network.transport","esp"]],"removes":[]},{"literals":["58"],"writes":[["network.transport","ipv6-icmp"]],"removes":[]},{"literals":["112"],"writes":[["network.transport","vrrp"]],"removes":[]},{"literals":["132"],"writes":[["network.transport","sctp"]],"removes":[]}]}}]}"#
                ),
            )?;
            Ok(())
        })();
    }

    if event.has_value("source.mac") {
        map_strings(event, "source.mac", "source.mac", str::to_uppercase)?;
    }

    if event.has_value("source.mac") {
        gsub_field(
            event,
            "source.mac",
            "source.mac",
            cached_regex!("[:.]"),
            "-",
        )?;
    }

    let _cond = { event.has_value("source.ip") };
    if _cond {
        event.append_unique(
            "related.ip",
            json!(
                event
                    .get("source.ip")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    let _cond = { event.has_value("destination.ip") };
    if _cond {
        event.append_unique(
            "related.ip",
            json!(
                event
                    .get("destination.ip")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    let _cond = { event.has_value("source.nat.ip") };
    if _cond {
        event.append_unique(
            "related.ip",
            json!(
                event
                    .get("source.nat.ip")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    let _cond = { event.has_value("destination.nat.ip") };
    if _cond {
        event.append_unique(
            "related.ip",
            json!(
                event
                    .get("destination.nat.ip")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    let _cond = { event.has_value("fortinet.firewall.ip") };
    if _cond {
        event.append_unique(
            "related.ip",
            json!(
                event
                    .get("fortinet.firewall.ip")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    let _cond = { event.has_value("fortinet.firewall.assignip") };
    if _cond {
        event.append_unique(
            "related.ip",
            json!(
                event
                    .get("fortinet.firewall.assignip")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    let _cond = { event.has_value("fortinet.firewall.tunnelip") };
    if _cond {
        event.append_unique(
            "related.ip",
            json!(
                event
                    .get("fortinet.firewall.tunnelip")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    let _cond = { event.has_value("source.user.name") };
    if _cond {
        event.append_unique(
            "related.user",
            json!(
                event
                    .get("source.user.name")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    let _cond = { event.has_value("destination.user.name") };
    if _cond {
        event.append_unique(
            "related.user",
            json!(
                event
                    .get("destination.user.name")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    let _cond = { event.has_value("destination.address") };
    if _cond {
        event.append_unique(
            "related.hosts",
            json!(
                event
                    .get("destination.address")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    let _cond = { event.has_value("source.address") };
    if _cond {
        event.append_unique(
            "related.hosts",
            json!(
                event
                    .get("source.address")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    let _cond = { event.has_value("host.name") };
    if _cond {
        event.append_unique(
            "related.hosts",
            json!(
                event
                    .get("host.name")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    let _cond = { event.has_value("dns.question.name") };
    if _cond {
        event.append_unique(
            "related.hosts",
            json!(
                event
                    .get("dns.question.name")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    // The pipeline's script, run by the runtime's equivalent
    painless_exec_plan(
        event,
        compiled_painless!(
            "fe3131739215f62c3b8bc05139e46f2e9c828a5695f20be9273b84a64ab39c20",
            r#"{"params":null,"known":[{"AppendUnique":{"from":"dns.resolved_ip","into":"related.ip"}}]}"#
        ),
    )?;

    // The pipeline's script, emitted as the runtime's equivalent
    drop_empty(
        event,
        &DropPolicy {
            nulls: true,
            empty_strings: true,
            empty_collections: true,
            prune_lists: true,
            ..DropPolicy::none()
        },
        None,
    );

    event.remove("_temp");
    event.remove("_conf");
    event.remove("fortinet.firewall.tz");
    event.remove("fortinet.firewall.date");
    event.remove("fortinet.firewall.devid");
    event.remove("fortinet.firewall.eventtime");
    event.remove("fortinet.firewall.time");
    event.remove("fortinet.firewall.duration");

    let _cond = { event.has_value("error.message") };
    if _cond {
        event.append_unique("tags", json!("preserve_original_event"))?;
    }

    *ran_to_end = true;
    Ok(TransformResult::Continue)
}
