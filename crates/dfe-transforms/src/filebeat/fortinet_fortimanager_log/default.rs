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

    event.set("event.kind", json!("event"))?;

    event.set("event.type", Value::Array(vec![json!("info")]))?;

    let _cond = { !event.has_value("event.original") };
    if _cond {
        if event.has_value("message") {
            event.rename("message", "event.original")?;
        }
    }

    if let Some(input) = event.get_string("event.original") {
        // Grok pattern: ^(?:<%{NUMBER:fortimanager.log.priority_number:long}>)?%{GREEDYDATA:syslog5424_sd}$
        if !cached_grok!(
            "^(?:<%{NUMBER:fortimanager.log.priority_number:long}>)?%{GREEDYDATA:syslog5424_sd}$"
        )
        .extract_into(&input, event)?
        {
            return Err(TransformError::GrokNoMatch { value: input });
        }
    }

    gsub_field(
        event,
        "syslog5424_sd",
        "syslog5424_sd",
        cached_regex!("[\u{0}-\u{1f}\u{7f}]"),
        "",
    )?;

    let _cond = { event.has_value("syslog5424_sd") };
    if _cond {
        // The pipeline's script, run by the runtime's equivalent
        painless_exec_plan(
            event,
            compiled_painless!(
                "cd2c37f46163c7ba65a9a34ebd4a9542a4e39bd04a23b1ac4aa84a231f135c3b",
                r#"{"params":null,"known":[{"SplitUnquotedKv":{"source":"syslog5424_sd","target":"_temp","field_sep":" ","pair_sep":"="}}]}"#
            ),
        )?;
    }

    // The pipeline's script, run by the runtime's equivalent
    painless_exec_plan(
        event,
        compiled_painless!(
            "2861d68db742e9cb94e4325d586dd1f25cee7666967b2fecfc920a83a42d1770",
            r#"{"params":{"SentinelRemoval":null},"known":["SentinelRemovalLiteral"]}"#,
            r#"def fw = ctx._temp;\nif (fw != null) {\n    // We will remove any keys that are non-words to avoid polluting documents\n    def pat = /\\W+/; \n    fw.entrySet().removeIf(entry -> entry.getValue() == \"N/A\" || pat.matcher(entry.getKey()).find());\n}\n"#
        ),
    )?;

    if event.has_value("_temp.changes") {
        event.rename("_temp.changes", "fortimanager.log.changes")?;
    }

    if event.has_value("_temp.pri") {
        event.rename("_temp.pri", "fortimanager.log.pri")?;
    }

    if event.has_value("_temp.intfname") {
        event.rename("_temp.intfname", "fortimanager.log.intfname")?;
    }

    if event.has_value("_temp.importance") {
        event.rename("_temp.importance", "fortimanager.log.importance")?;
    }

    if event.has_value("_temp.function") {
        event.rename("_temp.function", "fortimanager.log.function")?;
    }

    if event.has_value("_temp.detail") {
        event.rename("_temp.detail", "fortimanager.log.detail")?;
    }

    if event.has_value("_temp.desc") {
        event.rename("_temp.desc", "fortimanager.log.desc")?;
    }

    if event.has_value("_temp.dbver") {
        event.rename("_temp.dbver", "fortimanager.log.db.ver")?;
    }

    if event.has_value("_temp.app") {
        event.rename("_temp.app", "fortimanager.log.app")?;
    }

    if event.has_value("_temp.bid") {
        event.rename("_temp.bid", "fortimanager.log.bid")?;
    }

    if event.has_value("_temp.profname") {
        event.rename("_temp.profname", "fortimanager.log.prof_name")?;
    }

    if event.has_value("_temp.epid") {
        event.rename("_temp.epid", "fortimanager.log.epid")?;
    }

    if event.has_value("_temp.dstepid") {
        event.rename("_temp.dstepid", "fortimanager.log.dste.pid")?;
    }

    if event.has_value("_temp.dsteuid") {
        event.rename("_temp.dsteuid", "fortimanager.log.dste.uid")?;
    }

    if event.has_value("_temp.id") {
        event.rename("_temp.id", "fortimanager.log.event.id")?;
    }

    if event.has_value("_temp.event_type") {
        event.rename("_temp.event_type", "fortimanager.log.event.type")?;
    }

    if let Some(v) = event
        .get("fortimanager.log.event.id")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("event.id", v)?;
    }

    if event.has_value("_temp.userid") {
        event.rename("_temp.userid", "fortimanager.log.user.id")?;
    }

    if event.has_value("_temp.user") {
        event.rename("_temp.user", "fortimanager.log.user.name")?;
    }

    if event.has_value("_temp.user_type") {
        event.rename("_temp.user_type", "fortimanager.log.user.type")?;
    }

    if event.has_value("_temp.userfrom") {
        event.rename("_temp.userfrom", "fortimanager.log.user.from")?;
    }

    if let Some(v) = event
        .get("fortimanager.log.user.name")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("user.name", v)?;
    }

    if let Some(v) = event
        .get("fortimanager.log.user.id")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("user.id", v)?;
    }

    if event.has_value("_temp.dmstate") {
        event.rename("_temp.dmstate", "fortimanager.log.dm_state")?;
    }

    if event.has_value("_temp.dvid") {
        event.rename("_temp.dvid", "fortimanager.log.dvid")?;
    }

    if event.has_value("_temp.dvmdb_obj") {
        event.rename("_temp.dvmdb_obj", "fortimanager.log.dvmdb_obj")?;
    }

    if event.has_value("_temp.fips_err") {
        event.rename("_temp.fips_err", "fortimanager.log.fips.err")?;
    }

    if event.has_value("_temp.fips_method") {
        event.rename("_temp.fips_method", "fortimanager.log.fips.method")?;
    }

    let _cond = { event.get_str("_temp.module") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("_temp.module") {
                if let Some(val) = event.get("_temp.module") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "_temp.module".into(),
                            message,
                        }
                    })?;
                    event.set("fortimanager.log.module", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set("_ingest.on_failure_processor_tag", "convert_module_to_long")?;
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

    if event.has_value("_temp.metafield") {
        event.rename("_temp.metafield", "fortimanager.log.meta_field.name")?;
    }

    if event.has_value("_temp.metafield_stat") {
        event.rename("_temp.metafield_stat", "fortimanager.log.meta_field.stat")?;
    }

    let _cond = { event.get_str("_temp.metafield_leng") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("_temp.metafield_leng") {
                if let Some(val) = event.get("_temp.metafield_leng") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "_temp.metafield_leng".into(),
                            message,
                        }
                    })?;
                    event.set("fortimanager.log.meta_field.leng", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_metafield_leng_to_long",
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

    if event.has_value("_temp.pkg") {
        event.rename("_temp.pkg", "fortimanager.log.pkg.name")?;
    }

    if event.has_value("_temp.pkgadom") {
        event.rename("_temp.pkgadom", "fortimanager.log.pkg.adom")?;
    }

    if event.has_value("_temp.pkgname") {
        event.rename("_temp.pkgname", "fortimanager.log.pkg.name")?;
    }

    let _cond = { event.get_str("_temp.pkg_oid") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("_temp.pkg_oid") {
                if let Some(val) = event.get("_temp.pkg_oid") {
                    let converted = convert_value(val, "string").map_err(|message| {
                        TransformError::ParseError {
                            path: "_temp.pkg_oid".into(),
                            message,
                        }
                    })?;
                    event.set("fortimanager.log.pkg.oid", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_pkg_oid_to_string",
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

    if event.has_value("_temp.ppkgname") {
        event.rename("_temp.ppkgname", "fortimanager.log.pkg.gname")?;
    }

    if event.has_value("_temp.vd") {
        event.rename("_temp.vd", "fortimanager.log.vdom")?;
    }

    if event.has_value("_temp.adminprof") {
        event.rename("_temp.adminprof", "fortimanager.log.admin_prof")?;
    }

    if event.has_value("_temp.oper_stat") {
        event.rename("_temp.oper_stat", "fortimanager.log.operstat")?;
    }

    if event.has_value("_temp.uploading_oper") {
        event.rename("_temp.uploading_oper", "fortimanager.log.uploading.oper")?;
    }

    if event.has_value("_temp.uploading_server_type") {
        event.rename(
            "_temp.uploading_server_type",
            "fortimanager.log.uploading.server_type",
        )?;
    }

    let _cond = { event.get_str("_temp.uploading_pid") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("_temp.uploading_pid") {
                if let Some(val) = event.get("_temp.uploading_pid") {
                    let converted = convert_value(val, "string").map_err(|message| {
                        TransformError::ParseError {
                            path: "_temp.uploading_pid".into(),
                            message,
                        }
                    })?;
                    event.set("fortimanager.log.uploading.pid", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_uploading_pid_to_string",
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

    let _cond = { event.get_str("_temp.uploading_cur_number") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("_temp.uploading_cur_number") {
                if let Some(val) = event.get("_temp.uploading_cur_number") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "_temp.uploading_cur_number".into(),
                            message,
                        }
                    })?;
                    event.set("fortimanager.log.uploading.cur_number", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_uploading_cur_number_to_long",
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

    let _cond = { event.get_str("_temp.uploading_max_allowed") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("_temp.uploading_max_allowed") {
                if let Some(val) = event.get("_temp.uploading_max_allowed") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "_temp.uploading_max_allowed".into(),
                            message,
                        }
                    })?;
                    event.set("fortimanager.log.uploading.max_allowed", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_uploading_max_allowed_to_long",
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

    if event.has_value("_temp.adom") {
        event.rename("_temp.adom", "fortimanager.log.adom.name")?;
    }

    if let Some(v) = event
        .get("fortimanager.log.adom.name")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("user.domain", v)?;
    }

    let _cond = { event.get_str("_temp.adom_oid") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("_temp.adom_oid") {
                if let Some(val) = event.get("_temp.adom_oid") {
                    let converted = convert_value(val, "string").map_err(|message| {
                        TransformError::ParseError {
                            path: "_temp.adom_oid".into(),
                            message,
                        }
                    })?;
                    event.set("fortimanager.log.adom.oid", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_adom_oid_to_string",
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

    if event.has_value("_temp.adomlock") {
        event.rename("_temp.adomlock", "fortimanager.log.adom.lock")?;
    }

    if event.has_value("_temp.dbstatus") {
        event.rename("_temp.dbstatus", "fortimanager.log.db.status")?;
    }

    if event.has_value("_temp.disk_stat_before") {
        event.rename(
            "_temp.disk_stat_before",
            "fortimanager.log.disk.status.before",
        )?;
    }

    if event.has_value("_temp.disk_stat_current") {
        event.rename(
            "_temp.disk_stat_current",
            "fortimanager.log.disk.status.current",
        )?;
    }

    let _cond = { event.get_str("_temp.disk_label") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("_temp.disk_label") {
                if let Some(val) = event.get("_temp.disk_label") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "_temp.disk_label".into(),
                            message,
                        }
                    })?;
                    event.set("fortimanager.log.disk.label", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_disk_label_to_long",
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

    if event.has_value("_temp.log_id") {
        event.rename("_temp.log_id", "fortimanager.log.id")?;
    }

    if event.has_value("_temp.peer") {
        event.rename("_temp.peer", "fortimanager.log.peer")?;
    }

    if event.has_value("_temp.performed_on") {
        event.rename("_temp.performed_on", "fortimanager.log.performed_on")?;
    }

    if event.has_value("_temp.log_path") {
        event.rename("_temp.log_path", "fortimanager.log.path")?;
    }

    if event.has_value("_temp.logdev_id") {
        event.rename("_temp.logdev_id", "fortimanager.log.device_log.id")?;
    }

    if event.has_value("_temp.logdev_last_logging") {
        event.rename(
            "_temp.logdev_last_logging",
            "fortimanager.log.device_log.last_logging",
        )?;
    }

    if event.has_value("_temp.logdev_name") {
        event.rename("_temp.logdev_name", "fortimanager.log.device_log.name")?;
    }

    if event.has_value("_temp.logdev_offline_duration") {
        event.rename(
            "_temp.logdev_offline_duration",
            "fortimanager.log.device_log.offline_duration",
        )?;
    }

    if event.has_value("_temp.package") {
        event.rename("_temp.package", "fortimanager.log.package.name")?;
    }

    if event.has_value("_temp.package_desc") {
        event.rename("_temp.package_desc", "fortimanager.log.package.desc")?;
    }

    if event.has_value("_temp.package_type") {
        event.rename("_temp.package_type", "fortimanager.log.package.type")?;
    }

    if event.has_value("_temp.logid") {
        event.rename("_temp.logid", "fortimanager.log.id")?;
    }

    if event.has_value("_temp.pty_err") {
        event.rename("_temp.pty_err", "fortimanager.log.pty.err")?;
    }

    if event.has_value("_temp.pty_oper") {
        event.rename("_temp.pty_oper", "fortimanager.log.pty.oper")?;
    }

    if event.has_value("_temp.pty_sess") {
        event.rename("_temp.pty_sess", "fortimanager.log.pty.sess")?;
    }

    if event.has_value("_temp.pty_step") {
        event.rename("_temp.pty_step", "fortimanager.log.pty.step")?;
    }

    if event.has_value("_temp.raid_stat_before") {
        event.rename(
            "_temp.raid_stat_before",
            "fortimanager.log.raid_state.before",
        )?;
    }

    if event.has_value("_temp.raid_stat_current") {
        event.rename(
            "_temp.raid_stat_current",
            "fortimanager.log.raid_state.current",
        )?;
    }

    if event.has_value("_temp.remote_filename") {
        event.rename("_temp.remote_filename", "fortimanager.log.remote.filename")?;
    }

    if event.has_value("_temp.remote_host") {
        event.rename("_temp.remote_host", "fortimanager.log.remote.host")?;
    }

    if event.has_value("_temp.remote_path") {
        event.rename("_temp.remote_path", "fortimanager.log.remote.path")?;
    }

    let _cond = { event.get_str("_temp.remote_ip") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("_temp.remote_ip") {
                if let Some(val) = event.get("_temp.remote_ip") {
                    let converted =
                        convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                            path: "_temp.remote_ip".into(),
                            message,
                        })?;
                    event.set("fortimanager.log.remote.ip", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_remote_ip_to_ip",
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

    let _cond = { event.has_value("_temp.remote.ip") };
    if _cond {
        event.append_unique(
            "related.ip",
            json!(
                event
                    .get("fortimanager.log.remote.ip")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    if let Some(v) = event
        .get("fortimanager.log.remote.ip")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("source.ip", v)?;
    }

    let _cond = { event.get_str("_temp.remote_port") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("_temp.remote_port") {
                if let Some(val) = event.get("_temp.remote_port") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "_temp.remote_port".into(),
                            message,
                        }
                    })?;
                    event.set("fortimanager.log.remote.port", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_remote_port_to_long",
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

    if let Some(v) = event
        .get("fortimanager.log.remote.port")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("source.port", v)?;
    }

    if event.has_value("_temp.sensor_name") {
        event.rename("_temp.sensor_name", "fortimanager.log.sensor.name")?;
    }

    if event.has_value("_temp.sensor_st") {
        event.rename("_temp.sensor_st", "fortimanager.log.sensor.st")?;
    }

    if event.has_value("_temp.sensor_val") {
        event.rename("_temp.sensor_val", "fortimanager.log.sensor.val")?;
    }

    if event.has_value("_temp.upgrade_adom") {
        event.rename("_temp.upgrade_adom", "fortimanager.log.upgrade.adom")?;
    }

    if event.has_value("_temp.upgrade_from") {
        event.rename("_temp.upgrade_from", "fortimanager.log.upgrade.from")?;
    }

    if event.has_value("_temp.upgrade_to") {
        event.rename("_temp.upgrade_to", "fortimanager.log.upgrade.to")?;
    }

    if event.has_value("_temp.runfrom") {
        event.rename("_temp.runfrom", "fortimanager.log.run_from")?;
    }

    if event.has_value("_temp.devname") {
        event.rename("_temp.devname", "fortimanager.log.dev.name")?;
    }

    if let Some(v) = event
        .get("fortimanager.log.dev.name")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("host.hostname", v)?;
    }

    if event.has_value("_temp.devid") {
        event.rename("_temp.devid", "fortimanager.log.dev.id")?;
    }

    let _cond = { event.get_str("_temp.dev_oid") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("_temp.dev_oid") {
                if let Some(val) = event.get("_temp.dev_oid") {
                    let converted = convert_value(val, "string").map_err(|message| {
                        TransformError::ParseError {
                            path: "_temp.dev_oid".into(),
                            message,
                        }
                    })?;
                    event.set("fortimanager.log.dev.oid", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_dev_oid_to_string",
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

    if event.has_value("_temp.devlog") {
        event.rename("_temp.devlog", "fortimanager.log.dev.log")?;
    }

    if event.has_value("_temp.devgrps") {
        event.rename("_temp.devgrps", "fortimanager.log.dev.grps")?;
    }

    let _cond = { event.get_str("_temp.session_id") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("_temp.session_id") {
                if let Some(val) = event.get("_temp.session_id") {
                    let converted = convert_value(val, "string").map_err(|message| {
                        TransformError::ParseError {
                            path: "_temp.session_id".into(),
                            message,
                        }
                    })?;
                    event.set("fortimanager.log.session_id", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_session_id_to_string",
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

    let _cond = { event.get_str("_temp.revision") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("_temp.revision") {
                if let Some(val) = event.get("_temp.revision") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "_temp.revision".into(),
                            message,
                        }
                    })?;
                    event.set("fortimanager.log.revision", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_revision_to_long",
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

    let _cond = { event.get_str("_temp.setup") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("_temp.setup") {
                if let Some(val) = event.get("_temp.setup") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "_temp.setup".into(),
                            message,
                        }
                    })?;
                    event.set("fortimanager.log.setup", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set("_ingest.on_failure_processor_tag", "convert_setup_to_long")?;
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

    let _cond = { event.get_str("_temp.valid") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("_temp.valid") {
                if let Some(val) = event.get("_temp.valid") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "_temp.valid".into(),
                            message,
                        }
                    })?;
                    event.set("fortimanager.log.valid", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set("_ingest.on_failure_processor_tag", "convert_valid_to_long")?;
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

    let _cond = { event.get_str("_temp.rate") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("_temp.rate") {
                if let Some(val) = event.get("_temp.rate") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "_temp.rate".into(),
                            message,
                        }
                    })?;
                    event.set("fortimanager.log.rate", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set("_ingest.on_failure_processor_tag", "convert_rate_to_long")?;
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

    let _cond = { event.get_str("_temp.logratelimit") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("_temp.logratelimit") {
                if let Some(val) = event.get("_temp.logratelimit") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "_temp.logratelimit".into(),
                            message,
                        }
                    })?;
                    event.set("fortimanager.log.rate_limit", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_logratelimit_to_long",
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

    let _cond = { event.get_str("_temp.logratepeak") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("_temp.logratepeak") {
                if let Some(val) = event.get("_temp.logratepeak") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "_temp.logratepeak".into(),
                            message,
                        }
                    })?;
                    event.set("fortimanager.log.rate_peak", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_logratepeak_to_long",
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

    let _cond = { event.get_str("_temp.memusage") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("_temp.memusage") {
                if let Some(val) = event.get("_temp.memusage") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "_temp.memusage".into(),
                            message,
                        }
                    })?;
                    event.set("fortimanager.log.mem_usage", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_memusage_to_long",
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

    if event.has_value("_temp.device") {
        event.rename("_temp.device", "fortimanager.log.device.name")?;
    }

    if let Some(v) = event
        .get("fortimanager.log.device.name")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("observer.name", v)?;
    }

    if event.has_value("_temp.device_id") {
        event.rename("_temp.device_id", "fortimanager.log.device.id")?;
    }

    if let Some(v) = event
        .get("fortimanager.log.device.id")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("device.id", v)?;
    }

    if event.has_value("_temp.action") {
        event.rename("_temp.action", "fortimanager.log.action")?;
    }

    if let Some(v) = event
        .get("fortimanager.log.action")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("event.action", v)?;
    }

    if let Some(v) = event
        .get("_temp.tz")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("event.timezone", v)?;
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

    if event.has_value("_temp.msg") {
        event.rename("_temp.msg", "fortimanager.log.msg")?;
    }

    if let Some(v) = event
        .get("fortimanager.log.msg")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("message", v)?;
    }

    let _cond = { event.get_str("_temp.pid") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("_temp.pid") {
                if let Some(val) = event.get("_temp.pid") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "_temp.pid".into(),
                            message,
                        }
                    })?;
                    event.set("fortimanager.log.pid", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set("_ingest.on_failure_processor_tag", "convert_pid_to_long")?;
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

    if let Some(v) = event
        .get("fortimanager.log.pid")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("process.pid", v)?;
    }

    // The pipeline's script, run by the runtime's equivalent
    painless_exec_plan(
        event,
        compiled_painless!(
            "121344a177e8206e8b7bb243661249efd661c3d231773949e8f243905093acf5",
            r#"{"params":null,"known":[{"GuardedCopy":{"literals":{"statements":[{"If":{"test":[[{"Compare":{"path":"_temp.time","wanted":"Null","negated":true,"lowered":false}},{"Compare":{"path":"_temp.date","wanted":"Null","negated":true,"lowered":false}},{"Compare":{"path":"_temp.tz","wanted":"Null","negated":true,"lowered":false}}]],"then":[{"Literal":{"Set":{"path":"_temp.date","value":{"Concat":{"pieces":[{"Field":"_temp.date"},{"Literal":"T"},{"Field":"_temp.time"},{"Field":"_temp.tz"}],"fold":"None"}}}}}],"alt":[]}}],"whole":true},"fallback":null}}]}"#
        ),
    )?;

    let _cond = { event.has_value("_temp.date") && event.get_str("_temp.date") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if let Some(date_str) = event.get_as_string("_temp.date") {
                match parse_date_out(&date_str, &["ISO8601"], None, None) {
                    Some(parsed) => event.set("@timestamp", parsed)?,
                    None => {
                        return Err(TransformError::ParseError {
                            path: "_temp.date".into(),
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

    let _cond = { event.has_value("_temp.date") && event.get_str("_temp.date") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if let Some(date_str) = event.get_as_string("_temp.date") {
                match parse_date_out(&date_str, &["ISO8601"], None, None) {
                    Some(parsed) => event.set("fortimanager.log.date", parsed)?,
                    None => {
                        return Err(TransformError::ParseError {
                            path: "_temp.date".into(),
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
                "date_rename_to_custom_date",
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

    if event.has_value("_temp.extrainfo") {
        event.rename("_temp.extrainfo", "fortimanager.log.extra_info")?;
    }

    if event.has_value("_temp.newname") {
        event.rename("_temp.newname", "fortimanager.log.new.name")?;
    }

    if event.has_value("_temp.new_version") {
        event.rename("_temp.new_version", "fortimanager.log.new.version")?;
    }

    if event.has_value("_temp.new_value") {
        event.rename("_temp.new_value", "fortimanager.log.new.value")?;
    }

    if event.has_value("_temp.instpkg") {
        event.rename("_temp.instpkg", "fortimanager.log.inst.pkg")?;
    }

    if event.has_value("_temp.inst_dev") {
        event.rename("_temp.inst_dev", "fortimanager.log.inst.dev")?;
    }

    if event.has_value("_temp.inst_adom") {
        event.rename("_temp.inst_adom", "fortimanager.log.inst.adom")?;
    }

    if event.has_value("_temp.certname") {
        event.rename("_temp.certname", "fortimanager.log.cert.name")?;
    }

    if event.has_value("_temp.certtype") {
        event.rename("_temp.certtype", "fortimanager.log.cert.type")?;
    }

    if event.has_value("_temp.attrname") {
        event.rename("_temp.attrname", "fortimanager.log.attribute_name")?;
    }

    if event.has_value("_temp.authmsg") {
        event.rename("_temp.authmsg", "fortimanager.log.auth_msg")?;
    }

    if event.has_value("_temp.object") {
        event.rename("_temp.object", "fortimanager.log.object")?;
    }

    if event.has_value("_temp.offline_stat") {
        event.rename("_temp.offline_stat", "fortimanager.log.offline_stat")?;
    }

    if event.has_value("_temp.old_value") {
        event.rename("_temp.old_value", "fortimanager.log.old_value")?;
    }

    if event.has_value("_temp.pre_version") {
        event.rename("_temp.pre_version", "fortimanager.log.pre_version")?;
    }

    if event.has_value("_temp.operation") {
        event.rename("_temp.operation", "fortimanager.log.operation")?;
    }

    if event.has_value("_temp.objattr") {
        event.rename("_temp.objattr", "fortimanager.log.obj.attr")?;
    }

    if event.has_value("_temp.objname") {
        event.rename("_temp.objname", "fortimanager.log.obj.name")?;
    }

    if event.has_value("_temp.objtype") {
        event.rename("_temp.objtype", "fortimanager.log.obj.type")?;
    }

    if event.has_value("_temp.path") {
        event.rename("_temp.path", "fortimanager.log.obj.path")?;
    }

    if event.has_value("_temp.level") {
        event.rename("_temp.level", "fortimanager.log.level")?;
    }

    if let Some(v) = event
        .get("fortimanager.log.level")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("log.level", v)?;
    }

    if event.has_value("_temp.file") {
        event.rename("_temp.file", "fortimanager.log.file")?;
    }

    if let Some(v) = event
        .get("fortimanager.log.file")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("file.name", v)?;
    }

    if event.has_value("_temp.confstatus") {
        event.rename("_temp.confstatus", "fortimanager.log.conf_status")?;
    }

    if event.has_value("_temp.constmsg") {
        event.rename("_temp.constmsg", "fortimanager.log.const_msg")?;
    }

    if event.has_value("_temp.euid") {
        event.rename("_temp.euid", "fortimanager.log.euid")?;
    }

    if event.has_value("_temp.error") {
        event.rename("_temp.error", "fortimanager.log.error")?;
    }

    let _cond = { event.get_str("_temp.errcode") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("_temp.errcode") {
                if let Some(val) = event.get("_temp.errcode") {
                    let converted = convert_value(val, "string").map_err(|message| {
                        TransformError::ParseError {
                            path: "_temp.errcode".into(),
                            message,
                        }
                    })?;
                    event.set("fortimanager.log.err_code", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_errcode_to_string",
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

    if let Some(v) = event
        .get("fortimanager.log.err_code")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("error.code", v)?;
    }

    if event.has_value("_temp.connect_status") {
        event.rename("_temp.connect_status", "fortimanager.log.connect_status")?;
    }

    if event.has_value("_temp.condition") {
        event.rename("_temp.condition", "fortimanager.log.condition")?;
    }

    if event.has_value("_temp.comment") {
        event.rename("_temp.comment", "fortimanager.log.comment")?;
    }

    if event.has_value("_temp.cmd_from") {
        event.rename("_temp.cmd_from", "fortimanager.log.cmd_from")?;
    }

    if event.has_value("_temp.cli_act") {
        event.rename("_temp.cli_act", "fortimanager.log.cli_act")?;
    }

    if event.has_value("_temp.cause") {
        event.rename("_temp.cause", "fortimanager.log.cause")?;
    }

    if event.has_value("_temp.category") {
        event.rename("_temp.category", "fortimanager.log.category")?;
    }

    if event.has_value("_temp.zip_path") {
        event.rename("_temp.zip_path", "fortimanager.log.zip_path")?;
    }

    if event.has_value("_temp.whitelist_size") {
        event.rename("_temp.whitelist_size", "fortimanager.log.whitelist_size")?;
    }

    if event.has_value("_temp.version") {
        event.rename("_temp.version", "fortimanager.log.version")?;
    }

    if event.has_value("_temp.vdoms") {
        event.rename("_temp.vdoms", "fortimanager.log.vdoms")?;
    }

    if event.has_value("_temp.vdom") {
        event.rename("_temp.vdom", "fortimanager.log.vdom")?;
    }

    if event.has_value("_temp.ustr") {
        event.rename("_temp.ustr", "fortimanager.log.ustr")?;
    }

    if event.has_value("_temp.type") {
        event.rename("_temp.type", "fortimanager.log.type")?;
    }

    if event.has_value("_temp.url") {
        event.rename("_temp.url", "fortimanager.log.url")?;
    }

    if event.has_value("_temp.upg_act") {
        event.rename("_temp.upg_act", "fortimanager.log.upg_act")?;
    }

    if event.has_value("_temp.uid") {
        event.rename("_temp.uid", "fortimanager.log.uid")?;
    }

    if event.has_value("_temp.upddb_ver") {
        event.rename("_temp.upddb_ver", "fortimanager.log.upddb_ver")?;
    }

    if event.has_value("_temp.to_version") {
        event.rename("_temp.to_version", "fortimanager.log.to_version")?;
    }

    if event.has_value("_temp.to_release") {
        event.rename("_temp.to_release", "fortimanager.log.to_release")?;
    }

    if event.has_value("_temp.title") {
        event.rename("_temp.title", "fortimanager.log.title")?;
    }

    if event.has_value("_temp.sw_version") {
        event.rename("_temp.sw_version", "fortimanager.log.sw_version")?;
    }

    if event.has_value("_temp.subtype") {
        event.rename("_temp.subtype", "fortimanager.log.subtype")?;
    }

    if event.has_value("_temp.status") {
        event.rename("_temp.status", "fortimanager.log.status")?;
    }

    if event.has_value("_temp.state") {
        event.rename("_temp.state", "fortimanager.log.state")?;
    }

    if event.has_value("_temp.shutdown_reason") {
        event.rename("_temp.shutdown_reason", "fortimanager.log.shutdown_reason")?;
    }

    if event.has_value("_temp.service") {
        event.rename("_temp.service", "fortimanager.log.service")?;
    }

    if event.has_value("_temp.serial") {
        event.rename("_temp.serial", "fortimanager.log.serial")?;
    }

    if event.has_value("_temp.script") {
        event.rename("_temp.script", "fortimanager.log.script")?;
    }

    if event.has_value("_temp.rundb_ver") {
        event.rename("_temp.rundb_ver", "fortimanager.log.rundb_ver")?;
    }

    if event.has_value("_temp.result") {
        event.rename("_temp.result", "fortimanager.log.result")?;
    }

    if event.has_value("_temp.reboot_reason") {
        event.rename("_temp.reboot_reason", "fortimanager.log.reboot_reason")?;
    }

    if event.has_value("_temp.protocol") {
        event.rename("_temp.protocol", "fortimanager.log.protocol")?;
    }

    let _cond = { event.get_str("_temp.srcip") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("_temp.srcip") {
                if let Some(val) = event.get("_temp.srcip") {
                    let converted =
                        convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                            path: "_temp.srcip".into(),
                            message,
                        })?;
                    event.set("fortimanager.log.srcip", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set("_ingest.on_failure_processor_tag", "convert_srcip_to_ip")?;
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

    if let Some(v) = event
        .get("fortimanager.log.srcip")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("source.ip", v)?;
    }

    if event.has_value("_temp.srcname") {
        event.rename("_temp.srcname", "fortimanager.log.srcname")?;
    }

    if let Some(v) = event
        .get("fortimanager.log.srcname")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("source.address", v)?;
    }

    let _cond = { event.get_str("_temp.srcport") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("_temp.srcport") {
                if let Some(val) = event.get("_temp.srcport") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "_temp.srcport".into(),
                            message,
                        }
                    })?;
                    event.set("fortimanager.log.srcport", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set("_ingest.on_failure_processor_tag", "convert_srcport")?;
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

    if let Some(v) = event
        .get("fortimanager.log.srcport")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("source.port", v)?;
    }

    let _cond = { event.get_str("_temp.dstip") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("_temp.dstip") {
                if let Some(val) = event.get("_temp.dstip") {
                    let converted =
                        convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                            path: "_temp.dstip".into(),
                            message,
                        })?;
                    event.set("fortimanager.log.dstip", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set("_ingest.on_failure_processor_tag", "convert_dstip_to_ip")?;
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

    if let Some(v) = event
        .get("fortimanager.log.dstip")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("destination.ip", v)?;
    }

    if event.has_value("_temp.dstname") {
        event.rename("_temp.dstname", "fortimanager.log.dstname")?;
    }

    if let Some(v) = event
        .get("fortimanager.log.dstname")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("destination.address", v)?;
    }

    if event.has_value("_temp.dstcountry") {
        event.rename("_temp.dstcountry", "fortimanager.log.dstcountry")?;
    }

    if let Some(v) = event
        .get("fortimanager.log.dstcountry")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("destination.geo.country_name", v)?;
    }

    if event.has_value("_temp.unauthuser") {
        event.rename("_temp.unauthuser", "fortimanager.log.unauthuser")?;
    }

    if let Some(v) = event
        .get("fortimanager.log.unauthuser")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("user.name", v)?;
    }

    let _cond = { event.get_str("_temp.sentbyte") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("_temp.sentbyte") {
                if let Some(val) = event.get("_temp.sentbyte") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "_temp.sentbyte".into(),
                            message,
                        }
                    })?;
                    event.set("fortimanager.log.sentbyte", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set("_ingest.on_failure_processor_tag", "convert_sentbyte")?;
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

    if let Some(v) = event
        .get("fortimanager.log.sentbyte")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("source.bytes", v)?;
    }

    *ran_to_end = true;
    Ok(TransformResult::Continue)
}

fn steps_2(event: &mut dfe_runtime::Event, ran_to_end: &mut bool) -> Result<TransformResult> {
    let _cond = { event.get_str("_temp.rcvdbyte") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("_temp.rcvdbyte") {
                if let Some(val) = event.get("_temp.rcvdbyte") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "_temp.rcvdbyte".into(),
                            message,
                        }
                    })?;
                    event.set("fortimanager.log.rcvdbyte", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set("_ingest.on_failure_processor_tag", "convert_rcvdbyte")?;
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

    if let Some(v) = event
        .get("fortimanager.log.rcvdbyte")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("destination.bytes", v)?;
    }

    if event.has_value("_temp.osname") {
        event.rename("_temp.osname", "fortimanager.log.osname")?;
    }

    if let Some(v) = event
        .get("fortimanager.log.osname")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("os.name", v)?;
    }

    if event.has_value("_temp.direction") {
        event.rename("_temp.direction", "fortimanager.log.direction")?;
    }

    if let Some(v) = event
        .get("fortimanager.log.direction")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("network.direction", v)?;
    }

    let _cond = { event.get_str("network.direction") == Some("incoming") };
    if _cond {
        event.set("network.direction", json!("inbound"))?;
    }

    let _cond = { event.get_str("network.direction") == Some("outgoing") };
    if _cond {
        event.set("network.direction", json!("outbound"))?;
    }

    if event.has_value("_temp.crlevel") {
        event.rename("_temp.crlevel", "fortimanager.log.crlevel")?;
    }

    if let Some(v) = event
        .get("fortimanager.log.crlevel")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("risk.static_level", v)?;
    }

    let _cond = { event.get_str("_temp.crscore") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("_temp.crscore") {
                if let Some(val) = event.get("_temp.crscore") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "_temp.crscore".into(),
                            message,
                        }
                    })?;
                    event.set("fortimanager.log.crscore", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set("_ingest.on_failure_processor_tag", "convert_crscore")?;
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

    if let Some(v) = event
        .get("fortimanager.log.crscore")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("risk.static_score_norm", v)?;
    }

    if event.has_value("_temp.apprisk") {
        event.rename("_temp.apprisk", "fortimanager.log.apprisk")?;
    }

    if event.has_value("_temp.appcat") {
        event.rename("_temp.appcat", "fortimanager.log.appcat")?;
    }

    if let Some(v) = event
        .get("fortimanager.log.appcat")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("rule.category", v)?;
    }

    if let Some(v) = event
        .get("fortimanager.log.protocol")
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

    let _cond = { event.get_str("_temp.address") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("_temp.address") {
                if let Some(val) = event.get("_temp.address") {
                    let converted =
                        convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                            path: "_temp.address".into(),
                            message,
                        })?;
                    event.set("fortimanager.log.address", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set("_ingest.on_failure_processor_tag", "convert_address_to_ip")?;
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

    let _cond = { event.has_value("_temp.address") };
    if _cond {
        event.append_unique(
            "related.ip",
            json!(
                event
                    .get("fortimanager.log.address")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    let _cond = { event.has_value("user.id") };
    if _cond {
        event.append_unique(
            "related.user",
            json!(
                event
                    .get("user.id")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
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

    let _cond = { event.has_value("user.domain") };
    if _cond {
        event.append_unique(
            "related.user",
            json!(
                event
                    .get("user.domain")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    if let Some(v) = event
        .get("fortimanager.log.serial")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("observer.serial_number", v)?;
    }

    let _cond =
        { event.has_value("_temp.end_time") && event.get_str("_temp.end_time") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if let Some(date_str) = event.get_as_string("_temp.end_time") {
                match parse_date_out(&date_str, &["ISO8601", "epoch_millis"], None, None) {
                    Some(parsed) => event.set("fortimanager.log.end_time", parsed)?,
                    None => {
                        return Err(TransformError::ParseError {
                            path: "_temp.end_time".into(),
                            message: format!("unable to parse date [{date_str}]"),
                        });
                    }
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "date")?;
            event.set("_ingest.on_failure_processor_tag", "date_end_time")?;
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

    if let Some(v) = event
        .get("fortimanager.log.end_time")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("event.end", v)?;
    }

    let _cond =
        { event.has_value("_temp.start_time") && event.get_str("_temp.start_time") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if let Some(date_str) = event.get_as_string("_temp.start_time") {
                match parse_date_out(&date_str, &["ISO8601"], None, None) {
                    Some(parsed) => event.set("fortimanager.log.start_time", parsed)?,
                    None => {
                        return Err(TransformError::ParseError {
                            path: "_temp.start_time".into(),
                            message: format!("unable to parse date [{date_str}]"),
                        });
                    }
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "date")?;
            event.set("_ingest.on_failure_processor_tag", "date_start_time")?;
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

    if let Some(v) = event
        .get("fortimanager.log.start_time")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("event.start", v)?;
    }

    let _cond = { event.has_value("_temp.itime") && event.get_str("_temp.itime") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if let Some(date_str) = event.get_as_string("_temp.itime") {
                match parse_date_out(&date_str, &["ISO8601", "epoch_millis"], None, None) {
                    Some(parsed) => event.set("fortimanager.log.itime", parsed)?,
                    None => {
                        return Err(TransformError::ParseError {
                            path: "_temp.itime".into(),
                            message: format!("unable to parse date [{date_str}]"),
                        });
                    }
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "date")?;
            event.set("_ingest.on_failure_processor_tag", "date_itime")?;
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

    let _cond = { event.get_str("_temp.use_mb") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("_temp.use_mb") {
                if let Some(val) = event.get("_temp.use_mb") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "_temp.use_mb".into(),
                            message,
                        }
                    })?;
                    event.set("fortimanager.log.use_mb", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set("_ingest.on_failure_processor_tag", "convert_use_mb_long")?;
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

    let _cond =
        { event.has_value("_temp.expiration") && event.get_str("_temp.expiration") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if let Some(date_str) = event.get_as_string("_temp.expiration") {
                match parse_date_out(&date_str, &["ISO8601", "epoch_millis"], None, None) {
                    Some(parsed) => event.set("fortimanager.log.expiration", parsed)?,
                    None => {
                        return Err(TransformError::ParseError {
                            path: "_temp.expiration".into(),
                            message: format!("unable to parse date [{date_str}]"),
                        });
                    }
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "date")?;
            event.set("_ingest.on_failure_processor_tag", "date_expiration")?;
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

    if event.has_value("_temp.lickey_type") {
        event.rename("_temp.lickey_type", "fortimanager.log.lickey_type")?;
    }

    if event.has_value("_temp.lnk_path") {
        event.rename("_temp.lnk_path", "fortimanager.log.lnk_path")?;
    }

    if event.has_value("_temp.local_file") {
        event.rename("_temp.local_file", "fortimanager.log.local_file")?;
    }

    let _cond = { event.get_str("_temp.license_type") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("_temp.license_type") {
                if let Some(val) = event.get("_temp.license_type") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "_temp.license_type".into(),
                            message,
                        }
                    })?;
                    event.set("fortimanager.log.license_type", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_license_type_to_long",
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

    let _cond = { event.get_str("_temp.quota") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("_temp.quota") {
                if let Some(val) = event.get("_temp.quota") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "_temp.quota".into(),
                            message,
                        }
                    })?;
                    event.set("fortimanager.log.quota", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set("_ingest.on_failure_processor_tag", "convert_quota_to_long")?;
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

    let _cond = { event.get_str("_temp.percent") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("_temp.percent") {
                if let Some(val) = event.get("_temp.percent") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "_temp.percent".into(),
                            message,
                        }
                    })?;
                    event.set("fortimanager.log.percent", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_percent_to_long",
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

    let _cond = { event.get_str("_temp.capacity") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("_temp.capacity") {
                if let Some(val) = event.get("_temp.capacity") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "_temp.capacity".into(),
                            message,
                        }
                    })?;
                    event.set("fortimanager.log.capacity", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_capacity_to_long",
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

    let _cond = { event.get_str("_temp.cpuusage") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("_temp.cpuusage") {
                if let Some(val) = event.get("_temp.cpuusage") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "_temp.cpuusage".into(),
                            message,
                        }
                    })?;
                    event.set("fortimanager.log.cpu_usage", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_cpuusage_to_long",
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

    let _cond = { event.get_str("_temp.lograte") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("_temp.lograte") {
                if let Some(val) = event.get("_temp.lograte") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "_temp.lograte".into(),
                            message,
                        }
                    })?;
                    event.set("fortimanager.log.rate_value", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_logarte_to_long",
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

    let _cond = { event.get_str("_temp.log_size") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("_temp.log_size") {
                if let Some(val) = event.get("_temp.log_size") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "_temp.log_size".into(),
                            message,
                        }
                    })?;
                    event.set("fortimanager.log.size", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set("_ingest.on_failure_processor_tag", "convert_size_to_long")?;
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

    let _cond = { event.get_str("_temp.max_mb") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("_temp.max_mb") {
                if let Some(val) = event.get("_temp.max_mb") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "_temp.max_mb".into(),
                            message,
                        }
                    })?;
                    event.set("fortimanager.log.max_mb", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set("_ingest.on_failure_processor_tag", "convert_max_mb_to_long")?;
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

    let _cond = { event.get_str("_temp.msgrate") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("_temp.msgrate") {
                if let Some(val) = event.get("_temp.msgrate") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "_temp.msgrate".into(),
                            message,
                        }
                    })?;
                    event.set("fortimanager.log.msg_rate", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_msgrate_to_long",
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

    let _cond = { event.get_str("_temp.rolling_cur_number") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("_temp.rolling_cur_number") {
                if let Some(val) = event.get("_temp.rolling_cur_number") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "_temp.rolling_cur_number".into(),
                            message,
                        }
                    })?;
                    event.set("fortimanager.log.rolling.cur_number", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_rolling_cur_number_to_long",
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

    let _cond = { event.get_str("_temp.rolling_max_allowed") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("_temp.rolling_max_allowed") {
                if let Some(val) = event.get("_temp.rolling_max_allowed") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "_temp.rolling_max_allowed".into(),
                            message,
                        }
                    })?;
                    event.set("fortimanager.log.rolling.max_allowed", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_rolling_max_allowed_to_long",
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

    let _cond = { event.get_str("_temp.to_build") != Some("") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("_temp.to_build") {
                if let Some(val) = event.get("_temp.to_build") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "_temp.to_build".into(),
                            message,
                        }
                    })?;
                    event.set("fortimanager.log.to_build", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_to_build_to_long",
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

    let _cond = { event.has_value("fortimanager.log.subtype") };
    if _cond {
        // The pipeline's script, run by the runtime's equivalent
        painless_exec_plan(
            event,
            compiled_painless!(
                "b6af19dca6ba424294b3d081791ea572b8ea4a28c980b98f5cf9a699a6c55086",
                r#"{"params":null,"known":[{"PlainAssignments":{"statements":[{"If":{"test":[[{"ListContains":{"members":["system","fgfm","devcfg","glbcfg","scrmgr","webport","scfw","scply","scvpn","epmgr","rev","dm","rtmon","lrmgr","HA","fmwmgr","fgd","fctmgr","fmlmgr","iolog","objcfg","devmgr","dvm","fmgws","logd","fips","devops","docker"],"argument":{"Field":"fortimanager.log.subtype"}}}]],"then":[{"Literal":{"Set":{"path":"fortimanager.log.product","value":{"Literal":"fortimanager"}}}}],"alt":[]}},{"If":{"test":[[{"ListContains":{"members":["faz","fazsys","logdev","logging","logfile","report","eventmgmt","logdb","hcache","diskquota","fortiview","ediscovery","fazha","aid"],"argument":{"Field":"fortimanager.log.subtype"}}}]],"then":[{"Literal":{"Set":{"path":"fortimanager.log.product","value":{"Literal":"fortianalyzer"}}}}],"alt":[]}}],"whole":true}}]}"#
            ),
        )?;
    }

    event.remove("temp");
    event.remove("_temp");
    event.remove("syslog5424_sd");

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
        event.remove("fortimanager.log.action");
        event.remove("fortimanager.log.adom.name");
        event.remove("fortimanager.log.crlevel");
        event.remove("fortimanager.log.crscore");
        event.remove("fortimanager.log.date");
        event.remove("fortimanager.log.dev.name");
        event.remove("fortimanager.log.device.id");
        event.remove("fortimanager.log.device.name");
        event.remove("fortimanager.log.direction");
        event.remove("fortimanager.log.dstcountry");
        event.remove("fortimanager.log.dstip");
        event.remove("fortimanager.log.dstname");
        event.remove("fortimanager.log.end_time");
        event.remove("fortimanager.log.err_code");
        event.remove("fortimanager.log.event.id");
        event.remove("fortimanager.log.file");
        event.remove("fortimanager.log.level");
        event.remove("fortimanager.log.msg");
        event.remove("fortimanager.log.osname");
        event.remove("fortimanager.log.pid");
        event.remove("fortimanager.log.protocol");
        event.remove("fortimanager.log.rcvdbyte");
        event.remove("fortimanager.log.remote.ip");
        event.remove("fortimanager.log.remote.port");
        event.remove("fortimanager.log.sentbyte");
        event.remove("fortimanager.log.serial");
        event.remove("fortimanager.log.srcip");
        event.remove("fortimanager.log.srcname");
        event.remove("fortimanager.log.srcport");
        event.remove("fortimanager.log.start_time");
        event.remove("fortimanager.log.unauthuser");
        event.remove("fortimanager.log.user.id");
        event.remove("fortimanager.log.user.name");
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

    *ran_to_end = true;
    Ok(TransformResult::Continue)
}
