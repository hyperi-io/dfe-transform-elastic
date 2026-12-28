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
                event.set("event.kind", json!("pipeline_error"))?;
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

    event.set("event.kind", json!("event"))?;

    event.set("event.category", Value::Array(vec![json!("network")]))?;

    event.set("observer.vendor", json!("Fortinet"))?;

    event.set("observer.product", json!("FortiProxy"))?;

    event.set("observer.type", json!("proxy"))?;

    if let Some(input) = event.get_string("message") {
        // Grok pattern: ^(?:(?:<%{NONNEGINT:log.syslog.priority:int}>))?%{GREEDYDATA:message}$
        if !cached_grok!("^(?:(?:<%{NONNEGINT:log.syslog.priority:int}>))?%{GREEDYDATA:message}$")
            .extract_into(&input, event)?
        {
            return Err(TransformError::GrokNoMatch { value: input });
        }
    }

    // The pipeline's script, emitted as the runtime's equivalent
    syslog_priority(event, &SyslogPriorityScript::new(None, true, true, false));

    gsub_field(
        event,
        "message",
        "message",
        cached_regex!("[\u{0}-\u{1f}\u{7f}]"),
        "",
    )?;

    // The pipeline's script, emitted as the runtime's equivalent
    kv_into_fields(event, "_fields_");

    if let Some(v) = event
        .get("_fields_.tz")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("event.timezone", v)?;
    }

    let _cond = { event.get("event.timezone").is_some_and(|v| v.is_string()) };
    if _cond {
        event.set(
            "_temp_.timestamp",
            json!(format!(
                "{} {} {}",
                event
                    .get("_fields_.date")
                    .map_or_else(String::new, template_to_string),
                event
                    .get("_fields_.time")
                    .map_or_else(String::new, template_to_string),
                event
                    .get("event.timezone")
                    .map_or_else(String::new, template_to_string)
            )),
        )?;
    }

    let _cond = { !(event.get("event.timezone").is_some_and(|v| v.is_string())) };
    if _cond {
        event.set(
            "_temp_.timestamp",
            json!(format!(
                "{} {}",
                event
                    .get("_fields_.date")
                    .map_or_else(String::new, template_to_string),
                event
                    .get("_fields_.time")
                    .map_or_else(String::new, template_to_string)
            )),
        )?;
    }

    if let Some(date_str) = event.get_as_string("_temp_.timestamp") {
        match parse_date_out(
            &date_str,
            &["yyyy-MM-dd HH:mm:ss Z", "yyyy-MM-dd HH:mm:ss"],
            None,
            None,
        ) {
            Some(parsed) => event.set("@timestamp", parsed)?,
            None => {
                return Err(TransformError::ParseError {
                    path: "_temp_.timestamp".into(),
                    message: format!("unable to parse date [{date_str}]"),
                });
            }
        }
    }

    event.remove("_fields_.date");
    event.remove("_fields_.time");
    event.remove("_fields_.tz");
    event.remove("message");

    if event.has_value("_fields_.count") {
        if let Some(val) = event.get("_fields_.count") {
            let converted =
                convert_value(val, "long").map_err(|message| TransformError::ParseError {
                    path: "_fields_.count".into(),
                    message,
                })?;
            event.set("_fields_.count", converted)?;
        }
    }

    if event.has_value("_fields_.craction") {
        if let Some(val) = event.get("_fields_.craction") {
            let converted =
                convert_value(val, "long").map_err(|message| TransformError::ParseError {
                    path: "_fields_.craction".into(),
                    message,
                })?;
            event.set("_fields_.craction", converted)?;
        }
    }

    if event.has_value("_fields_.crscore") {
        if let Some(val) = event.get("_fields_.crscore") {
            let converted =
                convert_value(val, "long").map_err(|message| TransformError::ParseError {
                    path: "_fields_.crscore".into(),
                    message,
                })?;
            event.set("_fields_.crscore", converted)?;
        }
    }

    if event.has_value("_fields_.dstip") {
        if let Some(val) = event.get("_fields_.dstip") {
            let converted =
                convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                    path: "_fields_.dstip".into(),
                    message,
                })?;
            event.set("_fields_.dstip", converted)?;
        }
    }

    if event.has_value("_fields_.dstport") {
        if let Some(val) = event.get("_fields_.dstport") {
            let converted =
                convert_value(val, "long").map_err(|message| TransformError::ParseError {
                    path: "_fields_.dstport".into(),
                    message,
                })?;
            event.set("_fields_.dstport", converted)?;
        }
    }

    if event.has_value("_fields_.duration") {
        if let Some(val) = event.get("_fields_.duration") {
            let converted =
                convert_value(val, "long").map_err(|message| TransformError::ParseError {
                    path: "_fields_.duration".into(),
                    message,
                })?;
            event.set("_fields_.duration", converted)?;
        }
    }

    if event.has_value("_fields_.filesize") {
        if let Some(val) = event.get("_fields_.filesize") {
            let converted =
                convert_value(val, "long").map_err(|message| TransformError::ParseError {
                    path: "_fields_.filesize".into(),
                    message,
                })?;
            event.set("_fields_.filesize", converted)?;
        }
    }

    if event.has_value("_fields_.pdstport") {
        if let Some(val) = event.get("_fields_.pdstport") {
            let converted =
                convert_value(val, "long").map_err(|message| TransformError::ParseError {
                    path: "_fields_.pdstport".into(),
                    message,
                })?;
            event.set("_fields_.pdstport", converted)?;
        }
    }

    if event.has_value("_fields_.psrcport") {
        if let Some(val) = event.get("_fields_.psrcport") {
            let converted =
                convert_value(val, "long").map_err(|message| TransformError::ParseError {
                    path: "_fields_.psrcport".into(),
                    message,
                })?;
            event.set("_fields_.psrcport", converted)?;
        }
    }

    if event.has_value("_fields_.rcvdbyte") {
        if let Some(val) = event.get("_fields_.rcvdbyte") {
            let converted =
                convert_value(val, "long").map_err(|message| TransformError::ParseError {
                    path: "_fields_.rcvdbyte".into(),
                    message,
                })?;
            event.set("_fields_.rcvdbyte", converted)?;
        }
    }

    if event.has_value("_fields_.rcvdpkt") {
        if let Some(val) = event.get("_fields_.rcvdpkt") {
            let converted =
                convert_value(val, "long").map_err(|message| TransformError::ParseError {
                    path: "_fields_.rcvdpkt".into(),
                    message,
                })?;
            event.set("_fields_.rcvdpkt", converted)?;
        }
    }

    if event.has_value("_fields_.sentbyte") {
        if let Some(val) = event.get("_fields_.sentbyte") {
            let converted =
                convert_value(val, "long").map_err(|message| TransformError::ParseError {
                    path: "_fields_.sentbyte".into(),
                    message,
                })?;
            event.set("_fields_.sentbyte", converted)?;
        }
    }

    if event.has_value("_fields_.srcip") {
        if let Some(val) = event.get("_fields_.srcip") {
            let converted =
                convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                    path: "_fields_.srcip".into(),
                    message,
                })?;
            event.set("_fields_.srcip", converted)?;
        }
    }

    if event.has_value("_fields_.srcport") {
        if let Some(val) = event.get("_fields_.srcport") {
            let converted =
                convert_value(val, "long").map_err(|message| TransformError::ParseError {
                    path: "_fields_.srcport".into(),
                    message,
                })?;
            event.set("_fields_.srcport", converted)?;
        }
    }

    if event.has_value("_fields_.vrf") {
        if let Some(val) = event.get("_fields_.vrf") {
            let converted =
                convert_value(val, "long").map_err(|message| TransformError::ParseError {
                    path: "_fields_.vrf".into(),
                    message,
                })?;
            event.set("_fields_.vrf", converted)?;
        }
    }

    if event.has_value("_fields_.wanin") {
        if let Some(val) = event.get("_fields_.wanin") {
            let converted =
                convert_value(val, "long").map_err(|message| TransformError::ParseError {
                    path: "_fields_.wanin".into(),
                    message,
                })?;
            event.set("_fields_.wanin", converted)?;
        }
    }

    if event.has_value("_fields_.wanout") {
        if let Some(val) = event.get("_fields_.wanout") {
            let converted =
                convert_value(val, "long").map_err(|message| TransformError::ParseError {
                    path: "_fields_.wanout".into(),
                    message,
                })?;
            event.set("_fields_.wanout", converted)?;
        }
    }

    if event.has_value("_fields_.logver") {
        if let Some(val) = event.get("_fields_.logver") {
            let converted =
                convert_value(val, "long").map_err(|message| TransformError::ParseError {
                    path: "_fields_.logver".into(),
                    message,
                })?;
            event.set("_fields_.logver", converted)?;
        }
    }

    let _cond = {
        event
            .get("_fields_.eventtime")
            .is_some_and(|v| v.is_string())
            && event
                .get_as_string("_fields_.eventtime")
                .is_some_and(|s| s.len() == 19)
    };
    if _cond {
        gsub_field(
            event,
            "_fields_.eventtime",
            "_fields_.eventtime",
            cached_regex!("\\d{6}$"),
            "",
        )?;
    }

    let _cond = {
        event
            .get("_fields_.eventtime")
            .is_some_and(|v| v.is_string())
            && event
                .get_as_string("_fields_.eventtime")
                .is_some_and(|s| s.len() == 13)
    };
    if _cond {
        if let Some(date_str) = event.get_as_string("_fields_.eventtime") {
            match parse_date_out(&date_str, &["UNIX_MS"], None, None) {
                Some(parsed) => event.set("_fields_.eventtime", parsed)?,
                None => {
                    return Err(TransformError::ParseError {
                        path: "_fields_.eventtime".into(),
                        message: format!("unable to parse date [{date_str}]"),
                    });
                }
            }
        }
    }

    let _cond = {
        event
            .get("_fields_.eventtime")
            .is_some_and(|v| v.is_string())
            && event
                .get_as_string("_fields_.eventtime")
                .is_some_and(|s| s.len() == 10)
    };
    if _cond {
        if let Some(date_str) = event.get_as_string("_fields_.eventtime") {
            match parse_date_out(&date_str, &["UNIX"], None, None) {
                Some(parsed) => event.set("_fields_.eventtime", parsed)?,
                None => {
                    return Err(TransformError::ParseError {
                        path: "_fields_.eventtime".into(),
                        message: format!("unable to parse date [{date_str}]"),
                    });
                }
            }
        }
    }

    let _cond = {
        event.has_value("event.timezone")
            && event
                .get("_fields_.eventtime")
                .is_some_and(|v| v.is_string())
            && event
                .get_as_string("_fields_.eventtime")
                .is_some_and(|s| s.len() == 13)
    };
    if _cond {
        if let Some(date_str) = event.get_as_string("_fields_.eventtime") {
            match parse_date_out(
                &date_str,
                &["UNIX_MS"],
                event.get_str("event.timezone"),
                None,
            ) {
                Some(parsed) => event.set("_fields_.eventtime", parsed)?,
                None => {
                    return Err(TransformError::ParseError {
                        path: "_fields_.eventtime".into(),
                        message: format!("unable to parse date [{date_str}]"),
                    });
                }
            }
        }
    }

    let _cond = {
        event.has_value("event.timezone")
            && event
                .get("_fields_.eventtime")
                .is_some_and(|v| v.is_string())
            && event
                .get_as_string("_fields_.eventtime")
                .is_some_and(|s| s.len() == 10)
    };
    if _cond {
        if let Some(date_str) = event.get_as_string("_fields_.eventtime") {
            match parse_date_out(&date_str, &["UNIX"], event.get_str("event.timezone"), None) {
                Some(parsed) => event.set("_fields_.eventtime", parsed)?,
                None => {
                    return Err(TransformError::ParseError {
                        path: "_fields_.eventtime".into(),
                        message: format!("unable to parse date [{date_str}]"),
                    });
                }
            }
        }
    }

    // The pipeline's script, emitted as the runtime's equivalent
    scale_field(
        event,
        &ScaleField::new(
            "_fields_.duration",
            "_fields_.duration",
            Factor::Long(1000000000),
        ),
    );

    if event.has_value("_fields_.service") {
        map_strings(
            event,
            "_fields_.service",
            "_fields_.service",
            str::to_lowercase,
        )?;
    }

    // The pipeline's script, run by the runtime's equivalent
    painless_exec_plan_params(
        event,
        compiled_painless!(
            "98fdcf22d2056430d03e79753fba9a79caf4fb595120779ce3925469652e67e9",
            r#"{"params":{"LookupNormalise":[{"key":"_fields_.proto","fold":"None","target":"network.transport"},{"statements":[{"If":{"test":[[{"InstanceOf":{"path":"_fields_.proto","kind":"Text"}}]],"then":[{"If":{"test":[[{"Compare":{"path":"network","wanted":"Null","negated":false,"lowered":false}}]],"then":[],"alt":[]}}],"alt":[]}}],"whole":false}]},"known":[]}"#
        ),
        cached_params!(
            "{\"1\":\"icmp\",\"2\":\"igmp\",\"4\":\"ipv4\",\"6\":\"tcp\",\"8\":\"egp\",\"9\":\"igp\",\"12\":\"pup\",\"17\":\"udp\",\"27\":\"rdp\",\"28\":\"irtp\",\"33\":\"dccp\",\"35\":\"idpr\",\"41\":\"ipv6\",\"43\":\"ipv6-route\",\"44\":\"ipv6-frag\",\"46\":\"rsvp\",\"47\":\"gre\",\"50\":\"esp\",\"58\":\"ipv6-icmp\",\"59\":\"ipv6-nonxt\",\"60\":\"ipv6-opts\"}"
        ),
    )?;

    if event.has_value("_fields_.agent") {
        if let Some(ua_str) = event.get_string("_fields_.agent") {
            let ua_str = ua_str.to_string();
            // User agent parsing
            if let Ok(ua) = parse_user_agent(&ua_str) {
                event.remove("user_agent");
                event.set("user_agent.original", json!(ua_str))?;
                if let Some(name) = &ua.name {
                    event.set("user_agent.name", json!(name))?;
                }
                if let Some(version) = &ua.version {
                    event.set("user_agent.version", json!(version))?;
                }
                if let Some(os_name) = &ua.os_name {
                    event.set("user_agent.os.name", json!(os_name))?;
                    if let Some(os_version) = &ua.os_version {
                        event.set("user_agent.os.version", json!(os_version))?;
                        event.set(
                            "user_agent.os.full",
                            json!(format!("{} {}", os_name, os_version)),
                        )?;
                    }
                }
                if let Some(device) = &ua.device {
                    event.set("user_agent.device.name", json!(device))?;
                }
            }
        }
    }

    if event.has_value("_fields_.dstmac") {
        gsub_field(
            event,
            "_fields_.dstmac",
            "_fields_.dstmac",
            cached_regex!(":"),
            "-",
        )?;
    }

    if event.has_value("_fields_.dstmac") {
        map_strings(
            event,
            "_fields_.dstmac",
            "_fields_.dstmac",
            str::to_uppercase,
        )?;
    }

    if event.has_value("_fields_.srcmac") {
        gsub_field(
            event,
            "_fields_.srcmac",
            "_fields_.srcmac",
            cached_regex!(":"),
            "-",
        )?;
    }

    if event.has_value("_fields_.srcmac") {
        map_strings(
            event,
            "_fields_.srcmac",
            "_fields_.srcmac",
            str::to_uppercase,
        )?;
    }

    if event.has_value("_fields_.appcat") {
        gsub_field(
            event,
            "_fields_.appcat",
            "_fields_.appcat",
            cached_regex!("\\."),
            "-",
        )?;
    }

    if event.has_value("_fields_.action") {
        event.rename("_fields_.action", "event.action")?;
    }

    if event.has_value("_fields_.appcat") {
        event.rename("_fields_.appcat", "rule.category")?;
    }

    if event.has_value("_fields_.devid") {
        event.rename("_fields_.devid", "observer.serial_number")?;
    }

    if event.has_value("_fields_.devname") {
        event.rename("_fields_.devname", "observer.name")?;
    }

    if event.has_value("_fields_.direction") {
        event.rename("_fields_.direction", "network.direction")?;
    }

    if event.has_value("_fields_.dstcountry") {
        event.rename("_fields_.dstcountry", "destination.geo.country_name")?;
    }

    if event.has_value("_fields_.dstintf") {
        event.rename("_fields_.dstintf", "observer.egress.interface.name")?;
    }

    if event.has_value("_fields_.dstip") {
        event.rename("_fields_.dstip", "destination.ip")?;
    }

    if event.has_value("_fields_.dstport") {
        event.rename("_fields_.dstport", "destination.port")?;
    }

    if event.has_value("_fields_.duration") {
        event.rename("_fields_.duration", "event.duration")?;
    }

    if event.has_value("_fields_.eventtime") {
        event.rename("_fields_.eventtime", "event.start")?;
    }

    if event.has_value("_fields_.group") {
        event.rename("_fields_.group", "source.user.group.name")?;
    }

    if event.has_value("_fields_.hostname") {
        event.rename("_fields_.hostname", "url.domain")?;
    }

    if event.has_value("_fields_.httpmethod") {
        event.rename("_fields_.httpmethod", "http.request.method")?;
    }

    if event.has_value("_fields_.level") {
        event.rename("_fields_.level", "log.level")?;
    }

    if event.has_value("_fields_.logid") {
        event.rename("_fields_.logid", "event.code")?;
    }

    if event.has_value("_fields_.msg") {
        event.rename("_fields_.msg", "message")?;
    }

    if event.has_value("_fields_.policyid") {
        event.rename("_fields_.policyid", "rule.id")?;
    }

    if event.has_value("_fields_.policytype") {
        event.rename("_fields_.policytype", "rule.ruleset")?;
    }

    if event.has_value("_fields_.poluuid") {
        event.rename("_fields_.poluuid", "rule.uuid")?;
    }

    if event.has_value("_fields_.proto") {
        event.rename("_fields_.proto", "network.iana_number")?;
    }

    if event.has_value("_fields_.rcvdbyte") {
        event.rename("_fields_.rcvdbyte", "destination.bytes")?;
    }

    if event.has_value("_fields_.rcvdpkt") {
        event.rename("_fields_.rcvdpkt", "destination.packets")?;
    }

    if event.has_value("_fields_.sentbyte") {
        event.rename("_fields_.sentbyte", "source.bytes")?;
    }

    if event.has_value("_fields_.service") {
        event.rename("_fields_.service", "network.protocol")?;
    }

    if event.has_value("_fields_.srccountry") {
        event.rename("_fields_.srccountry", "source.geo.country_name")?;
    }

    if event.has_value("_fields_.srcintf") {
        event.rename("_fields_.srcintf", "observer.ingress.interface.name")?;
    }

    if event.has_value("_fields_.srcip") {
        event.rename("_fields_.srcip", "source.ip")?;
    }

    if event.has_value("_fields_.srcmac") {
        event.rename("_fields_.srcmac", "source.mac")?;
    }

    if event.has_value("_fields_.srcname") {
        event.rename("_fields_.srcname", "host.name")?;
    }

    if event.has_value("_fields_.srcport") {
        event.rename("_fields_.srcport", "source.port")?;
    }

    let _cond = { event.get_str("_fields_.type") == Some("event") };
    if _cond {
        // Begin nested pipeline: "event"
        if event.has_value("_fields_.advpnsc") {
            if let Some(val) = event.get("_fields_.advpnsc") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.advpnsc".into(),
                        message,
                    })?;
                event.set("_fields_.advpnsc", converted)?;
            }
        }
        if event.has_value("_fields_.assigned") {
            if let Some(val) = event.get("_fields_.assigned") {
                let converted =
                    convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                        path: "_fields_.assigned".into(),
                        message,
                    })?;
                event.set("_fields_.assigned", converted)?;
            }
        }
        if event.has_value("_fields_.assignip") {
            if let Some(val) = event.get("_fields_.assignip") {
                let converted =
                    convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                        path: "_fields_.assignip".into(),
                        message,
                    })?;
                event.set("_fields_.assignip", converted)?;
            }
        }
        if event.has_value("_fields_.audittime") {
            if let Some(val) = event.get("_fields_.audittime") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.audittime".into(),
                        message,
                    })?;
                event.set("_fields_.audittime", converted)?;
            }
        }
        if event.has_value("_fields_.category") {
            if let Some(val) = event.get("_fields_.category") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.category".into(),
                        message,
                    })?;
                event.set("_fields_.category", converted)?;
            }
        }
        if event.has_value("_fields_.core") {
            if let Some(val) = event.get("_fields_.core") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.core".into(),
                        message,
                    })?;
                event.set("_fields_.core", converted)?;
            }
        }
        if event.has_value("_fields_.cpu") {
            if let Some(val) = event.get("_fields_.cpu") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.cpu".into(),
                        message,
                    })?;
                event.set("_fields_.cpu", converted)?;
            }
        }
        if event.has_value("_fields_.criticalcount") {
            if let Some(val) = event.get("_fields_.criticalcount") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.criticalcount".into(),
                        message,
                    })?;
                event.set("_fields_.criticalcount", converted)?;
            }
        }
        if event.has_value("_fields_.ddnsserver") {
            if let Some(val) = event.get("_fields_.ddnsserver") {
                let converted =
                    convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                        path: "_fields_.ddnsserver".into(),
                        message,
                    })?;
                event.set("_fields_.ddnsserver", converted)?;
            }
        }
        if event.has_value("_fields_.disk") {
            if let Some(val) = event.get("_fields_.disk") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.disk".into(),
                        message,
                    })?;
                event.set("_fields_.disk", converted)?;
            }
        }
        if event.has_value("_fields_.disklograte") {
            if let Some(val) = event.get("_fields_.disklograte") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.disklograte".into(),
                        message,
                    })?;
                event.set("_fields_.disklograte", converted)?;
            }
        }
        if event.has_value("_fields_.domainctrlauthstate") {
            if let Some(val) = event.get("_fields_.domainctrlauthstate") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.domainctrlauthstate".into(),
                        message,
                    })?;
                event.set("_fields_.domainctrlauthstate", converted)?;
            }
        }
        if event.has_value("_fields_.domainctrlauthtype") {
            if let Some(val) = event.get("_fields_.domainctrlauthtype") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.domainctrlauthtype".into(),
                        message,
                    })?;
                event.set("_fields_.domainctrlauthtype", converted)?;
            }
        }
        if event.has_value("_fields_.domainctrlip") {
            if let Some(val) = event.get("_fields_.domainctrlip") {
                let converted =
                    convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                        path: "_fields_.domainctrlip".into(),
                        message,
                    })?;
                event.set("_fields_.domainctrlip", converted)?;
            }
        }
        if event.has_value("_fields_.domainctrlprotocoltype") {
            if let Some(val) = event.get("_fields_.domainctrlprotocoltype") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.domainctrlprotocoltype".into(),
                        message,
                    })?;
                event.set("_fields_.domainctrlprotocoltype", converted)?;
            }
        }
        if event.has_value("_fields_.fams_pause") {
            if let Some(val) = event.get("_fields_.fams_pause") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.fams_pause".into(),
                        message,
                    })?;
                event.set("_fields_.fams_pause", converted)?;
            }
        }
        if event.has_value("_fields_.fazlograte") {
            if let Some(val) = event.get("_fields_.fazlograte") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.fazlograte".into(),
                        message,
                    })?;
                event.set("_fields_.fazlograte", converted)?;
            }
        }
        if event.has_value("_fields_.freediskstorage") {
            if let Some(val) = event.get("_fields_.freediskstorage") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.freediskstorage".into(),
                        message,
                    })?;
                event.set("_fields_.freediskstorage", converted)?;
            }
        }
        if event.has_value("_fields_.from_vcluster") {
            if let Some(val) = event.get("_fields_.from_vcluster") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.from_vcluster".into(),
                        message,
                    })?;
                event.set("_fields_.from_vcluster", converted)?;
            }
        }
        if event.has_value("_fields_.gateway") {
            if let Some(val) = event.get("_fields_.gateway") {
                let converted =
                    convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                        path: "_fields_.gateway".into(),
                        message,
                    })?;
                event.set("_fields_.gateway", converted)?;
            }
        }
        if event.has_value("_fields_.ha-prio") {
            if let Some(val) = event.get("_fields_.ha-prio") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.ha-prio".into(),
                        message,
                    })?;
                event.set("_fields_.ha-prio", converted)?;
            }
        }
        if event.has_value("_fields_.ha_group") {
            if let Some(val) = event.get("_fields_.ha_group") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.ha_group".into(),
                        message,
                    })?;
                event.set("_fields_.ha_group", converted)?;
            }
        }
        if event.has_value("_fields_.highcount") {
            if let Some(val) = event.get("_fields_.highcount") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.highcount".into(),
                        message,
                    })?;
                event.set("_fields_.highcount", converted)?;
            }
        }
        if event.has_value("_fields_.httpcode") {
            if let Some(val) = event.get("_fields_.httpcode") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.httpcode".into(),
                        message,
                    })?;
                event.set("_fields_.httpcode", converted)?;
            }
        }
        if event.has_value("_fields_.ip") {
            if let Some(val) = event.get("_fields_.ip") {
                let converted =
                    convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                        path: "_fields_.ip".into(),
                        message,
                    })?;
                event.set("_fields_.ip", converted)?;
            }
        }
        if event.has_value("_fields_.lease") {
            if let Some(val) = event.get("_fields_.lease") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.lease".into(),
                        message,
                    })?;
                event.set("_fields_.lease", converted)?;
            }
        }
        if event.has_value("_fields_.limit") {
            if let Some(val) = event.get("_fields_.limit") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.limit".into(),
                        message,
                    })?;
                event.set("_fields_.limit", converted)?;
            }
        }
        if event.has_value("_fields_.local") {
            if let Some(val) = event.get("_fields_.local") {
                let converted =
                    convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                        path: "_fields_.local".into(),
                        message,
                    })?;
                event.set("_fields_.local", converted)?;
            }
        }
        if event.has_value("_fields_.localdevcount") {
            if let Some(val) = event.get("_fields_.localdevcount") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.localdevcount".into(),
                        message,
                    })?;
                event.set("_fields_.localdevcount", converted)?;
            }
        }
        if event.has_value("_fields_.locip") {
            if let Some(val) = event.get("_fields_.locip") {
                let converted =
                    convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                        path: "_fields_.locip".into(),
                        message,
                    })?;
                event.set("_fields_.locip", converted)?;
            }
        }
        if event.has_value("_fields_.locport") {
            if let Some(val) = event.get("_fields_.locport") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.locport".into(),
                        message,
                    })?;
                event.set("_fields_.locport", converted)?;
            }
        }
        if event.has_value("_fields_.lowcount") {
            if let Some(val) = event.get("_fields_.lowcount") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.lowcount".into(),
                        message,
                    })?;
                event.set("_fields_.lowcount", converted)?;
            }
        }
        if event.has_value("_fields_.mediumcount") {
            if let Some(val) = event.get("_fields_.mediumcount") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.mediumcount".into(),
                        message,
                    })?;
                event.set("_fields_.mediumcount", converted)?;
            }
        }
        if event.has_value("_fields_.mem") {
            if let Some(val) = event.get("_fields_.mem") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.mem".into(),
                        message,
                    })?;
                event.set("_fields_.mem", converted)?;
            }
        }
        if event.has_value("_fields_.mtu") {
            if let Some(val) = event.get("_fields_.mtu") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.mtu".into(),
                        message,
                    })?;
                event.set("_fields_.mtu", converted)?;
            }
        }
        if event.has_value("_fields_.newchannel") {
            if let Some(val) = event.get("_fields_.newchannel") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.newchannel".into(),
                        message,
                    })?;
                event.set("_fields_.newchannel", converted)?;
            }
        }
        if event.has_value("_fields_.newslot") {
            if let Some(val) = event.get("_fields_.newslot") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.newslot".into(),
                        message,
                    })?;
                event.set("_fields_.newslot", converted)?;
            }
        }
        if event.has_value("_fields_.nextstat") {
            if let Some(val) = event.get("_fields_.nextstat") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.nextstat".into(),
                        message,
                    })?;
                event.set("_fields_.nextstat", converted)?;
            }
        }
        if event.has_value("_fields_.oldchannel") {
            if let Some(val) = event.get("_fields_.oldchannel") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.oldchannel".into(),
                        message,
                    })?;
                event.set("_fields_.oldchannel", converted)?;
            }
        }
        if event.has_value("_fields_.oldslot") {
            if let Some(val) = event.get("_fields_.oldslot") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.oldslot".into(),
                        message,
                    })?;
                event.set("_fields_.oldslot", converted)?;
            }
        }
        if event.has_value("_fields_.passedcount") {
            if let Some(val) = event.get("_fields_.passedcount") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.passedcount".into(),
                        message,
                    })?;
                event.set("_fields_.passedcount", converted)?;
            }
        }
        if event.has_value("_fields_.pid") {
            if let Some(val) = event.get("_fields_.pid") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.pid".into(),
                        message,
                    })?;
                event.set("_fields_.pid", converted)?;
            }
        }
        if event.has_value("_fields_.port") {
            if let Some(val) = event.get("_fields_.port") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.port".into(),
                        message,
                    })?;
                event.set("_fields_.port", converted)?;
            }
        }
        if event.has_value("_fields_.processtime") {
            if let Some(val) = event.get("_fields_.processtime") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.processtime".into(),
                        message,
                    })?;
                event.set("_fields_.processtime", converted)?;
            }
        }
        if event.has_value("_fields_.remip") {
            if let Some(val) = event.get("_fields_.remip") {
                let converted =
                    convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                        path: "_fields_.remip".into(),
                        message,
                    })?;
                event.set("_fields_.remip", converted)?;
            }
        }
        if event.has_value("_fields_.remote") {
            if let Some(val) = event.get("_fields_.remote") {
                let converted =
                    convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                        path: "_fields_.remote".into(),
                        message,
                    })?;
                event.set("_fields_.remote", converted)?;
            }
        }
        if event.has_value("_fields_.remport") {
            if let Some(val) = event.get("_fields_.remport") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.remport".into(),
                        message,
                    })?;
                event.set("_fields_.remport", converted)?;
            }
        }
        if event.has_value("_fields_.scantime") {
            if let Some(val) = event.get("_fields_.scantime") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.scantime".into(),
                        message,
                    })?;
                event.set("_fields_.scantime", converted)?;
            }
        }
        if event.has_value("_fields_.serial") {
            if let Some(val) = event.get("_fields_.serial") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.serial".into(),
                        message,
                    })?;
                event.set("_fields_.serial", converted)?;
            }
        }
        if event.has_value("_fields_.setuprate") {
            if let Some(val) = event.get("_fields_.setuprate") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.setuprate".into(),
                        message,
                    })?;
                event.set("_fields_.setuprate", converted)?;
            }
        }
        if event.has_value("_fields_.slot") {
            if let Some(val) = event.get("_fields_.slot") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.slot".into(),
                        message,
                    })?;
                event.set("_fields_.slot", converted)?;
            }
        }
        if event.has_value("_fields_.stage") {
            if let Some(val) = event.get("_fields_.stage") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.stage".into(),
                        message,
                    })?;
                event.set("_fields_.stage", converted)?;
            }
        }
        if event.has_value("_fields_.sysuptime") {
            if let Some(val) = event.get("_fields_.sysuptime") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.sysuptime".into(),
                        message,
                    })?;
                event.set("_fields_.sysuptime", converted)?;
            }
        }
        if event.has_value("_fields_.to_vcluster") {
            if let Some(val) = event.get("_fields_.to_vcluster") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.to_vcluster".into(),
                        message,
                    })?;
                event.set("_fields_.to_vcluster", converted)?;
            }
        }
        if event.has_value("_fields_.total") {
            if let Some(val) = event.get("_fields_.total") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.total".into(),
                        message,
                    })?;
                event.set("_fields_.total", converted)?;
            }
        }
        if event.has_value("_fields_.totalsession") {
            if let Some(val) = event.get("_fields_.totalsession") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.totalsession".into(),
                        message,
                    })?;
                event.set("_fields_.totalsession", converted)?;
            }
        }
        if event.has_value("_fields_.tunnelip") {
            if let Some(val) = event.get("_fields_.tunnelip") {
                let converted =
                    convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                        path: "_fields_.tunnelip".into(),
                        message,
                    })?;
                event.set("_fields_.tunnelip", converted)?;
            }
        }
        if event.has_value("_fields_.unit") {
            if let Some(val) = event.get("_fields_.unit") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.unit".into(),
                        message,
                    })?;
                event.set("_fields_.unit", converted)?;
            }
        }
        if event.has_value("_fields_.used") {
            if let Some(val) = event.get("_fields_.used") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.used".into(),
                        message,
                    })?;
                event.set("_fields_.used", converted)?;
            }
        }
        if event.has_value("_fields_.used_for_type") {
            if let Some(val) = event.get("_fields_.used_for_type") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.used_for_type".into(),
                        message,
                    })?;
                event.set("_fields_.used_for_type", converted)?;
            }
        }
        if event.has_value("_fields_.vcluster") {
            if let Some(val) = event.get("_fields_.vcluster") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.vcluster".into(),
                        message,
                    })?;
                event.set("_fields_.vcluster", converted)?;
            }
        }
        if event.has_value("_fields_.vcluster_member") {
            if let Some(val) = event.get("_fields_.vcluster_member") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.vcluster_member".into(),
                        message,
                    })?;
                event.set("_fields_.vcluster_member", converted)?;
            }
        }
        if event.has_value("_fields_.wscode") {
            if let Some(val) = event.get("_fields_.wscode") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.wscode".into(),
                        message,
                    })?;
                event.set("_fields_.wscode", converted)?;
            }
        }
        if event.has_value("_fields_.dst_int") {
            event.rename("_fields_.dst_int", "observer.egress.interface.name")?;
        }
        if event.has_value("_fields_.logdesc") {
            event.rename("_fields_.logdesc", "rule.description")?;
        }
        if event.has_value("_fields_.reason") {
            event.rename("_fields_.reason", "event.reason")?;
        }
        if event.has_value("_fields_.src_int") {
            event.rename("_fields_.src_int", "observer.ingress.interface.name")?;
        }
        // End nested pipeline: "event"
    }

    *ran_to_end = true;
    Ok(TransformResult::Continue)
}

