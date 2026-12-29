// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! Error types for the transform runtime.

use thiserror::Error;

/// Alias for `Result<T, TransformError>`.
pub type Result<T> = std::result::Result<T, TransformError>;

/// Errors that occur during event transformation.
#[derive(Error, Debug)]
pub enum TransformError {
    /// A required field was not found at the given path.
    #[error("field not found: '{path}'")]
    FieldNotFound { path: String },

    /// A field already holds a value that would have to be replaced.
    ///
    /// Elasticsearch's `rename` refuses to land on an occupied target, and
    /// that refusal is a document failure -- the same wording it uses.
    #[error("field '{path}' already exists")]
    FieldExists { path: String },

    /// A field exists but has an unexpected type.
    #[error("type mismatch at '{path}': expected {expected}, got {actual}")]
    TypeMismatch {
        path: String,
        expected: &'static str,
        actual: String,
    },

    /// A field value could not be parsed.
    #[error("parse error at '{path}': {message}")]
    ParseError { path: String, message: String },

    /// A `date` processor's `timezone` names a region that does not exist.
    #[error("Unknown time-zone ID: {zone}")]
    UnknownTimeZone { zone: String },

    /// No grok pattern matched the field's value.
    ///
    /// Elasticsearch's own wording, verbatim: a pipeline's `on_failure`
    /// templates `{{{_ingest.on_failure_message}}}` into `error.message`, and
    /// the corpus compares that string.
    #[error("Provided Grok expressions do not match field value: [{value}]")]
    GrokNoMatch { value: String },

    /// A `kv` fragment carried no `value_split`.
    ///
    /// Elasticsearch's own wording, verbatim, for the same reason as
    /// [`Self::GrokNoMatch`]: the handler this failure runs templates the
    /// message into `error.message`, and the corpus compares that string.
    #[error("field [{field}] does not contain value_split [{split}]")]
    KvValueSplit { field: String, split: String },

    /// A dotted path deeper than any document the decode accepts.
    #[error("path of {depth} segments is deeper than the {limit} allowed")]
    PathTooDeep { depth: usize, limit: usize },

    /// A field's text splits into more members than a list may hold.
    #[error("splits into more than {limit} members")]
    TooManyItems { limit: usize },

    /// A record's values take more memory than one record may.
    #[error("the record's values take more than {limit} bytes of memory")]
    TooLarge { limit: usize },

    /// JSON serialisation/deserialisation error.
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),

    /// Wrapped I/O error.
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    #[test]
    fn field_not_found_display() {
        let err = TransformError::FieldNotFound {
            path: "source.ip".into(),
        };
        assert_eq!(err.to_string(), "field not found: 'source.ip'");
    }

    #[test]
    fn type_mismatch_display() {
        let err = TransformError::TypeMismatch {
            path: "event.duration".into(),
            expected: "i64",
            actual: "string".into(),
        };
        assert!(err.to_string().contains("event.duration"));
        assert!(err.to_string().contains("expected i64"));
    }

    #[test]
    fn question_mark_propagation() {
        fn fallible() -> Result<()> {
            let _: serde_json::Value = serde_json::from_str("invalid")?;
            Ok(())
        }
        assert!(fallible().is_err());
    }
}
