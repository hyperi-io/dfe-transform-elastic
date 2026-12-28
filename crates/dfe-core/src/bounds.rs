// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! What one record may cost.
//!
//! A record is input of any length, so the memory its values take comes out of
//! one budget, each list built out of its text has a limit, and a test for a
//! repeat costs the same at the end of a list as at its start.

use std::cell::Cell;
use std::collections::HashMap;
use std::hash::{BuildHasher, Hash, RandomState};
use std::marker::PhantomData;

use serde_json::Value;

use crate::error::{Result, TransformError};

/// The most members one field's text may split into.
pub const MAX_LIST_ITEMS: usize = 16_384;

/// The bytes the values of one record may take.
pub const MAX_RECORD_BYTES: usize = 24 * 1024 * 1024;

/// A list's slot for one value.
pub(crate) const ITEM_BYTES: usize = size_of::<Value>();

/// An object's slot for one member: the hash, key and value, and the slot's
/// share of the index.
const MEMBER_BYTES: usize = size_of::<(usize, String, Value)>() + 16;

/// What the allocator takes for text of a few bytes.
pub(crate) const TEXT_BYTES: usize = 16;

/// What an object of one member takes, with its key.
pub const OBJECT_BYTES: usize = object_growth(0) + TEXT_BYTES;

/// What an object built for `members` takes, with its keys.
pub const fn object_bytes(members: usize) -> usize {
    members * (MEMBER_BYTES + TEXT_BYTES)
}

/// What an object's member takes beside its value.
pub(crate) const fn member_bytes(key: &str) -> usize {
    let text = key.len();
    MEMBER_BYTES + if text > TEXT_BYTES { text } else { TEXT_BYTES }
}

/// What the next push onto a list of `held` values allocates: a `Vec` starts
/// at 4 slots and doubles.
pub(crate) const fn list_growth(held: usize) -> usize {
    match held {
        0 => 4 * ITEM_BYTES,
        1..4 => 0,
        _ if held.is_power_of_two() => held * ITEM_BYTES,
        _ => 0,
    }
}

/// What the next member allocates in an object of `held`: its table takes 3,
/// 7, 14, 28 and so on.
pub(crate) const fn object_growth(held: usize) -> usize {
    match held {
        0 => 3 * MEMBER_BYTES,
        3 => 4 * MEMBER_BYTES,
        _ if held.is_multiple_of(7) && (held / 7).is_power_of_two() => held * MEMBER_BYTES,
        _ => 0,
    }
}

/// What `value` takes, its slot in what holds it not counted.
fn size_of_value(value: &Value) -> usize {
    match value {
        Value::String(text) => text.len().max(TEXT_BYTES),
        Value::Array(items) => {
            items.len() * ITEM_BYTES + items.iter().map(size_of_value).sum::<usize>()
        }
        Value::Object(members) => members
            .iter()
            .map(|(key, value)| member_bytes(key) + size_of_value(value))
            .sum(),
        Value::Null | Value::Bool(_) | Value::Number(_) => 0,
    }
}

/// How much of its budget a record takes before its writes are counted too,
/// which few records reach.
const COUNTED_FROM: usize = 512 * 1024;

thread_local! {
    /// What the record this thread is on may still take.
    static LEFT: Cell<Option<usize>> = const { Cell::new(None) };
    /// Whether that record has taken [`COUNTED_FROM`].
    static COUNTED: Cell<bool> = const { Cell::new(false) };
    /// Whether that record went over its budget.
    static OVER: Cell<bool> = const { Cell::new(false) };
}

/// One record's memory budget, in force on this thread until it is dropped.
///
/// The event and every value decoded out of it are charged to it before they
/// are built, and so is what the pipeline of a large record writes. A record
/// that goes over it is a dead letter, whatever its pipeline made of the
/// refusal. With none in force each JSON document has a budget of its own, and
/// nothing else is charged.
#[derive(Debug)]
#[must_use = "the budget ends when this is dropped"]
pub struct Budget(PhantomData<*const ()>);

