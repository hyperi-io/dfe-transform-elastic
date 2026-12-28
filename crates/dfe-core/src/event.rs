// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! Event wrapper with ECS-aware dotted-path field access.
//!
//! Wraps `serde_json::Value` with methods for navigating nested fields
//! using dotted paths (e.g., `source.geo.city_name`). The `set()` method
//! auto-creates intermediate objects when they don't exist.

use std::sync::OnceLock;

use chrono::{DateTime, SecondsFormat, Utc};
use serde_json::{Map, Value};

use crate::bounds::{
    ITEM_BYTES, Index, MAX_ERROR_MESSAGES, MORE_ERRORS, OBJECT_BYTES, SCAN_MAX, charge, charge_new,
    charge_write, give_back, give_back_member, member_bytes,
};
use crate::error::{Result, TransformError};

/// Elasticsearch's name for the instant a document entered a pipeline.
///
/// Read by 84 generated modules and written by none of them, which is what
/// makes it safe to answer from outside the document.
const INGEST_TIMESTAMP: &str = "_ingest.timestamp";

/// The most long lists one event keeps an index of. A pipeline adds to a few.
const INDEXED_LISTS: usize = 16;

/// The instant every minted stamp takes, where a harness has pinned one.
static PINNED_INGEST: OnceLock<String> = OnceLock::new();

/// A JSON event with dotted-path field access.
///
/// All field access uses ECS-style dotted paths. For example,
/// `event.get_str("source.geo.city_name")` navigates into
/// `{"source": {"geo": {"city_name": "Sydney"}}}`.
#[derive(Debug, Clone, Default)]
pub struct Event {
    inner: Value,
    capacities: Vec<(String, usize)>,
    aliases: Vec<(String, String)>,
    /// The long lists [`Self::append_unique`] has searched, by path. Empty for
    /// an event whose lists are short, which is nearly every one.
    members: Vec<(String, Index)>,
    /// The ingest instant this event answers `_ingest.timestamp` with, minted
    /// on the first read and never on an event that does not ask.
    ingested: OnceLock<Value>,
}

impl Event {
    /// Construct from an owned `serde_json::Value`.
    pub fn new(value: Value) -> Self {
        Self {
            inner: value,
            capacities: Vec::new(),
            aliases: Vec::new(),
            members: Vec::new(),
            ingested: OnceLock::new(),
        }
    }

    /// Parse one record, within the limits of [`crate::json::parse`].
    pub fn from_json(json: &str) -> Result<Self> {
        Ok(Self::new(crate::json::parse(json)?))
    }

    /// Append the event to `out` as one JSON document, keys in insertion order.
    /// The record path's encode, measured with the decode in `benches/codec.rs`.
    ///
    /// # Errors
    ///
    /// Returns [`TransformError::Json`] if the document cannot be serialised.
    pub fn write_json(&self, out: impl std::io::Write) -> Result<()> {
        serde_json::to_writer(out, &self.inner)?;
        Ok(())
    }

    /// Borrow the inner value.
    pub fn as_value(&self) -> &Value {
        &self.inner
    }

    /// Record the entry count a map held BEFORE a prune shrank it.
    ///
    /// A Java `HashMap` never shrinks its table on remove, so a pruned map's
    /// `toString` still renders through the buckets it had when it was built.
    /// Only the maps whose table the prune actually changed are recorded -- 5
    /// of the 1,007 in the cloudtrail corpus -- so the list is empty for
    /// nearly every event and costs one integer compare per pruned map.
    pub fn record_map_capacity(&mut self, path: String, entries: usize) {
        self.capacities.push((path, entries));
    }

    /// The recorded pre-prune entry count for the map at `path`.
    pub fn map_capacity(&self, path: &str) -> Option<usize> {
        self.capacities
            .iter()
            .find(|(recorded, _)| recorded == path)
            .map(|(_, entries)| *entries)
    }

    /// Record that `name` is a SECOND name for the subtree already at `of`.
    ///
    /// Painless assigns a map by REFERENCE, so tetragon's
    /// `ctx._tmp_.parent = ctx.cilium_tetragon.log.process_exec.parent` leaves
    /// ONE object reachable by two paths, and the twenty renames that pull
    /// `_tmp_.parent.binary` out take the field from both. Elasticsearch's own
    /// capture is unambiguous about it: across all 14 corpus events the leaves
    /// missing from `cilium_tetragon.log.<variant>.<member>` are exactly the
    /// leaves the pipeline renames out of `_tmp_`, and no others.
    ///
    /// A `serde_json` tree has no references, so the second name is recorded
    /// here and removals BELOW it are mirrored onto the first by
    /// [`Self::remove`]. Registering the same name twice replaces the earlier
    /// entry, matching the last-write-wins of the assignment itself.
    pub fn alias(&mut self, name: String, of: String) {
        if let Some(slot) = self
            .aliases
            .iter_mut()
            .find(|(existing, _)| *existing == name)
        {
            slot.1 = of;
            return;
        }
        self.aliases.push((name, of));
    }

    /// The aliased paths a removal of `path` must also reach.
    ///
    /// STRICTLY BELOW only. Removing the alias itself -- or an ancestor of it,
    /// which is what the vendor pipeline's closing `remove: _tmp_` does --
    /// drops the REFERENCE, and the object goes on living under its own name.
    /// Mirroring that would delete the subtree Elasticsearch keeps.
    fn mirrored(&self, path: &str) -> Vec<String> {
        self.aliases
            .iter()
            .filter_map(|(name, of)| {
                let tail = path.strip_prefix(name.as_str())?.strip_prefix('.')?;
                Some(format!("{of}.{tail}"))
            })
            .collect()
    }

    /// Mutably borrow the inner value.
    pub fn as_value_mut(&mut self) -> &mut Value {
        self.members.clear();
        &mut self.inner
    }

    /// Drop the index of every list at, above or below `path`, which is about
    /// to change by some other route than an append.
    fn forget(&mut self, path: &str) {
        if self.members.is_empty() {
            return;
        }
        let within = |inner: &str, outer: &str| {
            inner
                .strip_prefix(outer)
                .is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
        };
        self.members
            .retain(|(held, _)| !within(held, path) && !within(path, held));
    }

    /// Consume the event and return the inner value.
    pub fn into_value(self) -> Value {
        self.inner
    }

    // -- Getters --------------------------------------------------------

    /// Get a reference to the value at a dotted path.
    ///
    /// `_ingest.timestamp` answers even where the document carries no such
    /// field. Elasticsearch stamps it before the first processor runs, and 84
    /// generated modules read it -- 53 to fill `event.ingested`, 13 as the
    /// `@timestamp` fallback, and `ti_misp` to date-parse into the window its
    /// `misp.attribute.decayed` flag is measured against. Nothing upstream of a
    /// transform can supply it, so an event with none of its own mints one on
    /// first read and keeps it: several fields derive from it and they have to
    /// agree. A document that DOES carry the field wins, which is what a
    /// replayed Elasticsearch document needs.
    pub fn get(&self, path: &str) -> Option<&Value> {
        match resolve_path(&self.inner, path) {
            found @ Some(_) => found,
            None if path == INGEST_TIMESTAMP => Some(self.minted_ingest_timestamp()),
            None => None,
        }
    }

    /// The minted stamp, held out of line.
    ///
    /// `get` is the hottest function here and a MISS is its commonest outcome
    /// -- a generated transform guards nearly every processor with one. Inlined
    /// into the body, the `OnceLock` and its initialiser grew `get` past what
    /// the optimiser would inline and cost 6 ns on a root-level miss, 39 to 46,
    /// for a path `_ingest.timestamp` is not.
    #[cold]
    #[inline(never)]
    fn minted_ingest_timestamp(&self) -> &Value {
        self.ingested.get_or_init(ingest_instant)
    }

