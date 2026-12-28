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
            let _cond = { !event.has_value("event.original") };
            if _cond {
                if event.has_value("message") {
                    event.rename("message", "event.original")?;
                }
            }

            event.set("ecs.version", json!("8.11.0"))?;

            if let Some(input) = event.get_string("event.original") {
                // Grok pattern: <%{DATA:_temp.logTypeValue}>%{TIMESTAMP_ISO8601:_temp.datetime} %{ISO8601_TIMEZONE:_temp.timezone}(?:%{SPACE}|%{SPACE}%{SPACE})%{GREEDYDATA:_temp.full_message}
                if !cached_grok!("<%{DATA:_temp.logTypeValue}>%{TIMESTAMP_ISO8601:_temp.datetime} %{ISO8601_TIMEZONE:_temp.timezone}(?:%{SPACE}|%{SPACE}%{SPACE})%{GREEDYDATA:_temp.full_message}").extract_into(&input, event)? {
                        return Err(TransformError::GrokNoMatch { value: input });
                    }
            }

            if let Some(input) = event.get_string("_temp.full_message") {
                if !cached_dissect!(
                    "%{barracuda.waf.unit_name} %{barracuda.waf.log_type} %{_temp.remMessage}",
                    ""
                )
                .extract_into(&input, event)?
                {
                    return Err(TransformError::ParseError {
                        path: "_temp.full_message".into(),
                        message: "dissect pattern did not match".into(),
                    });
                }
            }

            let _cond = { event.get_str("_temp.remMessage") != Some("") };
            if _cond {
                if event.has_value("_temp.remMessage") {
                    gsub_field(
                        event,
                        "_temp.remMessage",
                        "_temp.remMessage",
                        cached_regex!("[\u{0}-\u{1f}\u{7f}]"),
                        "",
                    )?;
                }
            }

            event.set(
                "_temp.timestamp",
                json!(format!(
                    "{}{}",
                    event
                        .get("_temp.datetime")
                        .map_or_else(String::new, template_to_string),
                    event
                        .get("_temp.timezone")
                        .map_or_else(String::new, template_to_string)
                )),
            )?;

            if let Some(date_str) = event.get_as_string("_temp.timestamp") {
                match parse_date_out(&date_str, &["yyyy-MM-dd HH:mm:ss.SSSX"], None, None) {
                    Some(parsed) => event.set("@timestamp", parsed)?,
                    None => {
                        return Err(TransformError::ParseError {
                            path: "_temp.timestamp".into(),
                            message: format!("unable to parse date [{date_str}]"),
                        });
                    }
                }
            }

            if let Some(v) = event.get("@timestamp").cloned() {
                event.set("event.created", v)?;
            }

            let _cond = {
                event.has_value("barracuda.waf.log_type")
                    && event.get_str("barracuda.waf.log_type") == Some("WF")
            };
            if _cond {
                // Begin nested pipeline: "webfirewall"
                // ignore_failure: true
                let _ = (|| -> Result<()> {
                    if event.has_value("_temp.remMessage") {
                        if let Some(input) = event.get_string("_temp.remMessage") {
                            cached_dissect!("%{barracuda.waf.severity_level} %{barracuda.waf.attack_description} %{_temp.clientIp} %{_temp.clientPort} %{_temp.destIp} %{_temp.destPort} %{rule.name} %{rule.category} %{barracuda.waf.action_taken} %{barracuda.waf.followup_action} %{_temp.remMessage}", "").extract_into(&input, event)?;
                        }
                    }
                    Ok(())
                })();
                if event.has_value("_temp.remMessage") {
                    if let Some(input) = event.get_string("_temp.remMessage") {
                        // Grok pattern: \\[%{DATA:barracuda.waf.attack_details}\\] %{GREEDYDATA:_temp.remMessage}
                        if !cached_grok!("\\[%{DATA:barracuda.waf.attack_details}\\] %{GREEDYDATA:_temp.remMessage}").extract_into(&input, event)? {
                return Err(TransformError::GrokNoMatch { value: input });
                }
                    }
                }
                // ignore_failure: true
                let _ = (|| -> Result<()> {
                    if event.has_value("_temp.remMessage") {
                        if let Some(input) = event.get_string("_temp.remMessage") {
                            cached_dissect!("%{http.request.method} %{url.path} %{barracuda.waf.protocol} %{barracuda.waf.sessionid} %{_temp.remMessage}", "").extract_into(&input, event)?;
                        }
                    }
                    Ok(())
                })();
                if event.has_value("_temp.remMessage") {
                    if let Some(input) = event.get_string("_temp.remMessage") {
                        // Grok pattern: \\\"%{DATA:user_agent.original}\\\"%{SPACE}%{GREEDYDATA:_temp.remMessage}
                        if !cached_grok!("\\\"%{DATA:user_agent.original}\\\"%{SPACE}%{GREEDYDATA:_temp.remMessage}").extract_into(&input, event)? {
                return Err(TransformError::GrokNoMatch { value: input });
                }
                    }
                }
                // ignore_failure: true
                let _ = (|| -> Result<()> {
                    if event.has_value("_temp.remMessage") {
                        if let Some(input) = event.get_string("_temp.remMessage") {
                            cached_dissect!("%{_temp.proxyIp} %{_temp.proxyPort} %{user.name} %{http.request.referrer} %{user.id}", "").extract_into(&input, event)?;
                        }
                    }
                    Ok(())
                })();
                if event.has_value("_temp.clientIp") {
                    if let Some(val) = event.get("_temp.clientIp") {
                        let converted = convert_value(val, "ip").map_err(|message| {
                            TransformError::ParseError {
                                path: "_temp.clientIp".into(),
                                message,
                            }
                        })?;
                        event.set("client.ip", converted)?;
                    }
                }
                if event.has_value("_temp.clientPort") {
                    if let Some(val) = event.get("_temp.clientPort") {
                        let converted = convert_value(val, "long").map_err(|message| {
                            TransformError::ParseError {
                                path: "_temp.clientPort".into(),
                                message,
                            }
                        })?;
                        event.set("client.port", converted)?;
                    }
                }
                if event.has_value("_temp.destIp") {
                    if let Some(val) = event.get("_temp.destIp") {
                        let converted = convert_value(val, "ip").map_err(|message| {
                            TransformError::ParseError {
                                path: "_temp.destIp".into(),
                                message,
                            }
                        })?;
                        event.set("destination.ip", converted)?;
                    }
                }
                if event.has_value("_temp.destPort") {
                    if let Some(val) = event.get("_temp.destPort") {
                        let converted = convert_value(val, "long").map_err(|message| {
                            TransformError::ParseError {
                                path: "_temp.destPort".into(),
                                message,
                            }
                        })?;
                        event.set("destination.port", converted)?;
                    }
                }
                if event.has_value("user_agent.original") {
                    if let Some(ua_str) = event.get_string("user_agent.original") {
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
                if event.has_value("_temp.proxyIp") {
                    if let Some(val) = event.get("_temp.proxyIp") {
                        let converted = convert_value(val, "ip").map_err(|message| {
                            TransformError::ParseError {
                                path: "_temp.proxyIp".into(),
                                message,
                            }
                        })?;
                        event.set("network.forwarded_ip", converted)?;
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
                if event.has_value("client.ip") {
                    if let Some(ip_str) = event.get_string("client.ip") {
                        let ip_str = ip_str.to_string();
                        // GeoIP enrichment (GeoLite2-City.mmdb)
                        if let Ok(geo) = geoip_lookup("geoip_city", &ip_str) {
                            if let Some(v) = geo.get("country_iso_code") {
                                event.set("client.geo.country_iso_code", v.clone())?;
                            }
                            if let Some(v) = geo.get("country_name") {
                                event.set("client.geo.country_name", v.clone())?;
                            }
                            if let Some(v) = geo.get("continent_name") {
                                event.set("client.geo.continent_name", v.clone())?;
                            }
                            if let Some(v) = geo.get("region_iso_code") {
                                event.set("client.geo.region_iso_code", v.clone())?;
                            }
                            if let Some(v) = geo.get("region_name") {
                                event.set("client.geo.region_name", v.clone())?;
                            }
                            if let Some(v) = geo.get("city_name") {
                                event.set("client.geo.city_name", v.clone())?;
                            }
                            if let Some(v) = geo.get("timezone") {
                                event.set("client.geo.timezone", v.clone())?;
                            }
                            if let Some(v) = geo.get("location") {
                                event.set("client.geo.location", v.clone())?;
                            }
                        }
                    }
                }
                if let Some(v) = event.get("client").cloned() {
                    event.set("source", v)?;
                }
                if let Some(v) = event.get("destination").cloned() {
                    event.set("server", v)?;
                }
                event.set(
                    "event.category",
                    Value::Array(vec![json!("network"), json!("intrusion_detection")]),
                )?;
                if let Some(v) = event.get("barracuda.waf.action_taken").cloned() {
                    event.set("event.action", v)?;
                }
                let _cond = {
                    event.has_value("barracuda.waf.severitylevel")
                        && ["ALER", "EMER", "CRIT", "ALERT", "CRITICAL", "EMERGENCY"]
                            .contains(&event.get_str("barracuda.waf.severity_level").unwrap_or(""))
                };
                if _cond {
                    event.set("event.kind", json!("alert"))?;
                }
                let _cond = { !event.has_value("event.kind") };
                if _cond {
                    event.set("event.kind", json!("event"))?;
                }
                // End nested pipeline: "webfirewall"
            }

            let _cond = {
                event.has_value("barracuda.waf.log_type")
                    && event.get_str("barracuda.waf.log_type") == Some("NF")
            };
            if _cond {
                // Begin nested pipeline: "networkfirewall"
                // ignore_failure: true
                let _ = (|| -> Result<()> {
                    if event.has_value("_temp.remMessage") {
                        if let Some(input) = event.get_string("_temp.remMessage") {
                            cached_dissect!("%{barracuda.waf.severity_level} %{barracuda.waf.protocol} %{_temp.clientIp} %{_temp.clientPort} %{_temp.destIp} %{_temp.destPort} %{barracuda.waf.policy} %{rule.name} %{_temp.remMessage}", "").extract_into(&input, event)?;
                        }
                    }
                    Ok(())
                })();
                if event.has_value("_temp.clientIp") {
                    if let Some(val) = event.get("_temp.clientIp") {
                        let converted = convert_value(val, "ip").map_err(|message| {
                            TransformError::ParseError {
                                path: "_temp.clientIp".into(),
                                message,
                            }
                        })?;
                        event.set("client.ip", converted)?;
                    }
                }
                if event.has_value("_temp.clientPort") {
                    if let Some(val) = event.get("_temp.clientPort") {
                        let converted = convert_value(val, "long").map_err(|message| {
                            TransformError::ParseError {
                                path: "_temp.clientPort".into(),
                                message,
                            }
                        })?;
                        event.set("client.port", converted)?;
                    }
                }
                if event.has_value("_temp.destIp") {
                    if let Some(val) = event.get("_temp.destIp") {
                        let converted = convert_value(val, "ip").map_err(|message| {
                            TransformError::ParseError {
                                path: "_temp.destIp".into(),
                                message,
                            }
                        })?;
                        event.set("destination.ip", converted)?;
                    }
                }
                if event.has_value("_temp.destPort") {
                    if let Some(val) = event.get("_temp.destPort") {
                        let converted = convert_value(val, "long").map_err(|message| {
                            TransformError::ParseError {
                                path: "_temp.destPort".into(),
                                message,
                            }
                        })?;
                        event.set("destination.port", converted)?;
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
                if event.has_value("client.ip") {
                    if let Some(ip_str) = event.get_string("client.ip") {
                        let ip_str = ip_str.to_string();
                        // GeoIP enrichment (GeoLite2-City.mmdb)
                        if let Ok(geo) = geoip_lookup("geoip_city", &ip_str) {
                            if let Some(v) = geo.get("country_iso_code") {
                                event.set("client.geo.country_iso_code", v.clone())?;
                            }
                            if let Some(v) = geo.get("country_name") {
                                event.set("client.geo.country_name", v.clone())?;
                            }
                            if let Some(v) = geo.get("continent_name") {
                                event.set("client.geo.continent_name", v.clone())?;
                            }
                            if let Some(v) = geo.get("region_iso_code") {
                                event.set("client.geo.region_iso_code", v.clone())?;
                            }
                            if let Some(v) = geo.get("region_name") {
                                event.set("client.geo.region_name", v.clone())?;
                            }
                            if let Some(v) = geo.get("city_name") {
                                event.set("client.geo.city_name", v.clone())?;
                            }
                            if let Some(v) = geo.get("timezone") {
                                event.set("client.geo.timezone", v.clone())?;
                            }
                            if let Some(v) = geo.get("location") {
                                event.set("client.geo.location", v.clone())?;
                            }
                        }
                    }
                }
                if let Some(v) = event.get("client").cloned() {
                    event.set("source", v)?;
                }
                if let Some(v) = event.get("destination").cloned() {
                    event.set("server", v)?;
                }
                event.set("event.category", Value::Array(vec![json!("network")]))?;
                event.set("event.type", Value::Array(vec![json!("connection")]))?;
                if let Some(v) = event.get("barracuda.waf.policy").cloned() {
                    event.set("event.action", v)?;
                }
                let _cond = {
                    event.has_value("barracuda.waf.severity_level")
                        && ["ALER", "EMER", "CRIT", "ALERT", "CRITICAL", "EMERGENCY"]
                            .contains(&event.get_str("barracuda.waf.severity_level").unwrap_or(""))
                };
                if _cond {
                    event.set("event.kind", json!("alert"))?;
                }
                let _cond = { !event.has_value("event.kind") };
                if _cond {
                    event.set("event.kind", json!("event"))?;
                }
                event.set("rule.category", json!("Network ACL"))?;
                event.set("rule.description", json!("Network traffic passing through the interfaces (WAN, LAN, and MGMT) that matches the configured Network ACL rule"))?;
                // End nested pipeline: "networkfirewall"
            }

            let _cond = {
                event.has_value("barracuda.waf.log_type")
                    && event.get_str("barracuda.waf.log_type") == Some("TR")
            };
            if _cond {
                // Begin nested pipeline: "access"
                // on_failure: 1 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if event.has_value("_temp.remMessage") {
                        if let Some(input) = event.get_string("_temp.remMessage") {
                            // Grok pattern: ^%{IP:destination.ip} %{NUMBER:destination.port:long} %{IP:client.ip} %{NUMBER:client.port:long} %{NOTSPACE:client.user.id} %{GREEDYDATA:client.user.name} %{NOTSPACE:http.request.method} %{NOTSPACE:network.protocol} %{DATA:_temp.hostIp} (HTTP/)?%{NOTSPACE:http.version} %{NONNEGINT:http.response.status_code:long} %{NUMBER:http.response.bytes:long} %{NONNEGINT:http.request.bytes:long} %{NONNEGINT:barracuda.waf.cache_hit:long} %{NONNEGINT:barracuda.waf.response_timetaken:long} %{IP:_temp.serverIp} %{NUMBER:_temp.serverPort:long} %{NONNEGINT:barracuda.waf.server_time:long} %{NOTSPACE:barracuda.waf.sessionid}\\s+((?P<barracuda_waf_response_type>(?:(?:INTERNAL|SERVER))) )?((?P<barracuda_waf_profile_matched>(?:(?:DEFAULT|PROFILED))) )?((?P<barracuda_waf_protected>(?:(?:PASSIVE|PROTECTED|UNPROTECTED))) )?((?P<barracuda_waf_wf_matched>(?:(?:IN)?VALID)) )?(%{DATA:url.path})?\\s+%{NOTSPACE:url.query}\\s+%{NOTSPACE:http.request.referrer} %{DATA:barracuda.waf.request_cookie} \"?\"%{DATA:user_agent.original}\"\"? %{IP:barracuda.waf.proxy.ip} %{NONNEGINT:barracuda.waf.proxy.port:long} (\"-\"|%{DATA:user.name}) %{DATA:_temp.raw_custom_headers}\\s+(?P<event_id>(?:[A-Za-z0-9\\-]+))\\s*$
                            if !cached_grok_mapped!("^%{IP:destination.ip} %{NUMBER:destination.port:long} %{IP:client.ip} %{NUMBER:client.port:long} %{NOTSPACE:client.user.id} %{GREEDYDATA:client.user.name} %{NOTSPACE:http.request.method} %{NOTSPACE:network.protocol} %{DATA:_temp.hostIp} (HTTP/)?%{NOTSPACE:http.version} %{NONNEGINT:http.response.status_code:long} %{NUMBER:http.response.bytes:long} %{NONNEGINT:http.request.bytes:long} %{NONNEGINT:barracuda.waf.cache_hit:long} %{NONNEGINT:barracuda.waf.response_timetaken:long} %{IP:_temp.serverIp} %{NUMBER:_temp.serverPort:long} %{NONNEGINT:barracuda.waf.server_time:long} %{NOTSPACE:barracuda.waf.sessionid}\\s+((?P<barracuda_waf_response_type>(?:(?:INTERNAL|SERVER))) )?((?P<barracuda_waf_profile_matched>(?:(?:DEFAULT|PROFILED))) )?((?P<barracuda_waf_protected>(?:(?:PASSIVE|PROTECTED|UNPROTECTED))) )?((?P<barracuda_waf_wf_matched>(?:(?:IN)?VALID)) )?(%{DATA:url.path})?\\s+%{NOTSPACE:url.query}\\s+%{NOTSPACE:http.request.referrer} %{DATA:barracuda.waf.request_cookie} \"?\"%{DATA:user_agent.original}\"\"? %{IP:barracuda.waf.proxy.ip} %{NONNEGINT:barracuda.waf.proxy.port:long} (\"-\"|%{DATA:user.name}) %{DATA:_temp.raw_custom_headers}\\s+(?P<event_id>(?:[A-Za-z0-9\\-]+))\\s*$", [("barracuda_waf_response_type", "barracuda.waf.response_type"), ("barracuda_waf_profile_matched", "barracuda.waf.profile_matched"), ("barracuda_waf_protected", "barracuda.waf.protected"), ("barracuda_waf_wf_matched", "barracuda.waf.wf_matched"), ("event_id", "event.id")]).extract_into(&input, event)? {
                return Err(TransformError::GrokNoMatch { value: input });
                }
                        }
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "grok")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "grok_temp_remMessage_access",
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
                                .get("_ingest.on_failure_pipeline")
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
                let _cond = { event.has_value("_temp.hostIp") };
                if _cond {
                    // on_failure: 2 handler(s)
                    if let Err(err) = (|| -> Result<()> {
                        if let Some(val) = event.get("_temp.hostIp") {
                            let converted = convert_value(val, "ip").map_err(|message| {
                                TransformError::ParseError {
                                    path: "_temp.hostIp".into(),
                                    message,
                                }
                            })?;
                            event.set("_temp.hostIp", converted)?;
                        }
                        Ok(())
                    })() {
                        event.set("_ingest.on_failure_message", err.to_string())?;
                        event.set("_ingest.on_failure_processor_type", "convert")?;
                        let _cond = {
                            event.has_value("_temp.hostIp")
                                && (event.get_str("_temp.hostIp") != Some("-")
                                    || event.get_str("_temp.hostIp") != Some(""))
                        };
                        if _cond {
                            event.append_unique(
                                "host.name",
                                json!(
                                    event
                                        .get("_temp.hostIp")
                                        .map_or_else(String::new, template_to_string)
                                ),
                            )?;
                        }
                        // ignore_failure: true
                        let _ = (|| -> Result<()> {
                            event.remove("_temp.hostIp");
                            Ok(())
                        })();
                        event.remove("_ingest.on_failure_message");
                        event.remove("_ingest.on_failure_processor_type");
                        event.remove("_ingest.on_failure_processor_tag");
                        if event.get_object("_ingest").is_some_and(|m| m.is_empty()) {
                            event.remove("_ingest");
                        }
                    }
                }
                let _cond = { event.has_value("_temp.hostIp") };
                if _cond {
                    event.append_unique(
                        "host.ip",
                        json!(
                            event
                                .get("_temp.hostIp")
                                .map_or_else(String::new, template_to_string)
                        ),
                    )?;
                }
                let _cond = {
                    event.has_value("_temp.raw_custom_headers")
                        && event.get_str("_temp.raw_custom_headers") != Some("")
                };
                if _cond {
                    // The pipeline's script, run by the runtime's equivalent
                    painless_exec_plan_params(
                        event,
                        compiled_painless!(
                            "76647c7808c64a60da243c99e7f5e19316b7cafb56c45ebe78472a40f87c0be9",
                            r#"{"params":{"SplitNamedByPosition":{"source":"_temp.raw_custom_headers","separator":" ","target":"barracuda.waf.custom_header","offset":1}},"known":[]}"#
                        ),
                        cached_params!(
                            "{\"1\":\"accept_encoding\",\"2\":\"host\",\"3\":\"connection\",\"4\":\"cache_control\",\"5\":\"user_agent\",\"6\":\"content_type\"}"
                        ),
                    )?;
                }
                if event.has_value("_temp.clientIp") {
                    if let Some(val) = event.get("_temp.clientIp") {
                        let converted = convert_value(val, "ip").map_err(|message| {
                            TransformError::ParseError {
                                path: "_temp.clientIp".into(),
                                message,
                            }
                        })?;
                        event.set("client.ip", converted)?;
                    }
                }
                if event.has_value("_temp.clientPort") {
                    if let Some(val) = event.get("_temp.clientPort") {
                        let converted = convert_value(val, "long").map_err(|message| {
                            TransformError::ParseError {
                                path: "_temp.clientPort".into(),
                                message,
                            }
                        })?;
                        event.set("client.port", converted)?;
                    }
                }
                if event.has_value("_temp.destIp") {
                    if let Some(val) = event.get("_temp.destIp") {
                        let converted = convert_value(val, "ip").map_err(|message| {
                            TransformError::ParseError {
                                path: "_temp.destIp".into(),
                                message,
                            }
                        })?;
                        event.set("destination.ip", converted)?;
                    }
                }
                if event.has_value("_temp.destPort") {
                    if let Some(val) = event.get("_temp.destPort") {
                        let converted = convert_value(val, "long").map_err(|message| {
                            TransformError::ParseError {
                                path: "_temp.destPort".into(),
                                message,
                            }
                        })?;
                        event.set("destination.port", converted)?;
                    }
                }
                if event.has_value("_temp.serverIp") {
                    if let Some(val) = event.get("_temp.serverIp") {
                        let converted = convert_value(val, "ip").map_err(|message| {
                            TransformError::ParseError {
                                path: "_temp.serverIp".into(),
                                message,
                            }
                        })?;
                        event.set("server.ip", converted)?;
                    }
                }
                if event.has_value("_temp.serverPort") {
                    if let Some(val) = event.get("_temp.serverPort") {
                        let converted = convert_value(val, "long").map_err(|message| {
                            TransformError::ParseError {
                                path: "_temp.serverPort".into(),
                                message,
                            }
                        })?;
                        event.set("server.port", converted)?;
                    }
                }
                if event.has_value("user_agent.original") {
                    if let Some(ua_str) = event.get_string("user_agent.original") {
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
                if event.has_value("barracuda.waf.cache_hit") {
                    if let Some(val) = event.get("barracuda.waf.cache_hit") {
                        let converted = convert_value(val, "long").map_err(|message| {
                            TransformError::ParseError {
                                path: "barracuda.waf.cache_hit".into(),
                                message,
                            }
                        })?;
                        event.set("barracuda.waf.cache_hit", converted)?;
                    }
                }
                if event.has_value("barracuda.waf.response_timetaken") {
                    if let Some(val) = event.get("barracuda.waf.response_timetaken") {
                        let converted = convert_value(val, "long").map_err(|message| {
                            TransformError::ParseError {
                                path: "barracuda.waf.response_timetaken".into(),
                                message,
                            }
                        })?;
                        event.set("barracuda.waf.response_timetaken", converted)?;
                    }
                }
                if event.has_value("barracuda.waf.server_time") {
                    if let Some(val) = event.get("barracuda.waf.server_time") {
                        let converted = convert_value(val, "long").map_err(|message| {
                            TransformError::ParseError {
                                path: "barracuda.waf.server_time".into(),
                                message,
                            }
                        })?;
                        event.set("barracuda.waf.server_time", converted)?;
                    }
                }
                if event.has_value("http.request.bytes") {
                    if let Some(val) = event.get("http.request.bytes") {
                        let converted = convert_value(val, "long").map_err(|message| {
                            TransformError::ParseError {
                                path: "http.request.bytes".into(),
                                message,
                            }
                        })?;
                        event.set("http.request.bytes", converted)?;
                    }
                }
                if event.has_value("http.response.bytes") {
                    if let Some(val) = event.get("http.response.bytes") {
                        let converted = convert_value(val, "long").map_err(|message| {
                            TransformError::ParseError {
                                path: "http.response.bytes".into(),
                                message,
                            }
                        })?;
                        event.set("http.response.bytes", converted)?;
                    }
                }
                if event.has_value("http.response.status_code") {
                    if let Some(val) = event.get("http.response.status_code") {
                        let converted = convert_value(val, "long").map_err(|message| {
                            TransformError::ParseError {
                                path: "http.response.status_code".into(),
                                message,
                            }
                        })?;
                        event.set("http.response.status_code", converted)?;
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
                if event.has_value("client.ip") {
                    if let Some(ip_str) = event.get_string("client.ip") {
                        let ip_str = ip_str.to_string();
                        // GeoIP enrichment (GeoLite2-City.mmdb)
                        if let Ok(geo) = geoip_lookup("geoip_city", &ip_str) {
                            if let Some(v) = geo.get("country_iso_code") {
                                event.set("client.geo.country_iso_code", v.clone())?;
                            }
                            if let Some(v) = geo.get("country_name") {
                                event.set("client.geo.country_name", v.clone())?;
                            }
                            if let Some(v) = geo.get("continent_name") {
                                event.set("client.geo.continent_name", v.clone())?;
                            }
                            if let Some(v) = geo.get("region_iso_code") {
                                event.set("client.geo.region_iso_code", v.clone())?;
                            }
                            if let Some(v) = geo.get("region_name") {
                                event.set("client.geo.region_name", v.clone())?;
                            }
                            if let Some(v) = geo.get("city_name") {
                                event.set("client.geo.city_name", v.clone())?;
                            }
                            if let Some(v) = geo.get("timezone") {
                                event.set("client.geo.timezone", v.clone())?;
                            }
                            if let Some(v) = geo.get("location") {
                                event.set("client.geo.location", v.clone())?;
                            }
                        }
                    }
                }
                if event.has_value("server.ip") {
                    if let Some(ip_str) = event.get_string("server.ip") {
                        let ip_str = ip_str.to_string();
                        // GeoIP enrichment (GeoLite2-City.mmdb)
                        if let Ok(geo) = geoip_lookup("geoip_city", &ip_str) {
                            if let Some(v) = geo.get("country_iso_code") {
                                event.set("server.geo.country_iso_code", v.clone())?;
                            }
                            if let Some(v) = geo.get("country_name") {
                                event.set("server.geo.country_name", v.clone())?;
                            }
                            if let Some(v) = geo.get("continent_name") {
                                event.set("server.geo.continent_name", v.clone())?;
                            }
                            if let Some(v) = geo.get("region_iso_code") {
                                event.set("server.geo.region_iso_code", v.clone())?;
                            }
                            if let Some(v) = geo.get("region_name") {
                                event.set("server.geo.region_name", v.clone())?;
                            }
                            if let Some(v) = geo.get("city_name") {
                                event.set("server.geo.city_name", v.clone())?;
                            }
                            if let Some(v) = geo.get("timezone") {
                                event.set("server.geo.timezone", v.clone())?;
                            }
                            if let Some(v) = geo.get("location") {
                                event.set("server.geo.location", v.clone())?;
                            }
                        }
                    }
                }
                if let Some(v) = event.get("client").cloned() {
                    event.set("source", v)?;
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
                let _cond = { event.has_value("barracuda.waf.proxy.ip") };
                if _cond {
                    event.append_unique(
                        "related.ip",
                        json!(
                            event
                                .get("barracuda.waf.proxy.ip")
                                .map_or_else(String::new, template_to_string)
                        ),
                    )?;
                }
                let _cond = { event.has_value("server.ip") };
                if _cond {
                    event.append_unique(
                        "related.ip",
                        json!(
                            event
                                .get("server.ip")
                                .map_or_else(String::new, template_to_string)
                        ),
                    )?;
                }
                event.set("event.category", Value::Array(vec![json!("network")]))?;
                event.set("event.kind", json!("event"))?;
                event.set(
                    "event.type",
                    Value::Array(vec![json!("access"), json!("connection")]),
                )?;
                // End nested pipeline: "access"
            }

            let _cond = {
                event.has_value("barracuda.waf.log_type")
                    && event.get_str("barracuda.waf.log_type") == Some("SYS")
            };
            if _cond {
                // Begin nested pipeline: "system"
                if let Some(input) = event.get_string("_temp.remMessage") {
                    if !cached_dissect!("%{barracuda.waf.module.name} %{barracuda.waf.severity_level} %{_temp.eventid} %{barracuda.waf.module.event_message}", "").extract_into(&input, event)? {
                return Err(TransformError::ParseError {
                path: "_temp.remMessage".into(),
                message: "dissect pattern did not match".into(),
                });
                }
                }
                if event.has_value("_temp.eventid") {
                    if let Some(val) = event.get("_temp.eventid") {
                        let converted = convert_value(val, "long").map_err(|message| {
                            TransformError::ParseError {
                                path: "_temp.eventid".into(),
                                message,
                            }
                        })?;
                        event.set("barracuda.waf.module.event_id", converted)?;
                    }
                }
                event.set("event.category", Value::Array(vec![json!("configuration")]))?;
                let _cond = {
                    event.has_value("barracuda.waf.severity_level")
                        && ["ALER", "EMER", "CRIT", "ALERT", "CRITICAL", "EMERGENCY"]
                            .contains(&event.get_str("barracuda.waf.severity_level").unwrap_or(""))
                };
                if _cond {
                    event.set("event.kind", json!("alert"))?;
                }
                let _cond = { !event.has_value("event.kind") };
                if _cond {
                    event.set("event.kind", json!("event"))?;
                }
                event.set("event.type", Value::Array(vec![json!("info")]))?;
                // End nested pipeline: "system"
            }

            let _cond = {
                event.has_value("barracuda.waf.log_type")
                    && event.get_str("barracuda.waf.log_type") == Some("AUDIT")
            };
            if _cond {
                // Begin nested pipeline: "audit"
                if let Some(input) = event.get_string("_temp.remMessage") {
                    if !cached_dissect!("%{client.user.name} %{barracuda.waf.client_type} %{_temp.clientIp} %{_temp.clientPort} %{barracuda.waf.transaction_type} %{barracuda.waf.transaction_id} %{barracuda.waf.command_name} %{barracuda.waf.change_type} %{barracuda.waf.object_type} %{barracuda.waf.object_name} %{barracuda.waf.variable} %{barracuda.waf.old_value} %{barracuda.waf.new_value} %{barracuda.waf.additional_data}", "").extract_into(&input, event)? {
                return Err(TransformError::ParseError {
                path: "_temp.remMessage".into(),
                message: "dissect pattern did not match".into(),
                });
                }
                }
                if event.has_value("_temp.clientIp") {
                    if let Some(val) = event.get("_temp.clientIp") {
                        let converted = convert_value(val, "ip").map_err(|message| {
                            TransformError::ParseError {
                                path: "_temp.clientIp".into(),
                                message,
                            }
                        })?;
                        event.set("client.ip", converted)?;
                    }
                }
                if event.has_value("_temp.clientPort") {
                    if let Some(val) = event.get("_temp.clientPort") {
                        let converted = convert_value(val, "long").map_err(|message| {
                            TransformError::ParseError {
                                path: "_temp.clientPort".into(),
                                message,
                            }
                        })?;
                        event.set("client.port", converted)?;
                    }
                }
                if event.has_value("barracuda.waf.transaction_id") {
                    if let Some(val) = event.get("barracuda.waf.transaction_id") {
                        let converted = convert_value(val, "long").map_err(|message| {
                            TransformError::ParseError {
                                path: "barracuda.waf.transaction_id".into(),
                                message,
                            }
                        })?;
                        event.set("barracuda.waf.transaction_id", converted)?;
                    }
                }
                if event.has_value("client.ip") {
                    if let Some(ip_str) = event.get_string("client.ip") {
                        let ip_str = ip_str.to_string();
                        // GeoIP enrichment (GeoLite2-City.mmdb)
                        if let Ok(geo) = geoip_lookup("geoip_city", &ip_str) {
                            if let Some(v) = geo.get("country_iso_code") {
                                event.set("client.geo.country_iso_code", v.clone())?;
                            }
                            if let Some(v) = geo.get("country_name") {
                                event.set("client.geo.country_name", v.clone())?;
                            }
                            if let Some(v) = geo.get("continent_name") {
                                event.set("client.geo.continent_name", v.clone())?;
                            }
                            if let Some(v) = geo.get("region_iso_code") {
                                event.set("client.geo.region_iso_code", v.clone())?;
                            }
                            if let Some(v) = geo.get("region_name") {
                                event.set("client.geo.region_name", v.clone())?;
                            }
                            if let Some(v) = geo.get("city_name") {
                                event.set("client.geo.city_name", v.clone())?;
                            }
                            if let Some(v) = geo.get("timezone") {
                                event.set("client.geo.timezone", v.clone())?;
                            }
                            if let Some(v) = geo.get("location") {
                                event.set("client.geo.location", v.clone())?;
                            }
                        }
                    }
                }
                let _cond = { event.has_value("client.ip") };
                if _cond {
                    event.append_unique(
                        "related.ip",
                        json!(
                            event
                                .get("client.ip")
                                .map_or_else(String::new, template_to_string)
                        ),
                    )?;
                }
                let _cond = { event.has_value("client.user.name") };
                if _cond {
                    event.append_unique(
                        "related.user",
                        json!(
                            event
                                .get("client.user.name")
                                .map_or_else(String::new, template_to_string)
                        ),
                    )?;
                }
                event.set(
                    "event.category",
                    Value::Array(vec![json!("authentication"), json!("configuration")]),
                )?;
                event.set("event.kind", json!("event"))?;
                event.set("event.type", Value::Array(vec![json!("access")]))?;
                // End nested pipeline: "audit"
            }

            // The pipeline's script, emitted as the runtime's equivalent
            drop_empty(
                event,
                &DropPolicy {
                    nulls: true,
                    empty_strings: true,
                    empty_collections: true,
                    prune_lists: true,
                    sentinels: vec![
                        "\\".into(),
                        "[]".into(),
                        "-".into(),
                        "\"\"".into(),
                        "\"-\"".into(),
                    ],
                    ..DropPolicy::none()
                },
                None,
            );

            event.remove("_temp");

            Ok(TransformResult::Continue)
        })(event);

        match outcome {
            Ok(TransformResult::Drop) => return Ok(TransformResult::Drop),
            Ok(_) => {}
            Err(err) => {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.remove("_temp");
                event.set("event.kind", json!("pipeline_error"))?;
                event.append_unique("tags", json!("preserve_original_event"))?;
                event.append(
                    "error.message",
                    json!(
                        event
                            .get("_ingest.on_failure_message")
                            .map_or_else(String::new, template_to_string)
                    ),
                )?;
                event.remove("_ingest.on_failure_message");
            }
        }

        Ok(TransformResult::Continue)
    }
}
