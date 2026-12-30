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
            {
                let mut ran_to_end = false;
                let outcome = steps_7(event, &mut ran_to_end)?;
                if !ran_to_end {
                    return Ok(outcome);
                }
            }
            {
                let mut ran_to_end = false;
                let outcome = steps_8(event, &mut ran_to_end)?;
                if !ran_to_end {
                    return Ok(outcome);
                }
            }
            {
                let mut ran_to_end = false;
                let outcome = steps_9(event, &mut ran_to_end)?;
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
                        "Processor '{}'\n{}failed with message '{}'",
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
                                "with tag '{}'\n",
                                event
                                    .get("_ingest.on_failure_processor_tag")
                                    .map_or_else(String::new, template_to_string)
                            )
                        } else {
                            String::new()
                        },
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
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            if event.has_value("_ingest._value.answers") {
                foreach_array(event, "_ingest._value.answers", |event| {
                    // on_failure: 2 handler(s)
                    if let Err(err) = (|| -> Result<()> {
                        if event.has_value("_ingest._value.ttl") {
                            if let Some(val) = event.get("_ingest._value.ttl") {
                                let converted = convert_value(val, "long").map_err(|message| {
                                    TransformError::ParseError {
                                        path: "_ingest._value.ttl".into(),
                                        message,
                                    }
                                })?;
                                event.set("_ingest._value.ttl", converted)?;
                            }
                        }
                        Ok(())
                    })() {
                        event.set("_ingest.on_failure_message", err.to_string())?;
                        event.set("_ingest.on_failure_processor_type", "convert")?;
                        event.set(
                            "_ingest.on_failure_processor_tag",
                            "convert_osint_answers_ttl_to_long",
                        )?;
                        event.remove("_ingest._value.ttl");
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
            Ok(())
        })?;
    }
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            if event.has_value("_ingest._value.answers") {
                foreach_array(event, "_ingest._value.answers", |event| {
                    if event.has_value("_ingest._value.flag_ids") {
                        if let Some(val) = event.get("_ingest._value.flag_ids") {
                            let converted = convert_value(val, "string").map_err(|message| {
                                TransformError::ParseError {
                                    path: "_ingest._value.flag_ids".into(),
                                    message,
                                }
                            })?;
                            event.set("_ingest._value.flag_ids", converted)?;
                        }
                    }
                    Ok(())
                })?;
            }
            Ok(())
        })?;
    }
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            if event.has_value("_ingest._value.answers") {
                foreach_array(event, "_ingest._value.answers", |event| {
                    if event.has_value("_ingest._value.packet_uid") {
                        if let Some(val) = event.get("_ingest._value.packet_uid") {
                            let converted = convert_value(val, "string").map_err(|message| {
                                TransformError::ParseError {
                                    path: "_ingest._value.packet_uid".into(),
                                    message,
                                }
                            })?;
                            event.set("_ingest._value.packet_uid", converted)?;
                        }
                    }
                    Ok(())
                })?;
            }
            Ok(())
        })?;
    }
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            // on_failure: 2 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if event.has_value("_ingest._value.autonomous_system.number") {
                    if let Some(val) = event.get("_ingest._value.autonomous_system.number") {
                        let converted = convert_value(val, "long").map_err(|message| {
                            TransformError::ParseError {
                                path: "_ingest._value.autonomous_system.number".into(),
                                message,
                            }
                        })?;
                        event.set("_ingest._value.autonomous_system.number", converted)?;
                    }
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "convert")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "convert_osint_autonomous_system_number_to_long",
                )?;
                event.remove("_ingest._value.autonomous_system.number");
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
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            if event.has_value("_ingest._value.confidence_id") {
                if let Some(val) = event.get("_ingest._value.confidence_id") {
                    let converted = convert_value(val, "string").map_err(|message| {
                        TransformError::ParseError {
                            path: "_ingest._value.confidence_id".into(),
                            message,
                        }
                    })?;
                    event.set("_ingest._value.confidence_id", converted)?;
                }
            }
            Ok(())
        })?;
    }
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            // on_failure: 1 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if let Some(date_str) = event.get_as_string("_ingest._value.created_time_dt") {
                    let parsed = parse_date_or_error(
                        "_ingest._value.created_time_dt",
                        &date_str,
                        &[
                            "ISO8601",
                            "UNIX_MS",
                            "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                        ],
                        None,
                        None,
                    )?;
                    event.set("_ingest._value.created_time_dt", parsed)?;
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "date")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "date_osint_created_time_dt",
                )?;
                event.remove("_ingest._value.created_time_dt");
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
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            // on_failure: 1 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if let Some(date_str) = event.get_as_string("_ingest._value.created_time") {
                    let parsed = parse_date_or_error(
                        "_ingest._value.created_time",
                        &date_str,
                        &["UNIX_MS"],
                        None,
                        None,
                    )?;
                    event.set("_ingest._value.created_time", parsed)?;
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "date")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "date_osint_created_time",
                )?;
                event.remove("_ingest._value.created_time");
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
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            // on_failure: 2 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if event.has_value("_ingest._value.creator.has_mfa") {
                    if let Some(val) = event.get("_ingest._value.creator.has_mfa") {
                        let converted = convert_value(val, "boolean").map_err(|message| {
                            TransformError::ParseError {
                                path: "_ingest._value.creator.has_mfa".into(),
                                message,
                            }
                        })?;
                        event.set("_ingest._value.creator.has_mfa", converted)?;
                    }
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "convert")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "convert_osint_creator_has_mfa_to_boolean",
                )?;
                event.remove("_ingest._value.creator.has_mfa");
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
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            if event.has_value("_ingest._value.creator.risk_level_id") {
                if let Some(val) = event.get("_ingest._value.creator.risk_level_id") {
                    let converted = convert_value(val, "string").map_err(|message| {
                        TransformError::ParseError {
                            path: "_ingest._value.creator.risk_level_id".into(),
                            message,
                        }
                    })?;
                    event.set("_ingest._value.creator.risk_level_id", converted)?;
                }
            }
            Ok(())
        })?;
    }
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            // on_failure: 2 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if event.has_value("_ingest._value.creator.risk_score") {
                    if let Some(val) = event.get("_ingest._value.creator.risk_score") {
                        let converted = convert_value(val, "long").map_err(|message| {
                            TransformError::ParseError {
                                path: "_ingest._value.creator.risk_score".into(),
                                message,
                            }
                        })?;
                        event.set("_ingest._value.creator.risk_score", converted)?;
                    }
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "convert")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "convert_osint_creator_risk_score_to_long",
                )?;
                event.remove("_ingest._value.creator.risk_score");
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
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            if event.has_value("_ingest._value.creator.type_id") {
                if let Some(val) = event.get("_ingest._value.creator.type_id") {
                    let converted = convert_value(val, "string").map_err(|message| {
                        TransformError::ParseError {
                            path: "_ingest._value.creator.type_id".into(),
                            message,
                        }
                    })?;
                    event.set("_ingest._value.creator.type_id", converted)?;
                }
            }
            Ok(())
        })?;
    }
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            if event.has_value("_ingest._value.detection_pattern_type_id") {
                if let Some(val) = event.get("_ingest._value.detection_pattern_type_id") {
                    let converted = convert_value(val, "string").map_err(|message| {
                        TransformError::ParseError {
                            path: "_ingest._value.detection_pattern_type_id".into(),
                            message,
                        }
                    })?;
                    event.set("_ingest._value.detection_pattern_type_id", converted)?;
                }
            }
            Ok(())
        })?;
    }
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            // on_failure: 2 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if event.has_value("_ingest._value.email.is_read") {
                    if let Some(val) = event.get("_ingest._value.email.is_read") {
                        let converted = convert_value(val, "boolean").map_err(|message| {
                            TransformError::ParseError {
                                path: "_ingest._value.email.is_read".into(),
                                message,
                            }
                        })?;
                        event.set("_ingest._value.email.is_read", converted)?;
                    }
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "convert")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "convert_osint_email_is_read_to_boolean",
                )?;
                event.remove("_ingest._value.email.is_read");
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
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            // on_failure: 2 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if event.has_value("_ingest._value.email.size") {
                    if let Some(val) = event.get("_ingest._value.email.size") {
                        let converted = convert_value(val, "long").map_err(|message| {
                            TransformError::ParseError {
                                path: "_ingest._value.email.size".into(),
                                message,
                            }
                        })?;
                        event.set("_ingest._value.email.size", converted)?;
                    }
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "convert")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "convert_osint_email_size_to_long",
                )?;
                event.remove("_ingest._value.email.size");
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
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            if event.has_value("_ingest._value.x_originating_ip") {
                foreach_array(event, "_ingest._value.x_originating_ip", |event| {
                    // on_failure: 2 handler(s)
                    if let Err(err) = (|| -> Result<()> {
                        if event.has_value("_ingest._value") {
                            if let Some(val) = event.get("_ingest._value") {
                                let converted = convert_value(val, "ip").map_err(|message| {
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
                            "convert_osint_x_originating_ip_to_ip",
                        )?;
                        event.remove("_ingest._value");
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
            Ok(())
        })?;
    }
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            // on_failure: 1 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if let Some(date_str) = event.get_as_string("_ingest._value.expiration_time_dt") {
                    let parsed = parse_date_or_error(
                        "_ingest._value.expiration_time_dt",
                        &date_str,
                        &[
                            "ISO8601",
                            "UNIX_MS",
                            "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                        ],
                        None,
                        None,
                    )?;
                    event.set("_ingest._value.expiration_time_dt", parsed)?;
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "date")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "date_osint_expiration_time_dt",
                )?;
                event.remove("_ingest._value.expiration_time_dt");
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
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            // on_failure: 1 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if let Some(date_str) = event.get_as_string("_ingest._value.expiration_time") {
                    let parsed = parse_date_or_error(
                        "_ingest._value.expiration_time",
                        &date_str,
                        &["UNIX_MS"],
                        None,
                        None,
                    )?;
                    event.set("_ingest._value.expiration_time", parsed)?;
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "date")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "date_osint_expiration_time",
                )?;
                event.remove("_ingest._value.expiration_time");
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
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            // on_failure: 1 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if let Some(date_str) = event.get_as_string("_ingest._value.file.accessed_time_dt")
                {
                    let parsed = parse_date_or_error(
                        "_ingest._value.file.accessed_time_dt",
                        &date_str,
                        &[
                            "ISO8601",
                            "UNIX_MS",
                            "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                        ],
                        None,
                        None,
                    )?;
                    event.set("_ingest._value.file.accessed_time_dt", parsed)?;
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "date")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "date_osint_file_accessed_time_dt",
                )?;
                event.remove("_ingest._value.file.accessed_time_dt");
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
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            // on_failure: 1 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if let Some(date_str) = event.get_as_string("_ingest._value.file.accessed_time") {
                    let parsed = parse_date_or_error(
                        "_ingest._value.file.accessed_time",
                        &date_str,
                        &["UNIX_MS"],
                        None,
                        None,
                    )?;
                    event.set("_ingest._value.file.accessed_time", parsed)?;
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "date")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "date_osint_file_accessed_time",
                )?;
                event.remove("_ingest._value.file.accessed_time");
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
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            // on_failure: 2 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if event.has_value("_ingest._value.file.attributes") {
                    if let Some(val) = event.get("_ingest._value.file.attributes") {
                        let converted = convert_value(val, "long").map_err(|message| {
                            TransformError::ParseError {
                                path: "_ingest._value.file.attributes".into(),
                                message,
                            }
                        })?;
                        event.set("_ingest._value.file.attributes", converted)?;
                    }
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "convert")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "convert_osint_file_attributes_to_long",
                )?;
                event.remove("_ingest._value.file.attributes");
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
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            if event.has_value("_ingest._value.file.confidentiality_id") {
                if let Some(val) = event.get("_ingest._value.file.confidentiality_id") {
                    let converted = convert_value(val, "string").map_err(|message| {
                        TransformError::ParseError {
                            path: "_ingest._value.file.confidentiality_id".into(),
                            message,
                        }
                    })?;
                    event.set("_ingest._value.file.confidentiality_id", converted)?;
                }
            }
            Ok(())
        })?;
    }
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            // on_failure: 1 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if let Some(date_str) = event.get_as_string("_ingest._value.file.created_time_dt") {
                    let parsed = parse_date_or_error(
                        "_ingest._value.file.created_time_dt",
                        &date_str,
                        &[
                            "ISO8601",
                            "UNIX_MS",
                            "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                        ],
                        None,
                        None,
                    )?;
                    event.set("_ingest._value.file.created_time_dt", parsed)?;
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "date")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "date_osint_file_created_time_dt",
                )?;
                event.remove("_ingest._value.file.created_time_dt");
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
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            // on_failure: 1 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if let Some(date_str) = event.get_as_string("_ingest._value.file.created_time") {
                    let parsed = parse_date_or_error(
                        "_ingest._value.file.created_time",
                        &date_str,
                        &["UNIX_MS"],
                        None,
                        None,
                    )?;
                    event.set("_ingest._value.file.created_time", parsed)?;
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "date")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "date_osint_file_created_time",
                )?;
                event.remove("_ingest._value.file.created_time");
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
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            if event.has_value("_ingest._value.file.drive_type_id") {
                if let Some(val) = event.get("_ingest._value.file.drive_type_id") {
                    let converted = convert_value(val, "string").map_err(|message| {
                        TransformError::ParseError {
                            path: "_ingest._value.file.drive_type_id".into(),
                            message,
                        }
                    })?;
                    event.set("_ingest._value.file.drive_type_id", converted)?;
                }
            }
            Ok(())
        })?;
    }
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            // on_failure: 2 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if event.has_value("_ingest._value.file.is_deleted") {
                    if let Some(val) = event.get("_ingest._value.file.is_deleted") {
                        let converted = convert_value(val, "boolean").map_err(|message| {
                            TransformError::ParseError {
                                path: "_ingest._value.file.is_deleted".into(),
                                message,
                            }
                        })?;
                        event.set("_ingest._value.file.is_deleted", converted)?;
                    }
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "convert")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "convert_osint_file_is_deleted_to_boolean",
                )?;
                event.remove("_ingest._value.file.is_deleted");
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
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            // on_failure: 2 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if event.has_value("_ingest._value.file.is_encrypted") {
                    if let Some(val) = event.get("_ingest._value.file.is_encrypted") {
                        let converted = convert_value(val, "boolean").map_err(|message| {
                            TransformError::ParseError {
                                path: "_ingest._value.file.is_encrypted".into(),
                                message,
                            }
                        })?;
                        event.set("_ingest._value.file.is_encrypted", converted)?;
                    }
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "convert")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "convert_osint_file_is_encrypted_to_boolean",
                )?;
                event.remove("_ingest._value.file.is_encrypted");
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
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            // on_failure: 2 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if event.has_value("_ingest._value.file.is_system") {
                    if let Some(val) = event.get("_ingest._value.file.is_system") {
                        let converted = convert_value(val, "boolean").map_err(|message| {
                            TransformError::ParseError {
                                path: "_ingest._value.file.is_system".into(),
                                message,
                            }
                        })?;
                        event.set("_ingest._value.file.is_system", converted)?;
                    }
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "convert")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "convert_osint_file_is_system_to_boolean",
                )?;
                event.remove("_ingest._value.file.is_system");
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
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            // on_failure: 1 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if let Some(date_str) = event.get_as_string("_ingest._value.file.modified_time_dt")
                {
                    let parsed = parse_date_or_error(
                        "_ingest._value.file.modified_time_dt",
                        &date_str,
                        &[
                            "ISO8601",
                            "UNIX_MS",
                            "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                        ],
                        None,
                        None,
                    )?;
                    event.set("_ingest._value.file.modified_time_dt", parsed)?;
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "date")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "date_osint_file_modified_time_dt",
                )?;
                event.remove("_ingest._value.file.modified_time_dt");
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
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            // on_failure: 1 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if let Some(date_str) = event.get_as_string("_ingest._value.file.modified_time") {
                    let parsed = parse_date_or_error(
                        "_ingest._value.file.modified_time",
                        &date_str,
                        &["UNIX_MS"],
                        None,
                        None,
                    )?;
                    event.set("_ingest._value.file.modified_time", parsed)?;
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "date")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "date_osint_file_modified_time",
                )?;
                event.remove("_ingest._value.file.modified_time");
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
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            if event.has_value("_ingest._value.file.type_id") {
                if let Some(val) = event.get("_ingest._value.file.type_id") {
                    let converted = convert_value(val, "string").map_err(|message| {
                        TransformError::ParseError {
                            path: "_ingest._value.file.type_id".into(),
                            message,
                        }
                    })?;
                    event.set("_ingest._value.file.type_id", converted)?;
                }
            }
            Ok(())
        })?;
    }
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            // on_failure: 2 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if event.has_value("_ingest._value.file.size") {
                    if let Some(val) = event.get("_ingest._value.file.size") {
                        let converted = convert_value(val, "long").map_err(|message| {
                            TransformError::ParseError {
                                path: "_ingest._value.file.size".into(),
                                message,
                            }
                        })?;
                        event.set("_ingest._value.file.size", converted)?;
                    }
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "convert")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "convert_osint_file_size_to_long",
                )?;
                event.remove("_ingest._value.file.size");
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
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            if event.has_value("_ingest._value.kill_chain") {
                foreach_array(event, "_ingest._value.kill_chain", |event| {
                    if event.has_value("_ingest._value.phase_id") {
                        if let Some(val) = event.get("_ingest._value.phase_id") {
                            let converted = convert_value(val, "string").map_err(|message| {
                                TransformError::ParseError {
                                    path: "_ingest._value.phase_id".into(),
                                    message,
                                }
                            })?;
                            event.set("_ingest._value.phase_id", converted)?;
                        }
                    }
                    Ok(())
                })?;
            }
            Ok(())
        })?;
    }
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            // on_failure: 2 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if event.has_value("_ingest._value.location.is_on_premises") {
                    if let Some(val) = event.get("_ingest._value.location.is_on_premises") {
                        let converted = convert_value(val, "boolean").map_err(|message| {
                            TransformError::ParseError {
                                path: "_ingest._value.location.is_on_premises".into(),
                                message,
                            }
                        })?;
                        event.set("_ingest._value.location.is_on_premises", converted)?;
                    }
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "convert")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "convert_osint_location_is_on_premises_to_boolean",
                )?;
                event.remove("_ingest._value.location.is_on_premises");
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
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            // on_failure: 2 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if event.has_value("_ingest._value.location.lat") {
                    if let Some(val) = event.get("_ingest._value.location.lat") {
                        let converted = convert_value(val, "double").map_err(|message| {
                            TransformError::ParseError {
                                path: "_ingest._value.location.lat".into(),
                                message,
                            }
                        })?;
                        event.set("_ingest._value.location.lat", converted)?;
                    }
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "convert")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "convert_osint_location_lat_to_double",
                )?;
                event.remove("_ingest._value.location.lat");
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
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            // on_failure: 2 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if event.has_value("_ingest._value.location.long") {
                    if let Some(val) = event.get("_ingest._value.location.long") {
                        let converted = convert_value(val, "double").map_err(|message| {
                            TransformError::ParseError {
                                path: "_ingest._value.location.long".into(),
                                message,
                            }
                        })?;
                        event.set("_ingest._value.location.long", converted)?;
                    }
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "convert")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "convert_osint_location_long_to_double",
                )?;
                event.remove("_ingest._value.location.long");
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
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            if event.has_value("_ingest._value.malware") {
                foreach_array(event, "_ingest._value.malware", |event| {
                    if event.has_value("_ingest._value.classification_ids") {
                        if let Some(val) = event.get("_ingest._value.classification_ids") {
                            let converted = convert_value(val, "string").map_err(|message| {
                                TransformError::ParseError {
                                    path: "_ingest._value.classification_ids".into(),
                                    message,
                                }
                            })?;
                            event.set("_ingest._value.classification_ids", converted)?;
                        }
                    }
                    Ok(())
                })?;
            }
            Ok(())
        })?;
    }
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            if event.has_value("_ingest._value.malware") {
                foreach_array(event, "_ingest._value.malware", |event| {
                    // on_failure: 2 handler(s)
                    if let Err(err) = (|| -> Result<()> {
                        if event.has_value("_ingest._value.num_infected") {
                            if let Some(val) = event.get("_ingest._value.num_infected") {
                                let converted = convert_value(val, "long").map_err(|message| {
                                    TransformError::ParseError {
                                        path: "_ingest._value.num_infected".into(),
                                        message,
                                    }
                                })?;
                                event.set("_ingest._value.num_infected", converted)?;
                            }
                        }
                        Ok(())
                    })() {
                        event.set("_ingest.on_failure_message", err.to_string())?;
                        event.set("_ingest.on_failure_processor_type", "convert")?;
                        event.set(
                            "_ingest.on_failure_processor_tag",
                            "convert_osint_malware_num_infected_to_long",
                        )?;
                        event.remove("_ingest._value.num_infected");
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
            Ok(())
        })?;
    }
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            if event.has_value("_ingest._value.malware") {
                foreach_array(event, "_ingest._value.malware", |event| {
                    if event.has_value("_ingest._value.severity_id") {
                        if let Some(val) = event.get("_ingest._value.severity_id") {
                            let converted = convert_value(val, "string").map_err(|message| {
                                TransformError::ParseError {
                                    path: "_ingest._value.severity_id".into(),
                                    message,
                                }
                            })?;
                            event.set("_ingest._value.severity_id", converted)?;
                        }
                    }
                    Ok(())
                })?;
            }
            Ok(())
        })?;
    }
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            // on_failure: 1 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if let Some(date_str) = event.get_as_string("_ingest._value.modified_time_dt") {
                    let parsed = parse_date_or_error(
                        "_ingest._value.modified_time_dt",
                        &date_str,
                        &[
                            "ISO8601",
                            "UNIX_MS",
                            "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                        ],
                        None,
                        None,
                    )?;
                    event.set("_ingest._value.modified_time_dt", parsed)?;
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "date")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "date_osint_modified_time_dt",
                )?;
                event.remove("_ingest._value.modified_time_dt");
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
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            // on_failure: 1 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if let Some(date_str) = event.get_as_string("_ingest._value.modified_time") {
                    let parsed = parse_date_or_error(
                        "_ingest._value.modified_time",
                        &date_str,
                        &["UNIX_MS"],
                        None,
                        None,
                    )?;
                    event.set("_ingest._value.modified_time", parsed)?;
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "date")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "date_osint_modified_time",
                )?;
                event.remove("_ingest._value.modified_time");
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
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            if event.has_value("_ingest._value.related_analytics") {
                foreach_array(event, "_ingest._value.related_analytics", |event| {
                    if event.has_value("_ingest._value.type_id") {
                        if let Some(val) = event.get("_ingest._value.type_id") {
                            let converted = convert_value(val, "string").map_err(|message| {
                                TransformError::ParseError {
                                    path: "_ingest._value.type_id".into(),
                                    message,
                                }
                            })?;
                            event.set("_ingest._value.type_id", converted)?;
                        }
                    }
                    Ok(())
                })?;
            }
            Ok(())
        })?;
    }
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            // on_failure: 2 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if event.has_value("_ingest._value.reputation.base_score") {
                    if let Some(val) = event.get("_ingest._value.reputation.base_score") {
                        let converted = convert_value(val, "float").map_err(|message| {
                            TransformError::ParseError {
                                path: "_ingest._value.reputation.base_score".into(),
                                message,
                            }
                        })?;
                        event.set("_ingest._value.reputation.base_score", converted)?;
                    }
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "convert")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "convert_osint_reputation_base_score_to_float",
                )?;
                event.remove("_ingest._value.reputation.base_score");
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
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            if event.has_value("_ingest._value.reputation.score_id") {
                if let Some(val) = event.get("_ingest._value.reputation.score_id") {
                    let converted = convert_value(val, "string").map_err(|message| {
                        TransformError::ParseError {
                            path: "_ingest._value.reputation.score_id".into(),
                            message,
                        }
                    })?;
                    event.set("_ingest._value.reputation.score_id", converted)?;
                }
            }
            Ok(())
        })?;
    }
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            // on_failure: 2 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if event.has_value("_ingest._value.risk_score") {
                    if let Some(val) = event.get("_ingest._value.risk_score") {
                        let converted = convert_value(val, "long").map_err(|message| {
                            TransformError::ParseError {
                                path: "_ingest._value.risk_score".into(),
                                message,
                            }
                        })?;
                        event.set("_ingest._value.risk_score", converted)?;
                    }
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "convert")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "convert_osint_risk_score_to_long",
                )?;
                event.remove("_ingest._value.risk_score");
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
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            if event.has_value("_ingest._value.script.type_id") {
                if let Some(val) = event.get("_ingest._value.script.type_id") {
                    let converted = convert_value(val, "string").map_err(|message| {
                        TransformError::ParseError {
                            path: "_ingest._value.script.type_id".into(),
                            message,
                        }
                    })?;
                    event.set("_ingest._value.script.type_id", converted)?;
                }
            }
            Ok(())
        })?;
    }
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            if event.has_value("_ingest._value.severity_id") {
                if let Some(val) = event.get("_ingest._value.severity_id") {
                    let converted = convert_value(val, "string").map_err(|message| {
                        TransformError::ParseError {
                            path: "_ingest._value.severity_id".into(),
                            message,
                        }
                    })?;
                    event.set("_ingest._value.severity_id", converted)?;
                }
            }
            Ok(())
        })?;
    }
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            if event.has_value("_ingest._value.signatures") {
                foreach_array(event, "_ingest._value.signatures", |event| {
                    if event.has_value("_ingest._value.algorithm_id") {
                        if let Some(val) = event.get("_ingest._value.algorithm_id") {
                            let converted = convert_value(val, "string").map_err(|message| {
                                TransformError::ParseError {
                                    path: "_ingest._value.algorithm_id".into(),
                                    message,
                                }
                            })?;
                            event.set("_ingest._value.algorithm_id", converted)?;
                        }
                    }
                    Ok(())
                })?;
            }
            Ok(())
        })?;
    }
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            if event.has_value("_ingest._value.signatures") {
                foreach_array(event, "_ingest._value.signatures", |event| {
                    // on_failure: 1 handler(s)
                    if let Err(err) = (|| -> Result<()> {
                        if let Some(date_str) =
                            event.get_as_string("_ingest._value.created_time_dt")
                        {
                            let parsed = parse_date_or_error(
                                "_ingest._value.created_time_dt",
                                &date_str,
                                &[
                                    "ISO8601",
                                    "UNIX_MS",
                                    "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                                ],
                                None,
                                None,
                            )?;
                            event.set("_ingest._value.created_time_dt", parsed)?;
                        }
                        Ok(())
                    })() {
                        event.set("_ingest.on_failure_message", err.to_string())?;
                        event.set("_ingest.on_failure_processor_type", "date")?;
                        event.set(
                            "_ingest.on_failure_processor_tag",
                            "date_osint_signatures_created_time_dt",
                        )?;
                        event.remove("_ingest._value.created_time_dt");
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
            Ok(())
        })?;
    }
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            if event.has_value("_ingest._value.signatures") {
                foreach_array(event, "_ingest._value.signatures", |event| {
                    // on_failure: 1 handler(s)
                    if let Err(err) = (|| -> Result<()> {
                        if let Some(date_str) = event.get_as_string("_ingest._value.created_time") {
                            let parsed = parse_date_or_error(
                                "_ingest._value.created_time",
                                &date_str,
                                &["UNIX_MS"],
                                None,
                                None,
                            )?;
                            event.set("_ingest._value.created_time", parsed)?;
                        }
                        Ok(())
                    })() {
                        event.set("_ingest.on_failure_message", err.to_string())?;
                        event.set("_ingest.on_failure_processor_type", "date")?;
                        event.set(
                            "_ingest.on_failure_processor_tag",
                            "date_osint_signatures_created_time",
                        )?;
                        event.remove("_ingest._value.created_time");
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
            Ok(())
        })?;
    }
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            if event.has_value("_ingest._value.signatures") {
                foreach_array(event, "_ingest._value.signatures", |event| {
                    if event.has_value("_ingest._value.state_id") {
                        if let Some(val) = event.get("_ingest._value.state_id") {
                            let converted = convert_value(val, "string").map_err(|message| {
                                TransformError::ParseError {
                                    path: "_ingest._value.state_id".into(),
                                    message,
                                }
                            })?;
                            event.set("_ingest._value.state_id", converted)?;
                        }
                    }
                    Ok(())
                })?;
            }
            Ok(())
        })?;
    }
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            if event.has_value("_ingest._value.threat_actor.type_id") {
                if let Some(val) = event.get("_ingest._value.threat_actor.type_id") {
                    let converted = convert_value(val, "string").map_err(|message| {
                        TransformError::ParseError {
                            path: "_ingest._value.threat_actor.type_id".into(),
                            message,
                        }
                    })?;
                    event.set("_ingest._value.threat_actor.type_id", converted)?;
                }
            }
            Ok(())
        })?;
    }
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            if event.has_value("_ingest._value.type_id") {
                if let Some(val) = event.get("_ingest._value.type_id") {
                    let converted = convert_value(val, "string").map_err(|message| {
                        TransformError::ParseError {
                            path: "_ingest._value.type_id".into(),
                            message,
                        }
                    })?;
                    event.set("_ingest._value.type_id", converted)?;
                }
            }
            Ok(())
        })?;
    }
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            // on_failure: 1 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if let Some(date_str) = event.get_as_string("_ingest._value.uploaded_time_dt") {
                    let parsed = parse_date_or_error(
                        "_ingest._value.uploaded_time_dt",
                        &date_str,
                        &[
                            "ISO8601",
                            "UNIX_MS",
                            "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                        ],
                        None,
                        None,
                    )?;
                    event.set("_ingest._value.uploaded_time_dt", parsed)?;
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "date")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "date_osint_uploaded_time_dt",
                )?;
                event.remove("_ingest._value.uploaded_time_dt");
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
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            // on_failure: 1 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if let Some(date_str) = event.get_as_string("_ingest._value.uploaded_time") {
                    let parsed = parse_date_or_error(
                        "_ingest._value.uploaded_time",
                        &date_str,
                        &["UNIX_MS"],
                        None,
                        None,
                    )?;
                    event.set("_ingest._value.uploaded_time", parsed)?;
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "date")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "date_osint_uploaded_time",
                )?;
                event.remove("_ingest._value.uploaded_time");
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
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            if event.has_value("_ingest._value.vulnerabilities") {
                foreach_array(event, "_ingest._value.vulnerabilities", |event| {
                    // on_failure: 1 handler(s)
                    if let Err(err) = (|| -> Result<()> {
                        if let Some(date_str) =
                            event.get_as_string("_ingest._value.exploit_last_seen_time_dt")
                        {
                            let parsed = parse_date_or_error(
                                "_ingest._value.exploit_last_seen_time_dt",
                                &date_str,
                                &[
                                    "ISO8601",
                                    "UNIX_MS",
                                    "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                                ],
                                None,
                                None,
                            )?;
                            event.set("_ingest._value.exploit_last_seen_time_dt", parsed)?;
                        }
                        Ok(())
                    })() {
                        event.set("_ingest.on_failure_message", err.to_string())?;
                        event.set("_ingest.on_failure_processor_type", "date")?;
                        event.set(
                            "_ingest.on_failure_processor_tag",
                            "date_osint_vulnerabilities_exploit_last_seen_time_dt",
                        )?;
                        event.remove("_ingest._value.exploit_last_seen_time_dt");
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
            Ok(())
        })?;
    }
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            if event.has_value("_ingest._value.vulnerabilities") {
                foreach_array(event, "_ingest._value.vulnerabilities", |event| {
                    // on_failure: 1 handler(s)
                    if let Err(err) = (|| -> Result<()> {
                        if let Some(date_str) =
                            event.get_as_string("_ingest._value.exploit_last_seen_time")
                        {
                            let parsed = parse_date_or_error(
                                "_ingest._value.exploit_last_seen_time",
                                &date_str,
                                &["UNIX_MS"],
                                None,
                                None,
                            )?;
                            event.set("_ingest._value.exploit_last_seen_time", parsed)?;
                        }
                        Ok(())
                    })() {
                        event.set("_ingest.on_failure_message", err.to_string())?;
                        event.set("_ingest.on_failure_processor_type", "date")?;
                        event.set(
                            "_ingest.on_failure_processor_tag",
                            "date_osint_vulnerabilities_exploit_last_seen_time",
                        )?;
                        event.remove("_ingest._value.exploit_last_seen_time");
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
            Ok(())
        })?;
    }
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            if event.has_value("_ingest._value.vulnerabilities") {
                foreach_array(event, "_ingest._value.vulnerabilities", |event| {
                    // on_failure: 1 handler(s)
                    if let Err(err) = (|| -> Result<()> {
                        if let Some(date_str) =
                            event.get_as_string("_ingest._value.first_seen_time_dt")
                        {
                            let parsed = parse_date_or_error(
                                "_ingest._value.first_seen_time_dt",
                                &date_str,
                                &[
                                    "ISO8601",
                                    "UNIX_MS",
                                    "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                                ],
                                None,
                                None,
                            )?;
                            event.set("_ingest._value.first_seen_time_dt", parsed)?;
                        }
                        Ok(())
                    })() {
                        event.set("_ingest.on_failure_message", err.to_string())?;
                        event.set("_ingest.on_failure_processor_type", "date")?;
                        event.set(
                            "_ingest.on_failure_processor_tag",
                            "date_osint_vulnerabilities_first_seen_time_dt",
                        )?;
                        event.remove("_ingest._value.first_seen_time_dt");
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
            Ok(())
        })?;
    }
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            if event.has_value("_ingest._value.vulnerabilities") {
                foreach_array(event, "_ingest._value.vulnerabilities", |event| {
                    // on_failure: 1 handler(s)
                    if let Err(err) = (|| -> Result<()> {
                        if let Some(date_str) =
                            event.get_as_string("_ingest._value.first_seen_time")
                        {
                            let parsed = parse_date_or_error(
                                "_ingest._value.first_seen_time",
                                &date_str,
                                &["UNIX_MS"],
                                None,
                                None,
                            )?;
                            event.set("_ingest._value.first_seen_time", parsed)?;
                        }
                        Ok(())
                    })() {
                        event.set("_ingest.on_failure_message", err.to_string())?;
                        event.set("_ingest.on_failure_processor_type", "date")?;
                        event.set(
                            "_ingest.on_failure_processor_tag",
                            "date_osint_vulnerabilities_first_seen_time",
                        )?;
                        event.remove("_ingest._value.first_seen_time");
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
            Ok(())
        })?;
    }
    *ran_to_end = true;
    Ok(TransformResult::Continue)
}

fn steps_2(event: &mut dfe_runtime::Event, ran_to_end: &mut bool) -> Result<TransformResult> {
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            if event.has_value("_ingest._value.vulnerabilities") {
                foreach_array(event, "_ingest._value.vulnerabilities", |event| {
                    if event.has_value("_ingest._value.fix_coverage_id") {
                        if let Some(val) = event.get("_ingest._value.fix_coverage_id") {
                            let converted = convert_value(val, "string").map_err(|message| {
                                TransformError::ParseError {
                                    path: "_ingest._value.fix_coverage_id".into(),
                                    message,
                                }
                            })?;
                            event.set("_ingest._value.fix_coverage_id", converted)?;
                        }
                    }
                    Ok(())
                })?;
            }
            Ok(())
        })?;
    }
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            if event.has_value("_ingest._value.vulnerabilities") {
                foreach_array(event, "_ingest._value.vulnerabilities", |event| {
                    // on_failure: 2 handler(s)
                    if let Err(err) = (|| -> Result<()> {
                        if event.has_value("_ingest._value.is_exploit_available") {
                            if let Some(val) = event.get("_ingest._value.is_exploit_available") {
                                let converted =
                                    convert_value(val, "boolean").map_err(|message| {
                                        TransformError::ParseError {
                                            path: "_ingest._value.is_exploit_available".into(),
                                            message,
                                        }
                                    })?;
                                event.set("_ingest._value.is_exploit_available", converted)?;
                            }
                        }
                        Ok(())
                    })() {
                        event.set("_ingest.on_failure_message", err.to_string())?;
                        event.set("_ingest.on_failure_processor_type", "convert")?;
                        event.set(
                            "_ingest.on_failure_processor_tag",
                            "convert_osint_vulnerabilities_is_exploit_available_to_boolean",
                        )?;
                        event.remove("_ingest._value.is_exploit_available");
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
            Ok(())
        })?;
    }
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            if event.has_value("_ingest._value.vulnerabilities") {
                foreach_array(event, "_ingest._value.vulnerabilities", |event| {
                    // on_failure: 2 handler(s)
                    if let Err(err) = (|| -> Result<()> {
                        if event.has_value("_ingest._value.is_fix_available") {
                            if let Some(val) = event.get("_ingest._value.is_fix_available") {
                                let converted =
                                    convert_value(val, "boolean").map_err(|message| {
                                        TransformError::ParseError {
                                            path: "_ingest._value.is_fix_available".into(),
                                            message,
                                        }
                                    })?;
                                event.set("_ingest._value.is_fix_available", converted)?;
                            }
                        }
                        Ok(())
                    })() {
                        event.set("_ingest.on_failure_message", err.to_string())?;
                        event.set("_ingest.on_failure_processor_type", "convert")?;
                        event.set(
                            "_ingest.on_failure_processor_tag",
                            "convert_osint_vulnerabilities_is_fix_available_to_boolean",
                        )?;
                        event.remove("_ingest._value.is_fix_available");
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
            Ok(())
        })?;
    }
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            if event.has_value("_ingest._value.vulnerabilities") {
                foreach_array(event, "_ingest._value.vulnerabilities", |event| {
                    // on_failure: 1 handler(s)
                    if let Err(err) = (|| -> Result<()> {
                        if let Some(date_str) =
                            event.get_as_string("_ingest._value.last_seen_time_dt")
                        {
                            let parsed = parse_date_or_error(
                                "_ingest._value.last_seen_time_dt",
                                &date_str,
                                &[
                                    "ISO8601",
                                    "UNIX_MS",
                                    "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                                ],
                                None,
                                None,
                            )?;
                            event.set("_ingest._value.last_seen_time_dt", parsed)?;
                        }
                        Ok(())
                    })() {
                        event.set("_ingest.on_failure_message", err.to_string())?;
                        event.set("_ingest.on_failure_processor_type", "date")?;
                        event.set(
                            "_ingest.on_failure_processor_tag",
                            "date_osint_vulnerabilities_last_seen_time_dt",
                        )?;
                        event.remove("_ingest._value.last_seen_time_dt");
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
            Ok(())
        })?;
    }
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            if event.has_value("_ingest._value.vulnerabilities") {
                foreach_array(event, "_ingest._value.vulnerabilities", |event| {
                    // on_failure: 1 handler(s)
                    if let Err(err) = (|| -> Result<()> {
                        if let Some(date_str) = event.get_as_string("_ingest._value.last_seen_time")
                        {
                            let parsed = parse_date_or_error(
                                "_ingest._value.last_seen_time",
                                &date_str,
                                &["UNIX_MS"],
                                None,
                                None,
                            )?;
                            event.set("_ingest._value.last_seen_time", parsed)?;
                        }
                        Ok(())
                    })() {
                        event.set("_ingest.on_failure_message", err.to_string())?;
                        event.set("_ingest.on_failure_processor_type", "date")?;
                        event.set(
                            "_ingest.on_failure_processor_tag",
                            "date_osint_vulnerabilities_last_seen_time",
                        )?;
                        event.remove("_ingest._value.last_seen_time");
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
            Ok(())
        })?;
    }
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            // on_failure: 1 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if let Some(date_str) = event.get_as_string("_ingest._value.whois.created_time_dt")
                {
                    let parsed = parse_date_or_error(
                        "_ingest._value.whois.created_time_dt",
                        &date_str,
                        &[
                            "ISO8601",
                            "UNIX_MS",
                            "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                        ],
                        None,
                        None,
                    )?;
                    event.set("_ingest._value.whois.created_time_dt", parsed)?;
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "date")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "date_osint_whois_created_time_dt",
                )?;
                event.remove("_ingest._value.whois.created_time_dt");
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
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            // on_failure: 1 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if let Some(date_str) = event.get_as_string("_ingest._value.whois.created_time") {
                    let parsed = parse_date_or_error(
                        "_ingest._value.whois.created_time",
                        &date_str,
                        &["UNIX_MS"],
                        None,
                        None,
                    )?;
                    event.set("_ingest._value.whois.created_time", parsed)?;
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "date")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "date_osint_whois_created_time",
                )?;
                event.remove("_ingest._value.whois.created_time");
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
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            if event.has_value("_ingest._value.whois.dnssec_status_id") {
                if let Some(val) = event.get("_ingest._value.whois.dnssec_status_id") {
                    let converted = convert_value(val, "string").map_err(|message| {
                        TransformError::ParseError {
                            path: "_ingest._value.whois.dnssec_status_id".into(),
                            message,
                        }
                    })?;
                    event.set("_ingest._value.whois.dnssec_status_id", converted)?;
                }
            }
            Ok(())
        })?;
    }
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            // on_failure: 1 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if let Some(date_str) =
                    event.get_as_string("_ingest._value.whois.last_seen_time_dt")
                {
                    let parsed = parse_date_or_error(
                        "_ingest._value.whois.last_seen_time_dt",
                        &date_str,
                        &[
                            "ISO8601",
                            "UNIX_MS",
                            "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                        ],
                        None,
                        None,
                    )?;
                    event.set("_ingest._value.whois.last_seen_time_dt", parsed)?;
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "date")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "date_osint_whois_last_seen_time_dt",
                )?;
                event.remove("_ingest._value.whois.last_seen_time_dt");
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
    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            // on_failure: 1 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if let Some(date_str) = event.get_as_string("_ingest._value.whois.last_seen_time") {
                    let parsed = parse_date_or_error(
                        "_ingest._value.whois.last_seen_time",
                        &date_str,
                        &["UNIX_MS"],
                        None,
                        None,
                    )?;
                    event.set("_ingest._value.whois.last_seen_time", parsed)?;
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "date")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "date_osint_whois_last_seen_time",
                )?;
                event.remove("_ingest._value.whois.last_seen_time");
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
    *ran_to_end = true;
    Ok(TransformResult::Continue)
}