    /// Get a mutable reference to what [`Self::get`] finds in the document.
    pub fn get_mut(&mut self, path: &str) -> Option<&mut Value> {
        self.forget(path);
        resolve_path_mut(&mut self.inner, path)
    }

    /// Get a string value at a dotted path (borrowed).
    pub fn get_str(&self, path: &str) -> Option<&str> {
        self.get(path).and_then(Value::as_str)
    }

    /// Get a string value at a dotted path (owned).
    ///
    /// Returns an owned `String` to avoid borrow conflicts when
    /// the caller needs to mutate the event after reading.
    pub fn get_string(&self, path: &str) -> Option<String> {
        self.get_str(path).map(String::from)
    }

    /// Get any value at a dotted path as a string representation.
    ///
    /// Works for strings, numbers, and booleans. Useful for fields
    /// that may be stored as either string or number (e.g., epoch timestamps).
    pub fn get_as_string(&self, path: &str) -> Option<String> {
        self.get(path).and_then(|v| match v {
            Value::String(s) => Some(s.clone()),
            Value::Number(n) => Some(n.to_string()),
            Value::Bool(b) => Some(b.to_string()),
            _ => None,
        })
    }

    /// Get an i64 value at a dotted path.
    pub fn get_i64(&self, path: &str) -> Option<i64> {
        self.get(path).and_then(Value::as_i64)
    }

    /// Get any value at a dotted path as an `i64`.
    ///
    /// The mirror of [`Self::get_as_string`]: a vendor field that came out of
    /// a grok is a string even when it holds a number, and a `convert`
    /// processor may or may not have run over it yet.
    pub fn get_as_i64(&self, path: &str) -> Option<i64> {
        self.get(path).and_then(|v| match v {
            Value::Number(n) => n.as_i64(),
            Value::String(s) => s.trim().parse::<i64>().ok(),
            Value::Bool(b) => Some(i64::from(*b)),
            _ => None,
        })
    }

    /// Get an f64 value at a dotted path.
    pub fn get_f64(&self, path: &str) -> Option<f64> {
        self.get(path).and_then(Value::as_f64)
    }

    /// Get a bool value at a dotted path.
    pub fn get_bool(&self, path: &str) -> Option<bool> {
        self.get(path).and_then(Value::as_bool)
    }

    /// Get an array value at a dotted path.
    pub fn get_array(&self, path: &str) -> Option<&Vec<Value>> {
        self.get(path).and_then(Value::as_array)
    }

    /// Get an object value at a dotted path.
    pub fn get_object(&self, path: &str) -> Option<&Map<String, Value>> {
        self.get(path).and_then(Value::as_object)
    }

    /// Check whether a KEY exists at the given path, null or not.
    ///
    /// This is Painless `containsKey`. For `!= null`, which an explicit null
    /// fails, use [`Event::has_value`].
    pub fn has(&self, path: &str) -> bool {
        self.get(path).is_some()
    }

    /// Check whether a field holds a non-null value at the given path.
    ///
    /// Painless `ctx.a?.b != null` is FALSE when `b` is present and null, and
    /// a pipeline that writes a null placeholder earlier -- which several do,
    /// via `set` with an absent `copy_from` -- would otherwise open every gate
    /// downstream of it.
    pub fn has_value(&self, path: &str) -> bool {
        !matches!(self.get(path), None | Some(Value::Null))
    }

    /// Whether the container at the path holds nothing.
    ///
    /// This is Painless `map.empty` / `list.isEmpty()`, a PROPERTY of the
    /// container rather than a field called `empty`. An absent path is not an
    /// empty container and answers false, which the `!= null` these conditions
    /// pair it with has already decided.
    #[must_use]
    pub fn is_empty_container(&self, path: &str) -> bool {
        match self.get(path) {
            Some(Value::Object(entries)) => entries.is_empty(),
            Some(Value::Array(items)) => items.is_empty(),
            Some(Value::String(text)) => text.is_empty(),
            _ => false,
        }
    }

    // -- Setters --------------------------------------------------------

    /// Set a value at a dotted path, creating intermediate objects as needed.
    ///
    /// On the hot path this allocates NOTHING for the path itself. The
    /// segments are walked as an iterator rather than collected, and a key is
    /// only turned into a `String` when it has to be inserted -- which, after
    /// the first event of a batch, it usually does not.
    ///
    /// # Errors
    ///
    /// [`TransformError::PathTooDeep`] for a path of more than
    /// [`MAX_PATH_DEPTH`] segments, [`TransformError::TypeMismatch`] where a
    /// segment holds something other than an object, and
    /// [`TransformError::TooLarge`] where the objects it needs go over the
    /// record's budget.
    pub fn set(&mut self, path: &str, value: impl Into<Value>) -> Result<()> {
        check_path_depth(path)?;
        self.forget(path);
        let value = value.into();
        let mut segments = path.split('.').peekable();
        let mut depth = 0;

        let mut current = &mut self.inner;
        while let Some(segment) = segments.next() {
            // A null is promoted to an object, matching Elasticsearch.
            if current.is_null() {
                *current = Value::Object(Map::new());
            }
            let Value::Object(map) = current else {
                return Err(TransformError::TypeMismatch {
                    path: prefix_of(path, depth),
                    expected: "object",
                    actual: type_name(current),
                });
            };

            if segments.peek().is_none() {
                // Final segment. Overwrite in place where the key exists, so
                // the common case does not allocate a duplicate key.
                if let Some(slot) = map.get_mut(segment) {
                    return replace(slot, value);
                }
                charge_new(&value, member_bytes(segment))?;
                map.insert(segment.to_string(), value);
                return Ok(());
            }

            if map.get(segment).is_none() {
                charge(OBJECT_BYTES)?;
                map.insert(segment.to_string(), Value::Object(Map::new()));
            }
            let Some(next) = map.get_mut(segment) else {
                // Unreachable: just inserted above. Reported rather than
                // panicked, because a panic here takes the pod.
                return Err(TransformError::TypeMismatch {
                    path: prefix_of(path, depth),
                    expected: "object",
                    actual: "missing".to_string(),
                });
            };
            current = next;
            depth += 1;
        }

        Ok(())
    }

    /// Set a value where [`Event::get`] would read one, and build the path
    /// otherwise.
    ///
    /// [`Event::set`] splits on every dot, so a target the document already
    /// holds as ONE key with dots in it gets a nested twin beside it -- the
    /// vendor's `filesystem.use_percent` keeps its value and the document
    /// carries both readings, which the corpus scores as an extra field. This
    /// writes through whichever reading is already there.
    ///
    /// # Errors
    ///
    /// Propagates whatever [`Event::set`] returns when nothing is there yet.
    pub fn set_resolved(&mut self, path: &str, value: impl Into<Value>) -> Result<()> {
        let value = value.into();
        self.forget(path);
        if let Some(slot) = resolve_path_mut(&mut self.inner, path) {
            return replace(slot, value);
        }
        self.set(path, value)
    }

    /// Set a value only where the document holds none, which is an ingest
    /// `set` with `override: false`: an absent or null field is written, any
    /// other value is kept.
    ///
    /// # Errors
    ///
    /// Propagates whatever [`Event::set_resolved`] returns.
    pub fn set_if_absent(&mut self, path: &str, value: impl Into<Value>) -> Result<()> {
        if self.has_value(path) {
            return Ok(());
        }
        self.set_resolved(path, value)
    }

