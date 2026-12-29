// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! The transform pipeline, one record at a time.
//!
//! One record is one event, and what the stage in front stamped on it is what
//! it goes out with. A transform that drops an event removes it from the
//! output. One that errors hands back why, for the record to be dead-lettered,
//! so one malformed record can't stall a partition.

use std::borrow::Cow;
use std::collections::BTreeMap;

use dfe_runtime::transform::{
    Original, PRESERVE_ORIGINAL_EVENT, Sent, keeps_content, settle_original,
};
use dfe_runtime::{Budget, Event, Transform, TransformError, TransformResult};
use serde::de::IgnoredAny;
use serde_json::Value;

use crate::conf::SourceConf;
use crate::envelope::hyperi_agent::UnreadCounts;
use crate::envelope::{Delivery, Resolution, Resolver, endpoint, kept, pass_on};

/// What a batch produced.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct BatchOutcome {
    /// Events that passed through and are in the output.
    pub emitted: usize,
    /// Events the transform asked to drop.
    pub dropped: usize,
    /// Events whose transform returned an error.
    pub errored: usize,
    /// Emitted events whose line was written back into `message`, because the
    /// input did not parse or the pipeline failed. Counted within `emitted`,
    /// not beside it.
    pub restored: usize,
}

impl BatchOutcome {
    /// Events seen, whatever became of them.
    pub const fn total(&self) -> usize {
        self.emitted + self.dropped + self.errored
    }
}

/// What a batch's envelopes turned out to be.
///
/// The flag is batch-wide rather than per event, which is how the
/// `envelope_contradicted` counter reads it: one increment per batch that saw
/// the condition at all.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct EnvelopeOutcome {
    /// What the log line reports: the first contradicting resolution, else the first.
    pub first: Option<Resolution>,
    /// At least one event contradicted the pinned family.
    pub contradicted: bool,
    /// The endpoint records passed through untransformed, by reason.
    pub unread: UnreadCounts,
    /// The endpoint records that went out with no `host.name`, by catalogue source.
    pub unnamed: BTreeMap<&'static str, u64>,
}

impl EnvelopeOutcome {
    /// Keep the resolution the log line reports, the first that contradicted the pin if any did.
    fn note(&mut self, resolution: Resolution) {
        if resolution.contradicted && !self.contradicted {
            self.contradicted = true;
            self.first = Some(resolution);
        } else {
            self.first.get_or_insert(resolution);
        }
    }
}

/// The fields dfe-receiver and dfe-fetcher stamp on a record, which dfe-loader
/// routes on.
const STAMPS: [&str; 8] = [
    "_org_id",
    "_source",
    "_source_fetcher",
    "_timestamp_received",
    "_timestamp_fetcher",
    "_org_id_original",
    "_source_original",
    "_timestamp_received_original",
];

/// The datasets whose pipeline masks part of a record, sorted.
pub const MASKING_DATASETS: [&str; 11] = [
    "beelzebub.logs",
    "canva.audit",
    "cisco_meraki.events",
    "doppel.alerts",
    "github.secret_scanning",
    "google_workspace.meet",
    "opencanary.events",
    "qualys_gav.asset",
    "servicenow.event",
    "spycloud.breach_record",
    "spycloud.compass",
];

/// The datasets whose pipelines read a sender's `event.original` ahead of `message`, sorted.
const READS_ORIGINAL: [&str; 7] = [
    "apache.error",
    "aws.lambda_logs",
    "grafana.logs",
    "hashicorp_vault.log",
    "infoblox_nios.log",
    "microsoft_sqlserver.log",
    "pps.log",
];

/// Whether a pipeline's mask is anywhere in `value`.
fn holds_mask(value: &Value) -> bool {
    match value {
        Value::String(text) => {
            matches!(text.as_str(), "REDACTED" | "[REDACTED]" | "XXXXXXXX")
                || text.contains("<REDACTED>")
        }
        Value::Array(items) => items.iter().any(holds_mask),
        Value::Object(fields) => fields.values().any(holds_mask),
        _ => false,
    }
}