fn steps_2(event: &mut dfe_runtime::Event, ran_to_end: &mut bool) -> Result<TransformResult> {
    let _cond = { event.get_str("_fields_.type") == Some("traffic") };
    if _cond {
        // Begin nested pipeline: "traffic"
        if event.has_value("_fields_.clientip") {
            if let Some(val) = event.get("_fields_.clientip") {
                let converted =
                    convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                        path: "_fields_.clientip".into(),
                        message,
                    })?;
                event.set("_fields_.clientip", converted)?;
            }
        }
        if event.has_value("_fields_.countapp") {
            if let Some(val) = event.get("_fields_.countapp") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.countapp".into(),
                        message,
                    })?;
                event.set("_fields_.countapp", converted)?;
            }
        }
        if event.has_value("_fields_.countav") {
            if let Some(val) = event.get("_fields_.countav") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.countav".into(),
                        message,
                    })?;
                event.set("_fields_.countav", converted)?;
            }
        }
        if event.has_value("_fields_.countcasb") {
            if let Some(val) = event.get("_fields_.countcasb") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.countcasb".into(),
                        message,
                    })?;
                event.set("_fields_.countcasb", converted)?;
            }
        }
        if event.has_value("_fields_.countcifs") {
            if let Some(val) = event.get("_fields_.countcifs") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.countcifs".into(),
                        message,
                    })?;
                event.set("_fields_.countcifs", converted)?;
            }
        }
        if event.has_value("_fields_.countdlp") {
            if let Some(val) = event.get("_fields_.countdlp") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.countdlp".into(),
                        message,
                    })?;
                event.set("_fields_.countdlp", converted)?;
            }
        }
        if event.has_value("_fields_.countdns") {
            if let Some(val) = event.get("_fields_.countdns") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.countdns".into(),
                        message,
                    })?;
                event.set("_fields_.countdns", converted)?;
            }
        }
        if event.has_value("_fields_.countemail") {
            if let Some(val) = event.get("_fields_.countemail") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.countemail".into(),
                        message,
                    })?;
                event.set("_fields_.countemail", converted)?;
            }
        }
        if event.has_value("_fields_.countff") {
            if let Some(val) = event.get("_fields_.countff") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.countff".into(),
                        message,
                    })?;
                event.set("_fields_.countff", converted)?;
            }
        }
        if event.has_value("_fields_.counticap") {
            if let Some(val) = event.get("_fields_.counticap") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.counticap".into(),
                        message,
                    })?;
                event.set("_fields_.counticap", converted)?;
            }
        }
        if event.has_value("_fields_.countips") {
            if let Some(val) = event.get("_fields_.countips") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.countips".into(),
                        message,
                    })?;
                event.set("_fields_.countips", converted)?;
            }
        }
        if event.has_value("_fields_.countsctpf") {
            if let Some(val) = event.get("_fields_.countsctpf") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.countsctpf".into(),
                        message,
                    })?;
                event.set("_fields_.countsctpf", converted)?;
            }
        }
        if event.has_value("_fields_.countssh") {
            if let Some(val) = event.get("_fields_.countssh") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.countssh".into(),
                        message,
                    })?;
                event.set("_fields_.countssh", converted)?;
            }
        }
        if event.has_value("_fields_.countssl") {
            if let Some(val) = event.get("_fields_.countssl") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.countssl".into(),
                        message,
                    })?;
                event.set("_fields_.countssl", converted)?;
            }
        }
        if event.has_value("_fields_.countwaf") {
            if let Some(val) = event.get("_fields_.countwaf") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.countwaf".into(),
                        message,
                    })?;
                event.set("_fields_.countwaf", converted)?;
            }
        }
        if event.has_value("_fields_.countweb") {
            if let Some(val) = event.get("_fields_.countweb") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.countweb".into(),
                        message,
                    })?;
                event.set("_fields_.countweb", converted)?;
            }
        }
        if event.has_value("_fields_.dstreputation") {
            if let Some(val) = event.get("_fields_.dstreputation") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.dstreputation".into(),
                        message,
                    })?;
                event.set("_fields_.dstreputation", converted)?;
            }
        }
        if event.has_value("_fields_.dstserver") {
            if let Some(val) = event.get("_fields_.dstserver") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.dstserver".into(),
                        message,
                    })?;
                event.set("_fields_.dstserver", converted)?;
            }
        }
        if event.has_value("_fields_.lanin") {
            if let Some(val) = event.get("_fields_.lanin") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.lanin".into(),
                        message,
                    })?;
                event.set("_fields_.lanin", converted)?;
            }
        }
        if event.has_value("_fields_.lanout") {
            if let Some(val) = event.get("_fields_.lanout") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.lanout".into(),
                        message,
                    })?;
                event.set("_fields_.lanout", converted)?;
            }
        }
        if event.has_value("_fields_.prefetch") {
            if let Some(val) = event.get("_fields_.prefetch") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.prefetch".into(),
                        message,
                    })?;
                event.set("_fields_.prefetch", converted)?;
            }
        }
        if event.has_value("_fields_.rcvddelta") {
            if let Some(val) = event.get("_fields_.rcvddelta") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.rcvddelta".into(),
                        message,
                    })?;
                event.set("_fields_.rcvddelta", converted)?;
            }
        }
        if event.has_value("_fields_.reqlength") {
            if let Some(val) = event.get("_fields_.reqlength") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.reqlength".into(),
                        message,
                    })?;
                event.set("_fields_.reqlength", converted)?;
            }
        }
        if event.has_value("_fields_.reqtime") {
            if let Some(val) = event.get("_fields_.reqtime") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.reqtime".into(),
                        message,
                    })?;
                event.set("_fields_.reqtime", converted)?;
            }
        }
        if event.has_value("_fields_.respfinishtime") {
            if let Some(val) = event.get("_fields_.respfinishtime") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.respfinishtime".into(),
                        message,
                    })?;
                event.set("_fields_.respfinishtime", converted)?;
            }
        }
        if event.has_value("_fields_.resplength") {
            if let Some(val) = event.get("_fields_.resplength") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.resplength".into(),
                        message,
                    })?;
                event.set("_fields_.resplength", converted)?;
            }
        }
        if event.has_value("_fields_.resptime") {
            if let Some(val) = event.get("_fields_.resptime") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.resptime".into(),
                        message,
                    })?;
                event.set("_fields_.resptime", converted)?;
            }
        }
        if event.has_value("_fields_.sentdelta") {
            if let Some(val) = event.get("_fields_.sentdelta") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.sentdelta".into(),
                        message,
                    })?;
                event.set("_fields_.sentdelta", converted)?;
            }
        }
        if event.has_value("_fields_.sentpkt") {
            if let Some(val) = event.get("_fields_.sentpkt") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.sentpkt".into(),
                        message,
                    })?;
                event.set("_fields_.sentpkt", converted)?;
            }
        }
        if event.has_value("_fields_.srcreputation") {
            if let Some(val) = event.get("_fields_.srcreputation") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.srcreputation".into(),
                        message,
                    })?;
                event.set("_fields_.srcreputation", converted)?;
            }
        }
        if event.has_value("_fields_.srcserver") {
            if let Some(val) = event.get("_fields_.srcserver") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.srcserver".into(),
                        message,
                    })?;
                event.set("_fields_.srcserver", converted)?;
            }
        }
        if event.has_value("_fields_.statuscode") {
            if let Some(val) = event.get("_fields_.statuscode") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.statuscode".into(),
                        message,
                    })?;
                event.set("_fields_.statuscode", converted)?;
            }
        }
        if event.has_value("_fields_.tranip") {
            if let Some(val) = event.get("_fields_.tranip") {
                let converted =
                    convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                        path: "_fields_.tranip".into(),
                        message,
                    })?;
                event.set("_fields_.tranip", converted)?;
            }
        }
        if event.has_value("_fields_.tranport") {
            if let Some(val) = event.get("_fields_.tranport") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.tranport".into(),
                        message,
                    })?;
                event.set("_fields_.tranport", converted)?;
            }
        }
        if event.has_value("_fields_.transip") {
            if let Some(val) = event.get("_fields_.transip") {
                let converted =
                    convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                        path: "_fields_.transip".into(),
                        message,
                    })?;
                event.set("_fields_.transip", converted)?;
            }
        }
        if event.has_value("_fields_.transport") {
            if let Some(val) = event.get("_fields_.transport") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.transport".into(),
                        message,
                    })?;
                event.set("_fields_.transport", converted)?;
            }
        }
        if event.has_value("_fields_.dstmac") {
            gsub_field(
                event,
                "_fields_.dstmac",
                "_fields_.dstmac",
                cached_regex!(":"),
                "-",
            )?;
        }
        if event.has_value("_fields_.dstmac") {
            map_strings(
                event,
                "_fields_.dstmac",
                "_fields_.dstmac",
                str::to_uppercase,
            )?;
        }
        if event.has_value("_fields_.srcmac") {
            gsub_field(
                event,
                "_fields_.srcmac",
                "_fields_.srcmac",
                cached_regex!(":"),
                "-",
            )?;
        }
        if event.has_value("_fields_.srcmac") {
            map_strings(
                event,
                "_fields_.srcmac",
                "_fields_.srcmac",
                str::to_uppercase,
            )?;
        }
        if event.has_value("_fields_.dstmac") {
            event.rename("_fields_.dstmac", "destination.mac")?;
        }
        if event.has_value("_fields_.dstname") {
            event.rename("_fields_.dstname", "destination.address")?;
        }
        if event.has_value("_fields_.policyname") {
            event.rename("_fields_.policyname", "rule.name")?;
        }
        if event.has_value("_fields_.reqlength") {
            event.rename("_fields_.reqlength", "http.request.bytes")?;
        }
        if event.has_value("_fields_.resplength") {
            event.rename("_fields_.resplength", "http.response.bytes")?;
        }
        if event.has_value("_fields_.scheme") {
            event.rename("_fields_.scheme", "url.scheme")?;
        }
        if event.has_value("_fields_.sentpkt") {
            event.rename("_fields_.sentpkt", "source.packets")?;
        }
        if event.has_value("_fields_.srcthreatfeed") {
            event.rename("_fields_.srcthreatfeed", "threat.feed.name")?;
        }
        if event.has_value("_fields_.statuscode") {
            event.rename("_fields_.statuscode", "http.response.status_code")?;
        }
        if event.has_value("_fields_.tranip") {
            event.rename("_fields_.tranip", "destination.nat.ip")?;
        }
        if event.has_value("_fields_.tranport") {
            event.rename("_fields_.tranport", "destination.nat.port")?;
        }
        if event.has_value("_fields_.transip") {
            event.rename("_fields_.transip", "source.nat.ip")?;
        }
        if event.has_value("_fields_.transport") {
            event.rename("_fields_.transport", "source.nat.port")?;
        }
        // End nested pipeline: "traffic"
    }

    let _cond = { event.get_str("_fields_.type") == Some("utm") };
    if _cond {
        // Begin nested pipeline: "utm"
        if event.has_value("_fields_.botnetip") {
            if let Some(val) = event.get("_fields_.botnetip") {
                let converted =
                    convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                        path: "_fields_.botnetip".into(),
                        message,
                    })?;
                event.set("_fields_.botnetip", converted)?;
            }
        }
        if event.has_value("_fields_.c-bytes") {
            if let Some(val) = event.get("_fields_.c-bytes") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.c-bytes".into(),
                        message,
                    })?;
                event.set("_fields_.c-bytes", converted)?;
            }
        }
        if event.has_value("_fields_.c-ggsn") {
            if let Some(val) = event.get("_fields_.c-ggsn") {
                let converted =
                    convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                        path: "_fields_.c-ggsn".into(),
                        message,
                    })?;
                event.set("_fields_.c-ggsn", converted)?;
            }
        }
        if event.has_value("_fields_.c-gsn") {
            if let Some(val) = event.get("_fields_.c-gsn") {
                let converted =
                    convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                        path: "_fields_.c-gsn".into(),
                        message,
                    })?;
                event.set("_fields_.c-gsn", converted)?;
            }
        }
        if event.has_value("_fields_.c-pkts") {
            if let Some(val) = event.get("_fields_.c-pkts") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.c-pkts".into(),
                        message,
                    })?;
                event.set("_fields_.c-pkts", converted)?;
            }
        }
        if event.has_value("_fields_.c-sgsn") {
            if let Some(val) = event.get("_fields_.c-sgsn") {
                let converted =
                    convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                        path: "_fields_.c-sgsn".into(),
                        message,
                    })?;
                event.set("_fields_.c-sgsn", converted)?;
            }
        }
        if event.has_value("_fields_.cfseidaddr") {
            if let Some(val) = event.get("_fields_.cfseidaddr") {
                let converted =
                    convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                        path: "_fields_.cfseidaddr".into(),
                        message,
                    })?;
                event.set("_fields_.cfseidaddr", converted)?;
            }
        }
        if event.has_value("_fields_.cggsn6") {
            if let Some(val) = event.get("_fields_.cggsn6") {
                let converted =
                    convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                        path: "_fields_.cggsn6".into(),
                        message,
                    })?;
                event.set("_fields_.cggsn6", converted)?;
            }
        }
        if event.has_value("_fields_.cgsn6") {
            if let Some(val) = event.get("_fields_.cgsn6") {
                let converted =
                    convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                        path: "_fields_.cgsn6".into(),
                        message,
                    })?;
                event.set("_fields_.cgsn6", converted)?;
            }
        }
        if event.has_value("_fields_.clashtunnelidx") {
            if let Some(val) = event.get("_fields_.clashtunnelidx") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.clashtunnelidx".into(),
                        message,
                    })?;
                event.set("_fields_.clashtunnelidx", converted)?;
            }
        }
        if event.has_value("_fields_.cpaddr") {
            if let Some(val) = event.get("_fields_.cpaddr") {
                let converted =
                    convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                        path: "_fields_.cpaddr".into(),
                        message,
                    })?;
                event.set("_fields_.cpaddr", converted)?;
            }
        }
        if event.has_value("_fields_.cpaddr6") {
            if let Some(val) = event.get("_fields_.cpaddr6") {
                let converted =
                    convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                        path: "_fields_.cpaddr6".into(),
                        message,
                    })?;
                event.set("_fields_.cpaddr6", converted)?;
            }
        }
        if event.has_value("_fields_.cpdladdr") {
            if let Some(val) = event.get("_fields_.cpdladdr") {
                let converted =
                    convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                        path: "_fields_.cpdladdr".into(),
                        message,
                    })?;
                event.set("_fields_.cpdladdr", converted)?;
            }
        }
        if event.has_value("_fields_.cpdladdr6") {
            if let Some(val) = event.get("_fields_.cpdladdr6") {
                let converted =
                    convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                        path: "_fields_.cpdladdr6".into(),
                        message,
                    })?;
                event.set("_fields_.cpdladdr6", converted)?;
            }
        }
        if event.has_value("_fields_.cpdlisraddr") {
            if let Some(val) = event.get("_fields_.cpdlisraddr") {
                let converted =
                    convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                        path: "_fields_.cpdlisraddr".into(),
                        message,
                    })?;
                event.set("_fields_.cpdlisraddr", converted)?;
            }
        }
        if event.has_value("_fields_.cpdlisraddr6") {
            if let Some(val) = event.get("_fields_.cpdlisraddr6") {
                let converted =
                    convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                        path: "_fields_.cpdlisraddr6".into(),
                        message,
                    })?;
                event.set("_fields_.cpdlisraddr6", converted)?;
            }
        }
        if event.has_value("_fields_.cpuladdr") {
            if let Some(val) = event.get("_fields_.cpuladdr") {
                let converted =
                    convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                        path: "_fields_.cpuladdr".into(),
                        message,
                    })?;
                event.set("_fields_.cpuladdr", converted)?;
            }
        }
        if event.has_value("_fields_.cpuladdr6") {
            if let Some(val) = event.get("_fields_.cpuladdr6") {
                let converted =
                    convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                        path: "_fields_.cpuladdr6".into(),
                        message,
                    })?;
                event.set("_fields_.cpuladdr6", converted)?;
            }
        }
        if event.has_value("_fields_.csgsn6") {
            if let Some(val) = event.get("_fields_.csgsn6") {
                let converted =
                    convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                        path: "_fields_.csgsn6".into(),
                        message,
                    })?;
                event.set("_fields_.csgsn6", converted)?;
            }
        }
        if event.has_value("_fields_.dlpfilteridx") {
            if let Some(val) = event.get("_fields_.dlpfilteridx") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.dlpfilteridx".into(),
                        message,
                    })?;
                event.set("_fields_.dlpfilteridx", converted)?;
            }
        }
        if event.has_value("_fields_.domainfilteridx") {
            if let Some(val) = event.get("_fields_.domainfilteridx") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.domainfilteridx".into(),
                        message,
                    })?;
                event.set("_fields_.domainfilteridx", converted)?;
            }
        }
        if event.has_value("_fields_.end-usr-address") {
            if let Some(val) = event.get("_fields_.end-usr-address") {
                let converted =
                    convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                        path: "_fields_.end-usr-address".into(),
                        message,
                    })?;
                event.set("_fields_.end-usr-address", converted)?;
            }
        }
        if event.has_value("_fields_.endusraddress6") {
            if let Some(val) = event.get("_fields_.endusraddress6") {
                let converted =
                    convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                        path: "_fields_.endusraddress6".into(),
                        message,
                    })?;
                event.set("_fields_.endusraddress6", converted)?;
            }
        }
        if event.has_value("_fields_.epoch") {
            if let Some(val) = event.get("_fields_.epoch") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.epoch".into(),
                        message,
                    })?;
                event.set("_fields_.epoch", converted)?;
            }
        }
        if event.has_value("_fields_.filteridx") {
            if let Some(val) = event.get("_fields_.filteridx") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.filteridx".into(),
                        message,
                    })?;
                event.set("_fields_.filteridx", converted)?;
            }
        }
        if event.has_value("_fields_.from4") {
            if let Some(val) = event.get("_fields_.from4") {
                let converted =
                    convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                        path: "_fields_.from4".into(),
                        message,
                    })?;
                event.set("_fields_.from4", converted)?;
            }
        }
        if event.has_value("_fields_.from6") {
            if let Some(val) = event.get("_fields_.from6") {
                let converted =
                    convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                        path: "_fields_.from6".into(),
                        message,
                    })?;
                event.set("_fields_.from6", converted)?;
            }
        }
        if event.has_value("_fields_.ietype") {
            if let Some(val) = event.get("_fields_.ietype") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.ietype".into(),
                        message,
                    })?;
                event.set("_fields_.ietype", converted)?;
            }
        }
        if event.has_value("_fields_.incidentserialno") {
            if let Some(val) = event.get("_fields_.incidentserialno") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.incidentserialno".into(),
                        message,
                    })?;
                event.set("_fields_.incidentserialno", converted)?;
            }
        }
        if event.has_value("_fields_.infectedfilelevel") {
            if let Some(val) = event.get("_fields_.infectedfilelevel") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.infectedfilelevel".into(),
                        message,
                    })?;
                event.set("_fields_.infectedfilelevel", converted)?;
            }
        }
        if event.has_value("_fields_.infectedfilesize") {
            if let Some(val) = event.get("_fields_.infectedfilesize") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.infectedfilesize".into(),
                        message,
                    })?;
                event.set("_fields_.infectedfilesize", converted)?;
            }
        }
        if event.has_value("_fields_.keysize") {
            if let Some(val) = event.get("_fields_.keysize") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.keysize".into(),
                        message,
                    })?;
                event.set("_fields_.keysize", converted)?;
            }
        }
        if event.has_value("_fields_.linked-nsapi") {
            if let Some(val) = event.get("_fields_.linked-nsapi") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.linked-nsapi".into(),
                        message,
                    })?;
                event.set("_fields_.linked-nsapi", converted)?;
            }
        }
        if event.has_value("_fields_.msg-type") {
            if let Some(val) = event.get("_fields_.msg-type") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.msg-type".into(),
                        message,
                    })?;
                event.set("_fields_.msg-type", converted)?;
            }
        }
        if event.has_value("_fields_.nsapi") {
            if let Some(val) = event.get("_fields_.nsapi") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.nsapi".into(),
                        message,
                    })?;
                event.set("_fields_.nsapi", converted)?;
            }
        }
        if event.has_value("_fields_.ocrlog") {
            if let Some(val) = event.get("_fields_.ocrlog") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.ocrlog".into(),
                        message,
                    })?;
                event.set("_fields_.ocrlog", converted)?;
            }
        }
        if event.has_value("_fields_.qtypeval") {
            if let Some(val) = event.get("_fields_.qtypeval") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.qtypeval".into(),
                        message,
                    })?;
                event.set("_fields_.qtypeval", converted)?;
            }
        }
        if event.has_value("_fields_.quotamax") {
            if let Some(val) = event.get("_fields_.quotamax") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.quotamax".into(),
                        message,
                    })?;
                event.set("_fields_.quotamax", converted)?;
            }
        }
        if event.has_value("_fields_.quotaused") {
            if let Some(val) = event.get("_fields_.quotaused") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.quotaused".into(),
                        message,
                    })?;
                event.set("_fields_.quotaused", converted)?;
            }
        }
        if event.has_value("_fields_.rcode") {
            if let Some(val) = event.get("_fields_.rcode") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.rcode".into(),
                        message,
                    })?;
                event.set("_fields_.rcode", converted)?;
            }
        }
        if event.has_value("_fields_.seqnum") {
            if let Some(val) = event.get("_fields_.seqnum") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.seqnum".into(),
                        message,
                    })?;
                event.set("_fields_.seqnum", converted)?;
            }
        }
        if event.has_value("_fields_.timeoutdelete") {
            if let Some(val) = event.get("_fields_.timeoutdelete") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.timeoutdelete".into(),
                        message,
                    })?;
                event.set("_fields_.timeoutdelete", converted)?;
            }
        }
        if event.has_value("_fields_.to4") {
            if let Some(val) = event.get("_fields_.to4") {
                let converted =
                    convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                        path: "_fields_.to4".into(),
                        message,
                    })?;
                event.set("_fields_.to4", converted)?;
            }
        }
        if event.has_value("_fields_.to6") {
            if let Some(val) = event.get("_fields_.to6") {
                let converted =
                    convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                        path: "_fields_.to6".into(),
                        message,
                    })?;
                event.set("_fields_.to6", converted)?;
            }
        }
        if event.has_value("_fields_.trueclntip") {
            if let Some(val) = event.get("_fields_.trueclntip") {
                let converted =
                    convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                        path: "_fields_.trueclntip".into(),
                        message,
                    })?;
                event.set("_fields_.trueclntip", converted)?;
            }
        }
        if event.has_value("_fields_.tunnel-idx") {
            if let Some(val) = event.get("_fields_.tunnel-idx") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.tunnel-idx".into(),
                        message,
                    })?;
                event.set("_fields_.tunnel-idx", converted)?;
            }
        }
        if event.has_value("_fields_.u-bytes") {
            if let Some(val) = event.get("_fields_.u-bytes") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.u-bytes".into(),
                        message,
                    })?;
                event.set("_fields_.u-bytes", converted)?;
            }
        }
        if event.has_value("_fields_.u-ggsn") {
            if let Some(val) = event.get("_fields_.u-ggsn") {
                let converted =
                    convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                        path: "_fields_.u-ggsn".into(),
                        message,
                    })?;
                event.set("_fields_.u-ggsn", converted)?;
            }
        }
        if event.has_value("_fields_.u-gsn") {
            if let Some(val) = event.get("_fields_.u-gsn") {
                let converted =
                    convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                        path: "_fields_.u-gsn".into(),
                        message,
                    })?;
                event.set("_fields_.u-gsn", converted)?;
            }
        }
        if event.has_value("_fields_.u-pkts") {
            if let Some(val) = event.get("_fields_.u-pkts") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.u-pkts".into(),
                        message,
                    })?;
                event.set("_fields_.u-pkts", converted)?;
            }
        }
        if event.has_value("_fields_.u-sgsn") {
            if let Some(val) = event.get("_fields_.u-sgsn") {
                let converted =
                    convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                        path: "_fields_.u-sgsn".into(),
                        message,
                    })?;
                event.set("_fields_.u-sgsn", converted)?;
            }
        }
        if event.has_value("_fields_.ufseidaddr") {
            if let Some(val) = event.get("_fields_.ufseidaddr") {
                let converted =
                    convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                        path: "_fields_.ufseidaddr".into(),
                        message,
                    })?;
                event.set("_fields_.ufseidaddr", converted)?;
            }
        }
        if event.has_value("_fields_.uggsn6") {
            if let Some(val) = event.get("_fields_.uggsn6") {
                let converted =
                    convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                        path: "_fields_.uggsn6".into(),
                        message,
                    })?;
                event.set("_fields_.uggsn6", converted)?;
            }
        }
        if event.has_value("_fields_.ugsn6") {
            if let Some(val) = event.get("_fields_.ugsn6") {
                let converted =
                    convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                        path: "_fields_.ugsn6".into(),
                        message,
                    })?;
                event.set("_fields_.ugsn6", converted)?;
            }
        }
        if event.has_value("_fields_.ulimcc") {
            if let Some(val) = event.get("_fields_.ulimcc") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.ulimcc".into(),
                        message,
                    })?;
                event.set("_fields_.ulimcc", converted)?;
            }
        }
        if event.has_value("_fields_.ulimnc") {
            if let Some(val) = event.get("_fields_.ulimnc") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.ulimnc".into(),
                        message,
                    })?;
                event.set("_fields_.ulimnc", converted)?;
            }
        }
        if event.has_value("_fields_.urlfilteridx") {
            if let Some(val) = event.get("_fields_.urlfilteridx") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.urlfilteridx".into(),
                        message,
                    })?;
                event.set("_fields_.urlfilteridx", converted)?;
            }
        }
        if event.has_value("_fields_.usgsn6") {
            if let Some(val) = event.get("_fields_.usgsn6") {
                let converted =
                    convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                        path: "_fields_.usgsn6".into(),
                        message,
                    })?;
                event.set("_fields_.usgsn6", converted)?;
            }
        }
        if event.has_value("_fields_.violatescore") {
            if let Some(val) = event.get("_fields_.violatescore") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "_fields_.violatescore".into(),
                        message,
                    })?;
                event.set("_fields_.violatescore", converted)?;
            }
        }
        // End nested pipeline: "utm"
    }

    // The pipeline's script, emitted as the runtime's equivalent
    sum_directions(event, &["bytes", "packets"]);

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

    let _cond = { event.get_str("source.geo.country_name") == Some("Reserved") };
    if _cond {
        event.remove("source.geo");
    }

    let _cond = { event.get_str("destination.geo.country_name") == Some("Reserved") };
    if _cond {
        event.remove("destination.geo");
    }

    let _cond = { event.has_value("destination") };
    if _cond {
        if let Some(v) = event.get("destination").cloned() {
            event.set("server", v)?;
        }
    }

    let _cond = { event.has_value("source") };
    if _cond {
        if let Some(v) = event.get("source").cloned() {
            event.set("client", v)?;
        }
    }

    let _cond = { event.has_value("_fields_.clientip") };
    if _cond {
        if let Some(v) = event.get("_fields_.clientip").cloned() {
            event.set("client.ip", v)?;
        }
    }

    if let Some(v) = event
        .get("url.scheme")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("_temp_.scheme", v)?;
    }

    let _cond = {
        !event.has_value("_temp_.scheme")
            && ["http", "https"].contains(&event.get_str("network.protocol").unwrap_or(""))
    };
    if _cond {
        if let Some(v) = event
            .get("network.protocol")
            .filter(|v| !painless_is_empty_value(v))
            .cloned()
        {
            event.set("_temp_.scheme", v)?;
        }
    }

    let _cond = {
        event.get("_fields_.url").is_some_and(|v| v.is_string())
            && (event
                .get_str("_fields_.url")
                .is_some_and(|s| s.to_lowercase().starts_with("http://"))
                || event
                    .get_str("_fields_.url")
                    .is_some_and(|s| s.to_lowercase().starts_with("https://")))
    };
    if _cond {
        if let Some(v) = event
            .get("_fields_.url")
            .filter(|v| !painless_is_empty_value(v))
            .cloned()
        {
            event.set("_temp_.url", v)?;
        }
    }

    let _cond = {
        !event.has_value("_temp_.url")
            && event.has_value("_temp_.scheme")
            && event.has_value("url.domain")
            && event.has_value("_fields_.url")
    };
    if _cond {
        event.set(
            "_temp_.url",
            json!(format!(
                "{}://{}{}",
                event
                    .get("_temp_.scheme")
                    .map_or_else(String::new, template_to_string),
                event
                    .get("url.domain")
                    .map_or_else(String::new, template_to_string),
                event
                    .get("_fields_.url")
                    .map_or_else(String::new, template_to_string)
            )),
        )?;
    }

    let _cond = { !event.has_value("_temp_.url") };
    if _cond {
        if let Some(v) = event
            .get("_fields_.url")
            .filter(|v| !painless_is_empty_value(v))
            .cloned()
        {
            event.set("_temp_.url", v)?;
        }
    }

    // on_failure: 1 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("_temp_.url") {
            if !uri_parts(event, "_temp_.url", "url", false, false)?
                && event
                    .get_str("_temp_.url")
                    .is_some_and(|value| !value.is_empty())
            {
                return Err(TransformError::ParseError {
                    path: "_temp_.url".into(),
                    message: "uri_parts: not a parseable URI".into(),
                });
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "uri_parts")?;
        if let Some(v) = event.get("_fields_.url").cloned() {
            event.set("url.original", v)?;
        }
        event.remove("_ingest.on_failure_message");
        event.remove("_ingest.on_failure_processor_type");
        event.remove("_ingest.on_failure_processor_tag");
        if event.get_object("_ingest").is_some_and(|m| m.is_empty()) {
            event.remove("_ingest");
        }
    }

    if let Some(v) = event
        .get("_fields_.url")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("url.original", v)?;
    }

    let _cond = { event.has_value("url.domain") };
    if _cond {
        if let Some(v) = event
            .get("_temp_.url")
            .filter(|v| !painless_is_empty_value(v))
            .cloned()
        {
            event.set("url.full", v)?;
        }
    }

    event.remove("_fields_.agent");
    event.remove("_fields_.clientip");
    event.remove("_fields_.duration");
    event.remove("_fields_.timestamp");

    event.rename("_fields_", "fortinet.proxy")?;

    event.remove("_temp_");

    let _cond = { event.has_value("error.message") };
    if _cond {
        event.append_unique("tags", json!("preserve_original_event"))?;
    }

    *ran_to_end = true;
    Ok(TransformResult::Continue)
}