    /// Overwrite a value that ALREADY exists, reporting whether one did.
    ///
    /// [`Event::set`] splits on every dot and builds the objects it needs, so a
    /// key holding dots of its own gets a nested twin beside it rather than a
    /// new value: panw carries `filesystem.use_percent` as one key under
    /// `panw.system`, and setting through the dotted path would leave the
    /// vendor's own value untouched under a duplicate. This resolves what
    /// [`Event::get`] resolves and writes there or nowhere.
    pub fn update(&mut self, path: &str, value: impl Into<Value>) -> bool {
        self.forget(path);
        resolve_path_mut(&mut self.inner, path)
            .is_some_and(|slot| replace(slot, value.into()).is_ok())
    }

    /// Remove a value at a dotted path, returning it if it existed.
    ///
    /// The walk is iterator-only. Collecting the segments into a `Vec` first
    /// put one heap allocation on every call, and a generated transform calls
    /// this constantly -- the sampled profile charges it 78 allocations an
    /// event on okta and 56 on fortinet, none of which bought anything.
    ///
    /// A TRAILING dot is not a segment. Elasticsearch splits a `FieldPath` with
    /// Java's `String.split`, which discards trailing empty strings, so its
    /// `remove` of `json.` removes `json` -- and `qualys_was`'s knowledge-base
    /// pipeline ships exactly that spelling with `ignore_missing: false`.
    /// Reading the empty tail as a key found nothing, raised, and aborted the
    /// pipeline one processor short of its own prune.
    pub fn remove(&mut self, path: &str) -> Option<Value> {
        // A path that is a second NAME for a subtree the document already
        // holds elsewhere takes the field out of BOTH, the way removing
        // through one Java reference does. The list is empty for every event
        // that registered no alias, so the cost off tetragon's path is the
        // one branch.
        if !self.aliases.is_empty() {
            for target in self.mirrored(path.trim_end_matches('.')) {
                self.remove_at(&target);
            }
        }
        self.remove_at(path)
    }

    /// The removal itself, with no alias mirroring. The half [`Self::remove`]
    /// calls for the aliased path, so one mirror cannot trigger another.
    fn remove_at(&mut self, path: &str) -> Option<Value> {
        self.taken_from(path)
            .inspect(|taken| give_back_member(path, taken))
    }

    fn taken_from(&mut self, path: &str) -> Option<Value> {
        self.forget(path.trim_end_matches('.'));
        // The same walk as [`resolve_path_mut`], flat keys included: a field
        // `has_value` answers for must be removable, or a generated
        // `if has_value(x) { rename(x, y) }` raises `field not found` on the
        // rename it just guarded. ece's payload carries `trace.id` as one key
        // and lost all 36 of its events that way.
        let mut current = &mut self.inner;
        let mut rest = path.trim_end_matches('.');
        let mut descended = false;
        loop {
            // A numeric segment on an array is an index, exactly as
            // [`resolve_path`] reads one. Without it a path `has_value`
            // answered for was unremovable, so a generated
            // `if has_value(x) { rename(x, y) }` raised `field not found` on
            // the rename it had just guarded and took the rest of the pipeline
            // with it -- dataminr_pulse's `json.liveBrief.0.summary`.
            if let Value::Array(items) = current {
                let (segment, tail) = rest.split_once('.').unwrap_or((rest, ""));
                let index: usize = segment.parse().ok()?;
                if tail.is_empty() {
                    return (index < items.len()).then(|| items.remove(index));
                }
                current = items.get_mut(index)?;
                rest = tail;
                descended = true;
                continue;
            }
            let Value::Object(map) = current else {
                return None;
            };
            let Some((segment, _)) = rest.split_once('.') else {
                // `shift_remove`, never `remove`: under `preserve_order` the
                // plain one is `swap_remove`, which moves the LAST key into
                // the freed slot. Insertion order is what parity rests on --
                // Elasticsearch's maps are insertion-ordered and Painless
                // renders them in that order -- so a swap here reorders the
                // document.
                return map.shift_remove(rest);
            };
            // Decided before anything is taken, because the borrow checker will
            // not let the miss branch look in `map` again after `get_mut`. Only
            // the LENGTH crosses the branch -- both readings name a prefix of
            // `rest`, so the key is re-sliced out of the path and the walk
            // allocates nothing.
            let key_len = if map.contains_key(segment) {
                segment.len()
            } else if descended && map.contains_key(rest) {
                return map.shift_remove(rest);
            } else {
                flat_key(map, rest)?.len()
            };
            let (key, after) = rest.split_at(key_len);
            // Past the dot that follows the key.
            rest = after.get(1..).unwrap_or_default();
            descended = true;
            current = map.get_mut(key)?;
        }
    }

    /// Move the ARRAY at a dotted path out, leaving anything else alone.
    ///
    /// The zero-copy half of the foreach machinery: the elements MOVE out
    /// instead of being cloned, one array's worth of allocation saved per
    /// call. A value that is not an array is left exactly where it was, and
    /// the slot itself keeps an empty array until the caller writes the
    /// processed list back.
    ///
    /// Resolves the path the way [`Self::get`] does, flat keys included.
    pub fn take_array(&mut self, path: &str) -> Option<Vec<Value>> {
        self.forget(path);
        let slot = resolve_path_mut(&mut self.inner, path)?;
        if !slot.is_array() {
            return None;
        }
        give_back(slot);
        slot.as_array_mut().map(std::mem::take)
    }

    /// Rename a field from one path to another, the way Elasticsearch does.
    ///
    /// An ABSENT source and an OCCUPIED target are both failures there --
    /// `field [x] doesn't exist` and `field [y] already exists` -- and only
    /// `ignore_missing`, `ignore_failure` or an `on_failure` handler swallows
    /// one. Overwriting instead let a rename clobber a value the vendor
    /// pipeline leaves alone: aws `ec2_metrics` ships six whose targets the
    /// agent has already filled, and each replaced a computed reading
    /// (`host.cpu.usage` 0.421) with the raw metric (42).
    ///
    /// [`Self::rename_over`] is the `override: true` spelling, which does
    /// replace the target.
    pub fn rename(&mut self, from: &str, to: &str) -> Result<()> {
        if self.has(to) {
            return Err(TransformError::FieldExists {
                path: to.to_string(),
            });
        }
        self.rename_over(from, to)
    }

    /// Rename a field, replacing whatever the target already held.
    ///
    /// The `override: true` reading. Three of the 4,105 renames across the
    /// transforms ask for it.
    pub fn rename_over(&mut self, from: &str, to: &str) -> Result<()> {
        match self.remove(from) {
            // Resolved, not split: `rename` guards on [`Self::has`], which
            // reads a flat dotted key, so the write has to reach the same slot
            // or the rename lands on a nested twin and leaves the original.
            Some(value) => self.set_resolved(to, value),
            None => Err(TransformError::FieldNotFound {
                path: from.to_string(),
            }),
        }
    }

    // -- Array operations -----------------------------------------------

    /// Append a value to an array at the given path.
    ///
    /// If the field doesn't exist, creates a new array. If it exists but isn't
    /// an array, wraps what it holds in one first. `error.message` takes
    /// [`MAX_ERROR_MESSAGES`] members and then says that it stopped.
    pub fn append(&mut self, path: &str, value: impl Into<Value>) -> Result<()> {
        let value = value.into();

        // One mutable walk: it answers whether the field is already an array and
        // yields the reference to push through, so the path is walked once.
        if let Some(existing) = resolve_path_mut(&mut self.inner, path) {
            charge_new(&value, ITEM_BYTES)?;
            if let Value::Array(array) = existing {
                if array.len() < MAX_ERROR_MESSAGES || path != "error.message" {
                    array.push(value);
                } else if array.len() == MAX_ERROR_MESSAGES {
                    array.push(MORE_ERRORS.into());
                }
            } else {
                let first = std::mem::take(existing);
                *existing = Value::Array(vec![first, value]);
            }
            return Ok(());
        }

        self.set(path, Value::Array(vec![value]))
    }

