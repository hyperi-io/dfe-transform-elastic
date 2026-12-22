// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! Batch transform pipeline.
//!
//! One resolved transform is applied to every event in a batch. A transform
//! that drops an event removes it from the output; a transform that errors
//! leaves the event out and increments the error count rather than failing
//! the batch, so one malformed record cannot stall a partition.

use std::borrow::Cow;

use dfe_runtime::transform::{Original, settle_original};
use dfe_runtime::{Event, Transform, TransformError, TransformResult};

use crate::conf::SourceConf;
use crate::envelope::{Delivery, Resolution, Resolver};

/// What a batch produced.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct BatchOutcome {
    /// Events that passed through and are in the output.
    pub emitted: usize,
    /// Events the transform asked to drop.
    pub dropped: usize,
    /// Events whose transform returned an error.
    pub errored: usize,
    /// Emitted events whose input did not parse, so `event.original` went back
    /// into `message`: the transform wrote only envelope fields. Counted within
    /// `emitted`, not beside it.
    pub restored: usize,
}

impl BatchOutcome {
    /// Events seen, whatever became of them.
    pub const fn total(&self) -> usize {
        self.emitted + self.dropped + self.errored
    }

    /// Add `other`'s counts to these.
    pub const fn absorb(&mut self, other: Self) {
        self.emitted += other.emitted;
        self.dropped += other.dropped;
        self.errored += other.errored;
        self.restored += other.restored;
    }
}

/// What a batch's envelopes turned out to be.
///
/// Both flags are batch-wide rather than per event, which is the reading the
/// `envelope_contradicted` and `envelope_unaccepted` counters have always had:
/// one increment per batch that saw the condition at all.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct EnvelopeOutcome {
    /// The first event's resolution, which is what the log line reports.
    pub first: Option<Resolution>,
    /// At least one event contradicted the pinned family.
    pub contradicted: bool,
    /// At least one event's detected family is not one this source accepts.
    pub unaccepted: bool,
}

impl EnvelopeOutcome {
    /// Fold a later batch's envelopes into these, keeping the earlier first.
    pub fn absorb(&mut self, other: Self) {
        if self.first.is_none() {
            self.first = other.first;
        }
        self.contradicted |= other.contradicted;
        self.unaccepted |= other.unaccepted;
    }
}

