// SPDX-License-Identifier: BUSL-1.1
// Copyright (c) 2026 HYPERI PTY LIMITED

//! Per-record counts that cost the counting thread no atomic.

use std::cell::Cell;
use std::sync::atomic::{AtomicU64, Ordering};

/// `N` counts held on one thread and added to process-wide totals when read.
///
/// Kept in a `thread_local!`, so [`bump`](Self::bump) is a plain add. A
/// thread's counts reach the totals when it next reads them, and at the latest
/// when it exits.
#[derive(Debug)]
pub struct Tally<const N: usize> {
    pending: [Cell<u64>; N],
    totals: &'static [AtomicU64; N],
}

impl<const N: usize> Tally<N> {
    /// A tally with nothing pending, publishing to `totals`.
    #[must_use]
    pub const fn new(totals: &'static [AtomicU64; N]) -> Self {
        Self {
            pending: [const { Cell::new(0) }; N],
            totals,
        }
    }

    /// Count one event in `slot`.
    #[inline]
    pub fn bump(&self, slot: usize) {
        let count = &self.pending[slot];
        count.set(count.get() + 1);
    }

    /// The process-wide totals, this thread's pending counts included.
    #[must_use]
    pub fn totals(&self) -> [u64; N] {
        self.publish();
        std::array::from_fn(|slot| self.totals[slot].load(Ordering::Relaxed))
    }

    /// Zero the totals and this thread's pending counts.
    pub fn reset(&self) {
        for (count, total) in self.pending.iter().zip(self.totals) {
            count.set(0);
            total.store(0, Ordering::Relaxed);
        }
    }

    fn publish(&self) {
        for (count, total) in self.pending.iter().zip(self.totals) {
            let pending = count.take();
            if pending > 0 {
                total.fetch_add(pending, Ordering::Relaxed);
            }
        }
    }
}

impl<const N: usize> Drop for Tally<N> {
    fn drop(&mut self) {
        self.publish();
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    /// A count is not in the shared total until something reads it, and none is
    /// lost when the counting thread ends without reading.
    #[test]
    fn counts_publish_on_a_read_and_when_the_thread_ends() {
        static TOTALS: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];
        thread_local! {
            static TALLY: Tally<2> = const { Tally::new(&TOTALS) };
        }

        TALLY.with(|tally| {
            tally.bump(0);
            tally.bump(0);
            tally.bump(1);
        });
        assert_eq!(TOTALS[0].load(Ordering::Relaxed), 0, "no atomic per count");
        assert_eq!(TALLY.with(Tally::totals), [2, 1]);
        assert_eq!(TALLY.with(Tally::totals), [2, 1], "a read counts nothing");

        std::thread::spawn(|| TALLY.with(|tally| tally.bump(1)))
            .join()
            .unwrap();
        assert_eq!(TALLY.with(Tally::totals), [2, 2]);

        TALLY.with(|tally| {
            tally.bump(0);
            tally.reset();
        });
        assert_eq!(TALLY.with(Tally::totals), [0, 0]);
    }
}