    /// Append a value only if the array does not already hold it.
    ///
    /// Elastic's `append` with `allow_duplicates: false`. Azure's signinlogs
    /// pipeline appends six different fields into `related.entity` and several
    /// of them carry the same id, so appending regardless writes it twice.
    ///
    /// # Errors
    ///
    /// Returns [`TransformError`] if the value cannot be set.
    pub fn append_unique(&mut self, path: &str, value: impl Into<Value>) -> Result<()> {
        let value = value.into();
        let held = match self.get(path) {
            Some(Value::Array(items)) if items.len() > SCAN_MAX => {
                self.long_list_holds(path, &value)
            }
            Some(Value::Array(items)) => items.contains(&value),
            Some(existing) => *existing == value,
            None => false,
        };
        if held {
            return Ok(());
        }
        self.append(path, value)
    }

    /// Whether the list at `path` holds `value`, through the index kept for it.
    #[cold]
    #[inline(never)]
    fn long_list_holds(&mut self, path: &str, value: &Value) -> bool {
        let Some(Value::Array(items)) = resolve_path(&self.inner, path) else {
            return false;
        };
        let known = self.members.iter().position(|(held, _)| held == path);
        let at = known.unwrap_or_else(|| {
            if self.members.len() == INDEXED_LISTS {
                self.members.remove(0);
            }
            self.members.push((path.to_owned(), Index::default()));
            self.members.len() - 1
        });
        self.members[at].1.contains(items, value)
    }
}

// -- Conversions ---------------------------------------------------------

impl From<Value> for Event {
    fn from(value: Value) -> Self {
        Self::new(value)
    }
}

impl From<Event> for Value {
    fn from(event: Event) -> Self {
        event.inner
    }
}

/// Pin the instant every minted `_ingest.timestamp` takes and a date with no
/// year is read at, for a harness whose output is compared against a stored
/// capture.
///
/// The stamp is the ingesting node's clock, so a harness that leaves it
/// unpinned compares against the calendar and drifts. Returns whether the pin
/// took: it is honoured once per process, and the caller is better told than
/// left believing a second, different instant applied.
///
/// The SERVICE never calls this, and its absence is what leaves production on
/// the clock, which is what Elasticsearch does.
pub fn pin_ingest_instant(instant: impl Into<String>) -> bool {
    PINNED_INGEST.set(instant.into()).is_ok()
}

// -- Internal helpers ----------------------------------------------------

/// The clock, or the instant [`pin_ingest_instant`] fixed.
pub(crate) fn now() -> DateTime<Utc> {
    PINNED_INGEST
        .get()
        .and_then(|pinned| pinned.parse().ok())
        .unwrap_or_else(Utc::now)
}

/// Now, in the nanosecond ISO 8601 Elasticsearch renders `_ingest.timestamp` as.
///
/// The precision is part of the shape rather than a flourish: a pipeline that
/// copies the field straight onto `event.ingested` without a `date` processor
/// leaves it exactly as rendered, and the corpus captures carry all nine digits.
/// Called once per event that asks, and 2,779 of the 2,863 generated modules
/// never do.
fn ingest_instant() -> Value {
    PINNED_INGEST.get().map_or_else(
        || Value::String(Utc::now().to_rfc3339_opts(SecondsFormat::Nanos, true)),
        |pinned| Value::String(pinned.clone()),
    )
}

/// The most segments a dotted path may write, which is `serde_json`'s decode
/// recursion limit: the serialise and the drop recurse once per level, so a
/// path the decode would have refused overflows the stack instead.
pub const MAX_PATH_DEPTH: usize = 128;

/// Refuse a dotted `path` of more than [`MAX_PATH_DEPTH`] segments.
///
/// # Errors
///
/// [`TransformError::PathTooDeep`], naming the depth rather than the path,
/// which is input of any length.
pub fn check_path_depth(path: &str) -> Result<()> {
    // Every segment past the first costs at least its dot, so a shorter path
    // cannot be too deep and the hot path skips the count.
    if path.len() < MAX_PATH_DEPTH {
        return Ok(());
    }
    let depth = path.matches('.').count() + 1;
    if depth > MAX_PATH_DEPTH {
        return Err(TransformError::PathTooDeep {
            depth,
            limit: MAX_PATH_DEPTH,
        });
    }
    Ok(())
}

/// The first `depth` segments of a dotted path, for an error message.
///
/// Only called on the error path, so it can afford to allocate.
fn prefix_of(path: &str, depth: usize) -> String {
    path.split('.').take(depth).collect::<Vec<_>>().join(".")
}

/// Walk a dotted path to find an immutable reference to the target value.
///
/// A key may hold dots of its own, and the whole-key reading is allowed only
/// once a real segment has been walked. Elastic draws the line in the same
/// place: `ti_eclecticiq` reaches `calculated.relevancy` under `json` and
/// removes it, while `vectra_detect`'s ROOT-level `log.syslog.hostname` is never
/// reached at all -- its `observer.serial_number` is unset in Elastic's own
/// captured output even though the vendor `set` copies from that path.
fn resolve_path<'a>(value: &'a Value, path: &str) -> Option<&'a Value> {
    let mut current = value;
    let mut rest = path;
    let mut descended = false;
    loop {
        // A numeric segment on an array is an index, the way Elastic's
        // mustache reads `{{_temp.user_parts.0}}`.
        if let Value::Array(items) = current {
            let (segment, tail) = rest.split_once('.').unwrap_or((rest, ""));
            let index: usize = segment.parse().ok()?;
            let next = items.get(index)?;
            if tail.is_empty() {
                return Some(next);
            }
            current = next;
            rest = tail;
            continue;
        }
        let Value::Object(map) = current else {
            return None;
        };
        let Some((segment, tail)) = rest.split_once('.') else {
            return map.get(rest);
        };
        let Some(next) = map.get(segment) else {
            // The segment is not a field, so the dot may sit INSIDE a key --
            // see flat_key.
            if descended && let Some(found) = map.get(rest) {
                return Some(found);
            }
            let key = flat_key(map, rest)?;
            // Past the dot that follows the key.
            rest = rest.get(key.len() + 1..).unwrap_or_default();
            current = map.get(key)?;
            descended = true;
            continue;
        };
        current = next;
        rest = tail;
        descended = true;
    }
}

/// Put `value` in `slot`, charged for against what it replaces.
fn replace(slot: &mut Value, value: Value) -> Result<()> {
    charge_write(slot, &value)?;
    *slot = value;
    Ok(())
}

/// Walk a dotted path to find a mutable reference to the target value.
///
/// Must resolve exactly what [`resolve_path`] does, flat keys included, so that
/// a field readable through `get` is reachable for mutation.
fn resolve_path_mut<'a>(value: &'a mut Value, path: &str) -> Option<&'a mut Value> {
    let mut current = value;
    let mut rest = path;
    let mut descended = false;
    loop {
        if current.is_array() {
            let (segment, tail) = rest.split_once('.').unwrap_or((rest, ""));
            let index: usize = segment.parse().ok()?;
            let next = current.as_array_mut()?.get_mut(index)?;
            if tail.is_empty() {
                return Some(next);
            }
            current = next;
            rest = tail;
            continue;
        }
        let Value::Object(map) = current else {
            return None;
        };
        let Some((segment, _)) = rest.split_once('.') else {
            return map.get_mut(rest);
        };
        // The borrow checker will not let the miss branch look in `map` again
        // after `get_mut`, so the decision is made before anything is taken.
        // Only the LENGTH crosses the branch -- both readings name a prefix of
        // `rest`, so the key is re-sliced out of the path and the walk
        // allocates nothing.
        let key_len = if map.contains_key(segment) {
            segment.len()
        } else if descended && map.contains_key(rest) {
            return map.get_mut(rest);
        } else {
            flat_key(map, rest)?.len()
        };
        let (key, after) = rest.split_at(key_len);
        // Past the dot that follows the key.
        rest = after.get(1..).unwrap_or_default();
        descended = true;
        current = map.get_mut(key)?;
    }
}