/// Whether the event is tagged to keep `event.original`.
fn keeps_original(event: &Event) -> bool {
    match event.get("tags") {
        Some(Value::Array(tags)) => tags.iter().any(|tag| tag == PRESERVE_ORIGINAL_EVENT),
        Some(tag) => tag == PRESERVE_ORIGINAL_EVENT,
        None => false,
    }
}

/// The [`STAMPS`] a record arrived with, which it goes out with.
struct Stamps([Option<(String, Value)>; STAMPS.len()]);

impl Stamps {
    /// Where `key` sits in [`STAMPS`], found without hashing it.
    fn at(key: &str) -> Option<usize> {
        if !key.starts_with('_') {
            return None;
        }
        STAMPS.iter().position(|stamp| *stamp == key)
    }

    /// The stamps as the record arrived, before anything opens or unwraps it.
    fn sent(event: &Event) -> [Option<Value>; STAMPS.len()] {
        let mut sent = std::array::from_fn(|_| None);
        let fields = event.as_value().as_object();
        for (key, value) in fields.into_iter().flatten() {
            if let Some(slot) = Self::at(key).and_then(|at| sent.get_mut(at)) {
                *slot = Some(value.clone());
            }
        }
        sent
    }

    /// Remove every stamp `event` holds, looking up only the ones it does.
    fn remove(event: &mut Event) -> [Option<(String, Value)>; STAMPS.len()] {
        let mut removed = std::array::from_fn(|_| None);
        let Some(fields) = event.as_value_mut().as_object_mut() else {
            return removed;
        };
        let held = fields
            .keys()
            .filter_map(|key| Self::at(key))
            .fold(0_u32, |held, at| held | 1 << at);
        for (at, (key, slot)) in STAMPS.into_iter().zip(&mut removed).enumerate() {
            if held & (1 << at) != 0 {
                *slot = fields.shift_remove_entry(key);
            }
        }
        removed
    }

    /// Take the stamps off `event`, each as `sent` held it, so none it didn't arrive with stays.
    fn take(event: &mut Event, sent: [Option<Value>; STAMPS.len()]) -> Self {
        let mut sent = sent.into_iter();
        Self(Self::remove(event).map(|held| {
            let own = sent.next().flatten();
            held.map(|(key, _)| key).zip(own)
        }))
    }

    /// Put each one back, over whatever the pipeline wrote under its name.
    fn restore(self, event: &mut Event) {
        Self::remove(event);
        let Some(fields) = event.as_value_mut().as_object_mut() else {
            return;
        };
        fields.extend(self.0.into_iter().flatten());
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

impl Route<'_> {
    /// The data stream of the source whose transform runs.
    const fn dataset(&self) -> &'static str {
        match self {
            Self::Fixed(delivery) => delivery.dataset,
            Self::PerEvent(resolver) => resolver.dataset,
        }
    }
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
    let conf = SourceConf::default();
    let (out, batch) = run_batch(transform, &Route::Fixed(delivery), &conf, events);
    (out, batch.outcome)
}

/// Detect each event's envelope, unwrap it, set `conf` as `_conf`, then apply
/// `transform`.
///
/// A scalo `WorkBatch` spans partitions, so the family is read per event rather
/// than off the batch's first one.
pub fn transform_batch_resolved(
    transform: &dyn Transform,
    resolver: &Resolver,
    conf: &SourceConf,
    events: Vec<Event>,
) -> (Vec<Event>, BatchOutcome, EnvelopeOutcome) {
    let (out, batch) = run_batch(transform, &Route::PerEvent(resolver), conf, events);
    (out, batch.outcome, batch.envelopes)
}

fn run_batch(
    transform: &dyn Transform,
    route: &Route<'_>,
    conf: &SourceConf,
    events: Vec<Event>,
) -> (Vec<Event>, Batch) {
    let mut out = Vec::with_capacity(events.len());
    let mut batch = Batch::default();
    for event in events {
        out.extend(
            batch
                .run(transform, route, conf, event, None)
                .and_then(Result::ok),
        );
    }
    batch.log_failures();
    (out, batch)
}

