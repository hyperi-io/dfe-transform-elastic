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
    let _cond = {
        event.get("organization").is_some_and(|v| v.is_string())
            && event.get("division").is_some_and(|v| v.is_string())
            && event.get("team").is_some_and(|v| v.is_string())
    };
    if _cond {
        event.remove("organization");
        event.remove("division");
        event.remove("team");
    }

    event.set("ecs.version", json!("8.11.0"))?;

    let _cond = { !event.has_value("event.original") };
    if _cond {
        if event.has_value("message") {
            event.rename("message", "event.original")?;
        }
    }

    let _cond = { event.has_value("event.original") };
    if _cond {
        event.remove("message");
    }

    let _cond = { event.has_value("event.original") };
    if _cond {
        gsub_field(
            event,
            "event.original",
            "event.original",
            cached_regex!("[\u{0}]"),
            "",
        )?;
    }

    let _cond = { event.has_value("event.original") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            parse_json_field(event, "event.original", "resp")?;
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "json")?;
            event.set("_ingest.on_failure_processor_tag", "json_event_original")?;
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
    }

    let _cond = { event.get_str("input.type") == Some("http_endpoint") };
    if _cond {
        event.remove("json");
    }

    if event.has_value("resp.event") {
        event.rename("resp.event", "json")?;
    }

    let _cond = { event.has_value("json") && event.get_bool("_conf.strict_fields") == Some(true) };
    if _cond {
        // The pipeline's script, run by the runtime's equivalent
        painless_exec_plan_params(
            event,
            compiled_painless!(
                "484c250d7872083e9f504042c3cb3828e7533f319d8f2a828da182656eca1b55",
                r#"{"params":null,"known":[]}"#
            ),
            cached_params!(
                "{\"pkg_version\":\"4.0.0\",\"data_stream\":\"firewall-log\",\"expect\":{\"fields\":\"action|aggregate|avgduration|bypass_time|bypassed_session|cdip|cdport|cltdomain|csip|csport|datacenter|datacentercity|datacentercountry|datetime|day|day_of_month|department|dept|destcountry|deviceappversion|devicehostname|devicemodel|devicename|deviceostype|deviceosversion|deviceowner|dnat|dnatrulelabel|duration|durationms|eedone|epochtime|external_deviceid|flow_type|forward_gateway_name|hour|inbytes|ipcat|ips_custom_signature|ipsrulelabel|location|locationname|login|minute|month|month_of_year|numsessions|nwapp|nwsvc|ocsip|odevicehostname|odevicename|odeviceowner|odnatlabel|ofwd_gw_name|oipcat|oipsrulelabel|ordr_rulename|orulelabel|outbytes|ozpa_app_seg_name|proto|rdr_rulename|recordid|rule|rulelabel|sdip|sdport|second|srcipcountry|ssip|ssport|stateful|threat_name|threatcat|threatname|tsip|tuntype|tz|user|year|zpa_app_seg_name|ztunnelversion\",\"version\":\"v2\"}}"
            ),
        )?;
    }

    event.remove("resp");

    event.append("event.category", json!("network"))?;

    event.set("event.kind", json!("event"))?;

    event.set("observer.vendor", json!("Zscaler"))?;

    event.set("observer.product", json!("ZIA"))?;

    event.set("observer.type", json!("firewall"))?;

    // The pipeline's script, emitted as the runtime's equivalent
    drop_empty(
        event,
        &DropPolicy {
            nulls: true,
            empty_strings: true,
            empty_collections: true,
            prune_lists: true,
            sentinels: vec!["NA".into(), "None".into()],
            ..DropPolicy::none()
        },
        None,
    );

    if event.has_value("json.action") {
        event.rename("json.action", "zscaler_zia.firewall.action")?;
    }

    if let Some(v) = event
        .get("zscaler_zia.firewall.action")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("event.action", v)?;
    }

    if event.has_value("event.action") {
        map_strings(event, "event.action", "event.action", str::to_lowercase)?;
    }

    let _cond = { event.get_str("event.action") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("event.action") {
                gsub_field(
                    event,
                    "event.action",
                    "event.action",
                    cached_regex!(" "),
                    "-",
                )?;
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "gsub")?;
            event.set("_ingest.on_failure_processor_tag", "gsub_event_action")?;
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
    }

    let _cond = {
        event.has_value("event.action")
            && event.get_str("event.action") != Some("allowed")
            && event.get_str("event.action") != Some("blocked")
    };
    if _cond {
        event.append("event.type", json!("info"))?;
    }

    let _cond =
        { event.has_value("event.action") && event.get_str("event.action") == Some("allowed") };
    if _cond {
        event.append_unique("event.type", json!("allowed"))?;
    }

    let _cond =
        { event.has_value("event.action") && event.get_str("event.action") == Some("blocked") };
    if _cond {
        event.append_unique("event.type", json!("denied"))?;
    }

    if event.has_value("json.aggregate") {
        event.rename("json.aggregate", "zscaler_zia.firewall.aggregate")?;
    }

    if event.has_value("json.bypassed_session") {
        event.rename(
            "json.bypassed_session",
            "zscaler_zia.firewall.bypassed.session",
        )?;
    }

    let _cond = { event.get_str("json.inbytes") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("json.inbytes") {
                if let Some(val) = event.get("json.inbytes") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "json.inbytes".into(),
                            message,
                        }
                    })?;
                    event.set("zscaler_zia.firewall.bytes_in", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_inbytes_to_long",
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
    }

    if let Some(v) = event
        .get("zscaler_zia.firewall.bytes_in")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("destination.bytes", v)?;
    }

    let _cond = { event.get_str("json.cdip") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("json.cdip") {
                if let Some(val) = event.get("json.cdip") {
                    let converted =
                        convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                            path: "json.cdip".into(),
                            message,
                        })?;
                    event.set("zscaler_zia.firewall.client.destination.ip", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set("_ingest.on_failure_processor_tag", "convert_cdip_to_ip")?;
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
    }

    if let Some(v) = event
        .get("zscaler_zia.firewall.client.destination.ip")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("destination.ip", v)?;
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

    let _cond = { event.get_str("json.cdport") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("json.cdport") {
                if let Some(val) = event.get("json.cdport") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "json.cdport".into(),
                            message,
                        }
                    })?;
                    event.set("zscaler_zia.firewall.client.destination.port", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set("_ingest.on_failure_processor_tag", "convert_cdport_to_long")?;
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
    }

    let _cond = { event.has_value("zscaler_zia.firewall.client.destination.port") };
    if _cond {
        event.append_unique(
            "destination.port",
            json!(
                event
                    .get("zscaler_zia.firewall.client.destination.port")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    if event.has_value("json.cltdomain") {
        event.rename("json.cltdomain", "zscaler_zia.firewall.client.domain")?;
    }

    if let Some(v) = event
        .get("zscaler_zia.firewall.client.domain")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("destination.domain", v)?;
    }

    let _cond = { event.get_str("json.csip") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("json.csip") {
                if let Some(val) = event.get("json.csip") {
                    let converted =
                        convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                            path: "json.csip".into(),
                            message,
                        })?;
                    event.set("zscaler_zia.firewall.client.source.ip", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set("_ingest.on_failure_processor_tag", "convert_csip_to_ip")?;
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
    }

    if let Some(v) = event
        .get("zscaler_zia.firewall.client.source.ip")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("source.ip", v)?;
    }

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

    let _cond = { event.get_str("json.csport") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("json.csport") {
                if let Some(val) = event.get("json.csport") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "json.csport".into(),
                            message,
                        }
                    })?;
                    event.set("zscaler_zia.firewall.client.source.port", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set("_ingest.on_failure_processor_tag", "convert_csport_to_long")?;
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
    }

    let _cond = { event.has_value("zscaler_zia.firewall.client.source.port") };
    if _cond {
        event.append_unique(
            "source.port",
            json!(
                event
                    .get("zscaler_zia.firewall.client.source.port")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    if event.has_value("json.datacentercity") {
        event.rename(
            "json.datacentercity",
            "zscaler_zia.firewall.datacenter.city",
        )?;
    }

    if event.has_value("json.datacentercountry") {
        event.rename(
            "json.datacentercountry",
            "zscaler_zia.firewall.datacenter.country",
        )?;
    }

    if event.has_value("json.datacenter") {
        event.rename("json.datacenter", "zscaler_zia.firewall.datacenter.name")?;
    }

    if event.has_value("json.day") {
        event.rename("json.day", "zscaler_zia.firewall.day")?;
    }

    let _cond = { event.get_str("json.day_of_month") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("json.day_of_month") {
                if let Some(val) = event.get("json.day_of_month") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "json.day_of_month".into(),
                            message,
                        }
                    })?;
                    event.set("zscaler_zia.firewall.day_of_month", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_day_of_month_to_long",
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
    }

    // ignore_failure: true
    let _ = (|| -> Result<()> {
        if event.has_value("json.department") {
            if let Some(s) = event.get_string("json.department") {
                match url_decode(&s) {
                    Some(decoded) => {
                        event.set("zscaler_zia.firewall.department", json!(decoded))?
                    }
                    None => {
                        return Err(TransformError::ParseError {
                            path: "json.department".into(),
                            message: format!("cannot url-decode '{s}'"),
                        });
                    }
                }
            }
        }
        Ok(())
    })();

    // ignore_failure: true
    let _ = (|| -> Result<()> {
        if event.has_value("json.dept") {
            if let Some(s) = event.get_string("json.dept") {
                match url_decode(&s) {
                    Some(decoded) => event.set("zscaler_zia.firewall.dept", json!(decoded))?,
                    None => {
                        return Err(TransformError::ParseError {
                            path: "json.dept".into(),
                            message: format!("cannot url-decode '{s}'"),
                        });
                    }
                }
            }
        }
        Ok(())
    })();

    if event.has_value("json.destcountry") {
        event.rename(
            "json.destcountry",
            "zscaler_zia.firewall.destination.country",
        )?;
    }

    let _cond = { !event.has_value("destination.geo.country_iso_code") };
    if _cond {
        if let Some(v) = event
            .get("zscaler_zia.firewall.destination.country")
            .filter(|v| !painless_is_empty_value(v))
            .cloned()
        {
            event.set("destination.geo.country_iso_code", v)?;
        }
    }

    if event.has_value("json.deviceappversion") {
        event.rename(
            "json.deviceappversion",
            "zscaler_zia.firewall.device.appversion",
        )?;
    }

    if event.has_value("json.devicehostname") {
        event.rename(
            "json.devicehostname",
            "zscaler_zia.firewall.device.hostname",
        )?;
    }

    let _cond = { event.get_str("zscaler_zia.firewall.device.hostname") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("zscaler_zia.firewall.device.hostname") {
                map_strings(
                    event,
                    "zscaler_zia.firewall.device.hostname",
                    "host.name",
                    str::to_lowercase,
                )?;
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "lowercase")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "set_host_name_from_firewall_device_hostname",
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

    if event.has_value("json.devicemodel") {
        event.rename("json.devicemodel", "zscaler_zia.firewall.device.model")?;
    }

    if let Some(v) = event
        .get("zscaler_zia.firewall.device.model")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("device.model.identifier", v)?;
    }

    if event.has_value("json.devicename") {
        event.rename("json.devicename", "zscaler_zia.firewall.device.name")?;
    }

    if let Some(v) = event
        .get("zscaler_zia.firewall.device.name")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("host.hostname", v)?;
    }

    let _cond = { event.has_value("host.hostname") };
    if _cond {
        event.append_unique(
            "related.hosts",
            json!(
                event
                    .get("host.hostname")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    if event.has_value("json.deviceostype") {
        event.rename("json.deviceostype", "zscaler_zia.firewall.device.os.type")?;
    }

    let _cond = {
        event.has_value("zscaler_zia.firewall.device.os.type")
            && event.get_str("zscaler_zia.firewall.device.os.type") != Some("")
    };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            // The pipeline's script, run by the runtime's equivalent
            painless_exec_plan(
                event,
                compiled_painless!(
                    "46a160ede6344fc02aec3a457bc2e76fb66fb6ee1df3432e95e5d8878d1d6676",
                    r#"{"params":null,"known":[{"LiteralValueMap":{"source":"zscaler_zia.firewall.device.os.type","arms":[{"when":"iOS","target":"host.os.type","value":"ios"},{"when":"Android OS","target":"host.os.type","value":"android"},{"when":"Windows OS","target":"host.os.type","value":"windows"},{"when":"MAC OS","target":"host.os.type","value":"macos"},{"when":"Other OS","target":"host.os.type","value":"other"}]}}]}"#
                ),
            )?;
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "script")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "script_extract_device_os_type",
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
    }

    if event.has_value("json.deviceosversion") {
        event.rename(
            "json.deviceosversion",
            "zscaler_zia.firewall.device.os.version",
        )?;
    }

    if let Some(v) = event
        .get("zscaler_zia.firewall.device.os.version")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("host.os.version", v)?;
    }

    if event.has_value("json.deviceowner") {
        event.rename("json.deviceowner", "zscaler_zia.firewall.device.owner")?;
    }

    let _cond = { event.has_value("zscaler_zia.firewall.device.owner") };
    if _cond {
        event.append_unique(
            "related.user",
            json!(
                event
                    .get("zscaler_zia.firewall.device.owner")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    let _cond = { event.get_str("json.avgduration") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("json.avgduration") {
                if let Some(val) = event.get("json.avgduration") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "json.avgduration".into(),
                            message,
                        }
                    })?;
                    event.set("zscaler_zia.firewall.duration.average_duration", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_avgduration_to_long",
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
    }

    let _cond = { event.get_str("json.durationms") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("json.durationms") {
                if let Some(val) = event.get("json.durationms") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "json.durationms".into(),
                            message,
                        }
                    })?;
                    event.set("zscaler_zia.firewall.duration.milliseconds", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_durationms_to_long",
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
    }

    let _cond = { event.has_value("zscaler_zia.firewall.duration.milliseconds") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            // The pipeline's script, emitted as the runtime's equivalent
            scale_field(
                event,
                &ScaleField::new(
                    "zscaler_zia.firewall.duration.milliseconds",
                    "event.duration",
                    Factor::Long(1000000),
                ),
            );
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "script")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "script_duration_ms_to_ns",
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
    }

    let _cond = { event.get_str("json.duration") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("json.duration") {
                if let Some(val) = event.get("json.duration") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "json.duration".into(),
                            message,
                        }
                    })?;
                    event.set("zscaler_zia.firewall.duration.seconds", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_duration_to_long",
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
    }

    if event.has_value("json.eedone") {
        event.rename("json.eedone", "zscaler_zia.firewall.eedone")?;
    }

    let _cond =
        { event.has_value("json.epochtime") && event.get_str("json.epochtime") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if let Some(date_str) = event.get_as_string("json.epochtime") {
                match parse_date_out(&date_str, &["UNIX"], None, None) {
                    Some(parsed) => event.set("zscaler_zia.firewall.epochtime", parsed)?,
                    None => {
                        return Err(TransformError::ParseError {
                            path: "json.epochtime".into(),
                            message: format!("unable to parse date [{date_str}]"),
                        });
                    }
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "date")?;
            event.set("_ingest.on_failure_processor_tag", "date_epochtime")?;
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
    }

    if event.has_value("json.external_deviceid") {
        event.rename(
            "json.external_deviceid",
            "zscaler_zia.firewall.external_device_id",
        )?;
    }

    if event.has_value("json.flow_type") {
        event.rename("json.flow_type", "zscaler_zia.firewall.flow_type")?;
    }

    if event.has_value("json.forward_gateway_name") {
        event.rename(
            "json.forward_gateway_name",
            "zscaler_zia.firewall.forward_gateway_name",
        )?;
    }

    let _cond = { event.get_str("json.hour") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("json.hour") {
                if let Some(val) = event.get("json.hour") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "json.hour".into(),
                            message,
                        }
                    })?;
                    event.set("zscaler_zia.firewall.hour", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set("_ingest.on_failure_processor_tag", "convert_hour_to_long")?;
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
    }

    if event.has_value("json.ipcat") {
        event.rename("json.ipcat", "zscaler_zia.firewall.ip_category")?;
    }

    if event.has_value("json.proto") {
        event.rename("json.proto", "zscaler_zia.firewall.ip_protocol")?;
    }

    if let Some(v) = event
        .get("zscaler_zia.firewall.ip_protocol")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("network.transport", v)?;
    }

    if event.has_value("network.transport") {
        map_strings(
            event,
            "network.transport",
            "network.transport",
            str::to_lowercase,
        )?;
    }

    if event.has_value("json.ips_custom_signature") {
        event.rename(
            "json.ips_custom_signature",
            "zscaler_zia.firewall.ips.custom_signature",
        )?;
    }

    // ignore_failure: true
    let _ = (|| -> Result<()> {
        if event.has_value("json.ipsrulelabel") {
            if let Some(s) = event.get_string("json.ipsrulelabel") {
                match url_decode(&s) {
                    Some(decoded) => {
                        event.set("zscaler_zia.firewall.ips.rule_label", json!(decoded))?
                    }
                    None => {
                        return Err(TransformError::ParseError {
                            path: "json.ipsrulelabel".into(),
                            message: format!("cannot url-decode '{s}'"),
                        });
                    }
                }
            }
        }
        Ok(())
    })();

    let _cond = { event.has_value("zscaler_zia.firewall.ips.rule_label") };
    if _cond {
        event.append_unique(
            "rule.name",
            json!(
                event
                    .get("zscaler_zia.firewall.ips.rule_label")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    // ignore_failure: true
    let _ = (|| -> Result<()> {
        if event.has_value("json.location") {
            if let Some(s) = event.get_string("json.location") {
                match url_decode(&s) {
                    Some(decoded) => event.set("zscaler_zia.firewall.location", json!(decoded))?,
                    None => {
                        return Err(TransformError::ParseError {
                            path: "json.location".into(),
                            message: format!("cannot url-decode '{s}'"),
                        });
                    }
                }
            }
        }
        Ok(())
    })();

    // ignore_failure: true
    let _ = (|| -> Result<()> {
        if event.has_value("json.locationname") {
            if let Some(s) = event.get_string("json.locationname") {
                match url_decode(&s) {
                    Some(decoded) => {
                        event.set("zscaler_zia.firewall.location_name", json!(decoded))?
                    }
                    None => {
                        return Err(TransformError::ParseError {
                            path: "json.locationname".into(),
                            message: format!("cannot url-decode '{s}'"),
                        });
                    }
                }
            }
        }
        Ok(())
    })();

    // ignore_failure: true
    let _ = (|| -> Result<()> {
        if event.has_value("json.login") {
            if let Some(s) = event.get_string("json.login") {
                match url_decode(&s) {
                    Some(decoded) => event.set("json.login", json!(decoded))?,
                    None => {
                        return Err(TransformError::ParseError {
                            path: "json.login".into(),
                            message: format!("cannot url-decode '{s}'"),
                        });
                    }
                }
            }
        }
        Ok(())
    })();

    let _cond = {
        event.has_value("json.login")
            && event.get("json.login").is_some_and(|v| match v {
                serde_json::Value::Array(a) => a.iter().any(|x| x.as_str() == Some("@")),
                serde_json::Value::String(s) => s.contains("@"),
                _ => false,
            })
    };
    if _cond {
        if event.has_value("json.login") {
            event.rename("json.login", "zscaler_zia.firewall.login")?;
        }
    }

    let _cond = { event.get_str("json.minute") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("json.minute") {
                if let Some(val) = event.get("json.minute") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "json.minute".into(),
                            message,
                        }
                    })?;
                    event.set("zscaler_zia.firewall.minutes", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set("_ingest.on_failure_processor_tag", "convert_minute_to_long")?;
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
    }

    if event.has_value("json.month") {
        event.rename("json.month", "zscaler_zia.firewall.month")?;
    }

    let _cond = { event.get_str("json.month_of_year") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("json.month_of_year") {
                if let Some(val) = event.get("json.month_of_year") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "json.month_of_year".into(),
                            message,
                        }
                    })?;
                    event.set("zscaler_zia.firewall.month_of_year", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_month_of_year_to_long",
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
    }

    if event.has_value("json.dnat") {
        event.rename("json.dnat", "zscaler_zia.firewall.nat")?;
    }

    // ignore_failure: true
    let _ = (|| -> Result<()> {
        if event.has_value("json.dnatrulelabel") {
            if let Some(s) = event.get_string("json.dnatrulelabel") {
                match url_decode(&s) {
                    Some(decoded) => {
                        event.set("zscaler_zia.firewall.nat_rule_label", json!(decoded))?
                    }
                    None => {
                        return Err(TransformError::ParseError {
                            path: "json.dnatrulelabel".into(),
                            message: format!("cannot url-decode '{s}'"),
                        });
                    }
                }
            }
        }
        Ok(())
    })();

    let _cond = { event.has_value("zscaler_zia.firewall.nat_rule_label") };
    if _cond {
        event.append_unique(
            "rule.name",
            json!(
                event
                    .get("zscaler_zia.firewall.nat_rule_label")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    if event.has_value("json.nwapp") {
        event.rename("json.nwapp", "zscaler_zia.firewall.network.application")?;
    }

    if let Some(v) = event
        .get("zscaler_zia.firewall.network.application")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("network.application", v)?;
    }

    if event.has_value("network.application") {
        map_strings(
            event,
            "network.application",
            "network.application",
            str::to_lowercase,
        )?;
    }

    if event.has_value("json.nwsvc") {
        event.rename("json.nwsvc", "zscaler_zia.firewall.network.service")?;
    }

    if let Some(v) = event
        .get("zscaler_zia.firewall.network.service")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("network.protocol", v)?;
    }

    if event.has_value("network.protocol") {
        map_strings(
            event,
            "network.protocol",
            "network.protocol",
            str::to_lowercase,
        )?;
    }

    if event.has_value("json.ocsip") {
        event.rename(
            "json.ocsip",
            "zscaler_zia.firewall.obfuscated.client_source_ip",
        )?;
    }

    if event.has_value("json.odevicename") {
        event.rename(
            "json.odevicename",
            "zscaler_zia.firewall.obfuscated.device.name",
        )?;
    }

    if event.has_value("json.odeviceowner") {
        event.rename(
            "json.odeviceowner",
            "zscaler_zia.firewall.obfuscated.device.owner",
        )?;
    }

    if event.has_value("json.ofwd_gw_name") {
        event.rename(
            "json.ofwd_gw_name",
            "zscaler_zia.firewall.obfuscated.forward_gateway_name",
        )?;
    }

    if event.has_value("json.odevicehostname") {
        event.rename(
            "json.odevicehostname",
            "zscaler_zia.firewall.obfuscated.host_name",
        )?;
    }

    if event.has_value("json.oipcat") {
        event.rename("json.oipcat", "zscaler_zia.firewall.obfuscated.ip.category")?;
    }

    if event.has_value("json.oipsrulelabel") {
        event.rename(
            "json.oipsrulelabel",
            "zscaler_zia.firewall.obfuscated.ips_rule_label",
        )?;
    }

    if event.has_value("json.odnatlabel") {
        event.rename(
            "json.odnatlabel",
            "zscaler_zia.firewall.obfuscated.nat_label",
        )?;
    }

    if event.has_value("json.ordr_rulename") {
        event.rename(
            "json.ordr_rulename",
            "zscaler_zia.firewall.obfuscated.redirect_policy_name",
        )?;
    }

    if event.has_value("json.orulelabel") {
        event.rename(
            "json.orulelabel",
            "zscaler_zia.firewall.obfuscated.rule_label",
        )?;
    }

    if event.has_value("json.ozpa_app_seg_name") {
        event.rename(
            "json.ozpa_app_seg_name",
            "zscaler_zia.firewall.obfuscated.zpa_app_segment",
        )?;
    }

    let _cond = { event.get_str("json.outbytes") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("json.outbytes") {
                if let Some(val) = event.get("json.outbytes") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "json.outbytes".into(),
                            message,
                        }
                    })?;
                    event.set("zscaler_zia.firewall.out_bytes", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_outbytes_to_long",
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
    }

    if let Some(v) = event
        .get("zscaler_zia.firewall.out_bytes")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("source.bytes", v)?;
    }

    let _cond = {
        event.has_value("source.bytes")
            && event.has_value("destination.bytes")
            && !event.has_value("network.bytes")
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            // The pipeline's script, emitted as the runtime's equivalent
            sum_directions_into_existing(event, &["bytes"]);
            Ok(())
        })();
    }

    if event.has_value("json.recordid") {
        if let Some(val) = event.get("json.recordid") {
            let converted =
                convert_value(val, "string").map_err(|message| TransformError::ParseError {
                    path: "json.recordid".into(),
                    message,
                })?;
            event.set("zscaler_zia.firewall.record.id", converted)?;
        }
    }

    if let Some(v) = event
        .get("zscaler_zia.firewall.record.id")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("event.id", v)?;
    }

    // ignore_failure: true
    let _ = (|| -> Result<()> {
        if event.has_value("json.rdr_rulename") {
            if let Some(s) = event.get_string("json.rdr_rulename") {
                match url_decode(&s) {
                    Some(decoded) => {
                        event.set("zscaler_zia.firewall.redirect_policy_name", json!(decoded))?
                    }
                    None => {
                        return Err(TransformError::ParseError {
                            path: "json.rdr_rulename".into(),
                            message: format!("cannot url-decode '{s}'"),
                        });
                    }
                }
            }
        }
        Ok(())
    })();

    let _cond = { event.has_value("zscaler_zia.firewall.redirect_policy_name") };
    if _cond {
        event.append_unique(
            "rule.name",
            json!(
                event
                    .get("zscaler_zia.firewall.redirect_policy_name")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    // ignore_failure: true
    let _ = (|| -> Result<()> {
        if event.has_value("json.rule") {
            if let Some(s) = event.get_string("json.rule") {
                match url_decode(&s) {
                    Some(decoded) => event.set("zscaler_zia.firewall.rule", json!(decoded))?,
                    None => {
                        return Err(TransformError::ParseError {
                            path: "json.rule".into(),
                            message: format!("cannot url-decode '{s}'"),
                        });
                    }
                }
            }
        }
        Ok(())
    })();

    let _cond = { event.has_value("zscaler_zia.firewall.rule") };
    if _cond {
        event.append_unique(
            "rule.name",
            json!(
                event
                    .get("zscaler_zia.firewall.rule")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    // ignore_failure: true
    let _ = (|| -> Result<()> {
        if event.has_value("json.rulelabel") {
            if let Some(s) = event.get_string("json.rulelabel") {
                match url_decode(&s) {
                    Some(decoded) => {
                        event.set("zscaler_zia.firewall.rule_label", json!(decoded))?
                    }
                    None => {
                        return Err(TransformError::ParseError {
                            path: "json.rulelabel".into(),
                            message: format!("cannot url-decode '{s}'"),
                        });
                    }
                }
            }
        }
        Ok(())
    })();

    let _cond = { event.has_value("zscaler_zia.firewall.rule_label") };
    if _cond {
        event.append_unique(
            "rule.name",
            json!(
                event
                    .get("zscaler_zia.firewall.rule_label")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    let _cond = { event.get_str("json.second") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("json.second") {
                if let Some(val) = event.get("json.second") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "json.second".into(),
                            message,
                        }
                    })?;
                    event.set("zscaler_zia.firewall.second", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set("_ingest.on_failure_processor_tag", "convert_second_to_long")?;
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
    }

    let _cond = { event.get_str("json.sdip") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("json.sdip") {
                if let Some(val) = event.get("json.sdip") {
                    let converted =
                        convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                            path: "json.sdip".into(),
                            message,
                        })?;
                    event.set("zscaler_zia.firewall.server.destination.ip", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set("_ingest.on_failure_processor_tag", "convert_sdip_to_ip")?;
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
    }

    let _cond = { event.has_value("zscaler_zia.firewall.server.destination.ip") };
    if _cond {
        event.append_unique(
            "related.ip",
            json!(
                event
                    .get("zscaler_zia.firewall.server.destination.ip")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    let _cond = { event.get_str("json.sdport") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("json.sdport") {
                if let Some(val) = event.get("json.sdport") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "json.sdport".into(),
                            message,
                        }
                    })?;
                    event.set("zscaler_zia.firewall.server.destination.port", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set("_ingest.on_failure_processor_tag", "convert_sdport_to_long")?;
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
    }

    let _cond = { event.has_value("zscaler_zia.firewall.server.destination.port") };
    if _cond {
        event.append_unique(
            "destination.port",
            json!(
                event
                    .get("zscaler_zia.firewall.server.destination.port")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    let _cond = { event.get("destination.port").is_some_and(|v| v.is_array()) };
    if _cond {
        foreach_array(event, "destination.port", |event| {
            // on_failure: 1 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if event.has_value("_ingest._value") {
                    if let Some(val) = event.get("_ingest._value") {
                        let converted = convert_value(val, "long").map_err(|message| {
                            TransformError::ParseError {
                                path: "_ingest._value".into(),
                                message,
                            }
                        })?;
                        event.set("_ingest._value", converted)?;
                    }
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "convert")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "convert_destination_port_to_long",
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
            Ok(())
        })?;
    }

    let _cond = { event.get_str("json.ssip") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("json.ssip") {
                if let Some(val) = event.get("json.ssip") {
                    let converted =
                        convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                            path: "json.ssip".into(),
                            message,
                        })?;
                    event.set("zscaler_zia.firewall.server.source.ip", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set("_ingest.on_failure_processor_tag", "convert_ssip_to_ip")?;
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
    }

    let _cond = { event.has_value("zscaler_zia.firewall.server.source.ip") };
    if _cond {
        event.append_unique(
            "related.ip",
            json!(
                event
                    .get("zscaler_zia.firewall.server.source.ip")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    let _cond = { event.get_str("json.ssport") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("json.ssport") {
                if let Some(val) = event.get("json.ssport") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "json.ssport".into(),
                            message,
                        }
                    })?;
                    event.set("zscaler_zia.firewall.server.source.port", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set("_ingest.on_failure_processor_tag", "convert_ssport_to_long")?;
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
    }

    let _cond = { event.has_value("zscaler_zia.firewall.server.source.port") };
    if _cond {
        event.append_unique(
            "source.port",
            json!(
                event
                    .get("zscaler_zia.firewall.server.source.port")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    let _cond = { event.get("source.port").is_some_and(|v| v.is_array()) };
    if _cond {
        foreach_array(event, "source.port", |event| {
            // on_failure: 1 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if event.has_value("_ingest._value") {
                    if let Some(val) = event.get("_ingest._value") {
                        let converted = convert_value(val, "long").map_err(|message| {
                            TransformError::ParseError {
                                path: "_ingest._value".into(),
                                message,
                            }
                        })?;
                        event.set("_ingest._value", converted)?;
                    }
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "convert")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "convert_source_port_to_long",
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
            Ok(())
        })?;
    }

    let _cond = { event.get_str("json.numsessions") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("json.numsessions") {
                if let Some(val) = event.get("json.numsessions") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "json.numsessions".into(),
                            message,
                        }
                    })?;
                    event.set("zscaler_zia.firewall.session.count", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_numsessions_to_long",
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
    }

    if event.has_value("json.srcipcountry") {
        event.rename(
            "json.srcipcountry",
            "zscaler_zia.firewall.source_ip_country",
        )?;
    }

    if event.has_value("json.stateful") {
        event.rename("json.stateful", "zscaler_zia.firewall.stateful")?;
    }

    if event.has_value("json.threatcat") {
        event.rename("json.threatcat", "zscaler_zia.firewall.threat.category")?;
    }

    if event.has_value("json.threatname") {
        event.rename("json.threatname", "zscaler_zia.firewall.threat.name")?;
    }

    if event.has_value("json.threat_name") {
        event.rename("json.threat_name", "zscaler_zia.firewall.threat_name")?;
    }

    if event.has_value("json.tz") {
        event.rename("json.tz", "zscaler_zia.firewall.timezone")?;
    }

    if let Some(v) = event
        .get("zscaler_zia.firewall.timezone")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("event.timezone", v)?;
    }

    let _cond = { !event.has_value("event.timezone") };
    if _cond {
        event.set("event.timezone", json!("UTC"))?;
    }

    let _cond = { event.has_value("json.datetime") && event.get_str("json.datetime") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if let Some(date_str) = event.get_as_string("json.datetime") {
                match parse_date_out(
                    &date_str,
                    &[
                        "E MMM dd HH:mm:ss yyyy",
                        "E MMM  d HH:mm:ss yyyy",
                        "E MMM d HH:mm:ss yyyy",
                        "yyyy-MM-dd HH:mm:ss",
                    ],
                    event.get_str("event.timezone"),
                    None,
                ) {
                    Some(parsed) => event.set("zscaler_zia.firewall.time", parsed)?,
                    None => {
                        return Err(TransformError::ParseError {
                            path: "json.datetime".into(),
                            message: format!("unable to parse date [{date_str}]"),
                        });
                    }
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "date")?;
            event.set("_ingest.on_failure_processor_tag", "date_time")?;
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
    }

    if let Some(v) = event
        .get("zscaler_zia.firewall.time")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("@timestamp", v)?;
    }

    let _cond =
        { event.has_value("json.bypass_time") && event.get_str("json.bypass_time") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if let Some(date_str) = event.get_as_string("json.bypass_time") {
                match parse_date_out(
                    &date_str,
                    &[
                        "E MMM dd HH:mm:ss yyyy",
                        "E MMM  d HH:mm:ss yyyy",
                        "E MMM d HH:mm:ss yyyy",
                        "yyyy-MM-dd HH:mm:ss",
                    ],
                    event.get_str("event.timezone"),
                    None,
                ) {
                    Some(parsed) => event.set("zscaler_zia.firewall.bypassed.time", parsed)?,
                    None => {
                        return Err(TransformError::ParseError {
                            path: "json.bypass_time".into(),
                            message: format!("unable to parse date [{date_str}]"),
                        });
                    }
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "date")?;
            event.set("_ingest.on_failure_processor_tag", "date_bypass_time")?;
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
    }

    *ran_to_end = true;
    Ok(TransformResult::Continue)
}

fn steps_2(event: &mut dfe_runtime::Event, ran_to_end: &mut bool) -> Result<TransformResult> {
    let _cond = { event.has_value("json.tsip") && event.get_str("json.tsip") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("json.tsip") {
                if let Some(val) = event.get("json.tsip") {
                    let converted =
                        convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                            path: "json.tsip".into(),
                            message,
                        })?;
                    event.set("zscaler_zia.firewall.tunnel.ip", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set("_ingest.on_failure_processor_tag", "convert_tsip_to_ip")?;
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
    }

    if let Some(v) = event
        .get("zscaler_zia.firewall.tunnel.ip")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("source.nat.ip", v)?;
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

    let _cond = { event.has_value("zscaler_zia.firewall.tunnel.ip") };
    if _cond {
        event.append_unique(
            "related.ip",
            json!(
                event
                    .get("zscaler_zia.firewall.tunnel.ip")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    if event.has_value("json.tuntype") {
        event.rename("json.tuntype", "zscaler_zia.firewall.tunnel.type")?;
    }

    // ignore_failure: true
    let _ = (|| -> Result<()> {
        if event.has_value("json.user") {
            if let Some(s) = event.get_string("json.user") {
                match url_decode(&s) {
                    Some(decoded) => event.set("json.user", json!(decoded))?,
                    None => {
                        return Err(TransformError::ParseError {
                            path: "json.user".into(),
                            message: format!("cannot url-decode '{s}'"),
                        });
                    }
                }
            }
        }
        Ok(())
    })();

    let _cond = {
        event.has_value("json.user")
            && event.get("json.user").is_some_and(|v| match v {
                serde_json::Value::Array(a) => a.iter().any(|x| x.as_str() == Some("@")),
                serde_json::Value::String(s) => s.contains("@"),
                _ => false,
            })
    };
    if _cond {
        if event.has_value("json.user") {
            event.rename("json.user", "zscaler_zia.firewall.user")?;
        }
    }

    if let Some(v) = event
        .get("zscaler_zia.firewall.user")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("user.email", v)?;
    }

    let _cond = { event.has_value("user.email") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("user.email") {
                if let Some(input) = event.get_string("user.email") {
                    if !cached_dissect!("%{user.name}@%{user.domain}", "")
                        .extract_into(&input, event)?
                    {
                        return Err(TransformError::ParseError {
                            path: "user.email".into(),
                            message: "dissect pattern did not match".into(),
                        });
                    }
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "dissect")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "create_user_name_and_user_domain",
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

    let _cond = { event.has_value("user.name") };
    if _cond {
        event.append_unique(
            "related.user",
            json!(
                event
                    .get("user.name")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    let _cond = { event.has_value("user.email") };
    if _cond {
        event.append_unique(
            "related.user",
            json!(
                event
                    .get("user.email")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    let _cond = { event.get_str("json.year") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("json.year") {
                if let Some(val) = event.get("json.year") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "json.year".into(),
                            message,
                        }
                    })?;
                    event.set("zscaler_zia.firewall.year", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set("_ingest.on_failure_processor_tag", "convert_year_to_long")?;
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
    }

    if event.has_value("json.ztunnelversion") {
        event.rename(
            "json.ztunnelversion",
            "zscaler_zia.firewall.z_tunnel_version",
        )?;
    }

    if event.has_value("json.zpa_app_seg_name") {
        event.rename(
            "json.zpa_app_seg_name",
            "zscaler_zia.firewall.zpa_app_segment",
        )?;
    }

    let _cond = {
        !event.has_value("tags")
            || !(event.get("tags").is_some_and(|v| match v {
                serde_json::Value::Array(a) => a
                    .iter()
                    .any(|x| x.as_str() == Some("preserve_duplicate_custom_fields")),
                serde_json::Value::String(s) => s.contains("preserve_duplicate_custom_fields"),
                _ => false,
            }))
    };
    if _cond {
        event.remove("zscaler_zia.firewall.action");
        event.remove("zscaler_zia.firewall.bytes_in");
        event.remove("zscaler_zia.firewall.client.destination.port");
        event.remove("zscaler_zia.firewall.client.domain");
        event.remove("zscaler_zia.firewall.client.source.port");
        event.remove("zscaler_zia.firewall.destination.country");
        event.remove("zscaler_zia.firewall.device.hostname");
        event.remove("zscaler_zia.firewall.device.model");
        event.remove("zscaler_zia.firewall.device.name");
        event.remove("zscaler_zia.firewall.device.os.version");
        event.remove("zscaler_zia.firewall.duration.milliseconds");
        event.remove("zscaler_zia.firewall.ip_protocol");
        event.remove("zscaler_zia.firewall.ips.rule_label");
        event.remove("zscaler_zia.firewall.nat_rule_label");
        event.remove("zscaler_zia.firewall.network.application");
        event.remove("zscaler_zia.firewall.network.service");
        event.remove("zscaler_zia.firewall.out_bytes");
        event.remove("zscaler_zia.firewall.record.id");
        event.remove("zscaler_zia.firewall.redirect_policy_name");
        event.remove("zscaler_zia.firewall.rule");
        event.remove("zscaler_zia.firewall.rule_label");
        event.remove("zscaler_zia.firewall.server.destination.port");
        event.remove("zscaler_zia.firewall.server.source.port");
        event.remove("zscaler_zia.firewall.time");
        event.remove("zscaler_zia.firewall.user");
    }

    event.remove("json");
    event.remove("_conf");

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

    let _cond = { event.has_value("error.message") };
    if _cond {
        event.set("event.kind", json!("pipeline_error"))?;
    }

    let _cond = { event.has_value("error.message") };
    if _cond {
        event.append_unique("tags", json!("preserve_original_event"))?;
    }

    *ran_to_end = true;
    Ok(TransformResult::Continue)
}