/// How each event's envelope is decided.
enum Route<'a> {
    /// One delivery, decided by the caller and applied to every event. What an
    /// offline tool and the envelope tests take.
    Fixed(&'a Delivery),
    /// Decided per event, because one batch can span producers.
    PerEvent(&'a Resolver),
}

/// Apply `transform` to every event, returning the survivors.
///
/// The output vector is pre-sized to the input length: the common case is
/// that nothing is dropped, and growing on the hot path is the thing this
/// service exists to avoid.
pub fn transform_batch(
    transform: &dyn Transform,
    events: Vec<Event>,
) -> (Vec<Event>, BatchOutcome) {
    transform_batch_with(transform, &Delivery::beats(), events)
}

/// Unwrap and stamp `delivery`, then apply `transform` to every event.
///
/// An event whose envelope will not unwrap is counted as errored, on the same
/// footing as one the transform rejects -- neither fails the batch.
pub fn transform_batch_with(
    transform: &dyn Transform,
    delivery: &Delivery,
    events: Vec<Event>,
) -> (Vec<Event>, BatchOutcome) {
    let (out, outcome, _) = run_batch(
        transform,
        &Route::Fixed(delivery),
        &SourceConf::default(),
        events,
    );
    (out, outcome)
}

/// Detect each event's envelope, unwrap it, set `conf` as `_conf`, then apply
/// `transform`.
///
/// The service path. A scalo `WorkBatch` spans partitions, so the family is
/// read per event rather than off the batch's first one.
pub fn transform_batch_resolved(
    transform: &dyn Transform,
    resolver: &Resolver,
    conf: &SourceConf,
    events: Vec<Event>,
) -> (Vec<Event>, BatchOutcome, EnvelopeOutcome) {
    run_batch(transform, &Route::PerEvent(resolver), conf, events)
}

fn run_batch(
    transform: &dyn Transform,
    route: &Route<'_>,
    conf: &SourceConf,
    events: Vec<Event>,
) -> (Vec<Event>, BatchOutcome, EnvelopeOutcome) {
    let mut out = Vec::with_capacity(events.len());
    let mut outcome = BatchOutcome::default();
    let mut envelopes = EnvelopeOutcome::default();
    // One sample of each kind, reported once for the whole batch rather than
    // once per event -- see `report_failures`.
    let mut unwrap_failure: Option<String> = None;
    let mut transform_failure: Option<String> = None;

    for mut event in events {
        let unwrapped = match route {
            Route::Fixed(delivery) => delivery.apply(&mut event),
            Route::PerEvent(resolver) => {
                let resolution = resolver.resolve(&event);
                envelopes.contradicted |= resolution.contradicted;
                envelopes.unaccepted |= resolution.unaccepted;
                let applied = resolution.delivery.apply(&mut event);
                if envelopes.first.is_none() {
                    envelopes.first = Some(resolution);
                }
                applied
            }
        };
        if let Err(e) = unwrapped {
            outcome.errored += 1;
            if unwrap_failure.is_none() {
                unwrap_failure = Some(shortened(e.to_string()));
            }
            continue;
        }
        conf.apply(&mut event);
        match transform.transform(&mut event) {
            Ok(TransformResult::Continue) => {
                if settle_original(&mut event) == Original::Restored {
                    outcome.restored += 1;
                }
                outcome.emitted += 1;
                out.push(event);
            }
            Ok(TransformResult::Drop) => outcome.dropped += 1,
            Err(e) => {
                outcome.errored += 1;
                if transform_failure.is_none() {
                    transform_failure = Some(for_the_log(&e).into_owned());
                }
            }
        }
    }

    if outcome.errored > 0 {
        report_failures(
            transform.name(),
            outcome.errored,
            unwrap_failure.as_deref(),
            transform_failure.as_deref(),
        );
    }

    (out, outcome, envelopes)
}

/// One line per batch for the events that did not make it.
///
/// A grok miss is normal on a device that mixes formats, so the per-event warn
/// this replaces put up to 20,000 lines in the log for one batch and drowned
/// everything else. The count is the signal; the samples make it actionable.
fn report_failures(
    transform: &str,
    errored: usize,
    unwrap_failure: Option<&str>,
    transform_failure: Option<&str>,
) {
    tracing::warn!(
        transform,
        errored,
        unwrap_sample = unwrap_failure.unwrap_or("-"),
        transform_sample = transform_failure.unwrap_or("-"),
        "events did not transform"
    );
}

/// Bytes of a grok's input that may reach a log line.
///
/// Enough to recognise which line it was, and short enough that 20,000 of them
/// could not export a batch of customer data into the service log.
const GROK_VALUE_LOG_MAX: usize = 120;

/// Bytes of any other transform error that may reach a log line. A date or
/// url-decode error quotes the value it could not read.
const ERROR_LOG_MAX: usize = 512;

/// One transform error, rendered for an operator rather than for the document.
///
/// [`TransformError::GrokNoMatch`] carries the WHOLE field value, which on a
/// grok miss is the customer's raw log line. The document still gets the full
/// text -- the corpus compares Elasticsearch's wording verbatim -- and this is
/// the log-facing half.
fn for_the_log(error: &TransformError) -> Cow<'_, str> {
    match error {
        TransformError::GrokNoMatch { value } => Cow::Owned(format!(
            "Provided Grok expressions do not match field value: [{}]",
            elided(value)
        )),
        other => Cow::Owned(shortened(other.to_string())),
    }
}

/// `text`, or where it is longer than [`ERROR_LOG_MAX`] its head and its full
/// length. The cut falls on the last white space, so no part of a longer value
/// is left for the log scrubber to miss.
fn shortened(text: String) -> String {
    if text.len() <= ERROR_LOG_MAX {
        return text;
    }
    let head = &text[..text.floor_char_boundary(ERROR_LOG_MAX)];
    let kept = head.rfind(char::is_whitespace).unwrap_or(0);
    format!("{}... ({} bytes)", &head[..kept], text.len())
}

/// The head of a value, with the full length named where it was cut.
pub(crate) fn elided(value: &str) -> Cow<'_, str> {
    let Some((head, _)) = value.char_indices().nth(GROK_VALUE_LOG_MAX) else {
        return Cow::Borrowed(value);
    };
    let kept = value.get(..head).unwrap_or_default();
    Cow::Owned(format!("{kept}... ({} bytes)", value.len()))
}

