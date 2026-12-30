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

            let _cond = {
                event.has_value("error.message")
                    && !event.has_value("message")
                    && !event.has_value("event.original")
            };
            if _cond {
                return Ok(TransformResult::Continue);
            }

            event.set("event.category", Value::Array(vec![json!("configuration")]))?;

            let _cond = { event.get_str("event.reason") == Some("want_more") };
            if _cond {
                return Ok(TransformResult::Drop);
            }

            event.set("event.type", Value::Array(vec![json!("info")]))?;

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

            parse_json_field(event, "event.original", "json")?;

            event.set("event.kind", json!("state"))?;

            let _cond = {
                event.has_value("json.creation_date")
                    && event.get_str("json.creation_date") != Some("")
            };
            if _cond {
                if let Some(date_str) = event.get_as_string("json.creation_date") {
                    let parsed = parse_date_or_error(
                        "json.creation_date",
                        &date_str,
                        &["UNIX"],
                        None,
                        None,
                    )?;
                    event.set("json.creation_date", parsed)?;
                }
            }

            let _cond = {
                event.has_value("json.last_modification_date")
                    && event.get_str("json.last_modification_date") != Some("")
            };
            if _cond {
                if let Some(date_str) = event.get_as_string("json.last_modification_date") {
                    let parsed = parse_date_or_error(
                        "json.last_modification_date",
                        &date_str,
                        &["UNIX"],
                        None,
                        None,
                    )?;
                    event.set("json.last_modification_date", parsed)?;
                }
            }

            let _cond = {
                event.has_value("json.starttime") && event.get_str("json.starttime") != Some("")
            };
            if _cond {
                if let Some(date_str) = event.get_as_string("json.starttime") {
                    let parsed = parse_date_or_error(
                        "json.starttime",
                        &date_str,
                        &["yyyyMMdd'T'HHmmss"],
                        None,
                        None,
                    )?;
                    event.set("json.starttime", parsed)?;
                }
            }

            let _cond = {
                event.has_value("json.scan_details.info.scan_start")
                    && event.get_str("json.scan_details.info.scan_start") != Some("")
            };
            if _cond {
                if let Some(date_str) = event.get_as_string("json.scan_details.info.scan_start") {
                    let parsed = parse_date_or_error(
                        "json.scan_details.info.scan_start",
                        &date_str,
                        &["UNIX"],
                        None,
                        None,
                    )?;
                    event.set("json.scan_details.info.scan_start", parsed)?;
                }
            }

            let _cond = {
                event.has_value("json.scan_details.info.scan_end")
                    && event.get_str("json.scan_details.info.scan_end") != Some("")
            };
            if _cond {
                if let Some(date_str) = event.get_as_string("json.scan_details.info.scan_end") {
                    let parsed = parse_date_or_error(
                        "json.scan_details.info.scan_end",
                        &date_str,
                        &["UNIX"],
                        None,
                        None,
                    )?;
                    event.set("json.scan_details.info.scan_end", parsed)?;
                }
            }

            let _cond = {
                event.has_value("json.scan_details.info.timestamp")
                    && event.get_str("json.scan_details.info.timestamp") != Some("")
            };
            if _cond {
                if let Some(date_str) = event.get_as_string("json.scan_details.info.timestamp") {
                    let parsed = parse_date_or_error(
                        "json.scan_details.info.timestamp",
                        &date_str,
                        &["UNIX"],
                        None,
                        None,
                    )?;
                    event.set("json.scan_details.info.timestamp", parsed)?;
                }
            }

            if event.has_value("json.scan_details.history") {
                foreach_array(event, "json.scan_details.history", |event| {
                    // ignore_failure: true
                    let _ = (|| -> Result<()> {
                        if let Some(date_str) = event.get_as_string("_ingest._value.creation_date")
                        {
                            let parsed = parse_date_or_error(
                                "_ingest._value.creation_date",
                                &date_str,
                                &["UNIX"],
                                None,
                                None,
                            )?;
                            event.set("_ingest._value.creation_date", parsed)?;
                        }
                        Ok(())
                    })();
                    Ok(())
                })?;
            }

            if event.has_value("json.scan_details.history") {
                foreach_array(event, "json.scan_details.history", |event| {
                    // ignore_failure: true
                    let _ = (|| -> Result<()> {
                        if let Some(date_str) =
                            event.get_as_string("_ingest._value.last_modification_date")
                        {
                            let parsed = parse_date_or_error(
                                "_ingest._value.last_modification_date",
                                &date_str,
                                &["UNIX"],
                                None,
                                None,
                            )?;
                            event.set("_ingest._value.last_modification_date", parsed)?;
                        }
                        Ok(())
                    })();
                    Ok(())
                })?;
            }

            let _cond = {
                event.has_value("json.scan_details.info.scanner_start")
                    && event.get_str("json.scan_details.info.scanner_start") != Some("")
            };
            if _cond {
                // ignore_failure: true
                let _ = (|| -> Result<()> {
                    if let Some(date_str) =
                        event.get_as_string("json.scan_details.info.scanner_start")
                    {
                        let parsed = parse_date_or_error(
                            "json.scan_details.info.scanner_start",
                            &date_str,
                            &["UNIX", "ISO8601"],
                            None,
                            None,
                        )?;
                        event.set("json.scan_details.info.scanner_start", parsed)?;
                    }
                    Ok(())
                })();
            }

            let _cond = {
                event.has_value("json.scan_details.info.scanner_end")
                    && event.get_str("json.scan_details.info.scanner_end") != Some("")
            };
            if _cond {
                // ignore_failure: true
                let _ = (|| -> Result<()> {
                    if let Some(date_str) =
                        event.get_as_string("json.scan_details.info.scanner_end")
                    {
                        let parsed = parse_date_or_error(
                            "json.scan_details.info.scanner_end",
                            &date_str,
                            &["UNIX", "ISO8601"],
                            None,
                            None,
                        )?;
                        event.set("json.scan_details.info.scanner_end", parsed)?;
                    }
                    Ok(())
                })();
            }

            event.remove("json.scan_details.filters");

            if event.has_value("json") {
                event.rename("json", "tenable_io.scan")?;
            }

            let _cond = { event.has_value("tenable_io.scan.scan_details") };
            if _cond {
                // The pipeline's script, run by the runtime's equivalent
                painless_exec_plan(
                    event,
                    compiled_painless!(
                        "865e317932fe09e4e6bad1527e3c68a188d9b62e6aa49ba443e0e4ffc3254fee",
                        r#"{"params":null,"known":[]}"#
                    ),
                )?;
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

            Ok(TransformResult::Continue)
        })(event);

        match outcome {
            Ok(TransformResult::Drop) => return Ok(TransformResult::Drop),
            Ok(_) => {}
            Err(err) => {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.append(
                    "error.message",
                    json!(
                        event
                            .get("_ingest.on_failure_message")
                            .map_or_else(String::new, template_to_string)
                    ),
                )?;
                event.set("event.kind", json!("pipeline_error"))?;
                event.append_unique("tags", json!("preserve_original_event"))?;
                event.remove("_ingest.on_failure_message");
            }
        }

        Ok(TransformResult::Continue)
    }
}
