//! Maintain a duplicate-preserving equijoin count over a fixed dense key space.

use std::collections::BTreeMap;

/// One weighted change. The two sides can change in the same batch.
#[derive(Clone, Copy, Debug)]
pub struct Update {
    /// Dense index into both input bags.
    pub key: usize,
    /// Signed change to the left count.
    pub left: i64,
    /// Signed change to the right count.
    pub right: i64,
}

/// Ways to maintain the same count after each complete batch.
#[derive(Clone, Copy, Debug)]
pub enum Method {
    /// Apply records and scan every input key to compute a fresh total.
    Rebuild,
    /// Maintain a running total from each record and the current key counts.
    Raw,
    /// Combine records by key and maintain the total once per changed key.
    Consolidated,
}

/// Current input counts, query answer, and reusable consolidation storage.
///
/// This lab accepts trusted inputs with valid key indexes and nonnegative
/// completed counts. Every intermediate count, product, and sum must fit i64.
/// Signed intermediate weights within a batch are allowed. Callers choose one
/// complete logical batch per call and handle delivery identity.
pub struct JoinCount {
    counts: Vec<[i64; 2]>,
    total: i64,
    scratch: Vec<Update>,
}

impl JoinCount {
    /// Build current state and reserve up to one batch of scratch for consolidation.
    #[must_use]
    pub fn new(counts: Vec<[i64; 2]>, scratch_capacity: usize) -> Self {
        let total = counts.iter().map(|[left, right]| left * right).sum();
        Self {
            counts,
            total,
            scratch: Vec::with_capacity(scratch_capacity),
        }
    }

    /// Return the current answer.
    #[must_use]
    pub fn total(&self) -> i64 {
        self.total
    }

    /// Apply a complete batch and return its completed join count.
    pub fn apply(&mut self, method: Method, batch: &[Update]) -> i64 {
        match method {
            Method::Rebuild => {
                for update in batch {
                    let [left, right] = &mut self.counts[update.key];
                    *left += update.left;
                    *right += update.right;
                }
                self.total = self.counts.iter().map(|[left, right]| left * right).sum();
            }
            Method::Raw => {
                for update in batch {
                    let [left, right] = &mut self.counts[update.key];
                    self.total += update.left * *right;
                    *left += update.left;
                    self.total += *left * update.right;
                    *right += update.right;
                }
            }
            Method::Consolidated => {
                self.scratch.clear();
                self.scratch.extend_from_slice(batch);
                self.scratch.sort_unstable_by_key(|update| update.key);
                for group in self.scratch.chunk_by(|a, b| a.key == b.key) {
                    let mut left_delta = 0;
                    let mut right_delta = 0;
                    for update in group {
                        left_delta += update.left;
                        right_delta += update.right;
                    }
                    if left_delta == 0 && right_delta == 0 {
                        continue;
                    }
                    let [left, right] = &mut self.counts[group[0].key];
                    let old = *left * *right;
                    *left += left_delta;
                    *right += right_delta;
                    self.total += *left * *right - old;
                }
            }
        }
        self.total
    }
}

/// Check completion given a progress frontier in componentwise product order.
///
/// An empty frontier means all times are complete.
#[must_use]
pub fn is_complete(frontier: &[(u64, u64)], time: (u64, u64)) -> bool {
    !frontier
        .iter()
        .any(|&(epoch, iteration)| epoch <= time.0 && iteration <= time.1)
}

/// Advance scalar update times to a reader's retention bound and combine weights.
///
/// The input and output use (record, time, signed multiplicity). Snapshots
/// at and above `since` retain their original answers. Signed sums must fit i64.
#[must_use]
pub fn compact_scalar(updates: &[(u32, u64, i64)], since: u64) -> BTreeMap<(u32, u64), i64> {
    let mut weights = BTreeMap::new();
    for &(record, time, weight) in updates {
        *weights.entry((record, time.max(since))).or_insert(0) += weight;
    }
    weights.retain(|_, weight| *weight != 0);
    weights
}
