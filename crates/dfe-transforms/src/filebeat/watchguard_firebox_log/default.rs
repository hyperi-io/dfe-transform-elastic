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
            event.set("ecs.version", json!("8.17.0"))?;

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

            let _cond = {
                event.has_value("event.original") && event.get_str("event.original") != Some("")
            };
            if _cond {
                if let Some(input) = event.get_string("event.original") {
                    // Grok pattern: ^<%{POSINT:log.syslog.priority:long}>%{SYSLOGTIMESTAMP:watchguard_firebox.log.syslog_timestamp} (?P<log_syslog_hostname>(?:\\b(?:[0-9A-Za-z][0-9A-Za-z\\-\\_]{0,62})(?:\\.(?:[0-9A-Za-z][0-9A-Za-z\\-\\_]{0,62}))*(\\.?|\\b)))(?: %{WORD:watchguard_firebox.log.serial_number})?(?: (?P<watchguard_firebox_log_member_info>(?:\\b(?:[0-9A-Za-z][0-9A-Za-z\\-\\_]{0,62})(?:\\.(?:[0-9A-Za-z][0-9A-Za-z\\-\\_]{0,62}))*(\\.?|\\b))))?(?: \\(%{TIMESTAMP_ISO8601:watchguard_firebox.log.timestamp}\\))? %{PROG:log.syslog.appname}(?:\\[%{POSINT:log.syslog.procid}\\])?: %{GREEDYDATA:watchguard_firebox.log.body}$
                    if !cached_grok_mapped!("^<%{POSINT:log.syslog.priority:long}>%{SYSLOGTIMESTAMP:watchguard_firebox.log.syslog_timestamp} (?P<log_syslog_hostname>(?:\\b(?:[0-9A-Za-z][0-9A-Za-z\\-\\_]{0,62})(?:\\.(?:[0-9A-Za-z][0-9A-Za-z\\-\\_]{0,62}))*(\\.?|\\b)))(?: %{WORD:watchguard_firebox.log.serial_number})?(?: (?P<watchguard_firebox_log_member_info>(?:\\b(?:[0-9A-Za-z][0-9A-Za-z\\-\\_]{0,62})(?:\\.(?:[0-9A-Za-z][0-9A-Za-z\\-\\_]{0,62}))*(\\.?|\\b))))?(?: \\(%{TIMESTAMP_ISO8601:watchguard_firebox.log.timestamp}\\))? %{PROG:log.syslog.appname}(?:\\[%{POSINT:log.syslog.procid}\\])?: %{GREEDYDATA:watchguard_firebox.log.body}$", [("log_syslog_hostname", "log.syslog.hostname"), ("watchguard_firebox_log_member_info", "watchguard_firebox.log.member_info")]).extract_into(&input, event)? {
                        return Err(TransformError::GrokNoMatch { value: input });
                    }
                }
            }

            event.set("observer.vendor", json!("WatchGuard"))?;

            event.set("observer.product", json!("Firebox"))?;

            event.set("observer.type", json!("firewall"))?;

            if let Some(v) = event
                .get("watchguard_firebox.log.serial_number")
                .filter(|v| !painless_is_empty_value(v))
                .cloned()
            {
                event.set("observer.serial_number", v)?;
            }

            if let Some(v) = event
                .get("log.syslog.hostname")
                .filter(|v| !painless_is_empty_value(v))
                .cloned()
            {
                event.set("observer.hostname", v)?;
            }

            let _cond = { event.has_value("log.syslog.hostname") };
            if _cond {
                event.append_unique(
                    "related.hosts",
                    json!(
                        event
                            .get("log.syslog.hostname")
                            .map_or_else(String::new, template_to_string)
                    ),
                )?;
            }

            if event.has_value("_conf.tz_offset") {
                event.rename("_conf.tz_offset", "event.timezone")?;
            }

            let _cond = { !event.has_value("event.timezone") };
            if _cond {
                event.set("event.timezone", json!("UTC"))?;
            }

            let _cond = {
                event.has_value("watchguard_firebox.log.syslog_timestamp")
                    && event.get_str("watchguard_firebox.log.syslog_timestamp") != Some("")
            };
            if _cond {
                // on_failure: 1 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if let Some(date_str) =
                        event.get_as_string("watchguard_firebox.log.syslog_timestamp")
                    {
                        match parse_date_out(
                            &date_str,
                            &["MMM d HH:mm:ss", "MMM dd HH:mm:ss", "MMM  d HH:mm:ss"],
                            event.get_str("event.timezone"),
                            None,
                        ) {
                            Some(parsed) => {
                                event.set("watchguard_firebox.log.syslog_timestamp", parsed)?
                            }
                            None => {
                                return Err(TransformError::ParseError {
                                    path: "watchguard_firebox.log.syslog_timestamp".into(),
                                    message: format!("unable to parse date [{date_str}]"),
                                });
                            }
                        }
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "date")?;
                    event.set("_ingest.on_failure_processor_tag", "date_set_syslog_time")?;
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
                .get("watchguard_firebox.log.syslog_timestamp")
                .filter(|v| !painless_is_empty_value(v))
                .cloned()
            {
                event.set("@timestamp", v)?;
            }

            let _cond = {
                event.has_value("watchguard_firebox.log.timestamp")
                    && event.get_str("watchguard_firebox.log.timestamp") != Some("")
            };
            if _cond {
                // on_failure: 1 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if let Some(date_str) = event.get_as_string("watchguard_firebox.log.timestamp")
                    {
                        match parse_date_out(&date_str, &["ISO8601"], None, None) {
                            Some(parsed) => {
                                event.set("watchguard_firebox.log.timestamp", parsed)?
                            }
                            None => {
                                return Err(TransformError::ParseError {
                                    path: "watchguard_firebox.log.timestamp".into(),
                                    message: format!("unable to parse date [{date_str}]"),
                                });
                            }
                        }
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "date")?;
                    event.set("_ingest.on_failure_processor_tag", "date_set_timestamp")?;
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
                event.has_value("watchguard_firebox.log.body")
                    && event.get_str("watchguard_firebox.log.body") != Some("")
            };
            if _cond {
                // ignore_failure: true
                let _ = (|| -> Result<()> {
                    if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                        cached_dissect!("msg_id=\"%{watchguard_firebox.log.msg_id}\" %{watchguard_firebox.log.body}", "").extract_into(&input, event)?;
                    }
                    Ok(())
                })();
            }

            let _cond = { !event.has_value("watchguard_firebox.log.msg_id") };
            if _cond {
                if let Some(v) = event.get("watchguard_firebox.log.body").cloned() {
                    event.set("message", v)?;
                }
            }

            // ignore_failure: true
            let _ = (|| -> Result<()> {
                // The pipeline's script, run by the runtime's equivalent
                painless_exec_plan_params(
                    event,
                    compiled_painless!(
                        "2ae02c77b9af6ee9b81130b2b8c93addcbffc1de73b81eb45e88c531e0b77bda",
                        r#"{"params":{"LookupMerge":{"literals":{"statements":[{"If":{"test":[[{"Compare":{"path":"watchguard_firebox.log.msg_id","wanted":"Null","negated":false,"lowered":false}}],["Never"]],"then":["Return"],"alt":[]}}],"whole":false},"keys":[["watchguard_firebox.log.msg_id","None"]],"fallback":null,"target":"event","routes":[["log_type",{"Under":"watchguard_firebox.log"}]],"absent":[]}},"known":[]}"#
                    ),
                    cached_params!(
                        "{\"3000-0148\":{\"category\":[\"network\"],\"type\":[\"connection\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"3000-0149\":{\"category\":[\"network\"],\"type\":[\"connection\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"3000-0150\":{\"category\":[\"intrusion_detection\"],\"type\":[\"denied\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"3000-0151\":{\"category\":[\"network\"],\"type\":[\"end\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"3000-0173\":{\"category\":[\"network\",\"intrusion_detection\"],\"type\":[\"denied\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"3000-0175\":{\"category\":[\"web\"],\"type\":[\"error\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"3000-0176\":{\"category\":[\"web\"],\"type\":[\"access\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1AFF-0001\":{\"category\":[\"web\"],\"type\":[\"error\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1AFF-0002\":{\"category\":[\"web\"],\"type\":[\"error\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1AFF-0003\":{\"category\":[\"web\"],\"type\":[\"error\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1AFF-0004\":{\"category\":[\"web\"],\"type\":[\"error\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1AFF-0005\":{\"category\":[\"web\"],\"type\":[\"error\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1AFF-0006\":{\"category\":[\"web\"],\"type\":[\"error\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1AFF-0007\":{\"category\":[\"web\"],\"type\":[\"error\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1AFF-0008\":{\"category\":[\"web\"],\"type\":[\"error\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1AFF-0009\":{\"category\":[\"web\"],\"type\":[\"error\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1AFF-000A\":{\"category\":[\"web\"],\"type\":[\"error\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1AFF-000B\":{\"category\":[\"web\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1AFF-000C\":{\"category\":[\"web\"],\"type\":[\"error\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1AFF-000D\":{\"category\":[\"web\"],\"type\":[\"error\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1AFF-000E\":{\"category\":[\"web\"],\"type\":[\"error\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1AFF-000F\":{\"category\":[\"web\"],\"type\":[\"error\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1AFF-0010\":{\"category\":[\"web\"],\"type\":[\"error\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1AFF-0011\":{\"category\":[\"web\"],\"type\":[\"error\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1AFF-0012\":{\"category\":[\"web\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1AFF-0013\":{\"category\":[\"web\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1AFF-0016\":{\"category\":[\"web\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1AFF-0018\":{\"category\":[\"web\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1AFF-0019\":{\"category\":[\"web\"],\"type\":[\"error\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1AFF-001A\":{\"category\":[\"web\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1AFF-001B\":{\"category\":[\"web\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1AFF-001C\":{\"category\":[\"web\"],\"type\":[\"error\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1AFF-001D\":{\"category\":[\"web\"],\"type\":[\"error\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1AFF-001E\":{\"category\":[\"web\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1AFF-001F\":{\"category\":[\"web\"],\"type\":[\"error\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1AFF-0020\":{\"category\":[\"web\"],\"type\":[\"error\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1AFF-0021\":{\"category\":[\"web\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1AFF-0022\":{\"category\":[\"web\"],\"type\":[\"error\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1AFF-0023\":{\"category\":[\"web\"],\"type\":[\"error\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1AFF-0024\":{\"category\":[\"web\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1AFF-0025\":{\"category\":[\"web\",\"intrusion_detection\"],\"type\":[\"error\",\"denied\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1AFF-0026\":{\"category\":[\"web\",\"intrusion_detection\"],\"type\":[\"error\",\"denied\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1AFF-0028\":{\"category\":[\"web\",\"malware\"],\"type\":[\"info\",\"error\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1AFF-0029\":{\"category\":[\"web\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1AFF-002B\":{\"category\":[\"web\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1AFF-002C\":{\"category\":[\"web\"],\"type\":[\"error\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1AFF-002D\":{\"category\":[\"web\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1AFF-002E\":{\"category\":[\"web\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1AFF-002F\":{\"category\":[\"web\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1AFF-0030\":{\"category\":[\"web\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1AFF-0031\":{\"category\":[\"web\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1AFF-0032\":{\"category\":[\"web\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1AFF-0033\":{\"category\":[\"web\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1AFF-0034\":{\"category\":[\"threat\",\"intrusion_detection\"],\"type\":[\"indicator\",\"denied\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1AFF-0036\":{\"category\":[\"web\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1AFF-0037\":{\"category\":[\"web\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1AFF-0038\":{\"category\":[\"web\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1AFF-0039\":{\"category\":[\"web\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1AFF-003A\":{\"category\":[\"web\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1AFF-003B\":{\"category\":[\"web\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1AFF-0040\":{\"category\":[\"web\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1AFF-0041\":{\"category\":[\"web\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1BFF-0000\":{\"category\":[\"email\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1BFF-0001\":{\"category\":[\"email\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1BFF-0002\":{\"category\":[\"email\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1BFF-0003\":{\"category\":[\"email\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1BFF-0004\":{\"category\":[\"email\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1BFF-0005\":{\"category\":[\"email\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1BFF-0006\":{\"category\":[\"email\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1BFF-0007\":{\"category\":[\"email\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1BFF-000A\":{\"category\":[\"email\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1BFF-000C\":{\"category\":[\"email\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1BFF-000E\":{\"category\":[\"email\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1BFF-000F\":{\"category\":[\"email\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1BFF-0010\":{\"category\":[\"email\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1BFF-0011\":{\"category\":[\"email\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1BFF-0013\":{\"category\":[\"email\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1BFF-0014\":{\"category\":[\"email\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1BFF-0015\":{\"category\":[\"email\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1BFF-0016\":{\"category\":[\"email\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1BFF-0017\":{\"category\":[\"email\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1BFF-0018\":{\"category\":[\"email\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1BFF-0019\":{\"category\":[\"email\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1BFF-001A\":{\"category\":[\"email\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1BFF-001B\":{\"category\":[\"email\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1BFF-001C\":{\"category\":[\"email\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1BFF-001D\":{\"category\":[\"email\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1BFF-001E\":{\"category\":[\"email\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1BFF-001F\":{\"category\":[\"email\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1BFF-0021\":{\"category\":[\"email\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1BFF-0022\":{\"category\":[\"email\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1BFF-0023\":{\"category\":[\"email\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1BFF-0024\":{\"category\":[\"email\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1BFF-0025\":{\"category\":[\"email\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1BFF-0026\":{\"category\":[\"email\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1BFF-0027\":{\"category\":[\"email\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1BFF-0028\":{\"category\":[\"email\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1BFF-002A\":{\"category\":[\"email\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1BFF-002B\":{\"category\":[\"email\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1BFF-002C\":{\"category\":[\"email\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1BFF-002D\":{\"category\":[\"email\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1BFF-0032\":{\"category\":[\"email\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1CFF-0000\":{\"category\":[\"web\",\"authentication\",\"network\"],\"type\":[\"error\",\"denied\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1CFF-0001\":{\"category\":[\"web\",\"authentication\",\"network\"],\"type\":[\"error\",\"denied\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1CFF-0002\":{\"category\":[\"web\",\"file\",\"network\"],\"type\":[\"error\",\"denied\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1CFF-0003\":{\"category\":[\"web\",\"network\"],\"type\":[\"error\",\"denied\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1CFF-0004\":{\"category\":[\"web\",\"authentication\",\"network\"],\"type\":[\"error\",\"denied\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1CFF-0005\":{\"category\":[\"web\",\"network\"],\"type\":[\"error\",\"denied\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1CFF-0006\":{\"category\":[\"web\",\"file\",\"network\"],\"type\":[\"error\",\"denied\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1CFF-0007\":{\"category\":[\"web\",\"file\",\"network\"],\"type\":[\"error\",\"denied\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1CFF-0008\":{\"category\":[\"web\",\"network\"],\"type\":[\"error\",\"denied\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1CFF-0009\":{\"category\":[\"web\",\"network\"],\"type\":[\"error\",\"denied\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1CFF-000C\":{\"category\":[\"web\",\"network\"],\"type\":[\"allowed\",\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1CFF-000D\":{\"category\":[\"web\",\"intrusion_detection\"],\"type\":[\"error\",\"denied\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1CFF-000E\":{\"category\":[\"web\",\"malware\",\"network\"],\"type\":[\"error\",\"denied\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1CFF-000F\":{\"category\":[\"web\",\"network\"],\"type\":[\"error\",\"denied\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1CFF-0010\":{\"category\":[\"web\",\"network\"],\"type\":[\"error\",\"denied\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1CFF-0011\":{\"category\":[\"web\",\"network\"],\"type\":[\"error\",\"denied\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1CFF-0012\":{\"category\":[\"web\",\"network\"],\"type\":[\"allowed\",\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1CFF-0013\":{\"category\":[\"web\",\"network\"],\"type\":[\"allowed\",\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1CFF-0014\":{\"category\":[\"web\",\"network\"],\"type\":[\"allowed\",\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1CFF-0015\":{\"category\":[\"web\",\"malware\",\"network\"],\"type\":[\"error\",\"denied\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1CFF-0017\":{\"category\":[\"web\",\"network\"],\"type\":[\"allowed\",\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1CFF-0018\":{\"category\":[\"web\",\"network\"],\"type\":[\"allowed\",\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1CFF-0019\":{\"category\":[\"web\",\"intrusion_detection\"],\"type\":[\"error\",\"denied\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1DFF-0000\":{\"category\":[\"network\"],\"type\":[\"denied\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1DFF-0001\":{\"category\":[\"network\"],\"type\":[\"denied\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1DFF-0002\":{\"category\":[\"network\"],\"type\":[\"denied\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1DFF-0003\":{\"category\":[\"network\"],\"type\":[\"denied\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1DFF-0004\":{\"category\":[\"network\"],\"type\":[\"denied\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1DFF-0005\":{\"category\":[\"network\"],\"type\":[\"denied\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1DFF-0006\":{\"category\":[\"network\"],\"type\":[\"denied\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1DFF-0007\":{\"category\":[\"network\"],\"type\":[\"denied\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1DFF-0008\":{\"category\":[\"network\"],\"type\":[\"denied\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1DFF-0009\":{\"category\":[\"network\"],\"type\":[\"denied\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1DFF-000A\":{\"category\":[\"network\"],\"type\":[\"denied\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1DFF-000C\":{\"category\":[\"network\"],\"type\":[\"denied\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1DFF-000E\":{\"category\":[\"network\"],\"type\":[\"denied\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1DFF-000F\":{\"category\":[\"network\"],\"type\":[\"info\",\"allowed\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"1DFF-0010\":{\"category\":[\"network\"],\"type\":[\"denied\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"1DFF-0012\":{\"category\":[\"network\"],\"type\":[\"info\",\"allowed\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"21FF-0000\":{\"category\":[\"network\"],\"type\":[\"denied\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"21FF-0001\":{\"category\":[\"network\",\"authentication\"],\"type\":[\"denied\",\"start\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"21FF-0002\":{\"category\":[\"network\"],\"type\":[\"denied\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"21FF-0005\":{\"category\":[\"network\"],\"type\":[\"info\",\"allowed\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"21FF-0006\":{\"category\":[\"network\"],\"type\":[\"info\",\"allowed\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"21FF-0007\":{\"category\":[\"network\"],\"type\":[\"info\",\"allowed\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"21FF-0009\":{\"category\":[\"network\"],\"type\":[\"denied\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"21FF-000A\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"21FF-000C\":{\"category\":[\"network\",\"intrusion_detection\"],\"type\":[\"denied\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"21FF-000F\":{\"category\":[\"network\",\"malware\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"21FF-0010\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"21FF-0012\":{\"category\":[\"network\"],\"type\":[\"denied\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"21FF-0014\":{\"category\":[\"network\"],\"type\":[\"info\",\"allowed\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"21FF-0015\":{\"category\":[\"network\"],\"type\":[\"info\",\"allowed\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"21FF-0016\":{\"category\":[\"network\"],\"type\":[\"info\",\"allowed\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"21FF-0017\":{\"category\":[\"network\"],\"type\":[\"info\",\"allowed\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"21FF-0018\":{\"category\":[\"network\"],\"type\":[\"info\",\"allowed\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"21FF-001A\":{\"category\":[\"network\"],\"type\":[\"info\",\"allowed\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"21FF-001B\":{\"category\":[\"network\"],\"type\":[\"info\",\"allowed\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"21FF-001C\":{\"category\":[\"network\"],\"type\":[\"info\",\"allowed\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"21FF-001D\":{\"category\":[\"network\"],\"type\":[\"info\",\"allowed\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"21FF-001E\":{\"category\":[\"network\"],\"type\":[\"info\",\"allowed\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"21FF-001F\":{\"category\":[\"network\",\"malware\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"21FF-0021\":{\"category\":[\"network\",\"file\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"21FF-0022\":{\"category\":[\"network\",\"file\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"22FF-0000\":{\"category\":[\"network\"],\"type\":[\"start\",\"connection\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"22FF-0001\":{\"category\":[\"network\"],\"type\":[\"end\",\"connection\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"22FF-0005\":{\"category\":[\"file\"],\"type\":[\"access\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"22FF-0006\":{\"category\":[\"file\"],\"type\":[\"access\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"22FF-0008\":{\"category\":[\"malware\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"22FF-0009\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"22FF-000A\":{\"category\":[\"malware\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"22FF-000C\":{\"category\":[\"file\"],\"type\":[\"info\",\"access\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"22FF-000D\":{\"category\":[\"file\"],\"type\":[\"info\",\"access\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"22FF-000E\":{\"category\":[\"email\",\"threat\"],\"type\":[\"info\",\"indicator\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"22FF-000F\":{\"category\":[\"email\",\"threat\"],\"type\":[\"info\",\"indicator\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"22FF-0010\":{\"category\":[\"email\",\"threat\"],\"type\":[\"info\",\"indicator\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"22FF-0012\":{\"category\":[\"email\",\"threat\"],\"type\":[\"info\",\"indicator\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"22FF-0013\":{\"category\":[\"email\",\"threat\"],\"type\":[\"info\",\"indicator\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"22FF-0014\":{\"category\":[\"email\",\"threat\"],\"type\":[\"info\",\"indicator\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"22FF-0015\":{\"category\":[\"file\"],\"type\":[\"info\",\"access\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"22FF-0016\":{\"category\":[\"file\"],\"type\":[\"info\",\"access\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"22FF-0017\":{\"category\":[\"network\"],\"type\":[\"denied\",\"protocol\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"22FF-0018\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"22FF-001B\":{\"category\":[\"email\",\"threat\"],\"type\":[\"info\",\"indicator\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"28FF-0000\":{\"category\":[\"network\"],\"type\":[\"end\",\"connection\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"28FF-0004\":{\"category\":[\"network\"],\"type\":[\"start\",\"connection\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"28FF-0005\":{\"category\":[\"network\"],\"type\":[\"denied\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"28FF-0006\":{\"category\":[\"network\"],\"type\":[\"info\",\"allowed\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"28FF-0008\":{\"category\":[\"intrusion_detection\",\"network\"],\"type\":[\"info\",\"denied\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"28FF-0009\":{\"category\":[\"intrusion_detection\",\"network\"],\"type\":[\"info\",\"denied\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"2AFF-0000\":{\"category\":[\"network\"],\"type\":[\"end\",\"connection\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"2AFF-0001\":{\"category\":[\"network\"],\"type\":[\"start\",\"connection\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"2AFF-0002\":{\"category\":[\"network\"],\"type\":[\"denied\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"2AFF-0003\":{\"category\":[\"network\"],\"type\":[\"info\",\"allowed\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"2AFF-0006\":{\"category\":[\"intrusion_detection\",\"network\"],\"type\":[\"info\",\"denied\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"2AFF-0007\":{\"category\":[\"intrusion_detection\",\"network\"],\"type\":[\"info\",\"denied\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"2CFF-0000\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"2CFF-0001\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"2CFF-0002\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"2CFF-0003\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"2CFF-0005\":{\"category\":[\"intrusion_detection\",\"network\"],\"type\":[\"info\",\"denied\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"2CFF-0006\":{\"category\":[\"network\"],\"type\":[\"denied\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"2CFF-0007\":{\"category\":[\"network\"],\"type\":[\"denied\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"2CFF-0008\":{\"category\":[\"network\"],\"type\":[\"end\",\"connection\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"2CFF-0009\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"2CFF-000A\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"2DFF-0000\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"2DFF-0001\":{\"category\":[\"intrusion_detection\",\"network\"],\"type\":[\"info\",\"denied\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"2DFF-0004\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"2DFF-0005\":{\"category\":[\"network\"],\"type\":[\"allowed\",\"info\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"2DFF-0006\":{\"category\":[\"network\"],\"type\":[\"info\",\"allowed\"],\"outcome\":\"success\",\"log_type\":\"traffic\"},\"2DFF-0007\":{\"category\":[\"network\"],\"type\":[\"denied\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"traffic\"},\"3000-0006\":{\"category\":[\"configuration\"],\"type\":[\"change\",\"info\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"3000-0007\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"3000-0027\":{\"category\":[\"network\"],\"type\":[\"start\",\"info\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"3000-0028\":{\"category\":[\"network\"],\"type\":[\"end\",\"info\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"3000-0029\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"3000-002A\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"3000-003A\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"3000-003C\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"3000-0040\":{\"category\":[\"network\"],\"type\":[\"end\",\"info\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"3000-0065\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"3000-012D\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"3000-012E\":{\"category\":[\"intrusion_detection\",\"threat\"],\"type\":[\"indicator\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0900-0001\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0900-0002\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0900-0006\":{\"category\":[\"network\"],\"type\":[\"start\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"0900-0007\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"1600-0005\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"3100-0003\":{\"category\":[\"network\"],\"type\":[\"start\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"3100-0004\":{\"category\":[\"network\"],\"type\":[\"start\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"3100-000F\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"3100-0030\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"3100-0031\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"3100-0034\":{\"category\":[\"configuration\"],\"type\":[\"change\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"3100-0035\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"3100-0036\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"3100-0037\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"3100-0038\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"3100-003D\":{\"category\":[\"configuration\"],\"type\":[\"change\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"3100-004F\":{\"category\":[\"configuration\"],\"type\":[\"change\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"3100-0050\":{\"category\":[\"network\"],\"type\":[\"start\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"3100-0051\":{\"category\":[\"network\"],\"type\":[\"end\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"3100-0057\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"3100-0058\":{\"category\":[\"configuration\"],\"type\":[\"change\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"3100-0059\":{\"category\":[\"configuration\"],\"type\":[\"change\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"3100-005A\":{\"category\":[\"configuration\"],\"type\":[\"change\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"3100-005B\":{\"category\":[\"configuration\"],\"type\":[\"change\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"3100-005C\":{\"category\":[\"configuration\"],\"type\":[\"change\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"3100-005D\":{\"category\":[\"configuration\"],\"type\":[\"change\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"3100-005E\":{\"category\":[\"configuration\"],\"type\":[\"change\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"3100-0070\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"3100-0075\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"3113-0001\":{\"category\":[\"network\"],\"type\":[\"end\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"4500-0001\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"5A00-0001\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"5A00-0002\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"5A00-0003\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"5A00-0004\":{\"category\":[\"network\"],\"type\":[\"start\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"5A00-0005\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"5A00-0006\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"5A00-0007\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"5A00-0008\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"5A00-0009\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"5A00-000A\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"5A00-000B\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"5A00-000C\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"5A00-000D\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"5501-000C\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"5501-000D\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"5501-0010\":{\"category\":[\"configuration\"],\"type\":[\"change\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"5501-0014\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"5501-0015\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"5501-0017\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"5501-0018\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"5501-001B\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"5501-001C\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"3A00-0002\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"3A00-0004\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"3A00-0005\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"3A00-0006\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"3A00-0007\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"3A00-0008\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"3A00-000A\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"3A00-000B\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"3A00-000C\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"3800-0002\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"3800-0003\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"3800-0004\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"3800-025C\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"3800-0264\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"3B00-0001\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"3B00-0002\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"0200-0001\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0200-0002\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0202-0001\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0203-0002\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0203-0003\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0203-0004\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0203-0005\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0203-0006\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0203-0007\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0203-0008\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0203-0009\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0203-000A\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0203-000B\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0203-000C\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0203-000D\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0203-000E\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0203-000F\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0203-0010\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0203-0011\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0203-0012\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0203-0013\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0203-0014\":{\"category\":[\"network\",\"session\"],\"type\":[\"start\",\"info\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"0203-0015\":{\"category\":[\"network\",\"session\"],\"type\":[\"start\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0203-0016\":{\"category\":[\"network\",\"session\"],\"type\":[\"end\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0203-0017\":{\"category\":[\"network\",\"session\"],\"type\":[\"start\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0203-0018\":{\"category\":[\"network\",\"session\"],\"type\":[\"start\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0203-0019\":{\"category\":[\"network\",\"session\"],\"type\":[\"start\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0203-0020\":{\"category\":[\"network\",\"session\"],\"type\":[\"start\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0203-0021\":{\"category\":[\"network\",\"session\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"0203-0022\":{\"category\":[\"network\",\"session\"],\"type\":[\"end\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0203-0023\":{\"category\":[\"network\",\"session\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"0203-0024\":{\"category\":[\"network\",\"session\"],\"type\":[\"end\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0203-0025\":{\"category\":[\"network\",\"session\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"0203-0026\":{\"category\":[\"network\",\"session\"],\"type\":[\"start\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0203-0027\":{\"category\":[\"network\",\"session\"],\"type\":[\"start\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0203-0028\":{\"category\":[\"network\",\"session\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"0203-0029\":{\"category\":[\"network\",\"session\"],\"type\":[\"start\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0203-002A\":{\"category\":[\"network\",\"session\"],\"type\":[\"start\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0203-002B\":{\"category\":[\"network\",\"session\"],\"type\":[\"start\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0205-0002\":{\"category\":[\"network\",\"session\"],\"type\":[\"start\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0205-0003\":{\"category\":[\"network\",\"session\"],\"type\":[\"start\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0205-0004\":{\"category\":[\"network\",\"session\"],\"type\":[\"start\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0205-0005\":{\"category\":[\"network\",\"session\"],\"type\":[\"start\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0205-0006\":{\"category\":[\"network\",\"session\"],\"type\":[\"start\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0205-0007\":{\"category\":[\"network\",\"session\"],\"type\":[\"start\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0205-0008\":{\"category\":[\"network\",\"session\"],\"type\":[\"start\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0205-000A\":{\"category\":[\"network\",\"session\"],\"type\":[\"start\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0205-000B\":{\"category\":[\"network\",\"session\"],\"type\":[\"start\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0205-000C\":{\"category\":[\"network\",\"session\"],\"type\":[\"start\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0205-000D\":{\"category\":[\"network\",\"session\"],\"type\":[\"start\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0205-000E\":{\"category\":[\"network\",\"session\"],\"type\":[\"start\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0205-000F\":{\"category\":[\"network\",\"session\"],\"type\":[\"start\",\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0205-0010\":{\"category\":[\"network\",\"intrusion_detection\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0205-0011\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0206-0001\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0206-0002\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0206-0003\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0206-0004\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0206-0005\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"0206-0006\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"0206-0007\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"0208-0001\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"021A-0001\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"021A-0002\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"021A-0003\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"021A-0004\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"021A-0005\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"021A-0006\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"021A-0007\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"021A-0008\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"021A-0009\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"021A-000A\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"021A-000B\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"021A-000C\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"021A-000D\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"021A-000E\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"021A-000F\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"021A-0010\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"021A-0011\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"021A-0012\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"021A-0013\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"021A-0014\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"021A-0015\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"021A-0016\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"021A-0017\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"021A-0018\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"021A-0019\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"021A-001A\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"021A-001B\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"021A-001C\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"021A-001D\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"021A-001E\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"021A-001F\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"021A-0020\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"diagnostic\"},\"2500-0000\":{\"category\":[\"authentication\"],\"type\":[\"start\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"2500-0001\":{\"category\":[\"authentication\"],\"type\":[\"end\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"5B01-0004\":{\"category\":[\"authentication\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"5B01-0005\":{\"category\":[\"authentication\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"diagnostic\"},\"3000-0004\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"3000-0005\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"3000-002F\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"3000-00C9\":{\"category\":[\"network\"],\"type\":[\"info\",\"connection\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"3000-00CB\":{\"category\":[\"network\"],\"type\":[\"info\",\"connection\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"3000-012C\":{\"category\":[\"intrusion_detection\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"3000-0174\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"3001-1001\":{\"category\":[\"intrusion_detection\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"3001-1002\":{\"category\":[\"intrusion_detection\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"0F00-0001\":{\"category\":[\"configuration\"],\"type\":[\"change\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"0F01-0015\":{\"category\":[\"threat\"],\"type\":[\"indicator\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"0F01-0016\":{\"category\":[\"threat\"],\"type\":[\"indicator\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"1B04-00CE\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"1C02-00CD\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"1F00-0001\":{\"category\":[\"process\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"1F01-0015\":{\"category\":[\"process\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"2300-0001\":{\"category\":[\"process\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"2300-0002\":{\"category\":[\"process\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"2E00-0005\":{\"category\":[\"process\"],\"type\":[\"end\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"2E00-0006\":{\"category\":[\"process\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"2E01-0017\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"2E01-0018\":{\"category\":[\"package\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"2E01-0019\":{\"category\":[\"package\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"2E01-001A\":{\"category\":[\"package\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"2E01-001B\":{\"category\":[\"package\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"2E02-0065\":{\"category\":[\"package\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"2E02-0066\":{\"category\":[\"package\"],\"type\":[\"change\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"2E02-0067\":{\"category\":[\"package\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"2E02-0069\":{\"category\":[\"package\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"0900-0004\":{\"category\":[\"authentication\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"0900-0005\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"0900-0008\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"0900-0009\":{\"category\":[\"network\"],\"type\":[\"start\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"0900-000A\":{\"category\":[\"network\"],\"type\":[\"end\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"1600-0001\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"1600-0002\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"1600-0003\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"1600-0004\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"3100-0009\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"3100-000A\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"3100-000B\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"3100-000D\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"3100-0010\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"3100-0029\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"3100-002B\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"3100-002C\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"3100-0039\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"3100-003A\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"3100-003B\":{\"category\":[\"configuration\"],\"type\":[\"change\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"3100-003E\":{\"category\":[\"configuration\"],\"type\":[\"change\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"3100-003F\":{\"category\":[\"configuration\"],\"type\":[\"change\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"3100-0046\":{\"category\":[\"configuration\"],\"type\":[\"change\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"3100-0047\":{\"category\":[\"configuration\"],\"type\":[\"change\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"3100-0052\":{\"category\":[\"configuration\"],\"type\":[\"change\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"3100-0054\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"3100-0055\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"3100-0056\":{\"category\":[\"configuration\"],\"type\":[\"change\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"3100-0069\":{\"category\":[\"network\"],\"type\":[\"start\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"3100-006A\":{\"category\":[\"network\"],\"type\":[\"end\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"3100-006C\":{\"category\":[\"network\"],\"type\":[\"end\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"3100-006D\":{\"category\":[\"network\"],\"type\":[\"start\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"3100-0071\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"3100-0072\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"3100-0073\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"3100-0074\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"4500-0003\":{\"category\":[\"network\"],\"type\":[\"end\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"4500-0004\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"4900-0001\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"4900-0002\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"4900-0003\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"4900-0004\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"6800-0001\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"6800-0002\":{\"category\":[\"network\"],\"type\":[\"start\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"6800-0003\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"3A00-000E\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"3A00-000F\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"3800-0278\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"3800-0279\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"3800-0280\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"3800-0282\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"3800-025A\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"3800-025B\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"3800-027A\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"3800-027E\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"3900-0003\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"3900-0005\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"3900-0007\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"3900-0010\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"3900-0011\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"3900-0012\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"3900-0015\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"3900-0016\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"3900-0019\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"3900-0058\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"3900-000C\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"3900-000D\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"3900-000E\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"3900-000F\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"0101-0001\":{\"category\":[\"configuration\"],\"type\":[\"change\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"0101-0002\":{\"category\":[\"configuration\"],\"type\":[\"change\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"0102-0001\":{\"category\":[\"configuration\"],\"type\":[\"creation\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"0102-0002\":{\"category\":[\"configuration\"],\"type\":[\"deletion\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"0102-0003\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"0102-0005\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"0104-0001\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"0105-0001\":{\"category\":[\"configuration\"],\"type\":[\"change\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"1100-0003\":{\"category\":[\"authentication\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"1100-0004\":{\"category\":[\"authentication\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"1100-0005\":{\"category\":[\"authentication\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"1100-0006\":{\"category\":[\"authentication\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"1100-0007\":{\"category\":[\"authentication\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"1100-0008\":{\"category\":[\"authentication\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"1100-000C\":{\"category\":[\"authentication\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"1100-000D\":{\"category\":[\"authentication\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"1100-000E\":{\"category\":[\"authentication\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"1100-000F\":{\"category\":[\"iam\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"1100-0010\":{\"category\":[\"authentication\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"1100-0011\":{\"category\":[\"authentication\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"1100-0012\":{\"category\":[\"authentication\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"1100-0013\":{\"category\":[\"authentication\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"1100-0014\":{\"category\":[\"authentication\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"1100-0015\":{\"category\":[\"configuration\"],\"type\":[\"change\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"1500-0000\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"1500-0001\":{\"category\":[\"configuration\"],\"type\":[\"change\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"1501-0000\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"1501-0001\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"3D04-0001\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"3D04-0002\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"3D04-0003\":{\"category\":[\"configuration\"],\"type\":[\"change\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"3E00-0002\":{\"category\":[\"authentication\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"3E00-0003\":{\"category\":[\"authentication\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"3E00-0004\":{\"category\":[\"authentication\"],\"type\":[\"end\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"3E00-0005\":{\"category\":[\"configuration\"],\"type\":[\"change\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"4001-0001\":{\"category\":[\"configuration\"],\"type\":[\"change\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"4001-0002\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"4001-0003\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"4001-0004\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"4001-0005\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"4001-0006\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"4100-0001\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"4100-0002\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"4100-0003\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"4100-0004\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"4100-0005\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"4100-0006\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"4100-0007\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"4100-0008\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"4101-0001\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"4101-0002\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"5000-0001\":{\"category\":[\"authentication\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"5501-0000\":{\"category\":[\"host\"],\"type\":[\"start\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"5501-0002\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"5501-0003\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"5501-0004\":{\"category\":[\"host\"],\"type\":[\"end\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"5501-0005\":{\"category\":[\"host\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"5501-0006\":{\"category\":[\"host\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"5501-0007\":{\"category\":[\"host\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"5501-0008\":{\"category\":[\"host\"],\"type\":[\"change\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"5501-000B\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"5501-0013\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"5501-0016\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"5501-0019\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"5501-001A\":{\"category\":[\"host\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"5501-001D\":{\"category\":[\"configuration\"],\"type\":[\"change\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"5501-0020\":{\"category\":[\"host\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"5501-0021\":{\"category\":[\"host\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"5501-0022\":{\"category\":[\"host\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"5501-0023\":{\"category\":[\"host\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"5501-0024\":{\"category\":[\"host\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"5501-0025\":{\"category\":[\"host\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"5501-0026\":{\"category\":[\"host\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"0201-0001\":{\"category\":[\"process\"],\"type\":[\"start\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"0201-0002\":{\"category\":[\"configuration\"],\"type\":[\"change\"],\"outcome\":\"unknown\",\"log_type\":\"event\"},\"0201-0003\":{\"category\":[\"configuration\"],\"type\":[\"change\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"0201-0004\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"0207-0001\":{\"category\":[\"network\"],\"type\":[\"start\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"0209-0001\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"0209-0002\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"5B01-0001\":{\"category\":[\"process\"],\"type\":[\"start\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"5B01-0002\":{\"category\":[\"configuration\"],\"type\":[\"change\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"5B01-0003\":{\"category\":[\"process\"],\"type\":[\"end\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"7800-0000\":{\"category\":[\"authentication\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"7800-0001\":{\"category\":[\"authentication\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"7000-0001\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"failure\",\"log_type\":\"event\"},\"7000-0002\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"7001-0000\":{\"category\":[\"network\"],\"type\":[\"start\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"7001-0001\":{\"category\":[\"authentication\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"7001-0002\":{\"category\":[\"authentication\"],\"type\":[\"start\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"7001-0003\":{\"category\":[\"authentication\"],\"type\":[\"end\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"7001-0004\":{\"category\":[\"network\"],\"type\":[\"end\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"7001-0005\":{\"category\":[\"network\"],\"type\":[\"end\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"7001-0006\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"7001-0007\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"7001-0008\":{\"category\":[\"configuration\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"7001-0009\":{\"category\":[\"authentication\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"7002-0000\":{\"category\":[\"authentication\"],\"type\":[\"info\"],\"outcome\":\"success\",\"log_type\":\"event\"},\"3000-0152\":{\"category\":[\"intrusion_detection\"],\"type\":[\"info\"],\"outcome\":\"unknown\",\"log_type\":\"alarm\"},\"3000-0153\":{\"category\":[\"intrusion_detection\"],\"type\":[\"info\"],\"outcome\":\"unknown\",\"log_type\":\"alarm\"},\"3000-0154\":{\"category\":[\"intrusion_detection\"],\"type\":[\"info\"],\"outcome\":\"unknown\",\"log_type\":\"alarm\"},\"3000-0155\":{\"category\":[\"intrusion_detection\"],\"type\":[\"info\"],\"outcome\":\"unknown\",\"log_type\":\"alarm\"},\"3000-0156\":{\"category\":[\"intrusion_detection\"],\"type\":[\"info\"],\"outcome\":\"unknown\",\"log_type\":\"alarm\"},\"3000-0157\":{\"category\":[\"intrusion_detection\"],\"type\":[\"info\"],\"outcome\":\"unknown\",\"log_type\":\"alarm\"},\"3000-0158\":{\"category\":[\"intrusion_detection\"],\"type\":[\"info\"],\"outcome\":\"unknown\",\"log_type\":\"alarm\"},\"3000-0159\":{\"category\":[\"intrusion_detection\"],\"type\":[\"info\"],\"outcome\":\"unknown\",\"log_type\":\"alarm\"},\"3000-0160\":{\"category\":[\"intrusion_detection\"],\"type\":[\"info\"],\"outcome\":\"unknown\",\"log_type\":\"alarm\"},\"3000-0161\":{\"category\":[\"intrusion_detection\"],\"type\":[\"info\"],\"outcome\":\"unknown\",\"log_type\":\"alarm\"},\"3000-0162\":{\"category\":[\"intrusion_detection\"],\"type\":[\"info\"],\"outcome\":\"unknown\",\"log_type\":\"alarm\"},\"3000-0163\":{\"category\":[\"intrusion_detection\"],\"type\":[\"info\"],\"outcome\":\"unknown\",\"log_type\":\"alarm\"},\"3000-0164\":{\"category\":[\"intrusion_detection\"],\"type\":[\"info\"],\"outcome\":\"unknown\",\"log_type\":\"alarm\"},\"3000-0165\":{\"category\":[\"intrusion_detection\"],\"type\":[\"info\"],\"outcome\":\"unknown\",\"log_type\":\"alarm\"},\"3000-0166\":{\"category\":[\"intrusion_detection\"],\"type\":[\"info\"],\"outcome\":\"unknown\",\"log_type\":\"alarm\"},\"3000-0167\":{\"category\":[\"network\"],\"type\":[\"allowed\"],\"outcome\":\"unknown\",\"log_type\":\"alarm\"},\"3000-0168\":{\"category\":[\"network\"],\"type\":[\"denied\"],\"outcome\":\"unknown\",\"log_type\":\"alarm\"},\"3000-0169\":{\"category\":[\"intrusion_detection\"],\"type\":[\"info\"],\"outcome\":\"unknown\",\"log_type\":\"alarm\"},\"3000-0170\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"unknown\",\"log_type\":\"alarm\"},\"3000-0171\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"unknown\",\"log_type\":\"alarm\"},\"3000-0172\":{\"category\":[\"network\"],\"type\":[\"denied\"],\"outcome\":\"unknown\",\"log_type\":\"alarm\"},\"020B-0001\":{\"category\":[\"network\"],\"type\":[\"info\"],\"outcome\":\"unknown\",\"log_type\":\"alarm\"}}"
                    ),
                )?;
                Ok(())
            })();

            event.set("event.kind", json!("event"))?;

            let _cond = {
                (event.has_value("watchguard_firebox.log.log_type")
                    && event.get_str("watchguard_firebox.log.log_type") == Some("alarm"))
                    || (event.has_value("watchguard_firebox.log.msg_id")
                        && [
                            "3000-012C",
                            "0F01-0015",
                            "3000-012E",
                            "3000-0150",
                            "3000-0173",
                        ]
                        .contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or("")))
            };
            if _cond {
                event.set("event.kind", json!("alert"))?;
            }

            let _cond = {
                event.has_value("watchguard_firebox.log.msg_id")
                    && event.has_value("watchguard_firebox.log.log_type")
                    && event.get_str("watchguard_firebox.log.log_type") == Some("alarm")
            };
            if _cond {
                // on_failure: 1 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    // Begin nested pipeline: "pipeline_alarm"
                    // ignore_failure: true
                    let _ = (|| -> Result<()> {
                        if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                            // Grok pattern: ^%{GREEDYDATA:watchguard_firebox.log.body} %{SPACE}\\(%{DATA:watchguard_firebox.log.policy_name}\\)$
                            if !cached_grok!("^%{GREEDYDATA:watchguard_firebox.log.body} %{SPACE}\\(%{DATA:watchguard_firebox.log.policy_name}\\)$").extract_into(&input, event)? {
                return Err(TransformError::GrokNoMatch { value: input });
                }
                        }
                        Ok(())
                    })();
                    let _cond = {
                        event.has_value("watchguard_firebox.log.msg_id")
                            && ["3000-0168", "3000-0169"].contains(
                                &event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""),
                            )
                    };
                    if _cond {
                        // ignore_failure: true
                        let _ = (|| -> Result<()> {
                            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                                // Grok pattern: ^%{DATA} Traffic detected from %{IP:watchguard_firebox.log.source_ip} to %{IP:watchguard_firebox.log.destination_ip}.$
                                if !cached_grok!("^%{DATA} Traffic detected from %{IP:watchguard_firebox.log.source_ip} to %{IP:watchguard_firebox.log.destination_ip}.$").extract_into(&input, event)? {
                return Err(TransformError::GrokNoMatch { value: input });
                }
                            }
                            Ok(())
                        })();
                    }
                    let _cond = {
                        event.has_value("watchguard_firebox.log.msg_id")
                            && ["3000-0152"].contains(
                                &event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""),
                            )
                    };
                    if _cond {
                        // ignore_failure: true
                        let _ = (|| -> Result<()> {
                            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                                cached_dissect!("IPv4 source route attack from %{watchguard_firebox.log.source_ip} detected.%{}", "").extract_into(&input, event)?;
                            }
                            Ok(())
                        })();
                    }
                    let _cond = {
                        event.has_value("watchguard_firebox.log.msg_id")
                            && [
                                "3000-0153",
                                "3000-0154",
                                "3000-0155",
                                "3000-0156",
                                "3000-0157",
                                "3000-0162",
                                "3000-0163",
                                "3000-0164",
                                "3000-0165",
                                "3000-0166",
                            ]
                            .contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
                    };
                    if _cond {
                        // ignore_failure: true
                        let _ = (|| -> Result<()> {
                            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                                cached_dissect!("%{} against %{watchguard_firebox.log.destination_ip} from %{watchguard_firebox.log.source_ip} detected. %{watchguard_firebox.log.packets_count} %{}", "").extract_into(&input, event)?;
                            }
                            Ok(())
                        })();
                    }
                    let _cond = {
                        event.has_value("watchguard_firebox.log.msg_id")
                            && ["3000-0158", "3000-0159"].contains(
                                &event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""),
                            )
                    };
                    if _cond {
                        // ignore_failure: true
                        let _ = (|| -> Result<()> {
                            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                                cached_dissect!("%{} against %{watchguard_firebox.log.destination_ip} from %{watchguard_firebox.log.source_ip} detected.%{}", "").extract_into(&input, event)?;
                            }
                            Ok(())
                        })();
                    }
                    let _cond = {
                        event.has_value("watchguard_firebox.log.msg_id")
                            && ["3000-0160"].contains(
                                &event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""),
                            )
                    };
                    if _cond {
                        // ignore_failure: true
                        let _ = (|| -> Result<()> {
                            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                                cached_dissect!("DDOS against server %{watchguard_firebox.log.destination_ip} detected.%{}", "").extract_into(&input, event)?;
                            }
                            Ok(())
                        })();
                    }
                    let _cond = {
                        event.has_value("watchguard_firebox.log.msg_id")
                            && ["3000-0161"].contains(
                                &event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""),
                            )
                    };
                    if _cond {
                        // ignore_failure: true
                        let _ = (|| -> Result<()> {
                            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                                cached_dissect!("DDOS from client %{watchguard_firebox.log.source_ip} detected.%{}", "").extract_into(&input, event)?;
                            }
                            Ok(())
                        })();
                    }
                    let _cond = {
                        event.has_value("watchguard_firebox.log.msg_id")
                            && ["3000-0167"].contains(
                                &event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""),
                            )
                    };
                    if _cond {
                        // ignore_failure: true
                        let _ = (|| -> Result<()> {
                            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                                cached_dissect!("Policy Name: %{watchguard_firebox.log.pcy_name} Source IP Address: %{watchguard_firebox.log.source_ip} Source Port: %{watchguard_firebox.log.source_port} Destination IP Address: %{watchguard_firebox.log.destination_ip} Destination Port: %{watchguard_firebox.log.destination_port}", "").extract_into(&input, event)?;
                            }
                            Ok(())
                        })();
                    }
                    let _cond = {
                        event.has_value("watchguard_firebox.log.msg_id")
                            && ["3000-0170"].contains(
                                &event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""),
                            )
                    };
                    if _cond {
                        // ignore_failure: true
                        let _ = (|| -> Result<()> {
                            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                                cached_dissect!("The total number of current sessions (%{watchguard_firebox.log.current_session}) has reached the high water mark (%{watchguard_firebox.log.limit}).%{}", "").extract_into(&input, event)?;
                            }
                            Ok(())
                        })();
                    }
                    let _cond = {
                        event.has_value("watchguard_firebox.log.msg_id")
                            && ["3000-0171"].contains(
                                &event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""),
                            )
                    };
                    if _cond {
                        // ignore_failure: true
                        let _ = (|| -> Result<()> {
                            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                                cached_dissect!("The number of connections (%{watchguard_firebox.log.current_connection}) has reached the configured limit (%{watchguard_firebox.log.limit}).%{}", "").extract_into(&input, event)?;
                            }
                            Ok(())
                        })();
                    }
                    let _cond = {
                        event.has_value("watchguard_firebox.log.msg_id")
                            && ["3000-0172"].contains(
                                &event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""),
                            )
                    };
                    if _cond {
                        // ignore_failure: true
                        let _ = (|| -> Result<()> {
                            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                                cached_dissect!("%{} Traffic detected from %{watchguard_firebox.log.source_ip} to %{watchguard_firebox.log.destination_ip} on port %{watchguard_firebox.log.port}.%{}", "").extract_into(&input, event)?;
                            }
                            Ok(())
                        })();
                    }
                    let _cond = {
                        event.has_value("watchguard_firebox.log.msg_id")
                            && ["020B-0001"].contains(
                                &event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""),
                            )
                    };
                    if _cond {
                        // ignore_failure: true
                        let _ = (|| -> Result<()> {
                            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                                cached_dissect!("%{watchguard_firebox.log.tunnel_type} tunnel '%{watchguard_firebox.log.tunnel_name}' local %{watchguard_firebox.log.local} remote %{watchguard_firebox.log.remote} under gateway '%{watchguard_firebox.log.gateway}' is %{watchguard_firebox.log.status}.%{}", "").extract_into(&input, event)?;
                            }
                            Ok(())
                        })();
                    }
                    // on_failure: 2 handler(s)
                    if let Err(err) = (|| -> Result<()> {
                        if event.has_value("watchguard_firebox.log.current_connection") {
                            if let Some(val) =
                                event.get("watchguard_firebox.log.current_connection")
                            {
                                let converted = convert_value(val, "long").map_err(|message| {
                                    TransformError::ParseError {
                                        path: "watchguard_firebox.log.current_connection".into(),
                                        message,
                                    }
                                })?;
                                event
                                    .set("watchguard_firebox.log.current_connection", converted)?;
                            }
                        }
                        Ok(())
                    })() {
                        event.set("_ingest.on_failure_message", err.to_string())?;
                        event.set("_ingest.on_failure_processor_type", "convert")?;
                        event.set(
                            "_ingest.on_failure_processor_tag",
                            "convert_current_connection_to_long",
                        )?;
                        if event
                            .remove("watchguard_firebox.log.current_connection")
                            .is_none()
                        {
                            return Err(TransformError::FieldNotFound {
                                path: "watchguard_firebox.log.current_connection".into(),
                            });
                        }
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
                    // on_failure: 2 handler(s)
                    if let Err(err) = (|| -> Result<()> {
                        if event.has_value("watchguard_firebox.log.limit") {
                            if let Some(val) = event.get("watchguard_firebox.log.limit") {
                                let converted = convert_value(val, "long").map_err(|message| {
                                    TransformError::ParseError {
                                        path: "watchguard_firebox.log.limit".into(),
                                        message,
                                    }
                                })?;
                                event.set("watchguard_firebox.log.limit", converted)?;
                            }
                        }
                        Ok(())
                    })() {
                        event.set("_ingest.on_failure_message", err.to_string())?;
                        event.set("_ingest.on_failure_processor_type", "convert")?;
                        event.set("_ingest.on_failure_processor_tag", "convert_value2_to_long")?;
                        if event.remove("watchguard_firebox.log.limit").is_none() {
                            return Err(TransformError::FieldNotFound {
                                path: "watchguard_firebox.log.limit".into(),
                            });
                        }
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
                    let _cond = { event.get_str("watchguard_firebox.log.source_ip") != Some("") };
                    if _cond {
                        // on_failure: 2 handler(s)
                        if let Err(err) = (|| -> Result<()> {
                            if event.has_value("watchguard_firebox.log.source_ip") {
                                if let Some(val) = event.get("watchguard_firebox.log.source_ip") {
                                    let converted =
                                        convert_value(val, "ip").map_err(|message| {
                                            TransformError::ParseError {
                                                path: "watchguard_firebox.log.source_ip".into(),
                                                message,
                                            }
                                        })?;
                                    event.set("watchguard_firebox.log.source_ip", converted)?;
                                }
                            }
                            Ok(())
                        })() {
                            event.set("_ingest.on_failure_message", err.to_string())?;
                            event.set("_ingest.on_failure_processor_type", "convert")?;
                            event.set("_ingest.on_failure_processor_tag", "convert_src_to_ip")?;
                            if event.remove("watchguard_firebox.log.source_ip").is_none() {
                                return Err(TransformError::FieldNotFound {
                                    path: "watchguard_firebox.log.source_ip".into(),
                                });
                            }
                            event.append("error.message", json!(format!("Processor {} with tag {} in pipeline {} failed with message: {}", event.get("_ingest.on_failure_processor_type").map_or_else(String::new, template_to_string), event.get("_ingest.on_failure_processor_tag").map_or_else(String::new, template_to_string), event.get("_ingest.on_failure_pipeline").map_or_else(String::new, template_to_string), event.get("_ingest.on_failure_message").map_or_else(String::new, template_to_string))))?;
                            event.remove("_ingest.on_failure_message");
                            event.remove("_ingest.on_failure_processor_type");
                            event.remove("_ingest.on_failure_processor_tag");
                            if event.get_object("_ingest").is_some_and(|m| m.is_empty()) {
                                event.remove("_ingest");
                            }
                        }
                    }
                    // on_failure: 2 handler(s)
                    if let Err(err) = (|| -> Result<()> {
                        if event.has_value("watchguard_firebox.log.packets_count") {
                            if let Some(val) = event.get("watchguard_firebox.log.packets_count") {
                                let converted = convert_value(val, "long").map_err(|message| {
                                    TransformError::ParseError {
                                        path: "watchguard_firebox.log.packets_count".into(),
                                        message,
                                    }
                                })?;
                                event.set("watchguard_firebox.log.packets_count", converted)?;
                            }
                        }
                        Ok(())
                    })() {
                        event.set("_ingest.on_failure_message", err.to_string())?;
                        event.set("_ingest.on_failure_processor_type", "convert")?;
                        event.set("_ingest.on_failure_processor_tag", "convert_gap_to_long")?;
                        if event
                            .remove("watchguard_firebox.log.packets_count")
                            .is_none()
                        {
                            return Err(TransformError::FieldNotFound {
                                path: "watchguard_firebox.log.packets_count".into(),
                            });
                        }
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
                    let _cond =
                        { event.get_str("watchguard_firebox.log.destination_ip") != Some("") };
                    if _cond {
                        // on_failure: 2 handler(s)
                        if let Err(err) = (|| -> Result<()> {
                            if event.has_value("watchguard_firebox.log.destination_ip") {
                                if let Some(val) =
                                    event.get("watchguard_firebox.log.destination_ip")
                                {
                                    let converted =
                                        convert_value(val, "ip").map_err(|message| {
                                            TransformError::ParseError {
                                                path: "watchguard_firebox.log.destination_ip"
                                                    .into(),
                                                message,
                                            }
                                        })?;
                                    event
                                        .set("watchguard_firebox.log.destination_ip", converted)?;
                                }
                            }
                            Ok(())
                        })() {
                            event.set("_ingest.on_failure_message", err.to_string())?;
                            event.set("_ingest.on_failure_processor_type", "convert")?;
                            event.set("_ingest.on_failure_processor_tag", "convert_dst_to_ip")?;
                            if event
                                .remove("watchguard_firebox.log.destination_ip")
                                .is_none()
                            {
                                return Err(TransformError::FieldNotFound {
                                    path: "watchguard_firebox.log.destination_ip".into(),
                                });
                            }
                            event.append("error.message", json!(format!("Processor {} with tag {} in pipeline {} failed with message: {}", event.get("_ingest.on_failure_processor_type").map_or_else(String::new, template_to_string), event.get("_ingest.on_failure_processor_tag").map_or_else(String::new, template_to_string), event.get("_ingest.on_failure_pipeline").map_or_else(String::new, template_to_string), event.get("_ingest.on_failure_message").map_or_else(String::new, template_to_string))))?;
                            event.remove("_ingest.on_failure_message");
                            event.remove("_ingest.on_failure_processor_type");
                            event.remove("_ingest.on_failure_processor_tag");
                            if event.get_object("_ingest").is_some_and(|m| m.is_empty()) {
                                event.remove("_ingest");
                            }
                        }
                    }
                    // on_failure: 2 handler(s)
                    if let Err(err) = (|| -> Result<()> {
                        if event.has_value("watchguard_firebox.log.source_port") {
                            if let Some(val) = event.get("watchguard_firebox.log.source_port") {
                                let converted = convert_value(val, "long").map_err(|message| {
                                    TransformError::ParseError {
                                        path: "watchguard_firebox.log.source_port".into(),
                                        message,
                                    }
                                })?;
                                event.set("watchguard_firebox.log.source_port", converted)?;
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
                        if event.remove("watchguard_firebox.log.source_port").is_none() {
                            return Err(TransformError::FieldNotFound {
                                path: "watchguard_firebox.log.source_port".into(),
                            });
                        }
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
                    // on_failure: 2 handler(s)
                    if let Err(err) = (|| -> Result<()> {
                        if event.has_value("watchguard_firebox.log.destination_port") {
                            if let Some(val) = event.get("watchguard_firebox.log.destination_port")
                            {
                                let converted = convert_value(val, "long").map_err(|message| {
                                    TransformError::ParseError {
                                        path: "watchguard_firebox.log.destination_port".into(),
                                        message,
                                    }
                                })?;
                                event.set("watchguard_firebox.log.destination_port", converted)?;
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
                        if event
                            .remove("watchguard_firebox.log.destination_port")
                            .is_none()
                        {
                            return Err(TransformError::FieldNotFound {
                                path: "watchguard_firebox.log.destination_port".into(),
                            });
                        }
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
                    // on_failure: 2 handler(s)
                    if let Err(err) = (|| -> Result<()> {
                        if event.has_value("watchguard_firebox.log.current_session") {
                            if let Some(val) = event.get("watchguard_firebox.log.current_session") {
                                let converted = convert_value(val, "long").map_err(|message| {
                                    TransformError::ParseError {
                                        path: "watchguard_firebox.log.current_session".into(),
                                        message,
                                    }
                                })?;
                                event.set("watchguard_firebox.log.current_session", converted)?;
                            }
                        }
                        Ok(())
                    })() {
                        event.set("_ingest.on_failure_message", err.to_string())?;
                        event.set("_ingest.on_failure_processor_type", "convert")?;
                        event.set(
                            "_ingest.on_failure_processor_tag",
                            "convert_current_session_to_long",
                        )?;
                        if event
                            .remove("watchguard_firebox.log.current_session")
                            .is_none()
                        {
                            return Err(TransformError::FieldNotFound {
                                path: "watchguard_firebox.log.current_session".into(),
                            });
                        }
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
                    // on_failure: 2 handler(s)
                    if let Err(err) = (|| -> Result<()> {
                        if event.has_value("watchguard_firebox.log.port") {
                            if let Some(val) = event.get("watchguard_firebox.log.port") {
                                let converted = convert_value(val, "long").map_err(|message| {
                                    TransformError::ParseError {
                                        path: "watchguard_firebox.log.port".into(),
                                        message,
                                    }
                                })?;
                                event.set("watchguard_firebox.log.port", converted)?;
                            }
                        }
                        Ok(())
                    })() {
                        event.set("_ingest.on_failure_message", err.to_string())?;
                        event.set("_ingest.on_failure_processor_type", "convert")?;
                        event.set("_ingest.on_failure_processor_tag", "convert_port_to_long")?;
                        if event.remove("watchguard_firebox.log.port").is_none() {
                            return Err(TransformError::FieldNotFound {
                                path: "watchguard_firebox.log.port".into(),
                            });
                        }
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
                    if let Some(v) = event
                        .get("watchguard_firebox.log.body")
                        .filter(|v| !painless_is_empty_value(v))
                        .cloned()
                    {
                        event.set("message", v)?;
                    }
                    if let Some(v) = event
                        .get("watchguard_firebox.log.destination_ip")
                        .filter(|v| !painless_is_empty_value(v))
                        .cloned()
                    {
                        event.set("destination.ip", v)?;
                    }
                    if let Some(v) = event
                        .get("watchguard_firebox.log.destination_port")
                        .filter(|v| !painless_is_empty_value(v))
                        .cloned()
                    {
                        event.set("destination.port", v)?;
                    }
                    if let Some(v) = event
                        .get("watchguard_firebox.log.source_ip")
                        .filter(|v| !painless_is_empty_value(v))
                        .cloned()
                    {
                        event.set("source.ip", v)?;
                    }
                    if let Some(v) = event
                        .get("watchguard_firebox.log.source_port")
                        .filter(|v| !painless_is_empty_value(v))
                        .cloned()
                    {
                        event.set("source.port", v)?;
                    }
                    let _cond = { event.has_value("watchguard_firebox.log.pcy_name") };
                    if _cond {
                        event.append_unique(
                            "rule.name",
                            json!(
                                event
                                    .get("watchguard_firebox.log.pcy_name")
                                    .map_or_else(String::new, template_to_string)
                            ),
                        )?;
                    }
                    let _cond = { event.has_value("watchguard_firebox.log.policy_name") };
                    if _cond {
                        event.append_unique(
                            "rule.name",
                            json!(
                                event
                                    .get("watchguard_firebox.log.policy_name")
                                    .map_or_else(String::new, template_to_string)
                            ),
                        )?;
                    }
                    let _cond = { event.has_value("watchguard_firebox.log.destination_ip") };
                    if _cond {
                        event.append_unique(
                            "related.ip",
                            json!(
                                event
                                    .get("watchguard_firebox.log.destination_ip")
                                    .map_or_else(String::new, template_to_string)
                            ),
                        )?;
                    }
                    let _cond = { event.has_value("watchguard_firebox.log.source_ip") };
                    if _cond {
                        event.append_unique(
                            "related.ip",
                            json!(
                                event
                                    .get("watchguard_firebox.log.source_ip")
                                    .map_or_else(String::new, template_to_string)
                            ),
                        )?;
                    }
                    let _cond = {
                        !event.has_value("tags")
                            || !(event.get("tags").is_some_and(|v| match v {
                                serde_json::Value::Array(a) => a.iter().any(|x| {
                                    x.as_str() == Some("preserve_duplicate_custom_fields")
                                }),
                                serde_json::Value::String(s) => {
                                    s.contains("preserve_duplicate_custom_fields")
                                }
                                _ => false,
                            }))
                    };
                    if _cond {
                        event.remove("watchguard_firebox.log.destination_ip");
                        event.remove("watchguard_firebox.log.destination_port");
                        event.remove("watchguard_firebox.log.policy_name");
                        event.remove("watchguard_firebox.log.pcy_name");
                        event.remove("watchguard_firebox.log.source_ip");
                        event.remove("watchguard_firebox.log.source_port");
                    }
                    // End nested pipeline: "pipeline_alarm"
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "pipeline")?;
                    event.set("_ingest.on_failure_processor_tag", "pipeline_alarm")?;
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
                event.has_value("watchguard_firebox.log.msg_id")
                    && event.has_value("watchguard_firebox.log.log_type")
                    && event.get_str("watchguard_firebox.log.log_type") == Some("event")
            };
            if _cond {
                // on_failure: 1 handler(s)
                let outcome = (|event: &mut dfe_runtime::Event| -> Result<TransformResult> {
                    // Begin nested pipeline: "pipeline_event"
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
                    // End nested pipeline: "pipeline_event"
                    Ok(TransformResult::Continue)
                })(event);
                if let Ok(TransformResult::Drop) = outcome {
                    return Ok(TransformResult::Drop);
                }
                if let Err(err) = outcome {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "pipeline")?;
                    event.set("_ingest.on_failure_processor_tag", "pipeline_event")?;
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
                event.has_value("watchguard_firebox.log.msg_id")
                    && event.has_value("watchguard_firebox.log.log_type")
                    && event.get_str("watchguard_firebox.log.log_type") == Some("diagnostic")
            };
            if _cond {
                // on_failure: 1 handler(s)
                let outcome = (|event: &mut dfe_runtime::Event| -> Result<TransformResult> {
                    // Begin nested pipeline: "pipeline_diagnostic"
                    {
                        let mut ran_to_end = false;
                        let outcome = steps_3(event, &mut ran_to_end)?;
                        if !ran_to_end {
                            return Ok(outcome);
                        }
                    }
                    {
                        let mut ran_to_end = false;
                        let outcome = steps_4(event, &mut ran_to_end)?;
                        if !ran_to_end {
                            return Ok(outcome);
                        }
                    }
                    // End nested pipeline: "pipeline_diagnostic"
                    Ok(TransformResult::Continue)
                })(event);
                if let Ok(TransformResult::Drop) = outcome {
                    return Ok(TransformResult::Drop);
                }
                if let Err(err) = outcome {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "pipeline")?;
                    event.set("_ingest.on_failure_processor_tag", "pipeline_diagnostic")?;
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
                event.has_value("watchguard_firebox.log.msg_id")
                    && event.has_value("watchguard_firebox.log.log_type")
                    && event.get_str("watchguard_firebox.log.log_type") == Some("traffic")
            };
            if _cond {
                // on_failure: 1 handler(s)
                let outcome = (|event: &mut dfe_runtime::Event| -> Result<TransformResult> {
                    // Begin nested pipeline: "pipeline_traffic"
                    {
                        let mut ran_to_end = false;
                        let outcome = steps_5(event, &mut ran_to_end)?;
                        if !ran_to_end {
                            return Ok(outcome);
                        }
                    }
                    {
                        let mut ran_to_end = false;
                        let outcome = steps_6(event, &mut ran_to_end)?;
                        if !ran_to_end {
                            return Ok(outcome);
                        }
                    }
                    // End nested pipeline: "pipeline_traffic"
                    Ok(TransformResult::Continue)
                })(event);
                if let Ok(TransformResult::Drop) = outcome {
                    return Ok(TransformResult::Drop);
                }
                if let Err(err) = outcome {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "pipeline")?;
                    event.set("_ingest.on_failure_processor_tag", "pipeline_traffic")?;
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

            event.remove("watchguard_firebox.log.body");
            event.remove("_conf");

            let _cond = {
                !event.has_value("tags")
                    || !(event.get("tags").is_some_and(|v| match v {
                        serde_json::Value::Array(a) => a
                            .iter()
                            .any(|x| x.as_str() == Some("preserve_duplicate_custom_fields")),
                        serde_json::Value::String(s) => {
                            s.contains("preserve_duplicate_custom_fields")
                        }
                        _ => false,
                    }))
            };
            if _cond {
                event.remove("watchguard_firebox.log.serial_number");
                event.remove("watchguard_firebox.log.syslog_timestamp");
            }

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
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3000-002F"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                // Grok pattern: ^Feature key does not support the feature %{GREEDYDATA:watchguard_firebox.log.feature_name}.$
                // Grok pattern: ^No valid %{DATA:watchguard_firebox.log.feature_name} feature$
                if !extract_first_match(
                    &[
                        cached_grok!(
                            "^Feature key does not support the feature %{GREEDYDATA:watchguard_firebox.log.feature_name}.$"
                        ),
                        cached_grok!(
                            "^No valid %{DATA:watchguard_firebox.log.feature_name} feature$"
                        ),
                    ],
                    &input,
                    event,
                )? {
                    return Err(TransformError::GrokNoMatch { value: input });
                }
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3000-00C9"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("%{watchguard_firebox.log.probe_method} %{watchguard_firebox.log.reason}, Load Balance Server %{watchguard_firebox.log.ip_address} port %{watchguard_firebox.log.port} is %{watchguard_firebox.log.status}.%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3000-00CB"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("%{watchguard_firebox.log.probe_method} %{watchguard_firebox.log.reason}, Load Balance Server %{watchguard_firebox.log.ip_address} is %{watchguard_firebox.log.status}.%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3000-012C"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                // Grok pattern: ^ARP spoofing attack detected, ip=%{IP:watchguard_firebox.log.ip_address}, mac=%{MAC:watchguard_firebox.log.mac_address}, interface=%{NUMBER:watchguard_firebox.log.interface_id}$
                if !cached_grok!("^ARP spoofing attack detected, ip=%{IP:watchguard_firebox.log.ip_address}, mac=%{MAC:watchguard_firebox.log.mac_address}, interface=%{NUMBER:watchguard_firebox.log.interface_id}$").extract_into(&input, event)? {
                return Err(TransformError::GrokNoMatch { value: input });
                }
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3000-0174"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("SD-WAN action %{watchguard_firebox.log.action_name} %{watchguard_firebox.log.update} from interface %{watchguard_firebox.log.previous_interface} to %{watchguard_firebox.log.new_interface}.%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3001-1001"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Temporarily blocking host %{watchguard_firebox.log.ip_address} (reason = %{watchguard_firebox.log.reason})%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3001-1002"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("The Temporary Blocked Sites list is full (capacity=%{watchguard_firebox.log.blocked_site_limit}). The oldest entry %{watchguard_firebox.log.ip_address} was removed.%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["0F01-0015"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("APT threat notified. Details='Policy Name: %{watchguard_firebox.log.policy_name} Reason: %{watchguard_firebox.log.reason} Task_UUID: %{watchguard_firebox.log.task_uuid} Source IP: %{watchguard_firebox.log.source_ip} Source Port: %{watchguard_firebox.log.source_port} Destination IP: %{watchguard_firebox.log.destination_ip} Destination Port: %{watchguard_firebox.log.destination_port} Proxy Type: %{watchguard_firebox.log.proxy_type} Proxy Host: %{watchguard_firebox.log.proxy_host} Path: %{watchguard_firebox.log.path}'%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["0F01-0016"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("APT safe result from file submission. Details='Policy Name: %{watchguard_firebox.log.policy_name} Reason: %{watchguard_firebox.log.reason} Message: %{watchguard_firebox.log.message} Task_UUID: %{watchguard_firebox.log.task_uuid} MD5: %{watchguard_firebox.log.md5} Source IP: %{watchguard_firebox.log.source_ip} Source Port: %{watchguard_firebox.log.source_port} Destination IP: %{watchguard_firebox.log.destination_ip} Destination Port: %{watchguard_firebox.log.destination_port} Proxy Type: %{watchguard_firebox.log.proxy_type} Proxy Host: %{watchguard_firebox.log.proxy_host} Path: %{watchguard_firebox.log.path}'%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["1B04-00CE"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!(
                    "Ruleset '%{watchguard_firebox.log.ruleset_name}' lookup failed%{}",
                    ""
                )
                .extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["1C02-00CD"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!(
                    "Cannot get the rule from ruleset '%{watchguard_firebox.log.ruleset_name}'%{}",
                    ""
                )
                .extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && [
                "3100-0074",
                "3100-0072",
                "0900-000A",
                "0203-0025",
                "3100-0071",
                "3100-0073",
                "0900-0008",
                "3100-0009",
                "3100-000A",
                "3100-000B",
                "3100-000D",
                "3100-0029",
                "3100-002B",
                "3100-002C",
                "3100-0046",
                "3100-0047",
                "3100-0069",
                "3100-006A",
                "3100-006C",
                "3100-006D",
            ]
            .contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("[%{watchguard_firebox.log.dev_name} (%{watchguard_firebox.log.interface_name})] %{_tmp_msg}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["0900-0008"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("_tmp_msg") {
                cached_dissect!("Enforced PPPoE static IP address: %{watchguard_firebox.log.negotiation_ip} is replaced with %{watchguard_firebox.log.static_ip}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3100-0071", "3100-0073"]
                .contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("_tmp_msg") {
                cached_dissect!("%{}, from %{watchguard_firebox.log.previous_ip} to %{watchguard_firebox.log.new_ip}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3100-0072", "3100-0074"]
                .contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("_tmp_msg") {
                cached_dissect!("%{} IP address %{watchguard_firebox.log.ip_address} did not change during cluster failover%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["0900-0009"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("[%{watchguard_firebox.log.physical_name} (%{watchguard_firebox.log.interface_name})] PPPoE session[%{watchguard_firebox.log.session_id}] is established, acquired IP address %{watchguard_firebox.log.ip_address}, peer %{watchguard_firebox.log.peer_address}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3100-0010"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!(
                    "Failed to add bridge %{} VLAN ID %{watchguard_firebox.log.vlan_id}",
                    ""
                )
                .extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["0900-0009"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("[%{watchguard_firebox.log.physical_name} (%{watchguard_firebox.log.interface_name})] PPPoE session[%{watchguard_firebox.log.session_id}] is established, acquired IP address %{watchguard_firebox.log.ip_address}, peer %{watchguard_firebox.log.peer_address}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["4900-0002"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("[Link Monitor] No response received on %{watchguard_firebox.log.interface_name} from %{watchguard_firebox.log.target}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["6800-0001"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("%{watchguard_firebox.log.scan_type} scan completed%{}", "")
                    .extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["6800-0002"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("%{watchguard_firebox.log.scan_type} scan - %{watchguard_firebox.log.scan_stage} started%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3100-0039"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("[Cluster] Management interface setting is changed: interface from %{watchguard_firebox.log.previous_interface} to %{watchguard_firebox.log.new_interface}, IPv4 address from %{watchguard_firebox.log.previous_ip} to %{watchguard_firebox.log.new_ip}, IPv4 mask from %{watchguard_firebox.log.previous_mask} to %{watchguard_firebox.log.new_mask}, IPv6 CIDR from %{watchguard_firebox.log.previous_ipv6} to %{watchguard_firebox.log.new_ipv6}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3A00-000E", "3A00-000F"]
                .contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!(
                    "Virtual Router with cluster ID %{watchguard_firebox.log.cluster_id} %{}",
                    ""
                )
                .extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3800-0278"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Cluster disabled. Nonmaster member %{watchguard_firebox.log.member_id} will be reset to factory-default settings.%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3800-0279"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Non-master member %{watchguard_firebox.log.member_id} will be reset to factory-default settings due to a critical cluster configuration change.%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3800-0280"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Cluster master %{watchguard_firebox.log.master_id} was unable to issue a device discovery message.%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3800-0282", "3900-0005"]
                .contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Member %{watchguard_firebox.log.member_id} is %{}", "")
                    .extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3800-025A"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!(
                    "Cluster enabled on member %{watchguard_firebox.log.member_id}.%{}",
                    ""
                )
                .extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3800-025B"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!(
                    "Cluster disabled on cluster master %{watchguard_firebox.log.master_id}.%{}",
                    ""
                )
                .extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3800-027A"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Non-master cluster member %{watchguard_firebox.log.member_id} was removed from cluster, and will be reset to factory-default settings.%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3800-027E"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Failed to reset cluster member %{watchguard_firebox.log.member_id} to factory-default settings.%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3900-0003"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Master %{watchguard_firebox.log.master_id} detected loss of heartbeat from member %{watchguard_firebox.log.member_id}, cluster channel is up.%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3900-0007"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Master %{watchguard_firebox.log.master_id} failed over to member %{watchguard_firebox.log.member_id}, which has a greater Weighted Average Index.%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3900-0010"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Member %{watchguard_firebox.log.member_id} changed role to %{watchguard_firebox.log.role}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3900-0011"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Monitored interface %{watchguard_firebox.log.interface_name} link is %{watchguard_firebox.log.link_state}.%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3900-0012"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                // Grok pattern: ^Member %{DATA:watchguard_firebox.log.member_id} took over as master from member %{DATA:watchguard_firebox.log.member_id}.$
                if !cached_grok!("^Member %{DATA:watchguard_firebox.log.member_id} took over as master from member %{DATA:watchguard_firebox.log.member_id}.$").extract_into(&input, event)? {
                return Err(TransformError::GrokNoMatch { value: input });
                }
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3900-0015"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Master %{watchguard_firebox.log.master_id} initiated failover by administrator request.%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3900-0016"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Cannot initiate failover from master %{watchguard_firebox.log.master_id} to member %{watchguard_firebox.log.member_id} due to higher Weighted Average Index on current master or backup master is unreachable.%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3900-0019"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Cluster failover due to interface %{watchguard_firebox.log.interface_name} link %{watchguard_firebox.log.link_state} event.%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3900-0058"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Cluster member %{watchguard_firebox.log.member_id} changed role from %{watchguard_firebox.log.role} to %{watchguard_firebox.log.updated_role}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3900-000C", "3900-000D", "3900-000E"]
                .contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Full state synchronization from master %{watchguard_firebox.log.master_id} to backup master %{watchguard_firebox.log.member_id} %{}.%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3900-000F"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Master %{watchguard_firebox.log.master_id} failed-over to member %{watchguard_firebox.log.member_id} due to a link-down event on interface %{watchguard_firebox.log.interface_name}.%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["0102-0001"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("%{watchguard_firebox.log.user_name} added feature key '%{watchguard_firebox.log.feature_key}'%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["0102-0002"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("%{watchguard_firebox.log.user_name} removed feature key '%{watchguard_firebox.log.feature_key}'%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["0105-0001"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Moved %{watchguard_firebox.log.policy_name} from position %{watchguard_firebox.log.old_policy_position} to %{watchguard_firebox.log.new_policy_position}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["1100-0004"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Authentication of %{watchguard_firebox.log.user_type} user [%{_tmp_user}] from %{watchguard_firebox.log.ip_address} was accepted%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["1100-0005"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Authentication of %{watchguard_firebox.log.user_type} user [%{_tmp_user}] from %{watchguard_firebox.log.ip_address} was rejected, %{watchguard_firebox.log.reason}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["1100-0006"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!(
                    "User %{_tmp_user} is unlocked %{watchguard_firebox.log.unlocked_by}",
                    ""
                )
                .extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["1100-0007"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("User %{_tmp_user} is locked out %{watchguard_firebox.log.lockout_type} after %{watchguard_firebox.log.failure_count} login failures%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["1100-0008"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Authentication of BOVPN TLS client [%{watchguard_firebox.log.client_name}] from %{watchguard_firebox.log.ip_address} was rejected, %{watchguard_firebox.log.reason}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["1100-000C"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Authentication error. %{watchguard_firebox.log.error} for %{watchguard_firebox.log.user_name}.%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["1100-000D"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Authentication of user [%{_tmp_user}] failed. Both primary and secondary servers are unavailable.%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["1100-000E"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Authentication of firewall user [%{_tmp_user}] failed. RADIUS authentication method MSCHAP_V1 is not supported.%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["1100-0010"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Firebox connected to the SSO agent at %{watchguard_firebox.log.ip_address} successfully.%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["1100-0012"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Firebox failed to connect to the SSO agent at %{watchguard_firebox.log.ip_address}. Reason: %{watchguard_firebox.log.reason}.%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3D04-0001", "3D04-0002"]
                .contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("%{} Log Server at %{watchguard_firebox.log.ip_address}", "")
                    .extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3E00-0002"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                // Grok pattern: ^%{DATA:watchguard_firebox.log.user_type} %{WORD:watchguard_firebox.log.user_name}(?:@%{DATA:watchguard_firebox.log.authentication_server})? from %{IP:watchguard_firebox.log.ip_address} logged in(?: %{IP:watchguard_firebox.log.virtual_ip} %{GREEDYDATA:watchguard_firebox.log.message})?$
                if !cached_grok!("^%{DATA:watchguard_firebox.log.user_type} %{WORD:watchguard_firebox.log.user_name}(?:@%{DATA:watchguard_firebox.log.authentication_server})? from %{IP:watchguard_firebox.log.ip_address} logged in(?: %{IP:watchguard_firebox.log.virtual_ip} %{GREEDYDATA:watchguard_firebox.log.message})?$").extract_into(&input, event)? {
                return Err(TransformError::GrokNoMatch { value: input });
                }
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3E00-0003"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                // Grok pattern: ^%{DATA:watchguard_firebox.log.user_type} %{WORD:watchguard_firebox.log.user_name}(?:@%{DATA:watchguard_firebox.log.authentication_server})? from %{IP:watchguard_firebox.log.ip_address} log in attempt was rejected(?: %{IP:watchguard_firebox.log.virtual_ip} %{GREEDYDATA:watchguard_firebox.log.message})?.$
                if !cached_grok!("^%{DATA:watchguard_firebox.log.user_type} %{WORD:watchguard_firebox.log.user_name}(?:@%{DATA:watchguard_firebox.log.authentication_server})? from %{IP:watchguard_firebox.log.ip_address} log in attempt was rejected(?: %{IP:watchguard_firebox.log.virtual_ip} %{GREEDYDATA:watchguard_firebox.log.message})?.$").extract_into(&input, event)? {
                return Err(TransformError::GrokNoMatch { value: input });
                }
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3E00-0004"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                // Grok pattern: ^%{DATA:watchguard_firebox.log.user_type} %{WORD:watchguard_firebox.log.user_name}(?:@%{DATA:watchguard_firebox.log.authentication_server})? from %{IP:watchguard_firebox.log.ip_address} logged out(?: %{IP:watchguard_firebox.log.virtual_ip} %{GREEDYDATA:watchguard_firebox.log.message})?$
                if !cached_grok!("^%{DATA:watchguard_firebox.log.user_type} %{WORD:watchguard_firebox.log.user_name}(?:@%{DATA:watchguard_firebox.log.authentication_server})? from %{IP:watchguard_firebox.log.ip_address} logged out(?: %{IP:watchguard_firebox.log.virtual_ip} %{GREEDYDATA:watchguard_firebox.log.message})?$").extract_into(&input, event)? {
                return Err(TransformError::GrokNoMatch { value: input });
                }
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3E00-0005"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                // Grok pattern: ^Updated the value of %{DATA:watchguard_firebox.log.property_name} from %{DATA:watchguard_firebox.log.previous_system_time} %{DATA:watchguard_firebox.log.unit} to %{DATA:watchguard_firebox.log.new_system_time} %{DATA:watchguard_firebox.log.unit}$
                if !cached_grok!("^Updated the value of %{DATA:watchguard_firebox.log.property_name} from %{DATA:watchguard_firebox.log.previous_system_time} %{DATA:watchguard_firebox.log.unit} to %{DATA:watchguard_firebox.log.new_system_time} %{DATA:watchguard_firebox.log.unit}$").extract_into(&input, event)? {
                return Err(TransformError::GrokNoMatch { value: input });
                }
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["4001-0001"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                // Grok pattern: ^CA certificate updated successfully to version %{DATA:watchguard_firebox.log.new_ca_certificate_version}.$
                if !cached_grok!("^CA certificate updated successfully to version %{DATA:watchguard_firebox.log.new_ca_certificate_version}.$").extract_into(&input, event)? {
                return Err(TransformError::GrokNoMatch { value: input });
                }
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["4001-0002"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                // Grok pattern: ^CA certificate update failed. Current CA certificate version: %{DATA:watchguard_firebox.log.current_ca_certificate_version}.$
                if !cached_grok!("^CA certificate update failed. Current CA certificate version: %{DATA:watchguard_firebox.log.current_ca_certificate_version}.$").extract_into(&input, event)? {
                return Err(TransformError::GrokNoMatch { value: input });
                }
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["4001-0003", "4001-0004", "4001-0005"]
                .contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!(
                    "Certificate (subject=%{watchguard_firebox.log.certificate_subject}) is %{}",
                    ""
                )
                .extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["4101-0002"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("RapidDeploy configuration from a USB drive was not applied: %{watchguard_firebox.log.message}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["4100-0002"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!(
                    "RapidDeploy package was not applied: %{watchguard_firebox.log.reason}",
                    ""
                )
                .extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["5000-0001"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                // Grok pattern: ^%{DATA:watchguard_firebox.log.ui_type} %{NOTSPACE:_tmp_user} from %{IP:watchguard_firebox.log.ip_address} log in attempt was rejected - %{GREEDYDATA:watchguard_firebox.log.message}.$
                if !cached_grok!("^%{DATA:watchguard_firebox.log.ui_type} %{NOTSPACE:_tmp_user} from %{IP:watchguard_firebox.log.ip_address} log in attempt was rejected - %{GREEDYDATA:watchguard_firebox.log.message}.$").extract_into(&input, event)? {
                return Err(TransformError::GrokNoMatch { value: input });
                }
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["5501-0000"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!(
                    "System boot up at %{watchguard_firebox.log.bootup_time}",
                    ""
                )
                .extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["5501-0003"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("LIVESECURITY' feature expired (%{watchguard_firebox.log.feature_expiration_date}) prior to package release date (%{watchguard_firebox.log.package_release_time})%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["5501-0006"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("System upgrade to %{watchguard_firebox.log.software_version} successful, %{watchguard_firebox.log.reboot_status}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["5501-0007"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("System is automatically rebooting at %{watchguard_firebox.log.reboot_hour}:%{watchguard_firebox.log.reboot_second}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["5501-0008"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("System time changed from %{watchguard_firebox.log.previous_system_time} to %{watchguard_firebox.log.new_system_time}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["5501-000B"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Device %{watchguard_firebox.log.restore_type} restore from %{watchguard_firebox.log.image_source} image initiated, %{watchguard_firebox.log.reboot_option}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["5501-0021"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Device %{watchguard_firebox.log.restore_type} restore from %{watchguard_firebox.log.image_source} succeeded%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["5501-0016"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                // Grok pattern: ^LIVESECURITY' feature will expire on %{GREEDYDATA:watchguard_firebox.log.feature_expiration_date}.$
                if !cached_grok!("^LIVESECURITY' feature will expire on %{GREEDYDATA:watchguard_firebox.log.feature_expiration_date}.$").extract_into(&input, event)? {
                return Err(TransformError::GrokNoMatch { value: input });
                }
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["5501-001A"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!(
                    "System upgrade failed: %{watchguard_firebox.log.reason}",
                    ""
                )
                .extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["5501-0025"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!(
                    "System integrity check failed. %{watchguard_firebox.log.reason}",
                    ""
                )
                .extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["5501-0026"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("System integrity check could not complete because of an error. %{watchguard_firebox.log.reason}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["0101-0001"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Management user %{_tmp_user} from %{watchguard_firebox.log.ip_address} %{watchguard_firebox.log.operation} %{watchguard_firebox.log.subsystem}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["0207-0001"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("'%{watchguard_firebox.log.gateway}' %{watchguard_firebox.log.tunnel_type} IPSec tunnel is %{watchguard_firebox.log.action}. local:%{watchguard_firebox.log.local_mask_ip} remote:%{watchguard_firebox.log.remote_mask_ip} inSA:%{watchguard_firebox.log.in_spi} outSA:%{watchguard_firebox.log.out_spi} role:%{watchguard_firebox.log.negotiation_role}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["7800-0000"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("VPN (%{watchguard_firebox.log.vpn_connection_type}) connection by user %{_tmp_user} failed to meet TDR Host Sensor Enforcement requirement: %{watchguard_firebox.log.reason}.%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["7800-0001"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("VPN (%{watchguard_firebox.log.vpn_connection_type}) connection by user %{_tmp_user} met all TDR Host Sensor Enforcement requirements.%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["7001-0001", "7001-0002", "7001-0003"]
                .contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!(
                    "Mobile device %{watchguard_firebox.log.device_id}: user %{_tmp_user} %{}.%{}",
                    ""
                )
                .extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["7001-0009"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Mobile device %{watchguard_firebox.log.device_id}: session for user %{_tmp_user} is recreated.%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["7002-0000"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Mobile device %{watchguard_firebox.log.device_id}: device authorization agreement (version %{watchguard_firebox.log.version_number}) is %{watchguard_firebox.log.action} by user %{watchguard_firebox.log.user_name} on %{watchguard_firebox.log.user_response_time}.%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && [
                "7001-0000",
                "7001-0004",
                "7001-0005",
                "7001-0006",
                "7001-0007",
                "7001-0008",
            ]
            .contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Mobile device %{watchguard_firebox.log.device_id} %{}", "")
                    .extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    // ignore_failure: true
    let _ = (|| -> Result<()> {
        if let Some(input) = event.get_string("_tmp_user") {
            // Grok pattern: ^%{HOSTNAME:watchguard_firebox.log.user_domain}\\\\%{USERNAME:watchguard_firebox.log.user_name}$
            // Grok pattern: ^%{HOSTNAME:watchguard_firebox.log.user_domain}\\\\\\\\%{USERNAME:watchguard_firebox.log.user_name}$
            // Grok pattern: ^%{USERNAME:watchguard_firebox.log.user_name}@%{HOSTNAME:watchguard_firebox.log.user_domain}$
            // Grok pattern: ^%{USERNAME:watchguard_firebox.log.user_name}$
            if !extract_first_match(
                &[
                    cached_grok!(
                        "^%{HOSTNAME:watchguard_firebox.log.user_domain}\\\\%{USERNAME:watchguard_firebox.log.user_name}$"
                    ),
                    cached_grok!(
                        "^%{HOSTNAME:watchguard_firebox.log.user_domain}\\\\\\\\%{USERNAME:watchguard_firebox.log.user_name}$"
                    ),
                    cached_grok!(
                        "^%{USERNAME:watchguard_firebox.log.user_name}@%{HOSTNAME:watchguard_firebox.log.user_domain}$"
                    ),
                    cached_grok!("^%{USERNAME:watchguard_firebox.log.user_name}$"),
                ],
                &input,
                event,
            )? {
                return Err(TransformError::GrokNoMatch { value: input });
            }
        }
        Ok(())
    })();
    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("watchguard_firebox.log.blocked_site_limit") {
            if let Some(val) = event.get("watchguard_firebox.log.blocked_site_limit") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "watchguard_firebox.log.blocked_site_limit".into(),
                        message,
                    })?;
                event.set("watchguard_firebox.log.blocked_site_limit", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set("_ingest.on_failure_processor_tag", "convert_limit_to_long")?;
        if event
            .remove("watchguard_firebox.log.blocked_site_limit")
            .is_none()
        {
            return Err(TransformError::FieldNotFound {
                path: "watchguard_firebox.log.blocked_site_limit".into(),
            });
        }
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
    let _cond = { event.get_str("watchguard_firebox.log.destination_ip") != Some("") };
    if _cond {
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("watchguard_firebox.log.destination_ip") {
                if let Some(val) = event.get("watchguard_firebox.log.destination_ip") {
                    let converted =
                        convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                            path: "watchguard_firebox.log.destination_ip".into(),
                            message,
                        })?;
                    event.set("watchguard_firebox.log.destination_ip", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set("_ingest.on_failure_processor_tag", "convert_dst_ip_to_ip")?;
            if event
                .remove("watchguard_firebox.log.destination_ip")
                .is_none()
            {
                return Err(TransformError::FieldNotFound {
                    path: "watchguard_firebox.log.destination_ip".into(),
                });
            }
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
    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("watchguard_firebox.log.destination_port") {
            if let Some(val) = event.get("watchguard_firebox.log.destination_port") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "watchguard_firebox.log.destination_port".into(),
                        message,
                    })?;
                event.set("watchguard_firebox.log.destination_port", converted)?;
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
        if event
            .remove("watchguard_firebox.log.destination_port")
            .is_none()
        {
            return Err(TransformError::FieldNotFound {
                path: "watchguard_firebox.log.destination_port".into(),
            });
        }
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
    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("watchguard_firebox.log.failure_count") {
            if let Some(val) = event.get("watchguard_firebox.log.failure_count") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "watchguard_firebox.log.failure_count".into(),
                        message,
                    })?;
                event.set("watchguard_firebox.log.failure_count", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set(
            "_ingest.on_failure_processor_tag",
            "convert_failure_count_to_long",
        )?;
        if event
            .remove("watchguard_firebox.log.failure_count")
            .is_none()
        {
            return Err(TransformError::FieldNotFound {
                path: "watchguard_firebox.log.failure_count".into(),
            });
        }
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
    let _cond = { event.get_str("watchguard_firebox.log.ip_address") != Some("") };
    if _cond {
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("watchguard_firebox.log.ip_address") {
                if let Some(val) = event.get("watchguard_firebox.log.ip_address") {
                    let converted =
                        convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                            path: "watchguard_firebox.log.ip_address".into(),
                            message,
                        })?;
                    event.set("watchguard_firebox.log.ip_address", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set("_ingest.on_failure_processor_tag", "convert_ipaddr_to_ip")?;
            if event.remove("watchguard_firebox.log.ip_address").is_none() {
                return Err(TransformError::FieldNotFound {
                    path: "watchguard_firebox.log.ip_address".into(),
                });
            }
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
    let _cond = { event.get_str("watchguard_firebox.log.negotiation_ip") != Some("") };
    if _cond {
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("watchguard_firebox.log.negotiation_ip") {
                if let Some(val) = event.get("watchguard_firebox.log.negotiation_ip") {
                    let converted =
                        convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                            path: "watchguard_firebox.log.negotiation_ip".into(),
                            message,
                        })?;
                    event.set("watchguard_firebox.log.negotiation_ip", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set("_ingest.on_failure_processor_tag", "convert_nego_ip_to_ip")?;
            if event
                .remove("watchguard_firebox.log.negotiation_ip")
                .is_none()
            {
                return Err(TransformError::FieldNotFound {
                    path: "watchguard_firebox.log.negotiation_ip".into(),
                });
            }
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
    let _cond = { event.get_str("watchguard_firebox.log.new_ip") != Some("") };
    if _cond {
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("watchguard_firebox.log.new_ip") {
                if let Some(val) = event.get("watchguard_firebox.log.new_ip") {
                    let converted =
                        convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                            path: "watchguard_firebox.log.new_ip".into(),
                            message,
                        })?;
                    event.set("watchguard_firebox.log.new_ip", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set("_ingest.on_failure_processor_tag", "convert_new_ip_to_ip")?;
            if event.remove("watchguard_firebox.log.new_ip").is_none() {
                return Err(TransformError::FieldNotFound {
                    path: "watchguard_firebox.log.new_ip".into(),
                });
            }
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
    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("watchguard_firebox.log.new_mask") {
            if let Some(val) = event.get("watchguard_firebox.log.new_mask") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "watchguard_firebox.log.new_mask".into(),
                        message,
                    })?;
                event.set("watchguard_firebox.log.new_mask", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set(
            "_ingest.on_failure_processor_tag",
            "convert_new_mask_to_long",
        )?;
        if event.remove("watchguard_firebox.log.new_mask").is_none() {
            return Err(TransformError::FieldNotFound {
                path: "watchguard_firebox.log.new_mask".into(),
            });
        }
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
    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("watchguard_firebox.log.old_policy_position") {
            if let Some(val) = event.get("watchguard_firebox.log.old_policy_position") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "watchguard_firebox.log.old_policy_position".into(),
                        message,
                    })?;
                event.set("watchguard_firebox.log.old_policy_position", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set(
            "_ingest.on_failure_processor_tag",
            "convert_old_policy_position_to_long",
        )?;
        if event
            .remove("watchguard_firebox.log.old_policy_position")
            .is_none()
        {
            return Err(TransformError::FieldNotFound {
                path: "watchguard_firebox.log.old_policy_position".into(),
            });
        }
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
    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("watchguard_firebox.log.new_policy_position") {
            if let Some(val) = event.get("watchguard_firebox.log.new_policy_position") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "watchguard_firebox.log.new_policy_position".into(),
                        message,
                    })?;
                event.set("watchguard_firebox.log.new_policy_position", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set(
            "_ingest.on_failure_processor_tag",
            "convert_new_policy_position_to_long",
        )?;
        if event
            .remove("watchguard_firebox.log.new_policy_position")
            .is_none()
        {
            return Err(TransformError::FieldNotFound {
                path: "watchguard_firebox.log.new_policy_position".into(),
            });
        }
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
    let _cond = { event.get_str("watchguard_firebox.log.peer_address") != Some("") };
    if _cond {
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("watchguard_firebox.log.peer_address") {
                if let Some(val) = event.get("watchguard_firebox.log.peer_address") {
                    let converted =
                        convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                            path: "watchguard_firebox.log.peer_address".into(),
                            message,
                        })?;
                    event.set("watchguard_firebox.log.peer_address", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_peer_addr_to_ip",
            )?;
            if event
                .remove("watchguard_firebox.log.peer_address")
                .is_none()
            {
                return Err(TransformError::FieldNotFound {
                    path: "watchguard_firebox.log.peer_address".into(),
                });
            }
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
    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("watchguard_firebox.log.port") {
            if let Some(val) = event.get("watchguard_firebox.log.port") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "watchguard_firebox.log.port".into(),
                        message,
                    })?;
                event.set("watchguard_firebox.log.port", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set("_ingest.on_failure_processor_tag", "convert_port_to_long")?;
        if event.remove("watchguard_firebox.log.port").is_none() {
            return Err(TransformError::FieldNotFound {
                path: "watchguard_firebox.log.port".into(),
            });
        }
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
    let _cond = { event.get_str("watchguard_firebox.log.previous_ip") != Some("") };
    if _cond {
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("watchguard_firebox.log.previous_ip") {
                if let Some(val) = event.get("watchguard_firebox.log.previous_ip") {
                    let converted =
                        convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                            path: "watchguard_firebox.log.previous_ip".into(),
                            message,
                        })?;
                    event.set("watchguard_firebox.log.previous_ip", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set("_ingest.on_failure_processor_tag", "convert_pre_ip_to_ip")?;
            if event.remove("watchguard_firebox.log.previous_ip").is_none() {
                return Err(TransformError::FieldNotFound {
                    path: "watchguard_firebox.log.previous_ip".into(),
                });
            }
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
    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("watchguard_firebox.log.previous_mask") {
            if let Some(val) = event.get("watchguard_firebox.log.previous_mask") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "watchguard_firebox.log.previous_mask".into(),
                        message,
                    })?;
                event.set("watchguard_firebox.log.previous_mask", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set(
            "_ingest.on_failure_processor_tag",
            "convert_pre_mask_to_long",
        )?;
        if event
            .remove("watchguard_firebox.log.previous_mask")
            .is_none()
        {
            return Err(TransformError::FieldNotFound {
                path: "watchguard_firebox.log.previous_mask".into(),
            });
        }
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
    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("watchguard_firebox.log.reboot_hour") {
            if let Some(val) = event.get("watchguard_firebox.log.reboot_hour") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "watchguard_firebox.log.reboot_hour".into(),
                        message,
                    })?;
                event.set("watchguard_firebox.log.reboot_hour", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set("_ingest.on_failure_processor_tag", "convert_hour_to_long")?;
        if event.remove("watchguard_firebox.log.reboot_hour").is_none() {
            return Err(TransformError::FieldNotFound {
                path: "watchguard_firebox.log.reboot_hour".into(),
            });
        }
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
    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("watchguard_firebox.log.reboot_second") {
            if let Some(val) = event.get("watchguard_firebox.log.reboot_second") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "watchguard_firebox.log.reboot_second".into(),
                        message,
                    })?;
                event.set("watchguard_firebox.log.reboot_second", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set("_ingest.on_failure_processor_tag", "convert_second_to_long")?;
        if event
            .remove("watchguard_firebox.log.reboot_second")
            .is_none()
        {
            return Err(TransformError::FieldNotFound {
                path: "watchguard_firebox.log.reboot_second".into(),
            });
        }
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
    let _cond = { event.get_str("watchguard_firebox.log.source_ip") != Some("") };
    if _cond {
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("watchguard_firebox.log.source_ip") {
                if let Some(val) = event.get("watchguard_firebox.log.source_ip") {
                    let converted =
                        convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                            path: "watchguard_firebox.log.source_ip".into(),
                            message,
                        })?;
                    event.set("watchguard_firebox.log.source_ip", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set("_ingest.on_failure_processor_tag", "convert_src_ip_to_ip")?;
            if event.remove("watchguard_firebox.log.source_ip").is_none() {
                return Err(TransformError::FieldNotFound {
                    path: "watchguard_firebox.log.source_ip".into(),
                });
            }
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
    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("watchguard_firebox.log.source_port") {
            if let Some(val) = event.get("watchguard_firebox.log.source_port") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "watchguard_firebox.log.source_port".into(),
                        message,
                    })?;
                event.set("watchguard_firebox.log.source_port", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set(
            "_ingest.on_failure_processor_tag",
            "convert_src_port_to_long",
        )?;
        if event.remove("watchguard_firebox.log.source_port").is_none() {
            return Err(TransformError::FieldNotFound {
                path: "watchguard_firebox.log.source_port".into(),
            });
        }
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
    let _cond = { event.get_str("watchguard_firebox.log.static_ip") != Some("") };
    if _cond {
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("watchguard_firebox.log.static_ip") {
                if let Some(val) = event.get("watchguard_firebox.log.static_ip") {
                    let converted =
                        convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                            path: "watchguard_firebox.log.static_ip".into(),
                            message,
                        })?;
                    event.set("watchguard_firebox.log.static_ip", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_static_ip_to_ip",
            )?;
            if event.remove("watchguard_firebox.log.static_ip").is_none() {
                return Err(TransformError::FieldNotFound {
                    path: "watchguard_firebox.log.static_ip".into(),
                });
            }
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
    let _cond = { event.get_str("watchguard_firebox.log.virtual_ip_address") != Some("") };
    if _cond {
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("watchguard_firebox.log.virtual_ip_address") {
                if let Some(val) = event.get("watchguard_firebox.log.virtual_ip_address") {
                    let converted =
                        convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                            path: "watchguard_firebox.log.virtual_ip_address".into(),
                            message,
                        })?;
                    event.set("watchguard_firebox.log.virtual_ip_address", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_virtual_ip_to_ip",
            )?;
            if event
                .remove("watchguard_firebox.log.virtual_ip_address")
                .is_none()
            {
                return Err(TransformError::FieldNotFound {
                    path: "watchguard_firebox.log.virtual_ip_address".into(),
                });
            }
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
    if let Some(v) = event
        .get("watchguard_firebox.log.body")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("message", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.action")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("event.action", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.message")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("event.action", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.operation")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("event.action", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.update")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("event.action", v)?;
    }
    if event.has_value("event.action") {
        map_strings(event, "event.action", "event.action", str::to_lowercase)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.authentication_server")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("user.domain", v)?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.authentication_server") };
    if _cond {
        event.append_unique(
            "related.hosts",
            json!(
                event
                    .get("watchguard_firebox.log.authentication_server")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.domain")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("user.domain", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.certificate_subject")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("tls.server.x509.subject.distinguished_name", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.client_name")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("user.name", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.user_name")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("user.name", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.user_domain")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("user.domain", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.current_ca_certificate_version")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("tls.server.x509.version_number", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.new_ca_certificate_version")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("tls.server.x509.version_number", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.destination_ip")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("destination.ip", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.peer_address")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("destination.ip", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.virtual_ip_address")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("destination.ip", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.destination_port")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("destination.port", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.source_port")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("source.port", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.dev_name")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("observer.ingress.interface.name", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.device_id")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("device.id", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.interface_id")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("observer.ingress.interface.id", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.interface_name")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("observer.ingress.interface.alias", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.ip_address")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("source.ip", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.source_ip")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("source.ip", v)?;
    }
    if event.has_value("watchguard_firebox.log.mac_address") {
        gsub_field(
            event,
            "watchguard_firebox.log.mac_address",
            "watchguard_firebox.log.mac_address",
            cached_regex!(":"),
            "-",
        )?;
    }
    if event.has_value("watchguard_firebox.log.mac_address") {
        map_strings(
            event,
            "watchguard_firebox.log.mac_address",
            "watchguard_firebox.log.mac_address",
            str::to_uppercase,
        )?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.mac_address")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("source.mac", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.md5")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("file.hash.md5", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.path")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("file.path", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.policy_name")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("rule.name", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.port")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("source.port", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.reason")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("event.reason", v)?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.peer_address") };
    if _cond {
        event.append_unique(
            "related.ip",
            json!(
                event
                    .get("watchguard_firebox.log.peer_address")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.previous_ip") };
    if _cond {
        event.append_unique(
            "related.ip",
            json!(
                event
                    .get("watchguard_firebox.log.previous_ip")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.virtual_ip_address") };
    if _cond {
        event.append_unique(
            "related.ip",
            json!(
                event
                    .get("watchguard_firebox.log.virtual_ip_address")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.ip_address") };
    if _cond {
        event.append_unique(
            "related.ip",
            json!(
                event
                    .get("watchguard_firebox.log.ip_address")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.destination_ip") };
    if _cond {
        event.append_unique(
            "related.ip",
            json!(
                event
                    .get("watchguard_firebox.log.destination_ip")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.source_ip") };
    if _cond {
        event.append_unique(
            "related.ip",
            json!(
                event
                    .get("watchguard_firebox.log.source_ip")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.domain") };
    if _cond {
        event.append_unique(
            "related.hosts",
            json!(
                event
                    .get("watchguard_firebox.log.domain")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.user_domain") };
    if _cond {
        event.append_unique(
            "related.hosts",
            json!(
                event
                    .get("watchguard_firebox.log.user_domain")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.user_name") };
    if _cond {
        event.append_unique(
            "related.user",
            json!(
                event
                    .get("watchguard_firebox.log.user_name")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.client_name") };
    if _cond {
        event.append_unique(
            "related.user",
            json!(
                event
                    .get("watchguard_firebox.log.client_name")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.negotiation_ip") };
    if _cond {
        event.append_unique(
            "related.ip",
            json!(
                event
                    .get("watchguard_firebox.log.negotiation_ip")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.new_ip") };
    if _cond {
        event.append_unique(
            "related.ip",
            json!(
                event
                    .get("watchguard_firebox.log.new_ip")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.static_ip") };
    if _cond {
        event.append_unique(
            "related.ip",
            json!(
                event
                    .get("watchguard_firebox.log.static_ip")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.proxy_host") };
    if _cond {
        event.append_unique(
            "related.hosts",
            json!(
                event
                    .get("watchguard_firebox.log.proxy_host")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.md5") };
    if _cond {
        event.append_unique(
            "related.hash",
            json!(
                event
                    .get("watchguard_firebox.log.md5")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.package_release_time")
            && event.get_str("watchguard_firebox.log.package_release_time") != Some("")
    };
    if _cond {
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if let Some(date_str) =
                event.get_as_string("watchguard_firebox.log.package_release_time")
            {
                match parse_date_out(&date_str, &["EEE MMM dd HH:mm:ss yyyy"], None, None) {
                    Some(parsed) => {
                        event.set("watchguard_firebox.log.package_release_time", parsed)?
                    }
                    None => {
                        return Err(TransformError::ParseError {
                            path: "watchguard_firebox.log.package_release_time".into(),
                            message: format!("unable to parse date [{date_str}]"),
                        });
                    }
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "date")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "date_set_package_release_time",
            )?;
            if event
                .remove("watchguard_firebox.log.package_release_time")
                .is_none()
            {
                return Err(TransformError::FieldNotFound {
                    path: "watchguard_firebox.log.package_release_time".into(),
                });
            }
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
        event.has_value("watchguard_firebox.log.feature_expiration_date")
            && event.get_str("watchguard_firebox.log.feature_expiration_date") != Some("")
    };
    if _cond {
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if let Some(date_str) =
                event.get_as_string("watchguard_firebox.log.feature_expiration_date")
            {
                match parse_date_out(
                    &date_str,
                    &["EEE MMM dd HH:mm:ss yyyy", "EEE., MMM d, HH:mm:ss z yyyy"],
                    None,
                    None,
                ) {
                    Some(parsed) => {
                        event.set("watchguard_firebox.log.feature_expiration_date", parsed)?
                    }
                    None => {
                        return Err(TransformError::ParseError {
                            path: "watchguard_firebox.log.feature_expiration_date".into(),
                            message: format!("unable to parse date [{date_str}]"),
                        });
                    }
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "date")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "date_set_feature_expiration_date",
            )?;
            if event
                .remove("watchguard_firebox.log.feature_expiration_date")
                .is_none()
            {
                return Err(TransformError::FieldNotFound {
                    path: "watchguard_firebox.log.feature_expiration_date".into(),
                });
            }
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
        event.has_value("watchguard_firebox.log.user_response_time")
            && event.get_str("watchguard_firebox.log.user_response_time") != Some("")
    };
    if _cond {
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if let Some(date_str) = event.get_as_string("watchguard_firebox.log.user_response_time")
            {
                match parse_date_out(
                    &date_str,
                    &["yyyy-MM-dd HH:mm:ss Z", "yyyy-MM-dd HH:mm:ss"],
                    None,
                    None,
                ) {
                    Some(parsed) => {
                        event.set("watchguard_firebox.log.user_response_time", parsed)?
                    }
                    None => {
                        return Err(TransformError::ParseError {
                            path: "watchguard_firebox.log.user_response_time".into(),
                            message: format!("unable to parse date [{date_str}]"),
                        });
                    }
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "date")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "date_set_user_response_time",
            )?;
            if event
                .remove("watchguard_firebox.log.user_response_time")
                .is_none()
            {
                return Err(TransformError::FieldNotFound {
                    path: "watchguard_firebox.log.user_response_time".into(),
                });
            }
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
        event.has_value("watchguard_firebox.log.bootup_time")
            && event.get_str("watchguard_firebox.log.bootup_time") != Some("")
    };
    if _cond {
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if let Some(date_str) = event.get_as_string("watchguard_firebox.log.bootup_time") {
                match parse_date_out(
                    &date_str,
                    &["yyyy-MM-dd HH:mm:ss Z", "yyyy-MM-dd HH:mm:ss"],
                    None,
                    None,
                ) {
                    Some(parsed) => event.set("watchguard_firebox.log.bootup_time", parsed)?,
                    None => {
                        return Err(TransformError::ParseError {
                            path: "watchguard_firebox.log.bootup_time".into(),
                            message: format!("unable to parse date [{date_str}]"),
                        });
                    }
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "date")?;
            event.set("_ingest.on_failure_processor_tag", "date_set_bootup_time")?;
            if event.remove("watchguard_firebox.log.bootup_time").is_none() {
                return Err(TransformError::FieldNotFound {
                    path: "watchguard_firebox.log.bootup_time".into(),
                });
            }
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
    event.remove("_tmp_msg");
    event.remove("_tmp_user");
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
        event.remove("watchguard_firebox.log.action");
        event.remove("watchguard_firebox.log.authentication_server");
        event.remove("watchguard_firebox.log.certificate_subject");
        event.remove("watchguard_firebox.log.client_name");
        event.remove("watchguard_firebox.log.current_ca_certificate_version");
        event.remove("watchguard_firebox.log.destination_ip");
        event.remove("watchguard_firebox.log.destination_port");
        event.remove("watchguard_firebox.log.dev_name");
        event.remove("watchguard_firebox.log.device_id");
        event.remove("watchguard_firebox.log.domain");
        event.remove("watchguard_firebox.log.interface_id");
        event.remove("watchguard_firebox.log.interface_name");
        event.remove("watchguard_firebox.log.ip_address");
        event.remove("watchguard_firebox.log.mac_address");
        event.remove("watchguard_firebox.log.md5");
        event.remove("watchguard_firebox.log.message");
        event.remove("watchguard_firebox.log.new_ca_certificate_version");
        event.remove("watchguard_firebox.log.operation");
        event.remove("watchguard_firebox.log.path");
        event.remove("watchguard_firebox.log.peer_address");
        event.remove("watchguard_firebox.log.policy_name");
        event.remove("watchguard_firebox.log.port");
        event.remove("watchguard_firebox.log.reason");
        event.remove("watchguard_firebox.log.source_ip");
        event.remove("watchguard_firebox.log.source_port");
        event.remove("watchguard_firebox.log.update");
        event.remove("watchguard_firebox.log.user_domain");
        event.remove("watchguard_firebox.log.user_name");
        event.remove("watchguard_firebox.log.virtual_ip_address");
    }
    *ran_to_end = true;
    Ok(TransformResult::Continue)
}

fn steps_3(event: &mut dfe_runtime::Event, ran_to_end: &mut bool) -> Result<TransformResult> {
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3000-0029", "3000-002A"]
                .contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("IP address %{watchguard_firebox.log.ip_address} %{}", "")
                    .extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3000-003C"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Route look up on HTTP redirect host %{watchguard_firebox.log.ip_address} for policy \"%{watchguard_firebox.log.policy_name}\" failed, local redirect may not work%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3000-0040"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Idle timeout has occurred for blocked site %{watchguard_firebox.log.ip_address}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3000-0065"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!(
                    "User %{_tmp_user} used %{watchguard_firebox.log.quota_info}",
                    ""
                )
                .extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3000-012D"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!(
                    "Verify ARP entry for host at %{watchguard_firebox.log.ip_address}",
                    ""
                )
                .extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3000-012E"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                // Grok pattern: ^Cannot relearn system MAC address, possible loop or MAC spoofing, ip=%{IP:watchguard_firebox.log.ip_address}, mac=%{MAC:watchguard_firebox.log.mac}, interface=%{NUMBER:watchguard_firebox.log.interface_id}$
                if !cached_grok!("^Cannot relearn system MAC address, possible loop or MAC spoofing, ip=%{IP:watchguard_firebox.log.ip_address}, mac=%{MAC:watchguard_firebox.log.mac}, interface=%{NUMBER:watchguard_firebox.log.interface_id}$").extract_into(&input, event)? {
                return Err(TransformError::GrokNoMatch { value: input });
                }
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3100-0003"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Initiating GARP for %{watchguard_firebox.log.dev_name}", "")
                    .extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3100-000F"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Adding bridge %{watchguard_firebox.log.dev_name}", "")
                    .extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3100-0030"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("[%{watchguard_firebox.log.dev_name}] Sending interface status event, logical=%{watchguard_firebox.log.logical} link=%{watchguard_firebox.log.link} ip=%{watchguard_firebox.log.ip_address} mask=%{watchguard_firebox.log.mask}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3100-0031"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("[%{watchguard_firebox.log.dev_name}] Sending interface status event for link %{watchguard_firebox.log.link}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3100-0034"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("[%{watchguard_firebox.log.dev_name} (%{watchguard_firebox.log.interface_name})] External Interface %{watchguard_firebox.log.operation} IP address%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3100-0035"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("[%{watchguard_firebox.log.dev_name} (%{watchguard_firebox.log.interface_name})] Ignoring unknown address operation %{watchguard_firebox.log.operation}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3100-0038"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!(
                    "[Cluster] Traffic signal become %{watchguard_firebox.log.status}",
                    ""
                )
                .extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3100-0036", "3100-0037", "3100-003D"]
                .contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!(
                    "[Cluster] %{} role %{watchguard_firebox.log.cluster_role}",
                    ""
                )
                .extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3100-004F"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!(
                    "[ECMP] Fix up %{watchguard_firebox.log.num} multipath gateway successfully%{}",
                    ""
                )
                .extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3100-005B"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!(
                    "Updating %{watchguard_firebox.log.interface_name} secondary IP (s) setting%{}",
                    ""
                )
                .extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3100-0070"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("[Cluster] Clean up stale IP connections with expired address %{watchguard_firebox.log.ip_address} for PPPoE interface %{watchguard_firebox.log.dev_name}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3113-0001"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Capture stopped, %{watchguard_firebox.log.reason}", "")
                    .extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["5A00-0001"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Response from server: %{watchguard_firebox.log.response} (%{watchguard_firebox.log.return_code})%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["5A00-0002"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Resolved domain %{watchguard_firebox.log.domain} to %{watchguard_firebox.log.dns_ip_address}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["5A00-0003", "5A00-0004"]
                .contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("%{} to: %{watchguard_firebox.log.server_name} / %{watchguard_firebox.log.server_ip}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["5A00-0005"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!(
                    "Activating DynDNS on interface: %{watchguard_firebox.log.interface_name}",
                    ""
                )
                .extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["5A00-0007"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!(
                    "Could not resolve server: %{watchguard_firebox.log.server_name}",
                    ""
                )
                .extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["5A00-0008"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Could not connect to %{watchguard_firebox.log.server_name} / %{watchguard_firebox.log.server_ip}, %{watchguard_firebox.log.reason}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["5A00-0009"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("%{} server: %{watchguard_firebox.log.server_name} / %{watchguard_firebox.log.server_ip}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["5A00-000A"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("%{} server %{watchguard_firebox.log.server_name} / %{watchguard_firebox.log.server_ip}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["5A00-000B"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!(
                    "Invalid response from server (%{watchguard_firebox.log.return_code})%{}",
                    ""
                )
                .extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["5A00-000C"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!(
                    "Next update is on %{watchguard_firebox.log.next_update_time}",
                    ""
                )
                .extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["5A00-000D"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Sending update request (%{watchguard_firebox.log.bytes} bytes): %{watchguard_firebox.log.content}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["5501-001C"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                // Grok pattern: ^USB auto restore failed %{GREEDYDATA:watchguard_firebox.log.reason}$
                // Grok pattern: ^USB auto restore failed due to %{GREEDYDATA:watchguard_firebox.log.reason}$
                if !extract_first_match(
                    &[
                        cached_grok!(
                            "^USB auto restore failed %{GREEDYDATA:watchguard_firebox.log.reason}$"
                        ),
                        cached_grok!(
                            "^USB auto restore failed due to %{GREEDYDATA:watchguard_firebox.log.reason}$"
                        ),
                    ],
                    &input,
                    event,
                )? {
                    return Err(TransformError::GrokNoMatch { value: input });
                }
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["5A00-0006"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                // Grok pattern: ^Received reply: %{WORD:watchguard_firebox.log.reply_protocol}/%{NUMBER:watchguard_firebox.log.http_version} %{NUMBER:watchguard_firebox.log.http_status:long} %{DATA} Date: %{DATA:watchguard_firebox.log.reply_time} Server:%{DATA} %{IP:watchguard_firebox.log.reply_ip}$
                if !cached_grok!("^Received reply: %{WORD:watchguard_firebox.log.reply_protocol}/%{NUMBER:watchguard_firebox.log.http_version} %{NUMBER:watchguard_firebox.log.http_status:long} %{DATA} Date: %{DATA:watchguard_firebox.log.reply_time} Server:%{DATA} %{IP:watchguard_firebox.log.reply_ip}$").extract_into(&input, event)? {
                return Err(TransformError::GrokNoMatch { value: input });
                }
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["5501-000C"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Device %{watchguard_firebox.log.restore_type} restore from %{watchguard_firebox.log.image_source} image failed %{watchguard_firebox.log.reason}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["5501-000D"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!(
                    "Creation of USB auto restore image failed %{watchguard_firebox.log.reason}",
                    ""
                )
                .extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["5501-0010"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!(
                    "USB drive format operation was %{watchguard_firebox.log.result}",
                    ""
                )
                .extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["5501-0014"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!(
                    "%{} system diagnostic file to %{watchguard_firebox.log.device} failed%{}",
                    ""
                )
                .extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["5501-0017"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("%{} system diagnostic file to %{watchguard_firebox.log.device} successfully%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["5501-001B"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("System backup to %{watchguard_firebox.log.destination_device} failed %{watchguard_firebox.log.reason}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3A00-000A"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Member %{watchguard_firebox.log.member_id} Virtual Router with cluster ID %{watchguard_firebox.log.cluster_id} changed state to master due to %{watchguard_firebox.log.notification_gap_duration} second notification gap from current master with IP %{watchguard_firebox.log.ip_address}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3800-0002"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                // Grok pattern: ^A DHCP server is interfering with static address assignment of cluster IP address %{IP:watchguard_firebox.log.ip_address} on eth%{NUMBER:watchguard_firebox.log.port}. Disable DHCP server access to eth%{NUMBER:watchguard_firebox.log.port}.
                if !cached_grok!("^A DHCP server is interfering with static address assignment of cluster IP address %{IP:watchguard_firebox.log.ip_address} on eth%{NUMBER:watchguard_firebox.log.port}. Disable DHCP server access to eth%{NUMBER:watchguard_firebox.log.port}.").extract_into(&input, event)? {
                return Err(TransformError::GrokNoMatch { value: input });
                }
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3800-025C"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Cluster member %{watchguard_firebox.log.member_id} received updated configuration; version %{watchguard_firebox.log.version}.%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3B00-0001"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Cluster channel from member %{watchguard_firebox.log.member_id} to master is %{watchguard_firebox.log.state}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && [
                "3A00-0004",
                "3A00-0005",
                "3A00-0006",
                "3A00-0007",
                "3A00-0008",
                "3A00-000B",
            ]
            .contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!(
                    "Virtual Router with cluster ID %{watchguard_firebox.log.cluster_id} %{}",
                    ""
                )
                .extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["3800-0004", "3B00-0002", "3800-0003"]
                .contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!(
                    "Cluster interface %{watchguard_firebox.log.interface_name} %{}",
                    ""
                )
                .extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && [
                "0203-0002",
                "0203-0003",
                "0203-0004",
                "0203-0005",
                "0203-0006",
                "0203-0007",
                "0203-0008",
                "0203-0009",
                "0203-000A",
                "0203-000B",
                "0203-000C",
                "0203-000D",
                "0203-000E",
                "0203-000F",
                "0203-0010",
                "0203-0011",
                "0203-0012",
                "0203-0015",
                "0203-0017",
                "0203-0018",
                "0203-0019",
                "0203-0020",
                "0203-0026",
                "0203-0027",
                "0203-0028",
                "0203-0029",
                "0203-002A",
                "0203-002B",
            ]
            .contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("IKE phase-1 negotiation from %{watchguard_firebox.log.local_address}:%{watchguard_firebox.log.local_address_port} to %{watchguard_firebox.log.peer_address}:%{watchguard_firebox.log.peer_address_port} failed. %{_tmp_msg}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && [
                "0205-0002",
                "0205-0003",
                "0205-0004",
                "0205-0005",
                "0205-0006",
                "0205-0007",
                "0205-0008",
                "0205-000A",
                "0205-000B",
                "0205-000C",
                "0205-000D",
                "0205-000E",
            ]
            .contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("IKE phase-2 negotiation from %{watchguard_firebox.log.local_address}:%{watchguard_firebox.log.local_address_port} to %{watchguard_firebox.log.peer_address}:%{watchguard_firebox.log.peer_address_port} failed. %{_tmp_msg}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["0203-0021", "0203-0022", "0203-0023", "0203-0024"]
                .contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Remote gateway '%{watchguard_firebox.log.gateway_endpoint}' with IP %{watchguard_firebox.log.peer_address}:%{watchguard_firebox.log.peer_address_port} %{_tmp_msg}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && [
                "021A-0001",
                "021A-0002",
                "021A-0003",
                "021A-0004",
                "021A-0005",
                "021A-001C",
            ]
            .contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Dropped IKEv2 %{watchguard_firebox.log.exchange_type} message from %{watchguard_firebox.log.peer_address}:%{watchguard_firebox.log.peer_address_port}. %{_tmp_msg}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && [
                "021A-0006",
                "021A-0007",
                "021A-0008",
                "021A-0009",
                "021A-0019",
                "021A-001A",
                "021A-000C",
                "021A-000D",
                "021A-0016",
                "021A-000A",
                "021A-000B",
                "021A-000F",
                "021A-0010",
                "021A-0015",
                "021A-0012",
                "021A-0013",
                "021A-0014",
                "021A-0018",
                "021A-0011",
                "021A-001E",
                "021A-001F",
                "021A-0020",
            ]
            .contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("IKEv2 %{watchguard_firebox.log.exchange_type} exchange from %{watchguard_firebox.log.local_address}:%{watchguard_firebox.log.local_address_port} to %{watchguard_firebox.log.peer_address}:%{watchguard_firebox.log.peer_address_port} failed. %{_tmp_msg}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["0200-0002"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Could not read %{watchguard_firebox.log.certificate_type} certificate with [%{watchguard_firebox.log.certificate_id}] ID%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["0202-0001"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Virtual IP address from '%{watchguard_firebox.log.pool_name}' address pool is not available for Mobile VPN with IPSec user '%{_tmp_user}'%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["0203-0002", "0203-0003"]
                .contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("_tmp_msg") {
                cached_dissect!("GatewayEndpoint='%{watchguard_firebox.log.gateway_endpoint}' Reason=Received '%{watchguard_firebox.log.exchange_type}' exchange type. %{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["0203-0004"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("_tmp_msg") {
                cached_dissect!("GatewayEndpoint='%{watchguard_firebox.log.gateway_endpoint}' Reason=Received DH group %{watchguard_firebox.log.received_value}, expecting %{watchguard_firebox.log.expected_value}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["0208-0001"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("%{watchguard_firebox.log.tunnel_type} phase-1 %{watchguard_firebox.log.negotiation_mode} completed successfully as %{watchguard_firebox.log.negotiation_role} for '%{watchguard_firebox.log.gateway_endpoint}' gateway endpoint. localgw:%{watchguard_firebox.log.source_ip}:%{watchguard_firebox.log.source_port} remotegw:%{watchguard_firebox.log.destination_ip}:%{watchguard_firebox.log.destination_port} SA ID:%{watchguard_firebox.log.p1_sa_id}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["0203-0005"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("_tmp_msg") {
                cached_dissect!("GatewayEndpoint='%{watchguard_firebox.log.gateway_endpoint}' Reason=Received hash %{watchguard_firebox.log.received}, expecting %{watchguard_firebox.log.expected}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["021A-000A"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("_tmp_msg") {
                cached_dissect!("GatewayEndpoint='%{watchguard_firebox.log.gateway_endpoint}'. Reason=Received message on wrong interface '%{watchguard_firebox.log.received_interface}' (index:%{watchguard_firebox.log.received_interface_index}). Expecting it to be received on '%{watchguard_firebox.log.expected_interface}'.%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["021A-0001", "021A-0006", "0203-000F", "0203-0010"]
                .contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("_tmp_msg") {
                cached_dissect!("Reason=%{watchguard_firebox.log.reason}", "")
                    .extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && [
                "0205-0002",
                "0205-000B",
                "0205-000C",
                "0205-000D",
                "0205-000E",
            ]
            .contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("_tmp_msg") {
                cached_dissect!("Tunnel='%{watchguard_firebox.log.tunnel_name}' Reason=%{watchguard_firebox.log.reason}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["0203-0006"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("_tmp_msg") {
                cached_dissect!("GatewayEndpoint='%{watchguard_firebox.log.gateway_endpoint}' Reason=Received encryption %{watchguard_firebox.log.received}, expecting %{watchguard_firebox.log.expected}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["0203-0007"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("_tmp_msg") {
                cached_dissect!("GatewayEndpoint='%{watchguard_firebox.log.gateway_endpoint}' Reason=Received authentication method %{watchguard_firebox.log.received}, expecting %{watchguard_firebox.log.expected}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["0203-0008"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("_tmp_msg") {
                cached_dissect!("GatewayEndpoint='%{watchguard_firebox.log.gateway_endpoint}' Reason=Received AES key length %{watchguard_firebox.log.received_value}, expecting %{watchguard_firebox.log.expected_value}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["0203-0027"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("_tmp_msg") {
                cached_dissect!("GatewayEndpoint='%{watchguard_firebox.log.gateway_endpoint}' Reason=Failed to get ID information from certificate %{watchguard_firebox.log.certificate_id}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["0203-0028"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("_tmp_msg") {
                cached_dissect!("Reason=Received IKE message on wrong interface '%{watchguard_firebox.log.received_interface}'(index:%{watchguard_firebox.log.received_interface_index}). Expecting it to be received on '%{watchguard_firebox.log.expected_interface}'.%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["0203-002B"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("_tmp_msg") {
                // Grok pattern: ^GatewayEndpoint='%{DATA:watchguard_firebox.log.gateway_endpoint}' Reason=Received message with wrong interface IP address %{IP:watchguard_firebox.log.received_ip}. Expecting peer to use remote gateway endpoint IP address %{IP:watchguard_firebox.log.expected_ip}.$
                if !cached_grok!("^GatewayEndpoint='%{DATA:watchguard_firebox.log.gateway_endpoint}' Reason=Received message with wrong interface IP address %{IP:watchguard_firebox.log.received_ip}. Expecting peer to use remote gateway endpoint IP address %{IP:watchguard_firebox.log.expected_ip}.$").extract_into(&input, event)? {
                return Err(TransformError::GrokNoMatch { value: input });
                }
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["0203-0013"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("IKE phase-1 negotiation from %{watchguard_firebox.log.source_ip}:%{watchguard_firebox.log.source_port} to %{watchguard_firebox.log.destination_ip}:%{watchguard_firebox.log.destination_port} failed. - %{watchguard_firebox.log.reason}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["021A-001B"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("IKEv2 exchange from %{watchguard_firebox.log.local_address}:%{watchguard_firebox.log.local_address_port} to %{watchguard_firebox.log.peer_address}:%{watchguard_firebox.log.peer_address_port} failed. GatewayEndpoint='%{watchguard_firebox.log.gateway_endpoint}'. Reason=No response for %{watchguard_firebox.log.msg_info} message. Check the connection between the local and remote gateway endpoints.%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["0203-0014"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Received '%{watchguard_firebox.log.info_msg}' message from %{watchguard_firebox.log.peer_address}:%{watchguard_firebox.log.peer_address_port} for '%{watchguard_firebox.log.gateway_endpoint}' gateway endpoint. Check VPN IKE diagnostic log messages on the remote gateway endpoint for more information.%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["0205-0003"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("_tmp_msg") {
                cached_dissect!("Tunnel='%{watchguard_firebox.log.tunnel_name}' Reason=Received protocol '%{watchguard_firebox.log.received_proto}'. Expecting '%{watchguard_firebox.log.expected_protocol}' in phase-2 proposal.%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["0205-0004"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("_tmp_msg") {
                cached_dissect!("Tunnel='%{watchguard_firebox.log.tunnel_name}' Reason=Received AH authentication %{watchguard_firebox.log.received}, expecting %{watchguard_firebox.log.expected}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["0205-0005"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("_tmp_msg") {
                cached_dissect!("Tunnel='%{watchguard_firebox.log.tunnel_name}' Reason=Received ESP encryption %{watchguard_firebox.log.received}, expecting %{watchguard_firebox.log.expected}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["0205-0006"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("_tmp_msg") {
                cached_dissect!("Tunnel='%{watchguard_firebox.log.tunnel_name}' Reason=Received PFS DH group %{watchguard_firebox.log.received_value}, expecting %{watchguard_firebox.log.expected_value}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["0205-0007"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("_tmp_msg") {
                cached_dissect!("Tunnel='%{watchguard_firebox.log.tunnel_name}' Reason=Received ESP authentication %{watchguard_firebox.log.received}, expecting %{watchguard_firebox.log.expected}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["0205-0008"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("_tmp_msg") {
                cached_dissect!("Tunnel='%{watchguard_firebox.log.tunnel_name}' Reason=Received AES key length %{watchguard_firebox.log.received_value}, expecting %{watchguard_firebox.log.expected_value}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["0205-000A"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("_tmp_msg") {
                cached_dissect!("Gateway='%{watchguard_firebox.log.gateway}' Reason=No matching tunnel route for peer proposed local:%{watchguard_firebox.log.tr_local} remote:%{watchguard_firebox.log.tr_remote}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["0203-0021", "0203-0023"]
                .contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("_tmp_msg") {
                cached_dissect!(
                    "%{} message. %{watchguard_firebox.log.retry_count} retries left%{}",
                    ""
                )
                .extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["0203-0022", "0203-0024"]
                .contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("_tmp_msg") {
                cached_dissect!(
                    "presumed dead due to %{} failure. %{watchguard_firebox.log.action}",
                    ""
                )
                .extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["0203-0016"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Rejected MUVPN IPSec user from %{watchguard_firebox.log.peer_address} because maximum allowed user connections has been reached. Maximum:%{watchguard_firebox.log.max_user_connection}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["0205-000F"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Rejected %{} from %{watchguard_firebox.log.peer_address}:%{watchguard_firebox.log.peer_address_port} because '%{watchguard_firebox.log.gateway_endpoint}' is not the preferred IKE gateway endpoint.%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["0203-0025"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Received IKE message from %{watchguard_firebox.log.peer_address}:%{watchguard_firebox.log.peer_address_port} for unknown P1 SA. Sending delete message to remote gateway '%{watchguard_firebox.log.gateway}'.%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["0205-0010"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Received '%{watchguard_firebox.log.info_msg}' message from %{watchguard_firebox.log.peer_address}:%{watchguard_firebox.log.peer_address_port} for '%{watchguard_firebox.log.tunnel_name}' tunnel. Check VPN IKE diagnostic log messages on the remote gateway endpoint for more information.%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["0205-0011"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Dropped a simultaneous phase-2 negotiation from the peer %{watchguard_firebox.log.peer_address}:%{watchguard_firebox.log.peer_address_port}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["0206-0001"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Received XAuth failed notification from %{watchguard_firebox.log.peer_address}:%{watchguard_firebox.log.peer_address_port}. Group:'%{watchguard_firebox.log.gateway}'%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["0206-0002", "0206-0003"]
                .contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("Rejected phase-1 authentication method %{watchguard_firebox.log.authentication_method} from %{watchguard_firebox.log.peer_address}:%{watchguard_firebox.log.peer_address_port}, %{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["0206-0004"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("XAuth negotiation from %{watchguard_firebox.log.peer_address}:%{watchguard_firebox.log.peer_address_port} failed due to a mismatched XAuthMode.%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["0206-0005"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("MUVPN user authentication failed due to unresponsive peer at %{watchguard_firebox.log.peer_address}:%{watchguard_firebox.log.peer_address_port}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["0206-0006"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!(
                    "MUVPN user '%{_tmp_user}' is authenticated without group information.%{}",
                    ""
                )
                .extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["0206-0007"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("MUVPN user '%{_tmp_user}' is a member of '%{watchguard_firebox.log.group_name}' group.%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["021A-0004"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("_tmp_msg") {
                cached_dissect!("GatewayEndpoint='%{watchguard_firebox.log.gateway_endpoint}'. Reason=IKE SA is in %{watchguard_firebox.log.ikev2_ikesa_state} state.%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["021A-001C"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("_tmp_msg") {
                cached_dissect!("Gateway-Endpoint='%{watchguard_firebox.log.gateway_endpoint}'. Reason=Waiting for the %{watchguard_firebox.log.user_auth_protocol} user authentication result.%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["021A-0002"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("_tmp_msg") {
                cached_dissect!("Reason=IKE SA not found to handle message with message ID %{watchguard_firebox.log.received_message_id}.%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["021A-0003"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("_tmp_msg") {
                cached_dissect!("Reason='%{watchguard_firebox.log.gateway_endpoint}' gateway endpoint not found to handle message with message ID %{watchguard_firebox.log.received_message_id}.%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["021A-0005"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("_tmp_msg") {
                cached_dissect!("GatewayEndpoint='%{watchguard_firebox.log.gateway_endpoint}'. Reason=Invalid message ID in %{watchguard_firebox.log.req_or_resp} message.%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["021A-0010", "021A-000F"]
                .contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("_tmp_msg") {
                // Grok pattern: ^GatewayEndpoint='%{DATA:watchguard_firebox.log.gateway_endpoint}'. Reason=DH-Group %{NUMBER:watchguard_firebox.log.received_dh_group:long} in the KE payload does not match DH-Group %{NUMBER:watchguard_firebox.log.selected_dh_group:long} selected in the %{DATA:watchguard_firebox.log.msg_info} proposal.$
                // Grok pattern: ^Tunnel='%{DATA:watchguard_firebox.log.tunnel_name}'. Reason=DH-Group %{NUMBER:watchguard_firebox.log.received_dh_group:long} in the KE payload does not match DH-Group %{NUMBER:watchguard_firebox.log.selected_dh_group:long} selected in the %{DATA:watchguard_firebox.log.msg_info} proposal.$
                if !extract_first_match(
                    &[
                        cached_grok!(
                            "^GatewayEndpoint='%{DATA:watchguard_firebox.log.gateway_endpoint}'. Reason=DH-Group %{NUMBER:watchguard_firebox.log.received_dh_group:long} in the KE payload does not match DH-Group %{NUMBER:watchguard_firebox.log.selected_dh_group:long} selected in the %{DATA:watchguard_firebox.log.msg_info} proposal.$"
                        ),
                        cached_grok!(
                            "^Tunnel='%{DATA:watchguard_firebox.log.tunnel_name}'. Reason=DH-Group %{NUMBER:watchguard_firebox.log.received_dh_group:long} in the KE payload does not match DH-Group %{NUMBER:watchguard_firebox.log.selected_dh_group:long} selected in the %{DATA:watchguard_firebox.log.msg_info} proposal.$"
                        ),
                    ],
                    &input,
                    event,
                )? {
                    return Err(TransformError::GrokNoMatch { value: input });
                }
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["021A-0011"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("_tmp_msg") {
                cached_dissect!("GatewayEndpoint='%{watchguard_firebox.log.gateway_endpoint}'. Reason=Received unacceptable traffic selector in %{watchguard_firebox.log.msg_info}.%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["021A-0012"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("_tmp_msg") {
                cached_dissect!("GatewayEndpoint='%{watchguard_firebox.log.gateway_endpoint}'. Reason=Received authentication method %{watchguard_firebox.log.received}, expecting %{watchguard_firebox.log.expected}.%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["021A-0016"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("_tmp_msg") {
                cached_dissect!("Tunnel='%{watchguard_firebox.log.tunnel_name}'. Reason=Received %{watchguard_firebox.log.notify_msg} message.%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["021A-0015"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("_tmp_msg") {
                cached_dissect!("GatewayEndpoint='%{watchguard_firebox.log.gateway_endpoint}'. Reason=Received %{watchguard_firebox.log.notify_msg} message.%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["021A-0019"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("_tmp_msg") {
                cached_dissect!("Tunnel='%{watchguard_firebox.log.tunnel_name}'. Reason=Peer proposed invalid SPI in %{watchguard_firebox.log.msg_info}.%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["021A-001A"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("_tmp_msg") {
                cached_dissect!("Tunnel='%{watchguard_firebox.log.tunnel_name}'. Reason=Could not find child SA by received SPI %{watchguard_firebox.log.spi} in %{watchguard_firebox.log.msg_info}.%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["2500-0000", "2500-0001"]
                .contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                // Grok pattern: ^%{DATA:watchguard_firebox.log.vpn_user_type} (?:%{USERNAME:watchguard_firebox.log.user_name}|%{EMAILADDRESS:watchguard_firebox.log.user_email}) logged in. Virtual IP address is %{IP:watchguard_firebox.log.virtual_ip_address}. Real IP address is %{IP:watchguard_firebox.log.real_ip_address}.$
                // Grok pattern: ^%{DATA:watchguard_firebox.log.vpn_user_type} (?:%{USERNAME:watchguard_firebox.log.user_name}|%{EMAILADDRESS:watchguard_firebox.log.user_email}) logged off. Virtual IP address is %{IP:watchguard_firebox.log.virtual_ip_address}.$
                if !extract_first_match(
                    &[
                        cached_grok!(
                            "^%{DATA:watchguard_firebox.log.vpn_user_type} (?:%{USERNAME:watchguard_firebox.log.user_name}|%{EMAILADDRESS:watchguard_firebox.log.user_email}) logged in. Virtual IP address is %{IP:watchguard_firebox.log.virtual_ip_address}. Real IP address is %{IP:watchguard_firebox.log.real_ip_address}.$"
                        ),
                        cached_grok!(
                            "^%{DATA:watchguard_firebox.log.vpn_user_type} (?:%{USERNAME:watchguard_firebox.log.user_name}|%{EMAILADDRESS:watchguard_firebox.log.user_email}) logged off. Virtual IP address is %{IP:watchguard_firebox.log.virtual_ip_address}.$"
                        ),
                    ],
                    &input,
                    event,
                )? {
                    return Err(TransformError::GrokNoMatch { value: input });
                }
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["021A-001F"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("_tmp_msg") {
                // Grok pattern: ^GatewayEndpoint='%{DATA:watchguard_firebox.log.gateway_endpoint}'. Reason=Received message with wrong interface IP address %{IP:watchguard_firebox.log.received_ip}. Expecting peer to use remote gateway endpoint IP address %{IP:watchguard_firebox.log.expected_ip}.$
                if !cached_grok!("^GatewayEndpoint='%{DATA:watchguard_firebox.log.gateway_endpoint}'. Reason=Received message with wrong interface IP address %{IP:watchguard_firebox.log.received_ip}. Expecting peer to use remote gateway endpoint IP address %{IP:watchguard_firebox.log.expected_ip}.$").extract_into(&input, event)? {
                return Err(TransformError::GrokNoMatch { value: input });
                }
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["021A-0020"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("_tmp_msg") {
                // Grok pattern: ^Gateway-Endpoint='%{DATA:watchguard_firebox.log.gateway_endpoint}'. Reason=Received message with the wrong interface IP address %{IP:watchguard_firebox.log.received_ip}. Expecting peer to use remote gateway endpoint IP address %{IP:watchguard_firebox.log.expected_ip}.$
                if !cached_grok!("^Gateway-Endpoint='%{DATA:watchguard_firebox.log.gateway_endpoint}'. Reason=Received message with the wrong interface IP address %{IP:watchguard_firebox.log.received_ip}. Expecting peer to use remote gateway endpoint IP address %{IP:watchguard_firebox.log.expected_ip}.$").extract_into(&input, event)? {
                return Err(TransformError::GrokNoMatch { value: input });
                }
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["021A-0013"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("_tmp_msg") {
                // Grok pattern: ^(?:GatewayEndpoint='%{DATA:watchguard_firebox.log.gateway_endpoint}'.)? Reason=Remote gateway endpoint %{DATA:watchguard_firebox.log.authentication_method} authentication failed.$
                if !cached_grok!("^(?:GatewayEndpoint='%{DATA:watchguard_firebox.log.gateway_endpoint}'.)? Reason=Remote gateway endpoint %{DATA:watchguard_firebox.log.authentication_method} authentication failed.$").extract_into(&input, event)? {
                return Err(TransformError::GrokNoMatch { value: input });
                }
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["021A-0017"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("IKEv2 IKE SA established successfully as %{watchguard_firebox.log.exchange_role} for '%{watchguard_firebox.log.gateway_endpoint}' gateway endpoint. local-gw:%{watchguard_firebox.log.local_address}:%{watchguard_firebox.log.local_address_port} remote-gw:%{watchguard_firebox.log.peer_address}:%{watchguard_firebox.log.peer_address_port} SA ID:%{watchguard_firebox.log.sa_id}.%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && [
                "0203-0017",
                "0203-0018",
                "0203-0019",
                "0203-0009",
                "0203-000A",
                "0203-000C",
                "0203-000B",
                "0203-000D",
                "0203-000E",
                "0203-0011",
                "0203-0012",
                "0203-0015",
                "0203-0020",
                "0203-0026",
                "0203-0029",
                "0203-002A",
                "021A-0007",
                "021A-0008",
                "021A-0009",
                "021A-000B",
                "021A-000C",
                "021A-000D",
                "021A-0014",
            ]
            .contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("_tmp_msg") {
                // Grok pattern: ^GatewayEndpoint='%{DATA:watchguard_firebox.log.gateway_endpoint}' Reason=%{GREEDYDATA:watchguard_firebox.log.reason}
                // Grok pattern: ^GatewayEndpoint='%{DATA:watchguard_firebox.log.gateway_endpoint}'. Reason=%{GREEDYDATA:watchguard_firebox.log.reason}
                // Grok pattern: ^Gateway-Endpoint='%{DATA:watchguard_firebox.log.gateway_endpoint}' Reason=%{GREEDYDATA:watchguard_firebox.log.reason}
                if !extract_first_match(
                    &[
                        cached_grok!(
                            "^GatewayEndpoint='%{DATA:watchguard_firebox.log.gateway_endpoint}' Reason=%{GREEDYDATA:watchguard_firebox.log.reason}"
                        ),
                        cached_grok!(
                            "^GatewayEndpoint='%{DATA:watchguard_firebox.log.gateway_endpoint}'. Reason=%{GREEDYDATA:watchguard_firebox.log.reason}"
                        ),
                        cached_grok!(
                            "^Gateway-Endpoint='%{DATA:watchguard_firebox.log.gateway_endpoint}' Reason=%{GREEDYDATA:watchguard_firebox.log.reason}"
                        ),
                    ],
                    &input,
                    event,
                )? {
                    return Err(TransformError::GrokNoMatch { value: input });
                }
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["5B01-0004", "5B01-0005"]
                .contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("%{} user '%{_tmp_user}', virtual IP address '%{watchguard_firebox.log.virtual_ip_address}'.%{}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["021A-001E"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("IKEv2 %{watchguard_firebox.log.exchange_type} EAP exchange from %{watchguard_firebox.log.local_address}:%{watchguard_firebox.log.local_address_port} to %{watchguard_firebox.log.peer_address}:%{watchguard_firebox.log.peer_address_port} failed. Gateway-Endpoint='%{watchguard_firebox.log.gateway_endpoint}'. Reason=%{watchguard_firebox.log.reason}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["021A-000E"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("IKEv2 %{watchguard_firebox.log.exchange_type} exchange from %{watchguard_firebox.log.local_address}:%{watchguard_firebox.log.local_address_port} to %{watchguard_firebox.log.peer_address}:%{watchguard_firebox.log.peer_address_port} failed. GatewayEndpoint='%{watchguard_firebox.log.gateway_endpoint}'. Reason=%{watchguard_firebox.log.msg_info}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["021A-0018"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                cached_dissect!("IKEv2 %{watchguard_firebox.log.exchange_type} exchange from %{watchguard_firebox.log.local_address}:%{watchguard_firebox.log.local_address_port} to %{watchguard_firebox.log.peer_address}:%{watchguard_firebox.log.peer_address_port} failed. Tunnel='%{watchguard_firebox.log.tunnel_name}'. Reason=%{watchguard_firebox.log.msg_info}", "").extract_into(&input, event)?;
            }
            Ok(())
        })();
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.msg_id")
            && ["021A-001D"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                // Grok pattern: ^IKEv2 %{DATA:watchguard_firebox.log.exchange_type} exchange from %{IP:watchguard_firebox.log.local_address}:?(%{NUMBER:watchguard_firebox.log.local_address_port:long})? to %{IP:watchguard_firebox.log.peer_address}:?(%{NUMBER:watchguard_firebox.log.peer_address_port:long})? failed. Gateway-Endpoint='%{DATA:watchguard_firebox.log.gateway_endpoint}'. Reason=The Mobile VPN with IKEv2 profile is not enabled.$
                if !cached_grok!("^IKEv2 %{DATA:watchguard_firebox.log.exchange_type} exchange from %{IP:watchguard_firebox.log.local_address}:?(%{NUMBER:watchguard_firebox.log.local_address_port:long})? to %{IP:watchguard_firebox.log.peer_address}:?(%{NUMBER:watchguard_firebox.log.peer_address_port:long})? failed. Gateway-Endpoint='%{DATA:watchguard_firebox.log.gateway_endpoint}'. Reason=The Mobile VPN with IKEv2 profile is not enabled.$").extract_into(&input, event)? {
                return Err(TransformError::GrokNoMatch { value: input });
                }
            }
            Ok(())
        })();
    }
    // ignore_failure: true
    let _ = (|| -> Result<()> {
        if let Some(input) = event.get_string("_tmp_user") {
            // Grok pattern: ^%{HOSTNAME:watchguard_firebox.log.user_domain}\\\\%{USERNAME:watchguard_firebox.log.user_name}$
            // Grok pattern: ^%{HOSTNAME:watchguard_firebox.log.user_domain}\\\\\\\\%{USERNAME:watchguard_firebox.log.user_name}$
            // Grok pattern: ^%{USERNAME:watchguard_firebox.log.user_name}@%{HOSTNAME:watchguard_firebox.log.user_domain}$
            // Grok pattern: ^%{USERNAME:watchguard_firebox.log.user_name}$
            if !extract_first_match(
                &[
                    cached_grok!(
                        "^%{HOSTNAME:watchguard_firebox.log.user_domain}\\\\%{USERNAME:watchguard_firebox.log.user_name}$"
                    ),
                    cached_grok!(
                        "^%{HOSTNAME:watchguard_firebox.log.user_domain}\\\\\\\\%{USERNAME:watchguard_firebox.log.user_name}$"
                    ),
                    cached_grok!(
                        "^%{USERNAME:watchguard_firebox.log.user_name}@%{HOSTNAME:watchguard_firebox.log.user_domain}$"
                    ),
                    cached_grok!("^%{USERNAME:watchguard_firebox.log.user_name}$"),
                ],
                &input,
                event,
            )? {
                return Err(TransformError::GrokNoMatch { value: input });
            }
        }
        Ok(())
    })();
    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("watchguard_firebox.log.bytes") {
            if let Some(val) = event.get("watchguard_firebox.log.bytes") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "watchguard_firebox.log.bytes".into(),
                        message,
                    })?;
                event.set("watchguard_firebox.log.bytes", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set("_ingest.on_failure_processor_tag", "convert_bytes_to_long")?;
        if event.remove("watchguard_firebox.log.bytes").is_none() {
            return Err(TransformError::FieldNotFound {
                path: "watchguard_firebox.log.bytes".into(),
            });
        }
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
    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("watchguard_firebox.log.expected_value") {
            if let Some(val) = event.get("watchguard_firebox.log.expected_value") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "watchguard_firebox.log.expected_value".into(),
                        message,
                    })?;
                event.set("watchguard_firebox.log.expected_value", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set(
            "_ingest.on_failure_processor_tag",
            "convert_expected_value_to_long",
        )?;
        if event
            .remove("watchguard_firebox.log.expected_value")
            .is_none()
        {
            return Err(TransformError::FieldNotFound {
                path: "watchguard_firebox.log.expected_value".into(),
            });
        }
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
    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("watchguard_firebox.log.received_value") {
            if let Some(val) = event.get("watchguard_firebox.log.received_value") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "watchguard_firebox.log.received_value".into(),
                        message,
                    })?;
                event.set("watchguard_firebox.log.received_value", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set(
            "_ingest.on_failure_processor_tag",
            "convert_received_value_to_long",
        )?;
        if event
            .remove("watchguard_firebox.log.received_value")
            .is_none()
        {
            return Err(TransformError::FieldNotFound {
                path: "watchguard_firebox.log.received_value".into(),
            });
        }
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
    let _cond = { event.get_str("watchguard_firebox.log.destination_ip") != Some("") };
    if _cond {
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("watchguard_firebox.log.destination_ip") {
                if let Some(val) = event.get("watchguard_firebox.log.destination_ip") {
                    let converted =
                        convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                            path: "watchguard_firebox.log.destination_ip".into(),
                            message,
                        })?;
                    event.set("watchguard_firebox.log.destination_ip", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_destination_ip_to_ip",
            )?;
            if event
                .remove("watchguard_firebox.log.destination_ip")
                .is_none()
            {
                return Err(TransformError::FieldNotFound {
                    path: "watchguard_firebox.log.destination_ip".into(),
                });
            }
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
    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("watchguard_firebox.log.destination_port") {
            if let Some(val) = event.get("watchguard_firebox.log.destination_port") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "watchguard_firebox.log.destination_port".into(),
                        message,
                    })?;
                event.set("watchguard_firebox.log.destination_port", converted)?;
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
        if event
            .remove("watchguard_firebox.log.destination_port")
            .is_none()
        {
            return Err(TransformError::FieldNotFound {
                path: "watchguard_firebox.log.destination_port".into(),
            });
        }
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
    let _cond = { event.get_str("watchguard_firebox.log.expected_ip") != Some("") };
    if _cond {
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("watchguard_firebox.log.expected_ip") {
                if let Some(val) = event.get("watchguard_firebox.log.expected_ip") {
                    let converted =
                        convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                            path: "watchguard_firebox.log.expected_ip".into(),
                            message,
                        })?;
                    event.set("watchguard_firebox.log.expected_ip", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_expected_ip_to_ip",
            )?;
            if event.remove("watchguard_firebox.log.expected_ip").is_none() {
                return Err(TransformError::FieldNotFound {
                    path: "watchguard_firebox.log.expected_ip".into(),
                });
            }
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
    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("watchguard_firebox.log.http_status") {
            if let Some(val) = event.get("watchguard_firebox.log.http_status") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "watchguard_firebox.log.http_status".into(),
                        message,
                    })?;
                event.set("watchguard_firebox.log.http_status", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set(
            "_ingest.on_failure_processor_tag",
            "convert_http_status_to_long",
        )?;
        if event.remove("watchguard_firebox.log.http_status").is_none() {
            return Err(TransformError::FieldNotFound {
                path: "watchguard_firebox.log.http_status".into(),
            });
        }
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
    let _cond = { event.get_str("watchguard_firebox.log.ip_address") != Some("") };
    if _cond {
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("watchguard_firebox.log.ip_address") {
                if let Some(val) = event.get("watchguard_firebox.log.ip_address") {
                    let converted =
                        convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                            path: "watchguard_firebox.log.ip_address".into(),
                            message,
                        })?;
                    event.set("watchguard_firebox.log.ip_address", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_ip_address_to_ip",
            )?;
            if event.remove("watchguard_firebox.log.ip_address").is_none() {
                return Err(TransformError::FieldNotFound {
                    path: "watchguard_firebox.log.ip_address".into(),
                });
            }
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
    let _cond = { event.get_str("watchguard_firebox.log.dns_ip_address") != Some("") };
    if _cond {
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("watchguard_firebox.log.dns_ip_address") {
                if let Some(val) = event.get("watchguard_firebox.log.dns_ip_address") {
                    let converted =
                        convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                            path: "watchguard_firebox.log.dns_ip_address".into(),
                            message,
                        })?;
                    event.set("watchguard_firebox.log.dns_ip_address", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_dns_ip_address_to_ip",
            )?;
            if event
                .remove("watchguard_firebox.log.dns_ip_address")
                .is_none()
            {
                return Err(TransformError::FieldNotFound {
                    path: "watchguard_firebox.log.dns_ip_address".into(),
                });
            }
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
    let _cond = { event.get_str("watchguard_firebox.log.local_address") != Some("") };
    if _cond {
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("watchguard_firebox.log.local_address") {
                if let Some(val) = event.get("watchguard_firebox.log.local_address") {
                    let converted =
                        convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                            path: "watchguard_firebox.log.local_address".into(),
                            message,
                        })?;
                    event.set("watchguard_firebox.log.local_address", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_local_addr_to_ip",
            )?;
            if event
                .remove("watchguard_firebox.log.local_address")
                .is_none()
            {
                return Err(TransformError::FieldNotFound {
                    path: "watchguard_firebox.log.local_address".into(),
                });
            }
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

fn steps_4(event: &mut dfe_runtime::Event, ran_to_end: &mut bool) -> Result<TransformResult> {
    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("watchguard_firebox.log.local_address_port") {
            if let Some(val) = event.get("watchguard_firebox.log.local_address_port") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "watchguard_firebox.log.local_address_port".into(),
                        message,
                    })?;
                event.set("watchguard_firebox.log.local_address_port", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set(
            "_ingest.on_failure_processor_tag",
            "convert_local_addr_port_to_long",
        )?;
        if event
            .remove("watchguard_firebox.log.local_address_port")
            .is_none()
        {
            return Err(TransformError::FieldNotFound {
                path: "watchguard_firebox.log.local_address_port".into(),
            });
        }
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
    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("watchguard_firebox.log.max_user_connection") {
            if let Some(val) = event.get("watchguard_firebox.log.max_user_connection") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "watchguard_firebox.log.max_user_connection".into(),
                        message,
                    })?;
                event.set("watchguard_firebox.log.max_user_connection", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set(
            "_ingest.on_failure_processor_tag",
            "convert_max_user_connection_to_long",
        )?;
        if event
            .remove("watchguard_firebox.log.max_user_connection")
            .is_none()
        {
            return Err(TransformError::FieldNotFound {
                path: "watchguard_firebox.log.max_user_connection".into(),
            });
        }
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
    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("watchguard_firebox.log.notification_gap_duration") {
            if let Some(val) = event.get("watchguard_firebox.log.notification_gap_duration") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "watchguard_firebox.log.notification_gap_duration".into(),
                        message,
                    })?;
                event.set(
                    "watchguard_firebox.log.notification_gap_duration",
                    converted,
                )?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set(
            "_ingest.on_failure_processor_tag",
            "convert_notification_gap_duration_to_long",
        )?;
        if event
            .remove("watchguard_firebox.log.notification_gap_duration")
            .is_none()
        {
            return Err(TransformError::FieldNotFound {
                path: "watchguard_firebox.log.notification_gap_duration".into(),
            });
        }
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
    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("watchguard_firebox.log.num") {
            if let Some(val) = event.get("watchguard_firebox.log.num") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "watchguard_firebox.log.num".into(),
                        message,
                    })?;
                event.set("watchguard_firebox.log.num", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set("_ingest.on_failure_processor_tag", "convert_num_to_long")?;
        if event.remove("watchguard_firebox.log.num").is_none() {
            return Err(TransformError::FieldNotFound {
                path: "watchguard_firebox.log.num".into(),
            });
        }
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
    let _cond = { event.get_str("watchguard_firebox.log.peer_address") != Some("") };
    if _cond {
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("watchguard_firebox.log.peer_address") {
                if let Some(val) = event.get("watchguard_firebox.log.peer_address") {
                    let converted =
                        convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                            path: "watchguard_firebox.log.peer_address".into(),
                            message,
                        })?;
                    event.set("watchguard_firebox.log.peer_address", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_peer_address_to_ip",
            )?;
            if event
                .remove("watchguard_firebox.log.peer_address")
                .is_none()
            {
                return Err(TransformError::FieldNotFound {
                    path: "watchguard_firebox.log.peer_address".into(),
                });
            }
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
    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("watchguard_firebox.log.peer_address_port") {
            if let Some(val) = event.get("watchguard_firebox.log.peer_address_port") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "watchguard_firebox.log.peer_address_port".into(),
                        message,
                    })?;
                event.set("watchguard_firebox.log.peer_address_port", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set(
            "_ingest.on_failure_processor_tag",
            "convert_peer_address_port_to_long",
        )?;
        if event
            .remove("watchguard_firebox.log.peer_address_port")
            .is_none()
        {
            return Err(TransformError::FieldNotFound {
                path: "watchguard_firebox.log.peer_address_port".into(),
            });
        }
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
    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("watchguard_firebox.log.port") {
            if let Some(val) = event.get("watchguard_firebox.log.port") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "watchguard_firebox.log.port".into(),
                        message,
                    })?;
                event.set("watchguard_firebox.log.port", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set("_ingest.on_failure_processor_tag", "convert_port_to_long")?;
        if event.remove("watchguard_firebox.log.port").is_none() {
            return Err(TransformError::FieldNotFound {
                path: "watchguard_firebox.log.port".into(),
            });
        }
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
    let _cond = { event.get_str("watchguard_firebox.log.real_ip_address") != Some("") };
    if _cond {
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("watchguard_firebox.log.real_ip_address") {
                if let Some(val) = event.get("watchguard_firebox.log.real_ip_address") {
                    let converted =
                        convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                            path: "watchguard_firebox.log.real_ip_address".into(),
                            message,
                        })?;
                    event.set("watchguard_firebox.log.real_ip_address", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_real_ip_address_to_ip",
            )?;
            if event
                .remove("watchguard_firebox.log.real_ip_address")
                .is_none()
            {
                return Err(TransformError::FieldNotFound {
                    path: "watchguard_firebox.log.real_ip_address".into(),
                });
            }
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
    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("watchguard_firebox.log.received_dh_group") {
            if let Some(val) = event.get("watchguard_firebox.log.received_dh_group") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "watchguard_firebox.log.received_dh_group".into(),
                        message,
                    })?;
                event.set("watchguard_firebox.log.received_dh_group", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set(
            "_ingest.on_failure_processor_tag",
            "convert_recvd_dh_group_to_long",
        )?;
        if event
            .remove("watchguard_firebox.log.received_dh_group")
            .is_none()
        {
            return Err(TransformError::FieldNotFound {
                path: "watchguard_firebox.log.received_dh_group".into(),
            });
        }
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
    let _cond = { event.get_str("watchguard_firebox.log.received_ip") != Some("") };
    if _cond {
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("watchguard_firebox.log.received_ip") {
                if let Some(val) = event.get("watchguard_firebox.log.received_ip") {
                    let converted =
                        convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                            path: "watchguard_firebox.log.received_ip".into(),
                            message,
                        })?;
                    event.set("watchguard_firebox.log.received_ip", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_received_ip_to_ip",
            )?;
            if event.remove("watchguard_firebox.log.received_ip").is_none() {
                return Err(TransformError::FieldNotFound {
                    path: "watchguard_firebox.log.received_ip".into(),
                });
            }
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
    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("watchguard_firebox.log.retry_count") {
            if let Some(val) = event.get("watchguard_firebox.log.retry_count") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "watchguard_firebox.log.retry_count".into(),
                        message,
                    })?;
                event.set("watchguard_firebox.log.retry_count", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set(
            "_ingest.on_failure_processor_tag",
            "convert_retry_count_to_long",
        )?;
        if event.remove("watchguard_firebox.log.retry_count").is_none() {
            return Err(TransformError::FieldNotFound {
                path: "watchguard_firebox.log.retry_count".into(),
            });
        }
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
    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("watchguard_firebox.log.return_code") {
            if let Some(val) = event.get("watchguard_firebox.log.return_code") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "watchguard_firebox.log.return_code".into(),
                        message,
                    })?;
                event.set("watchguard_firebox.log.return_code", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set(
            "_ingest.on_failure_processor_tag",
            "convert_return_code_to_long",
        )?;
        if event.remove("watchguard_firebox.log.return_code").is_none() {
            return Err(TransformError::FieldNotFound {
                path: "watchguard_firebox.log.return_code".into(),
            });
        }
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
    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("watchguard_firebox.log.selected_dh_group") {
            if let Some(val) = event.get("watchguard_firebox.log.selected_dh_group") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "watchguard_firebox.log.selected_dh_group".into(),
                        message,
                    })?;
                event.set("watchguard_firebox.log.selected_dh_group", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set(
            "_ingest.on_failure_processor_tag",
            "convert_selected_dh_group_to_long",
        )?;
        if event
            .remove("watchguard_firebox.log.selected_dh_group")
            .is_none()
        {
            return Err(TransformError::FieldNotFound {
                path: "watchguard_firebox.log.selected_dh_group".into(),
            });
        }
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
    let _cond = { event.get_str("watchguard_firebox.log.server_ip") != Some("") };
    if _cond {
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("watchguard_firebox.log.server_ip") {
                if let Some(val) = event.get("watchguard_firebox.log.server_ip") {
                    let converted =
                        convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                            path: "watchguard_firebox.log.server_ip".into(),
                            message,
                        })?;
                    event.set("watchguard_firebox.log.server_ip", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_server_ip_to_ip",
            )?;
            if event.remove("watchguard_firebox.log.server_ip").is_none() {
                return Err(TransformError::FieldNotFound {
                    path: "watchguard_firebox.log.server_ip".into(),
                });
            }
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
    let _cond = { event.get_str("watchguard_firebox.log.source_ip") != Some("") };
    if _cond {
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("watchguard_firebox.log.source_ip") {
                if let Some(val) = event.get("watchguard_firebox.log.source_ip") {
                    let converted =
                        convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                            path: "watchguard_firebox.log.source_ip".into(),
                            message,
                        })?;
                    event.set("watchguard_firebox.log.source_ip", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_source_ip_to_ip",
            )?;
            if event.remove("watchguard_firebox.log.source_ip").is_none() {
                return Err(TransformError::FieldNotFound {
                    path: "watchguard_firebox.log.source_ip".into(),
                });
            }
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
    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("watchguard_firebox.log.source_port") {
            if let Some(val) = event.get("watchguard_firebox.log.source_port") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "watchguard_firebox.log.source_port".into(),
                        message,
                    })?;
                event.set("watchguard_firebox.log.source_port", converted)?;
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
        if event.remove("watchguard_firebox.log.source_port").is_none() {
            return Err(TransformError::FieldNotFound {
                path: "watchguard_firebox.log.source_port".into(),
            });
        }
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
    let _cond = { event.get_str("watchguard_firebox.log.virtual_ip_address") != Some("") };
    if _cond {
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("watchguard_firebox.log.virtual_ip_address") {
                if let Some(val) = event.get("watchguard_firebox.log.virtual_ip_address") {
                    let converted =
                        convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                            path: "watchguard_firebox.log.virtual_ip_address".into(),
                            message,
                        })?;
                    event.set("watchguard_firebox.log.virtual_ip_address", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_virtual_ip_address_to_ip",
            )?;
            if event
                .remove("watchguard_firebox.log.virtual_ip_address")
                .is_none()
            {
                return Err(TransformError::FieldNotFound {
                    path: "watchguard_firebox.log.virtual_ip_address".into(),
                });
            }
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
    let _cond = { event.get_str("watchguard_firebox.log.reply_ip") != Some("") };
    if _cond {
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("watchguard_firebox.log.reply_ip") {
                if let Some(val) = event.get("watchguard_firebox.log.reply_ip") {
                    let converted =
                        convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                            path: "watchguard_firebox.log.reply_ip".into(),
                            message,
                        })?;
                    event.set("watchguard_firebox.log.reply_ip", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_log_reply_ip_to_ip",
            )?;
            if event.remove("watchguard_firebox.log.reply_ip").is_none() {
                return Err(TransformError::FieldNotFound {
                    path: "watchguard_firebox.log.reply_ip".into(),
                });
            }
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
    let _cond = { event.get_str("watchguard_firebox.log.mask") != Some("") };
    if _cond {
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("watchguard_firebox.log.mask") {
                if let Some(val) = event.get("watchguard_firebox.log.mask") {
                    let converted =
                        convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                            path: "watchguard_firebox.log.mask".into(),
                            message,
                        })?;
                    event.set("watchguard_firebox.log.mask", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set("_ingest.on_failure_processor_tag", "convert_log_mask_to_ip")?;
            if event.remove("watchguard_firebox.log.mask").is_none() {
                return Err(TransformError::FieldNotFound {
                    path: "watchguard_firebox.log.mask".into(),
                });
            }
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
        .get("watchguard_firebox.log.reply_protocol")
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
    if let Some(v) = event
        .get("watchguard_firebox.log.http_version")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("http.version", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.http_status")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("http.response.status_code", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.body")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("message", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.bytes")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("http.request.bytes", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.destination_port")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("destination.port", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.dev_name")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("observer.ingress.interface.name", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.domain")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("dns.question.name", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.server_name")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("dns.question.name", v)?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.mask") };
    if _cond {
        event.append_unique(
            "related.ip",
            json!(
                event
                    .get("watchguard_firebox.log.mask")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.dns_ip_address") };
    if _cond {
        event.append_unique(
            "dns.resolved_ip",
            json!(
                event
                    .get("watchguard_firebox.log.dns_ip_address")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.dns_ip_address") };
    if _cond {
        event.set("dns.type", json!("answer"))?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.server_ip") };
    if _cond {
        event.append_unique(
            "dns.resolved_ip",
            json!(
                event
                    .get("watchguard_firebox.log.server_ip")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.dns_ip_address") };
    if _cond {
        event.append_unique(
            "related.ip",
            json!(
                event
                    .get("watchguard_firebox.log.dns_ip_address")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.server_ip") };
    if _cond {
        event.append_unique(
            "related.ip",
            json!(
                event
                    .get("watchguard_firebox.log.server_ip")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.reply_ip") };
    if _cond {
        event.append_unique(
            "related.ip",
            json!(
                event
                    .get("watchguard_firebox.log.reply_ip")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.group_name")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("user.group.name", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.interface_id")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("observer.ingress.interface.id", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.interface_name")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("observer.ingress.interface.alias", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.authentication_server")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("user.domain", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.user_domain")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("user.domain", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.local_address")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("source.ip", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.real_ip_address")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("source.ip", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.source_ip")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("source.ip", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.policy_name")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("rule.name", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.reason")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("event.reason", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.source_port")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("source.port", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.user_name")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("user.name", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.destination_ip")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("destination.ip", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.peer_address")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("destination.ip", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.virtual_ip_address")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("destination.ip", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.user_email")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("user.email", v)?;
    }
    if event.has_value("watchguard_firebox.log.mac") {
        gsub_field(
            event,
            "watchguard_firebox.log.mac",
            "watchguard_firebox.log.mac",
            cached_regex!(":"),
            "-",
        )?;
    }
    if event.has_value("watchguard_firebox.log.mac") {
        map_strings(
            event,
            "watchguard_firebox.log.mac",
            "watchguard_firebox.log.mac",
            str::to_uppercase,
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.mac") };
    if _cond {
        event.append_unique(
            "observer.mac",
            json!(
                event
                    .get("watchguard_firebox.log.mac")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.destination_ip") };
    if _cond {
        event.append_unique(
            "related.ip",
            json!(
                event
                    .get("watchguard_firebox.log.destination_ip")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.peer_address") };
    if _cond {
        event.append_unique(
            "related.ip",
            json!(
                event
                    .get("watchguard_firebox.log.peer_address")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.virtual_ip_address") };
    if _cond {
        event.append_unique(
            "related.ip",
            json!(
                event
                    .get("watchguard_firebox.log.virtual_ip_address")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.ip_address") };
    if _cond {
        event.append_unique(
            "related.ip",
            json!(
                event
                    .get("watchguard_firebox.log.ip_address")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.dns_ip_address") };
    if _cond {
        event.append_unique(
            "related.ip",
            json!(
                event
                    .get("watchguard_firebox.log.dns_ip_address")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.server_ip") };
    if _cond {
        event.append_unique(
            "related.ip",
            json!(
                event
                    .get("watchguard_firebox.log.server_ip")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.local_address") };
    if _cond {
        event.append_unique(
            "related.ip",
            json!(
                event
                    .get("watchguard_firebox.log.local_address")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.real_ip_address") };
    if _cond {
        event.append_unique(
            "related.ip",
            json!(
                event
                    .get("watchguard_firebox.log.real_ip_address")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.expected_ip") };
    if _cond {
        event.append_unique(
            "related.ip",
            json!(
                event
                    .get("watchguard_firebox.log.expected_ip")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.source_ip") };
    if _cond {
        event.append_unique(
            "related.ip",
            json!(
                event
                    .get("watchguard_firebox.log.source_ip")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.received_ip") };
    if _cond {
        event.append_unique(
            "related.ip",
            json!(
                event
                    .get("watchguard_firebox.log.received_ip")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.domain") };
    if _cond {
        event.append_unique(
            "related.hosts",
            json!(
                event
                    .get("watchguard_firebox.log.domain")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.user_domain") };
    if _cond {
        event.append_unique(
            "related.hosts",
            json!(
                event
                    .get("watchguard_firebox.log.user_domain")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.server_name") };
    if _cond {
        event.append_unique(
            "related.hosts",
            json!(
                event
                    .get("watchguard_firebox.log.server_name")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.user_name") };
    if _cond {
        event.append_unique(
            "related.user",
            json!(
                event
                    .get("watchguard_firebox.log.user_name")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.user_email") };
    if _cond {
        event.append_unique(
            "related.user",
            json!(
                event
                    .get("watchguard_firebox.log.user_email")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.next_update_time")
            && event.get_str("watchguard_firebox.log.next_update_time") != Some("")
    };
    if _cond {
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if let Some(date_str) = event.get_as_string("watchguard_firebox.log.next_update_time") {
                match parse_date_out(&date_str, &["EEE, dd MMM yyyy HH:mm:ss"], None, None) {
                    Some(parsed) => event.set("watchguard_firebox.log.next_update_time", parsed)?,
                    None => {
                        return Err(TransformError::ParseError {
                            path: "watchguard_firebox.log.next_update_time".into(),
                            message: format!("unable to parse date [{date_str}]"),
                        });
                    }
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "date")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "date_set_next_update_time",
            )?;
            if event
                .remove("watchguard_firebox.log.next_update_time")
                .is_none()
            {
                return Err(TransformError::FieldNotFound {
                    path: "watchguard_firebox.log.next_update_time".into(),
                });
            }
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
        event.has_value("watchguard_firebox.log.reply_time")
            && event.get_str("watchguard_firebox.log.reply_time") != Some("")
    };
    if _cond {
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if let Some(date_str) = event.get_as_string("watchguard_firebox.log.reply_time") {
                match parse_date_out(&date_str, &["EEE, dd MMM yyyy HH:mm:ss zzz"], None, None) {
                    Some(parsed) => event.set("watchguard_firebox.log.reply_time", parsed)?,
                    None => {
                        return Err(TransformError::ParseError {
                            path: "watchguard_firebox.log.reply_time".into(),
                            message: format!("unable to parse date [{date_str}]"),
                        });
                    }
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "date")?;
            event.set("_ingest.on_failure_processor_tag", "date_set_reply_time")?;
            if event.remove("watchguard_firebox.log.reply_time").is_none() {
                return Err(TransformError::FieldNotFound {
                    path: "watchguard_firebox.log.reply_time".into(),
                });
            }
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
    event.remove("_tmp_msg");
    event.remove("_tmp_user");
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
        event.remove("watchguard_firebox.log.bytes");
        event.remove("watchguard_firebox.log.destination_ip");
        event.remove("watchguard_firebox.log.destination_port");
        event.remove("watchguard_firebox.log.dev_name");
        event.remove("watchguard_firebox.log.domain");
        event.remove("watchguard_firebox.log.http_status");
        event.remove("watchguard_firebox.log.http_version");
        event.remove("watchguard_firebox.log.group_name");
        event.remove("watchguard_firebox.log.interface_id");
        event.remove("watchguard_firebox.log.interface_name");
        event.remove("watchguard_firebox.log.local_address");
        event.remove("watchguard_firebox.log.mac");
        event.remove("watchguard_firebox.log.peer_address");
        event.remove("watchguard_firebox.log.policy_name");
        event.remove("watchguard_firebox.log.real_ip_address");
        event.remove("watchguard_firebox.log.reason");
        event.remove("watchguard_firebox.log.reply_protocol");
        event.remove("watchguard_firebox.log.server_name");
        event.remove("watchguard_firebox.log.source_ip");
        event.remove("watchguard_firebox.log.source_port");
        event.remove("watchguard_firebox.log.user_email");
        event.remove("watchguard_firebox.log.user_name");
        event.remove("watchguard_firebox.log.virtual_ip_address");
    }
    *ran_to_end = true;
    Ok(TransformResult::Continue)
}

fn steps_5(event: &mut dfe_runtime::Event, ran_to_end: &mut bool) -> Result<TransformResult> {
    // ignore_failure: true
    let _ = (|| -> Result<()> {
        if event.has_value("watchguard_firebox.log.body") {
            if let Some(input) = event.get_string("watchguard_firebox.log.body") {
                // Grok pattern: ^%{WORD:watchguard_firebox.log.disposition} %{DATA:watchguard_firebox.log.in_interface_name} %{DATA:watchguard_firebox.log.out_interface_name}(?: %{NUMBER:watchguard_firebox.log.ip_packet_length:long})? %{WORD:watchguard_firebox.log.transport}(?: %{NUMBER:watchguard_firebox.log.iph_length:long} %{NUMBER:watchguard_firebox.log.ttl:long})? %{IP:watchguard_firebox.log.source_ip} %{IP:watchguard_firebox.log.destination_ip}(?: %{NUMBER:watchguard_firebox.log.source_port:long} %{NUMBER:watchguard_firebox.log.destination_port:long})?(?: offset %{NUMBER:watchguard_firebox.log.offset:long} %{DATA:watchguard_firebox.log.protocol_flags} %{NUMBER:watchguard_firebox.log.sequence_number:long} win %{NUMBER:watchguard_firebox.log.window_size:long})?(?: %{GREEDYDATA:_temp})? \\(%{DATA:watchguard_firebox.log.policy_name}\\)$
                // Grok pattern: ^%{WORD:watchguard_firebox.log.disposition} %{DATA:watchguard_firebox.log.in_interface_name} %{DATA:watchguard_firebox.log.out_interface_name}(?: %{NUMBER:watchguard_firebox.log.ip_packet_length:long})? %{WORD:watchguard_firebox.log.transport}(?: %{NUMBER:watchguard_firebox.log.iph_length:long} %{NUMBER:watchguard_firebox.log.ttl:long})? %{IP:watchguard_firebox.log.source_ip} %{IP:watchguard_firebox.log.destination_ip}(?: %{NUMBER:watchguard_firebox.log.source_port:long} %{NUMBER:watchguard_firebox.log.destination_port:long})?(?: offset %{NUMBER:watchguard_firebox.log.offset:long} %{DATA:watchguard_firebox.log.protocol_flags} %{NUMBER:watchguard_firebox.log.sequence_number:long} win %{NUMBER:watchguard_firebox.log.window_size:long})?(?: %{GREEDYDATA:_temp})?$
                // Grok pattern: ^%{GREEDYDATA:watchguard_firebox.log.body}$
                if !extract_first_match(
                    &[
                        cached_grok!(
                            "^%{WORD:watchguard_firebox.log.disposition} %{DATA:watchguard_firebox.log.in_interface_name} %{DATA:watchguard_firebox.log.out_interface_name}(?: %{NUMBER:watchguard_firebox.log.ip_packet_length:long})? %{WORD:watchguard_firebox.log.transport}(?: %{NUMBER:watchguard_firebox.log.iph_length:long} %{NUMBER:watchguard_firebox.log.ttl:long})? %{IP:watchguard_firebox.log.source_ip} %{IP:watchguard_firebox.log.destination_ip}(?: %{NUMBER:watchguard_firebox.log.source_port:long} %{NUMBER:watchguard_firebox.log.destination_port:long})?(?: offset %{NUMBER:watchguard_firebox.log.offset:long} %{DATA:watchguard_firebox.log.protocol_flags} %{NUMBER:watchguard_firebox.log.sequence_number:long} win %{NUMBER:watchguard_firebox.log.window_size:long})?(?: %{GREEDYDATA:_temp})? \\(%{DATA:watchguard_firebox.log.policy_name}\\)$"
                        ),
                        cached_grok!(
                            "^%{WORD:watchguard_firebox.log.disposition} %{DATA:watchguard_firebox.log.in_interface_name} %{DATA:watchguard_firebox.log.out_interface_name}(?: %{NUMBER:watchguard_firebox.log.ip_packet_length:long})? %{WORD:watchguard_firebox.log.transport}(?: %{NUMBER:watchguard_firebox.log.iph_length:long} %{NUMBER:watchguard_firebox.log.ttl:long})? %{IP:watchguard_firebox.log.source_ip} %{IP:watchguard_firebox.log.destination_ip}(?: %{NUMBER:watchguard_firebox.log.source_port:long} %{NUMBER:watchguard_firebox.log.destination_port:long})?(?: offset %{NUMBER:watchguard_firebox.log.offset:long} %{DATA:watchguard_firebox.log.protocol_flags} %{NUMBER:watchguard_firebox.log.sequence_number:long} win %{NUMBER:watchguard_firebox.log.window_size:long})?(?: %{GREEDYDATA:_temp})?$"
                        ),
                        cached_grok!("^%{GREEDYDATA:watchguard_firebox.log.body}$"),
                    ],
                    &input,
                    event,
                )? {
                    return Err(TransformError::GrokNoMatch { value: input });
                }
            }
        }
        Ok(())
    })();
    let _cond = { event.get("_temp").is_some_and(|v| v.is_string()) };
    if _cond {
        // The pipeline's script, run by the runtime's equivalent
        painless_exec_plan(
            event,
            compiled_painless!(
                "88c77a7bdcbbbf04d82460590d2cd2888f74bbf0b8b97b56368793d8a021dd59",
                r#"{"params":null,"known":[{"QuotedKvScan":{"source":"_temp","target":"watchguard_firebox.log"}}]}"#
            ),
        )?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.in_interface_name")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("observer.ingress.interface.alias", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.out_interface_name")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("observer.egress.interface.alias", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.transport")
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
    if let Some(v) = event
        .get("watchguard_firebox.log.source_ip")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("source.ip", v)?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.source_ip") };
    if _cond {
        event.append_unique(
            "related.ip",
            json!(
                event
                    .get("watchguard_firebox.log.source_ip")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.destination_ip")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("destination.ip", v)?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.destination_ip") };
    if _cond {
        event.append_unique(
            "related.ip",
            json!(
                event
                    .get("watchguard_firebox.log.destination_ip")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.source_port")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("source.port", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.destination_port")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("destination.port", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.action")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("event.action", v)?;
    }
    if event.has_value("event.action") {
        map_strings(event, "event.action", "event.action", str::to_lowercase)?;
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.address")
            && event.has_value("watchguard_firebox.log.msg_id")
            && ["1BFF-0004", "1BFF-0022"]
                .contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        event.append_unique(
            "email.from.address",
            json!(
                event
                    .get("watchguard_firebox.log.address")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.address")
            && event.has_value("watchguard_firebox.log.msg_id")
            && ["1BFF-0005"].contains(&event.get_str("watchguard_firebox.log.msg_id").unwrap_or(""))
    };
    if _cond {
        event.append_unique(
            "email.to.address",
            json!(
                event
                    .get("watchguard_firebox.log.address")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.address") };
    if _cond {
        event.append_unique(
            "related.user",
            json!(
                event
                    .get("watchguard_firebox.log.address")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    if event.has_value("watchguard_firebox.log.app_ctl_disp") {
        event.rename(
            "watchguard_firebox.log.app_ctl_disp",
            "watchguard_firebox.log.app_control_disposition",
        )?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.app_name")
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
    if let Some(v) = event
        .get("watchguard_firebox.log.arg")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("url.path", v)?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.authenticated_user") };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if event.has_value("watchguard_firebox.log.authenticated_user") {
                if let Some(input) = event.get_string("watchguard_firebox.log.authenticated_user") {
                    // Grok pattern: ^%{HOSTNAME:watchguard_firebox.log.authenticated_user_domain}\\\\%{USERNAME:watchguard_firebox.log.authenticated_user}$
                    // Grok pattern: ^%{HOSTNAME:watchguard_firebox.log.authenticated_user_domain}\\\\\\\\%{USERNAME:watchguard_firebox.log.authenticated_user}$
                    // Grok pattern: ^%{USERNAME:watchguard_firebox.log.authenticated_user}@%{HOSTNAME:watchguard_firebox.log.authenticated_user_domain}$
                    // Grok pattern: ^%{USERNAME:watchguard_firebox.log.authenticated_user}$
                    // Grok pattern: ^%{GREEDYDATA:watchguard_firebox.log.body}$
                    if !extract_first_match(
                        &[
                            cached_grok!(
                                "^%{HOSTNAME:watchguard_firebox.log.authenticated_user_domain}\\\\%{USERNAME:watchguard_firebox.log.authenticated_user}$"
                            ),
                            cached_grok!(
                                "^%{HOSTNAME:watchguard_firebox.log.authenticated_user_domain}\\\\\\\\%{USERNAME:watchguard_firebox.log.authenticated_user}$"
                            ),
                            cached_grok!(
                                "^%{USERNAME:watchguard_firebox.log.authenticated_user}@%{HOSTNAME:watchguard_firebox.log.authenticated_user_domain}$"
                            ),
                            cached_grok!("^%{USERNAME:watchguard_firebox.log.authenticated_user}$"),
                            cached_grok!("^%{GREEDYDATA:watchguard_firebox.log.body}$"),
                        ],
                        &input,
                        event,
                    )? {
                        return Err(TransformError::GrokNoMatch { value: input });
                    }
                }
            }
            Ok(())
        })();
    }
    let _cond = { event.has_value("watchguard_firebox.log.authenticated_user") };
    if _cond {
        event.append_unique(
            "user.name",
            json!(
                event
                    .get("watchguard_firebox.log.authenticated_user")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.authenticated_user") };
    if _cond {
        event.append_unique(
            "related.user",
            json!(
                event
                    .get("watchguard_firebox.log.authenticated_user")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.authenticated_user_domain") };
    if _cond {
        event.append_unique(
            "user.domain",
            json!(
                event
                    .get("watchguard_firebox.log.authenticated_user_domain")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.authenticated_user_domain") };
    if _cond {
        event.append_unique(
            "related.hosts",
            json!(
                event
                    .get("watchguard_firebox.log.authenticated_user_domain")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    if event.has_value("watchguard_firebox.log.auth_method") {
        event.rename(
            "watchguard_firebox.log.auth_method",
            "watchguard_firebox.log.authentication_method",
        )?;
    }
    if event.has_value("watchguard_firebox.log.authtype") {
        event.rename(
            "watchguard_firebox.log.authtype",
            "watchguard_firebox.log.authentication_type",
        )?;
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.bounce_ip")
            && event.get_str("watchguard_firebox.log.bounce_ip") != Some("")
    };
    if _cond {
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("watchguard_firebox.log.bounce_ip") {
                if let Some(val) = event.get("watchguard_firebox.log.bounce_ip") {
                    let converted =
                        convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                            path: "watchguard_firebox.log.bounce_ip".into(),
                            message,
                        })?;
                    event.set("watchguard_firebox.log.bounce_ip", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_bounce_ip_to_ip",
            )?;
            if event.remove("watchguard_firebox.log.bounce_ip").is_none() {
                return Err(TransformError::FieldNotFound {
                    path: "watchguard_firebox.log.bounce_ip".into(),
                });
            }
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
    let _cond = { event.has_value("watchguard_firebox.log.bounce_ip") };
    if _cond {
        event.append_unique(
            "related.ip",
            json!(
                event
                    .get("watchguard_firebox.log.bounce_ip")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("watchguard_firebox.log.rcvd_bytes") {
            if let Some(val) = event.get("watchguard_firebox.log.rcvd_bytes") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "watchguard_firebox.log.rcvd_bytes".into(),
                        message,
                    })?;
                event.set("watchguard_firebox.log.bytes_in", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set(
            "_ingest.on_failure_processor_tag",
            "convert_rcvd_bytes_to_long",
        )?;
        if event.remove("watchguard_firebox.log.rcvd_bytes").is_none() {
            return Err(TransformError::FieldNotFound {
                path: "watchguard_firebox.log.rcvd_bytes".into(),
            });
        }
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
    if let Some(v) = event
        .get("watchguard_firebox.log.bytes_in")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("source.bytes", v)?;
    }
    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("watchguard_firebox.log.sent_bytes") {
            if let Some(val) = event.get("watchguard_firebox.log.sent_bytes") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "watchguard_firebox.log.sent_bytes".into(),
                        message,
                    })?;
                event.set("watchguard_firebox.log.bytes_out", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set(
            "_ingest.on_failure_processor_tag",
            "convert_sent_bytes_to_long",
        )?;
        if event.remove("watchguard_firebox.log.sent_bytes").is_none() {
            return Err(TransformError::FieldNotFound {
                path: "watchguard_firebox.log.sent_bytes".into(),
            });
        }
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
    if let Some(v) = event
        .get("watchguard_firebox.log.bytes_out")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("destination.bytes", v)?;
    }
    // ignore_failure: true
    let _ = (|| -> Result<()> {
        // The pipeline's script, run by the runtime's equivalent
        painless_exec_plan(
            event,
            compiled_painless!(
                "a5720e1ab5bc767655f8265a42db3fcb582e3a478a16ee4732e924ddfb19cf0b",
                r#"{"params":null,"known":[{"SumDirections":{"units":["bytes"],"creates_parent":true}}]}"#
            ),
        )?;
        Ok(())
    })();
    let _cond = {
        event.has_value("watchguard_firebox.log.call_from")
            && event.get_str("watchguard_firebox.log.call_from") != Some("")
    };
    if _cond {
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("watchguard_firebox.log.call_from") {
                if let Some(val) = event.get("watchguard_firebox.log.call_from") {
                    let converted =
                        convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                            path: "watchguard_firebox.log.call_from".into(),
                            message,
                        })?;
                    event.set("watchguard_firebox.log.call_from", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_call_from_to_ip",
            )?;
            if event.remove("watchguard_firebox.log.call_from").is_none() {
                return Err(TransformError::FieldNotFound {
                    path: "watchguard_firebox.log.call_from".into(),
                });
            }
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
    let _cond = { event.has_value("watchguard_firebox.log.call_from") };
    if _cond {
        event.append_unique(
            "related.ip",
            json!(
                event
                    .get("watchguard_firebox.log.call_from")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.call_to")
            && event.get_str("watchguard_firebox.log.call_to") != Some("")
    };
    if _cond {
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("watchguard_firebox.log.call_to") {
                if let Some(val) = event.get("watchguard_firebox.log.call_to") {
                    let converted =
                        convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                            path: "watchguard_firebox.log.call_to".into(),
                            message,
                        })?;
                    event.set("watchguard_firebox.log.call_to", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set("_ingest.on_failure_processor_tag", "convert_call_to_to_ip")?;
            if event.remove("watchguard_firebox.log.call_to").is_none() {
                return Err(TransformError::FieldNotFound {
                    path: "watchguard_firebox.log.call_to".into(),
                });
            }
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
    let _cond = { event.has_value("watchguard_firebox.log.call_to") };
    if _cond {
        event.append_unique(
            "related.ip",
            json!(
                event
                    .get("watchguard_firebox.log.call_to")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    if event.has_value("watchguard_firebox.log.cat_name") {
        event.rename(
            "watchguard_firebox.log.cat_name",
            "watchguard_firebox.log.category_name",
        )?;
    }
    if event.has_value("watchguard_firebox.log.cert_issuer") {
        event.rename(
            "watchguard_firebox.log.cert_issuer",
            "watchguard_firebox.log.certificate_issuer",
        )?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.certificate_issuer")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("tls.server.issuer", v)?;
    }
    if event.has_value("watchguard_firebox.log.cert_subject") {
        event.rename(
            "watchguard_firebox.log.cert_subject",
            "watchguard_firebox.log.certificate_subject",
        )?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.certificate_subject")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("tls.server.x509.subject.distinguished_name", v)?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.client_ssl") };
    if _cond {
        event.append_unique(
            "tls.client.supported_ciphers",
            json!(
                event
                    .get("watchguard_firebox.log.client_ssl")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.cn") };
    if _cond {
        event.append_unique(
            "tls.server.x509.subject.common_name",
            json!(
                event
                    .get("watchguard_firebox.log.cn")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.cn") };
    if _cond {
        event.append_unique(
            "related.hosts",
            json!(
                event
                    .get("watchguard_firebox.log.cn")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    if event.has_value("watchguard_firebox.log.content_src") {
        event.rename(
            "watchguard_firebox.log.content_src",
            "watchguard_firebox.log.content_source",
        )?;
    }
    // ignore_failure: true
    let _ = (|| -> Result<()> {
        if event.has_value("watchguard_firebox.log.ctl_dst") {
            if let Some(input) = event.get_string("watchguard_firebox.log.ctl_dst") {
                // Grok pattern: ^%{IP:watchguard_firebox.log.ctl_dst_ip}:%{POSINT:watchguard_firebox.log.ctl_dst_port:long}$
                // Grok pattern: ^%{IP:watchguard_firebox.log.ctl_dst_ip}$
                // Grok pattern: ^%{GREEDYDATA:watchguard_firebox.log.body}$
                if !extract_first_match(
                    &[
                        cached_grok!(
                            "^%{IP:watchguard_firebox.log.ctl_dst_ip}:%{POSINT:watchguard_firebox.log.ctl_dst_port:long}$"
                        ),
                        cached_grok!("^%{IP:watchguard_firebox.log.ctl_dst_ip}$"),
                        cached_grok!("^%{GREEDYDATA:watchguard_firebox.log.body}$"),
                    ],
                    &input,
                    event,
                )? {
                    return Err(TransformError::GrokNoMatch { value: input });
                }
            }
        }
        Ok(())
    })();
    let _cond = { event.has_value("watchguard_firebox.log.ctl_dst_ip") };
    if _cond {
        event.append_unique(
            "destination.ip",
            json!(
                event
                    .get("watchguard_firebox.log.ctl_dst_ip")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.ctl_dst_ip") };
    if _cond {
        event.append_unique(
            "related.ip",
            json!(
                event
                    .get("watchguard_firebox.log.ctl_dst_ip")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.ctl_dst_port") };
    if _cond {
        event.append_unique(
            "destination.port",
            json!(
                event
                    .get("watchguard_firebox.log.ctl_dst_port")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    // ignore_failure: true
    let _ = (|| -> Result<()> {
        if event.has_value("watchguard_firebox.log.ctl_src") {
            if let Some(input) = event.get_string("watchguard_firebox.log.ctl_src") {
                // Grok pattern: ^%{IP:watchguard_firebox.log.ctl_src_ip}:%{POSINT:watchguard_firebox.log.ctl_src_port:long}$
                // Grok pattern: ^%{IP:watchguard_firebox.log.ctl_src_ip}$
                // Grok pattern: ^%{GREEDYDATA:watchguard_firebox.log.body}$
                if !extract_first_match(
                    &[
                        cached_grok!(
                            "^%{IP:watchguard_firebox.log.ctl_src_ip}:%{POSINT:watchguard_firebox.log.ctl_src_port:long}$"
                        ),
                        cached_grok!("^%{IP:watchguard_firebox.log.ctl_src_ip}$"),
                        cached_grok!("^%{GREEDYDATA:watchguard_firebox.log.body}$"),
                    ],
                    &input,
                    event,
                )? {
                    return Err(TransformError::GrokNoMatch { value: input });
                }
            }
        }
        Ok(())
    })();
    let _cond = { event.has_value("watchguard_firebox.log.ctl_src_ip") };
    if _cond {
        event.append_unique(
            "source.ip",
            json!(
                event
                    .get("watchguard_firebox.log.ctl_src_ip")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.ctl_src_ip") };
    if _cond {
        event.append_unique(
            "related.ip",
            json!(
                event
                    .get("watchguard_firebox.log.ctl_src_ip")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.ctl_src_port") };
    if _cond {
        event.append_unique(
            "source.port",
            json!(
                event
                    .get("watchguard_firebox.log.ctl_src_port")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    if event.has_value("watchguard_firebox.log.dstname") {
        event.rename(
            "watchguard_firebox.log.dstname",
            "watchguard_firebox.log.destination_name",
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.destination_name") };
    if _cond {
        event.append_unique(
            "destination.domain",
            json!(
                event
                    .get("watchguard_firebox.log.destination_name")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.destination_name") };
    if _cond {
        event.append_unique(
            "related.hosts",
            json!(
                event
                    .get("watchguard_firebox.log.destination_name")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.dst_user") };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if event.has_value("watchguard_firebox.log.dst_user") {
                if let Some(input) = event.get_string("watchguard_firebox.log.dst_user") {
                    // Grok pattern: ^%{HOSTNAME:watchguard_firebox.log.destination_user_domain}\\\\%{USERNAME:watchguard_firebox.log.destination_user}$
                    // Grok pattern: ^%{HOSTNAME:watchguard_firebox.log.destination_user_domain}\\\\\\\\%{USERNAME:watchguard_firebox.log.destination_user}$
                    // Grok pattern: ^%{USERNAME:watchguard_firebox.log.destination_user}@%{HOSTNAME:watchguard_firebox.log.destination_user_domain}$
                    // Grok pattern: ^%{USERNAME:watchguard_firebox.log.destination_user}$
                    // Grok pattern: ^%{GREEDYDATA:watchguard_firebox.log.body}$
                    if !extract_first_match(
                        &[
                            cached_grok!(
                                "^%{HOSTNAME:watchguard_firebox.log.destination_user_domain}\\\\%{USERNAME:watchguard_firebox.log.destination_user}$"
                            ),
                            cached_grok!(
                                "^%{HOSTNAME:watchguard_firebox.log.destination_user_domain}\\\\\\\\%{USERNAME:watchguard_firebox.log.destination_user}$"
                            ),
                            cached_grok!(
                                "^%{USERNAME:watchguard_firebox.log.destination_user}@%{HOSTNAME:watchguard_firebox.log.destination_user_domain}$"
                            ),
                            cached_grok!("^%{USERNAME:watchguard_firebox.log.destination_user}$"),
                            cached_grok!("^%{GREEDYDATA:watchguard_firebox.log.body}$"),
                        ],
                        &input,
                        event,
                    )? {
                        return Err(TransformError::GrokNoMatch { value: input });
                    }
                }
            }
            Ok(())
        })();
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.destination_user")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("destination.user.name", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.destination_user_domain")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("destination.user.domain", v)?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.destination_user") };
    if _cond {
        event.append_unique(
            "related.user",
            json!(
                event
                    .get("watchguard_firebox.log.destination_user")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.destination_user_domain") };
    if _cond {
        event.append_unique(
            "related.hosts",
            json!(
                event
                    .get("watchguard_firebox.log.destination_user_domain")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.dlp_rule") };
    if _cond {
        event.append_unique(
            "rule.name",
            json!(
                event
                    .get("watchguard_firebox.log.dlp_rule")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    if event.has_value("watchguard_firebox.log.question") {
        event.rename(
            "watchguard_firebox.log.question",
            "watchguard_firebox.log.dns_question",
        )?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.dns_question")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("dns.question.name", v)?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.dns_question") };
    if _cond {
        event.append_unique(
            "related.hosts",
            json!(
                event
                    .get("watchguard_firebox.log.dns_question")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.domain") };
    if _cond {
        event.append_unique(
            "related.hosts",
            json!(
                event
                    .get("watchguard_firebox.log.domain")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    // ignore_failure: true
    let _ = (|| -> Result<()> {
        if event.has_value("watchguard_firebox.log.duration") {
            if let Some(input) = event.get_string("watchguard_firebox.log.duration") {
                // Grok pattern: %{NUMBER:watchguard_firebox.log.duration}
                if !cached_grok!("%{NUMBER:watchguard_firebox.log.duration}")
                    .extract_into(&input, event)?
                {
                    return Err(TransformError::GrokNoMatch { value: input });
                }
            }
        }
        Ok(())
    })();
    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("watchguard_firebox.log.duration") {
            if let Some(val) = event.get("watchguard_firebox.log.duration") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "watchguard_firebox.log.duration".into(),
                        message,
                    })?;
                event.set("watchguard_firebox.log.duration", converted)?;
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
        if event.remove("watchguard_firebox.log.duration").is_none() {
            return Err(TransformError::FieldNotFound {
                path: "watchguard_firebox.log.duration".into(),
            });
        }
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
    let _cond = { event.has_value("watchguard_firebox.log.duration") };
    if _cond {
        // The pipeline's script, emitted as the runtime's equivalent
        scale_field(
            event,
            &ScaleField::new(
                "watchguard_firebox.log.duration",
                "event.duration",
                Factor::Long(1000000000),
            ),
        );
    }
    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("watchguard_firebox.log.email_len") {
            if let Some(val) = event.get("watchguard_firebox.log.email_len") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "watchguard_firebox.log.email_len".into(),
                        message,
                    })?;
                event.set("watchguard_firebox.log.email_length", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set(
            "_ingest.on_failure_processor_tag",
            "convert_email_len_to_long",
        )?;
        if event.remove("watchguard_firebox.log.email_len").is_none() {
            return Err(TransformError::FieldNotFound {
                path: "watchguard_firebox.log.email_len".into(),
            });
        }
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
    if event.has_value("watchguard_firebox.log.type") {
        event.rename(
            "watchguard_firebox.log.type",
            "watchguard_firebox.log.encoding_type",
        )?;
    }
    if event.has_value("watchguard_firebox.log.file") {
        event.rename(
            "watchguard_firebox.log.file",
            "watchguard_firebox.log.file_name",
        )?;
    }
    if event.has_value("watchguard_firebox.log.filename") {
        event.rename(
            "watchguard_firebox.log.filename",
            "watchguard_firebox.log.file_name",
        )?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.file_name")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("file.name", v)?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.from") };
    if _cond {
        event.append_unique(
            "related.user",
            json!(
                event
                    .get("watchguard_firebox.log.from")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    if event.has_value("watchguard_firebox.log.geo_dst") {
        event.rename(
            "watchguard_firebox.log.geo_dst",
            "watchguard_firebox.log.geo_destination",
        )?;
    }
    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("watchguard_firebox.log.headers_size") {
            if let Some(val) = event.get("watchguard_firebox.log.headers_size") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "watchguard_firebox.log.headers_size".into(),
                        message,
                    })?;
                event.set("watchguard_firebox.log.headers_size", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set(
            "_ingest.on_failure_processor_tag",
            "convert_headers_size_to_long",
        )?;
        if event
            .remove("watchguard_firebox.log.headers_size")
            .is_none()
        {
            return Err(TransformError::FieldNotFound {
                path: "watchguard_firebox.log.headers_size".into(),
            });
        }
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
    let _cond = {
        event.has_value("watchguard_firebox.log.host")
            && event.get_str("watchguard_firebox.log.host") != Some("")
    };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("watchguard_firebox.log.host") {
                if let Some(val) = event.get("watchguard_firebox.log.host") {
                    let converted =
                        convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                            path: "watchguard_firebox.log.host".into(),
                            message,
                        })?;
                    event.set("watchguard_firebox.log.host_dest_ip", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set("_ingest.on_failure_processor_tag", "convert_host_to_ip")?;
            if event.has_value("watchguard_firebox.log.host") {
                event.rename(
                    "watchguard_firebox.log.host",
                    "watchguard_firebox.log.host_dest_domain",
                )?;
            }
            event.remove("_ingest.on_failure_message");
            event.remove("_ingest.on_failure_processor_type");
            event.remove("_ingest.on_failure_processor_tag");
            if event.get_object("_ingest").is_some_and(|m| m.is_empty()) {
                event.remove("_ingest");
            }
        }
    }
    let _cond = { event.has_value("watchguard_firebox.log.host_dest_domain") };
    if _cond {
        event.append_unique(
            "destination.domain",
            json!(
                event
                    .get("watchguard_firebox.log.host_dest_domain")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.host_dest_domain") };
    if _cond {
        event.append_unique(
            "related.hosts",
            json!(
                event
                    .get("watchguard_firebox.log.host_dest_domain")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.host_dest_ip") };
    if _cond {
        event.append_unique(
            "destination.ip",
            json!(
                event
                    .get("watchguard_firebox.log.host_dest_ip")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.host_dest_ip") };
    if _cond {
        event.append_unique(
            "related.ip",
            json!(
                event
                    .get("watchguard_firebox.log.host_dest_ip")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.hostname") };
    if _cond {
        event.append_unique(
            "destination.domain",
            json!(
                event
                    .get("watchguard_firebox.log.hostname")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.hostname") };
    if _cond {
        event.append_unique(
            "related.hosts",
            json!(
                event
                    .get("watchguard_firebox.log.hostname")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.ipaddress")
            && event.get_str("watchguard_firebox.log.ipaddress") != Some("")
    };
    if _cond {
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("watchguard_firebox.log.ipaddress") {
                if let Some(val) = event.get("watchguard_firebox.log.ipaddress") {
                    let converted =
                        convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                            path: "watchguard_firebox.log.ipaddress".into(),
                            message,
                        })?;
                    event.set("watchguard_firebox.log.ip_address", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_ipaddress_to_ip",
            )?;
            if event.remove("watchguard_firebox.log.ipaddress").is_none() {
                return Err(TransformError::FieldNotFound {
                    path: "watchguard_firebox.log.ipaddress".into(),
                });
            }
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
    let _cond = { event.has_value("watchguard_firebox.log.ip_address") };
    if _cond {
        event.append_unique(
            "destination.ip",
            json!(
                event
                    .get("watchguard_firebox.log.ip_address")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.ip_address") };
    if _cond {
        event.append_unique(
            "related.ip",
            json!(
                event
                    .get("watchguard_firebox.log.ip_address")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("watchguard_firebox.log.length") {
            if let Some(val) = event.get("watchguard_firebox.log.length") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "watchguard_firebox.log.length".into(),
                        message,
                    })?;
                event.set("watchguard_firebox.log.length", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set("_ingest.on_failure_processor_tag", "convert_length_to_long")?;
        if event.remove("watchguard_firebox.log.length").is_none() {
            return Err(TransformError::FieldNotFound {
                path: "watchguard_firebox.log.length".into(),
            });
        }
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
    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("watchguard_firebox.log.line_length") {
            if let Some(val) = event.get("watchguard_firebox.log.line_length") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "watchguard_firebox.log.line_length".into(),
                        message,
                    })?;
                event.set("watchguard_firebox.log.line_length", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set(
            "_ingest.on_failure_processor_tag",
            "convert_line_length_to_long",
        )?;
        if event.remove("watchguard_firebox.log.line_length").is_none() {
            return Err(TransformError::FieldNotFound {
                path: "watchguard_firebox.log.line_length".into(),
            });
        }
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
    if let Some(v) = event
        .get("watchguard_firebox.log.md5")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("file.hash.md5", v)?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.md5") };
    if _cond {
        event.append_unique(
            "related.hash",
            json!(
                event
                    .get("watchguard_firebox.log.md5")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.method")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("http.request.method", v)?;
    }
    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("watchguard_firebox.log.num_recipients") {
            if let Some(val) = event.get("watchguard_firebox.log.num_recipients") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "watchguard_firebox.log.num_recipients".into(),
                        message,
                    })?;
                event.set("watchguard_firebox.log.number_of_recipients", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set(
            "_ingest.on_failure_processor_tag",
            "convert_num_recipients_to_long",
        )?;
        if event
            .remove("watchguard_firebox.log.num_recipients")
            .is_none()
        {
            return Err(TransformError::FieldNotFound {
                path: "watchguard_firebox.log.num_recipients".into(),
            });
        }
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
    if let Some(v) = event
        .get("watchguard_firebox.log.op")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("http.request.method", v)?;
    }
    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("watchguard_firebox.log.rcvd_pkts") {
            if let Some(val) = event.get("watchguard_firebox.log.rcvd_pkts") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "watchguard_firebox.log.rcvd_pkts".into(),
                        message,
                    })?;
                event.set("watchguard_firebox.log.packets_in", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set(
            "_ingest.on_failure_processor_tag",
            "convert_rcvd_pkts_to_long",
        )?;
        if event.remove("watchguard_firebox.log.rcvd_pkts").is_none() {
            return Err(TransformError::FieldNotFound {
                path: "watchguard_firebox.log.rcvd_pkts".into(),
            });
        }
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
    if let Some(v) = event
        .get("watchguard_firebox.log.packets_in")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("source.packets", v)?;
    }
    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("watchguard_firebox.log.sent_pkts") {
            if let Some(val) = event.get("watchguard_firebox.log.sent_pkts") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "watchguard_firebox.log.sent_pkts".into(),
                        message,
                    })?;
                event.set("watchguard_firebox.log.packets_out", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set("_ingest.on_failure_processor_tag", "convert_watchguard_firebox_log_sent_pkts_to_watchguard_firebox_log_packets_out_50ffcf36")?;
        if event.remove("watchguard_firebox.log.sent_pkts").is_none() {
            return Err(TransformError::FieldNotFound {
                path: "watchguard_firebox.log.sent_pkts".into(),
            });
        }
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
    if let Some(v) = event
        .get("watchguard_firebox.log.packets_out")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("destination.packets", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.path")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("file.path", v)?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.policy_name") };
    if _cond {
        event.append_unique(
            "rule.name",
            json!(
                event
                    .get("watchguard_firebox.log.policy_name")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("watchguard_firebox.log.port") {
            if let Some(val) = event.get("watchguard_firebox.log.port") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "watchguard_firebox.log.port".into(),
                        message,
                    })?;
                event.set("watchguard_firebox.log.port", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set("_ingest.on_failure_processor_tag", "convert_port_to_long")?;
        if event.remove("watchguard_firebox.log.port").is_none() {
            return Err(TransformError::FieldNotFound {
                path: "watchguard_firebox.log.port".into(),
            });
        }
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
    let _cond = { event.has_value("watchguard_firebox.log.port") };
    if _cond {
        event.append_unique(
            "destination.port",
            json!(
                event
                    .get("watchguard_firebox.log.port")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.query_class")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("dns.question.class", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.query_opcode")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("dns.op_code", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.query_type")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("dns.question.type", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.record_type")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("dns.question.type", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.reason")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("event.reason", v)?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.recipients") };
    if _cond {
        event.append_unique(
            "email.to.address",
            json!(
                event
                    .get("watchguard_firebox.log.recipients")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.recipients") };
    if _cond {
        event.append_unique(
            "related.user",
            json!(
                event
                    .get("watchguard_firebox.log.recipients")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("watchguard_firebox.log.reputation") {
            if let Some(val) = event.get("watchguard_firebox.log.reputation") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "watchguard_firebox.log.reputation".into(),
                        message,
                    })?;
                event.set("watchguard_firebox.log.reputation", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set(
            "_ingest.on_failure_processor_tag",
            "convert_reputation_to_long",
        )?;
        if event.remove("watchguard_firebox.log.reputation").is_none() {
            return Err(TransformError::FieldNotFound {
                path: "watchguard_firebox.log.reputation".into(),
            });
        }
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
    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("watchguard_firebox.log.response") {
            if let Some(val) = event.get("watchguard_firebox.log.response") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "watchguard_firebox.log.response".into(),
                        message,
                    })?;
                event.set("watchguard_firebox.log.response_code", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set(
            "_ingest.on_failure_processor_tag",
            "convert_response_to_long",
        )?;
        if event.remove("watchguard_firebox.log.response").is_none() {
            return Err(TransformError::FieldNotFound {
                path: "watchguard_firebox.log.response".into(),
            });
        }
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
    if let Some(v) = event
        .get("watchguard_firebox.log.response_code")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("http.response.status_code", v)?;
    }
    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("watchguard_firebox.log.response_size") {
            if let Some(val) = event.get("watchguard_firebox.log.response_size") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "watchguard_firebox.log.response_size".into(),
                        message,
                    })?;
                event.set("watchguard_firebox.log.response_size", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set(
            "_ingest.on_failure_processor_tag",
            "convert_response_size_to_long",
        )?;
        if event
            .remove("watchguard_firebox.log.response_size")
            .is_none()
        {
            return Err(TransformError::FieldNotFound {
                path: "watchguard_firebox.log.response_size".into(),
            });
        }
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
    if let Some(v) = event
        .get("watchguard_firebox.log.response_size")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("http.response.body.bytes", v)?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.rule_name") };
    if _cond {
        event.append_unique(
            "rule.name",
            json!(
                event
                    .get("watchguard_firebox.log.rule_name")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.sender")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("email.sender.address", v)?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.sender") };
    if _cond {
        event.append_unique(
            "related.user",
            json!(
                event
                    .get("watchguard_firebox.log.sender")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.sensor") };
    if _cond {
        event.append_unique(
            "related.hosts",
            json!(
                event
                    .get("watchguard_firebox.log.sensor")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.service")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("service.name", v)?;
    }
    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("watchguard_firebox.log.severity") {
            if let Some(val) = event.get("watchguard_firebox.log.severity") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "watchguard_firebox.log.severity".into(),
                        message,
                    })?;
                event.set("watchguard_firebox.log.severity", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set(
            "_ingest.on_failure_processor_tag",
            "convert_severity_to_long",
        )?;
        if event.remove("watchguard_firebox.log.severity").is_none() {
            return Err(TransformError::FieldNotFound {
                path: "watchguard_firebox.log.severity".into(),
            });
        }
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
    if let Some(v) = event
        .get("watchguard_firebox.log.severity")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("event.severity", v)?;
    }
    if event.has_value("watchguard_firebox.log.signature_cat") {
        event.rename(
            "watchguard_firebox.log.signature_cat",
            "watchguard_firebox.log.signature_category",
        )?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.signature_category")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("rule.category", v)?;
    }
    if event.has_value("watchguard_firebox.log.sig_vers") {
        event.rename(
            "watchguard_firebox.log.sig_vers",
            "watchguard_firebox.log.signature_version",
        )?;
    }
    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("watchguard_firebox.log.size") {
            if let Some(val) = event.get("watchguard_firebox.log.size") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "watchguard_firebox.log.size".into(),
                        message,
                    })?;
                event.set("watchguard_firebox.log.size", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set("_ingest.on_failure_processor_tag", "convert_size_to_long")?;
        if event.remove("watchguard_firebox.log.size").is_none() {
            return Err(TransformError::FieldNotFound {
                path: "watchguard_firebox.log.size".into(),
            });
        }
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
    if let Some(v) = event
        .get("watchguard_firebox.log.size")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("file.size", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.sni")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("tls.client.server_name", v)?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.sni") };
    if _cond {
        event.append_unique(
            "related.hosts",
            json!(
                event
                    .get("watchguard_firebox.log.sni")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.src_user") };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if event.has_value("watchguard_firebox.log.src_user") {
                if let Some(input) = event.get_string("watchguard_firebox.log.src_user") {
                    // Grok pattern: ^%{HOSTNAME:watchguard_firebox.log.source_user_domain}\\\\%{USERNAME:watchguard_firebox.log.source_user}$
                    // Grok pattern: ^%{HOSTNAME:watchguard_firebox.log.source_user_domain}\\\\\\\\%{USERNAME:watchguard_firebox.log.source_user}$
                    // Grok pattern: ^%{USERNAME:watchguard_firebox.log.source_user}@%{HOSTNAME:watchguard_firebox.log.source_user_domain}$
                    // Grok pattern: ^%{USERNAME:watchguard_firebox.log.source_user}$
                    // Grok pattern: ^%{GREEDYDATA:watchguard_firebox.log.body}$
                    if !extract_first_match(
                        &[
                            cached_grok!(
                                "^%{HOSTNAME:watchguard_firebox.log.source_user_domain}\\\\%{USERNAME:watchguard_firebox.log.source_user}$"
                            ),
                            cached_grok!(
                                "^%{HOSTNAME:watchguard_firebox.log.source_user_domain}\\\\\\\\%{USERNAME:watchguard_firebox.log.source_user}$"
                            ),
                            cached_grok!(
                                "^%{USERNAME:watchguard_firebox.log.source_user}@%{HOSTNAME:watchguard_firebox.log.source_user_domain}$"
                            ),
                            cached_grok!("^%{USERNAME:watchguard_firebox.log.source_user}$"),
                            cached_grok!("^%{GREEDYDATA:watchguard_firebox.log.body}$"),
                        ],
                        &input,
                        event,
                    )? {
                        return Err(TransformError::GrokNoMatch { value: input });
                    }
                }
            }
            Ok(())
        })();
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.source_user")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("source.user.name", v)?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.source_user_domain")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("source.user.domain", v)?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.source_user") };
    if _cond {
        event.append_unique(
            "related.user",
            json!(
                event
                    .get("watchguard_firebox.log.source_user")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.source_user_domain") };
    if _cond {
        event.append_unique(
            "related.hosts",
            json!(
                event
                    .get("watchguard_firebox.log.source_user_domain")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = {
        event.has_value("watchguard_firebox.log.srv_ip")
            && event.get_str("watchguard_firebox.log.srv_ip") != Some("")
    };
    if _cond {
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("watchguard_firebox.log.srv_ip") {
                if let Some(val) = event.get("watchguard_firebox.log.srv_ip") {
                    let converted =
                        convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                            path: "watchguard_firebox.log.srv_ip".into(),
                            message,
                        })?;
                    event.set("watchguard_firebox.log.srv_ip", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set("_ingest.on_failure_processor_tag", "convert_srv_ip_to_ip")?;
            if event.remove("watchguard_firebox.log.srv_ip").is_none() {
                return Err(TransformError::FieldNotFound {
                    path: "watchguard_firebox.log.srv_ip".into(),
                });
            }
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
    let _cond = { event.has_value("watchguard_firebox.log.srv_ip") };
    if _cond {
        if let Some(v) = event.get("watchguard_firebox.log.srv_ip").cloned() {
            event.set("destination.ip", v)?;
        }
    }
    let _cond = { event.has_value("watchguard_firebox.log.srv_ip") };
    if _cond {
        event.append_unique(
            "related.ip",
            json!(
                event
                    .get("watchguard_firebox.log.srv_ip")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("watchguard_firebox.log.srv_port") {
            if let Some(val) = event.get("watchguard_firebox.log.srv_port") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "watchguard_firebox.log.srv_port".into(),
                        message,
                    })?;
                event.set("watchguard_firebox.log.srv_port", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set(
            "_ingest.on_failure_processor_tag",
            "convert_srv_port_to_long",
        )?;
        if event.remove("watchguard_firebox.log.srv_port").is_none() {
            return Err(TransformError::FieldNotFound {
                path: "watchguard_firebox.log.srv_port".into(),
            });
        }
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
    let _cond = { event.has_value("watchguard_firebox.log.srv_port") };
    if _cond {
        if let Some(v) = event.get("watchguard_firebox.log.srv_port").cloned() {
            event.set("destination.port", v)?;
        }
    }
    if event.has_value("watchguard_firebox.log.subj_tag") {
        event.rename(
            "watchguard_firebox.log.subj_tag",
            "watchguard_firebox.log.tag",
        )?;
    }
    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("watchguard_firebox.log.timeout") {
            if let Some(val) = event.get("watchguard_firebox.log.timeout") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "watchguard_firebox.log.timeout".into(),
                        message,
                    })?;
                event.set("watchguard_firebox.log.timeout", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set(
            "_ingest.on_failure_processor_tag",
            "convert_timeout_to_long",
        )?;
        if event.remove("watchguard_firebox.log.timeout").is_none() {
            return Err(TransformError::FieldNotFound {
                path: "watchguard_firebox.log.timeout".into(),
            });
        }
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
    let _cond = { event.has_value("watchguard_firebox.log.to") };
    if _cond {
        event.append_unique(
            "related.user",
            json!(
                event
                    .get("watchguard_firebox.log.to")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.user") };
    if _cond {
        // ignore_failure: true
        let _ = (|| -> Result<()> {
            if event.has_value("watchguard_firebox.log.user") {
                if let Some(input) = event.get_string("watchguard_firebox.log.user") {
                    // Grok pattern: ^%{HOSTNAME:watchguard_firebox.log.user_domain}\\\\%{USERNAME:watchguard_firebox.log.user_name}$
                    // Grok pattern: ^%{HOSTNAME:watchguard_firebox.log.user_domain}\\\\\\\\%{USERNAME:watchguard_firebox.log.user_name}$
                    // Grok pattern: ^%{USERNAME:watchguard_firebox.log.user_name}@%{HOSTNAME:watchguard_firebox.log.user_domain}$
                    // Grok pattern: ^%{USERNAME:watchguard_firebox.log.user_name}$
                    // Grok pattern: ^%{GREEDYDATA:watchguard_firebox.log.body}$
                    if !extract_first_match(
                        &[
                            cached_grok!(
                                "^%{HOSTNAME:watchguard_firebox.log.user_domain}\\\\%{USERNAME:watchguard_firebox.log.user_name}$"
                            ),
                            cached_grok!(
                                "^%{HOSTNAME:watchguard_firebox.log.user_domain}\\\\\\\\%{USERNAME:watchguard_firebox.log.user_name}$"
                            ),
                            cached_grok!(
                                "^%{USERNAME:watchguard_firebox.log.user_name}@%{HOSTNAME:watchguard_firebox.log.user_domain}$"
                            ),
                            cached_grok!("^%{USERNAME:watchguard_firebox.log.user_name}$"),
                            cached_grok!("^%{GREEDYDATA:watchguard_firebox.log.body}$"),
                        ],
                        &input,
                        event,
                    )? {
                        return Err(TransformError::GrokNoMatch { value: input });
                    }
                }
            }
            Ok(())
        })();
    }
    let _cond = { event.has_value("watchguard_firebox.log.user_name") };
    if _cond {
        event.append_unique(
            "user.name",
            json!(
                event
                    .get("watchguard_firebox.log.user_name")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.user_name") };
    if _cond {
        event.append_unique(
            "related.user",
            json!(
                event
                    .get("watchguard_firebox.log.user_name")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.user_domain") };
    if _cond {
        event.append_unique(
            "user.domain",
            json!(
                event
                    .get("watchguard_firebox.log.user_domain")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    let _cond = { event.has_value("watchguard_firebox.log.user_domain") };
    if _cond {
        event.append_unique(
            "related.hosts",
            json!(
                event
                    .get("watchguard_firebox.log.user_domain")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.virus")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("threat.indicator.name", v)?;
    }
    if event.has_value("watchguard_firebox.log.From-header") {
        event.rename(
            "watchguard_firebox.log.From-header",
            "watchguard_firebox.log.from_header",
        )?;
    }
    if event.has_value("watchguard_firebox.log.To-header") {
        event.rename(
            "watchguard_firebox.log.To-header",
            "watchguard_firebox.log.to_header",
        )?;
    }
    if event.has_value("watchguard_firebox.log.Protocol") {
        event.rename(
            "watchguard_firebox.log.Protocol",
            "watchguard_firebox.log.protocol",
        )?;
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.protocol")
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
    // on_failure: 1 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("source.port") {
            if let Some(val) = event.get("source.port") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "source.port".into(),
                        message,
                    })?;
                event.set("source.port", converted)?;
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
    // on_failure: 1 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("destination.port") {
            if let Some(val) = event.get("destination.port") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "destination.port".into(),
                        message,
                    })?;
                event.set("destination.port", converted)?;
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
    let _cond = {
        event.has_value("watchguard_firebox.log.source_ip")
            && event.has_value("watchguard_firebox.log.destination_ip")
            && event.has_value("watchguard_firebox.log.source_port")
            && event.get_i64("watchguard_firebox.log.source_port") != Some(0)
            && event.has_value("watchguard_firebox.log.destination_port")
            && event.get_i64("watchguard_firebox.log.destination_port") != Some(0)
    };
    if _cond {
        if event.has_value("watchguard_firebox.log.source_ip") {
            // Community ID v1 hash
            if let (Some(src_ip), Some(dst_ip), Some(protocol)) = (
                event.get_string("watchguard_firebox.log.source_ip"),
                event.get_string("watchguard_firebox.log.destination_ip"),
                event
                    .get_as_string("network.iana_number")
                    .or_else(|| event.get_as_string("network.transport")),
            ) {
                let icmp = matches!(
                    protocol.to_ascii_lowercase().as_str(),
                    "icmp" | "1" | "icmpv6" | "ipv6-icmp" | "58",
                );
                let (src_field, dst_field) = if icmp {
                    ("icmp.type", "icmp.code")
                } else {
                    (
                        "watchguard_firebox.log.source_port",
                        "watchguard_firebox.log.destination_port",
                    )
                };
                let src_port = u16::try_from(event.get_as_i64(src_field).unwrap_or(0)).unwrap_or(0);
                let dst_port = u16::try_from(event.get_as_i64(dst_field).unwrap_or(0)).unwrap_or(0);
                match community_id_v1(&src_ip, &dst_ip, src_port, dst_port, &protocol) {
                    Ok(cid) => event.set("network.community_id", cid)?,
                    Err(message) => {
                        return Err(TransformError::ParseError {
                            path: "network.community_id".into(),
                            message,
                        });
                    }
                }
            }
        }
    }
    if event.has_value("watchguard_firebox.log.source_ip") {
        if let Some(ip_str) = event.get_string("watchguard_firebox.log.source_ip") {
            let ip_str = ip_str.to_string();
            // GeoIP enrichment (GeoLite2-City.mmdb)
            if let Ok(geo) = geoip_lookup("geoip_city", &ip_str) {
                if let Some(v) = geo.get("country_iso_code") {
                    event.set(
                        "watchguard_firebox.log.source_ip_geo.country_iso_code",
                        v.clone(),
                    )?;
                }
                if let Some(v) = geo.get("country_name") {
                    event.set(
                        "watchguard_firebox.log.source_ip_geo.country_name",
                        v.clone(),
                    )?;
                }
                if let Some(v) = geo.get("continent_name") {
                    event.set(
                        "watchguard_firebox.log.source_ip_geo.continent_name",
                        v.clone(),
                    )?;
                }
                if let Some(v) = geo.get("region_iso_code") {
                    event.set(
                        "watchguard_firebox.log.source_ip_geo.region_iso_code",
                        v.clone(),
                    )?;
                }
                if let Some(v) = geo.get("region_name") {
                    event.set(
                        "watchguard_firebox.log.source_ip_geo.region_name",
                        v.clone(),
                    )?;
                }
                if let Some(v) = geo.get("city_name") {
                    event.set("watchguard_firebox.log.source_ip_geo.city_name", v.clone())?;
                }
                if let Some(v) = geo.get("timezone") {
                    event.set("watchguard_firebox.log.source_ip_geo.timezone", v.clone())?;
                }
                if let Some(v) = geo.get("location") {
                    event.set("watchguard_firebox.log.source_ip_geo.location", v.clone())?;
                }
            }
        }
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.source_ip_geo")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("source.geo", v)?;
    }
    if event.has_value("watchguard_firebox.log.destination_ip") {
        if let Some(ip_str) = event.get_string("watchguard_firebox.log.destination_ip") {
            let ip_str = ip_str.to_string();
            // GeoIP enrichment (GeoLite2-City.mmdb)
            if let Ok(geo) = geoip_lookup("geoip_city", &ip_str) {
                if let Some(v) = geo.get("country_iso_code") {
                    event.set(
                        "watchguard_firebox.log.destination_ip_geo.country_iso_code",
                        v.clone(),
                    )?;
                }
                if let Some(v) = geo.get("country_name") {
                    event.set(
                        "watchguard_firebox.log.destination_ip_geo.country_name",
                        v.clone(),
                    )?;
                }
                if let Some(v) = geo.get("continent_name") {
                    event.set(
                        "watchguard_firebox.log.destination_ip_geo.continent_name",
                        v.clone(),
                    )?;
                }
                if let Some(v) = geo.get("region_iso_code") {
                    event.set(
                        "watchguard_firebox.log.destination_ip_geo.region_iso_code",
                        v.clone(),
                    )?;
                }
                if let Some(v) = geo.get("region_name") {
                    event.set(
                        "watchguard_firebox.log.destination_ip_geo.region_name",
                        v.clone(),
                    )?;
                }
                if let Some(v) = geo.get("city_name") {
                    event.set(
                        "watchguard_firebox.log.destination_ip_geo.city_name",
                        v.clone(),
                    )?;
                }
                if let Some(v) = geo.get("timezone") {
                    event.set(
                        "watchguard_firebox.log.destination_ip_geo.timezone",
                        v.clone(),
                    )?;
                }
                if let Some(v) = geo.get("location") {
                    event.set(
                        "watchguard_firebox.log.destination_ip_geo.location",
                        v.clone(),
                    )?;
                }
            }
        }
    }
    if let Some(v) = event
        .get("watchguard_firebox.log.destination_ip_geo")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("destination.geo", v)?;
    }
    event.remove("_temp");
    event.remove("watchguard_firebox.log.rcvd_bytes");
    event.remove("watchguard_firebox.log.sent_bytes");
    event.remove("watchguard_firebox.log.email_len");
    event.remove("watchguard_firebox.log.host");
    event.remove("watchguard_firebox.log.ipaddress");
    event.remove("watchguard_firebox.log.num_recipients");
    event.remove("watchguard_firebox.log.rcvd_pkts");
    event.remove("watchguard_firebox.log.sent_pkts");
    event.remove("watchguard_firebox.log.ctl_src");
    event.remove("watchguard_firebox.log.ctl_dst");
    event.remove("watchguard_firebox.log.user");
    event.remove("watchguard_firebox.log.src_user");
    event.remove("watchguard_firebox.log.dst_user");
    event.remove("watchguard_firebox.log.response");
    *ran_to_end = true;
    Ok(TransformResult::Continue)
}

fn steps_6(event: &mut dfe_runtime::Event, ran_to_end: &mut bool) -> Result<TransformResult> {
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
        event.remove("watchguard_firebox.log.action");
        event.remove("watchguard_firebox.log.app_name");
        event.remove("watchguard_firebox.log.arg");
        event.remove("watchguard_firebox.log.authenticated_user");
        event.remove("watchguard_firebox.log.authenticated_user_domain");
        event.remove("watchguard_firebox.log.bytes_in");
        event.remove("watchguard_firebox.log.bytes_out");
        event.remove("watchguard_firebox.log.certificate_issuer");
        event.remove("watchguard_firebox.log.certificate_subject");
        event.remove("watchguard_firebox.log.client_ssl");
        event.remove("watchguard_firebox.log.cn");
        event.remove("watchguard_firebox.log.destination_name");
        event.remove("watchguard_firebox.log.destination_user");
        event.remove("watchguard_firebox.log.destination_user_domain");
        event.remove("watchguard_firebox.log.dlp_rule");
        event.remove("watchguard_firebox.log.dns_question");
        event.remove("watchguard_firebox.log.file_name");
        event.remove("watchguard_firebox.log.hostname");
        event.remove("watchguard_firebox.log.in_interface_name");
        event.remove("watchguard_firebox.log.md5");
        event.remove("watchguard_firebox.log.method");
        event.remove("watchguard_firebox.log.op");
        event.remove("watchguard_firebox.log.out_interface_name");
        event.remove("watchguard_firebox.log.packets_in");
        event.remove("watchguard_firebox.log.packets_out");
        event.remove("watchguard_firebox.log.path");
        event.remove("watchguard_firebox.log.protocol");
        event.remove("watchguard_firebox.log.query_class");
        event.remove("watchguard_firebox.log.query_opcode");
        event.remove("watchguard_firebox.log.query_type");
        event.remove("watchguard_firebox.log.reason");
        event.remove("watchguard_firebox.log.recipients");
        event.remove("watchguard_firebox.log.record_type");
        event.remove("watchguard_firebox.log.response_code");
        event.remove("watchguard_firebox.log.response_size");
        event.remove("watchguard_firebox.log.sender");
        event.remove("watchguard_firebox.log.service");
        event.remove("watchguard_firebox.log.severity");
        event.remove("watchguard_firebox.log.signature_category");
        event.remove("watchguard_firebox.log.size");
        event.remove("watchguard_firebox.log.sni");
        event.remove("watchguard_firebox.log.source_user");
        event.remove("watchguard_firebox.log.source_user_domain");
        event.remove("watchguard_firebox.log.user_domain");
        event.remove("watchguard_firebox.log.user_name");
        event.remove("watchguard_firebox.log.virus");
        event.remove("watchguard_firebox.log.source_ip_geo.city_name");
        event.remove("watchguard_firebox.log.source_ip_geo.continent_name");
        event.remove("watchguard_firebox.log.source_ip_geo.country_iso_code");
        event.remove("watchguard_firebox.log.source_ip_geo.country_name");
        event.remove("watchguard_firebox.log.source_ip_geo.location");
        event.remove("watchguard_firebox.log.source_ip_geo.region_iso_code");
        event.remove("watchguard_firebox.log.source_ip_geo.region_name");
        event.remove("watchguard_firebox.log.destination_ip_geo.city_name");
        event.remove("watchguard_firebox.log.destination_ip_geo.continent_name");
        event.remove("watchguard_firebox.log.destination_ip_geo.country_iso_code");
        event.remove("watchguard_firebox.log.destination_ip_geo.country_name");
        event.remove("watchguard_firebox.log.destination_ip_geo.location");
        event.remove("watchguard_firebox.log.destination_ip_geo.region_iso_code");
        event.remove("watchguard_firebox.log.destination_ip_geo.region_name");
    }
    *ran_to_end = true;
    Ok(TransformResult::Continue)
}