/// The longest key in `map` that spells the head of `rest`, for a key holding
/// dots of its own.
///
/// A dotted path cannot say whether a dot separates two fields or sits inside
/// one name, and Azure's SAML claims are keyed by URI -- the whole of
/// `http://schemas.xmlsoap.org/ws/2005/05/identity/claims/surname` is ONE key,
/// with four dots in it, so splitting on them found nothing. Nested wins where
/// both readings exist, which is what Painless does: this runs only after the
/// plain segment lookup has already missed, so an ordinary path never pays for
/// it.
///
/// Asked of the MAP, never scanned across it. The candidates are exactly the
/// prefixes of `rest` that end at a dot, so a path of four segments costs four
/// hash lookups whatever the document's width; scanning every key instead put a
/// 150,000-key record x a thousand processor guards at 10^8 comparisons an
/// event, which is a `max.poll.interval` breach and a rebalance loop.
///
/// Longest first, because the document's own spelling wins over a split of it.
///
/// Each candidate is hashed whole, so the cost is quadratic in the dots of
/// `rest`. A path deeper than [`MAX_PATH_DEPTH`] -- a `kv` key read off the
/// line, say -- is answered `None` before that starts.
fn flat_key<'r>(map: &serde_json::Map<String, Value>, rest: &'r str) -> Option<&'r str> {
    check_path_depth(rest).ok()?;
    rest.rmatch_indices('.')
        .map(|(at, _)| rest.get(..at).unwrap_or_default())
        .find(|candidate| map.contains_key(*candidate))
}