/// The dead-letter reason for input that is not JSON.
pub const NOT_JSON: &str = "payload is not JSON";

/// The dead-letter reason for an event that serialised over the per-message
/// budget: names its size and the budget it broke.
#[must_use]
pub fn oversize_reason(bytes: usize, budget: usize) -> String {
    format!(
        "event serialises to {bytes} bytes, over the {budget} byte per-message budget \
         (sink.max_message_bytes)"
    )
}

/// What a payload cost to decode.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ParseOutcome {
    /// Lines that produced an event.
    pub parsed: usize,
    /// Lines that were not valid JSON.
    pub bad_lines: usize,
    /// The payload was not valid UTF-8 and was decoded with replacements.
    pub lossy: bool,
    /// What is refused as not JSON, each one a dead letter: the whole payload
    /// when no line of it parsed, otherwise each line that did not.
    pub refused: Vec<Vec<u8>>,
}

/// Parse one NDJSON payload into events.
///
/// Each line must be Beats-shaped: the raw vendor payload as a STRING in
/// `message`. A bare vendor object parses fine and transforms almost not at
/// all, because every processor after the first reads fields that only exist
/// once `message` has been unpacked.
///
/// JSON is the only payload format. A payload no line of which parses --
/// `MessagePack`, or any other binary -- is refused whole, with its original
/// bytes, so a dead letter holds what the producer sent rather than fragments
/// split at whatever newline bytes the binary happened to contain. In a payload
/// that is otherwise JSON, each line that does not parse is refused on its own
/// and the events beside it still go.
///
/// Bytes that are not valid UTF-8 are replaced with U+FFFD, matching what Beats
/// itself substitutes for a file it cannot decode, and counted.
pub fn parse_batch(payload: &[u8]) -> (Vec<Event>, ParseOutcome) {
    // Sized from the payload's own newline count -- one SIMD pass against a
    // `Vec` that reallocated its way up to 20,000 events on every batch.
    let lines = memchr::memchr_iter(b'\n', payload).count();
    let mut events = Vec::with_capacity(lines.max(1));
    let Ok(outcome) = parse_each(payload, |event| {
        events.push(event);
        Ok::<(), std::convert::Infallible>(())
    });
    (events, outcome)
}

/// [`parse_batch`], handing each event to `each` as it is parsed rather than
/// collecting them.
///
/// The service path: one record's lines are bounded by nothing but its bytes,
/// so the caller decides how many parsed events it holds at once.
///
/// # Errors
///
/// The first error `each` returns, at which point parsing stops.
pub fn parse_each<E>(
    payload: &[u8],
    mut each: impl FnMut(Event) -> Result<(), E>,
) -> Result<ParseOutcome, E> {
    // Borrowed when the payload is already valid UTF-8, which is the common
    // case, so the hot path still reads straight out of the Kafka buffer.
    let text = String::from_utf8_lossy(payload);
    let mut outcome = ParseOutcome {
        lossy: matches!(text, std::borrow::Cow::Owned(_)),
        ..ParseOutcome::default()
    };

    let mut bad: Vec<&str> = Vec::new();
    let mut first_bad: Option<String> = None;
    for line in text.lines() {
        if line.trim().is_empty() {
            continue;
        }
        match Event::from_json(line) {
            Ok(event) => {
                outcome.parsed += 1;
                each(event)?;
            }
            Err(e) => {
                outcome.bad_lines += 1;
                bad.push(line);
                if first_bad.is_none() {
                    first_bad = Some(e.to_string());
                }
            }
        }
    }

    let Some(sample) = first_bad else {
        return Ok(outcome);
    };
    outcome.refused = if outcome.parsed == 0 {
        vec![payload.to_vec()]
    } else {
        bad.iter().map(|line| line.as_bytes().to_vec()).collect()
    };

    // One line per payload, not one per bad line: a payload of 20,000 lines
    // that a producer wrote in the wrong format is 20,000 warns otherwise.
    tracing::warn!(
        bad_lines = outcome.bad_lines,
        refused = outcome.refused.len(),
        whole_payload = outcome.parsed == 0,
        sample = %sample,
        "input is not JSON; refused and dead-lettered"
    );

    Ok(outcome)
}