/// What a run of events came to, added to an event at a time, so each one can
/// be serialised and freed before the next is read.
#[derive(Debug, Default)]
pub struct Batch {
    /// How many events went, dropped and failed.
    pub outcome: BatchOutcome,
    /// What their envelopes turned out to be.
    pub envelopes: EnvelopeOutcome,
    /// The first failure and whose transform it was.
    sample: Option<(String, String)>,
    /// The line the pipeline was given, in one buffer for every event.
    line: String,
}

impl Batch {
    /// Detect the event's envelope, unwrap it, set `conf` as `_conf` and apply
    /// `transform`. `None` is an event the transform dropped, and an error is
    /// why it failed.
    pub fn transform(
        &mut self,
        transform: &dyn Transform,
        resolver: &Resolver,
        conf: &SourceConf,
        event: Event,
    ) -> Option<Result<Event, String>> {
        self.run(transform, &Route::PerEvent(resolver), conf, event, None)
    }

    /// [`Batch::transform`] for an event [`crate::envelope::open`] has read, which returned `taken`.
    pub(crate) fn transform_opened(
        &mut self,
        transform: &dyn Transform,
        resolver: &Resolver,
        conf: &SourceConf,
        event: Event,
        taken: Option<Value>,
    ) -> Option<Result<Event, String>> {
        self.run(transform, &Route::PerEvent(resolver), conf, event, taken)
    }

    fn run(
        &mut self,
        transform: &dyn Transform,
        route: &Route<'_>,
        conf: &SourceConf,
        mut event: Event,
        carried: Option<Value>,
    ) -> Option<Result<Event, String>> {
        let sent_stamps = Stamps::sent(&event);
        let unwrapped = match route {
            Route::Fixed(delivery) => delivery.unwrap_for_pipeline(&mut event, carried),
            Route::PerEvent(resolver) => {
                let dataset = Some(resolver.dataset);
                let came = kept(&event, dataset);
                let taken = match crate::envelope::open(&mut event) {
                    Ok(taken) => taken.or(carried),
                    Err(e) => {
                        return Some(Err(self.failed(transform.name(), did_not_unwrap(&e))));
                    }
                };
                let resolution = resolver.resolve(&event);
                let unread = resolution.unread;
                if let Some(reason) = unread {
                    self.envelopes.note(resolution);
                    self.envelopes.unread.add(reason);
                    pass_on(&mut event, came, taken, dataset);
                    return Some(self.emitted(transform.name(), event));
                }
                let applied = resolution.delivery.unwrap_for_pipeline(&mut event, taken);
                self.envelopes.note(resolution);
                applied
            }
        };
        let mut late = match unwrapped {
            Ok(late) => late,
            Err(e) => return Some(Err(self.failed(transform.name(), did_not_unwrap(&e)))),
        };
        let stamps = Stamps::take(&mut event, sent_stamps);
        conf.apply(&mut event);
        // A blank copy of the line is none, and a pipeline reading it would parse nothing.
        let blank = |held: &Value| {
            held.is_null() || held.as_str().is_some_and(|text| text.trim().is_empty())
        };
        let copy = event
            .as_value()
            .get("event")
            .and_then(|fields| fields.get("original"));
        // The line that came is the line, so these pipelines are not given another.
        let beside = |held: &Value| {
            READS_ORIGINAL.binary_search(&route.dataset()).is_ok()
                && (event.as_value().get("message"))
                    .is_some_and(|line| !blank(line) && line != held)
        };
        if copy.is_some_and(|held| blank(held) || beside(held)) {
            event.remove("event.original");
        }
        let sent = Sent::mark(&event);
        self.line.clear();
        if let Some(message) = event.as_value().get("message").and_then(Value::as_str) {
            self.line.push_str(message);
        }
        let moved = late.line.take();
        match transform.transform(&mut event) {
            Ok(TransformResult::Continue) => {
                // Not every pipeline removes it, and it can hold a secret.
                event.remove("_conf");
                // Looked at only where a line is about to go back.
                let hide = MASKING_DATASETS.binary_search(&route.dataset()).is_ok()
                    && (event.has("_ingest.masked")
                        || event.has("error.message") && holds_mask(event.as_value()));
                // A pipeline that failed can leave its failure fields here.
                event.remove("_ingest");
                // A line the delivery moved is owed back where the pipeline kept nothing of it.
                if let Some(moved) = moved
                    && self.line.is_empty()
                    && !keeps_content(&event)
                {
                    self.line = moved;
                }
                let restored = if hide {
                    if !keeps_original(&event) {
                        event.remove("event.original");
                    }
                    false
                } else {
                    settle_original(&mut event, &sent, &self.line) == Original::Restored
                };
                stamps.restore(&mut event);
                if let Err(e) = late.stamp(&mut event) {
                    return Some(Err(self.failed(transform.name(), did_not_unwrap(&e))));
                }
                if let Some(source) = endpoint(route.dataset()) {
                    dfe_painless::windows::name_process(&mut event);
                    if event.get_str("host.name").is_none_or(str::is_empty) {
                        *self.envelopes.unnamed.entry(source).or_default() += 1;
                    }
                }
                let out = self.emitted(transform.name(), event);
                // Only an event that goes out counts as restored.
                self.outcome.restored += usize::from(restored && out.is_ok());
                Some(out)
            }
            Ok(TransformResult::Drop) => {
                self.outcome.dropped += 1;
                None
            }
            Err(e) => {
                let reason = format!("did not transform: {}", for_the_log(&e));
                Some(Err(self.failed(transform.name(), reason)))
            }
        }
    }