impl Budget {
    /// Start a record's budget, at [`MAX_RECORD_BYTES`].
    pub fn start() -> Self {
        LEFT.set(Some(MAX_RECORD_BYTES));
        COUNTED.set(false);
        OVER.set(false);
        Self(PhantomData)
    }

    /// Whether the record in hand has taken enough that its writes are counted.
    #[must_use]
    pub fn is_large() -> bool {
        COUNTED.get()
    }

    /// Whether the record in hand has kept to its budget.
    ///
    /// # Errors
    ///
    /// [`TransformError::TooLarge`] where it went over.
    pub fn kept() -> Result<()> {
        if LEFT.get().is_some() && OVER.get() {
            return Err(OVER_BUDGET);
        }
        Ok(())
    }
}

impl Drop for Budget {
    fn drop(&mut self) {
        LEFT.set(None);
        COUNTED.set(false);
    }
}

const OVER_BUDGET: TransformError = TransformError::TooLarge {
    limit: MAX_RECORD_BYTES,
};

/// The error for a record that would go over its budget, which is noted.
pub(crate) fn over_budget() -> TransformError {
    OVER.set(true);
    OVER_BUDGET
}

/// What the record in hand may still take.
pub(crate) fn left() -> usize {
    LEFT.get().unwrap_or(MAX_RECORD_BYTES)
}

/// Settle the record's budget at `left`.
pub(crate) fn settle(left: usize) {
    if LEFT.get().is_some() {
        LEFT.set(Some(left));
        if left < MAX_RECORD_BYTES - COUNTED_FROM {
            COUNTED.set(true);
        }
    }
}

/// Take `bytes` off the record's budget, before they are allocated.
///
/// # Errors
///
/// [`TransformError::TooLarge`] where it holds less than that, which takes
/// nothing off it.
pub fn charge(bytes: usize) -> Result<()> {
    let Some(left) = LEFT.get() else {
        return Ok(());
    };
    settle(left.checked_sub(bytes).ok_or_else(over_budget)?);
    Ok(())
}

/// Charge a large record for `new` where it goes in over `old`.
///
/// # Errors
///
/// [`TransformError::TooLarge`] where the budget holds less than it needs.
pub(crate) fn charge_write(old: &Value, new: &Value) -> Result<()> {
    if COUNTED.get() {
        give_back(old);
        charge(size_of_value(new))?;
    }
    Ok(())
}

/// Charge a large record for `new` and the `slot` bytes that hold it.
///
/// # Errors
///
/// [`TransformError::TooLarge`] where the budget holds less than they need.
pub(crate) fn charge_new(new: &Value, slot: usize) -> Result<()> {
    if COUNTED.get() {
        charge(slot + size_of_value(new))?;
    }
    Ok(())
}

/// Give a large record back what it was charged for `old`, which is going.
pub(crate) fn give_back(old: &Value) {
    if COUNTED.get() {
        settle(MAX_RECORD_BYTES.min(left() + size_of_value(old)));
    }
}

/// [`give_back`], with the member of the object at `path` that held it.
pub(crate) fn give_back_member(path: &str, old: &Value) {
    if COUNTED.get() {
        let key = path.trim_end_matches('.').rsplit('.').next();
        give_back(old);
        settle(MAX_RECORD_BYTES.min(left() + member_bytes(key.unwrap_or(path))));
    }
}

/// The most members `error.message` keeps.
pub const MAX_ERROR_MESSAGES: usize = 100;

/// What `error.message` ends with once it holds [`MAX_ERROR_MESSAGES`].
pub const MORE_ERRORS: &str = "further errors are not kept";

/// A longer list than this is searched through an index.
pub(crate) const SCAN_MAX: usize = 32;