/// What serialising a batch produced.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct SerialiseOutcome {
    /// Events that became an outbound message.
    pub serialised: usize,
    /// Events that on their own exceed the whole per-message budget. No
    /// broker will ever accept one, so it is dead-lettered rather than
    /// blocking the partition behind a record that can only fail.
    pub oversize: usize,
    /// Events serde refused to serialise. Dropped, on the same footing as an
    /// event the transform rejected.
    pub failed: usize,
}

impl SerialiseOutcome {
    /// Add `other`'s counts to these.
    pub const fn absorb(&mut self, other: Self) {
        self.serialised += other.serialised;
        self.oversize += other.oversize;
        self.failed += other.failed;
    }
}

/// The smallest per-message budget worth honouring.
///
/// Below this a single ordinary event is oversize and the batch is dropped
/// wholesale, so a misconfigured value is clamped up rather than obeyed.
///
/// Public for the same reason as [`message_budget`]: the floor is part of what
/// that function promises, so a caller reading the promise can read the value.
pub const MIN_MESSAGE_BYTES: usize = 4096;

/// The per-message byte budget actually applied, floored at
/// [`MIN_MESSAGE_BYTES`].
///
/// Public because the service bounds an outbound BLOCK by the same number, and
/// a block judged against the raw value while the records in it were judged
/// against the floor would disagree about what fits.
#[must_use]
pub const fn message_budget(max_bytes: usize) -> usize {
    if max_bytes > MIN_MESSAGE_BYTES {
        max_bytes
    } else {
        MIN_MESSAGE_BYTES
    }
}

/// What [`serialise_events_with_oversize`] produced.
#[derive(Debug, Default)]
pub struct Serialised {
    /// One payload per event that fits the budget.
    pub payloads: Vec<Vec<u8>>,
    /// The whole serialised body of each event over the budget, for the DLQ.
    pub oversize: Vec<Vec<u8>>,
    /// The counts behind both.
    pub outcome: SerialiseOutcome,
}

/// Serialise each event into a message payload of its own.
///
/// ONE JSON document per payload, never NDJSON. dfe-loader parses exactly one
/// document per message and has no NDJSON path, so a batch concatenated into a
/// single payload was dead-lettered whole instead of loaded
/// (hyperi-io/dfe-transform-elastic#67).
///
/// `max_bytes` bounds each payload on its own, because that is what a broker
/// bounds. An event above the budget is returned in [`Serialised::oversize`]
/// for the caller to dead-letter, rather than blocking the partition behind a
/// record no broker would take.
#[must_use]
pub fn serialise_events_with_oversize(events: &[Event], max_bytes: usize) -> Serialised {
    let budget = message_budget(max_bytes);
    let mut serialised = Serialised {
        payloads: Vec::with_capacity(events.len()),
        ..Serialised::default()
    };
    // Written once and copied out at its exact length: a payload is held until
    // its block is delivered, and a buffer sized by a guess holds the guess.
    let mut scratch: Vec<u8> = Vec::with_capacity(1024);

    for event in events {
        scratch.clear();
        if let Err(e) = event.write_json(&mut scratch) {
            serialised.outcome.failed += 1;
            tracing::warn!(error = %e, "event could not be serialised, dropped");
            continue;
        }
        if scratch.len() > budget {
            serialised.outcome.oversize += 1;
            tracing::error!(
                bytes = scratch.len(),
                budget,
                "event exceeds the per-message budget and cannot be produced, dead-lettered"
            );
            serialised.oversize.push(scratch.as_slice().to_vec());
            continue;
        }

        serialised.outcome.serialised += 1;
        serialised.payloads.push(scratch.as_slice().to_vec());
    }

    serialised
}

/// [`serialise_events_with_oversize`] without the oversize bodies, for tests
/// and offline tools that only count them. The service keeps the bodies and
/// dead-letters them.
#[must_use]
pub fn serialise_events(events: &[Event], max_bytes: usize) -> (Vec<Vec<u8>>, SerialiseOutcome) {
    let serialised = serialise_events_with_oversize(events, max_bytes);
    (serialised.payloads, serialised.outcome)
}