    /// Count an event that goes out, which is one JSON object whose record kept
    /// to its [`Budget`].
    pub(crate) fn emitted(&mut self, transform: &str, event: Event) -> Result<Event, String> {
        if let Err(over) = Budget::kept() {
            return Err(self.failed(transform, over.to_string()));
        }
        if !event.as_value().is_object() {
            return Err(self.failed(transform, "the event is not a JSON object".to_owned()));
        }
        self.outcome.emitted += 1;
        Ok(event)
    }

    /// Count an event that failed, and hand its reason back.
    pub(crate) fn failed(&mut self, transform: &str, reason: String) -> String {
        self.outcome.errored += 1;
        self.sample
            .get_or_insert_with(|| (transform.to_owned(), reason.clone()));
        reason
    }

    /// One line for all of them, because a device that mixes formats can fail
    /// every event.
    pub fn log_failures(&self) {
        if let Some((transform, sample)) = &self.sample {
            let errored = self.outcome.errored;
            tracing::warn!(transform, errored, sample, "events did not transform");
        }
    }
}

/// The dead-letter reason for an event whose envelope would not unwrap.
pub(crate) fn did_not_unwrap(error: &crate::Error) -> String {
    format!("did not unwrap: {}", shortened(error.to_string()))
}

/// Bytes of a grok's input that may reach a log line.
///
/// Enough to recognise which line it was, and short enough that 20,000 of them
/// could not export a batch of customer data into the service log.
const GROK_VALUE_LOG_MAX: usize = 120;

/// Bytes of any other transform error that may reach a log line. A date or
/// url-decode error quotes the value it could not read.
const ERROR_LOG_MAX: usize = 512;

/// One transform error, rendered for an operator, in the log and as the
/// dead-letter reason, rather than for the document.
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