/// Collect the parts a field's text split into.
///
/// # Errors
///
/// [`TransformError::TooManyItems`] past [`MAX_LIST_ITEMS`] and
/// [`TransformError::TooLarge`] past the record's budget, so the field keeps
/// its text.
pub fn bounded_list<T>(parts: impl IntoIterator<Item = T>) -> Result<Vec<T>> {
    let list: Vec<T> = parts.into_iter().take(MAX_LIST_ITEMS + 1).collect();
    if list.len() > MAX_LIST_ITEMS {
        return Err(TransformError::TooManyItems {
            limit: MAX_LIST_ITEMS,
        });
    }
    // One list is small beside the budget, so it is built and then charged.
    charge(list.len() * (ITEM_BYTES + TEXT_BYTES))?;
    Ok(list)
}

/// Where each member of a list first sits, by its hash.
///
/// Equality is always tested on the member itself, so an index left behind by a
/// list that changed can miss a repeat and never invents one.
#[derive(Debug, Clone, Default)]
pub(crate) struct Index {
    places: HashMap<u64, usize>,
    hasher: RandomState,
    covered: usize,
}

impl Index {
    /// Whether `items` holds `value`.
    pub(crate) fn contains<T: Eq + Hash>(&mut self, items: &[T], value: &T) -> bool {
        if items.len() <= SCAN_MAX {
            return items.contains(value);
        }
        if self.covered > items.len() {
            self.places.clear();
            self.covered = 0;
        }
        for (at, item) in items.iter().enumerate().skip(self.covered) {
            self.places.entry(self.hasher.hash_one(item)).or_insert(at);
        }
        self.covered = items.len();
        self.places
            .get(&self.hasher.hash_one(value))
            .is_some_and(|&at| items[at] == *value || items.contains(value))
    }
}

/// A list that takes each value once, in the order they came.
#[derive(Debug, Clone)]
pub struct Unique<T> {
    items: Vec<T>,
    index: Index,
}

impl<T> Default for Unique<T> {
    fn default() -> Self {
        Self::from(Vec::new())
    }
}

/// Starts from a list as it is, repeats included.
impl<T> From<Vec<T>> for Unique<T> {
    fn from(items: Vec<T>) -> Self {
        Self {
            items,
            index: Index::default(),
        }
    }
}

impl<T: Eq + Hash> Unique<T> {
    /// Add `value` unless the list holds it, and say whether it was added.
    pub fn push(&mut self, value: T) -> bool {
        if self.index.contains(&self.items, &value) {
            return false;
        }
        self.items.push(value);
        true
    }
}

impl<T: Eq + Hash> Extend<T> for Unique<T> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, values: I) {
        for value in values {
            self.push(value);
        }
    }
}

impl<T: Eq + Hash> FromIterator<T> for Unique<T> {
    fn from_iter<I: IntoIterator<Item = T>>(values: I) -> Self {
        let mut unique = Self::default();
        unique.extend(values);
        unique
    }
}

impl<T> std::ops::Deref for Unique<T> {
    type Target = [T];

    fn deref(&self) -> &[T] {
        &self.items
    }
}

impl<T: Into<Value>> From<Unique<T>> for Value {
    fn from(unique: Unique<T>) -> Self {
        unique.items.into()
    }
}