fn steps_3(event: &mut dfe_runtime::Event, ran_to_end: &mut bool) -> Result<TransformResult> {
    event.set("ecs.version", json!("9.2.0"))?;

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

    let _cond = {
        event.has_value("error.message")
            && !event.has_value("message")
            && !event.has_value("event.original")
    };
    if _cond {
        return Ok(TransformResult::Continue);
    }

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

    parse_json_field(event, "event.original", "aws_securityhub.finding")?;

    let _cond = { event.has_value("aws_securityhub.finding") };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            // The pipeline's script, run by the runtime's equivalent
            painless_exec_plan(
                event,
                compiled_painless!(
                    "ddde0b34ce432485e56216ff91675c5176fe587b4e282190ab74821457f940f4",
                    r#"{"params":null,"known":[{"MillisecondLadder":{"root":"aws_securityhub.finding","suffixes":["time","_time"]}}]}"#
                ),
            )?;
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "script")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_timestamps_to_milliseconds",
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

    if event.has_value("aws_securityhub.finding.action_id") {
        if let Some(val) = event.get("aws_securityhub.finding.action_id") {
            let converted =
                convert_value(val, "string").map_err(|message| TransformError::ParseError {
                    path: "aws_securityhub.finding.action_id".into(),
                    message,
                })?;
            event.set("aws_securityhub.finding.action_id", converted)?;
        }
    }

    if event.has_value("aws_securityhub.finding.activity_id") {
        if let Some(val) = event.get("aws_securityhub.finding.activity_id") {
            let converted =
                convert_value(val, "string").map_err(|message| TransformError::ParseError {
                    path: "aws_securityhub.finding.activity_id".into(),
                    message,
                })?;
            event.set("aws_securityhub.finding.activity_id", converted)?;
        }
    }

    let _cond = {
        event
            .get("aws_securityhub.finding.anomaly_analyses")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.anomaly_analyses", |event| {
            if event.has_value("_ingest._value.anomalies") {
                foreach_array(event, "_ingest._value.anomalies", |event| {
                    if event.has_value("_ingest._value.observations") {
                        foreach_array(event, "_ingest._value.observations", |event| {
                            // on_failure: 2 handler(s)
                            if let Err(err) = (|| -> Result<()> {
                                if event.has_value("_ingest._value.count") {
                                    if let Some(val) = event.get("_ingest._value.count") {
                                        let converted =
                                            convert_value(val, "long").map_err(|message| {
                                                TransformError::ParseError {
                                                    path: "_ingest._value.count".into(),
                                                    message,
                                                }
                                            })?;
                                        event.set("_ingest._value.count", converted)?;
                                    }
                                }
                                Ok(())
                            })() {
                                event.set("_ingest.on_failure_message", err.to_string())?;
                                event.set("_ingest.on_failure_processor_type", "convert")?;
                                event.set(
                                    "_ingest.on_failure_processor_tag",
                                    "convert_anomaly_analyses_anomalies_observations_count_to_long",
                                )?;
                                event.remove("_ingest._value.count");
                                event.append("error.message", json!(format!("Processor {} with tag {} in pipeline {} failed with message: {}", event.get("_ingest.on_failure_processor_type").map_or_else(String::new, template_to_string), event.get("_ingest.on_failure_processor_tag").map_or_else(String::new, template_to_string), event.get("_ingest.on_failure_pipeline").map_or_else(String::new, template_to_string), event.get("_ingest.on_failure_message").map_or_else(String::new, template_to_string))))?;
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
                    Ok(())
                })?;
            }
            Ok(())
        })?;
    }

    let _cond = {
        event
            .get("aws_securityhub.finding.anomaly_analyses")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.anomaly_analyses", |event| {
            if event.has_value("_ingest._value.baselines") {
                foreach_array(event, "_ingest._value.baselines", |event| {
                    if event.has_value("_ingest._value.observations") {
                        foreach_array(event, "_ingest._value.observations", |event| {
                            // on_failure: 2 handler(s)
                            if let Err(err) = (|| -> Result<()> {
                                if event.has_value("_ingest._value.count") {
                                    if let Some(val) = event.get("_ingest._value.count") {
                                        let converted =
                                            convert_value(val, "long").map_err(|message| {
                                                TransformError::ParseError {
                                                    path: "_ingest._value.count".into(),
                                                    message,
                                                }
                                            })?;
                                        event.set("_ingest._value.count", converted)?;
                                    }
                                }
                                Ok(())
                            })() {
                                event.set("_ingest.on_failure_message", err.to_string())?;
                                event.set("_ingest.on_failure_processor_type", "convert")?;
                                event.set(
                                    "_ingest.on_failure_processor_tag",
                                    "convert_anomaly_analyses_baselines_observations_count_to_long",
                                )?;
                                event.remove("_ingest._value.count");
                                event.append("error.message", json!(format!("Processor {} with tag {} in pipeline {} failed with message: {}", event.get("_ingest.on_failure_processor_type").map_or_else(String::new, template_to_string), event.get("_ingest.on_failure_processor_tag").map_or_else(String::new, template_to_string), event.get("_ingest.on_failure_pipeline").map_or_else(String::new, template_to_string), event.get("_ingest.on_failure_message").map_or_else(String::new, template_to_string))))?;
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
                    Ok(())
                })?;
            }
            Ok(())
        })?;
    }

    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("aws_securityhub.finding.api.response.code") {
            if let Some(val) = event.get("aws_securityhub.finding.api.response.code") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "aws_securityhub.finding.api.response.code".into(),
                        message,
                    })?;
                event.set("aws_securityhub.finding.api.response.code", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set(
            "_ingest.on_failure_processor_tag",
            "convert_api_response_code_to_long",
        )?;
        event.remove("aws_securityhub.finding.api.response.code");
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
        event
            .get("aws_securityhub.finding.api.request.data")
            .is_some_and(|v| v.is_string())
    };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            parse_json_field(
                event,
                "aws_securityhub.finding.api.request.data",
                "aws_securityhub.finding.api.request.data",
            )?;
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "json")?;
            event.rename(
                "aws_securityhub.finding.api.request.data",
                "aws_securityhub.finding.api.request.data.value",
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
        event.has_value("aws_securityhub.finding.api.request.data")
            && !(event
                .get("aws_securityhub.finding.api.request.data")
                .is_some_and(|v| v.is_object()))
    };
    if _cond {
        event.rename(
            "aws_securityhub.finding.api.request.data",
            "aws_securityhub.finding.api.request.data.value",
        )?;
    }

    let _cond = {
        event
            .get("aws_securityhub.finding.api.response.data")
            .is_some_and(|v| v.is_string())
    };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            parse_json_field(
                event,
                "aws_securityhub.finding.api.response.data",
                "aws_securityhub.finding.api.response.data",
            )?;
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "json")?;
            event.rename(
                "aws_securityhub.finding.api.response.data",
                "aws_securityhub.finding.api.response.data.value",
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
        event.has_value("aws_securityhub.finding.api.response.data")
            && !(event
                .get("aws_securityhub.finding.api.response.data")
                .is_some_and(|v| v.is_object()))
    };
    if _cond {
        event.rename(
            "aws_securityhub.finding.api.response.data",
            "aws_securityhub.finding.api.response.data.value",
        )?;
    }

    if event.has_value("aws_securityhub.finding.assignee.account.type_id") {
        if let Some(val) = event.get("aws_securityhub.finding.assignee.account.type_id") {
            let converted =
                convert_value(val, "string").map_err(|message| TransformError::ParseError {
                    path: "aws_securityhub.finding.assignee.account.type_id".into(),
                    message,
                })?;
            event.set(
                "aws_securityhub.finding.assignee.account.type_id",
                converted,
            )?;
        }
    }

    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("aws_securityhub.finding.assignee.has_mfa") {
            if let Some(val) = event.get("aws_securityhub.finding.assignee.has_mfa") {
                let converted = convert_value(val, "boolean").map_err(|message| {
                    TransformError::ParseError {
                        path: "aws_securityhub.finding.assignee.has_mfa".into(),
                        message,
                    }
                })?;
                event.set("aws_securityhub.finding.assignee.has_mfa", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set(
            "_ingest.on_failure_processor_tag",
            "convert_finding_assignee_has_mfa_to_boolean",
        )?;
        event.remove("aws_securityhub.finding.assignee.has_mfa");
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

    let _cond = {
        event.has_value("aws_securityhub.finding.assignee.ldap_person.created_time_dt")
            && event.get_str("aws_securityhub.finding.assignee.ldap_person.created_time_dt")
                != Some("")
    };
    if _cond {
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if let Some(date_str) =
                event.get_as_string("aws_securityhub.finding.assignee.ldap_person.created_time_dt")
            {
                let parsed = parse_date_or_error(
                    "aws_securityhub.finding.assignee.ldap_person.created_time_dt",
                    &date_str,
                    &[
                        "ISO8601",
                        "UNIX_MS",
                        "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                    ],
                    None,
                    None,
                )?;
                event.set(
                    "aws_securityhub.finding.assignee.ldap_person.created_time_dt",
                    parsed,
                )?;
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "date")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "date_assignee_ldap_person_created_time_dt",
            )?;
            event.remove("aws_securityhub.finding.assignee.ldap_person.created_time_dt");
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
        event.has_value("aws_securityhub.finding.assignee.ldap_person.created_time")
            && event.get_str("aws_securityhub.finding.assignee.ldap_person.created_time")
                != Some("")
    };
    if _cond {
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if let Some(date_str) =
                event.get_as_string("aws_securityhub.finding.assignee.ldap_person.created_time")
            {
                let parsed = parse_date_or_error(
                    "aws_securityhub.finding.assignee.ldap_person.created_time",
                    &date_str,
                    &["UNIX_MS"],
                    None,
                    None,
                )?;
                event.set(
                    "aws_securityhub.finding.assignee.ldap_person.created_time",
                    parsed,
                )?;
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "date")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "date_assignee_ldap_person_created_time",
            )?;
            event.remove("aws_securityhub.finding.assignee.ldap_person.created_time");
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
        event.has_value("aws_securityhub.finding.assignee.ldap_person.deleted_time_dt")
            && event.get_str("aws_securityhub.finding.assignee.ldap_person.deleted_time_dt")
                != Some("")
    };
    if _cond {
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if let Some(date_str) =
                event.get_as_string("aws_securityhub.finding.assignee.ldap_person.deleted_time_dt")
            {
                let parsed = parse_date_or_error(
                    "aws_securityhub.finding.assignee.ldap_person.deleted_time_dt",
                    &date_str,
                    &[
                        "ISO8601",
                        "UNIX_MS",
                        "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                    ],
                    None,
                    None,
                )?;
                event.set(
                    "aws_securityhub.finding.assignee.ldap_person.deleted_time_dt",
                    parsed,
                )?;
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "date")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "date_assignee_ldap_person_deleted_time_dt",
            )?;
            event.remove("aws_securityhub.finding.assignee.ldap_person.deleted_time_dt");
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
        event.has_value("aws_securityhub.finding.assignee.ldap_person.deleted_time")
            && event.get_str("aws_securityhub.finding.assignee.ldap_person.deleted_time")
                != Some("")
    };
    if _cond {
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if let Some(date_str) =
                event.get_as_string("aws_securityhub.finding.assignee.ldap_person.deleted_time")
            {
                let parsed = parse_date_or_error(
                    "aws_securityhub.finding.assignee.ldap_person.deleted_time",
                    &date_str,
                    &["UNIX_MS"],
                    None,
                    None,
                )?;
                event.set(
                    "aws_securityhub.finding.assignee.ldap_person.deleted_time",
                    parsed,
                )?;
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "date")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "date_assignee_ldap_person_deleted_time",
            )?;
            event.remove("aws_securityhub.finding.assignee.ldap_person.deleted_time");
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
        event.has_value("aws_securityhub.finding.assignee.ldap_person.hire_time_dt")
            && event.get_str("aws_securityhub.finding.assignee.ldap_person.hire_time_dt")
                != Some("")
    };
    if _cond {
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if let Some(date_str) =
                event.get_as_string("aws_securityhub.finding.assignee.ldap_person.hire_time_dt")
            {
                let parsed = parse_date_or_error(
                    "aws_securityhub.finding.assignee.ldap_person.hire_time_dt",
                    &date_str,
                    &[
                        "ISO8601",
                        "UNIX_MS",
                        "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                    ],
                    None,
                    None,
                )?;
                event.set(
                    "aws_securityhub.finding.assignee.ldap_person.hire_time_dt",
                    parsed,
                )?;
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "date")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "date_assignee_ldap_person_hire_time_dt",
            )?;
            event.remove("aws_securityhub.finding.assignee.ldap_person.hire_time_dt");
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
        event.has_value("aws_securityhub.finding.assignee.ldap_person.hire_time")
            && event.get_str("aws_securityhub.finding.assignee.ldap_person.hire_time") != Some("")
    };
    if _cond {
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if let Some(date_str) =
                event.get_as_string("aws_securityhub.finding.assignee.ldap_person.hire_time")
            {
                let parsed = parse_date_or_error(
                    "aws_securityhub.finding.assignee.ldap_person.hire_time",
                    &date_str,
                    &["UNIX_MS"],
                    None,
                    None,
                )?;
                event.set(
                    "aws_securityhub.finding.assignee.ldap_person.hire_time",
                    parsed,
                )?;
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "date")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "date_assignee_ldap_person_hire_time",
            )?;
            event.remove("aws_securityhub.finding.assignee.ldap_person.hire_time");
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
        event.has_value("aws_securityhub.finding.assignee.ldap_person.last_login_time_dt")
            && event.get_str("aws_securityhub.finding.assignee.ldap_person.last_login_time_dt")
                != Some("")
    };
    if _cond {
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if let Some(date_str) = event
                .get_as_string("aws_securityhub.finding.assignee.ldap_person.last_login_time_dt")
            {
                let parsed = parse_date_or_error(
                    "aws_securityhub.finding.assignee.ldap_person.last_login_time_dt",
                    &date_str,
                    &[
                        "ISO8601",
                        "UNIX_MS",
                        "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                    ],
                    None,
                    None,
                )?;
                event.set(
                    "aws_securityhub.finding.assignee.ldap_person.last_login_time_dt",
                    parsed,
                )?;
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "date")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "date_assignee_ldap_person_last_login_time_dt",
            )?;
            event.remove("aws_securityhub.finding.assignee.ldap_person.last_login_time_dt");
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
        event.has_value("aws_securityhub.finding.assignee.ldap_person.last_login_time")
            && event.get_str("aws_securityhub.finding.assignee.ldap_person.last_login_time")
                != Some("")
    };
    if _cond {
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if let Some(date_str) =
                event.get_as_string("aws_securityhub.finding.assignee.ldap_person.last_login_time")
            {
                let parsed = parse_date_or_error(
                    "aws_securityhub.finding.assignee.ldap_person.last_login_time",
                    &date_str,
                    &["UNIX_MS"],
                    None,
                    None,
                )?;
                event.set(
                    "aws_securityhub.finding.assignee.ldap_person.last_login_time",
                    parsed,
                )?;
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "date")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "date_assignee_ldap_person_last_login_time",
            )?;
            event.remove("aws_securityhub.finding.assignee.ldap_person.last_login_time");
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
        event.has_value("aws_securityhub.finding.assignee.ldap_person.leave_time_dt")
            && event.get_str("aws_securityhub.finding.assignee.ldap_person.leave_time_dt")
                != Some("")
    };
    if _cond {
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if let Some(date_str) =
                event.get_as_string("aws_securityhub.finding.assignee.ldap_person.leave_time_dt")
            {
                let parsed = parse_date_or_error(
                    "aws_securityhub.finding.assignee.ldap_person.leave_time_dt",
                    &date_str,
                    &[
                        "ISO8601",
                        "UNIX_MS",
                        "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                    ],
                    None,
                    None,
                )?;
                event.set(
                    "aws_securityhub.finding.assignee.ldap_person.leave_time_dt",
                    parsed,
                )?;
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "date")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "date_assignee_ldap_person_leave_time_dt",
            )?;
            event.remove("aws_securityhub.finding.assignee.ldap_person.leave_time_dt");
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
        event.has_value("aws_securityhub.finding.assignee.ldap_person.leave_time")
            && event.get_str("aws_securityhub.finding.assignee.ldap_person.leave_time") != Some("")
    };
    if _cond {
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if let Some(date_str) =
                event.get_as_string("aws_securityhub.finding.assignee.ldap_person.leave_time")
            {
                let parsed = parse_date_or_error(
                    "aws_securityhub.finding.assignee.ldap_person.leave_time",
                    &date_str,
                    &["UNIX_MS"],
                    None,
                    None,
                )?;
                event.set(
                    "aws_securityhub.finding.assignee.ldap_person.leave_time",
                    parsed,
                )?;
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "date")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "date_assignee_ldap_person_leave_time",
            )?;
            event.remove("aws_securityhub.finding.assignee.ldap_person.leave_time");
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
        event.has_value("aws_securityhub.finding.assignee.ldap_person.modified_time_dt")
            && event.get_str("aws_securityhub.finding.assignee.ldap_person.modified_time_dt")
                != Some("")
    };
    if _cond {
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if let Some(date_str) =
                event.get_as_string("aws_securityhub.finding.assignee.ldap_person.modified_time_dt")
            {
                let parsed = parse_date_or_error(
                    "aws_securityhub.finding.assignee.ldap_person.modified_time_dt",
                    &date_str,
                    &[
                        "ISO8601",
                        "UNIX_MS",
                        "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                    ],
                    None,
                    None,
                )?;
                event.set(
                    "aws_securityhub.finding.assignee.ldap_person.modified_time_dt",
                    parsed,
                )?;
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "date")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "date_assignee_ldap_person_modified_time_dt",
            )?;
            event.remove("aws_securityhub.finding.assignee.ldap_person.modified_time_dt");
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
        event.has_value("aws_securityhub.finding.assignee.ldap_person.modified_time")
            && event.get_str("aws_securityhub.finding.assignee.ldap_person.modified_time")
                != Some("")
    };
    if _cond {
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if let Some(date_str) =
                event.get_as_string("aws_securityhub.finding.assignee.ldap_person.modified_time")
            {
                let parsed = parse_date_or_error(
                    "aws_securityhub.finding.assignee.ldap_person.modified_time",
                    &date_str,
                    &["UNIX_MS"],
                    None,
                    None,
                )?;
                event.set(
                    "aws_securityhub.finding.assignee.ldap_person.modified_time",
                    parsed,
                )?;
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "date")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "date_assignee_ldap_person_modified_time",
            )?;
            event.remove("aws_securityhub.finding.assignee.ldap_person.modified_time");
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

    if event.has_value("aws_securityhub.finding.assignee.risk_level_id") {
        if let Some(val) = event.get("aws_securityhub.finding.assignee.risk_level_id") {
            let converted =
                convert_value(val, "string").map_err(|message| TransformError::ParseError {
                    path: "aws_securityhub.finding.assignee.risk_level_id".into(),
                    message,
                })?;
            event.set("aws_securityhub.finding.assignee.risk_level_id", converted)?;
        }
    }

    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("aws_securityhub.finding.assignee.risk_score") {
            if let Some(val) = event.get("aws_securityhub.finding.assignee.risk_score") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "aws_securityhub.finding.assignee.risk_score".into(),
                        message,
                    })?;
                event.set("aws_securityhub.finding.assignee.risk_score", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set(
            "_ingest.on_failure_processor_tag",
            "convert_finding_assignee_risk_score_to_long",
        )?;
        event.remove("aws_securityhub.finding.assignee.risk_score");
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

    if event.has_value("aws_securityhub.finding.assignee.type_id") {
        if let Some(val) = event.get("aws_securityhub.finding.assignee.type_id") {
            let converted =
                convert_value(val, "string").map_err(|message| TransformError::ParseError {
                    path: "aws_securityhub.finding.assignee.type_id".into(),
                    message,
                })?;
            event.set("aws_securityhub.finding.assignee.type_id", converted)?;
        }
    }

    if event.has_value("aws_securityhub.finding.category_uid") {
        if let Some(val) = event.get("aws_securityhub.finding.category_uid") {
            let converted =
                convert_value(val, "string").map_err(|message| TransformError::ParseError {
                    path: "aws_securityhub.finding.category_uid".into(),
                    message,
                })?;
            event.set("aws_securityhub.finding.category_uid", converted)?;
        }
    }

    if event.has_value("aws_securityhub.finding.class_uid") {
        if let Some(val) = event.get("aws_securityhub.finding.class_uid") {
            let converted =
                convert_value(val, "string").map_err(|message| TransformError::ParseError {
                    path: "aws_securityhub.finding.class_uid".into(),
                    message,
                })?;
            event.set("aws_securityhub.finding.class_uid", converted)?;
        }
    }

    if event.has_value("aws_securityhub.finding.cloud.account.type_id") {
        if let Some(val) = event.get("aws_securityhub.finding.cloud.account.type_id") {
            let converted =
                convert_value(val, "string").map_err(|message| TransformError::ParseError {
                    path: "aws_securityhub.finding.cloud.account.type_id".into(),
                    message,
                })?;
            event.set("aws_securityhub.finding.cloud.account.type_id", converted)?;
        }
    }

    let _cond = {
        event
            .get("aws_securityhub.finding.compliance.assessments")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(
            event,
            "aws_securityhub.finding.compliance.assessments",
            |event| {
                // on_failure: 2 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if event.has_value("_ingest._value.meets_criteria") {
                        if let Some(val) = event.get("_ingest._value.meets_criteria") {
                            let converted = convert_value(val, "boolean").map_err(|message| {
                                TransformError::ParseError {
                                    path: "_ingest._value.meets_criteria".into(),
                                    message,
                                }
                            })?;
                            event.set("_ingest._value.meets_criteria", converted)?;
                        }
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "convert")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "convert_compliance_assessments_meets_criteria_to_boolean",
                    )?;
                    event.remove("_ingest._value.meets_criteria");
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
                Ok(())
            },
        )?;
    }

    let _cond = {
        event
            .get("aws_securityhub.finding.compliance.assessments")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(
            event,
            "aws_securityhub.finding.compliance.assessments",
            |event| {
                // on_failure: 2 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if event.has_value("_ingest._value.policy.is_applied") {
                        if let Some(val) = event.get("_ingest._value.policy.is_applied") {
                            let converted = convert_value(val, "boolean").map_err(|message| {
                                TransformError::ParseError {
                                    path: "_ingest._value.policy.is_applied".into(),
                                    message,
                                }
                            })?;
                            event.set("_ingest._value.policy.is_applied", converted)?;
                        }
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "convert")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "convert_compliance_assessments_policy_is_applied_to_boolean",
                    )?;
                    event.remove("_ingest._value.policy.is_applied");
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
                Ok(())
            },
        )?;
    }

    let _cond = {
        event
            .get("aws_securityhub.finding.compliance.checks")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(
            event,
            "aws_securityhub.finding.compliance.checks",
            |event| {
                if event.has_value("_ingest._value.severity_id") {
                    if let Some(val) = event.get("_ingest._value.severity_id") {
                        let converted = convert_value(val, "string").map_err(|message| {
                            TransformError::ParseError {
                                path: "_ingest._value.severity_id".into(),
                                message,
                            }
                        })?;
                        event.set("_ingest._value.severity_id", converted)?;
                    }
                }
                Ok(())
            },
        )?;
    }

    let _cond = {
        event
            .get("aws_securityhub.finding.compliance.checks")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(
            event,
            "aws_securityhub.finding.compliance.checks",
            |event| {
                if event.has_value("_ingest._value.status_id") {
                    if let Some(val) = event.get("_ingest._value.status_id") {
                        let converted = convert_value(val, "string").map_err(|message| {
                            TransformError::ParseError {
                                path: "_ingest._value.status_id".into(),
                                message,
                            }
                        })?;
                        event.set("_ingest._value.status_id", converted)?;
                    }
                }
                Ok(())
            },
        )?;
    }

    if event.has_value("aws_securityhub.finding.compliance.status_id") {
        if let Some(val) = event.get("aws_securityhub.finding.compliance.status_id") {
            let converted =
                convert_value(val, "string").map_err(|message| TransformError::ParseError {
                    path: "aws_securityhub.finding.compliance.status_id".into(),
                    message,
                })?;
            event.set("aws_securityhub.finding.compliance.status_id", converted)?;
        }
    }

    if event.has_value("aws_securityhub.finding.confidence_id") {
        if let Some(val) = event.get("aws_securityhub.finding.confidence_id") {
            let converted =
                convert_value(val, "string").map_err(|message| TransformError::ParseError {
                    path: "aws_securityhub.finding.confidence_id".into(),
                    message,
                })?;
            event.set("aws_securityhub.finding.confidence_id", converted)?;
        }
    }

    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("aws_securityhub.finding.confidence_score") {
            if let Some(val) = event.get("aws_securityhub.finding.confidence_score") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "aws_securityhub.finding.confidence_score".into(),
                        message,
                    })?;
                event.set("aws_securityhub.finding.confidence_score", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set(
            "_ingest.on_failure_processor_tag",
            "convert_finding_confidence_score_to_long",
        )?;
        event.remove("aws_securityhub.finding.confidence_score");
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

    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("aws_securityhub.finding.count") {
            if let Some(val) = event.get("aws_securityhub.finding.count") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "aws_securityhub.finding.count".into(),
                        message,
                    })?;
                event.set("aws_securityhub.finding.count", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set(
            "_ingest.on_failure_processor_tag",
            "convert_finding_count_to_long",
        )?;
        event.remove("aws_securityhub.finding.count");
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

    if event.has_value("aws_securityhub.finding.disposition_id") {
        if let Some(val) = event.get("aws_securityhub.finding.disposition_id") {
            let converted =
                convert_value(val, "string").map_err(|message| TransformError::ParseError {
                    path: "aws_securityhub.finding.disposition_id".into(),
                    message,
                })?;
            event.set("aws_securityhub.finding.disposition_id", converted)?;
        }
    }

    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("aws_securityhub.finding.duration") {
            if let Some(val) = event.get("aws_securityhub.finding.duration") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "aws_securityhub.finding.duration".into(),
                        message,
                    })?;
                event.set("aws_securityhub.finding.duration", converted)?;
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
        event.remove("aws_securityhub.finding.duration");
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
        event.has_value("aws_securityhub.finding.end_time_dt")
            && event.get_str("aws_securityhub.finding.end_time_dt") != Some("")
    };
    if _cond {
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if let Some(date_str) = event.get_as_string("aws_securityhub.finding.end_time_dt") {
                let parsed = parse_date_or_error(
                    "aws_securityhub.finding.end_time_dt",
                    &date_str,
                    &[
                        "ISO8601",
                        "UNIX_MS",
                        "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                    ],
                    None,
                    None,
                )?;
                event.set("aws_securityhub.finding.end_time_dt", parsed)?;
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "date")?;
            event.set("_ingest.on_failure_processor_tag", "date_end_time_dt")?;
            event.remove("aws_securityhub.finding.end_time_dt");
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
        event.has_value("aws_securityhub.finding.end_time")
            && event.get_str("aws_securityhub.finding.end_time") != Some("")
    };
    if _cond {
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if let Some(date_str) = event.get_as_string("aws_securityhub.finding.end_time") {
                let parsed = parse_date_or_error(
                    "aws_securityhub.finding.end_time",
                    &date_str,
                    &["UNIX_MS"],
                    None,
                    None,
                )?;
                event.set("aws_securityhub.finding.end_time", parsed)?;
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "date")?;
            event.set("_ingest.on_failure_processor_tag", "date_end_time")?;
            event.remove("aws_securityhub.finding.end_time");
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
        event
            .get("aws_securityhub.finding.enrichments")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.enrichments", |event| {
            // on_failure: 2 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if event.has_value("_ingest._value.reputation.base_score") {
                    if let Some(val) = event.get("_ingest._value.reputation.base_score") {
                        let converted = convert_value(val, "float").map_err(|message| {
                            TransformError::ParseError {
                                path: "_ingest._value.reputation.base_score".into(),
                                message,
                            }
                        })?;
                        event.set("_ingest._value.reputation.base_score", converted)?;
                    }
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "convert")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "convert_enrichments_reputation_base_score_to_float",
                )?;
                event.remove("_ingest._value.reputation.base_score");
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
            Ok(())
        })?;
    }

    let _cond = {
        event
            .get("aws_securityhub.finding.enrichments")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.enrichments", |event| {
            if event.has_value("_ingest._value.reputation.score_id") {
                if let Some(val) = event.get("_ingest._value.reputation.score_id") {
                    let converted = convert_value(val, "string").map_err(|message| {
                        TransformError::ParseError {
                            path: "_ingest._value.reputation.score_id".into(),
                            message,
                        }
                    })?;
                    event.set("_ingest._value.reputation.score_id", converted)?;
                }
            }
            Ok(())
        })?;
    }

    let _cond = {
        event
            .get("aws_securityhub.finding.enrichments")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.enrichments", |event| {
            // on_failure: 1 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if let Some(date_str) = event.get_as_string("_ingest._value.created_time_dt") {
                    let parsed = parse_date_or_error(
                        "_ingest._value.created_time_dt",
                        &date_str,
                        &[
                            "ISO8601",
                            "UNIX_MS",
                            "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                        ],
                        None,
                        None,
                    )?;
                    event.set("_ingest._value.created_time_dt", parsed)?;
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "date")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "date_enrichments_created_time_dt",
                )?;
                event.remove("_ingest._value.reputation.base_score");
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

    let _cond = {
        event
            .get("aws_securityhub.finding.enrichments")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.enrichments", |event| {
            // on_failure: 1 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if let Some(date_str) = event.get_as_string("_ingest._value.created_time") {
                    let parsed = parse_date_or_error(
                        "_ingest._value.created_time",
                        &date_str,
                        &["UNIX_MS"],
                        None,
                        None,
                    )?;
                    event.set("_ingest._value.created_time", parsed)?;
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "date")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "date_enrichments_created_time",
                )?;
                event.remove("_ingest._value.reputation.base_score");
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

    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("aws_securityhub.finding.firewall_rule.duration") {
            if let Some(val) = event.get("aws_securityhub.finding.firewall_rule.duration") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "aws_securityhub.finding.firewall_rule.duration".into(),
                        message,
                    })?;
                event.set("aws_securityhub.finding.firewall_rule.duration", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set(
            "_ingest.on_failure_processor_tag",
            "convert_finding_firewall_rule_duration_to_long",
        )?;
        event.remove("aws_securityhub.finding.firewall_rule.duration");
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
        if event.has_value("aws_securityhub.finding.firewall_rule.rate_limit") {
            if let Some(val) = event.get("aws_securityhub.finding.firewall_rule.rate_limit") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "aws_securityhub.finding.firewall_rule.rate_limit".into(),
                        message,
                    })?;
                event.set(
                    "aws_securityhub.finding.firewall_rule.rate_limit",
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
            "convert_finding_firewall_rule_rate_limit_to_long",
        )?;
        event.remove("aws_securityhub.finding.firewall_rule.rate_limit");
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

    if event.has_value("aws_securityhub.finding.impact_id") {
        if let Some(val) = event.get("aws_securityhub.finding.impact_id") {
            let converted =
                convert_value(val, "string").map_err(|message| TransformError::ParseError {
                    path: "aws_securityhub.finding.impact_id".into(),
                    message,
                })?;
            event.set("aws_securityhub.finding.impact_id", converted)?;
        }
    }

    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("aws_securityhub.finding.impact_score") {
            if let Some(val) = event.get("aws_securityhub.finding.impact_score") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "aws_securityhub.finding.impact_score".into(),
                        message,
                    })?;
                event.set("aws_securityhub.finding.impact_score", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set(
            "_ingest.on_failure_processor_tag",
            "convert_finding_impact_score_to_long",
        )?;
        event.remove("aws_securityhub.finding.impact_score");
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
        if event.has_value("aws_securityhub.finding.is_alert") {
            if let Some(val) = event.get("aws_securityhub.finding.is_alert") {
                let converted = convert_value(val, "boolean").map_err(|message| {
                    TransformError::ParseError {
                        path: "aws_securityhub.finding.is_alert".into(),
                        message,
                    }
                })?;
                event.set("aws_securityhub.finding.is_alert", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set(
            "_ingest.on_failure_processor_tag",
            "convert_finding_is_alert_to_boolean",
        )?;
        event.remove("aws_securityhub.finding.is_alert");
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
        if event.has_value("aws_securityhub.finding.is_suspected_breach") {
            if let Some(val) = event.get("aws_securityhub.finding.is_suspected_breach") {
                let converted = convert_value(val, "boolean").map_err(|message| {
                    TransformError::ParseError {
                        path: "aws_securityhub.finding.is_suspected_breach".into(),
                        message,
                    }
                })?;
                event.set("aws_securityhub.finding.is_suspected_breach", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set(
            "_ingest.on_failure_processor_tag",
            "convert_finding_is_suspected_breach_to_boolean",
        )?;
        event.remove("aws_securityhub.finding.is_suspected_breach");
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
        event.has_value("aws_securityhub.finding.malware_scan_info.end_time_dt")
            && event.get_str("aws_securityhub.finding.malware_scan_info.end_time_dt") != Some("")
    };
    if _cond {
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if let Some(date_str) =
                event.get_as_string("aws_securityhub.finding.malware_scan_info.end_time_dt")
            {
                let parsed = parse_date_or_error(
                    "aws_securityhub.finding.malware_scan_info.end_time_dt",
                    &date_str,
                    &[
                        "ISO8601",
                        "UNIX_MS",
                        "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                    ],
                    None,
                    None,
                )?;
                event.set(
                    "aws_securityhub.finding.malware_scan_info.end_time_dt",
                    parsed,
                )?;
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "date")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "date_malware_scan_info_end_time_dt",
            )?;
            event.remove("aws_securityhub.finding.malware_scan_info.end_time_dt");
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
        event.has_value("aws_securityhub.finding.malware_scan_info.end_time")
            && event.get_str("aws_securityhub.finding.malware_scan_info.end_time") != Some("")
    };
    if _cond {
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if let Some(date_str) =
                event.get_as_string("aws_securityhub.finding.malware_scan_info.end_time")
            {
                let parsed = parse_date_or_error(
                    "aws_securityhub.finding.malware_scan_info.end_time",
                    &date_str,
                    &["UNIX_MS"],
                    None,
                    None,
                )?;
                event.set("aws_securityhub.finding.malware_scan_info.end_time", parsed)?;
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "date")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "date_malware_scan_info_end_time",
            )?;
            event.remove("aws_securityhub.finding.malware_scan_info.end_time");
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
        if event.has_value("aws_securityhub.finding.malware_scan_info.num_files") {
            if let Some(val) = event.get("aws_securityhub.finding.malware_scan_info.num_files") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "aws_securityhub.finding.malware_scan_info.num_files".into(),
                        message,
                    })?;
                event.set(
                    "aws_securityhub.finding.malware_scan_info.num_files",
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
            "convert_finding_malware_scan_info_num_files_to_long",
        )?;
        event.remove("aws_securityhub.finding.malware_scan_info.num_files");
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
        if event.has_value("aws_securityhub.finding.malware_scan_info.num_infected") {
            if let Some(val) = event.get("aws_securityhub.finding.malware_scan_info.num_infected") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "aws_securityhub.finding.malware_scan_info.num_infected".into(),
                        message,
                    })?;
                event.set(
                    "aws_securityhub.finding.malware_scan_info.num_infected",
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
            "convert_finding_malware_scan_info_num_infected_to_long",
        )?;
        event.remove("aws_securityhub.finding.malware_scan_info.num_infected");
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
        if event.has_value("aws_securityhub.finding.malware_scan_info.num_volumes") {
            if let Some(val) = event.get("aws_securityhub.finding.malware_scan_info.num_volumes") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "aws_securityhub.finding.malware_scan_info.num_volumes".into(),
                        message,
                    })?;
                event.set(
                    "aws_securityhub.finding.malware_scan_info.num_volumes",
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
            "convert_finding_malware_scan_info_num_volumes_to_long",
        )?;
        event.remove("aws_securityhub.finding.malware_scan_info.num_volumes");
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
        if event.has_value("aws_securityhub.finding.malware_scan_info.size") {
            if let Some(val) = event.get("aws_securityhub.finding.malware_scan_info.size") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "aws_securityhub.finding.malware_scan_info.size".into(),
                        message,
                    })?;
                event.set("aws_securityhub.finding.malware_scan_info.size", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set(
            "_ingest.on_failure_processor_tag",
            "convert_finding_malware_scan_info_size_to_long",
        )?;
        event.remove("aws_securityhub.finding.malware_scan_info.size");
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
        event.has_value("aws_securityhub.finding.malware_scan_info.start_time_dt")
            && event.get_str("aws_securityhub.finding.malware_scan_info.start_time_dt") != Some("")
    };
    if _cond {
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if let Some(date_str) =
                event.get_as_string("aws_securityhub.finding.malware_scan_info.start_time_dt")
            {
                let parsed = parse_date_or_error(
                    "aws_securityhub.finding.malware_scan_info.start_time_dt",
                    &date_str,
                    &[
                        "ISO8601",
                        "UNIX_MS",
                        "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                    ],
                    None,
                    None,
                )?;
                event.set(
                    "aws_securityhub.finding.malware_scan_info.start_time_dt",
                    parsed,
                )?;
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "date")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "date_malware_scan_info_start_time_dt",
            )?;
            event.remove("aws_securityhub.finding.malware_scan_info.start_time_dt");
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
        event.has_value("aws_securityhub.finding.malware_scan_info.start_time")
            && event.get_str("aws_securityhub.finding.malware_scan_info.start_time") != Some("")
    };
    if _cond {
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if let Some(date_str) =
                event.get_as_string("aws_securityhub.finding.malware_scan_info.start_time")
            {
                let parsed = parse_date_or_error(
                    "aws_securityhub.finding.malware_scan_info.start_time",
                    &date_str,
                    &["UNIX_MS"],
                    None,
                    None,
                )?;
                event.set(
                    "aws_securityhub.finding.malware_scan_info.start_time",
                    parsed,
                )?;
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "date")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "date_malware_scan_info_start_time",
            )?;
            event.remove("aws_securityhub.finding.malware_scan_info.start_time");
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

    if event.has_value("aws_securityhub.finding.malware_scan_info.type_id") {
        if let Some(val) = event.get("aws_securityhub.finding.malware_scan_info.type_id") {
            let converted =
                convert_value(val, "string").map_err(|message| TransformError::ParseError {
                    path: "aws_securityhub.finding.malware_scan_info.type_id".into(),
                    message,
                })?;
            event.set(
                "aws_securityhub.finding.malware_scan_info.type_id",
                converted,
            )?;
        }
    }

    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("aws_securityhub.finding.malware_scan_info.unique_malware_count") {
            if let Some(val) =
                event.get("aws_securityhub.finding.malware_scan_info.unique_malware_count")
            {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "aws_securityhub.finding.malware_scan_info.unique_malware_count"
                            .into(),
                        message,
                    })?;
                event.set(
                    "aws_securityhub.finding.malware_scan_info.unique_malware_count",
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
            "convert_finding_malware_scan_info_unique_malware_count_to_long",
        )?;
        event.remove("aws_securityhub.finding.malware_scan_info.unique_malware_count");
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
        event
            .get("aws_securityhub.finding.observables")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.observables", |event| {
            // on_failure: 2 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if event.has_value("_ingest._value.reputation.base_score") {
                    if let Some(val) = event.get("_ingest._value.reputation.base_score") {
                        let converted = convert_value(val, "float").map_err(|message| {
                            TransformError::ParseError {
                                path: "_ingest._value.reputation.base_score".into(),
                                message,
                            }
                        })?;
                        event.set("_ingest._value.reputation.base_score", converted)?;
                    }
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "convert")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "convert_finding_observables_reputation_base_score_to_float",
                )?;
                event.remove("_ingest._value.reputation.base_score");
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

    let _cond = {
        event
            .get("aws_securityhub.finding.observables")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.observables", |event| {
            if event.has_value("_ingest._value.reputation.score_id") {
                if let Some(val) = event.get("_ingest._value.reputation.score_id") {
                    let converted = convert_value(val, "string").map_err(|message| {
                        TransformError::ParseError {
                            path: "_ingest._value.reputation.score_id".into(),
                            message,
                        }
                    })?;
                    event.set("_ingest._value.reputation.score_id", converted)?;
                }
            }
            Ok(())
        })?;
    }

    let _cond = {
        event
            .get("aws_securityhub.finding.observables")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.observables", |event| {
            if event.has_value("_ingest._value.type_id") {
                if let Some(val) = event.get("_ingest._value.type_id") {
                    let converted = convert_value(val, "string").map_err(|message| {
                        TransformError::ParseError {
                            path: "_ingest._value.type_id".into(),
                            message,
                        }
                    })?;
                    event.set("_ingest._value.type_id", converted)?;
                }
            }
            Ok(())
        })?;
    }

    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("aws_securityhub.finding.policy.is_applied") {
            if let Some(val) = event.get("aws_securityhub.finding.policy.is_applied") {
                let converted = convert_value(val, "boolean").map_err(|message| {
                    TransformError::ParseError {
                        path: "aws_securityhub.finding.policy.is_applied".into(),
                        message,
                    }
                })?;
                event.set("aws_securityhub.finding.policy.is_applied", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set(
            "_ingest.on_failure_processor_tag",
            "convert_finding_policy_is_applied_to_boolean",
        )?;
        event.remove("aws_securityhub.finding.policy.is_applied");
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

    if event.has_value("aws_securityhub.finding.priority_id") {
        if let Some(val) = event.get("aws_securityhub.finding.priority_id") {
            let converted =
                convert_value(val, "string").map_err(|message| TransformError::ParseError {
                    path: "aws_securityhub.finding.priority_id".into(),
                    message,
                })?;
            event.set("aws_securityhub.finding.priority_id", converted)?;
        }
    }

    *ran_to_end = true;
    Ok(TransformResult::Continue)
}

fn steps_4(event: &mut dfe_runtime::Event, ran_to_end: &mut bool) -> Result<TransformResult> {
    let _cond = {
        event
            .get("aws_securityhub.finding.raw_data")
            .is_some_and(|v| v.is_string())
    };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            parse_json_field(
                event,
                "aws_securityhub.finding.raw_data",
                "aws_securityhub.finding.raw_data",
            )?;
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "json")?;
            event.set("_ingest.on_failure_processor_tag", "json_decoding_raw_data")?;
            if event.has_value("aws_securityhub.finding.raw_data") {
                event.rename(
                    "aws_securityhub.finding.raw_data",
                    "aws_securityhub.finding.raw_data_keyword",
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

    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("aws_securityhub.finding.raw_data_size") {
            if let Some(val) = event.get("aws_securityhub.finding.raw_data_size") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "aws_securityhub.finding.raw_data_size".into(),
                        message,
                    })?;
                event.set("aws_securityhub.finding.raw_data_size", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set(
            "_ingest.on_failure_processor_tag",
            "convert_finding_raw_data_size_to_long",
        )?;
        event.remove("aws_securityhub.finding.raw_data_size");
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
        event
            .get("aws_securityhub.finding.remediation.kb_article_list")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(
            event,
            "aws_securityhub.finding.remediation.kb_article_list",
            |event| {
                // on_failure: 1 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if let Some(date_str) = event.get_as_string("_ingest._value.created_time_dt") {
                        let parsed = parse_date_or_error(
                            "_ingest._value.created_time_dt",
                            &date_str,
                            &[
                                "ISO8601",
                                "UNIX_MS",
                                "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                            ],
                            None,
                            None,
                        )?;
                        event.set("_ingest._value.created_time_dt", parsed)?;
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "date")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "date_remediation_kb_article_list_created_time_dt",
                    )?;
                    event.remove("_ingest._value.created_time_dt");
                    event.remove("_ingest.on_failure_message");
                    event.remove("_ingest.on_failure_processor_type");
                    event.remove("_ingest.on_failure_processor_tag");
                    if event.get_object("_ingest").is_some_and(|m| m.is_empty()) {
                        event.remove("_ingest");
                    }
                }
                Ok(())
            },
        )?;
    }

    let _cond = {
        event
            .get("aws_securityhub.finding.remediation.kb_article_list")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(
            event,
            "aws_securityhub.finding.remediation.kb_article_list",
            |event| {
                // on_failure: 1 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if let Some(date_str) = event.get_as_string("_ingest._value.created_time") {
                        let parsed = parse_date_or_error(
                            "_ingest._value.created_time",
                            &date_str,
                            &["UNIX_MS"],
                            None,
                            None,
                        )?;
                        event.set("_ingest._value.created_time", parsed)?;
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "date")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "date_remediation_kb_article_list_created_time",
                    )?;
                    event.remove("_ingest._value.created_time");
                    event.remove("_ingest.on_failure_message");
                    event.remove("_ingest.on_failure_processor_type");
                    event.remove("_ingest.on_failure_processor_tag");
                    if event.get_object("_ingest").is_some_and(|m| m.is_empty()) {
                        event.remove("_ingest");
                    }
                }
                Ok(())
            },
        )?;
    }

    let _cond = {
        event
            .get("aws_securityhub.finding.remediation.kb_article_list")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(
            event,
            "aws_securityhub.finding.remediation.kb_article_list",
            |event| {
                if event.has_value("_ingest._value.install_state_id") {
                    if let Some(val) = event.get("_ingest._value.install_state_id") {
                        let converted = convert_value(val, "string").map_err(|message| {
                            TransformError::ParseError {
                                path: "_ingest._value.install_state_id".into(),
                                message,
                            }
                        })?;
                        event.set("_ingest._value.install_state_id", converted)?;
                    }
                }
                Ok(())
            },
        )?;
    }

    let _cond = {
        event
            .get("aws_securityhub.finding.remediation.kb_article_list")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(
            event,
            "aws_securityhub.finding.remediation.kb_article_list",
            |event| {
                // on_failure: 2 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if event.has_value("_ingest._value.is_superseded") {
                        if let Some(val) = event.get("_ingest._value.is_superseded") {
                            let converted = convert_value(val, "boolean").map_err(|message| {
                                TransformError::ParseError {
                                    path: "_ingest._value.is_superseded".into(),
                                    message,
                                }
                            })?;
                            event.set("_ingest._value.is_superseded", converted)?;
                        }
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "convert")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "convert_remediation_kb_article_list_is_superseded_to_boolean",
                    )?;
                    event.remove("_ingest._value.is_superseded");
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
            },
        )?;
    }

    let _cond = {
        event
            .get("aws_securityhub.finding.remediation.kb_article_list")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(
            event,
            "aws_securityhub.finding.remediation.kb_article_list",
            |event| {
                // on_failure: 2 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if event.has_value("_ingest._value.size") {
                        if let Some(val) = event.get("_ingest._value.size") {
                            let converted = convert_value(val, "long").map_err(|message| {
                                TransformError::ParseError {
                                    path: "_ingest._value.size".into(),
                                    message,
                                }
                            })?;
                            event.set("_ingest._value.size", converted)?;
                        }
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "convert")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "convert_remediation_kb_article_list_size_to_long",
                    )?;
                    event.remove("_ingest._value.size");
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
            },
        )?;
    }

    if event.has_value("aws_securityhub.finding.risk_level_id") {
        if let Some(val) = event.get("aws_securityhub.finding.risk_level_id") {
            let converted =
                convert_value(val, "string").map_err(|message| TransformError::ParseError {
                    path: "aws_securityhub.finding.risk_level_id".into(),
                    message,
                })?;
            event.set("aws_securityhub.finding.risk_level_id", converted)?;
        }
    }

    // on_failure: 2 handler(s)
    if let Err(err) = (|| -> Result<()> {
        if event.has_value("aws_securityhub.finding.risk_score") {
            if let Some(val) = event.get("aws_securityhub.finding.risk_score") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "aws_securityhub.finding.risk_score".into(),
                        message,
                    })?;
                event.set("aws_securityhub.finding.risk_score", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set(
            "_ingest.on_failure_processor_tag",
            "convert_finding_risk_score_to_long",
        )?;
        event.remove("aws_securityhub.finding.risk_score");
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

    if event.has_value("aws_securityhub.finding.severity_id") {
        if let Some(val) = event.get("aws_securityhub.finding.severity_id") {
            let converted =
                convert_value(val, "string").map_err(|message| TransformError::ParseError {
                    path: "aws_securityhub.finding.severity_id".into(),
                    message,
                })?;
            event.set("aws_securityhub.finding.severity_id", converted)?;
        }
    }

    let _cond = {
        event.has_value("aws_securityhub.finding.start_time_dt")
            && event.get_str("aws_securityhub.finding.start_time_dt") != Some("")
    };
    if _cond {
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if let Some(date_str) = event.get_as_string("aws_securityhub.finding.start_time_dt") {
                let parsed = parse_date_or_error(
                    "aws_securityhub.finding.start_time_dt",
                    &date_str,
                    &[
                        "ISO8601",
                        "UNIX_MS",
                        "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                    ],
                    None,
                    None,
                )?;
                event.set("aws_securityhub.finding.start_time_dt", parsed)?;
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "date")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "date_finding_start_time_dt",
            )?;
            event.remove("aws_securityhub.finding.start_time_dt");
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
        event.has_value("aws_securityhub.finding.start_time")
            && event.get_str("aws_securityhub.finding.start_time") != Some("")
    };
    if _cond {
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if let Some(date_str) = event.get_as_string("aws_securityhub.finding.start_time") {
                let parsed = parse_date_or_error(
                    "aws_securityhub.finding.start_time",
                    &date_str,
                    &["UNIX_MS"],
                    None,
                    None,
                )?;
                event.set("aws_securityhub.finding.start_time", parsed)?;
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "date")?;
            event.set("_ingest.on_failure_processor_tag", "date_start_time")?;
            event.remove("aws_securityhub.finding.start_time");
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

    if event.has_value("aws_securityhub.finding.status_id") {
        if let Some(val) = event.get("aws_securityhub.finding.status_id") {
            let converted =
                convert_value(val, "string").map_err(|message| TransformError::ParseError {
                    path: "aws_securityhub.finding.status_id".into(),
                    message,
                })?;
            event.set("aws_securityhub.finding.status_id", converted)?;
        }
    }

    let _cond = {
        event
            .get("aws_securityhub.finding.tickets")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.tickets", |event| {
            if event.has_value("_ingest._value.type_id") {
                if let Some(val) = event.get("_ingest._value.type_id") {
                    let converted = convert_value(val, "string").map_err(|message| {
                        TransformError::ParseError {
                            path: "_ingest._value.type_id".into(),
                            message,
                        }
                    })?;
                    event.set("_ingest._value.type_id", converted)?;
                }
            }
            Ok(())
        })?;
    }

    let _cond = {
        event
            .get("aws_securityhub.finding.tickets")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.tickets", |event| {
            if event.has_value("_ingest._value.status_id") {
                if let Some(val) = event.get("_ingest._value.status_id") {
                    let converted = convert_value(val, "string").map_err(|message| {
                        TransformError::ParseError {
                            path: "_ingest._value.status_id".into(),
                            message,
                        }
                    })?;
                    event.set("_ingest._value.status_id", converted)?;
                }
            }
            Ok(())
        })?;
    }

    let _cond = {
        event.has_value("aws_securityhub.finding.time_dt")
            && event.get_str("aws_securityhub.finding.time_dt") != Some("")
    };
    if _cond {
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if let Some(date_str) = event.get_as_string("aws_securityhub.finding.time_dt") {
                let parsed = parse_date_or_error(
                    "aws_securityhub.finding.time_dt",
                    &date_str,
                    &[
                        "ISO8601",
                        "UNIX_MS",
                        "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                    ],
                    None,
                    None,
                )?;
                event.set("aws_securityhub.finding.time_dt", parsed)?;
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "date")?;
            event.set("_ingest.on_failure_processor_tag", "date_finding_time_dt")?;
            event.remove("aws_securityhub.finding.time_dt");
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
        event.has_value("aws_securityhub.finding.time")
            && event.get_str("aws_securityhub.finding.time") != Some("")
    };
    if _cond {
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if let Some(date_str) = event.get_as_string("aws_securityhub.finding.time") {
                let parsed = parse_date_or_error(
                    "aws_securityhub.finding.time",
                    &date_str,
                    &["UNIX_MS"],
                    None,
                    None,
                )?;
                event.set("aws_securityhub.finding.time", parsed)?;
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "date")?;
            event.set("_ingest.on_failure_processor_tag", "date_finding_time")?;
            event.remove("aws_securityhub.finding.time");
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
        if event.has_value("aws_securityhub.finding.timezone_offset") {
            if let Some(val) = event.get("aws_securityhub.finding.timezone_offset") {
                let converted =
                    convert_value(val, "long").map_err(|message| TransformError::ParseError {
                        path: "aws_securityhub.finding.timezone_offset".into(),
                        message,
                    })?;
                event.set("aws_securityhub.finding.timezone_offset", converted)?;
            }
        }
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "convert")?;
        event.set(
            "_ingest.on_failure_processor_tag",
            "convert_finding_timezone_offset_to_long",
        )?;
        event.remove("aws_securityhub.finding.timezone_offset");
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

    if event.has_value("aws_securityhub.finding.type_uid") {
        if let Some(val) = event.get("aws_securityhub.finding.type_uid") {
            let converted =
                convert_value(val, "string").map_err(|message| TransformError::ParseError {
                    path: "aws_securityhub.finding.type_uid".into(),
                    message,
                })?;
            event.set("aws_securityhub.finding.type_uid", converted)?;
        }
    }

    let _cond = {
        event
            .get("aws_securityhub.finding.unmapped")
            .is_some_and(|v| v.is_string())
    };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            parse_json_field(
                event,
                "aws_securityhub.finding.unmapped",
                "aws_securityhub.finding.unmapped",
            )?;
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "json")?;
            event.rename(
                "aws_securityhub.finding.unmapped",
                "aws_securityhub.finding.unmapped.value",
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
        event.has_value("aws_securityhub.finding.unmapped")
            && !(event
                .get("aws_securityhub.finding.unmapped")
                .is_some_and(|v| v.is_object()))
    };
    if _cond {
        event.rename(
            "aws_securityhub.finding.unmapped",
            "aws_securityhub.finding.unmapped.value",
        )?;
    }

    if event.has_value("aws_securityhub.finding.vendor_attributes.severity_id") {
        if let Some(val) = event.get("aws_securityhub.finding.vendor_attributes.severity_id") {
            let converted =
                convert_value(val, "string").map_err(|message| TransformError::ParseError {
                    path: "aws_securityhub.finding.vendor_attributes.severity_id".into(),
                    message,
                })?;
            event.set(
                "aws_securityhub.finding.vendor_attributes.severity_id",
                converted,
            )?;
        }
    }

    if event.has_value("aws_securityhub.finding.verdict_id") {
        if let Some(val) = event.get("aws_securityhub.finding.verdict_id") {
            let converted =
                convert_value(val, "string").map_err(|message| TransformError::ParseError {
                    path: "aws_securityhub.finding.verdict_id".into(),
                    message,
                })?;
            event.set("aws_securityhub.finding.verdict_id", converted)?;
        }
    }

    let _cond = {
        event.has_value("aws_securityhub.finding.class_uid")
            && ["2002", "2003", "2004", "2006"].contains(
                &event
                    .get_str("aws_securityhub.finding.class_uid")
                    .unwrap_or(""),
            )
            && event.has_value("aws_securityhub.finding.actor")
    };
    if _cond {
        // Begin nested pipeline: "pipeline_object_actor"
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("aws_securityhub.finding.actor.idp.has_mfa") {
                if let Some(val) = event.get("aws_securityhub.finding.actor.idp.has_mfa") {
                    let converted = convert_value(val, "boolean").map_err(|message| {
                        TransformError::ParseError {
                            path: "aws_securityhub.finding.actor.idp.has_mfa".into(),
                            message,
                        }
                    })?;
                    event.set("aws_securityhub.finding.actor.idp.has_mfa", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_actor_idp_has_mfa_to_boolean",
            )?;
            event.remove("aws_securityhub.finding.actor.idp.has_mfa");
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
        if event.has_value("aws_securityhub.finding.actor.idp.state_id") {
            if let Some(val) = event.get("aws_securityhub.finding.actor.idp.state_id") {
                let converted =
                    convert_value(val, "string").map_err(|message| TransformError::ParseError {
                        path: "aws_securityhub.finding.actor.idp.state_id".into(),
                        message,
                    })?;
                event.set("aws_securityhub.finding.actor.idp.state_id", converted)?;
            }
        }
        if event.has_value("aws_securityhub.finding.actor.process.auid") {
            if let Some(val) = event.get("aws_securityhub.finding.actor.process.auid") {
                let converted =
                    convert_value(val, "string").map_err(|message| TransformError::ParseError {
                        path: "aws_securityhub.finding.actor.process.auid".into(),
                        message,
                    })?;
                event.set("aws_securityhub.finding.actor.process.auid", converted)?;
            }
        }
        if event.has_value("aws_securityhub.finding.actor.process.egid") {
            if let Some(val) = event.get("aws_securityhub.finding.actor.process.egid") {
                let converted =
                    convert_value(val, "string").map_err(|message| TransformError::ParseError {
                        path: "aws_securityhub.finding.actor.process.egid".into(),
                        message,
                    })?;
                event.set("aws_securityhub.finding.actor.process.egid", converted)?;
            }
        }
        if event.has_value("aws_securityhub.finding.actor.process.euid") {
            if let Some(val) = event.get("aws_securityhub.finding.actor.process.euid") {
                let converted =
                    convert_value(val, "string").map_err(|message| TransformError::ParseError {
                        path: "aws_securityhub.finding.actor.process.euid".into(),
                        message,
                    })?;
                event.set("aws_securityhub.finding.actor.process.euid", converted)?;
            }
        }
        let _cond = {
            event.has_value("aws_securityhub.finding.actor.process.created_time_dt")
                && event.get_str("aws_securityhub.finding.actor.process.created_time_dt")
                    != Some("")
        };
        if _cond {
            // on_failure: 2 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if let Some(date_str) =
                    event.get_as_string("aws_securityhub.finding.actor.process.created_time_dt")
                {
                    let parsed = parse_date_or_error(
                        "aws_securityhub.finding.actor.process.created_time_dt",
                        &date_str,
                        &[
                            "ISO8601",
                            "UNIX_MS",
                            "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                        ],
                        None,
                        None,
                    )?;
                    event.set(
                        "aws_securityhub.finding.actor.process.created_time_dt",
                        parsed,
                    )?;
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "date")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "date_actor_process_created_time_dt",
                )?;
                event.remove("aws_securityhub.finding.actor.process.created_time_dt");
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
            event.has_value("aws_securityhub.finding.actor.process.created_time")
                && event.get_str("aws_securityhub.finding.actor.process.created_time") != Some("")
        };
        if _cond {
            // on_failure: 2 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if let Some(date_str) =
                    event.get_as_string("aws_securityhub.finding.actor.process.created_time")
                {
                    let parsed = parse_date_or_error(
                        "aws_securityhub.finding.actor.process.created_time",
                        &date_str,
                        &["UNIX_MS"],
                        None,
                        None,
                    )?;
                    event.set("aws_securityhub.finding.actor.process.created_time", parsed)?;
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "date")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "date_actor_process_created_time",
                )?;
                event.remove("aws_securityhub.finding.actor.process.created_time");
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
        if event.has_value("aws_securityhub.finding.actor.process.integrity_id") {
            if let Some(val) = event.get("aws_securityhub.finding.actor.process.integrity_id") {
                let converted =
                    convert_value(val, "string").map_err(|message| TransformError::ParseError {
                        path: "aws_securityhub.finding.actor.process.integrity_id".into(),
                        message,
                    })?;
                event.set(
                    "aws_securityhub.finding.actor.process.integrity_id",
                    converted,
                )?;
            }
        }
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("aws_securityhub.finding.actor.process.namespace_pid") {
                if let Some(val) = event.get("aws_securityhub.finding.actor.process.namespace_pid")
                {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "aws_securityhub.finding.actor.process.namespace_pid".into(),
                            message,
                        }
                    })?;
                    event.set(
                        "aws_securityhub.finding.actor.process.namespace_pid",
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
                "convert_actor_process_namespace_pid_to_long",
            )?;
            event.remove("aws_securityhub.finding.actor.process.namespace_pid");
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
            if event.has_value("aws_securityhub.finding.actor.process.pid") {
                if let Some(val) = event.get("aws_securityhub.finding.actor.process.pid") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "aws_securityhub.finding.actor.process.pid".into(),
                            message,
                        }
                    })?;
                    event.set("aws_securityhub.finding.actor.process.pid", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_actor_process_pid_to_long",
            )?;
            event.remove("aws_securityhub.finding.actor.process.pid");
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
            event.has_value("aws_securityhub.finding.actor.process.terminated_time_dt")
                && event.get_str("aws_securityhub.finding.actor.process.terminated_time_dt")
                    != Some("")
        };
        if _cond {
            // on_failure: 2 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if let Some(date_str) =
                    event.get_as_string("aws_securityhub.finding.actor.process.terminated_time_dt")
                {
                    let parsed = parse_date_or_error(
                        "aws_securityhub.finding.actor.process.terminated_time_dt",
                        &date_str,
                        &[
                            "ISO8601",
                            "UNIX_MS",
                            "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                        ],
                        None,
                        None,
                    )?;
                    event.set(
                        "aws_securityhub.finding.actor.process.terminated_time_dt",
                        parsed,
                    )?;
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "date")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "date_actor_process_terminated_time_dt",
                )?;
                event.remove("aws_securityhub.finding.actor.process.terminated_time_dt");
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
            event.has_value("aws_securityhub.finding.actor.process.terminated_time")
                && event.get_str("aws_securityhub.finding.actor.process.terminated_time")
                    != Some("")
        };
        if _cond {
            // on_failure: 2 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if let Some(date_str) =
                    event.get_as_string("aws_securityhub.finding.actor.process.terminated_time")
                {
                    let parsed = parse_date_or_error(
                        "aws_securityhub.finding.actor.process.terminated_time",
                        &date_str,
                        &["UNIX_MS"],
                        None,
                        None,
                    )?;
                    event.set(
                        "aws_securityhub.finding.actor.process.terminated_time",
                        parsed,
                    )?;
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "date")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "date_actor_process_terminated_time",
                )?;
                event.remove("aws_securityhub.finding.actor.process.terminated_time");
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
        if event.has_value("aws_securityhub.finding.actor.process.tid") {
            if let Some(val) = event.get("aws_securityhub.finding.actor.process.tid") {
                let converted =
                    convert_value(val, "string").map_err(|message| TransformError::ParseError {
                        path: "aws_securityhub.finding.actor.process.tid".into(),
                        message,
                    })?;
                event.set("aws_securityhub.finding.actor.process.tid", converted)?;
            }
        }
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("aws_securityhub.finding.actor.session.count") {
                if let Some(val) = event.get("aws_securityhub.finding.actor.session.count") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "aws_securityhub.finding.actor.session.count".into(),
                            message,
                        }
                    })?;
                    event.set("aws_securityhub.finding.actor.session.count", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_actor_session_count_to_long",
            )?;
            event.remove("aws_securityhub.finding.actor.session.count");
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
            event.has_value("aws_securityhub.finding.actor.session.created_time_dt")
                && event.get_str("aws_securityhub.finding.actor.session.created_time_dt")
                    != Some("")
        };
        if _cond {
            // on_failure: 2 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if let Some(date_str) =
                    event.get_as_string("aws_securityhub.finding.actor.session.created_time_dt")
                {
                    let parsed = parse_date_or_error(
                        "aws_securityhub.finding.actor.session.created_time_dt",
                        &date_str,
                        &[
                            "ISO8601",
                            "UNIX_MS",
                            "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                        ],
                        None,
                        None,
                    )?;
                    event.set(
                        "aws_securityhub.finding.actor.session.created_time_dt",
                        parsed,
                    )?;
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "date")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "date_actor_session_created_time_dt",
                )?;
                event.remove("aws_securityhub.finding.actor.session.created_time_dt");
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
            event.has_value("aws_securityhub.finding.actor.session.created_time")
                && event.get_str("aws_securityhub.finding.actor.session.created_time") != Some("")
        };
        if _cond {
            // on_failure: 2 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if let Some(date_str) =
                    event.get_as_string("aws_securityhub.finding.actor.session.created_time")
                {
                    let parsed = parse_date_or_error(
                        "aws_securityhub.finding.actor.session.created_time",
                        &date_str,
                        &["UNIX_MS"],
                        None,
                        None,
                    )?;
                    event.set("aws_securityhub.finding.actor.session.created_time", parsed)?;
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "date")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "date_actor_session_created_time",
                )?;
                event.remove("aws_securityhub.finding.actor.session.created_time");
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
            event.has_value("aws_securityhub.finding.actor.session.expiration_time_dt")
                && event.get_str("aws_securityhub.finding.actor.session.expiration_time_dt")
                    != Some("")
        };
        if _cond {
            // on_failure: 2 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if let Some(date_str) =
                    event.get_as_string("aws_securityhub.finding.actor.session.expiration_time_dt")
                {
                    let parsed = parse_date_or_error(
                        "aws_securityhub.finding.actor.session.expiration_time_dt",
                        &date_str,
                        &[
                            "ISO8601",
                            "UNIX_MS",
                            "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                        ],
                        None,
                        None,
                    )?;
                    event.set(
                        "aws_securityhub.finding.actor.session.expiration_time_dt",
                        parsed,
                    )?;
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "date")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "date_actor_session_expiration_time_dt",
                )?;
                event.remove("aws_securityhub.finding.actor.session.expiration_time_dt");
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
            event.has_value("aws_securityhub.finding.actor.session.expiration_time")
                && event.get_str("aws_securityhub.finding.actor.session.expiration_time")
                    != Some("")
        };
        if _cond {
            // on_failure: 2 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if let Some(date_str) =
                    event.get_as_string("aws_securityhub.finding.actor.session.expiration_time")
                {
                    let parsed = parse_date_or_error(
                        "aws_securityhub.finding.actor.session.expiration_time",
                        &date_str,
                        &["UNIX_MS"],
                        None,
                        None,
                    )?;
                    event.set(
                        "aws_securityhub.finding.actor.session.expiration_time",
                        parsed,
                    )?;
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "date")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "date_actor_session_expiration_time",
                )?;
                event.remove("aws_securityhub.finding.actor.session.expiration_time");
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
            if event.has_value("aws_securityhub.finding.actor.session.is_mfa") {
                if let Some(val) = event.get("aws_securityhub.finding.actor.session.is_mfa") {
                    let converted = convert_value(val, "boolean").map_err(|message| {
                        TransformError::ParseError {
                            path: "aws_securityhub.finding.actor.session.is_mfa".into(),
                            message,
                        }
                    })?;
                    event.set("aws_securityhub.finding.actor.session.is_mfa", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_actor_session_is_mfa_to_boolean",
            )?;
            event.remove("aws_securityhub.finding.actor.session.is_mfa");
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
            if event.has_value("aws_securityhub.finding.actor.session.is_remote") {
                if let Some(val) = event.get("aws_securityhub.finding.actor.session.is_remote") {
                    let converted = convert_value(val, "boolean").map_err(|message| {
                        TransformError::ParseError {
                            path: "aws_securityhub.finding.actor.session.is_remote".into(),
                            message,
                        }
                    })?;
                    event.set("aws_securityhub.finding.actor.session.is_remote", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_actor_session_is_remote_to_boolean",
            )?;
            event.remove("aws_securityhub.finding.actor.session.is_remote");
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
            if event.has_value("aws_securityhub.finding.actor.session.is_vpn") {
                if let Some(val) = event.get("aws_securityhub.finding.actor.session.is_vpn") {
                    let converted = convert_value(val, "boolean").map_err(|message| {
                        TransformError::ParseError {
                            path: "aws_securityhub.finding.actor.session.is_vpn".into(),
                            message,
                        }
                    })?;
                    event.set("aws_securityhub.finding.actor.session.is_vpn", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_actor_session_is_vpn_to_boolean",
            )?;
            event.remove("aws_securityhub.finding.actor.session.is_vpn");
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
            if event.has_value("aws_securityhub.finding.actor.user.has_mfa") {
                if let Some(val) = event.get("aws_securityhub.finding.actor.user.has_mfa") {
                    let converted = convert_value(val, "boolean").map_err(|message| {
                        TransformError::ParseError {
                            path: "aws_securityhub.finding.actor.user.has_mfa".into(),
                            message,
                        }
                    })?;
                    event.set("aws_securityhub.finding.actor.user.has_mfa", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_actor_user_has_mfa_to_boolean",
            )?;
            event.remove("aws_securityhub.finding.actor.user.has_mfa");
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
        if event.has_value("aws_securityhub.finding.actor.user.risk_level_id") {
            if let Some(val) = event.get("aws_securityhub.finding.actor.user.risk_level_id") {
                let converted =
                    convert_value(val, "string").map_err(|message| TransformError::ParseError {
                        path: "aws_securityhub.finding.actor.user.risk_level_id".into(),
                        message,
                    })?;
                event.set(
                    "aws_securityhub.finding.actor.user.risk_level_id",
                    converted,
                )?;
            }
        }
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("aws_securityhub.finding.actor.user.risk_score") {
                if let Some(val) = event.get("aws_securityhub.finding.actor.user.risk_score") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "aws_securityhub.finding.actor.user.risk_score".into(),
                            message,
                        }
                    })?;
                    event.set("aws_securityhub.finding.actor.user.risk_score", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_actor_user_risk_score_to_long",
            )?;
            event.remove("aws_securityhub.finding.actor.user.risk_score");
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
        if event.has_value("aws_securityhub.finding.actor.user.type_id") {
            if let Some(val) = event.get("aws_securityhub.finding.actor.user.type_id") {
                let converted =
                    convert_value(val, "string").map_err(|message| TransformError::ParseError {
                        path: "aws_securityhub.finding.actor.user.type_id".into(),
                        message,
                    })?;
                event.set("aws_securityhub.finding.actor.user.type_id", converted)?;
            }
        }
        // End nested pipeline: "pipeline_object_actor"
    }

    let _cond = {
        event.has_value("aws_securityhub.finding.class_uid")
            && ["2002", "2003", "2004", "2006"].contains(
                &event
                    .get_str("aws_securityhub.finding.class_uid")
                    .unwrap_or(""),
            )
            && event
                .get("aws_securityhub.finding.attacks")
                .is_some_and(|v| v.is_array())
    };
    if _cond {
        // Begin nested pipeline: "pipeline_object_attack"
        let _cond = {
            event
                .get("aws_securityhub.finding.attacks")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.attacks", |event| {
                event.append_unique(
                    "threat.tactic.id",
                    json!(
                        event
                            .get("_ingest._value.tactic.uid")
                            .map_or_else(String::new, template_to_string)
                    ),
                )?;
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.attacks")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.attacks", |event| {
                event.append_unique(
                    "threat.tactic.name",
                    json!(
                        event
                            .get("_ingest._value.tactic.name")
                            .map_or_else(String::new, template_to_string)
                    ),
                )?;
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.attacks")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.attacks", |event| {
                event.append_unique(
                    "threat.tactic.reference",
                    json!(
                        event
                            .get("_ingest._value.tactic.src_url")
                            .map_or_else(String::new, template_to_string)
                    ),
                )?;
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.attacks")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.attacks", |event| {
                event.append_unique(
                    "threat.technique.id",
                    json!(
                        event
                            .get("_ingest._value.technique.uid")
                            .map_or_else(String::new, template_to_string)
                    ),
                )?;
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.attacks")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.attacks", |event| {
                event.append_unique(
                    "threat.technique.name",
                    json!(
                        event
                            .get("_ingest._value.technique.name")
                            .map_or_else(String::new, template_to_string)
                    ),
                )?;
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.attacks")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.attacks", |event| {
                event.append_unique(
                    "threat.technique.reference",
                    json!(
                        event
                            .get("_ingest._value.technique.src_url")
                            .map_or_else(String::new, template_to_string)
                    ),
                )?;
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.attacks")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.attacks", |event| {
                event.append_unique(
                    "threat.technique.subtechnique.id",
                    json!(
                        event
                            .get("_ingest._value.sub_technique.uid")
                            .map_or_else(String::new, template_to_string)
                    ),
                )?;
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.attacks")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.attacks", |event| {
                event.append_unique(
                    "threat.technique.subtechnique.name",
                    json!(
                        event
                            .get("_ingest._value.sub_technique.name")
                            .map_or_else(String::new, template_to_string)
                    ),
                )?;
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.attacks")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.attacks", |event| {
                event.append_unique(
                    "threat.technique.subtechnique.reference",
                    json!(
                        event
                            .get("_ingest._value.sub_technique.src_url")
                            .map_or_else(String::new, template_to_string)
                    ),
                )?;
                Ok(())
            })?;
        }
        // End nested pipeline: "pipeline_object_attack"
    }

    *ran_to_end = true;
    Ok(TransformResult::Continue)
}

fn steps_5(event: &mut dfe_runtime::Event, ran_to_end: &mut bool) -> Result<TransformResult> {
    let _cond = {
        event.has_value("aws_securityhub.finding.class_uid")
            && ["2002", "2003", "2004", "2006"].contains(
                &event
                    .get_str("aws_securityhub.finding.class_uid")
                    .unwrap_or(""),
            )
            && event.has_value("aws_securityhub.finding.device")
    };
    if _cond {
        // Begin nested pipeline: "pipeline_object_device"
        let _cond = {
            event
                .get("aws_securityhub.finding.device.agent_list")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(
                event,
                "aws_securityhub.finding.device.agent_list",
                |event| {
                    if event.has_value("_ingest._value.type_id") {
                        if let Some(val) = event.get("_ingest._value.type_id") {
                            let converted = convert_value(val, "string").map_err(|message| {
                                TransformError::ParseError {
                                    path: "_ingest._value.type_id".into(),
                                    message,
                                }
                            })?;
                            event.set("_ingest._value.type_id", converted)?;
                        }
                    }
                    Ok(())
                },
            )?;
        }
        let _cond = {
            event.has_value("aws_securityhub.finding.device.boot_time_dt")
                && event.get_str("aws_securityhub.finding.device.boot_time_dt") != Some("")
        };
        if _cond {
            // on_failure: 2 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if let Some(date_str) =
                    event.get_as_string("aws_securityhub.finding.device.boot_time_dt")
                {
                    let parsed = parse_date_or_error(
                        "aws_securityhub.finding.device.boot_time_dt",
                        &date_str,
                        &[
                            "ISO8601",
                            "UNIX_MS",
                            "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                        ],
                        None,
                        None,
                    )?;
                    event.set("aws_securityhub.finding.device.boot_time_dt", parsed)?;
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "date")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "date_device_boot_time_dt",
                )?;
                event.remove("aws_securityhub.finding.device.boot_time_dt");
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
            event.has_value("aws_securityhub.finding.device.boot_time")
                && event.get_str("aws_securityhub.finding.device.boot_time") != Some("")
        };
        if _cond {
            // on_failure: 2 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if let Some(date_str) =
                    event.get_as_string("aws_securityhub.finding.device.boot_time")
                {
                    let parsed = parse_date_or_error(
                        "aws_securityhub.finding.device.boot_time",
                        &date_str,
                        &["UNIX_MS"],
                        None,
                        None,
                    )?;
                    event.set("aws_securityhub.finding.device.boot_time", parsed)?;
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "date")?;
                event.set("_ingest.on_failure_processor_tag", "date_device_boot_time")?;
                event.remove("aws_securityhub.finding.device.boot_time");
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
            if event.has_value("aws_securityhub.finding.device.container.size") {
                if let Some(val) = event.get("aws_securityhub.finding.device.container.size") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "aws_securityhub.finding.device.container.size".into(),
                            message,
                        }
                    })?;
                    event.set("aws_securityhub.finding.device.container.size", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_finding_device_container_size_to_long",
            )?;
            event.remove("aws_securityhub.finding.device.container.size");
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
        let _cond = {
            event.has_value("aws_securityhub.finding.device.created_time_dt")
                && event.get_str("aws_securityhub.finding.device.created_time_dt") != Some("")
        };
        if _cond {
            // on_failure: 2 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if let Some(date_str) =
                    event.get_as_string("aws_securityhub.finding.device.created_time_dt")
                {
                    let parsed = parse_date_or_error(
                        "aws_securityhub.finding.device.created_time_dt",
                        &date_str,
                        &[
                            "ISO8601",
                            "UNIX_MS",
                            "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                        ],
                        None,
                        None,
                    )?;
                    event.set("aws_securityhub.finding.device.created_time_dt", parsed)?;
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "date")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "date_device_created_time_dt",
                )?;
                event.remove("aws_securityhub.finding.device.created_time_dt");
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
            event.has_value("aws_securityhub.finding.device.created_time")
                && event.get_str("aws_securityhub.finding.device.created_time") != Some("")
        };
        if _cond {
            // on_failure: 2 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if let Some(date_str) =
                    event.get_as_string("aws_securityhub.finding.device.created_time")
                {
                    let parsed = parse_date_or_error(
                        "aws_securityhub.finding.device.created_time",
                        &date_str,
                        &["UNIX_MS"],
                        None,
                        None,
                    )?;
                    event.set("aws_securityhub.finding.device.created_time", parsed)?;
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "date")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "date_device_created_time",
                )?;
                event.remove("aws_securityhub.finding.device.created_time");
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
            event.has_value("aws_securityhub.finding.device.first_seen_time_dt")
                && event.get_str("aws_securityhub.finding.device.first_seen_time_dt") != Some("")
        };
        if _cond {
            // on_failure: 2 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if let Some(date_str) =
                    event.get_as_string("aws_securityhub.finding.device.first_seen_time_dt")
                {
                    let parsed = parse_date_or_error(
                        "aws_securityhub.finding.device.first_seen_time_dt",
                        &date_str,
                        &[
                            "ISO8601",
                            "UNIX_MS",
                            "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                        ],
                        None,
                        None,
                    )?;
                    event.set("aws_securityhub.finding.device.first_seen_time_dt", parsed)?;
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "date")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "date_device_first_seen_time_dt",
                )?;
                event.remove("aws_securityhub.finding.device.first_seen_time_dt");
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
            event.has_value("aws_securityhub.finding.device.first_seen_time")
                && event.get_str("aws_securityhub.finding.device.first_seen_time") != Some("")
        };
        if _cond {
            // on_failure: 2 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if let Some(date_str) =
                    event.get_as_string("aws_securityhub.finding.device.first_seen_time")
                {
                    let parsed = parse_date_or_error(
                        "aws_securityhub.finding.device.first_seen_time",
                        &date_str,
                        &["UNIX_MS"],
                        None,
                        None,
                    )?;
                    event.set("aws_securityhub.finding.device.first_seen_time", parsed)?;
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "date")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "date_device_first_seen_time",
                )?;
                event.remove("aws_securityhub.finding.device.first_seen_time");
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
        if event.has_value("aws_securityhub.finding.device.hw_info.cpu_architecture_id") {
            if let Some(val) =
                event.get("aws_securityhub.finding.device.hw_info.cpu_architecture_id")
            {
                let converted =
                    convert_value(val, "string").map_err(|message| TransformError::ParseError {
                        path: "aws_securityhub.finding.device.hw_info.cpu_architecture_id".into(),
                        message,
                    })?;
                event.set(
                    "aws_securityhub.finding.device.hw_info.cpu_architecture_id",
                    converted,
                )?;
            }
        }
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("aws_securityhub.finding.device.hw_info.cpu_bits") {
                if let Some(val) = event.get("aws_securityhub.finding.device.hw_info.cpu_bits") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "aws_securityhub.finding.device.hw_info.cpu_bits".into(),
                            message,
                        }
                    })?;
                    event.set("aws_securityhub.finding.device.hw_info.cpu_bits", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_device_hw_info_cpu_bits_to_long",
            )?;
            event.remove("aws_securityhub.finding.device.hw_info.cpu_bits");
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
            if event.has_value("aws_securityhub.finding.device.hw_info.cpu_cores") {
                if let Some(val) = event.get("aws_securityhub.finding.device.hw_info.cpu_cores") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "aws_securityhub.finding.device.hw_info.cpu_cores".into(),
                            message,
                        }
                    })?;
                    event.set(
                        "aws_securityhub.finding.device.hw_info.cpu_cores",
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
                "convert_device_hw_info_cpu_cores_to_long",
            )?;
            event.remove("aws_securityhub.finding.device.hw_info.cpu_cores");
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
            if event.has_value("aws_securityhub.finding.device.hw_info.cpu_count") {
                if let Some(val) = event.get("aws_securityhub.finding.device.hw_info.cpu_count") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "aws_securityhub.finding.device.hw_info.cpu_count".into(),
                            message,
                        }
                    })?;
                    event.set(
                        "aws_securityhub.finding.device.hw_info.cpu_count",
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
                "convert_device_hw_info_cpu_count_to_long",
            )?;
            event.remove("aws_securityhub.finding.device.hw_info.cpu_count");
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
            if event.has_value("aws_securityhub.finding.device.hw_info.cpu_speed") {
                if let Some(val) = event.get("aws_securityhub.finding.device.hw_info.cpu_speed") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "aws_securityhub.finding.device.hw_info.cpu_speed".into(),
                            message,
                        }
                    })?;
                    event.set(
                        "aws_securityhub.finding.device.hw_info.cpu_speed",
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
                "convert_device_hw_info_cpu_speed_to_long",
            )?;
            event.remove("aws_securityhub.finding.device.hw_info.cpu_speed");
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
            if event.has_value("aws_securityhub.finding.device.hw_info.ram_size") {
                if let Some(val) = event.get("aws_securityhub.finding.device.hw_info.ram_size") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "aws_securityhub.finding.device.hw_info.ram_size".into(),
                            message,
                        }
                    })?;
                    event.set("aws_securityhub.finding.device.hw_info.ram_size", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_device_hw_info_ram_size_to_long",
            )?;
            event.remove("aws_securityhub.finding.device.hw_info.ram_size");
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
            event.get_str("aws_securityhub.finding.device.ip") == Some("")
                || event.get_str("aws_securityhub.finding.device.ip") == Some("-")
        };
        if _cond {
            event.remove("aws_securityhub.finding.device.ip");
        }
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("aws_securityhub.finding.device.ip") {
                if let Some(val) = event.get("aws_securityhub.finding.device.ip") {
                    let converted =
                        convert_value(val, "ip").map_err(|message| TransformError::ParseError {
                            path: "aws_securityhub.finding.device.ip".into(),
                            message,
                        })?;
                    event.set("aws_securityhub.finding.device.ip", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_device_ip_to_ip",
            )?;
            event.remove("aws_securityhub.finding.device.ip");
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
            if event.has_value("aws_securityhub.finding.device.is_backed_up") {
                if let Some(val) = event.get("aws_securityhub.finding.device.is_backed_up") {
                    let converted = convert_value(val, "boolean").map_err(|message| {
                        TransformError::ParseError {
                            path: "aws_securityhub.finding.device.is_backed_up".into(),
                            message,
                        }
                    })?;
                    event.set("aws_securityhub.finding.device.is_backed_up", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_device_is_backed_up_to_boolean",
            )?;
            event.remove("aws_securityhub.finding.device.is_backed_up");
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
            if event.has_value("aws_securityhub.finding.device.is_compliant") {
                if let Some(val) = event.get("aws_securityhub.finding.device.is_compliant") {
                    let converted = convert_value(val, "boolean").map_err(|message| {
                        TransformError::ParseError {
                            path: "aws_securityhub.finding.device.is_compliant".into(),
                            message,
                        }
                    })?;
                    event.set("aws_securityhub.finding.device.is_compliant", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_device_is_compliant_to_boolean",
            )?;
            event.remove("aws_securityhub.finding.device.is_compliant");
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
            if event.has_value("aws_securityhub.finding.device.is_managed") {
                if let Some(val) = event.get("aws_securityhub.finding.device.is_managed") {
                    let converted = convert_value(val, "boolean").map_err(|message| {
                        TransformError::ParseError {
                            path: "aws_securityhub.finding.device.is_managed".into(),
                            message,
                        }
                    })?;
                    event.set("aws_securityhub.finding.device.is_managed", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_device_is_managed_to_boolean",
            )?;
            event.remove("aws_securityhub.finding.device.is_managed");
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
            if event.has_value("aws_securityhub.finding.device.is_mobile_account_active") {
                if let Some(val) =
                    event.get("aws_securityhub.finding.device.is_mobile_account_active")
                {
                    let converted = convert_value(val, "boolean").map_err(|message| {
                        TransformError::ParseError {
                            path: "aws_securityhub.finding.device.is_mobile_account_active".into(),
                            message,
                        }
                    })?;
                    event.set(
                        "aws_securityhub.finding.device.is_mobile_account_active",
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
                "convert_device_is_mobile_account_active_to_boolean",
            )?;
            event.remove("aws_securityhub.finding.device.is_mobile_account_active");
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
            if event.has_value("aws_securityhub.finding.device.is_personal") {
                if let Some(val) = event.get("aws_securityhub.finding.device.is_personal") {
                    let converted = convert_value(val, "boolean").map_err(|message| {
                        TransformError::ParseError {
                            path: "aws_securityhub.finding.device.is_personal".into(),
                            message,
                        }
                    })?;
                    event.set("aws_securityhub.finding.device.is_personal", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_device_is_personal_to_boolean",
            )?;
            event.remove("aws_securityhub.finding.device.is_personal");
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
            if event.has_value("aws_securityhub.finding.device.is_shared") {
                if let Some(val) = event.get("aws_securityhub.finding.device.is_shared") {
                    let converted = convert_value(val, "boolean").map_err(|message| {
                        TransformError::ParseError {
                            path: "aws_securityhub.finding.device.is_shared".into(),
                            message,
                        }
                    })?;
                    event.set("aws_securityhub.finding.device.is_shared", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_device_is_shared_to_boolean",
            )?;
            event.remove("aws_securityhub.finding.device.is_shared");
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
            if event.has_value("aws_securityhub.finding.device.is_supervised") {
                if let Some(val) = event.get("aws_securityhub.finding.device.is_supervised") {
                    let converted = convert_value(val, "boolean").map_err(|message| {
                        TransformError::ParseError {
                            path: "aws_securityhub.finding.device.is_supervised".into(),
                            message,
                        }
                    })?;
                    event.set("aws_securityhub.finding.device.is_supervised", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_device_is_supervised_to_boolean",
            )?;
            event.remove("aws_securityhub.finding.device.is_supervised");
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
            if event.has_value("aws_securityhub.finding.device.is_trusted") {
                if let Some(val) = event.get("aws_securityhub.finding.device.is_trusted") {
                    let converted = convert_value(val, "boolean").map_err(|message| {
                        TransformError::ParseError {
                            path: "aws_securityhub.finding.device.is_trusted".into(),
                            message,
                        }
                    })?;
                    event.set("aws_securityhub.finding.device.is_trusted", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_device_is_trusted_to_boolean",
            )?;
            event.remove("aws_securityhub.finding.device.is_trusted");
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
            event.has_value("aws_securityhub.finding.device.last_seen_time_dt")
                && event.get_str("aws_securityhub.finding.device.last_seen_time_dt") != Some("")
        };
        if _cond {
            // on_failure: 2 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if let Some(date_str) =
                    event.get_as_string("aws_securityhub.finding.device.last_seen_time_dt")
                {
                    let parsed = parse_date_or_error(
                        "aws_securityhub.finding.device.last_seen_time_dt",
                        &date_str,
                        &[
                            "ISO8601",
                            "UNIX_MS",
                            "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                        ],
                        None,
                        None,
                    )?;
                    event.set("aws_securityhub.finding.device.last_seen_time_dt", parsed)?;
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "date")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "date_device_last_seen_time_dt",
                )?;
                event.remove("aws_securityhub.finding.device.last_seen_time_dt");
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
            event.has_value("aws_securityhub.finding.device.last_seen_time")
                && event.get_str("aws_securityhub.finding.device.last_seen_time") != Some("")
        };
        if _cond {
            // on_failure: 2 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if let Some(date_str) =
                    event.get_as_string("aws_securityhub.finding.device.last_seen_time")
                {
                    let parsed = parse_date_or_error(
                        "aws_securityhub.finding.device.last_seen_time",
                        &date_str,
                        &["UNIX_MS"],
                        None,
                        None,
                    )?;
                    event.set("aws_securityhub.finding.device.last_seen_time", parsed)?;
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "date")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "date_device_last_seen_time",
                )?;
                event.remove("aws_securityhub.finding.device.last_seen_time");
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
            if event.has_value("aws_securityhub.finding.device.location.is_on_premises") {
                if let Some(val) =
                    event.get("aws_securityhub.finding.device.location.is_on_premises")
                {
                    let converted = convert_value(val, "boolean").map_err(|message| {
                        TransformError::ParseError {
                            path: "aws_securityhub.finding.device.location.is_on_premises".into(),
                            message,
                        }
                    })?;
                    event.set(
                        "aws_securityhub.finding.device.location.is_on_premises",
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
                "convert_device_location_is_on_premises_to_boolean",
            )?;
            event.remove("aws_securityhub.finding.device.location.is_on_premises");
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
            if event.has_value("aws_securityhub.finding.device.location.lat") {
                if let Some(val) = event.get("aws_securityhub.finding.device.location.lat") {
                    let converted = convert_value(val, "double").map_err(|message| {
                        TransformError::ParseError {
                            path: "aws_securityhub.finding.device.location.lat".into(),
                            message,
                        }
                    })?;
                    event.set("aws_securityhub.finding.device.location.lat", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_device_location_lat_to_double",
            )?;
            event.remove("aws_securityhub.finding.device.location.lat");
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
            if event.has_value("aws_securityhub.finding.device.location.long") {
                if let Some(val) = event.get("aws_securityhub.finding.device.location.long") {
                    let converted = convert_value(val, "double").map_err(|message| {
                        TransformError::ParseError {
                            path: "aws_securityhub.finding.device.location.long".into(),
                            message,
                        }
                    })?;
                    event.set("aws_securityhub.finding.device.location.long", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_device_location_long_to_double",
            )?;
            event.remove("aws_securityhub.finding.device.location.long");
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
            .get("aws_securityhub.finding.device.location.lat")
            .filter(|v| !painless_is_empty_value(v))
            .cloned()
        {
            event.set("aws_securityhub.finding.device.location.value.lat", v)?;
        }
        if let Some(v) = event
            .get("aws_securityhub.finding.device.location.long")
            .filter(|v| !painless_is_empty_value(v))
            .cloned()
        {
            event.set("aws_securityhub.finding.device.location.value.lon", v)?;
        }
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("aws_securityhub.finding.device.mac") {
                gsub_field(
                    event,
                    "aws_securityhub.finding.device.mac",
                    "aws_securityhub.finding.device.mac",
                    cached_regex!("[:.]"),
                    "-",
                )?;
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "gsub")?;
            event.set("_ingest.on_failure_processor_tag", "gsub_device_mac")?;
            event.remove("aws_securityhub.finding.device.mac");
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
        let _cond = { event.get_str("aws_securityhub.finding.device.mac") != Some("") };
        if _cond {
            // on_failure: 2 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if event.has_value("aws_securityhub.finding.device.mac") {
                    map_strings(
                        event,
                        "aws_securityhub.finding.device.mac",
                        "aws_securityhub.finding.device.mac",
                        str::to_uppercase,
                    )?;
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "uppercase")?;
                event.set("_ingest.on_failure_processor_tag", "uppercase_device_mac")?;
                event.remove("aws_securityhub.finding.device.mac");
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
            event.has_value("aws_securityhub.finding.device.modified_time_dt")
                && event.get_str("aws_securityhub.finding.device.modified_time_dt") != Some("")
        };
        if _cond {
            // on_failure: 2 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if let Some(date_str) =
                    event.get_as_string("aws_securityhub.finding.device.modified_time_dt")
                {
                    let parsed = parse_date_or_error(
                        "aws_securityhub.finding.device.modified_time_dt",
                        &date_str,
                        &[
                            "ISO8601",
                            "UNIX_MS",
                            "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                        ],
                        None,
                        None,
                    )?;
                    event.set("aws_securityhub.finding.device.modified_time_dt", parsed)?;
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "date")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "date_device_modified_time_dt",
                )?;
                event.remove("aws_securityhub.finding.device.modified_time_dt");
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
            event.has_value("aws_securityhub.finding.device.modified_time")
                && event.get_str("aws_securityhub.finding.device.modified_time") != Some("")
        };
        if _cond {
            // on_failure: 2 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if let Some(date_str) =
                    event.get_as_string("aws_securityhub.finding.device.modified_time")
                {
                    let parsed = parse_date_or_error(
                        "aws_securityhub.finding.device.modified_time",
                        &date_str,
                        &["UNIX_MS"],
                        None,
                        None,
                    )?;
                    event.set("aws_securityhub.finding.device.modified_time", parsed)?;
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "date")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "date_device_modified_time",
                )?;
                event.remove("aws_securityhub.finding.device.modified_time");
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
            if event.has_value("aws_securityhub.finding.device.namespace_pid") {
                if let Some(val) = event.get("aws_securityhub.finding.device.namespace_pid") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "aws_securityhub.finding.device.namespace_pid".into(),
                            message,
                        }
                    })?;
                    event.set("aws_securityhub.finding.device.namespace_pid", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_device_namespace_pid_to_long",
            )?;
            event.remove("aws_securityhub.finding.device.namespace_pid");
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
            event
                .get("aws_securityhub.finding.device.network_interfaces")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(
                event,
                "aws_securityhub.finding.device.network_interfaces",
                |event| {
                    // on_failure: 2 handler(s)
                    if let Err(err) = (|| -> Result<()> {
                        if event.has_value("_ingest._value.ip") {
                            if let Some(val) = event.get("_ingest._value.ip") {
                                let converted = convert_value(val, "ip").map_err(|message| {
                                    TransformError::ParseError {
                                        path: "_ingest._value.ip".into(),
                                        message,
                                    }
                                })?;
                                event.set("_ingest._value.ip", converted)?;
                            }
                        }
                        Ok(())
                    })() {
                        event.set("_ingest.on_failure_message", err.to_string())?;
                        event.set("_ingest.on_failure_processor_type", "convert")?;
                        event.set(
                            "_ingest.on_failure_processor_tag",
                            "convert_device_network_interfaces_ip_to_ip",
                        )?;
                        event.remove("_ingest._value.ip");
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
                },
            )?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.device.network_interfaces")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(
                event,
                "aws_securityhub.finding.device.network_interfaces",
                |event| {
                    // on_failure: 2 handler(s)
                    if let Err(err) = (|| -> Result<()> {
                        if event.has_value("_ingest._value.mac") {
                            gsub_field(
                                event,
                                "_ingest._value.mac",
                                "_ingest._value.mac",
                                cached_regex!("[:.]"),
                                "-",
                            )?;
                        }
                        Ok(())
                    })() {
                        event.set("_ingest.on_failure_message", err.to_string())?;
                        event.set("_ingest.on_failure_processor_type", "gsub")?;
                        event.set(
                            "_ingest.on_failure_processor_tag",
                            "gsub_device_network_interfaces_mac",
                        )?;
                        event.remove("_ingest._value.mac");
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
                },
            )?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.device.network_interfaces")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(
                event,
                "aws_securityhub.finding.device.network_interfaces",
                |event| {
                    // on_failure: 2 handler(s)
                    if let Err(err) = (|| -> Result<()> {
                        if event.has_value("_ingest._value.mac") {
                            map_strings(
                                event,
                                "_ingest._value.mac",
                                "_ingest._value.mac",
                                str::to_uppercase,
                            )?;
                        }
                        Ok(())
                    })() {
                        event.set("_ingest.on_failure_message", err.to_string())?;
                        event.set("_ingest.on_failure_processor_type", "uppercase")?;
                        event.set(
                            "_ingest.on_failure_processor_tag",
                            "uppercase_device_network_interfaces_mac",
                        )?;
                        event.remove("_ingest._value.mac");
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
                },
            )?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.device.network_interfaces")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(
                event,
                "aws_securityhub.finding.device.network_interfaces",
                |event| {
                    if event.has_value("_ingest._value.type_id") {
                        if let Some(val) = event.get("_ingest._value.type_id") {
                            let converted = convert_value(val, "string").map_err(|message| {
                                TransformError::ParseError {
                                    path: "_ingest._value.type_id".into(),
                                    message,
                                }
                            })?;
                            event.set("_ingest._value.type_id", converted)?;
                        }
                    }
                    Ok(())
                },
            )?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.device.network_interfaces")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(
                event,
                "aws_securityhub.finding.device.network_interfaces",
                |event| {
                    // on_failure: 2 handler(s)
                    if let Err(err) = (|| -> Result<()> {
                        if event.has_value("_ingest._value.subnet_prefix") {
                            if let Some(val) = event.get("_ingest._value.subnet_prefix") {
                                let converted = convert_value(val, "long").map_err(|message| {
                                    TransformError::ParseError {
                                        path: "_ingest._value.subnet_prefix".into(),
                                        message,
                                    }
                                })?;
                                event.set("_ingest._value.subnet_prefix", converted)?;
                            }
                        }
                        Ok(())
                    })() {
                        event.set("_ingest.on_failure_message", err.to_string())?;
                        event.set("_ingest.on_failure_processor_type", "convert")?;
                        event.set(
                            "_ingest.on_failure_processor_tag",
                            "convert_device_network_interfaces_subnet_prefix_to_long",
                        )?;
                        event.remove("_ingest._value.subnet_prefix");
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
                },
            )?;
        }
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("aws_securityhub.finding.device.os.cpu_bits") {
                if let Some(val) = event.get("aws_securityhub.finding.device.os.cpu_bits") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "aws_securityhub.finding.device.os.cpu_bits".into(),
                            message,
                        }
                    })?;
                    event.set("aws_securityhub.finding.device.os.cpu_bits", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_device_os_cpu_bits_to_long",
            )?;
            event.remove("aws_securityhub.finding.device.os.cpu_bits");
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
        if event.has_value("aws_securityhub.finding.device.os.sp_ver") {
            if let Some(val) = event.get("aws_securityhub.finding.device.os.sp_ver") {
                let converted =
                    convert_value(val, "string").map_err(|message| TransformError::ParseError {
                        path: "aws_securityhub.finding.device.os.sp_ver".into(),
                        message,
                    })?;
                event.set("aws_securityhub.finding.device.os.sp_ver", converted)?;
            }
        }
        if event.has_value("aws_securityhub.finding.device.os.type_id") {
            if let Some(val) = event.get("aws_securityhub.finding.device.os.type_id") {
                let converted =
                    convert_value(val, "string").map_err(|message| TransformError::ParseError {
                        path: "aws_securityhub.finding.device.os.type_id".into(),
                        message,
                    })?;
                event.set("aws_securityhub.finding.device.os.type_id", converted)?;
            }
        }
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("aws_securityhub.finding.device.owner.has_mfa") {
                if let Some(val) = event.get("aws_securityhub.finding.device.owner.has_mfa") {
                    let converted = convert_value(val, "boolean").map_err(|message| {
                        TransformError::ParseError {
                            path: "aws_securityhub.finding.device.owner.has_mfa".into(),
                            message,
                        }
                    })?;
                    event.set("aws_securityhub.finding.device.owner.has_mfa", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_device_owner.has_mfa_to_boolean",
            )?;
            event.remove("aws_securityhub.finding.device.owner.has_mfa");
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
        if event.has_value("aws_securityhub.finding.device.owner.risk_level_id") {
            if let Some(val) = event.get("aws_securityhub.finding.device.owner.risk_level_id") {
                let converted =
                    convert_value(val, "string").map_err(|message| TransformError::ParseError {
                        path: "aws_securityhub.finding.device.owner.risk_level_id".into(),
                        message,
                    })?;
                event.set(
                    "aws_securityhub.finding.device.owner.risk_level_id",
                    converted,
                )?;
            }
        }
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("aws_securityhub.finding.device.owner.risk_score") {
                if let Some(val) = event.get("aws_securityhub.finding.device.owner.risk_score") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "aws_securityhub.finding.device.owner.risk_score".into(),
                            message,
                        }
                    })?;
                    event.set("aws_securityhub.finding.device.owner.risk_score", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_device_owner_risk_score_to_long",
            )?;
            event.remove("aws_securityhub.finding.device.owner.risk_score");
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
        if event.has_value("aws_securityhub.finding.device.risk_level_id") {
            if let Some(val) = event.get("aws_securityhub.finding.device.risk_level_id") {
                let converted =
                    convert_value(val, "string").map_err(|message| TransformError::ParseError {
                        path: "aws_securityhub.finding.device.risk_level_id".into(),
                        message,
                    })?;
                event.set("aws_securityhub.finding.device.risk_level_id", converted)?;
            }
        }
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("aws_securityhub.finding.device.risk_score") {
                if let Some(val) = event.get("aws_securityhub.finding.device.risk_score") {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "aws_securityhub.finding.device.risk_score".into(),
                            message,
                        }
                    })?;
                    event.set("aws_securityhub.finding.device.risk_score", converted)?;
                }
            }
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "convert")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "convert_device_risk_score_to_long",
            )?;
            event.remove("aws_securityhub.finding.device.risk_score");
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
        if event.has_value("aws_securityhub.finding.device.type_id") {
            if let Some(val) = event.get("aws_securityhub.finding.device.type_id") {
                let converted =
                    convert_value(val, "string").map_err(|message| TransformError::ParseError {
                        path: "aws_securityhub.finding.device.type_id".into(),
                        message,
                    })?;
                event.set("aws_securityhub.finding.device.type_id", converted)?;
            }
        }
        // End nested pipeline: "pipeline_object_device"
    }

    *ran_to_end = true;
    Ok(TransformResult::Continue)
}

fn steps_6(event: &mut dfe_runtime::Event, ran_to_end: &mut bool) -> Result<TransformResult> {
    let _cond = {
        event.has_value("aws_securityhub.finding.class_uid")
            && ["2003", "2004"].contains(
                &event
                    .get_str("aws_securityhub.finding.class_uid")
                    .unwrap_or(""),
            )
            && event
                .get("aws_securityhub.finding.evidences")
                .is_some_and(|v| v.is_array())
    };
    if _cond {
        // Begin nested pipeline: "pipeline_object_evidence"
        let _cond = {
            event
                .get("aws_securityhub.finding.evidences")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.evidences", |event| {
                // on_failure: 2 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if event.has_value("_ingest._value.actor.idp.has_mfa") {
                        if let Some(val) = event.get("_ingest._value.actor.idp.has_mfa") {
                            let converted = convert_value(val, "boolean").map_err(|message| {
                                TransformError::ParseError {
                                    path: "_ingest._value.actor.idp.has_mfa".into(),
                                    message,
                                }
                            })?;
                            event.set("_ingest._value.actor.idp.has_mfa", converted)?;
                        }
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "convert")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "convert_evidences_actor_idp_has_mfa_to_boolean",
                    )?;
                    event.remove("_ingest._value.actor.idp.has_mfa");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.evidences")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.evidences", |event| {
                if event.has_value("_ingest._value.actor.idp.state_id") {
                    if let Some(val) = event.get("_ingest._value.actor.idp.state_id") {
                        let converted = convert_value(val, "string").map_err(|message| {
                            TransformError::ParseError {
                                path: "_ingest._value.actor.idp.state_id".into(),
                                message,
                            }
                        })?;
                        event.set("_ingest._value.actor.idp.state_id", converted)?;
                    }
                }
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.evidences")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.evidences", |event| {
                if event.has_value("_ingest._value.actor.process.auid") {
                    if let Some(val) = event.get("_ingest._value.actor.process.auid") {
                        let converted = convert_value(val, "string").map_err(|message| {
                            TransformError::ParseError {
                                path: "_ingest._value.actor.process.auid".into(),
                                message,
                            }
                        })?;
                        event.set("_ingest._value.actor.process.auid", converted)?;
                    }
                }
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.evidences")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.evidences", |event| {
                if event.has_value("_ingest._value.actor.process.egid") {
                    if let Some(val) = event.get("_ingest._value.actor.process.egid") {
                        let converted = convert_value(val, "string").map_err(|message| {
                            TransformError::ParseError {
                                path: "_ingest._value.actor.process.egid".into(),
                                message,
                            }
                        })?;
                        event.set("_ingest._value.actor.process.egid", converted)?;
                    }
                }
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.evidences")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.evidences", |event| {
                if event.has_value("_ingest._value.actor.process.euid") {
                    if let Some(val) = event.get("_ingest._value.actor.process.euid") {
                        let converted = convert_value(val, "string").map_err(|message| {
                            TransformError::ParseError {
                                path: "_ingest._value.actor.process.euid".into(),
                                message,
                            }
                        })?;
                        event.set("_ingest._value.actor.process.euid", converted)?;
                    }
                }
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.evidences")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.evidences", |event| {
                // on_failure: 1 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if let Some(date_str) =
                        event.get_as_string("_ingest._value.actor.process.created_time_dt")
                    {
                        let parsed = parse_date_or_error(
                            "_ingest._value.actor.process.created_time_dt",
                            &date_str,
                            &[
                                "ISO8601",
                                "UNIX_MS",
                                "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                            ],
                            None,
                            None,
                        )?;
                        event.set("_ingest._value.actor.process.created_time_dt", parsed)?;
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "date")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "date_evidences_actor_process_created_time_dt",
                    )?;
                    event.remove("_ingest._value.actor.process.created_time_dt");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.evidences")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.evidences", |event| {
                // on_failure: 1 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if let Some(date_str) =
                        event.get_as_string("_ingest._value.actor.process.created_time")
                    {
                        let parsed = parse_date_or_error(
                            "_ingest._value.actor.process.created_time",
                            &date_str,
                            &["UNIX_MS"],
                            None,
                            None,
                        )?;
                        event.set("_ingest._value.actor.process.created_time", parsed)?;
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "date")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "date_evidences_actor_process_created_time",
                    )?;
                    event.remove("_ingest._value.actor.process.created_time");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.evidences")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.evidences", |event| {
                if event.has_value("_ingest._value.actor.process.integrity_id") {
                    if let Some(val) = event.get("_ingest._value.actor.process.integrity_id") {
                        let converted = convert_value(val, "string").map_err(|message| {
                            TransformError::ParseError {
                                path: "_ingest._value.actor.process.integrity_id".into(),
                                message,
                            }
                        })?;
                        event.set("_ingest._value.actor.process.integrity_id", converted)?;
                    }
                }
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.evidences")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.evidences", |event| {
                // on_failure: 2 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if event.has_value("_ingest._value.actor.process.namespace_pid") {
                        if let Some(val) = event.get("_ingest._value.actor.process.namespace_pid") {
                            let converted = convert_value(val, "long").map_err(|message| {
                                TransformError::ParseError {
                                    path: "_ingest._value.actor.process.namespace_pid".into(),
                                    message,
                                }
                            })?;
                            event.set("_ingest._value.actor.process.namespace_pid", converted)?;
                        }
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "convert")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "convert_evidences_actor_process_namespace_pid_to_long",
                    )?;
                    event.remove("_ingest._value.actor.process.namespace_pid");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.evidences")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.evidences", |event| {
                // on_failure: 2 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if event.has_value("_ingest._value.actor.process.pid") {
                        if let Some(val) = event.get("_ingest._value.actor.process.pid") {
                            let converted = convert_value(val, "long").map_err(|message| {
                                TransformError::ParseError {
                                    path: "_ingest._value.actor.process.pid".into(),
                                    message,
                                }
                            })?;
                            event.set("_ingest._value.actor.process.pid", converted)?;
                        }
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "convert")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "convert_evidences_actor_process_pid_to_long",
                    )?;
                    event.remove("_ingest._value.actor.process.pid");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.evidences")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.evidences", |event| {
                // on_failure: 2 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if let Some(date_str) =
                        event.get_as_string("_ingest._value.actor.process.terminated_time_dt")
                    {
                        let parsed = parse_date_or_error(
                            "_ingest._value.actor.process.terminated_time_dt",
                            &date_str,
                            &[
                                "ISO8601",
                                "UNIX_MS",
                                "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                            ],
                            None,
                            None,
                        )?;
                        event.set("_ingest._value.actor.process.terminated_time_dt", parsed)?;
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "date")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "date_evidences_actor_process_terminated_time_dt",
                    )?;
                    event.remove("_ingest._value.actor.process.terminated_time_dt");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.evidences")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.evidences", |event| {
                // on_failure: 2 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if let Some(date_str) =
                        event.get_as_string("_ingest._value.actor.process.terminated_time")
                    {
                        let parsed = parse_date_or_error(
                            "_ingest._value.actor.process.terminated_time",
                            &date_str,
                            &["UNIX_MS"],
                            None,
                            None,
                        )?;
                        event.set("_ingest._value.actor.process.terminated_time", parsed)?;
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "date")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "date_evidences_actor_process_terminated_time",
                    )?;
                    event.remove("_ingest._value.actor.process.terminated_time");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.evidences")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.evidences", |event| {
                if event.has_value("_ingest._value.actor.process.tid") {
                    if let Some(val) = event.get("_ingest._value.actor.process.tid") {
                        let converted = convert_value(val, "string").map_err(|message| {
                            TransformError::ParseError {
                                path: "_ingest._value.actor.process.tid".into(),
                                message,
                            }
                        })?;
                        event.set("_ingest._value.actor.process.tid", converted)?;
                    }
                }
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.evidences")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.evidences", |event| {
                // on_failure: 2 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if event.has_value("_ingest._value.actor.session.count") {
                        if let Some(val) = event.get("_ingest._value.actor.session.count") {
                            let converted = convert_value(val, "long").map_err(|message| {
                                TransformError::ParseError {
                                    path: "_ingest._value.actor.session.count".into(),
                                    message,
                                }
                            })?;
                            event.set("_ingest._value.actor.session.count", converted)?;
                        }
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "convert")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "convert_evidences_actor_session_count_to_long",
                    )?;
                    event.remove("_ingest._value.actor.session.count");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.evidences")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.evidences", |event| {
                // on_failure: 2 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if let Some(date_str) =
                        event.get_as_string("_ingest._value.actor.session.created_time_dt")
                    {
                        let parsed = parse_date_or_error(
                            "_ingest._value.actor.session.created_time_dt",
                            &date_str,
                            &[
                                "ISO8601",
                                "UNIX_MS",
                                "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                            ],
                            None,
                            None,
                        )?;
                        event.set("_ingest._value.actor.session.created_time_dt", parsed)?;
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "date")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "date_evidences_actor_session_created_time_dt",
                    )?;
                    event.remove("_ingest._value.actor.session.created_time_dt");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.evidences")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.evidences", |event| {
                // on_failure: 2 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if let Some(date_str) =
                        event.get_as_string("_ingest._value.actor.session.created_time")
                    {
                        let parsed = parse_date_or_error(
                            "_ingest._value.actor.session.created_time",
                            &date_str,
                            &["UNIX_MS"],
                            None,
                            None,
                        )?;
                        event.set("_ingest._value.actor.session.created_time", parsed)?;
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "date")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "date_evidences_actor_session_created_time",
                    )?;
                    event.remove("_ingest._value.actor.session.created_time");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.evidences")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.evidences", |event| {
                // on_failure: 2 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if let Some(date_str) =
                        event.get_as_string("_ingest._value.actor.session.expiration_time_dt")
                    {
                        let parsed = parse_date_or_error(
                            "_ingest._value.actor.session.expiration_time_dt",
                            &date_str,
                            &[
                                "ISO8601",
                                "UNIX_MS",
                                "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                            ],
                            None,
                            None,
                        )?;
                        event.set("_ingest._value.actor.session.expiration_time_dt", parsed)?;
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "date")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "date_evidences_actor_session_expiration_time_dt",
                    )?;
                    event.remove("_ingest._value.actor.session.expiration_time_dt");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.evidences")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.evidences", |event| {
                // on_failure: 2 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if let Some(date_str) =
                        event.get_as_string("_ingest._value.actor.session.expiration_time")
                    {
                        let parsed = parse_date_or_error(
                            "_ingest._value.actor.session.expiration_time",
                            &date_str,
                            &["UNIX_MS"],
                            None,
                            None,
                        )?;
                        event.set("_ingest._value.actor.session.expiration_time", parsed)?;
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "date")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "date_evidences_actor_session_expiration_time",
                    )?;
                    event.remove("_ingest._value.actor.session.expiration_time");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.evidences")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.evidences", |event| {
                // on_failure: 2 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if event.has_value("_ingest._value.actor.session.is_mfa") {
                        if let Some(val) = event.get("_ingest._value.actor.session.is_mfa") {
                            let converted = convert_value(val, "boolean").map_err(|message| {
                                TransformError::ParseError {
                                    path: "_ingest._value.actor.session.is_mfa".into(),
                                    message,
                                }
                            })?;
                            event.set("_ingest._value.actor.session.is_mfa", converted)?;
                        }
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "convert")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "convert_evidences_actor_session_is_mfa_to_boolean",
                    )?;
                    event.remove("_ingest._value.actor.session.is_mfa");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.evidences")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.evidences", |event| {
                // on_failure: 2 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if event.has_value("_ingest._value.actor.session.is_remote") {
                        if let Some(val) = event.get("_ingest._value.actor.session.is_remote") {
                            let converted = convert_value(val, "boolean").map_err(|message| {
                                TransformError::ParseError {
                                    path: "_ingest._value.actor.session.is_remote".into(),
                                    message,
                                }
                            })?;
                            event.set("_ingest._value.actor.session.is_remote", converted)?;
                        }
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "convert")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "convert_evidences_actor_session_is_remote_to_boolean",
                    )?;
                    event.remove("_ingest._value.actor.session.is_remote");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.evidences")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.evidences", |event| {
                // on_failure: 2 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if event.has_value("_ingest._value.actor.session.is_vpn") {
                        if let Some(val) = event.get("_ingest._value.actor.session.is_vpn") {
                            let converted = convert_value(val, "boolean").map_err(|message| {
                                TransformError::ParseError {
                                    path: "_ingest._value.actor.session.is_vpn".into(),
                                    message,
                                }
                            })?;
                            event.set("_ingest._value.actor.session.is_vpn", converted)?;
                        }
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "convert")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "convert_evidences_actor_session_is_vpn_to_boolean",
                    )?;
                    event.remove("_ingest._value.actor.session.is_vpn");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.evidences")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.evidences", |event| {
                // on_failure: 2 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if event.has_value("_ingest._value.actor.user.has_mfa") {
                        if let Some(val) = event.get("_ingest._value.actor.user.has_mfa") {
                            let converted = convert_value(val, "boolean").map_err(|message| {
                                TransformError::ParseError {
                                    path: "_ingest._value.actor.user.has_mfa".into(),
                                    message,
                                }
                            })?;
                            event.set("_ingest._value.actor.user.has_mfa", converted)?;
                        }
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "convert")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "convert_evidences_actor_user_has_mfa_to_boolean",
                    )?;
                    event.remove("_ingest._value.actor.user.has_mfa");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.evidences")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.evidences", |event| {
                if event.has_value("_ingest._value.actor.user.risk_level_id") {
                    if let Some(val) = event.get("_ingest._value.actor.user.risk_level_id") {
                        let converted = convert_value(val, "string").map_err(|message| {
                            TransformError::ParseError {
                                path: "_ingest._value.actor.user.risk_level_id".into(),
                                message,
                            }
                        })?;
                        event.set("_ingest._value.actor.user.risk_level_id", converted)?;
                    }
                }
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.evidences")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.evidences", |event| {
                // on_failure: 2 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if event.has_value("_ingest._value.actor.user.risk_score") {
                        if let Some(val) = event.get("_ingest._value.actor.user.risk_score") {
                            let converted = convert_value(val, "long").map_err(|message| {
                                TransformError::ParseError {
                                    path: "_ingest._value.actor.user.risk_score".into(),
                                    message,
                                }
                            })?;
                            event.set("_ingest._value.actor.user.risk_score", converted)?;
                        }
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "convert")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "convert_evidences_actor_user_risk_score_to_long",
                    )?;
                    event.remove("_ingest._value.actor.user.risk_score");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.evidences")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.evidences", |event| {
                if event.has_value("_ingest._value.actor.user.type_id") {
                    if let Some(val) = event.get("_ingest._value.actor.user.type_id") {
                        let converted = convert_value(val, "string").map_err(|message| {
                            TransformError::ParseError {
                                path: "_ingest._value.actor.user.type_id".into(),
                                message,
                            }
                        })?;
                        event.set("_ingest._value.actor.user.type_id", converted)?;
                    }
                }
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.evidences")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.evidences", |event| {
                // on_failure: 2 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if event.has_value("_ingest._value.api.response.code") {
                        if let Some(val) = event.get("_ingest._value.api.response.code") {
                            let converted = convert_value(val, "long").map_err(|message| {
                                TransformError::ParseError {
                                    path: "_ingest._value.api.response.code".into(),
                                    message,
                                }
                            })?;
                            event.set("_ingest._value.api.response.code", converted)?;
                        }
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "convert")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "convert_evidences_api_response_code_to_long",
                    )?;
                    event.remove("_ingest._value.api.response.code");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.evidences")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.evidences", |event| {
                if event.has_value("_ingest._value.connection_info.boundary_id") {
                    if let Some(val) = event.get("_ingest._value.connection_info.boundary_id") {
                        let converted = convert_value(val, "string").map_err(|message| {
                            TransformError::ParseError {
                                path: "_ingest._value.connection_info.boundary_id".into(),
                                message,
                            }
                        })?;
                        event.set("_ingest._value.connection_info.boundary_id", converted)?;
                    }
                }
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.evidences")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.evidences", |event| {
                if event.has_value("_ingest._value.connection_info.direction_id") {
                    if let Some(val) = event.get("_ingest._value.connection_info.direction_id") {
                        let converted = convert_value(val, "string").map_err(|message| {
                            TransformError::ParseError {
                                path: "_ingest._value.connection_info.direction_id".into(),
                                message,
                            }
                        })?;
                        event.set("_ingest._value.connection_info.direction_id", converted)?;
                    }
                }
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.evidences")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.evidences", |event| {
                // on_failure: 2 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if event.has_value("_ingest._value.connection_info.protocol_num") {
                        if let Some(val) = event.get("_ingest._value.connection_info.protocol_num")
                        {
                            let converted = convert_value(val, "long").map_err(|message| {
                                TransformError::ParseError {
                                    path: "_ingest._value.connection_info.protocol_num".into(),
                                    message,
                                }
                            })?;
                            event.set("_ingest._value.connection_info.protocol_num", converted)?;
                        }
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "convert")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "convert_evidences_connection_info_protocol_num_to_long",
                    )?;
                    event.remove("_ingest._value.connection_info.protocol_num");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.evidences")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.evidences", |event| {
                if event.has_value("_ingest._value.connection_info.protocol_ver_id") {
                    if let Some(val) = event.get("_ingest._value.connection_info.protocol_ver_id") {
                        let converted = convert_value(val, "string").map_err(|message| {
                            TransformError::ParseError {
                                path: "_ingest._value.connection_info.protocol_ver_id".into(),
                                message,
                            }
                        })?;
                        event.set("_ingest._value.connection_info.protocol_ver_id", converted)?;
                    }
                }
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.evidences")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.evidences", |event| {
                // on_failure: 2 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if event.has_value("_ingest._value.connection_info.tcp_flags") {
                        if let Some(val) = event.get("_ingest._value.connection_info.tcp_flags") {
                            let converted = convert_value(val, "long").map_err(|message| {
                                TransformError::ParseError {
                                    path: "_ingest._value.connection_info.tcp_flags".into(),
                                    message,
                                }
                            })?;
                            event.set("_ingest._value.connection_info.tcp_flags", converted)?;
                        }
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "convert")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "convert_evidences_connection_info_tcp_flags_to_long",
                    )?;
                    event.remove("_ingest._value.connection_info.tcp_flags");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.evidences")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.evidences", |event| {
                // on_failure: 2 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if event.has_value("_ingest._value.src_endpoint.intermediate_ips") {
                        if let Some(val) = event.get("_ingest._value.src_endpoint.intermediate_ips")
                        {
                            let converted = convert_value(val, "ip").map_err(|message| {
                                TransformError::ParseError {
                                    path: "_ingest._value.src_endpoint.intermediate_ips".into(),
                                    message,
                                }
                            })?;
                            event.set("_ingest._value.src_endpoint.intermediate_ips", converted)?;
                        }
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "convert")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "convert_evidences_src_endpoint_intermediate_ips_size_to_ip",
                    )?;
                    event.remove("_ingest._value.src_endpoint.intermediate_ips");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.evidences")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.evidences", |event| {
                // on_failure: 2 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if event.has_value("_ingest._value.src_endpoint.ip") {
                        if let Some(val) = event.get("_ingest._value.src_endpoint.ip") {
                            let converted = convert_value(val, "ip").map_err(|message| {
                                TransformError::ParseError {
                                    path: "_ingest._value.src_endpoint.ip".into(),
                                    message,
                                }
                            })?;
                            event.set("_ingest._value.src_endpoint.ip", converted)?;
                        }
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "convert")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "convert_evidences_src_endpoint_ip_size_to_ip",
                    )?;
                    event.remove("_ingest._value.src_endpoint.ip");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.evidences")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.evidences", |event| {
                // on_failure: 2 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if event.has_value("_ingest._value.src_endpoint.mac") {
                        gsub_field(
                            event,
                            "_ingest._value.src_endpoint.mac",
                            "_ingest._value.src_endpoint.mac",
                            cached_regex!("[:.]"),
                            "-",
                        )?;
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "gsub")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "gsub_evidences_src_endpoint_mac",
                    )?;
                    event.remove("_ingest._value.src_endpoint.mac");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.evidences")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.evidences", |event| {
                // on_failure: 2 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if event.has_value("_ingest._value.src_endpoint.mac") {
                        map_strings(
                            event,
                            "_ingest._value.src_endpoint.mac",
                            "_ingest._value.src_endpoint.mac",
                            str::to_uppercase,
                        )?;
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "uppercase")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "uppercase_evidences_src_endpoint_mac",
                    )?;
                    event.remove("_ingest._value.src_endpoint.mac");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.evidences")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.evidences", |event| {
                // on_failure: 2 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if event.has_value("_ingest._value.src_endpoint.namespace_pid") {
                        if let Some(val) = event.get("_ingest._value.src_endpoint.namespace_pid") {
                            let converted = convert_value(val, "long").map_err(|message| {
                                TransformError::ParseError {
                                    path: "_ingest._value.src_endpoint.namespace_pid".into(),
                                    message,
                                }
                            })?;
                            event.set("_ingest._value.src_endpoint.namespace_pid", converted)?;
                        }
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "convert")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "convert_evidences_src_endpoint_namespace_pid_to_long",
                    )?;
                    event.remove("_ingest._value.src_endpoint.namespace_pid");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.evidences")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.evidences", |event| {
                // on_failure: 2 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if event.has_value("_ingest._value.src_endpoint.port") {
                        if let Some(val) = event.get("_ingest._value.src_endpoint.port") {
                            let converted = convert_value(val, "long").map_err(|message| {
                                TransformError::ParseError {
                                    path: "_ingest._value.src_endpoint.port".into(),
                                    message,
                                }
                            })?;
                            event.set("_ingest._value.src_endpoint.port", converted)?;
                        }
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "convert")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "convert_evidences_src_endpoint_port_to_long",
                    )?;
                    event.remove("_ingest._value.src_endpoint.port");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.evidences")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.evidences", |event| {
                if event.has_value("_ingest._value.src_endpoint.type_id") {
                    if let Some(val) = event.get("_ingest._value.src_endpoint.type_id") {
                        let converted = convert_value(val, "string").map_err(|message| {
                            TransformError::ParseError {
                                path: "_ingest._value.src_endpoint.type_id".into(),
                                message,
                            }
                        })?;
                        event.set("_ingest._value.src_endpoint.type_id", converted)?;
                    }
                }
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.evidences")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.evidences", |event| {
                if event.has_value("_ingest._value.process.auid") {
                    if let Some(val) = event.get("_ingest._value.process.auid") {
                        let converted = convert_value(val, "string").map_err(|message| {
                            TransformError::ParseError {
                                path: "_ingest._value.process.auid".into(),
                                message,
                            }
                        })?;
                        event.set("_ingest._value.process.auid", converted)?;
                    }
                }
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.evidences")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.evidences", |event| {
                if event.has_value("_ingest._value.process.egid") {
                    if let Some(val) = event.get("_ingest._value.process.egid") {
                        let converted = convert_value(val, "string").map_err(|message| {
                            TransformError::ParseError {
                                path: "_ingest._value.process.egid".into(),
                                message,
                            }
                        })?;
                        event.set("_ingest._value.process.egid", converted)?;
                    }
                }
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.evidences")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.evidences", |event| {
                if event.has_value("_ingest._value.process.euid") {
                    if let Some(val) = event.get("_ingest._value.process.euid") {
                        let converted = convert_value(val, "string").map_err(|message| {
                            TransformError::ParseError {
                                path: "_ingest._value.process.euid".into(),
                                message,
                            }
                        })?;
                        event.set("_ingest._value.process.euid", converted)?;
                    }
                }
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.evidences")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.evidences", |event| {
                // on_failure: 1 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if let Some(date_str) =
                        event.get_as_string("_ingest._value.process.created_time_dt")
                    {
                        let parsed = parse_date_or_error(
                            "_ingest._value.process.created_time_dt",
                            &date_str,
                            &[
                                "ISO8601",
                                "UNIX_MS",
                                "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                            ],
                            None,
                            None,
                        )?;
                        event.set("_ingest._value.process.created_time_dt", parsed)?;
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "date")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "date_evidences_process_created_time_dt",
                    )?;
                    event.remove("_ingest._value.process.created_time_dt");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.evidences")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.evidences", |event| {
                // on_failure: 1 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if let Some(date_str) =
                        event.get_as_string("_ingest._value.process.created_time")
                    {
                        let parsed = parse_date_or_error(
                            "_ingest._value.process.created_time",
                            &date_str,
                            &["UNIX_MS"],
                            None,
                            None,
                        )?;
                        event.set("_ingest._value.process.created_time", parsed)?;
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "date")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "date_evidences_process_created_time",
                    )?;
                    event.remove("_ingest._value.process.created_time");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.evidences")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.evidences", |event| {
                if event.has_value("_ingest._value.process.integrity_id") {
                    if let Some(val) = event.get("_ingest._value.process.integrity_id") {
                        let converted = convert_value(val, "string").map_err(|message| {
                            TransformError::ParseError {
                                path: "_ingest._value.process.integrity_id".into(),
                                message,
                            }
                        })?;
                        event.set("_ingest._value.process.integrity_id", converted)?;
                    }
                }
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.evidences")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.evidences", |event| {
                // on_failure: 2 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if event.has_value("_ingest._value.process.namespace_pid") {
                        if let Some(val) = event.get("_ingest._value.process.namespace_pid") {
                            let converted = convert_value(val, "long").map_err(|message| {
                                TransformError::ParseError {
                                    path: "_ingest._value.process.namespace_pid".into(),
                                    message,
                                }
                            })?;
                            event.set("_ingest._value.process.namespace_pid", converted)?;
                        }
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "convert")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "convert_evidences_process_namespace_pid_to_long",
                    )?;
                    event.remove("_ingest._value.process.namespace_pid");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.evidences")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.evidences", |event| {
                // on_failure: 2 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if event.has_value("_ingest._value.process.pid") {
                        if let Some(val) = event.get("_ingest._value.process.pid") {
                            let converted = convert_value(val, "long").map_err(|message| {
                                TransformError::ParseError {
                                    path: "_ingest._value.process.pid".into(),
                                    message,
                                }
                            })?;
                            event.set("_ingest._value.process.pid", converted)?;
                        }
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "convert")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "convert_evidences_process_pid_to_long",
                    )?;
                    event.remove("_ingest._value.process.pid");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.evidences")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.evidences", |event| {
                // on_failure: 2 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if let Some(date_str) =
                        event.get_as_string("_ingest._value.process.terminated_time_dt")
                    {
                        let parsed = parse_date_or_error(
                            "_ingest._value.process.terminated_time_dt",
                            &date_str,
                            &[
                                "ISO8601",
                                "UNIX_MS",
                                "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                            ],
                            None,
                            None,
                        )?;
                        event.set("_ingest._value.process.terminated_time_dt", parsed)?;
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "date")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "date_evidences_process_terminated_time_dt",
                    )?;
                    event.remove("_ingest._value.process.terminated_time_dt");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.evidences")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.evidences", |event| {
                // on_failure: 2 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if let Some(date_str) =
                        event.get_as_string("_ingest._value.process.terminated_time")
                    {
                        let parsed = parse_date_or_error(
                            "_ingest._value.process.terminated_time",
                            &date_str,
                            &["UNIX_MS"],
                            None,
                            None,
                        )?;
                        event.set("_ingest._value.process.terminated_time", parsed)?;
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "date")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "date_evidences_process_terminated_time",
                    )?;
                    event.remove("_ingest._value.process.terminated_time");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.evidences")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.evidences", |event| {
                if event.has_value("_ingest._value.process.tid") {
                    if let Some(val) = event.get("_ingest._value.process.tid") {
                        let converted = convert_value(val, "string").map_err(|message| {
                            TransformError::ParseError {
                                path: "_ingest._value.process.tid".into(),
                                message,
                            }
                        })?;
                        event.set("_ingest._value.process.tid", converted)?;
                    }
                }
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.evidences")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.evidences", |event| {
                if event.has_value("_ingest._value.query.opcode_id") {
                    if let Some(val) = event.get("_ingest._value.query.opcode_id") {
                        let converted = convert_value(val, "string").map_err(|message| {
                            TransformError::ParseError {
                                path: "_ingest._value.query.opcode_id".into(),
                                message,
                            }
                        })?;
                        event.set("_ingest._value.query.opcode_id", converted)?;
                    }
                }
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.evidences")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.evidences", |event| {
                if event.has_value("_ingest._value.query.packet_uid") {
                    if let Some(val) = event.get("_ingest._value.query.packet_uid") {
                        let converted = convert_value(val, "string").map_err(|message| {
                            TransformError::ParseError {
                                path: "_ingest._value.query.packet_uid".into(),
                                message,
                            }
                        })?;
                        event.set("_ingest._value.query.packet_uid", converted)?;
                    }
                }
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.evidences")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.evidences", |event| {
                if event.has_value("_ingest._value.verdict_id") {
                    if let Some(val) = event.get("_ingest._value.verdict_id") {
                        let converted = convert_value(val, "string").map_err(|message| {
                            TransformError::ParseError {
                                path: "_ingest._value.verdict_id".into(),
                                message,
                            }
                        })?;
                        event.set("_ingest._value.verdict_id", converted)?;
                    }
                }
                Ok(())
            })?;
        }
        // End nested pipeline: "pipeline_object_evidence"
    }

    *ran_to_end = true;
    Ok(TransformResult::Continue)
}

fn steps_7(event: &mut dfe_runtime::Event, ran_to_end: &mut bool) -> Result<TransformResult> {
    let _cond = {
        event.has_value("aws_securityhub.finding.class_uid")
            && ["2002", "2003", "2004", "2006"].contains(
                &event
                    .get_str("aws_securityhub.finding.class_uid")
                    .unwrap_or(""),
            )
            && event.has_value("aws_securityhub.finding.finding_info")
    };
    if _cond {
        // Begin nested pipeline: "pipeline_object_finding"
        if event.has_value("aws_securityhub.finding.finding_info.analytic.type_id") {
            if let Some(val) = event.get("aws_securityhub.finding.finding_info.analytic.type_id") {
                let converted =
                    convert_value(val, "string").map_err(|message| TransformError::ParseError {
                        path: "aws_securityhub.finding.finding_info.analytic.type_id".into(),
                        message,
                    })?;
                event.set(
                    "aws_securityhub.finding.finding_info.analytic.type_id",
                    converted,
                )?;
            }
        }
        let _cond = {
            event.has_value("aws_securityhub.finding.finding_info.created_time_dt")
                && event.get_str("aws_securityhub.finding.finding_info.created_time_dt") != Some("")
        };
        if _cond {
            // on_failure: 2 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if let Some(date_str) =
                    event.get_as_string("aws_securityhub.finding.finding_info.created_time_dt")
                {
                    let parsed = parse_date_or_error(
                        "aws_securityhub.finding.finding_info.created_time_dt",
                        &date_str,
                        &[
                            "ISO8601",
                            "UNIX_MS",
                            "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                        ],
                        None,
                        None,
                    )?;
                    event.set(
                        "aws_securityhub.finding.finding_info.created_time_dt",
                        parsed,
                    )?;
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "date")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "date_finding_info_created_time_dt",
                )?;
                event.remove("aws_securityhub.finding.finding_info.created_time_dt");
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
            event.has_value("aws_securityhub.finding.finding_info.created_time")
                && event.get_str("aws_securityhub.finding.finding_info.created_time") != Some("")
        };
        if _cond {
            // on_failure: 2 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if let Some(date_str) =
                    event.get_as_string("aws_securityhub.finding.finding_info.created_time")
                {
                    let parsed = parse_date_or_error(
                        "aws_securityhub.finding.finding_info.created_time",
                        &date_str,
                        &["UNIX_MS"],
                        None,
                        None,
                    )?;
                    event.set("aws_securityhub.finding.finding_info.created_time", parsed)?;
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "date")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "date_finding_info_created_time",
                )?;
                event.remove("aws_securityhub.finding.finding_info.created_time");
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
            event.has_value("aws_securityhub.finding.finding_info.first_seen_time_dt")
                && event.get_str("aws_securityhub.finding.finding_info.first_seen_time_dt")
                    != Some("")
        };
        if _cond {
            // on_failure: 2 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if let Some(date_str) =
                    event.get_as_string("aws_securityhub.finding.finding_info.first_seen_time_dt")
                {
                    let parsed = parse_date_or_error(
                        "aws_securityhub.finding.finding_info.first_seen_time_dt",
                        &date_str,
                        &[
                            "ISO8601",
                            "UNIX_MS",
                            "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                        ],
                        None,
                        None,
                    )?;
                    event.set(
                        "aws_securityhub.finding.finding_info.first_seen_time_dt",
                        parsed,
                    )?;
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "date")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "date_finding_info_first_seen_time_dt",
                )?;
                event.remove("aws_securityhub.finding.finding_info.first_seen_time_dt");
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
            event.has_value("aws_securityhub.finding.finding_info.first_seen_time")
                && event.get_str("aws_securityhub.finding.finding_info.first_seen_time") != Some("")
        };
        if _cond {
            // on_failure: 2 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if let Some(date_str) =
                    event.get_as_string("aws_securityhub.finding.finding_info.first_seen_time")
                {
                    let parsed = parse_date_or_error(
                        "aws_securityhub.finding.finding_info.first_seen_time",
                        &date_str,
                        &["UNIX_MS"],
                        None,
                        None,
                    )?;
                    event.set(
                        "aws_securityhub.finding.finding_info.first_seen_time",
                        parsed,
                    )?;
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "date")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "date_finding_info_first_seen_time",
                )?;
                event.remove("aws_securityhub.finding.finding_info.first_seen_time");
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
        if event.has_value("aws_securityhub.finding.finding_info.kill_chain.phase_id") {
            if let Some(val) = event.get("aws_securityhub.finding.finding_info.kill_chain.phase_id")
            {
                let converted =
                    convert_value(val, "string").map_err(|message| TransformError::ParseError {
                        path: "aws_securityhub.finding.finding_info.kill_chain.phase_id".into(),
                        message,
                    })?;
                event.set(
                    "aws_securityhub.finding.finding_info.kill_chain.phase_id",
                    converted,
                )?;
            }
        }
        let _cond = {
            event.has_value("aws_securityhub.finding.finding_info.last_seen_time_dt")
                && event.get_str("aws_securityhub.finding.finding_info.last_seen_time_dt")
                    != Some("")
        };
        if _cond {
            // on_failure: 2 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if let Some(date_str) =
                    event.get_as_string("aws_securityhub.finding.finding_info.last_seen_time_dt")
                {
                    let parsed = parse_date_or_error(
                        "aws_securityhub.finding.finding_info.last_seen_time_dt",
                        &date_str,
                        &[
                            "ISO8601",
                            "UNIX_MS",
                            "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                        ],
                        None,
                        None,
                    )?;
                    event.set(
                        "aws_securityhub.finding.finding_info.last_seen_time_dt",
                        parsed,
                    )?;
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "date")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "date_finding_info_last_seen_time_dt",
                )?;
                event.remove("aws_securityhub.finding.finding_info.last_seen_time_dt");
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
            event.has_value("aws_securityhub.finding.finding_info.last_seen_time")
                && event.get_str("aws_securityhub.finding.finding_info.last_seen_time") != Some("")
        };
        if _cond {
            // on_failure: 2 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if let Some(date_str) =
                    event.get_as_string("aws_securityhub.finding.finding_info.last_seen_time")
                {
                    let parsed = parse_date_or_error(
                        "aws_securityhub.finding.finding_info.last_seen_time",
                        &date_str,
                        &["UNIX_MS"],
                        None,
                        None,
                    )?;
                    event.set(
                        "aws_securityhub.finding.finding_info.last_seen_time",
                        parsed,
                    )?;
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "date")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "date_finding_info_last_seen_time",
                )?;
                event.remove("aws_securityhub.finding.finding_info.last_seen_time");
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
            event.has_value("aws_securityhub.finding.finding_info.modified_time_dt")
                && event.get_str("aws_securityhub.finding.finding_info.modified_time_dt")
                    != Some("")
        };
        if _cond {
            // on_failure: 2 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if let Some(date_str) =
                    event.get_as_string("aws_securityhub.finding.finding_info.modified_time_dt")
                {
                    let parsed = parse_date_or_error(
                        "aws_securityhub.finding.finding_info.modified_time_dt",
                        &date_str,
                        &[
                            "ISO8601",
                            "UNIX_MS",
                            "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                        ],
                        None,
                        None,
                    )?;
                    event.set(
                        "aws_securityhub.finding.finding_info.modified_time_dt",
                        parsed,
                    )?;
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "date")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "date_finding_info_modified_time_dt",
                )?;
                event.remove("aws_securityhub.finding.finding_info.modified_time_dt");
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
            event.has_value("aws_securityhub.finding.finding_info.modified_time")
                && event.get_str("aws_securityhub.finding.finding_info.modified_time") != Some("")
        };
        if _cond {
            // on_failure: 2 handler(s)
            if let Err(err) = (|| -> Result<()> {
                if let Some(date_str) =
                    event.get_as_string("aws_securityhub.finding.finding_info.modified_time")
                {
                    let parsed = parse_date_or_error(
                        "aws_securityhub.finding.finding_info.modified_time",
                        &date_str,
                        &["UNIX_MS"],
                        None,
                        None,
                    )?;
                    event.set("aws_securityhub.finding.finding_info.modified_time", parsed)?;
                }
                Ok(())
            })() {
                event.set("_ingest.on_failure_message", err.to_string())?;
                event.set("_ingest.on_failure_processor_type", "date")?;
                event.set(
                    "_ingest.on_failure_processor_tag",
                    "date_finding_info_modified_time",
                )?;
                event.remove("aws_securityhub.finding.finding_info.modified_time");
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
            event
                .get("aws_securityhub.finding.finding_info.related_analytics")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(
                event,
                "aws_securityhub.finding.finding_info.related_analytics",
                |event| {
                    if event.has_value("_ingest._value.type_id") {
                        if let Some(val) = event.get("_ingest._value.type_id") {
                            let converted = convert_value(val, "string").map_err(|message| {
                                TransformError::ParseError {
                                    path: "_ingest._value.type_id".into(),
                                    message,
                                }
                            })?;
                            event.set("_ingest._value.type_id", converted)?;
                        }
                    }
                    Ok(())
                },
            )?;
        }
        // on_failure: 2 handler(s)
        if let Err(err) = (|| -> Result<()> {
            if event.has_value("aws_securityhub.finding.finding_info.related_events_count") {
                if let Some(val) =
                    event.get("aws_securityhub.finding.finding_info.related_events_count")
                {
                    let converted = convert_value(val, "long").map_err(|message| {
                        TransformError::ParseError {
                            path: "aws_securityhub.finding.finding_info.related_events_count"
                                .into(),
                            message,
                        }
                    })?;
                    event.set(
                        "aws_securityhub.finding.finding_info.related_events_count",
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
                "convert_finding_info_related_events_count_to_long",
            )?;
            event.remove("aws_securityhub.finding.finding_info.related_events_count");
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
        // End nested pipeline: "pipeline_object_finding"
    }

    let _cond = {
        event.has_value("aws_securityhub.finding.class_uid")
            && ["2002", "2003", "2004", "2006"].contains(
                &event
                    .get_str("aws_securityhub.finding.class_uid")
                    .unwrap_or(""),
            )
            && event
                .get("aws_securityhub.finding.malware")
                .is_some_and(|v| v.is_array())
    };
    if _cond {
        // Begin nested pipeline: "pipeline_object_malware"
        let _cond = {
            event
                .get("aws_securityhub.finding.malware")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.malware", |event| {
                if event.has_value("_ingest._value.classification_ids") {
                    if let Some(val) = event.get("_ingest._value.classification_ids") {
                        let converted = convert_value(val, "string").map_err(|message| {
                            TransformError::ParseError {
                                path: "_ingest._value.classification_ids".into(),
                                message,
                            }
                        })?;
                        event.set("_ingest._value.classification_ids", converted)?;
                    }
                }
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.malware")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.malware", |event| {
                if event.has_value("_ingest._value.cves") {
                    foreach_array(event, "_ingest._value.cves", |event| {
                        // on_failure: 1 handler(s)
                        if let Err(err) = (|| -> Result<()> {
                            if let Some(date_str) =
                                event.get_as_string("_ingest._value.created_time_dt")
                            {
                                let parsed = parse_date_or_error(
                                    "_ingest._value.created_time_dt",
                                    &date_str,
                                    &[
                                        "ISO8601",
                                        "UNIX_MS",
                                        "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                                    ],
                                    None,
                                    None,
                                )?;
                                event.set("_ingest._value.created_time_dt", parsed)?;
                            }
                            Ok(())
                        })() {
                            event.set("_ingest.on_failure_message", err.to_string())?;
                            event.set("_ingest.on_failure_processor_type", "date")?;
                            event.set(
                                "_ingest.on_failure_processor_tag",
                                "date_malware_cves_created_time_dt",
                            )?;
                            event.remove("_ingest._value.created_time_dt");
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
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.malware")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.malware", |event| {
                if event.has_value("_ingest._value.cves") {
                    foreach_array(event, "_ingest._value.cves", |event| {
                        // on_failure: 1 handler(s)
                        if let Err(err) = (|| -> Result<()> {
                            if let Some(date_str) =
                                event.get_as_string("_ingest._value.created_time")
                            {
                                let parsed = parse_date_or_error(
                                    "_ingest._value.created_time",
                                    &date_str,
                                    &["UNIX_MS"],
                                    None,
                                    None,
                                )?;
                                event.set("_ingest._value.created_time", parsed)?;
                            }
                            Ok(())
                        })() {
                            event.set("_ingest.on_failure_message", err.to_string())?;
                            event.set("_ingest.on_failure_processor_type", "date")?;
                            event.set(
                                "_ingest.on_failure_processor_tag",
                                "date_malware_cves_created_time",
                            )?;
                            event.remove("_ingest._value.created_time");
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
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.malware")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.malware", |event| {
                if event.has_value("_ingest._value.cves") {
                    foreach_array(event, "_ingest._value.cves", |event| {
                        if event.has_value("_ingest._value.cvss") {
                            foreach_array(event, "_ingest._value.cvss", |event| {
                                // on_failure: 2 handler(s)
                                if let Err(err) = (|| -> Result<()> {
                                    if event.has_value("_ingest._value.base_score") {
                                        if let Some(val) = event.get("_ingest._value.base_score") {
                                            let converted =
                                                convert_value(val, "float").map_err(|message| {
                                                    TransformError::ParseError {
                                                        path: "_ingest._value.base_score".into(),
                                                        message,
                                                    }
                                                })?;
                                            event.set("_ingest._value.base_score", converted)?;
                                        }
                                    }
                                    Ok(())
                                })() {
                                    event.set("_ingest.on_failure_message", err.to_string())?;
                                    event.set("_ingest.on_failure_processor_type", "convert")?;
                                    event.set(
                                        "_ingest.on_failure_processor_tag",
                                        "convert_malware_cves_cvss_base_score_to_float",
                                    )?;
                                    event.remove("_ingest._value.base_score");
                                    event.append("error.message", json!(format!("Processor {} with tag {} in pipeline {} failed with message: {}", event.get("_ingest.on_failure_processor_type").map_or_else(String::new, template_to_string), event.get("_ingest.on_failure_processor_tag").map_or_else(String::new, template_to_string), event.get("_ingest.on_failure_pipeline").map_or_else(String::new, template_to_string), event.get("_ingest.on_failure_message").map_or_else(String::new, template_to_string))))?;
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
                        Ok(())
                    })?;
                }
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.malware")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.malware", |event| {
                if event.has_value("_ingest._value.cves") {
                    foreach_array(event, "_ingest._value.cves", |event| {
                        if event.has_value("_ingest._value.cvss") {
                            foreach_array(event, "_ingest._value.cvss", |event| {
                                // on_failure: 2 handler(s)
                                if let Err(err) = (|| -> Result<()> {
                                    if event.has_value("_ingest._value.overall_score") {
                                        if let Some(val) = event.get("_ingest._value.overall_score")
                                        {
                                            let converted =
                                                convert_value(val, "float").map_err(|message| {
                                                    TransformError::ParseError {
                                                        path: "_ingest._value.overall_score".into(),
                                                        message,
                                                    }
                                                })?;
                                            event.set("_ingest._value.overall_score", converted)?;
                                        }
                                    }
                                    Ok(())
                                })() {
                                    event.set("_ingest.on_failure_message", err.to_string())?;
                                    event.set("_ingest.on_failure_processor_type", "convert")?;
                                    event.set(
                                        "_ingest.on_failure_processor_tag",
                                        "convert_malware_cves_cvss_overall_score_to_float",
                                    )?;
                                    event.remove("_ingest._value.overall_score");
                                    event.append("error.message", json!(format!("Processor {} with tag {} in pipeline {} failed with message: {}", event.get("_ingest.on_failure_processor_type").map_or_else(String::new, template_to_string), event.get("_ingest.on_failure_processor_tag").map_or_else(String::new, template_to_string), event.get("_ingest.on_failure_pipeline").map_or_else(String::new, template_to_string), event.get("_ingest.on_failure_message").map_or_else(String::new, template_to_string))))?;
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
                        Ok(())
                    })?;
                }
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.malware")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.malware", |event| {
                if event.has_value("_ingest._value.cves") {
                    foreach_array(event, "_ingest._value.cves", |event| {
                        // on_failure: 1 handler(s)
                        if let Err(err) = (|| -> Result<()> {
                            if let Some(date_str) =
                                event.get_as_string("_ingest._value.modified_time_dt")
                            {
                                let parsed = parse_date_or_error(
                                    "_ingest._value.modified_time_dt",
                                    &date_str,
                                    &[
                                        "ISO8601",
                                        "UNIX_MS",
                                        "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                                    ],
                                    None,
                                    None,
                                )?;
                                event.set("_ingest._value.modified_time_dt", parsed)?;
                            }
                            Ok(())
                        })() {
                            event.set("_ingest.on_failure_message", err.to_string())?;
                            event.set("_ingest.on_failure_processor_type", "date")?;
                            event.set(
                                "_ingest.on_failure_processor_tag",
                                "date_malware_cves_modified_time_dt",
                            )?;
                            event.remove("_ingest._value.modified_time_dt");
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
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.malware")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.malware", |event| {
                if event.has_value("_ingest._value.cves") {
                    foreach_array(event, "_ingest._value.cves", |event| {
                        // on_failure: 1 handler(s)
                        if let Err(err) = (|| -> Result<()> {
                            if let Some(date_str) =
                                event.get_as_string("_ingest._value.modified_time")
                            {
                                let parsed = parse_date_or_error(
                                    "_ingest._value.modified_time",
                                    &date_str,
                                    &["UNIX_MS"],
                                    None,
                                    None,
                                )?;
                                event.set("_ingest._value.modified_time", parsed)?;
                            }
                            Ok(())
                        })() {
                            event.set("_ingest.on_failure_message", err.to_string())?;
                            event.set("_ingest.on_failure_processor_type", "date")?;
                            event.set(
                                "_ingest.on_failure_processor_tag",
                                "date_malware_cves_modified_time",
                            )?;
                            event.remove("_ingest._value.modified_time");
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
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.malware")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.malware", |event| {
                if event.has_value("_ingest._value.files") {
                    foreach_array(event, "_ingest._value.files", |event| {
                        // on_failure: 1 handler(s)
                        if let Err(err) = (|| -> Result<()> {
                            if let Some(date_str) =
                                event.get_as_string("_ingest._value.accessed_time_dt")
                            {
                                let parsed = parse_date_or_error(
                                    "_ingest._value.accessed_time_dt",
                                    &date_str,
                                    &[
                                        "ISO8601",
                                        "UNIX_MS",
                                        "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                                    ],
                                    None,
                                    None,
                                )?;
                                event.set("_ingest._value.accessed_time_dt", parsed)?;
                            }
                            Ok(())
                        })() {
                            event.set("_ingest.on_failure_message", err.to_string())?;
                            event.set("_ingest.on_failure_processor_type", "date")?;
                            event.set(
                                "_ingest.on_failure_processor_tag",
                                "date_malware_files_accessed_time_dt",
                            )?;
                            event.remove("_ingest._value.accessed_time_dt");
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
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.malware")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.malware", |event| {
                if event.has_value("_ingest._value.files") {
                    foreach_array(event, "_ingest._value.files", |event| {
                        // on_failure: 1 handler(s)
                        if let Err(err) = (|| -> Result<()> {
                            if let Some(date_str) =
                                event.get_as_string("_ingest._value.accessed_time")
                            {
                                let parsed = parse_date_or_error(
                                    "_ingest._value.accessed_time",
                                    &date_str,
                                    &["UNIX_MS"],
                                    None,
                                    None,
                                )?;
                                event.set("_ingest._value.accessed_time", parsed)?;
                            }
                            Ok(())
                        })() {
                            event.set("_ingest.on_failure_message", err.to_string())?;
                            event.set("_ingest.on_failure_processor_type", "date")?;
                            event.set(
                                "_ingest.on_failure_processor_tag",
                                "date_malware_files_accessed_time",
                            )?;
                            event.remove("_ingest._value.accessed_time");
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
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.malware")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.malware", |event| {
                if event.has_value("_ingest._value.files") {
                    foreach_array(event, "_ingest._value.files", |event| {
                        // on_failure: 2 handler(s)
                        if let Err(err) = (|| -> Result<()> {
                            if event.has_value("_ingest._value.attributes") {
                                if let Some(val) = event.get("_ingest._value.attributes") {
                                    let converted =
                                        convert_value(val, "long").map_err(|message| {
                                            TransformError::ParseError {
                                                path: "_ingest._value.attributes".into(),
                                                message,
                                            }
                                        })?;
                                    event.set("_ingest._value.attributes", converted)?;
                                }
                            }
                            Ok(())
                        })() {
                            event.set("_ingest.on_failure_message", err.to_string())?;
                            event.set("_ingest.on_failure_processor_type", "convert")?;
                            event.set(
                                "_ingest.on_failure_processor_tag",
                                "convert_malware_files_attributes_to_long",
                            )?;
                            event.remove("_ingest._value.attributes");
                            event.append("error.message", json!(format!("Processor {} with tag {} in pipeline {} failed with message: {}", event.get("_ingest.on_failure_processor_type").map_or_else(String::new, template_to_string), event.get("_ingest.on_failure_processor_tag").map_or_else(String::new, template_to_string), event.get("_ingest.pipeline").map_or_else(String::new, template_to_string), event.get("_ingest.on_failure_message").map_or_else(String::new, template_to_string))))?;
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
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.malware")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.malware", |event| {
                if event.has_value("_ingest._value.files") {
                    foreach_array(event, "_ingest._value.files", |event| {
                        if event.has_value("_ingest._value.confidentiality_id") {
                            if let Some(val) = event.get("_ingest._value.confidentiality_id") {
                                let converted =
                                    convert_value(val, "string").map_err(|message| {
                                        TransformError::ParseError {
                                            path: "_ingest._value.confidentiality_id".into(),
                                            message,
                                        }
                                    })?;
                                event.set("_ingest._value.confidentiality_id", converted)?;
                            }
                        }
                        Ok(())
                    })?;
                }
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.malware")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.malware", |event| {
                if event.has_value("_ingest._value.files") {
                    foreach_array(event, "_ingest._value.files", |event| {
                        // on_failure: 1 handler(s)
                        if let Err(err) = (|| -> Result<()> {
                            if let Some(date_str) =
                                event.get_as_string("_ingest._value.created_time_dt")
                            {
                                let parsed = parse_date_or_error(
                                    "_ingest._value.created_time_dt",
                                    &date_str,
                                    &[
                                        "ISO8601",
                                        "UNIX_MS",
                                        "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                                    ],
                                    None,
                                    None,
                                )?;
                                event.set("_ingest._value.created_time_dt", parsed)?;
                            }
                            Ok(())
                        })() {
                            event.set("_ingest.on_failure_message", err.to_string())?;
                            event.set("_ingest.on_failure_processor_type", "date")?;
                            event.set(
                                "_ingest.on_failure_processor_tag",
                                "date_malware_files_created_time_dt",
                            )?;
                            event.remove("_ingest._value.created_time_dt");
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
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.malware")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.malware", |event| {
                if event.has_value("_ingest._value.files") {
                    foreach_array(event, "_ingest._value.files", |event| {
                        // on_failure: 1 handler(s)
                        if let Err(err) = (|| -> Result<()> {
                            if let Some(date_str) =
                                event.get_as_string("_ingest._value.created_time")
                            {
                                let parsed = parse_date_or_error(
                                    "_ingest._value.created_time",
                                    &date_str,
                                    &["UNIX_MS"],
                                    None,
                                    None,
                                )?;
                                event.set("_ingest._value.created_time", parsed)?;
                            }
                            Ok(())
                        })() {
                            event.set("_ingest.on_failure_message", err.to_string())?;
                            event.set("_ingest.on_failure_processor_type", "date")?;
                            event.set(
                                "_ingest.on_failure_processor_tag",
                                "date_malware_files_created_time",
                            )?;
                            event.remove("_ingest._value.created_time");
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
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.malware")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.malware", |event| {
                if event.has_value("_ingest._value.files") {
                    foreach_array(event, "_ingest._value.files", |event| {
                        if event.has_value("_ingest._value.drive_type_id") {
                            if let Some(val) = event.get("_ingest._value.drive_type_id") {
                                let converted =
                                    convert_value(val, "string").map_err(|message| {
                                        TransformError::ParseError {
                                            path: "_ingest._value.drive_type_id".into(),
                                            message,
                                        }
                                    })?;
                                event.set("_ingest._value.drive_type_id", converted)?;
                            }
                        }
                        Ok(())
                    })?;
                }
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.malware")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.malware", |event| {
                if event.has_value("_ingest._value.files") {
                    foreach_array(event, "_ingest._value.files", |event| {
                        // on_failure: 2 handler(s)
                        if let Err(err) = (|| -> Result<()> {
                            if event.has_value("_ingest._value.is_deleted") {
                                if let Some(val) = event.get("_ingest._value.is_deleted") {
                                    let converted =
                                        convert_value(val, "boolean").map_err(|message| {
                                            TransformError::ParseError {
                                                path: "_ingest._value.is_deleted".into(),
                                                message,
                                            }
                                        })?;
                                    event.set("_ingest._value.is_deleted", converted)?;
                                }
                            }
                            Ok(())
                        })() {
                            event.set("_ingest.on_failure_message", err.to_string())?;
                            event.set("_ingest.on_failure_processor_type", "convert")?;
                            event.set(
                                "_ingest.on_failure_processor_tag",
                                "convert_malware_files_is_deleted_to_boolean",
                            )?;
                            event.remove("_ingest._value.is_deleted");
                            event.append("error.message", json!(format!("Processor {} with tag {} in pipeline {} failed with message: {}", event.get("_ingest.on_failure_processor_type").map_or_else(String::new, template_to_string), event.get("_ingest.on_failure_processor_tag").map_or_else(String::new, template_to_string), event.get("_ingest.pipeline").map_or_else(String::new, template_to_string), event.get("_ingest.on_failure_message").map_or_else(String::new, template_to_string))))?;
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
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.malware")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.malware", |event| {
                if event.has_value("_ingest._value.files") {
                    foreach_array(event, "_ingest._value.files", |event| {
                        // on_failure: 2 handler(s)
                        if let Err(err) = (|| -> Result<()> {
                            if event.has_value("_ingest._value.is_encrypted") {
                                if let Some(val) = event.get("_ingest._value.is_encrypted") {
                                    let converted =
                                        convert_value(val, "boolean").map_err(|message| {
                                            TransformError::ParseError {
                                                path: "_ingest._value.is_encrypted".into(),
                                                message,
                                            }
                                        })?;
                                    event.set("_ingest._value.is_encrypted", converted)?;
                                }
                            }
                            Ok(())
                        })() {
                            event.set("_ingest.on_failure_message", err.to_string())?;
                            event.set("_ingest.on_failure_processor_type", "convert")?;
                            event.set(
                                "_ingest.on_failure_processor_tag",
                                "convert_malware_files_is_encrypted_to_boolean",
                            )?;
                            event.remove("_ingest._value.is_encrypted");
                            event.append("error.message", json!(format!("Processor {} with tag {} in pipeline {} failed with message: {}", event.get("_ingest.on_failure_processor_type").map_or_else(String::new, template_to_string), event.get("_ingest.on_failure_processor_tag").map_or_else(String::new, template_to_string), event.get("_ingest.pipeline").map_or_else(String::new, template_to_string), event.get("_ingest.on_failure_message").map_or_else(String::new, template_to_string))))?;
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
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.malware")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.malware", |event| {
                if event.has_value("_ingest._value.files") {
                    foreach_array(event, "_ingest._value.files", |event| {
                        // on_failure: 2 handler(s)
                        if let Err(err) = (|| -> Result<()> {
                            if event.has_value("_ingest._value.is_system") {
                                if let Some(val) = event.get("_ingest._value.is_system") {
                                    let converted =
                                        convert_value(val, "boolean").map_err(|message| {
                                            TransformError::ParseError {
                                                path: "_ingest._value.is_system".into(),
                                                message,
                                            }
                                        })?;
                                    event.set("_ingest._value.is_system", converted)?;
                                }
                            }
                            Ok(())
                        })() {
                            event.set("_ingest.on_failure_message", err.to_string())?;
                            event.set("_ingest.on_failure_processor_type", "convert")?;
                            event.set(
                                "_ingest.on_failure_processor_tag",
                                "convert_malware_files_is_system_to_boolean",
                            )?;
                            event.remove("_ingest._value.is_system");
                            event.append("error.message", json!(format!("Processor {} with tag {} in pipeline {} failed with message: {}", event.get("_ingest.on_failure_processor_type").map_or_else(String::new, template_to_string), event.get("_ingest.on_failure_processor_tag").map_or_else(String::new, template_to_string), event.get("_ingest.pipeline").map_or_else(String::new, template_to_string), event.get("_ingest.on_failure_message").map_or_else(String::new, template_to_string))))?;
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
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.malware")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.malware", |event| {
                if event.has_value("_ingest._value.files") {
                    foreach_array(event, "_ingest._value.files", |event| {
                        // on_failure: 1 handler(s)
                        if let Err(err) = (|| -> Result<()> {
                            if let Some(date_str) =
                                event.get_as_string("_ingest._value.modified_time_dt")
                            {
                                let parsed = parse_date_or_error(
                                    "_ingest._value.modified_time_dt",
                                    &date_str,
                                    &[
                                        "ISO8601",
                                        "UNIX_MS",
                                        "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                                    ],
                                    None,
                                    None,
                                )?;
                                event.set("_ingest._value.modified_time_dt", parsed)?;
                            }
                            Ok(())
                        })() {
                            event.set("_ingest.on_failure_message", err.to_string())?;
                            event.set("_ingest.on_failure_processor_type", "date")?;
                            event.set(
                                "_ingest.on_failure_processor_tag",
                                "date_malware_files_modified_time_dt",
                            )?;
                            event.remove("_ingest._value.modified_time_dt");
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
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.malware")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.malware", |event| {
                if event.has_value("_ingest._value.files") {
                    foreach_array(event, "_ingest._value.files", |event| {
                        // on_failure: 1 handler(s)
                        if let Err(err) = (|| -> Result<()> {
                            if let Some(date_str) =
                                event.get_as_string("_ingest._value.modified_time")
                            {
                                let parsed = parse_date_or_error(
                                    "_ingest._value.modified_time",
                                    &date_str,
                                    &["UNIX_MS"],
                                    None,
                                    None,
                                )?;
                                event.set("_ingest._value.modified_time", parsed)?;
                            }
                            Ok(())
                        })() {
                            event.set("_ingest.on_failure_message", err.to_string())?;
                            event.set("_ingest.on_failure_processor_type", "date")?;
                            event.set(
                                "_ingest.on_failure_processor_tag",
                                "date_malware_files_modified_time",
                            )?;
                            event.remove("_ingest._value.modified_time");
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
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.malware")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.malware", |event| {
                if event.has_value("_ingest._value.files") {
                    foreach_array(event, "_ingest._value.files", |event| {
                        // on_failure: 2 handler(s)
                        if let Err(err) = (|| -> Result<()> {
                            if event.has_value("_ingest._value.size") {
                                if let Some(val) = event.get("_ingest._value.size") {
                                    let converted =
                                        convert_value(val, "long").map_err(|message| {
                                            TransformError::ParseError {
                                                path: "_ingest._value.size".into(),
                                                message,
                                            }
                                        })?;
                                    event.set("_ingest._value.size", converted)?;
                                }
                            }
                            Ok(())
                        })() {
                            event.set("_ingest.on_failure_message", err.to_string())?;
                            event.set("_ingest.on_failure_processor_type", "convert")?;
                            event.set(
                                "_ingest.on_failure_processor_tag",
                                "convert_malware_files_size_to_long",
                            )?;
                            event.remove("_ingest._value.size");
                            event.append("error.message", json!(format!("Processor {} with tag {} in pipeline {} failed with message: {}", event.get("_ingest.on_failure_processor_type").map_or_else(String::new, template_to_string), event.get("_ingest.on_failure_processor_tag").map_or_else(String::new, template_to_string), event.get("_ingest.pipeline").map_or_else(String::new, template_to_string), event.get("_ingest.on_failure_message").map_or_else(String::new, template_to_string))))?;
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
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.malware")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.malware", |event| {
                if event.has_value("_ingest._value.files") {
                    foreach_array(event, "_ingest._value.files", |event| {
                        if event.has_value("_ingest._value.type_id") {
                            if let Some(val) = event.get("_ingest._value.type_id") {
                                let converted =
                                    convert_value(val, "string").map_err(|message| {
                                        TransformError::ParseError {
                                            path: "_ingest._value.type_id".into(),
                                            message,
                                        }
                                    })?;
                                event.set("_ingest._value.type_id", converted)?;
                            }
                        }
                        Ok(())
                    })?;
                }
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.malware")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.malware", |event| {
                // on_failure: 2 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if event.has_value("_ingest._value.num_infected") {
                        if let Some(val) = event.get("_ingest._value.num_infected") {
                            let converted = convert_value(val, "long").map_err(|message| {
                                TransformError::ParseError {
                                    path: "_ingest._value.num_infected".into(),
                                    message,
                                }
                            })?;
                            event.set("_ingest._value.num_infected", converted)?;
                        }
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "convert")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "convert_malware_num_infected_to_long",
                    )?;
                    event.remove("_ingest._value.num_infected");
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
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.malware")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.malware", |event| {
                if event.has_value("_ingest._value.severity_id") {
                    if let Some(val) = event.get("_ingest._value.severity_id") {
                        let converted = convert_value(val, "string").map_err(|message| {
                            TransformError::ParseError {
                                path: "_ingest._value.severity_id".into(),
                                message,
                            }
                        })?;
                        event.set("_ingest._value.severity_id", converted)?;
                    }
                }
                Ok(())
            })?;
        }
        // End nested pipeline: "pipeline_object_malware"
    }

    let _cond = {
        event.has_value("aws_securityhub.finding.class_uid")
            && ["2002", "2003", "2004", "2006"].contains(
                &event
                    .get_str("aws_securityhub.finding.class_uid")
                    .unwrap_or(""),
            )
            && event
                .get("aws_securityhub.finding.osint")
                .is_some_and(|v| v.is_array())
    };
    if _cond {
        // Begin nested pipeline: "pipeline_object_osint"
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
        // End nested pipeline: "pipeline_object_osint"
    }

    *ran_to_end = true;
    Ok(TransformResult::Continue)
}

fn steps_8(event: &mut dfe_runtime::Event, ran_to_end: &mut bool) -> Result<TransformResult> {
    let _cond = {
        event.has_value("aws_securityhub.finding.class_uid")
            && ["2002", "2003", "2004", "2006"].contains(
                &event
                    .get_str("aws_securityhub.finding.class_uid")
                    .unwrap_or(""),
            )
            && event
                .get("aws_securityhub.finding.resources")
                .is_some_and(|v| v.is_array())
    };
    if _cond {
        // Begin nested pipeline: "pipeline_object_resources"
        let _cond = {
            event
                .get("aws_securityhub.finding.resources")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.resources", |event| {
                if event.has_value("_ingest._value.agent_list") {
                    foreach_array(event, "_ingest._value.agent_list", |event| {
                        if event.has_value("_ingest._value.type_id") {
                            if let Some(val) = event.get("_ingest._value.type_id") {
                                let converted =
                                    convert_value(val, "string").map_err(|message| {
                                        TransformError::ParseError {
                                            path: "_ingest._value.type_id".into(),
                                            message,
                                        }
                                    })?;
                                event.set("_ingest._value.type_id", converted)?;
                            }
                        }
                        Ok(())
                    })?;
                }
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.resources")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.resources", |event| {
                // on_failure: 1 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if let Some(date_str) = event.get_as_string("_ingest._value.created_time_dt") {
                        let parsed = parse_date_or_error(
                            "_ingest._value.created_time_dt",
                            &date_str,
                            &[
                                "ISO8601",
                                "UNIX_MS",
                                "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                            ],
                            None,
                            None,
                        )?;
                        event.set("_ingest._value.created_time_dt", parsed)?;
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "date")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "date_resources_created_time_dt",
                    )?;
                    event.remove("_ingest._value.created_time_dt");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.resources")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.resources", |event| {
                // on_failure: 1 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if let Some(date_str) = event.get_as_string("_ingest._value.created_time") {
                        let parsed = parse_date_or_error(
                            "_ingest._value.created_time",
                            &date_str,
                            &["UNIX_MS"],
                            None,
                            None,
                        )?;
                        event.set("_ingest._value.created_time", parsed)?;
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "date")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "date_resources_created_time",
                    )?;
                    event.remove("_ingest._value.created_time");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.resources")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.resources", |event| {
                if event.has_value("_ingest._value.data_classifications") {
                    foreach_array(event, "_ingest._value.data_classifications", |event| {
                        if event.has_value("_ingest._value.category_id") {
                            if let Some(val) = event.get("_ingest._value.category_id") {
                                let converted =
                                    convert_value(val, "string").map_err(|message| {
                                        TransformError::ParseError {
                                            path: "_ingest._value.category_id".into(),
                                            message,
                                        }
                                    })?;
                                event.set("_ingest._value.category_id", converted)?;
                            }
                        }
                        Ok(())
                    })?;
                }
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.resources")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.resources", |event| {
                if event.has_value("_ingest._value.data_classifications") {
                    foreach_array(event, "_ingest._value.data_classifications", |event| {
                        if event.has_value("_ingest._value.confidentiality_id") {
                            if let Some(val) = event.get("_ingest._value.confidentiality_id") {
                                let converted =
                                    convert_value(val, "string").map_err(|message| {
                                        TransformError::ParseError {
                                            path: "_ingest._value.confidentiality_id".into(),
                                            message,
                                        }
                                    })?;
                                event.set("_ingest._value.confidentiality_id", converted)?;
                            }
                        }
                        Ok(())
                    })?;
                }
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.resources")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.resources", |event| {
                if event.has_value("_ingest._value.data_classifications") {
                    foreach_array(event, "_ingest._value.data_classifications", |event| {
                        // on_failure: 2 handler(s)
                        if let Err(err) = (|| -> Result<()> {
                            if event.has_value("_ingest._value.size") {
                                if let Some(val) = event.get("_ingest._value.size") {
                                    let converted =
                                        convert_value(val, "long").map_err(|message| {
                                            TransformError::ParseError {
                                                path: "_ingest._value.size".into(),
                                                message,
                                            }
                                        })?;
                                    event.set("_ingest._value.size", converted)?;
                                }
                            }
                            Ok(())
                        })() {
                            event.set("_ingest.on_failure_message", err.to_string())?;
                            event.set("_ingest.on_failure_processor_type", "convert")?;
                            event.set(
                                "_ingest.on_failure_processor_tag",
                                "convert_resources_data_classifications_size_to_long",
                            )?;
                            event.remove("_ingest._value.size");
                            event.append("error.message", json!(format!("Processor {} with tag {} in pipeline {} failed with message: {}", event.get("_ingest.on_failure_processor_type").map_or_else(String::new, template_to_string), event.get("_ingest.on_failure_processor_tag").map_or_else(String::new, template_to_string), event.get("_ingest.on_failure_pipeline").map_or_else(String::new, template_to_string), event.get("_ingest.on_failure_message").map_or_else(String::new, template_to_string))))?;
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
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.resources")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.resources", |event| {
                if event.has_value("_ingest._value.data_classifications") {
                    foreach_array(event, "_ingest._value.data_classifications", |event| {
                        if event.has_value("_ingest._value.status_id") {
                            if let Some(val) = event.get("_ingest._value.status_id") {
                                let converted =
                                    convert_value(val, "string").map_err(|message| {
                                        TransformError::ParseError {
                                            path: "_ingest._value.status_id".into(),
                                            message,
                                        }
                                    })?;
                                event.set("_ingest._value.status_id", converted)?;
                            }
                        }
                        Ok(())
                    })?;
                }
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.resources")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.resources", |event| {
                if event.has_value("_ingest._value.data_classifications") {
                    foreach_array(event, "_ingest._value.data_classifications", |event| {
                        // on_failure: 2 handler(s)
                        if let Err(err) = (|| -> Result<()> {
                            if event.has_value("_ingest._value.total") {
                                if let Some(val) = event.get("_ingest._value.total") {
                                    let converted =
                                        convert_value(val, "long").map_err(|message| {
                                            TransformError::ParseError {
                                                path: "_ingest._value.total".into(),
                                                message,
                                            }
                                        })?;
                                    event.set("_ingest._value.total", converted)?;
                                }
                            }
                            Ok(())
                        })() {
                            event.set("_ingest.on_failure_message", err.to_string())?;
                            event.set("_ingest.on_failure_processor_type", "convert")?;
                            event.set(
                                "_ingest.on_failure_processor_tag",
                                "convert_resources_data_classifications_total_to_long",
                            )?;
                            event.remove("_ingest._value.total");
                            event.append("error.message", json!(format!("Processor {} with tag {} in pipeline {} failed with message: {}", event.get("_ingest.on_failure_processor_type").map_or_else(String::new, template_to_string), event.get("_ingest.on_failure_processor_tag").map_or_else(String::new, template_to_string), event.get("_ingest.on_failure_pipeline").map_or_else(String::new, template_to_string), event.get("_ingest.on_failure_message").map_or_else(String::new, template_to_string))))?;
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
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.resources")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.resources", |event| {
                // on_failure: 2 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if event.has_value("_ingest._value.data.awsEc2InstanceDetails.ipV4Addresses") {
                        if let Some(val) =
                            event.get("_ingest._value.data.awsEc2InstanceDetails.ipV4Addresses")
                        {
                            let converted = convert_value(val, "ip").map_err(|message| {
                                TransformError::ParseError {
                                    path: "_ingest._value.data.awsEc2InstanceDetails.ipV4Addresses"
                                        .into(),
                                    message,
                                }
                            })?;
                            event.set(
                                "_ingest._value.data.awsEc2InstanceDetails.ipV4Addresses",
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
                        "convert_resources_data_awsEc2InstanceDetails_ipV4Addresses_to_ip",
                    )?;
                    event.remove("_ingest._value.data.awsEc2InstanceDetails.ipV4Addresses");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.resources")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.resources", |event| {
                // on_failure: 2 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if event.has_value("_ingest._value.data.awsEc2InstanceDetails.ipV6Addresses") {
                        if let Some(val) =
                            event.get("_ingest._value.data.awsEc2InstanceDetails.ipV6Addresses")
                        {
                            let converted = convert_value(val, "ip").map_err(|message| {
                                TransformError::ParseError {
                                    path: "_ingest._value.data.awsEc2InstanceDetails.ipV6Addresses"
                                        .into(),
                                    message,
                                }
                            })?;
                            event.set(
                                "_ingest._value.data.awsEc2InstanceDetails.ipV6Addresses",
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
                        "convert_resources_data_awsEc2InstanceDetails_ipV6Addresses_to_ip",
                    )?;
                    event.remove("_ingest._value.data.awsEc2InstanceDetails.ipV6Addresses");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.resources")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.resources", |event| {
                // on_failure: 1 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if let Some(date_str) =
                        event.get_as_string("_ingest._value.data.awsEc2InstanceDetails.launchedAt")
                    {
                        let parsed = parse_date_or_error(
                            "_ingest._value.data.awsEc2InstanceDetails.launchedAt",
                            &date_str,
                            &[
                                "ISO8601",
                                "UNIX_MS",
                                "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                            ],
                            None,
                            None,
                        )?;
                        event.set(
                            "_ingest._value.data.awsEc2InstanceDetails.launchedAt",
                            parsed,
                        )?;
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "date")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "date_resources_data_awsEc2InstanceDetails_launchedAt",
                    )?;
                    event.remove("_ingest._value.data.awsEc2InstanceDetails.launchedAt");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.resources")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.resources", |event| {
                // on_failure: 1 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if let Some(date_str) = event.get_as_string(
                        "_ingest._value.data.awsLambdaFunctionDetails.lastModifiedAt",
                    ) {
                        let parsed = parse_date_or_error(
                            "_ingest._value.data.awsLambdaFunctionDetails.lastModifiedAt",
                            &date_str,
                            &[
                                "ISO8601",
                                "UNIX_MS",
                                "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                            ],
                            None,
                            None,
                        )?;
                        event.set(
                            "_ingest._value.data.awsLambdaFunctionDetails.lastModifiedAt",
                            parsed,
                        )?;
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "date")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "date_resources_data_awsLambdaFunctionDetails_lastModifiedAt",
                    )?;
                    event.remove("_ingest._value.data.awsLambdaFunctionDetails.lastModifiedAt");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.resources")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.resources", |event| {
                // on_failure: 2 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if event.has_value("_ingest._value.ip") {
                        if let Some(val) = event.get("_ingest._value.ip") {
                            let converted = convert_value(val, "ip").map_err(|message| {
                                TransformError::ParseError {
                                    path: "_ingest._value.ip".into(),
                                    message,
                                }
                            })?;
                            event.set("_ingest._value.ip", converted)?;
                        }
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "convert")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "convert_resources_ip_to_ip",
                    )?;
                    event.remove("_ingest._value.ip");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.resources")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.resources", |event| {
                // on_failure: 2 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if event.has_value("_ingest._value.is_backed_up") {
                        if let Some(val) = event.get("_ingest._value.is_backed_up") {
                            let converted = convert_value(val, "boolean").map_err(|message| {
                                TransformError::ParseError {
                                    path: "_ingest._value.is_backed_up".into(),
                                    message,
                                }
                            })?;
                            event.set("_ingest._value.is_backed_up", converted)?;
                        }
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "convert")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "convert_resources_is_backed_up_to_boolean",
                    )?;
                    event.remove("_ingest._value.is_backed_up");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.resources")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.resources", |event| {
                // on_failure: 1 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if let Some(date_str) = event.get_as_string("_ingest._value.modified_time_dt") {
                        let parsed = parse_date_or_error(
                            "_ingest._value.modified_time_dt",
                            &date_str,
                            &[
                                "ISO8601",
                                "UNIX_MS",
                                "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                            ],
                            None,
                            None,
                        )?;
                        event.set("_ingest._value.modified_time_dt", parsed)?;
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "date")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "date_resources_modified_time_dt",
                    )?;
                    event.remove("_ingest._value.modified_time_dt");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.resources")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.resources", |event| {
                // on_failure: 1 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if let Some(date_str) = event.get_as_string("_ingest._value.modified_time") {
                        let parsed = parse_date_or_error(
                            "_ingest._value.modified_time",
                            &date_str,
                            &["UNIX_MS"],
                            None,
                            None,
                        )?;
                        event.set("_ingest._value.modified_time", parsed)?;
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "date")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "date_resources_modified_time",
                    )?;
                    event.remove("_ingest._value.modified_time");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.resources")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.resources", |event| {
                // on_failure: 2 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if event.has_value("_ingest._value.owner.has_mfa") {
                        if let Some(val) = event.get("_ingest._value.owner.has_mfa") {
                            let converted = convert_value(val, "boolean").map_err(|message| {
                                TransformError::ParseError {
                                    path: "_ingest._value.owner.has_mfa".into(),
                                    message,
                                }
                            })?;
                            event.set("_ingest._value.owner.has_mfa", converted)?;
                        }
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "convert")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "convert_resources_owner_has_mfa_to_boolean",
                    )?;
                    event.remove("_ingest._value.owner.has_mfa");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.resources")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.resources", |event| {
                if event.has_value("_ingest._value.owner.risk_level_id") {
                    if let Some(val) = event.get("_ingest._value.owner.risk_level_id") {
                        let converted = convert_value(val, "string").map_err(|message| {
                            TransformError::ParseError {
                                path: "_ingest._value.owner.risk_level_id".into(),
                                message,
                            }
                        })?;
                        event.set("_ingest._value.owner.risk_level_id", converted)?;
                    }
                }
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.resources")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.resources", |event| {
                if event.has_value("_ingest._value.owner.type_id") {
                    if let Some(val) = event.get("_ingest._value.owner.type_id") {
                        let converted = convert_value(val, "string").map_err(|message| {
                            TransformError::ParseError {
                                path: "_ingest._value.owner.type_id".into(),
                                message,
                            }
                        })?;
                        event.set("_ingest._value.owner.type_id", converted)?;
                    }
                }
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.resources")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.resources", |event| {
                // on_failure: 2 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if event.has_value("_ingest._value.owner.risk_score") {
                        if let Some(val) = event.get("_ingest._value.owner.risk_score") {
                            let converted = convert_value(val, "long").map_err(|message| {
                                TransformError::ParseError {
                                    path: "_ingest._value.owner.risk_score".into(),
                                    message,
                                }
                            })?;
                            event.set("_ingest._value.owner.risk_score", converted)?;
                        }
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "convert")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "convert_resources_owner_risk_score_to_long",
                    )?;
                    event.remove("_ingest._value.owner.risk_score");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.resources")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.resources", |event| {
                // on_failure: 2 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if event.has_value("_ingest._value.resource_relationship.is_directed") {
                        if let Some(val) =
                            event.get("_ingest._value.resource_relationship.is_directed")
                        {
                            let converted = convert_value(val, "boolean").map_err(|message| {
                                TransformError::ParseError {
                                    path: "_ingest._value.resource_relationship.is_directed".into(),
                                    message,
                                }
                            })?;
                            event.set(
                                "_ingest._value.resource_relationship.is_directed",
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
                        "convert_resources_resource_relationship_is_directed_to_boolean",
                    )?;
                    event.remove("_ingest._value.resource_relationship.is_directed");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.resources")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.resources", |event| {
                if event.has_value("_ingest._value.resource_relationship.query_language_id") {
                    if let Some(val) =
                        event.get("_ingest._value.resource_relationship.query_language_id")
                    {
                        let converted = convert_value(val, "string").map_err(|message| {
                            TransformError::ParseError {
                                path: "_ingest._value.resource_relationship.query_language_id"
                                    .into(),
                                message,
                            }
                        })?;
                        event.set(
                            "_ingest._value.resource_relationship.query_language_id",
                            converted,
                        )?;
                    }
                }
                Ok(())
            })?;
        }
        // End nested pipeline: "pipeline_object_resources"
    }

    let _cond = {
        event.has_value("aws_securityhub.finding.class_uid")
            && ["2002", "2004"].contains(
                &event
                    .get_str("aws_securityhub.finding.class_uid")
                    .unwrap_or(""),
            )
            && event
                .get("aws_securityhub.finding.vulnerabilities")
                .is_some_and(|v| v.is_array())
    };
    if _cond {
        // Begin nested pipeline: "pipeline_object_vulnerabilities"
        let _cond = {
            event
                .get("aws_securityhub.finding.vulnerabilities")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.vulnerabilities", |event| {
                // on_failure: 1 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if let Some(date_str) =
                        event.get_as_string("_ingest._value.advisory.created_time_dt")
                    {
                        let parsed = parse_date_or_error(
                            "_ingest._value.advisory.created_time_dt",
                            &date_str,
                            &[
                                "ISO8601",
                                "UNIX_MS",
                                "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                            ],
                            None,
                            None,
                        )?;
                        event.set("_ingest._value.advisory.created_time_dt", parsed)?;
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "date")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "date_vulnerabilities_advisory_created_time_dt",
                    )?;
                    event.remove("_ingest._value.advisory.created_time_dt");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.vulnerabilities")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.vulnerabilities", |event| {
                // on_failure: 1 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if let Some(date_str) =
                        event.get_as_string("_ingest._value.advisory.created_time")
                    {
                        let parsed = parse_date_or_error(
                            "_ingest._value.advisory.created_time",
                            &date_str,
                            &["UNIX_MS"],
                            None,
                            None,
                        )?;
                        event.set("_ingest._value.advisory.created_time", parsed)?;
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "date")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "date_vulnerabilities_advisory_created_time",
                    )?;
                    event.remove("_ingest._value.advisory.created_time");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.vulnerabilities")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.vulnerabilities", |event| {
                if event.has_value("_ingest._value.advisory.install_state_id") {
                    if let Some(val) = event.get("_ingest._value.advisory.install_state_id") {
                        let converted = convert_value(val, "string").map_err(|message| {
                            TransformError::ParseError {
                                path: "_ingest._value.advisory.install_state_id".into(),
                                message,
                            }
                        })?;
                        event.set("_ingest._value.advisory.install_state_id", converted)?;
                    }
                }
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.vulnerabilities")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.vulnerabilities", |event| {
                // on_failure: 2 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if event.has_value("_ingest._value.advisory.is_superseded") {
                        if let Some(val) = event.get("_ingest._value.advisory.is_superseded") {
                            let converted = convert_value(val, "boolean").map_err(|message| {
                                TransformError::ParseError {
                                    path: "_ingest._value.advisory.is_superseded".into(),
                                    message,
                                }
                            })?;
                            event.set("_ingest._value.advisory.is_superseded", converted)?;
                        }
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "convert")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "convert_vulnerabilities_advisory_is_superseded_to_boolean",
                    )?;
                    event.remove("_ingest._value.advisory.is_superseded");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.vulnerabilities")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.vulnerabilities", |event| {
                // on_failure: 1 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if let Some(date_str) =
                        event.get_as_string("_ingest._value.advisory.modified_time_dt")
                    {
                        let parsed = parse_date_or_error(
                            "_ingest._value.advisory.modified_time_dt",
                            &date_str,
                            &[
                                "ISO8601",
                                "UNIX_MS",
                                "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                            ],
                            None,
                            None,
                        )?;
                        event.set("_ingest._value.advisory.modified_time_dt", parsed)?;
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "date")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "date_vulnerabilities_advisory_modified_time_dt",
                    )?;
                    event.remove("_ingest._value.advisory.modified_time_dt");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.vulnerabilities")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.vulnerabilities", |event| {
                // on_failure: 1 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if let Some(date_str) =
                        event.get_as_string("_ingest._value.advisory.modified_time")
                    {
                        let parsed = parse_date_or_error(
                            "_ingest._value.advisory.modified_time",
                            &date_str,
                            &["UNIX_MS"],
                            None,
                            None,
                        )?;
                        event.set("_ingest._value.advisory.modified_time", parsed)?;
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "date")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "date_vulnerabilities_advisory_modified_time",
                    )?;
                    event.remove("_ingest._value.advisory.modified_time");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.vulnerabilities")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.vulnerabilities", |event| {
                // on_failure: 2 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if event.has_value("_ingest._value.advisory.size") {
                        if let Some(val) = event.get("_ingest._value.advisory.size") {
                            let converted = convert_value(val, "long").map_err(|message| {
                                TransformError::ParseError {
                                    path: "_ingest._value.advisory.size".into(),
                                    message,
                                }
                            })?;
                            event.set("_ingest._value.advisory.size", converted)?;
                        }
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "convert")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "convert_vulnerabilities_advisory_size_to_long",
                    )?;
                    event.remove("_ingest._value.advisory.size");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.vulnerabilities")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.vulnerabilities", |event| {
                if event.has_value("_ingest._value.affected_code") {
                    foreach_array(event, "_ingest._value.affected_code", |event| {
                        // on_failure: 2 handler(s)
                        if let Err(err) = (|| -> Result<()> {
                            if event.has_value("_ingest._value.end_column") {
                                if let Some(val) = event.get("_ingest._value.end_column") {
                                    let converted =
                                        convert_value(val, "long").map_err(|message| {
                                            TransformError::ParseError {
                                                path: "_ingest._value.end_column".into(),
                                                message,
                                            }
                                        })?;
                                    event.set("_ingest._value.end_column", converted)?;
                                }
                            }
                            Ok(())
                        })() {
                            event.set("_ingest.on_failure_message", err.to_string())?;
                            event.set("_ingest.on_failure_processor_type", "convert")?;
                            event.set(
                                "_ingest.on_failure_processor_tag",
                                "convert_vulnerabilities_affected_code_end_column_to_long",
                            )?;
                            event.remove("_ingest._value.end_column");
                            event.append("error.message", json!(format!("Processor {} with tag {} in pipeline {} failed with message: {}", event.get("_ingest.on_failure_processor_type").map_or_else(String::new, template_to_string), event.get("_ingest.on_failure_processor_tag").map_or_else(String::new, template_to_string), event.get("_ingest.on_failure_pipeline").map_or_else(String::new, template_to_string), event.get("_ingest.on_failure_message").map_or_else(String::new, template_to_string))))?;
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
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.vulnerabilities")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.vulnerabilities", |event| {
                if event.has_value("_ingest._value.affected_code") {
                    foreach_array(event, "_ingest._value.affected_code", |event| {
                        // on_failure: 2 handler(s)
                        if let Err(err) = (|| -> Result<()> {
                            if event.has_value("_ingest._value.end_line") {
                                if let Some(val) = event.get("_ingest._value.end_line") {
                                    let converted =
                                        convert_value(val, "long").map_err(|message| {
                                            TransformError::ParseError {
                                                path: "_ingest._value.end_line".into(),
                                                message,
                                            }
                                        })?;
                                    event.set("_ingest._value.end_line", converted)?;
                                }
                            }
                            Ok(())
                        })() {
                            event.set("_ingest.on_failure_message", err.to_string())?;
                            event.set("_ingest.on_failure_processor_type", "convert")?;
                            event.set(
                                "_ingest.on_failure_processor_tag",
                                "convert_vulnerabilities_affected_code_end_line_to_long",
                            )?;
                            event.remove("_ingest._value.end_line");
                            event.append("error.message", json!(format!("Processor {} with tag {} in pipeline {} failed with message: {}", event.get("_ingest.on_failure_processor_type").map_or_else(String::new, template_to_string), event.get("_ingest.on_failure_processor_tag").map_or_else(String::new, template_to_string), event.get("_ingest.on_failure_pipeline").map_or_else(String::new, template_to_string), event.get("_ingest.on_failure_message").map_or_else(String::new, template_to_string))))?;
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
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.vulnerabilities")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.vulnerabilities", |event| {
                if event.has_value("_ingest._value.affected_code") {
                    foreach_array(event, "_ingest._value.affected_code", |event| {
                        // on_failure: 2 handler(s)
                        if let Err(err) = (|| -> Result<()> {
                            if event.has_value("_ingest._value.start_column") {
                                if let Some(val) = event.get("_ingest._value.start_column") {
                                    let converted =
                                        convert_value(val, "long").map_err(|message| {
                                            TransformError::ParseError {
                                                path: "_ingest._value.start_column".into(),
                                                message,
                                            }
                                        })?;
                                    event.set("_ingest._value.start_column", converted)?;
                                }
                            }
                            Ok(())
                        })() {
                            event.set("_ingest.on_failure_message", err.to_string())?;
                            event.set("_ingest.on_failure_processor_type", "convert")?;
                            event.set(
                                "_ingest.on_failure_processor_tag",
                                "convert_vulnerabilities_affected_code_start_column_to_long",
                            )?;
                            event.remove("_ingest._value.start_column");
                            event.append("error.message", json!(format!("Processor {} with tag {} in pipeline {} failed with message: {}", event.get("_ingest.on_failure_processor_type").map_or_else(String::new, template_to_string), event.get("_ingest.on_failure_processor_tag").map_or_else(String::new, template_to_string), event.get("_ingest.on_failure_pipeline").map_or_else(String::new, template_to_string), event.get("_ingest.on_failure_message").map_or_else(String::new, template_to_string))))?;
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
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.vulnerabilities")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.vulnerabilities", |event| {
                if event.has_value("_ingest._value.affected_code") {
                    foreach_array(event, "_ingest._value.affected_code", |event| {
                        // on_failure: 2 handler(s)
                        if let Err(err) = (|| -> Result<()> {
                            if event.has_value("_ingest._value.start_line") {
                                if let Some(val) = event.get("_ingest._value.start_line") {
                                    let converted =
                                        convert_value(val, "long").map_err(|message| {
                                            TransformError::ParseError {
                                                path: "_ingest._value.start_line".into(),
                                                message,
                                            }
                                        })?;
                                    event.set("_ingest._value.start_line", converted)?;
                                }
                            }
                            Ok(())
                        })() {
                            event.set("_ingest.on_failure_message", err.to_string())?;
                            event.set("_ingest.on_failure_processor_type", "convert")?;
                            event.set(
                                "_ingest.on_failure_processor_tag",
                                "convert_vulnerabilities_affected_code_start_line_to_long",
                            )?;
                            event.remove("_ingest._value.start_line");
                            event.append("error.message", json!(format!("Processor {} with tag {} in pipeline {} failed with message: {}", event.get("_ingest.on_failure_processor_type").map_or_else(String::new, template_to_string), event.get("_ingest.on_failure_processor_tag").map_or_else(String::new, template_to_string), event.get("_ingest.on_failure_pipeline").map_or_else(String::new, template_to_string), event.get("_ingest.on_failure_message").map_or_else(String::new, template_to_string))))?;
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
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.vulnerabilities")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.vulnerabilities", |event| {
                if event.has_value("_ingest._value.affected_packages") {
                    foreach_array(event, "_ingest._value.affected_packages", |event| {
                        // on_failure: 2 handler(s)
                        if let Err(err) = (|| -> Result<()> {
                            if event.has_value("_ingest._value.epoch") {
                                if let Some(val) = event.get("_ingest._value.epoch") {
                                    let converted =
                                        convert_value(val, "long").map_err(|message| {
                                            TransformError::ParseError {
                                                path: "_ingest._value.epoch".into(),
                                                message,
                                            }
                                        })?;
                                    event.set("_ingest._value.epoch", converted)?;
                                }
                            }
                            Ok(())
                        })() {
                            event.set("_ingest.on_failure_message", err.to_string())?;
                            event.set("_ingest.on_failure_processor_type", "convert")?;
                            event.set(
                                "_ingest.on_failure_processor_tag",
                                "convert_vulnerabilities_affected_packages_epoch_to_long",
                            )?;
                            event.remove("_ingest._value.epoch");
                            event.append("error.message", json!(format!("Processor {} with tag {} in pipeline {} failed with message: {}", event.get("_ingest.on_failure_processor_type").map_or_else(String::new, template_to_string), event.get("_ingest.on_failure_processor_tag").map_or_else(String::new, template_to_string), event.get("_ingest.on_failure_pipeline").map_or_else(String::new, template_to_string), event.get("_ingest.on_failure_message").map_or_else(String::new, template_to_string))))?;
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
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.vulnerabilities")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.vulnerabilities", |event| {
                if event.has_value("_ingest._value.affected_packages") {
                    foreach_array(event, "_ingest._value.affected_packages", |event| {
                        if event.has_value("_ingest._value.type_id") {
                            if let Some(val) = event.get("_ingest._value.type_id") {
                                let converted =
                                    convert_value(val, "string").map_err(|message| {
                                        TransformError::ParseError {
                                            path: "_ingest._value.type_id".into(),
                                            message,
                                        }
                                    })?;
                                event.set("_ingest._value.type_id", converted)?;
                            }
                        }
                        Ok(())
                    })?;
                }
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.vulnerabilities")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.vulnerabilities", |event| {
                // on_failure: 1 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if let Some(date_str) =
                        event.get_as_string("_ingest._value.cve.created_time_dt")
                    {
                        let parsed = parse_date_or_error(
                            "_ingest._value.cve.created_time_dt",
                            &date_str,
                            &[
                                "ISO8601",
                                "UNIX_MS",
                                "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                            ],
                            None,
                            None,
                        )?;
                        event.set("_ingest._value.cve.created_time_dt", parsed)?;
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "date")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "date_vulnerabilities_cve_created_time_dt",
                    )?;
                    event.remove("_ingest._value.cve.created_time_dt");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.vulnerabilities")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.vulnerabilities", |event| {
                // on_failure: 1 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if let Some(date_str) = event.get_as_string("_ingest._value.cve.created_time") {
                        let parsed = parse_date_or_error(
                            "_ingest._value.cve.created_time",
                            &date_str,
                            &["UNIX_MS"],
                            None,
                            None,
                        )?;
                        event.set("_ingest._value.cve.created_time", parsed)?;
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "date")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "date_vulnerabilities_cve_created_time",
                    )?;
                    event.remove("_ingest._value.cve.created_time");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.vulnerabilities")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.vulnerabilities", |event| {
                if event.has_value("_ingest._value.cve.cvss") {
                    foreach_array(event, "_ingest._value.cve.cvss", |event| {
                        // on_failure: 2 handler(s)
                        if let Err(err) = (|| -> Result<()> {
                            if event.has_value("_ingest._value.base_score") {
                                if let Some(val) = event.get("_ingest._value.base_score") {
                                    let converted =
                                        convert_value(val, "float").map_err(|message| {
                                            TransformError::ParseError {
                                                path: "_ingest._value.base_score".into(),
                                                message,
                                            }
                                        })?;
                                    event.set("_ingest._value.base_score", converted)?;
                                }
                            }
                            Ok(())
                        })() {
                            event.set("_ingest.on_failure_message", err.to_string())?;
                            event.set("_ingest.on_failure_processor_type", "convert")?;
                            event.set(
                                "_ingest.on_failure_processor_tag",
                                "convert_vulnerabilities_cve_cvss_base_score_to_float",
                            )?;
                            event.remove("_ingest._value.base_score");
                            event.append("error.message", json!(format!("Processor {} with tag {} in pipeline {} failed with message: {}", event.get("_ingest.on_failure_processor_type").map_or_else(String::new, template_to_string), event.get("_ingest.on_failure_processor_tag").map_or_else(String::new, template_to_string), event.get("_ingest.on_failure_pipeline").map_or_else(String::new, template_to_string), event.get("_ingest.on_failure_message").map_or_else(String::new, template_to_string))))?;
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
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.vulnerabilities")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.vulnerabilities", |event| {
                if event.has_value("_ingest._value.cve.cvss") {
                    foreach_array(event, "_ingest._value.cve.cvss", |event| {
                        // on_failure: 2 handler(s)
                        if let Err(err) = (|| -> Result<()> {
                            if event.has_value("_ingest._value.overall_score") {
                                if let Some(val) = event.get("_ingest._value.overall_score") {
                                    let converted =
                                        convert_value(val, "float").map_err(|message| {
                                            TransformError::ParseError {
                                                path: "_ingest._value.overall_score".into(),
                                                message,
                                            }
                                        })?;
                                    event.set("_ingest._value.overall_score", converted)?;
                                }
                            }
                            Ok(())
                        })() {
                            event.set("_ingest.on_failure_message", err.to_string())?;
                            event.set("_ingest.on_failure_processor_type", "convert")?;
                            event.set(
                                "_ingest.on_failure_processor_tag",
                                "convert_vulnerabilities_cve_cvss_overall_score_to_float",
                            )?;
                            event.remove("_ingest._value.overall_score");
                            event.append("error.message", json!(format!("Processor {} with tag {} in pipeline {} failed with message: {}", event.get("_ingest.on_failure_processor_type").map_or_else(String::new, template_to_string), event.get("_ingest.on_failure_processor_tag").map_or_else(String::new, template_to_string), event.get("_ingest.on_failure_pipeline").map_or_else(String::new, template_to_string), event.get("_ingest.on_failure_message").map_or_else(String::new, template_to_string))))?;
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
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.vulnerabilities")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.vulnerabilities", |event| {
                // on_failure: 1 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if let Some(date_str) =
                        event.get_as_string("_ingest._value.cve.epss.created_time_dt")
                    {
                        let parsed = parse_date_or_error(
                            "_ingest._value.cve.epss.created_time_dt",
                            &date_str,
                            &[
                                "ISO8601",
                                "UNIX_MS",
                                "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                            ],
                            None,
                            None,
                        )?;
                        event.set("_ingest._value.cve.epss.created_time_dt", parsed)?;
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "date")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "date_vulnerabilities_cve_epss_created_time_dt",
                    )?;
                    event.remove("_ingest._value.cve.epss.created_time_dt");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.vulnerabilities")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.vulnerabilities", |event| {
                // on_failure: 1 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if let Some(date_str) =
                        event.get_as_string("_ingest._value.cve.epss.created_time")
                    {
                        let parsed = parse_date_or_error(
                            "_ingest._value.cve.epss.created_time",
                            &date_str,
                            &["UNIX_MS"],
                            None,
                            None,
                        )?;
                        event.set("_ingest._value.cve.epss.created_time", parsed)?;
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "date")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "date_vulnerabilities_cve_epss_created_time",
                    )?;
                    event.remove("_ingest._value.cve.epss.created_time");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.vulnerabilities")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.vulnerabilities", |event| {
                // on_failure: 2 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if event.has_value("_ingest._value.cve.epss.percentile") {
                        if let Some(val) = event.get("_ingest._value.cve.epss.percentile") {
                            let converted = convert_value(val, "float").map_err(|message| {
                                TransformError::ParseError {
                                    path: "_ingest._value.cve.epss.percentile".into(),
                                    message,
                                }
                            })?;
                            event.set("_ingest._value.cve.epss.percentile", converted)?;
                        }
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "convert")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "convert_vulnerabilities_cve_epss_percentile_to_float",
                    )?;
                    event.remove("_ingest._value.cve.epss.percentile");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.vulnerabilities")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.vulnerabilities", |event| {
                // on_failure: 1 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if let Some(date_str) =
                        event.get_as_string("_ingest._value.cve.modified_time_dt")
                    {
                        let parsed = parse_date_or_error(
                            "_ingest._value.cve.modified_time_dt",
                            &date_str,
                            &[
                                "ISO8601",
                                "UNIX_MS",
                                "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                            ],
                            None,
                            None,
                        )?;
                        event.set("_ingest._value.cve.modified_time_dt", parsed)?;
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "date")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "date_vulnerabilities_cve_modified_time_dt",
                    )?;
                    event.remove("_ingest._value.cve.modified_time_dt");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.vulnerabilities")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.vulnerabilities", |event| {
                // on_failure: 1 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if let Some(date_str) = event.get_as_string("_ingest._value.cve.modified_time")
                    {
                        let parsed = parse_date_or_error(
                            "_ingest._value.cve.modified_time",
                            &date_str,
                            &["UNIX_MS"],
                            None,
                            None,
                        )?;
                        event.set("_ingest._value.cve.modified_time", parsed)?;
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "date")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "date_vulnerabilities_cve_modified_time",
                    )?;
                    event.remove("_ingest._value.cve.modified_time");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.vulnerabilities")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.vulnerabilities", |event| {
                // on_failure: 1 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if let Some(date_str) =
                        event.get_as_string("_ingest._value.exploit_last_seen_time_dt")
                    {
                        let parsed = parse_date_or_error(
                            "_ingest._value.exploit_last_seen_time_dt",
                            &date_str,
                            &[
                                "ISO8601",
                                "UNIX_MS",
                                "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                            ],
                            None,
                            None,
                        )?;
                        event.set("_ingest._value.exploit_last_seen_time_dt", parsed)?;
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "date")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "date_vulnerabilities_exploit_last_seen_time_dt",
                    )?;
                    event.remove("_ingest._value.exploit_last_seen_time_dt");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.vulnerabilities")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.vulnerabilities", |event| {
                // on_failure: 1 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if let Some(date_str) =
                        event.get_as_string("_ingest._value.exploit_last_seen_time")
                    {
                        let parsed = parse_date_or_error(
                            "_ingest._value.exploit_last_seen_time",
                            &date_str,
                            &["UNIX_MS"],
                            None,
                            None,
                        )?;
                        event.set("_ingest._value.exploit_last_seen_time", parsed)?;
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "date")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "date_vulnerabilities_exploit_last_seen_time",
                    )?;
                    event.remove("_ingest._value.exploit_last_seen_time");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.vulnerabilities")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.vulnerabilities", |event| {
                // on_failure: 1 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if let Some(date_str) = event.get_as_string("_ingest._value.first_seen_time_dt")
                    {
                        let parsed = parse_date_or_error(
                            "_ingest._value.first_seen_time_dt",
                            &date_str,
                            &[
                                "ISO8601",
                                "UNIX_MS",
                                "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                            ],
                            None,
                            None,
                        )?;
                        event.set("_ingest._value.first_seen_time_dt", parsed)?;
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "date")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "date_vulnerabilities_first_seen_time_dt",
                    )?;
                    event.remove("_ingest._value.first_seen_time_dt");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.vulnerabilities")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.vulnerabilities", |event| {
                // on_failure: 1 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if let Some(date_str) = event.get_as_string("_ingest._value.first_seen_time") {
                        let parsed = parse_date_or_error(
                            "_ingest._value.first_seen_time",
                            &date_str,
                            &["UNIX_MS"],
                            None,
                            None,
                        )?;
                        event.set("_ingest._value.first_seen_time", parsed)?;
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "date")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "date_vulnerabilities_first_seen_time",
                    )?;
                    event.remove("_ingest._value.first_seen_time");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.vulnerabilities")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.vulnerabilities", |event| {
                if event.has_value("_ingest._value.fix_coverage_id") {
                    if let Some(val) = event.get("_ingest._value.fix_coverage_id") {
                        let converted = convert_value(val, "string").map_err(|message| {
                            TransformError::ParseError {
                                path: "_ingest._value.fix_coverage_id".into(),
                                message,
                            }
                        })?;
                        event.set("_ingest._value.fix_coverage_id", converted)?;
                    }
                }
                Ok(())
            })?;
        }
        let _cond = {
            event
                .get("aws_securityhub.finding.vulnerabilities")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.vulnerabilities", |event| {
                // on_failure: 2 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if event.has_value("_ingest._value.is_exploit_available") {
                        if let Some(val) = event.get("_ingest._value.is_exploit_available") {
                            let converted = convert_value(val, "boolean").map_err(|message| {
                                TransformError::ParseError {
                                    path: "_ingest._value.is_exploit_available".into(),
                                    message,
                                }
                            })?;
                            event.set("_ingest._value.is_exploit_available", converted)?;
                        }
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "convert")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "convert_vulnerabilities_is_exploit_available_to_boolean",
                    )?;
                    event.remove("_ingest._value.is_exploit_available");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.vulnerabilities")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.vulnerabilities", |event| {
                // on_failure: 2 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if event.has_value("_ingest._value.is_fix_available") {
                        if let Some(val) = event.get("_ingest._value.is_fix_available") {
                            let converted = convert_value(val, "boolean").map_err(|message| {
                                TransformError::ParseError {
                                    path: "_ingest._value.is_fix_available".into(),
                                    message,
                                }
                            })?;
                            event.set("_ingest._value.is_fix_available", converted)?;
                        }
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "convert")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "convert_vulnerabilities_is_fix_available_to_boolean",
                    )?;
                    event.remove("_ingest._value.is_fix_available");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.vulnerabilities")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.vulnerabilities", |event| {
                // on_failure: 1 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if let Some(date_str) = event.get_as_string("_ingest._value.last_seen_time_dt")
                    {
                        let parsed = parse_date_or_error(
                            "_ingest._value.last_seen_time_dt",
                            &date_str,
                            &[
                                "ISO8601",
                                "UNIX_MS",
                                "yyyy-MM-dd HH:mm:ss[.SSSSSSSSS][.SSSSSSSS][.SSSSSSS][.SSSSSS][.SSSSS][.SSSS][.SSS][.SS][.S]X",
                            ],
                            None,
                            None,
                        )?;
                        event.set("_ingest._value.last_seen_time_dt", parsed)?;
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "date")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "date_vulnerabilities_last_seen_time_dt",
                    )?;
                    event.remove("_ingest._value.last_seen_time_dt");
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
        let _cond = {
            event
                .get("aws_securityhub.finding.vulnerabilities")
                .is_some_and(|v| v.is_array())
        };
        if _cond {
            foreach_array(event, "aws_securityhub.finding.vulnerabilities", |event| {
                // on_failure: 1 handler(s)
                if let Err(err) = (|| -> Result<()> {
                    if let Some(date_str) = event.get_as_string("_ingest._value.last_seen_time") {
                        let parsed = parse_date_or_error(
                            "_ingest._value.last_seen_time",
                            &date_str,
                            &["UNIX_MS"],
                            None,
                            None,
                        )?;
                        event.set("_ingest._value.last_seen_time", parsed)?;
                    }
                    Ok(())
                })() {
                    event.set("_ingest.on_failure_message", err.to_string())?;
                    event.set("_ingest.on_failure_processor_type", "date")?;
                    event.set(
                        "_ingest.on_failure_processor_tag",
                        "date_vulnerabilities_last_seen_time",
                    )?;
                    event.remove("_ingest._value.last_seen_time");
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
        // End nested pipeline: "pipeline_object_vulnerabilities"
    }

    if let Some(v) = event
        .get("aws_securityhub.finding.finding_info.modified_time_dt")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("@timestamp", v)?;
    }

    let _cond = { !event.has_value("@timestamp") };
    if _cond {
        if let Some(v) = event
            .get("aws_securityhub.finding.finding_info.modified_time")
            .filter(|v| !painless_is_empty_value(v))
            .cloned()
        {
            event.set("@timestamp", v)?;
        }
    }

    let _cond = {
        event.has_value("aws_securityhub.finding.class_uid")
            && (event
                .get_str("aws_securityhub.finding.class_uid")
                .is_some_and(|s| s == "2004")
                || event
                    .get_str("aws_securityhub.finding.class_uid")
                    .is_some_and(|s| s == "2006"))
    };
    if _cond {
        event.set("event.kind", json!("alert"))?;
    }

    let _cond = {
        event.has_value("aws_securityhub.finding.class_uid")
            && (event
                .get_str("aws_securityhub.finding.class_uid")
                .is_some_and(|s| s == "2002")
                || event
                    .get_str("aws_securityhub.finding.class_uid")
                    .is_some_and(|s| s == "2003"))
    };
    if _cond {
        event.set("event.kind", json!("state"))?;
    }

    let _cond = {
        event.has_value("aws_securityhub.finding.class_uid")
            && event
                .get_str("aws_securityhub.finding.class_uid")
                .is_some_and(|s| s == "2002")
    };
    if _cond {
        event.append_unique("event.category", json!("vulnerability"))?;
    }

    event.append_unique("event.type", json!("info"))?;

    if let Some(v) = event
        .get("aws_securityhub.finding.activity_name")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("event.action", v)?;
    }

    if let Some(v) = event
        .get("aws_securityhub.finding.end_time_dt")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("event.end", v)?;
    }

    *ran_to_end = true;
    Ok(TransformResult::Continue)
}

fn steps_9(event: &mut dfe_runtime::Event, ran_to_end: &mut bool) -> Result<TransformResult> {
    let _cond = { !event.has_value("event.end") };
    if _cond {
        if let Some(v) = event
            .get("aws_securityhub.finding.end_time")
            .filter(|v| !painless_is_empty_value(v))
            .cloned()
        {
            event.set("event.end", v)?;
        }
    }

    let _cond = { event.has_value("aws_securityhub.finding.duration") };
    if _cond {
        // The pipeline's script, emitted as the runtime's equivalent
        scale_field(
            event,
            &ScaleField::new(
                "aws_securityhub.finding.duration",
                "event.duration",
                Factor::Long(1000000),
            ),
        );
    }

    if let Some(v) = event
        .get("aws_securityhub.finding.finding_info.uid")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("event.id", v)?;
    }

    if let Some(v) = event
        .get("aws_securityhub.finding.metadata.log_provider")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("event.provider", v)?;
    }

    let _cond = { !event.has_value("aws_securityhub.finding.metadata.log_provider") };
    if _cond {
        if let Some(v) = event
            .get("aws_securityhub.finding.metadata.product.vendor_name")
            .filter(|v| !painless_is_empty_value(v))
            .cloned()
        {
            event.set("event.provider", v)?;
        }
    }

    if let Some(v) = event
        .get("aws_securityhub.finding.metadata.sequence")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("event.sequence", v)?;
    }

    if let Some(v) = event
        .get("aws_securityhub.finding.start_time_dt")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("event.start", v)?;
    }

    let _cond = { !event.has_value("event.start") };
    if _cond {
        if let Some(v) = event
            .get("aws_securityhub.finding.start_time")
            .filter(|v| !painless_is_empty_value(v))
            .cloned()
        {
            event.set("event.start", v)?;
        }
    }

    if let Some(v) = event
        .get("aws_securityhub.finding.time_dt")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("event.created", v)?;
    }

    let _cond = { !event.has_value("event.created") };
    if _cond {
        if let Some(v) = event
            .get("aws_securityhub.finding.time")
            .filter(|v| !painless_is_empty_value(v))
            .cloned()
        {
            event.set("event.created", v)?;
        }
    }

    let _cond = {
        event.has_value("aws_securityhub.finding.status_id")
            && (event
                .get_str("aws_securityhub.finding.status_id")
                .is_some_and(|s| s == "0")
                || event
                    .get_str("aws_securityhub.finding.status_id")
                    .is_some_and(|s| s == "1")
                || event
                    .get_str("aws_securityhub.finding.status_id")
                    .is_some_and(|s| s == "2"))
    };
    if _cond {
        event.set("event.outcome", json!("unknown"))?;
    }

    let _cond = {
        event.has_value("aws_securityhub.finding.status_id")
            && (event
                .get_str("aws_securityhub.finding.status_id")
                .is_some_and(|s| s == "3")
                || event
                    .get_str("aws_securityhub.finding.status_id")
                    .is_some_and(|s| s == "4"))
    };
    if _cond {
        event.set("event.outcome", json!("success"))?;
    }

    let _cond = {
        event.get("aws_securityhub.finding.resources").is_some_and(|v| v.is_array()) && event.get("aws_securityhub.finding.resources").is_some_and(|v| match v { serde_json::Value::Array(a) => a.len(), serde_json::Value::Object(o) => o.len(), serde_json::Value::String(s) => s.chars().count(), _ => 0 } > 0)
    };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            // The pipeline's script, run by the runtime's equivalent
            painless_exec_plan(
                event,
                compiled_painless!(
                    "306893f4a1f499f705aabf3ac00f0577b9bb1931164dba57454f7563cce2cb2b",
                    r#"{"params":null,"known":[{"SecurityhubOcsfResource":{"source":"aws_securityhub.finding.resources"}}]}"#
                ),
            )?;
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "script")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "script_extract_fields_from_resource",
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
        .get("aws_securityhub.finding.cloud.account.uid")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("cloud.account.id", v)?;
    }

    if let Some(v) = event
        .get("aws_securityhub.finding.cloud.account.name")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("cloud.account.name", v)?;
    }

    if let Some(v) = event
        .get("aws_securityhub.finding.cloud.zone")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("cloud.availability_zone", v)?;
    }

    let _cond = {
        event.has_value("aws_securityhub.finding.cloud.provider")
            && event
                .get_str("aws_securityhub.finding.cloud.provider")
                .is_some_and(|s| s.to_lowercase().contains("aws"))
    };
    if _cond {
        event.set("cloud.provider", json!("aws"))?;
    }

    let _cond = {
        event.has_value("aws_securityhub.finding.cloud.provider")
            && event
                .get_str("aws_securityhub.finding.cloud.provider")
                .is_some_and(|s| s.to_lowercase().contains("azure"))
    };
    if _cond {
        event.set("cloud.provider", json!("azure"))?;
    }

    let _cond = {
        event.has_value("aws_securityhub.finding.cloud.provider")
            && event
                .get_str("aws_securityhub.finding.cloud.provider")
                .is_some_and(|s| s.to_lowercase().contains("gcp"))
    };
    if _cond {
        event.set("cloud.provider", json!("gcp"))?;
    }

    let _cond = { !event.has_value("cloud.region") };
    if _cond {
        if let Some(v) = event
            .get("aws_securityhub.finding.cloud.region")
            .filter(|v| !painless_is_empty_value(v))
            .cloned()
        {
            event.set("cloud.region", v)?;
        }
    }

    if let Some(v) = event
        .get("aws_securityhub.finding.metadata.product.vendor_name")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("organization.name", v)?;
    }

    event.set("observer.vendor", json!("AWS Security Hub"))?;

    if let Some(v) = event
        .get("aws_securityhub.finding.metadata.product.feature.uid")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("rule.id", v)?;
    }

    let _cond = { !event.has_value("rule.id") };
    if _cond {
        if let Some(v) = event
            .get("aws_securityhub.finding.compliance.control")
            .filter(|v| !painless_is_empty_value(v))
            .cloned()
        {
            event.set("rule.id", v)?;
        }
    }

    if let Some(v) = event
        .get("aws_securityhub.finding.finding_info.title")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("rule.name", v)?;
    }

    if let Some(v) = event
        .get("aws_securityhub.finding.finding_info.desc")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("rule.description", v)?;
    }

    if let Some(v) = event
        .get("aws_securityhub.finding.compliance.requirements")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("rule.ruleset", v)?;
    }

    // on_failure: 1 handler(s)
    if let Err(err) = (|| -> Result<()> {
        // The pipeline's script, run by the runtime's equivalent
        painless_exec_plan(
            event,
            compiled_painless!(
                "0af4f896f9ee38d178665faafc88147eb6fc8fae17bbea2fed1c2044360dbeaa",
                r#"{"params":null,"known":[{"SecurityhubOcsfRemediation":{"finding":"aws_securityhub.finding"}}]}"#
            ),
        )?;
        Ok(())
    })() {
        event.set("_ingest.on_failure_message", err.to_string())?;
        event.set("_ingest.on_failure_processor_type", "script")?;
        event.set(
            "_ingest.on_failure_processor_tag",
            "script_map_rule_remediation_and_rule_reference_field",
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
        event.get_str("aws_securityhub.finding.compliance.status_id") == Some("0")
            || event.get_str("aws_securityhub.finding.compliance.status_id") == Some("2")
    };
    if _cond {
        event.set("result.evaluation", json!("unknown"))?;
    }

    let _cond = { event.get_str("aws_securityhub.finding.compliance.status_id") == Some("1") };
    if _cond {
        event.set("result.evaluation", json!("passed"))?;
    }

    let _cond = { event.get_str("aws_securityhub.finding.compliance.status_id") == Some("3") };
    if _cond {
        event.set("result.evaluation", json!("failed"))?;
    }

    if let Some(v) = event
        .get("aws_securityhub.finding.finding_info.src_url")
        .filter(|v| !painless_is_empty_value(v))
        .cloned()
    {
        event.set("url.full", v)?;
    }

    let _cond = {
        event.get("aws_securityhub.finding.vulnerabilities").is_some_and(|v| v.is_array()) && event.get("aws_securityhub.finding.vulnerabilities").is_some_and(|v| match v { serde_json::Value::Array(a) => a.len(), serde_json::Value::Object(o) => o.len(), serde_json::Value::String(s) => s.chars().count(), _ => 0 } > 0)
    };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            // The pipeline's script, run by the runtime's equivalent
            painless_exec_plan(
                event,
                compiled_painless!(
                    "120dddcf3da2b08f2e2e6d6a388e94916b1dc9ba8e3c69287577be1c4bdeaed1",
                    r#"{"params":null,"known":[{"SecurityhubOcsfVulnerability":{"finding":"aws_securityhub.finding"}}]}"#
                ),
            )?;
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "script")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "script_extract_fields_from_vulnerability",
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

    let _cond = {
        event
            .get("aws_securityhub.finding.severity_id")
            .is_some_and(|v| v.is_string())
    };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            // The pipeline's script, run by the runtime's equivalent
            painless_exec_plan(
                event,
                compiled_painless!(
                    "dd1b92cbb75724c9030132c7df7816cbf241be926f1504ebd6c87a8c82f7746d",
                    r#"{"params":null,"known":[{"SecurityhubOcsfSeverity":{"finding":"aws_securityhub.finding"}}]}"#
                ),
            )?;
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "script")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "set_event_severity_and_vulnerability_severity",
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

    let _cond = { event.has_value("aws_securityhub.finding.actor.process.auid") };
    if _cond {
        event.append_unique(
            "related.user",
            json!(
                event
                    .get("aws_securityhub.finding.actor.process.auid")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    let _cond = { event.has_value("aws_securityhub.finding.actor.process.euid") };
    if _cond {
        event.append_unique(
            "related.user",
            json!(
                event
                    .get("aws_securityhub.finding.actor.process.euid")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    let _cond = { event.has_value("aws_securityhub.finding.actor.user.display_name") };
    if _cond {
        event.append_unique(
            "related.user",
            json!(
                event
                    .get("aws_securityhub.finding.actor.user.display_name")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    let _cond = { event.has_value("aws_securityhub.finding.actor.user.email_addr") };
    if _cond {
        event.append_unique(
            "related.user",
            json!(
                event
                    .get("aws_securityhub.finding.actor.user.email_addr")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    let _cond = { event.has_value("aws_securityhub.finding.actor.user.forward_addr") };
    if _cond {
        event.append_unique(
            "related.user",
            json!(
                event
                    .get("aws_securityhub.finding.actor.user.forward_addr")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    let _cond = { event.has_value("aws_securityhub.finding.actor.user.full_name") };
    if _cond {
        event.append_unique(
            "related.user",
            json!(
                event
                    .get("aws_securityhub.finding.actor.user.full_name")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    let _cond = { event.has_value("aws_securityhub.finding.actor.user.name") };
    if _cond {
        event.append_unique(
            "related.user",
            json!(
                event
                    .get("aws_securityhub.finding.actor.user.name")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    let _cond = { event.has_value("aws_securityhub.finding.actor.user.uid") };
    if _cond {
        event.append_unique(
            "related.user",
            json!(
                event
                    .get("aws_securityhub.finding.actor.user.uid")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    let _cond = { event.has_value("aws_securityhub.finding.actor.user.uid_alt") };
    if _cond {
        event.append_unique(
            "related.user",
            json!(
                event
                    .get("aws_securityhub.finding.actor.user.uid_alt")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    let _cond = { event.has_value("aws_securityhub.finding.assignee.display_name") };
    if _cond {
        event.append_unique(
            "related.user",
            json!(
                event
                    .get("aws_securityhub.finding.assignee.display_name")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    let _cond = { event.has_value("aws_securityhub.finding.assignee.email_addr") };
    if _cond {
        event.append_unique(
            "related.user",
            json!(
                event
                    .get("aws_securityhub.finding.assignee.email_addr")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    let _cond = { event.has_value("aws_securityhub.finding.assignee.forward_addr") };
    if _cond {
        event.append_unique(
            "related.user",
            json!(
                event
                    .get("aws_securityhub.finding.assignee.forward_addr")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    let _cond = { event.has_value("aws_securityhub.finding.assignee.full_name") };
    if _cond {
        event.append_unique(
            "related.user",
            json!(
                event
                    .get("aws_securityhub.finding.assignee.full_name")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    let _cond = { event.has_value("aws_securityhub.finding.assignee.name") };
    if _cond {
        event.append_unique(
            "related.user",
            json!(
                event
                    .get("aws_securityhub.finding.assignee.name")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    let _cond = { event.has_value("aws_securityhub.finding.assignee.uid") };
    if _cond {
        event.append_unique(
            "related.user",
            json!(
                event
                    .get("aws_securityhub.finding.assignee.uid")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    let _cond = { event.has_value("aws_securityhub.finding.assignee.uid_alt") };
    if _cond {
        event.append_unique(
            "related.user",
            json!(
                event
                    .get("aws_securityhub.finding.assignee.uid_alt")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    let _cond = { event.has_value("aws_securityhub.finding.device.domain") };
    if _cond {
        event.append_unique(
            "related.hosts",
            json!(
                event
                    .get("aws_securityhub.finding.device.domain")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    let _cond = { event.has_value("aws_securityhub.finding.device.hostname") };
    if _cond {
        event.append_unique(
            "related.hosts",
            json!(
                event
                    .get("aws_securityhub.finding.device.hostname")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    let _cond = { event.has_value("aws_securityhub.finding.device.instance_uid") };
    if _cond {
        event.append_unique(
            "related.hosts",
            json!(
                event
                    .get("aws_securityhub.finding.device.instance_uid")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    let _cond = { event.has_value("aws_securityhub.finding.device.ip") };
    if _cond {
        event.append_unique(
            "related.ip",
            json!(
                event
                    .get("aws_securityhub.finding.device.ip")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    let _cond = { event.has_value("aws_securityhub.finding.device.name") };
    if _cond {
        event.append_unique(
            "related.hosts",
            json!(
                event
                    .get("aws_securityhub.finding.device.name")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    let _cond = {
        event
            .get("aws_securityhub.finding.device.network_interfaces")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(
            event,
            "aws_securityhub.finding.device.network_interfaces",
            |event| {
                event.append_unique(
                    "related.hosts",
                    json!(
                        event
                            .get("_ingest._value.hostname")
                            .map_or_else(String::new, template_to_string)
                    ),
                )?;
                Ok(())
            },
        )?;
    }

    let _cond = {
        event
            .get("aws_securityhub.finding.device.network_interfaces")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(
            event,
            "aws_securityhub.finding.device.network_interfaces",
            |event| {
                event.append_unique(
                    "related.ip",
                    json!(
                        event
                            .get("_ingest._value.ip")
                            .map_or_else(String::new, template_to_string)
                    ),
                )?;
                Ok(())
            },
        )?;
    }

    let _cond = { event.has_value("aws_securityhub.finding.device.owner.display_name") };
    if _cond {
        event.append_unique(
            "related.user",
            json!(
                event
                    .get("aws_securityhub.finding.device.owner.display_name")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    let _cond = { event.has_value("aws_securityhub.finding.device.owner.email_addr") };
    if _cond {
        event.append_unique(
            "related.user",
            json!(
                event
                    .get("aws_securityhub.finding.device.owner.email_addr")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    let _cond = { event.has_value("aws_securityhub.finding.device.owner.forward_addr") };
    if _cond {
        event.append_unique(
            "related.user",
            json!(
                event
                    .get("aws_securityhub.finding.device.owner.forward_addr")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    let _cond = { event.has_value("aws_securityhub.finding.device.owner.full_name") };
    if _cond {
        event.append_unique(
            "related.user",
            json!(
                event
                    .get("aws_securityhub.finding.device.owner.full_name")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    let _cond = { event.has_value("aws_securityhub.finding.device.owner.name") };
    if _cond {
        event.append_unique(
            "related.user",
            json!(
                event
                    .get("aws_securityhub.finding.device.owner.name")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    let _cond = { event.has_value("aws_securityhub.finding.device.owner.uid") };
    if _cond {
        event.append_unique(
            "related.user",
            json!(
                event
                    .get("aws_securityhub.finding.device.owner.uid")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    let _cond = { event.has_value("aws_securityhub.finding.device.owner.uid_alt") };
    if _cond {
        event.append_unique(
            "related.user",
            json!(
                event
                    .get("aws_securityhub.finding.device.owner.uid_alt")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    let _cond = { event.has_value("aws_securityhub.finding.device.uid") };
    if _cond {
        event.append_unique(
            "related.hosts",
            json!(
                event
                    .get("aws_securityhub.finding.device.uid")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    let _cond = { event.has_value("aws_securityhub.finding.device.uid_alt") };
    if _cond {
        event.append_unique(
            "related.hosts",
            json!(
                event
                    .get("aws_securityhub.finding.device.uid_alt")
                    .map_or_else(String::new, template_to_string)
            ),
        )?;
    }

    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            event.append_unique(
                "related.user",
                json!(
                    event
                        .get("_ingest._value.creator.display_name")
                        .map_or_else(String::new, template_to_string)
                ),
            )?;
            Ok(())
        })?;
    }

    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            event.append_unique(
                "related.user",
                json!(
                    event
                        .get("_ingest._value.creator.email_addr")
                        .map_or_else(String::new, template_to_string)
                ),
            )?;
            Ok(())
        })?;
    }

    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            event.append_unique(
                "related.user",
                json!(
                    event
                        .get("_ingest._value.creator.forward_addr")
                        .map_or_else(String::new, template_to_string)
                ),
            )?;
            Ok(())
        })?;
    }

    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            event.append_unique(
                "related.user",
                json!(
                    event
                        .get("_ingest._value.creator.full_name")
                        .map_or_else(String::new, template_to_string)
                ),
            )?;
            Ok(())
        })?;
    }

    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            event.append_unique(
                "related.user",
                json!(
                    event
                        .get("_ingest._value.creator.name")
                        .map_or_else(String::new, template_to_string)
                ),
            )?;
            Ok(())
        })?;
    }

    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            event.append_unique(
                "related.user",
                json!(
                    event
                        .get("_ingest._value.creator.uid")
                        .map_or_else(String::new, template_to_string)
                ),
            )?;
            Ok(())
        })?;
    }

    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            event.append_unique(
                "related.user",
                json!(
                    event
                        .get("_ingest._value.creator.uid_alt")
                        .map_or_else(String::new, template_to_string)
                ),
            )?;
            Ok(())
        })?;
    }

    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            event.append_unique(
                "related.user",
                json!(
                    event
                        .get("_ingest._value.whois.email_addr")
                        .map_or_else(String::new, template_to_string)
                ),
            )?;
            Ok(())
        })?;
    }

    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.osint", |event| {
            event.append_unique(
                "related.hosts",
                json!(
                    event
                        .get("_ingest._value.whois.domain")
                        .map_or_else(String::new, template_to_string)
                ),
            )?;
            Ok(())
        })?;
    }

    let _cond = {
        event
            .get("aws_securityhub.finding.osint")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        // on_failure: 1 handler(s)
        if let Err(err) = (|| -> Result<()> {
            // The pipeline's script, run by the runtime's equivalent
            painless_exec_plan(
                event,
                compiled_painless!(
                    "649d23a489c0f13835d19049f4bc7af826469ad9e0bc9c4ec322c27f8ef029a3",
                    r#"{"params":null,"known":[]}"#
                ),
            )?;
            Ok(())
        })() {
            event.set("_ingest.on_failure_message", err.to_string())?;
            event.set("_ingest.on_failure_processor_type", "script")?;
            event.set(
                "_ingest.on_failure_processor_tag",
                "set_related_fields_from_osint",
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

    let _cond = {
        event
            .get("aws_securityhub.finding.resources")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.resources", |event| {
            event.append_unique(
                "related.hosts",
                json!(
                    event
                        .get("_ingest._value.hostname")
                        .map_or_else(String::new, template_to_string)
                ),
            )?;
            Ok(())
        })?;
    }

    let _cond = {
        event
            .get("aws_securityhub.finding.resources")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.resources", |event| {
            event.append_unique(
                "related.ip",
                json!(
                    event
                        .get("_ingest._value.ip")
                        .map_or_else(String::new, template_to_string)
                ),
            )?;
            Ok(())
        })?;
    }

    let _cond = {
        event
            .get("aws_securityhub.finding.resources")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.resources", |event| {
            event.append_unique(
                "related.user",
                json!(
                    event
                        .get("_ingest._value.owner.display_name")
                        .map_or_else(String::new, template_to_string)
                ),
            )?;
            Ok(())
        })?;
    }

    let _cond = {
        event
            .get("aws_securityhub.finding.resources")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.resources", |event| {
            event.append_unique(
                "related.user",
                json!(
                    event
                        .get("_ingest._value.owner.email_addr")
                        .map_or_else(String::new, template_to_string)
                ),
            )?;
            Ok(())
        })?;
    }

    let _cond = {
        event
            .get("aws_securityhub.finding.resources")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.resources", |event| {
            event.append_unique(
                "related.user",
                json!(
                    event
                        .get("_ingest._value.owner.forward_addr")
                        .map_or_else(String::new, template_to_string)
                ),
            )?;
            Ok(())
        })?;
    }

    let _cond = {
        event
            .get("aws_securityhub.finding.resources")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.resources", |event| {
            event.append_unique(
                "related.user",
                json!(
                    event
                        .get("_ingest._value.owner.full_name")
                        .map_or_else(String::new, template_to_string)
                ),
            )?;
            Ok(())
        })?;
    }

    let _cond = {
        event
            .get("aws_securityhub.finding.resources")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.resources", |event| {
            event.append_unique(
                "related.user",
                json!(
                    event
                        .get("_ingest._value.owner.name")
                        .map_or_else(String::new, template_to_string)
                ),
            )?;
            Ok(())
        })?;
    }

    let _cond = {
        event
            .get("aws_securityhub.finding.resources")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.resources", |event| {
            event.append_unique(
                "related.user",
                json!(
                    event
                        .get("_ingest._value.owner.uid")
                        .map_or_else(String::new, template_to_string)
                ),
            )?;
            Ok(())
        })?;
    }

    let _cond = {
        event
            .get("aws_securityhub.finding.resources")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.resources", |event| {
            event.append_unique(
                "related.user",
                json!(
                    event
                        .get("_ingest._value.owner.uid_alt")
                        .map_or_else(String::new, template_to_string)
                ),
            )?;
            Ok(())
        })?;
    }

    let _cond = {
        event
            .get("aws_securityhub.finding.resources")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.resources", |event| {
            if event.has_value("_ingest._value.data.awsEc2InstanceDetails.ipV4Addresses") {
                foreach_array(
                    event,
                    "_ingest._value.data.awsEc2InstanceDetails.ipV4Addresses",
                    |event| {
                        event.append_unique(
                            "related.ip",
                            json!(
                                event
                                    .get("_ingest._value")
                                    .map_or_else(String::new, template_to_string)
                            ),
                        )?;
                        Ok(())
                    },
                )?;
            }
            Ok(())
        })?;
    }

    let _cond = {
        event
            .get("aws_securityhub.finding.resources")
            .is_some_and(|v| v.is_array())
    };
    if _cond {
        foreach_array(event, "aws_securityhub.finding.resources", |event| {
            if event.has_value("_ingest._value.data.awsEc2InstanceDetails.ipV6Addresses") {
                foreach_array(
                    event,
                    "_ingest._value.data.awsEc2InstanceDetails.ipV6Addresses",
                    |event| {
                        event.append_unique(
                            "related.ip",
                            json!(
                                event
                                    .get("_ingest._value")
                                    .map_or_else(String::new, template_to_string)
                            ),
                        )?;
                        Ok(())
                    },
                )?;
            }
            Ok(())
        })?;
    }

    let _cond = {
        event.get_str("aws_securityhub.finding.class_uid") == Some("2002")
            && event.has_value("package.name")
            && event.get_str("aws_securityhub.finding.activity_id") != Some("3")
            && !event.has_value("error.message")
    };
    if _cond {
        event.set(
            "aws_securityhub.finding.transform_unique_id",
            json!(format!(
                "{}|{}|{}|{}|{}",
                event
                    .get("event.id")
                    .map_or_else(String::new, template_to_string),
                event
                    .get("vulnerability.id")
                    .map_or_else(String::new, template_to_string),
                event
                    .get("resource.id")
                    .map_or_else(String::new, template_to_string),
                event
                    .get("package.name")
                    .map_or_else(String::new, template_to_string),
                event
                    .get("package.version")
                    .map_or_else(String::new, template_to_string)
            )),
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
        event.remove("aws_securityhub.finding.activity_name");
        event.remove("aws_securityhub.finding.finding_info.uid");
        event.remove("aws_securityhub.finding.metadata.sequence");
        event.remove("aws_securityhub.finding.start_time_dt");
        event.remove("aws_securityhub.finding.end_time_dt");
        event.remove("aws_securityhub.finding.finding_info.modified_time_dt");
        event.remove("aws_securityhub.finding.metadata.log_provider");
        event.remove("aws_securityhub.finding.time_dt");
        event.remove("aws_securityhub.finding.cloud.account.uid");
        event.remove("aws_securityhub.finding.cloud.account.name");
        event.remove("aws_securityhub.finding.cloud.zone");
        event.remove("aws_securityhub.finding.metadata.product.vendor_name");
        event.remove("aws_securityhub.finding.metadata.product.feature.uid");
        event.remove("aws_securityhub.finding.finding_info.title");
        event.remove("aws_securityhub.finding.finding_info.desc");
        event.remove("aws_securityhub.finding.compliance.requirements");
        event.remove("aws_securityhub.finding.finding_info.src_url");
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