/// Why a record can't be read as an event, which is its dead-letter reason.
#[derive(Debug, thiserror::Error)]
pub enum Unreadable {
    /// `MessagePack`, any other binary, or text.
    #[error("payload is not JSON")]
    NotJson(#[source] TransformError),
    /// A record is one event, so its producer has to send each object in a
    /// record of its own.
    #[error("payload holds more than one JSON object")]
    Several,
    /// Its values take more memory than one record may.
    #[error("payload is too large to read: {0}")]
    TooLarge(serde_json::Error),
}

/// The event one record holds, and whether bytes in it were replaced.
#[derive(Debug)]
pub struct Read {
    /// The event, or why there is none.
    pub event: Result<Event, Unreadable>,
    /// The payload was not valid UTF-8, and each bad sequence was replaced
    /// with U+FFFD, which is what Beats puts in for a file it can't decode.
    pub lossy: bool,
}

/// Read one record as the one event it holds. A record with nothing but white
/// space in it holds none.
///
/// The event is Beats-shaped: the raw vendor payload as a STRING in `message`.
/// A bare vendor object parses fine and transforms almost not at all, because
/// every processor after the first reads fields that only exist once `message`
/// has been unpacked.
pub fn read_record(payload: &[u8]) -> Option<Read> {
    // Borrowed where it is already valid UTF-8, straight from the transport's
    // buffer.
    let text = String::from_utf8_lossy(payload);
    if text.trim().is_empty() {
        return None;
    }
    let event = Event::from_json(&text).map_err(|e| match e {
        TransformError::Json(json) if json.is_data() => Unreadable::TooLarge(json),
        _ if holds_several(&text) => Unreadable::Several,
        other => Unreadable::NotJson(other),
    });
    Some(Read {
        event,
        lossy: matches!(text, Cow::Owned(_)),
    })
}

/// Whether `text` is a JSON object with another behind it.
fn holds_several(text: &str) -> bool {
    let mut objects = serde_json::Deserializer::from_str(text).into_iter::<IgnoredAny>();
    let mut opens = || {
        let rest = text.get(objects.byte_offset()..).unwrap_or_default();
        rest.trim_start().starts_with('{') && objects.next().is_some_and(|object| object.is_ok())
    };
    opens() && opens()
}

/// Why a transformed event can't go out.
#[derive(Debug, thiserror::Error)]
pub enum Unsendable {
    /// serde refused to serialise it.
    #[error("did not serialise: {0}")]
    Unserialisable(#[from] TransformError),
    /// On its own it is over the whole per-message budget. No broker would take
    /// it, and a retry would block the partition behind it.
    #[error(
        "event serialises to {bytes} bytes, over the {budget} byte per-message budget \
         (sink.max_message_bytes)"
    )]
    Oversize {
        /// The size it serialised to.
        bytes: usize,
        /// `sink.max_message_bytes`.
        budget: usize,
    },
}

/// Serialise one event as a message payload of its own.
///
/// ONE JSON document per payload, never NDJSON: dfe-loader parses exactly one
/// document per message (hyperi-io/dfe-transform-elastic#67).
///
/// `budget` bounds each payload on its own, because that is what a broker
/// bounds.
///
/// Written to `scratch` and copied out at its exact length: a payload is held
/// until it is delivered, and a buffer sized by a guess holds the guess.
///
/// # Errors
///
/// [`Unsendable`] when it won't serialise, or is over `budget`.
pub fn serialise_event(
    event: &Event,
    budget: usize,
    scratch: &mut Vec<u8>,
) -> Result<Vec<u8>, Unsendable> {
    scratch.clear();
    let bytes = if Budget::is_large() {
        let mut capped = Capped {
            out: scratch,
            most: budget,
            bytes: 0,
        };
        event.write_json(&mut capped)?;
        capped.bytes
    } else {
        event.write_json(&mut *scratch)?;
        scratch.len()
    };
    if bytes > budget {
        return Err(Unsendable::Oversize { bytes, budget });
    }
    Ok(scratch.clone())
}

/// Counts what is written and keeps no more than `most` bytes of it.
struct Capped<'a> {
    out: &'a mut Vec<u8>,
    most: usize,
    bytes: usize,
}