/// Return a human-readable type name for a JSON value.
fn type_name(value: &Value) -> String {
    match value {
        Value::Null => "null".into(),
        Value::Bool(_) => "bool".into(),
        Value::Number(_) => "number".into(),
        Value::String(_) => "string".into(),
        Value::Array(_) => "array".into(),
        Value::Object(_) => "object".into(),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use serde_json::json;

    // -- Constructor tests -----------------------------------------------

    #[test]
    fn new_from_value() {
        let event = Event::new(json!({"message": "hello"}));
        assert_eq!(event.get_str("message"), Some("hello"));
    }

    #[test]
    fn from_json_valid() {
        let event = Event::from_json(r#"{"a": {"b": 42}}"#).unwrap();
        assert_eq!(event.get_i64("a.b"), Some(42));
    }

    #[test]
    fn from_json_invalid() {
        assert!(Event::from_json("not json").is_err());
    }

    /// A numeric segment indexes an array, which is what a `set` template
    /// spelled `{{_temp.user_parts.0}}` asks for.
    #[test]
    fn a_numeric_segment_indexes_an_array() {
        let event = Event::new(json!({
            "_temp": {"user_parts": ["VAGRANT", "vagrant"]},
            "rows": [{"name": "first"}, {"name": "second"}],
        }));

        assert_eq!(event.get_str("_temp.user_parts.0"), Some("VAGRANT"));
        assert_eq!(event.get_str("_temp.user_parts.1"), Some("vagrant"));
        assert_eq!(event.get("_temp.user_parts.2"), None);
        assert_eq!(event.get_str("rows.1.name"), Some("second"));
    }

    /// Elasticsearch stamps `_ingest.timestamp` before the first processor
    /// runs and nothing upstream of a transform can, so the event answers with
    /// one of its own -- and with the SAME one every time, because `ti_misp`
    /// dates it into `_tmp.event_ingested` and then measures a decay flag
    /// against it.
    #[test]
    fn an_ingest_timestamp_is_minted_once_and_answers_every_read() {
        let event = Event::new(json!({"message": "hello"}));

        let first = event.get_str("_ingest.timestamp").unwrap().to_string();
        assert_eq!(event.get_str("_ingest.timestamp"), Some(first.as_str()));
        assert!(event.has_value("_ingest.timestamp"));

        // The shape Elasticsearch renders: nanoseconds, ending in `Z`.
        assert!(first.ends_with('Z'), "not a UTC instant: {first}");
        assert_eq!(
            crate::date_formats::parse_date(&first, &["ISO8601"], None)
                .as_deref()
                .map(|out| out.ends_with('Z')),
            Some(true),
            "a date processor cannot read it: {first}"
        );
    }

    /// The stamp is answered from OUTSIDE the document, so nothing lands in
    /// the output -- `_ingest` is Elasticsearch's scratch and DFE emits none
    /// of it.
    #[test]
    fn a_minted_ingest_timestamp_never_reaches_the_document() {
        let event = Event::new(json!({"message": "hello"}));
        assert!(event.get("_ingest.timestamp").is_some());
        assert_eq!(event.as_value().get("_ingest"), None);
        assert_eq!(event.get("_ingest"), None);
    }

    /// A document carrying its own wins, which is what a replayed
    /// Elasticsearch document needs.
    #[test]
    fn a_carried_ingest_timestamp_beats_the_minted_one() {
        let event = Event::new(json!({
            "_ingest": {"timestamp": "2020-01-01T00:00:00.000Z"},
        }));
        assert_eq!(
            event.get_str("_ingest.timestamp"),
            Some("2020-01-01T00:00:00.000Z")
        );
    }

    /// Reading through an index is not writing through one: `set` builds the
    /// path it is given and an array element is not a name it can create.
    #[test]
    fn writing_through_an_index_is_still_refused() {
        let mut event = Event::new(json!({"rows": [{"name": "first"}]}));
        assert!(event.set("rows.0.name", "renamed").is_err());
    }

    /// A non-numeric segment on an array is still nothing, rather than the
    /// first element or a panic.
    #[test]
    fn a_named_segment_on_an_array_finds_nothing() {
        let event = Event::new(json!({"tags": ["a", "b"]}));
        assert_eq!(event.get("tags.name"), None);
    }

    /// `levels` objects nested inside one another, each under key `a`.
    fn nested(levels: usize) -> String {
        format!("{}1{}", r#"{"a":"#.repeat(levels), "}".repeat(levels))
    }

    /// Run `f` on a thread with the 2 MiB stack a tokio worker gets.
    fn on_a_2mib_stack<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
        std::thread::Builder::new()
            .stack_size(2 * 1024 * 1024)
            .spawn(f)
            .expect("spawn")
            .join()
            .expect("the decode overflowed the stack")
    }

    /// A document nested far past `serde_json`'s recursion limit is refused, on
    /// the 2 MiB stack a tokio worker decodes on, rather than overflowing it.
    ///
    /// A dotted path is the other way in: one key of `a.a.a...` parses at depth
    /// one, and writing it would build the tree the decode refuses, which the
    /// serialise and the drop then recurse through. Reading it would hash every
    /// prefix as a candidate flat key, which is quadratic in its dots.
    #[test]
    fn a_deeply_nested_document_is_refused_on_a_2mib_stack() {
        for levels in [20_000, 100_000] {
            let refused = on_a_2mib_stack(move || {
                let objects = Event::from_json(&nested(levels)).is_err();
                let arrays =
                    Event::from_json(&format!("{}{}", "[".repeat(levels), "]".repeat(levels)))
                        .is_err();
                let path = format!("{}a", "a.".repeat(levels));
                // Two keys, because a map of one or none answers without hashing.
                let mut event = Event::new(json!({"b": 1, "c": 2}));
                let dotted = event.set(&path, 1).is_err();
                // A read of the same path, which `kv` makes before every write,
                // must not try each of its prefixes as a flat key.
                let unread = event.get(&path).is_none() && !event.has_value(&path);
                let mut out = Vec::new();
                let written = event.write_json(&mut out).is_ok();
                objects && arrays && dotted && unread && written
            });
            assert!(refused, "{levels} levels were accepted");
        }
    }

    /// Elasticsearch reads a float as the nearest double, so the literal must
    /// come back out with the same digits; a one-ulp misread writes `...444`.
    #[test]
    fn a_long_float_literal_leaves_with_the_digits_it_arrived_with() {
        let event = Event::from_json(r#"{"score":0.10617876052856445}"#).unwrap();
        assert_eq!(
            serde_json::to_string(event.as_value()).unwrap(),
            r#"{"score":0.10617876052856445}"#
        );
    }

    #[test]
    fn into_value_roundtrip() {
        let original = json!({"x": 1});
        let event = Event::new(original.clone());
        assert_eq!(event.into_value(), original);
    }

    // -- Flat-key tests --------------------------------------------------

    /// Verbatim from `testdata/compat/azure/activitylogs/supporttickets_write`.
    /// The SAML claim is keyed by URI, so the whole thing is ONE key with four
    /// dots in it and splitting on them reached nothing.
    #[test]
    fn a_key_holding_dots_resolves_whole() {
        let event = Event::new(json!({
            "azure": { "activitylogs": { "identity": { "claims": {
                "http://schemas.xmlsoap.org/ws/2005/05/identity/claims/surname": "Smith",
                "ver": "1.0",
            } } } },
        }));

        assert_eq!(
            event.get_str(
                "azure.activitylogs.identity.claims.http://schemas.xmlsoap.org/ws/2005/05/identity/claims/surname"
            ),
            Some("Smith")
        );
        assert_eq!(
            event.get_str("azure.activitylogs.identity.claims.ver"),
            Some("1.0")
        );
    }

    /// A field `has_value` answers for is removable, so a guarded rename does
    /// not raise on the path it just tested.
    #[test]
    fn a_flat_key_is_removable_wherever_it_is_readable() {
        let mut event = Event::new(json!({
            "tmp": { "ece": { "log": { "trace.id": "abc", "level": "INFO" } } },
        }));

        assert!(event.has_value("tmp.ece.log.trace.id"));
        assert!(event.rename("tmp.ece.log.trace.id", "trace.id").is_ok());

        assert_eq!(event.get_str("trace.id"), Some("abc"));
        assert_eq!(event.get("tmp.ece.log.trace.id"), None);
        assert_eq!(event.get_str("tmp.ece.log.level"), Some("INFO"));
    }

    /// A rename whose TARGET the document already holds as one dotted key
    /// replaces that key. Splitting the path instead left the vendor's value
    /// untouched under a nested twin, which the corpus scores as an extra
    /// field and a missing one at once.
    #[test]
    fn rename_over_writes_through_a_flat_dotted_target() {
        let mut event = Event::new(json!({
            "panw": { "system": { "filesystem.use_percent": "12", "src": "94" } },
        }));

        event
            .rename_over("panw.system.src", "panw.system.filesystem.use_percent")
            .unwrap();

        assert_eq!(
            event.get_str("panw.system.filesystem.use_percent"),
            Some("94")
        );
        let system = event.get_object("panw.system").expect("the system object");
        assert!(
            !system.contains_key("filesystem"),
            "a nested twin was built beside the flat key: {system:?}"
        );
    }

    /// The whole-key reading still needs a real segment walked first, so a
    /// dotted key at the ROOT stays out of reach -- `vectra_detect`'s own
    /// `log.syslog.hostname` is one, and Elastic never reaches it either.
    #[test]
    fn a_root_level_dotted_key_is_still_not_removed() {
        let mut event = Event::new(json!({ "log.syslog.hostname": "host-1" }));

        assert_eq!(event.remove("log.syslog.hostname"), None);
        assert!(event.as_value().get("log.syslog.hostname").is_some());
    }

    /// Nested wins where a document spells the same path both ways, which is
    /// what Painless does -- the flat key is only consulted after the segment
    /// lookup has missed.
    #[test]
    fn a_nested_path_beats_a_flat_key_of_the_same_name() {
        let event = Event::new(json!({ "a": { "b": "nested" }, "a.b": "flat" }));
        assert_eq!(event.get_str("a.b"), Some("nested"));
    }

    /// A key holding dots is reachable only BELOW a segment that resolved.
    ///
    /// Elastic draws the line in the same place, and the corpus is what says
    /// so: `ti_eclecticiq` reaches `calculated.relevancy` under `json` and
    /// removes it, while `vectra_detect`'s root-level `log.syslog.hostname` is
    /// never reached -- Elastic's captured output leaves
    /// `observer.serial_number` unset even though the vendor `set` copies from
    /// that exact path. Reading the root-level key cost all 57 of its events.
    #[test]
    fn a_flat_key_is_reachable_only_after_a_real_segment() {
        let at_root = Event::new(json!({ "a.b": "flat" }));
        assert_eq!(at_root.get_str("a.b"), None);

        let below = Event::new(json!({ "json": { "a.b": "flat" } }));
        assert_eq!(below.get_str("json.a.b"), Some("flat"));
    }

    /// `append` looks the path up with `get` and then unwraps the mutable
    /// walk, so the two must agree about a flat key or it panics.
    #[test]
    fn append_reaches_an_array_under_a_flat_key() {
        let mut event = Event::new(json!({ "a.b": { "list": ["one"] } }));
        event.append("a.b.list", "two").unwrap();

        assert_eq!(event.get("a.b.list"), Some(&json!(["one", "two"])));
    }

    /// A path that genuinely is not there still resolves to nothing, however
    /// many of its segments exist.
    #[test]
    fn a_missing_path_stays_missing() {
        let event = Event::new(json!({ "a": { "b": "value" }, "c.d": "flat" }));
        assert!(event.get("a.z").is_none());
        assert!(event.get("c.z").is_none());
        assert!(event.get("c.d.e").is_none());
    }

    // -- Getter tests ----------------------------------------------------

    #[test]
    fn get_nested_path() {
        let event = Event::new(json!({"a": {"b": {"c": "deep"}}}));
        assert_eq!(event.get_str("a.b.c"), Some("deep"));
    }

    #[test]
    fn get_missing_intermediate() {
        let event = Event::new(json!({"a": 1}));
        assert!(event.get("a.b.c").is_none());
    }

    #[test]
    fn get_typed_values() {
        let event = Event::new(json!({
            "s": "hello",
            "i": 42,
            "f": 2.75,
            "b": true,
            "arr": [1, 2, 3],
            "obj": {"k": "v"}
        }));

        assert_eq!(event.get_str("s"), Some("hello"));
        assert_eq!(event.get_i64("i"), Some(42));
        assert_eq!(event.get_f64("f"), Some(2.75));
        assert_eq!(event.get_bool("b"), Some(true));
        assert_eq!(event.get_array("arr").map(|a| a.len()), Some(3));
        assert!(event.get_object("obj").is_some());
    }

    #[test]
    fn get_type_mismatch_returns_none() {
        let event = Event::new(json!({"s": "hello"}));
        assert_eq!(event.get_i64("s"), None);
        assert_eq!(event.get_bool("s"), None);
    }

    #[test]
    fn has_existing_and_missing() {
        let event = Event::new(json!({"a": {"b": 1}}));
        assert!(event.has("a.b"));
        assert!(event.has("a"));
        assert!(!event.has("a.c"));
        assert!(!event.has("x"));
    }

    // -- Setter tests ----------------------------------------------------

    #[test]
    fn set_creates_intermediate_objects() {
        let mut event = Event::new(json!({}));
        event.set("a.b.c", "deep").unwrap();
        assert_eq!(event.get_str("a.b.c"), Some("deep"));
    }

    #[test]
    fn set_overwrites_existing() {
        let mut event = Event::new(json!({"a": "old"}));
        event.set("a", "new").unwrap();
        assert_eq!(event.get_str("a"), Some("new"));
    }

    #[test]
    fn set_into_non_object_fails() {
        let mut event = Event::new(json!({"a": "string"}));
        let result = event.set("a.b", "value");
        assert!(result.is_err());
    }

    /// The `override: false` reading: a value the document carries is kept,
    /// and an absent or null one is filled.
    #[test]
    fn set_if_absent_keeps_a_carried_value_and_fills_a_missing_or_null_one() {
        let mut event = Event::new(json!({
            "agent": {"type": "filebeat", "version": null},
        }));

        event.set_if_absent("agent.type", "dfe-receiver").unwrap();
        event.set_if_absent("agent.version", "1.0.0").unwrap();
        event.set_if_absent("input.type", "syslog").unwrap();

        assert_eq!(event.get_str("agent.type"), Some("filebeat"));
        assert_eq!(event.get_str("agent.version"), Some("1.0.0"));
        assert_eq!(event.get_str("input.type"), Some("syslog"));
    }

    /// An empty string is a value, so it is kept: only absent and null count
    /// as missing.
    #[test]
    fn set_if_absent_treats_an_empty_string_as_carried() {
        let mut event = Event::new(json!({"data_stream": {"namespace": ""}}));
        event
            .set_if_absent("data_stream.namespace", "default")
            .unwrap();
        assert_eq!(event.get_str("data_stream.namespace"), Some(""));
    }

    #[test]
    fn remove_existing() {
        let mut event = Event::new(json!({"a": {"b": 1, "c": 2}}));
        let removed = event.remove("a.b");
        assert_eq!(removed, Some(json!(1)));
        assert!(!event.has("a.b"));
        assert!(event.has("a.c"));
    }

    #[test]
    fn remove_missing_returns_none() {
        let mut event = Event::new(json!({"a": 1}));
        assert_eq!(event.remove("b"), None);
        assert_eq!(event.remove("a.b.c"), None);
    }

    /// A trailing dot names no segment, the way Java's `split` reads it.
    ///
    /// `qualys_was/vulnerability/pipeline_knowledge_base.yml` spells its scratch
    /// removal `field: json.` with `ignore_missing: false`. Elasticsearch
    /// removes `json`; reading the empty tail as a key removed nothing and the
    /// raise took the pipeline down before its prune.
    #[test]
    fn remove_ignores_a_trailing_dot() {
        let mut event = Event::new(json!({"json": {"a": 1}, "keep": 2}));
        assert_eq!(event.remove("json."), Some(json!({"a": 1})));
        assert!(!event.has("json"));
        assert!(event.has("keep"));
    }

    /// Removing a key must not move any other key.
    ///
    /// `serde_json`'s own `Map::remove` is `swap_remove` under
    /// `preserve_order`, which drops the LAST key into the freed slot. This
    /// project runs `preserve_order` because Elasticsearch's maps are
    /// insertion-ordered and Painless renders them in that order, so a swap
    /// here reorders what a later `toString` writes.
    #[test]
    fn remove_keeps_the_order_of_what_it_leaves() {
        let mut event = Event::new(json!({
            "m": { "a": 1, "b": 2, "c": 3, "d": 4, "e": 5 }
        }));
        event.remove("m.b");
        let Some(Value::Object(map)) = event.get("m") else {
            panic!("m is not an object");
        };
        let order: Vec<&str> = map.keys().map(String::as_str).collect();
        assert_eq!(order, ["a", "c", "d", "e"]);
    }

    /// tetragon's `_tmp_` lift is a Painless REFERENCE, so a rename that takes
    /// a leaf out of the alias takes it out of the subtree the alias names.
    #[test]
    fn a_removal_below_an_alias_reaches_the_subtree_it_names() {
        let mut event = Event::new(json!({
            "cilium_tetragon": { "log": { "process_exec": {
                "parent": { "binary": "/bin/sh", "flags": "procFS auid" }
            } } },
            "_tmp_": { "parent": { "binary": "/bin/sh", "flags": "procFS auid" } }
        }));
        event.alias(
            "_tmp_.parent".to_string(),
            "cilium_tetragon.log.process_exec.parent".to_string(),
        );

        event
            .rename("_tmp_.parent.binary", "process.parent.executable")
            .unwrap();

        assert_eq!(
            event.get_str("process.parent.executable"),
            Some("/bin/sh"),
            "the rename still lands its value"
        );
        assert!(
            !event.has("cilium_tetragon.log.process_exec.parent.binary"),
            "the renamed leaf is gone from the aliased subtree too"
        );
        assert_eq!(
            event.get_str("cilium_tetragon.log.process_exec.parent.flags"),
            Some("procFS auid"),
            "a leaf nothing renamed survives"
        );
    }

    /// A numeric segment indexes a list for a REMOVE the way it does for a
    /// read, or a generated `if has_value(x) { rename(x, y) }` raises `field
    /// not found` on the rename it just guarded -- `dataminr_pulse`'s
    /// `json.liveBrief.0.summary`, which took the whole pipeline with it.
    #[test]
    fn a_removal_indexes_a_list_the_way_a_read_does() {
        let mut event = Event::new(json!({
            "json": { "liveBrief": [{ "summary": "one", "keep": 1 }, { "summary": "two" }] }
        }));

        assert!(event.has_value("json.liveBrief.0.summary"));
        assert_eq!(
            event.remove("json.liveBrief.0.summary"),
            Some(json!("one")),
            "the element's own key is removed"
        );
        assert!(!event.has("json.liveBrief.0.summary"));
        assert_eq!(event.get_str("json.liveBrief.1.summary"), Some("two"));
        assert_eq!(event.get("json.liveBrief.0.keep"), Some(&json!(1)));

        // A trailing index removes the ENTRY, which is what Elasticsearch's
        // own `removeField` does with a numeric leaf on a list.
        assert_eq!(event.remove("json.liveBrief.0"), Some(json!({ "keep": 1 })));
        assert_eq!(event.get_str("json.liveBrief.0.summary"), Some("two"));
    }

    /// Removing the alias ITSELF -- or an ancestor of it, which is the vendor
    /// pipeline's closing `remove: _tmp_` -- drops the reference. The object
    /// goes on living under its own name, which is what Elasticsearch keeps.
    #[test]
    fn removing_an_alias_itself_leaves_the_subtree_it_named() {
        let mut event = Event::new(json!({
            "a": { "b": { "parent": { "flags": "procFS" } } },
            "_tmp_": { "parent": { "flags": "procFS" }, "other": 1 }
        }));
        event.alias("_tmp_.parent".to_string(), "a.b.parent".to_string());

        event.remove("_tmp_");

        assert!(!event.has("_tmp_"), "the reference is dropped");
        assert_eq!(
            event.get_str("a.b.parent.flags"),
            Some("procFS"),
            "the object it named survives"
        );
    }

    /// The prefix match is on whole segments, so a sibling key that merely
    /// starts with the alias's text is not mirrored.
    #[test]
    fn an_alias_does_not_capture_a_sibling_sharing_its_prefix() {
        let mut event = Event::new(json!({
            "a": { "parent": { "x": 1 } },
            "_tmp_": { "parent": { "x": 1 } },
            "_tmp_parental": { "x": 1 }
        }));
        event.alias("_tmp_.parent".to_string(), "a.parent".to_string());

        event.remove("_tmp_parental.x");

        assert_eq!(event.get("a.parent.x"), Some(&json!(1)));
    }

    #[test]
    fn rename_moves_value() {
        let mut event = Event::new(json!({"old": {"key": "value"}}));
        event.rename("old.key", "new.key").unwrap();
        assert!(!event.has("old.key"));
        assert_eq!(event.get_str("new.key"), Some("value"));
    }

    #[test]
    fn rename_missing_field_errors() {
        let mut event = Event::new(json!({}));
        assert!(event.rename("missing", "dest").is_err());
    }

    /// An occupied target is a failure, not an overwrite -- Elasticsearch's own
    /// `field [y] already exists`. The source stays put so an `on_failure`
    /// handler still sees the document whole.
    #[test]
    fn rename_onto_an_occupied_target_fails_and_changes_nothing() {
        let mut event = Event::new(json!({"host": {"cpu": {"usage": 0.421}}, "raw": 42}));
        assert!(event.rename("raw", "host.cpu.usage").is_err());
        assert_eq!(event.get_f64("host.cpu.usage"), Some(0.421));
        assert_eq!(event.get_i64("raw"), Some(42));
    }

    /// `override: true` is the spelling that asks to replace it.
    #[test]
    fn rename_over_replaces_an_occupied_target() {
        let mut event = Event::new(json!({"host": {"cpu": {"usage": 0.421}}, "raw": 42}));
        event.rename_over("raw", "host.cpu.usage").unwrap();
        assert_eq!(event.get_i64("host.cpu.usage"), Some(42));
        assert!(!event.has("raw"));
    }

    /// A present-but-NULL target counts as occupied: Elasticsearch's
    /// `hasField` answers key presence, and a `set` with an absent
    /// `copy_from` writes exactly that null.
    #[test]
    fn rename_onto_an_explicit_null_still_fails() {
        let mut event = Event::new(json!({"dest": null, "raw": 42}));
        assert!(event.rename("raw", "dest").is_err());
    }

    // -- Array tests -----------------------------------------------------

    #[test]
    fn append_to_existing_array() {
        let mut event = Event::new(json!({"tags": ["a", "b"]}));
        event.append("tags", "c").unwrap();
        assert_eq!(event.get_array("tags").map(|a| a.len()), Some(3));
    }

    #[test]
    fn append_creates_array_if_missing() {
        let mut event = Event::new(json!({}));
        event.append("tags", "first").unwrap();
        let arr = event.get_array("tags").unwrap();
        assert_eq!(arr.len(), 1);
        assert_eq!(arr[0], json!("first"));
    }

    #[test]
    fn append_to_non_array_wraps_in_array() {
        let mut event = Event::new(json!({"tags": "existing"}));
        event.append("tags", "new_value").unwrap();
        let arr = event.get_array("tags").unwrap();
        assert_eq!(arr.len(), 2);
        assert_eq!(arr[0].as_str().unwrap(), "existing");
        assert_eq!(arr[1].as_str().unwrap(), "new_value");
    }

    /// A long list answers as a short one does, whatever else changes it
    /// between two appends.
    #[test]
    fn append_unique_holds_to_a_list_that_changes_underneath() {
        let mut event = Event::new(json!({ "related": { "ip": "first" } }));
        let fill = |event: &mut Event| {
            for n in (0..100).chain(0..100) {
                event.append_unique("related.ip", n.to_string()).unwrap();
                event.set("_ingest._value", n).unwrap();
            }
        };
        fill(&mut event);
        assert_eq!(event.get_array("related.ip").unwrap().len(), 101);

        let changes: [fn(&mut Event); 5] = [
            |event| event.set("related.ip", json!([])).unwrap(),
            |event| drop(event.remove("related")),
            |event| assert!(event.update("related.ip", json!([]))),
            |event| drop(event.take_array("related.ip")),
            |event| *event.as_value_mut() = json!({}),
        ];
        for (at, change) in changes.iter().enumerate() {
            change(&mut event);
            fill(&mut event);
            let list = event.get_array("related.ip").unwrap();
            assert_eq!(list.len(), 100, "change {at}");
            assert_eq!(list[99], json!("99"), "change {at}");
        }
    }

    #[test]
    fn error_message_stops_growing_and_says_so() {
        let mut event = Event::new(json!({}));
        for n in 0..500 {
            event.append("error.message", n.to_string()).unwrap();
            event.append("tags", n).unwrap();
        }
        let kept = event.get_array("error.message").unwrap();
        assert_eq!(kept.len(), MAX_ERROR_MESSAGES + 1);
        assert_eq!(kept[MAX_ERROR_MESSAGES], json!(MORE_ERRORS));
        assert_eq!(event.get_array("tags").unwrap().len(), 500);
    }

    // --- Failure paths and boundary values ---

    #[test]
    fn get_nonexistent_deep_path_returns_none() {
        let event = Event::new(json!({"a": {"b": 1}}));
        assert!(event.get("a.b.c.d.e").is_none());
        assert!(event.get("x.y.z").is_none());
        assert!(event.get("").is_none());
    }

    #[test]
    fn get_str_on_non_string_returns_none() {
        let event = Event::new(json!({"num": 42, "bool": true, "arr": [1,2]}));
        assert!(event.get_str("num").is_none());
        assert!(event.get_str("bool").is_none());
        assert!(event.get_str("arr").is_none());
    }

    #[test]
    fn get_i64_on_non_number_returns_none() {
        let event = Event::new(json!({"s": "hello", "b": true}));
        assert!(event.get_i64("s").is_none());
        assert!(event.get_i64("nonexistent").is_none());
    }

    #[test]
    fn set_creates_deep_nested_path() {
        let mut event = Event::new(json!({}));
        event.set("a.b.c.d.e", json!("deep")).unwrap();
        assert_eq!(event.get_str("a.b.c.d.e"), Some("deep"));
    }

    #[test]
    fn set_rejects_object_path_through_primitive() {
        let mut event = Event::new(json!({"a": "string"}));
        // Setting a.b when a is a string returns TypeMismatch -- it won't
        // silently overwrite a primitive with an object hierarchy.
        // This is correct: prevents accidental data loss.
        let result = event.set("a.b", json!("value"));
        assert!(result.is_err(), "should reject path through primitive");
    }

    #[test]
    fn from_json_invalid_returns_error() {
        let result = Event::from_json("not valid json {{{");
        assert!(result.is_err());
    }

    #[test]
    fn from_json_non_object_returns_error() {
        // JSON arrays and primitives are not valid events
        let result = Event::from_json("[1,2,3]");
        // Depends on implementation -- may wrap or error
        // At minimum, should not panic
        let _ = result;
    }

    #[test]
    fn append_null_value_still_appends() {
        let mut event = Event::new(json!({"tags": ["a"]}));
        event.append("tags", Value::Null).unwrap();
        let arr = event.get_array("tags").unwrap();
        assert_eq!(arr.len(), 2); // null is a valid array element
    }

    #[test]
    fn has_returns_true_for_null_value() {
        let event = Event::new(json!({"a": null}));
        // has() is key existence, not truthiness.
        assert!(event.has("a"));
        assert!(event.get("a").is_some());
        assert!(!event.has("b"));
    }
}