/// Serialise every event into ONE NDJSON payload, whatever its size.
///
/// For tests and offline tools, and what [`parse_batch`] reads back. The
/// service sends one record per event ([`serialise_events`]), because the
/// loader parses one document per message.
#[must_use]
pub fn serialise_batch(events: &[Event]) -> (Vec<u8>, SerialiseOutcome) {
    let (payloads, outcome) = serialise_events(events, usize::MAX);
    let mut ndjson = Vec::with_capacity(payloads.iter().map(|p| p.len() + 1).sum());
    for payload in payloads {
        ndjson.extend_from_slice(&payload);
        ndjson.push(b'\n');
    }
    (ndjson, outcome)
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unnecessary_literal_bound)]
mod tests {
    use super::*;
    use dfe_runtime::Result as TransformOutcome;

    struct Passthrough;
    impl Transform for Passthrough {
        fn name(&self) -> &str {
            "passthrough"
        }
        fn transform(&self, _e: &mut Event) -> TransformOutcome<TransformResult> {
            Ok(TransformResult::Continue)
        }
    }

    struct DropAll;
    impl Transform for DropAll {
        fn name(&self) -> &str {
            "drop_all"
        }
        fn transform(&self, _e: &mut Event) -> TransformOutcome<TransformResult> {
            Ok(TransformResult::Drop)
        }
    }

    struct AlwaysErrors;
    impl Transform for AlwaysErrors {
        fn name(&self) -> &str {
            "always_errors"
        }
        fn transform(&self, _e: &mut Event) -> TransformOutcome<TransformResult> {
            Err(dfe_runtime::TransformError::FieldNotFound {
                path: "nope".into(),
            })
        }
    }

    fn three() -> Vec<Event> {
        parse_batch(b"{\"a\":1}\n{\"a\":2}\n{\"a\":3}\n").0
    }

    #[test]
    fn a_logged_error_quotes_a_short_value_and_drops_a_long_one() {
        let date = |value: &str| TransformError::ParseError {
            path: "json.timestamp".into(),
            message: format!("unable to parse date [{value}]"),
        };
        for (error, expected) in [
            (
                date("yesterday"),
                "parse error at 'json.timestamp': unable to parse date [yesterday]",
            ),
            (
                date(&"\u{e9}k".repeat(1 << 18)),
                "parse error at 'json.timestamp': unable to parse date... (786488 bytes)",
            ),
            (
                TransformError::GrokNoMatch {
                    value: "k".repeat(200),
                },
                &format!(
                    "Provided Grok expressions do not match field value: [{}... (200 bytes)]",
                    "k".repeat(GROK_VALUE_LOG_MAX)
                ),
            ),
        ] {
            assert_eq!(for_the_log(&error), expected);
        }
    }

    #[test]
    fn parses_ndjson_and_skips_blank_lines() {
        let (events, outcome) = parse_batch(b"{\"a\":1}\n\n{\"a\":2}\n");
        assert_eq!(events.len(), 2);
        assert_eq!(outcome.parsed, 2);
        assert_eq!(outcome.bad_lines, 0);
        assert!(!outcome.lossy);
    }

    #[test]
    fn counts_malformed_json_without_failing() {
        let (events, outcome) = parse_batch(b"{not json}\n");
        assert!(events.is_empty());
        assert_eq!(outcome.bad_lines, 1);
    }

    /// `{"message": "hello", "n": 1}` as `MessagePack`: a fixmap of two
    /// entries, two fixstr keys, a fixstr value and a positive fixint.
    const MSGPACK_MAP: &[u8] = &[
        0x82, 0xa7, b'm', b'e', b's', b's', b'a', b'g', b'e', 0xa5, b'h', b'e', b'l', b'l', b'o',
        0xa1, b'n', 0x01,
    ];

    /// A `MessagePack` record is refused whole, with the bytes the producer
    /// sent, not split into fragments at newline bytes.
    #[test]
    fn a_messagepack_payload_is_refused_whole() {
        let (events, outcome) = parse_batch(MSGPACK_MAP);
        assert!(events.is_empty());
        assert_eq!(outcome.refused, vec![MSGPACK_MAP.to_vec()]);
        assert!(outcome.lossy, "MessagePack is not UTF-8");
    }