impl std::io::Write for Capped<'_> {
    fn write(&mut self, part: &[u8]) -> std::io::Result<usize> {
        self.bytes += part.len();
        if self.bytes <= self.most {
            self.out.extend_from_slice(part);
        }
        Ok(part.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// What serialising a batch produced.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct SerialiseOutcome {
    /// Events that became an outbound message.
    pub serialised: usize,
    /// Events over the per-message budget.
    pub oversize: usize,
    /// Events serde refused to serialise.
    pub failed: usize,
}

/// [`serialise_event`] over a batch, for tests, benches and offline tools that
/// only count what can't go out.
#[must_use]
pub fn serialise_events(events: &[Event], budget: usize) -> (Vec<Vec<u8>>, SerialiseOutcome) {
    let mut payloads = Vec::with_capacity(events.len());
    let mut outcome = SerialiseOutcome::default();
    let mut scratch = Vec::with_capacity(1024);
    for event in events {
        match serialise_event(event, budget, &mut scratch) {
            Ok(payload) => {
                outcome.serialised += 1;
                payloads.push(payload);
            }
            Err(Unsendable::Oversize { .. }) => outcome.oversize += 1,
            Err(Unsendable::Unserialisable(_)) => outcome.failed += 1,
        }
    }
    (payloads, outcome)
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

    fn read(payload: impl AsRef<[u8]>) -> Event {
        let read = read_record(payload.as_ref()).expect("not blank");
        read.event.expect("one JSON document")
    }

    fn three() -> Vec<Event> {
        [r#"{"a":1}"#, r#"{"a":2}"#, r#"{"a":3}"#].map(read).into()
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

    /// A record is one event however its JSON is laid out, and nothing where it
    /// is not one document.
    #[test]
    fn a_record_is_one_document_or_none() {
        // `{"message": "hello", "n": 1}` as `MessagePack`.
        let messagepack = b"\x82\xa7message\xa5hello\xa1n\x01";
        let list = format!("{{\"a\":[{}0]}}", "0,".repeat(1 << 19));
        for (name, payload, refused) in [
            ("on one line", &b"{\"a\":[1,2]}"[..], None),
            ("ending in a newline", b"{\"a\":[1,2]}\r\n", None),
            ("over several lines", b"{\n  \"a\": [\n1,\n2\n]\n}", None),
            (
                "two objects",
                b"{\"a\":[1,2]}\n{\"a\":[1,2]}\n",
                Some("payload holds more than one JSON object"),
            ),
            ("an object and text", b"{} x", Some("payload is not JSON")),
            ("not JSON", b"{not json}", Some("payload is not JSON")),
            ("MessagePack", messagepack, Some("payload is not JSON")),
            (
                "too large",
                list.as_bytes(),
                Some("payload is too large to read"),
            ),
        ] {
            let read = read_record(payload).expect(name);
            assert_eq!(read.lossy, payload == messagepack, "{name}");
            if let Some(reason) = refused {
                let error = read.event.expect_err(name).to_string();
                assert!(error.starts_with(reason), "{name}: {error}");
            } else {
                let event = read.event.expect(name);
                assert_eq!(event.as_value(), &serde_json::json!({"a": [1, 2]}));
            }
        }
        assert!(read_record(b" \r\n").is_none());
    }

    /// Writes a value of its own under every stamp, and the event over with a
    /// list where `whole` is set.
    struct Overwrites {
        whole: bool,
    }
    impl Transform for Overwrites {
        fn name(&self) -> &str {
            "overwrites"
        }
        fn transform(&self, e: &mut Event) -> TransformOutcome<TransformResult> {
            for key in STAMPS {
                e.set(key, "pipeline")?;
            }
            if self.whole {
                *e.as_value_mut() = serde_json::json!([]);
            }
            Ok(TransformResult::Continue)
        }
    }

    /// An event goes out with the stamps it came with, whatever its pipeline
    /// wrote, and one that is no longer an object doesn't go.
    #[test]
    fn an_event_keeps_the_stamps_it_came_with() {
        let all = STAMPS.map(|key| (key.to_owned(), key.into()));
        for came in [&all[..], &all[..2], &[]] {
            let came = Value::Object(came.iter().cloned().collect());
            let (out, _) =
                transform_batch(&Overwrites { whole: false }, vec![Event::new(came.clone())]);
            assert_eq!(out[0].as_value(), &came);
        }
        let (out, outcome) = transform_batch(&Overwrites { whole: true }, three());
        assert_eq!((out.len(), outcome.errored), (0, 3));
    }

    /// Only a source whose records are a host's own is counted.
    #[test]
    fn a_host_record_with_no_name_is_counted_by_its_source() {
        let line = "type=EXECVE msg=audit(1.0:1): argc=1 a0=\"id\"";
        let named = format!("node=web1 {line}");
        for (source, message, want) in [
            ("linux_endpoint", line, Some("linux-endpoint")),
            ("linux_endpoint", &named, None),
            ("linux_endpoint", "not a record", None),
            ("auditd_log", line, Some("auditd-log")),
            ("cisco_asa", line, None),
        ] {
            let source = crate::registry::source(&format!("filebeat.{source}.default")).unwrap();
            let setting = crate::envelope::EnvelopeSetting::Auto;
            let resolver = Resolver::new(setting, source.framing, source.dataset);
            let event = Event::new(serde_json::json!({ "message": message }));
            let (_, _, envelopes) = transform_batch_resolved(
                source.transform,
                &resolver,
                &SourceConf::default(),
                vec![event],
            );
            let want: BTreeMap<_, _> = want.map(|label| (label, 1)).into_iter().collect();
            assert_eq!(envelopes.unnamed, want, "{message}");
        }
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
                let nested = read_record(line.as_bytes()).is_some_and(|read| read.event.is_err());

                let vendor = serde_json::json!({ "a.".repeat(levels) + "a": 1 }).to_string();
                let record = serde_json::json!({ "message": vendor }).to_string();
                let transform =
                    crate::registry::lookup("filebeat.keycloak_log.default").expect("registered");
                let (out, outcome) = transform_batch(transform, vec![read(record)]);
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

    #[test]
    fn a_pipelines_scratch_fields_never_leave() {
        let line = br#"{"a":1,"_conf":{"b":2},"_ingest":{"on_failure_message":"c"}}"#;
        let (out, _) = transform_batch(&Passthrough, vec![read(line)]);
        assert_eq!(out[0].as_value(), &serde_json::json!({ "a": 1 }));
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
        let (out, outcome) = transform_batch(&MovesMessage, vec![read(UNTAGGED)]);
        assert_eq!((outcome.emitted, outcome.restored), (1, 1));
        assert_eq!(out[0].get_str("message"), Some("a"));
        assert!(!out[0].has("event.original"));
    }

    #[test]
    fn a_tagged_event_keeps_event_original_and_restores_nothing() {
        let (out, outcome) = transform_batch(&MovesMessage, vec![read(TAGGED)]);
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
        let (out, outcome) = transform_batch(&CopiesMessage, vec![read(UNTAGGED)]);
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
        let (payloads, _) = serialise_events(&out, 8192);
        let back: Vec<Event> = payloads.iter().map(read).collect();
        let values = |events: &[Event]| -> Vec<Value> {
            events.iter().map(|e| e.as_value().clone()).collect()
        };
        assert_eq!(values(&back), values(&three()));
    }

    /// Events roughly the size of a real ECS document, so the split is
    /// exercised at a realistic ratio rather than at one event per chunk.
    fn padded(count: usize, bytes: usize) -> Vec<Event> {
        let filler = "x".repeat(bytes);
        (0..count)
            .map(|i| Event::new(serde_json::json!({ "i": i, "pad": filler })))
            .collect()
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

        // The same event as a record's, which is held to the budget as it is
        // written rather than after.
        let record = Budget::start();
        let event = read(&payloads[0]);
        let mut scratch = Vec::new();
        let sent = serialise_event(&event, budget, &mut scratch).expect("at the budget");
        assert_eq!(sent, payloads[0]);
        let over = serialise_event(&event, budget - 1, &mut scratch).expect_err("over it");
        assert!(over.to_string().contains("to 8000000 bytes"), "{over}");
        assert!(scratch.len() < budget);
        drop(record);

        let (payloads, outcome) = serialise_events(&padded(1, budget - overhead + 1), budget);
        assert_eq!(payloads, [] as [Vec<u8>; 0]);
        assert_eq!((outcome.serialised, outcome.oversize), (0, 1));
    }

    #[test]
    fn an_empty_batch_produces_no_messages() {
        let (payloads, outcome) = serialise_events(&[], 8192);
        assert_eq!(payloads, [] as [std::vec::Vec<u8>; 0]);
        assert_eq!(outcome.serialised, 0);
    }
}