impl<T> Unique<T> {
    /// The list itself.
    #[must_use]
    pub fn into_vec(self) -> Vec<T> {
        self.items
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use indexmap::IndexMap;
    use serde_json::json;

    use super::{
        Budget, ITEM_BYTES, Index, MAX_LIST_ITEMS, MAX_RECORD_BYTES, MEMBER_BYTES, SCAN_MAX,
        Unique, bounded_list, charge, list_growth, object_growth,
    };
    use crate::error::TransformError;
    use crate::event::Event;

    /// The charge is every slot a list and an object hold, filled or not, over
    /// the same map `serde_json` builds an object on.
    #[test]
    fn a_container_is_charged_for_the_slots_it_holds() {
        let (mut list, mut object) = (Vec::new(), IndexMap::new());
        let (mut listed, mut keyed) = (0, 0);
        for n in 0..5_000 {
            listed += list_growth(n);
            keyed += object_growth(n);
            list.push(json!(n));
            object.insert(n.to_string(), json!(n));
            assert_eq!(listed, list.capacity() * ITEM_BYTES, "{n}");
            assert_eq!(keyed, object.capacity() * MEMBER_BYTES, "{n}");
        }
    }

    /// Every charge comes off the one budget until it is dropped, and a record
    /// that goes over it once stays over.
    #[test]
    fn a_record_has_one_budget() {
        let refused = |result| matches!(result, Err(TransformError::TooLarge { .. }));
        let budget = Budget::start();
        assert!(charge(MAX_RECORD_BYTES - 10).is_ok());
        assert!(charge(10).is_ok());
        assert!(Budget::kept().is_ok());
        assert!(refused(bounded_list(["a"]).map(drop)));
        assert!(refused(Budget::kept()));
        drop(budget);
        assert!(charge(usize::MAX).is_ok());
        let _budget = Budget::start();
        assert!(Budget::kept().is_ok());
    }

    /// What a large record's pipeline writes is charged and what it takes out
    /// is given back, by every way in and out of the event.
    #[test]
    fn a_large_record_is_charged_for_what_its_event_holds() {
        let long = || json!("x".repeat(MAX_RECORD_BYTES / 4));
        let _budget = Budget::start();
        charge(MAX_RECORD_BYTES / 8).unwrap();
        let mut event = Event::new(json!({ "list": [], "small": "x" }));
        for _ in 0..20 {
            event.set("a", long()).unwrap();
            event.set("a", long()).unwrap();
            event.append("list", long()).unwrap();
            event.rename("a", "b.c").unwrap();
            assert!(event.update("small", long()));
            assert!(event.update("small", "x"));
            let list = event.take_array("list").unwrap();
            event.set("list", list).unwrap();
            event.set("list", json!([])).unwrap();
            assert!(event.remove("b.c").is_some());
        }
        event.set("list", json!([long(), long(), long()])).unwrap();
        assert!(event.set("a", long()).is_err());
        assert!(Budget::kept().is_err());
    }

    /// The same answer as a scan on either side of [`SCAN_MAX`], over every
    /// type of value a list holds.
    #[test]
    fn a_unique_list_holds_each_value_once_in_order() {
        for count in [1, SCAN_MAX, SCAN_MAX + 1, 500] {
            let one = |n: usize| match n % 4 {
                0 => json!(n),
                1 => json!(n.to_string()),
                2 => json!({ "a": n, "b": [null, n] }),
                _ => json!([n, true]),
            };
            let twice = (0..count).chain(0..count).map(one);
            let unique: Unique<_> = twice.collect();
            assert_eq!(
                unique.into_vec(),
                (0..count).map(one).collect::<Vec<_>>(),
                "{count} values"
            );
        }
    }

    /// An index built over a list that has since been replaced still answers
    /// for the list it is given.
    #[test]
    fn an_index_never_invents_a_repeat() {
        let mut index = Index::default();
        let first: Vec<usize> = (0..100).collect();
        assert!(index.contains(&first, &99));
        let second: Vec<usize> = (1000..1100).collect();
        assert!(!index.contains(&second, &99));
        let shorter: Vec<usize> = (0..50).collect();
        assert!(index.contains(&shorter, &49));
        assert!(!index.contains(&shorter, &99));
    }

    #[test]
    fn a_list_past_the_limit_is_refused() {
        let parts = |count| std::iter::repeat_n(json!(""), count);
        assert_eq!(
            bounded_list(parts(MAX_LIST_ITEMS)).unwrap().len(),
            MAX_LIST_ITEMS
        );
        assert!(matches!(
            bounded_list(parts(usize::MAX)),
            Err(TransformError::TooManyItems { .. })
        ));
    }
}