    /// In a payload that is otherwise JSON, only the bad line is refused, and
    /// the events beside it still go.
    #[test]
    fn a_bad_line_among_good_ones_is_refused_on_its_own() {
        let (events, outcome) = parse_batch(b"{\"a\":1}\n{not json}\n{\"a\":2}\n");
        assert_eq!(events.len(), 2);
        assert_eq!(outcome.refused, vec![b"{not json}".to_vec()]);
    }

    #[test]
    fn a_json_payload_refuses_nothing() {
        let (_, outcome) = parse_batch(b"{\"a\":1}\n");
        assert_eq!(outcome.refused, [] as [std::vec::Vec<u8>; 0]);
    }

    /// A record nested far past the decode's recursion limit is refused as not
    /// JSON, on the 2 MiB stack a tokio worker runs the transform on, rather
    /// than overflowing it.
    ///
    /// The second record parses at depth one and holds a key of 100,000
    /// dotted segments, which keycloak's `dot_expander` would build into that
    /// many levels for the serialise and the drop to recurse through. The
    /// expander refuses it, and the pipeline's `on_failure` sends the event on
    /// with the key unexpanded and the refusal in `error.message`.
    #[test]
    fn a_deeply_nested_record_is_refused_on_a_2mib_stack() {
        let (nested, outcome, payloads) = std::thread::Builder::new()
            .stack_size(2 * 1024 * 1024)
            .spawn(|| {
                let levels = 100_000;
                let line = format!("{}1{}", r#"{"a":"#.repeat(levels), "}".repeat(levels));
                let (events, outcome) = parse_batch(line.as_bytes());
                let nested = events.is_empty() && outcome.refused.len() == 1;

                let vendor = serde_json::json!({ "a.".repeat(levels) + "a": 1 }).to_string();
                let record = serde_json::json!({ "message": vendor }).to_string();
                let transform =
                    crate::registry::lookup("filebeat.keycloak_log.default").expect("registered");
                let (out, outcome) = transform_batch(transform, parse_batch(record.as_bytes()).0);
                let (payloads, _) = serialise_events(&out, usize::MAX);
                (nested, outcome, payloads)
            })
            .expect("spawn")
            .join()
            .expect("the record path overflowed the stack");
        assert!(nested, "a 100,000-level record was not refused");
        assert_eq!(outcome.emitted, 1, "{outcome:?}");
        let document: serde_json::Value =
            serde_json::from_slice(&payloads[0]).expect("the event serialised");
        let message = document["error"]["message"].to_string();
        assert!(message.contains("deeper than"), "error.message: {message}");
    }

    #[test]
    fn passthrough_emits_everything() {
        let (out, outcome) = transform_batch(&Passthrough, three());
        assert_eq!(out.len(), 3);
        assert_eq!(outcome.emitted, 3);
        assert_eq!(outcome.total(), 3);
    }

    /// Moves `message` to `event.original` and parses nothing out of it.
    struct MovesMessage;
    impl Transform for MovesMessage {
        fn name(&self) -> &str {
            "moves_message"
        }
        fn transform(&self, e: &mut Event) -> TransformOutcome<TransformResult> {
            e.rename("message", "event.original")?;
            Ok(TransformResult::Continue)
        }
    }

    const TAGGED: &[u8] = b"{\"message\":\"a\",\"tags\":[\"preserve_original_event\"]}\n";
    const UNTAGGED: &[u8] = b"{\"message\":\"a\"}\n";

    #[test]
    fn the_only_copy_goes_back_to_message_and_is_counted() {
        let (out, outcome) = transform_batch(&MovesMessage, parse_batch(UNTAGGED).0);
        assert_eq!((outcome.emitted, outcome.restored), (1, 1));
        assert_eq!(out[0].get_str("message"), Some("a"));
        assert!(!out[0].has("event.original"));
    }

    #[test]
    fn a_tagged_event_keeps_event_original_and_restores_nothing() {
        let (out, outcome) = transform_batch(&MovesMessage, parse_batch(TAGGED).0);
        assert_eq!((outcome.emitted, outcome.restored), (1, 0));
        assert_eq!(out[0].get_str("event.original"), Some("a"));
        assert!(!out[0].has("message"));
    }

    /// Copies `message` to `event.original` and keeps both, as most generated
    /// transforms do.
    struct CopiesMessage;
    impl Transform for CopiesMessage {
        fn name(&self) -> &str {
            "copies_message"
        }
        fn transform(&self, e: &mut Event) -> TransformOutcome<TransformResult> {
            if let Some(line) = e.get("message").cloned() {
                e.set("event.original", line)?;
            }
            Ok(TransformResult::Continue)
        }
    }

    #[test]
    fn a_doubled_line_loses_its_event_original() {
        let (out, outcome) = transform_batch(&CopiesMessage, parse_batch(UNTAGGED).0);
        assert_eq!((outcome.emitted, outcome.restored), (1, 0));
        assert_eq!(out[0].get_str("message"), Some("a"));
        assert!(!out[0].has("event.original"));
    }

    #[test]
    fn drop_removes_from_output_without_erroring() {
        let (out, outcome) = transform_batch(&DropAll, three());
        assert!(out.is_empty());
        assert_eq!(outcome.dropped, 3);
        assert_eq!(outcome.errored, 0);
    }

    #[test]
    fn one_bad_event_does_not_fail_the_batch() {
        let (out, outcome) = transform_batch(&AlwaysErrors, three());
        assert!(out.is_empty());
        assert_eq!(outcome.errored, 3);
    }

    #[test]
    fn round_trips_through_serialise() {
        let (out, _) = transform_batch(&Passthrough, three());
        let (bytes, outcome) = serialise_batch(&out);
        assert_eq!(outcome.serialised, 3);
        assert_eq!(parse_batch(&bytes).0.len(), 3);
    }

    /// Events roughly the size of a real ECS document, so the split is
    /// exercised at a realistic ratio rather than at one event per chunk.
    fn padded(count: usize, bytes: usize) -> Vec<Event> {
        use std::fmt::Write as _;

        let filler = "x".repeat(bytes);
        let mut lines = String::with_capacity(count * (bytes + 32));
        for i in 0..count {
            let _ = writeln!(lines, "{{\"i\":{i},\"pad\":\"{filler}\"}}");
        }
        parse_batch(lines.as_bytes()).0
    }

    /// The defect: dfe-loader parses ONE JSON document per message, so a batch
    /// concatenated into one NDJSON payload is dead-lettered whole. N events
    /// must produce N messages.
    #[test]
    fn every_event_gets_a_message_of_its_own() {
        let events = padded(200, 400);
        let (payloads, outcome) = serialise_events(&events, 8192);

        assert_eq!(payloads.len(), 200);
        assert_eq!(outcome.serialised, 200);
        for payload in &payloads {
            let parsed: serde_json::Value =
                serde_json::from_slice(payload).expect("one document per message");
            assert!(parsed.get("i").is_some(), "payload is not the event");
        }
    }

    /// A trailing newline would make a payload NDJSON of one line rather than a
    /// document, which is the framing the loader has no path for.
    #[test]
    fn a_message_carries_no_ndjson_framing() {
        let (payloads, _) = serialise_events(&padded(3, 40), 8192);
        for payload in &payloads {
            assert!(!payload.contains(&b'\n'), "payload carries a newline");
        }
    }

    /// At the shipped `batch_size` of 20,000, every message still has to fit
    /// the shipped budget.
    #[test]
    fn a_default_sized_batch_produces_messages_the_broker_accepts() {
        let events = padded(20_000, 400);
        let budget = crate::config::default_max_message_bytes();
        let (payloads, outcome) = serialise_events(&events, budget);

        assert_eq!(outcome.serialised, 20_000);
        assert_eq!(payloads.len(), 20_000);
        for payload in &payloads {
            assert!(
                payload.len() <= budget,
                "message of {} bytes exceeds the {budget}-byte budget",
                payload.len()
            );
        }
    }

    /// A 2 MB event goes out under the shipped budget rather than being
    /// dropped as oversize.
    #[test]
    fn an_event_over_one_megabyte_fits_the_shipped_budget() {
        let events = padded(1, 2_000_000);
        let (payloads, outcome) =
            serialise_events(&events, crate::config::default_max_message_bytes());

        assert_eq!(outcome.oversize, 0, "a 2 MB event was dropped as oversize");
        assert_eq!(outcome.serialised, 1);
        assert!(payloads[0].len() > 2_000_000);
    }

    /// The shipped budget is the DFE record cap: a payload of 8,000,000 bytes
    /// goes out and one byte more is counted and held back for the DLQ.
    #[test]
    fn the_shipped_budget_admits_8_000_000_bytes_and_holds_back_one_more() {
        let budget = crate::config::default_max_message_bytes();
        assert_eq!(budget, 8_000_000);
        let overhead = serialise_events(&padded(1, 0), budget).0[0].len();

        let (payloads, outcome) = serialise_events(&padded(1, budget - overhead), budget);
        assert_eq!(payloads.first().map(Vec::len), Some(8_000_000));
        assert_eq!((outcome.serialised, outcome.oversize), (1, 0));

        let (payloads, outcome) = serialise_events(&padded(1, budget - overhead + 1), budget);
        assert_eq!(payloads, [] as [Vec<u8>; 0]);
        assert_eq!((outcome.serialised, outcome.oversize), (0, 1));
    }

    /// A record no broker can accept is counted and handed back whole for the
    /// DLQ, rather than retried forever behind the rest of the partition.
    #[test]
    fn an_event_larger_than_the_budget_is_counted_and_returned_for_the_dlq() {
        let mut events = padded(2, 100);
        events.extend(padded(1, 20_000));

        let serialised = serialise_events_with_oversize(&events, MIN_MESSAGE_BYTES);
        assert_eq!(serialised.outcome.oversize, 1);
        assert_eq!(serialised.outcome.serialised, 2);
        assert_eq!(serialised.payloads.len(), 2);
        assert_eq!(serialised.oversize.len(), 1);
        assert!(
            serialised.oversize[0].len() > 20_000,
            "the body was cut before it reached the DLQ"
        );
        let body: serde_json::Value =
            serde_json::from_slice(&serialised.oversize[0]).expect("a whole document");
        assert_eq!(body.get("i"), Some(&serde_json::json!(0)));
    }

    #[test]
    fn the_oversize_reason_names_the_size_and_the_budget() {
        let reason = oversize_reason(8_000_001, 8_000_000);
        assert!(reason.contains("8000001 bytes"), "{reason}");
        assert!(reason.contains("8000000 byte"), "{reason}");
    }

    /// A budget below one ordinary event would drop the entire batch as
    /// oversize, so it is clamped rather than obeyed.
    #[test]
    fn an_absurd_budget_is_clamped_not_obeyed() {
        let events = padded(4, 100);
        let (payloads, outcome) = serialise_events(&events, 1);
        assert_eq!(outcome.oversize, 0);
        assert_eq!(outcome.serialised, 4);
        assert_eq!(payloads.len(), 4);
    }

    /// The clamp raises the budget, and an event that sits BETWEEN the
    /// configured value and the floor is what tells the direction apart: the
    /// other way round it would be dropped as oversize rather than sent.
    #[test]
    fn the_clamp_raises_the_budget_rather_than_lowering_it() {
        let events = padded(1, 2_000);
        let (payloads, outcome) = serialise_events(&events, 512);

        assert_eq!(outcome.oversize, 0, "the event was judged against 512");
        assert_eq!(outcome.serialised, 1);
        assert!(
            payloads.first().is_some_and(|p| p.len() > 512),
            "a payload under 512 bytes means the budget was obeyed, not clamped"
        );
    }

    /// A budget ABOVE the floor is obeyed as given -- the clamp is a floor, not
    /// a replacement. An event between the two is what tells them apart.
    #[test]
    fn a_budget_above_the_floor_is_used_as_given() {
        let events = padded(1, 6_000);
        let (payloads, outcome) = serialise_events(&events, MIN_MESSAGE_BYTES * 2);

        assert_eq!(outcome.oversize, 0, "the floor was used instead of 8192");
        assert_eq!(payloads.len(), 1);
        assert_eq!(message_budget(MIN_MESSAGE_BYTES * 2), MIN_MESSAGE_BYTES * 2);
    }

    #[test]
    fn an_empty_batch_produces_no_messages() {
        let (payloads, outcome) = serialise_events(&[], 8192);
        assert_eq!(payloads, [] as [std::vec::Vec<u8>; 0]);
        assert_eq!(outcome.serialised, 0);
    }
}
