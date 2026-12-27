//! Distinct counts for a fixed batch of half-open ranges on dense integer IDs.
//!
//! ```
//! use topic_091::{Batch, Plan};
//! let batch = Batch::new(&[0, 1, 0], 2, &[(1, 1), (0, 3)]).unwrap();
//! assert_eq!(batch.solve(Plan::Snake), [0, 2]);
//! ```

use std::collections::BTreeSet;

/// The first invalid position in the values or requests.
#[derive(Debug, Eq, PartialEq)]
pub enum Invalid {
    /// Value at this index lies outside the supplied alphabet.
    Value(usize),
    /// Request at this index has reversed or out-of-bounds endpoints.
    Range(usize),
}

/// An immutable array and the requests in caller order.
pub struct Batch<'a> {
    ids: &'a [usize],
    alphabet: usize,
    ranges: &'a [(usize, usize)],
}

/// Batch strategies. Sorted plans always restore request order.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Plan {
    /// Mark each visited value once per query with a new stamp.
    Scan,
    /// Move one window in request order.
    Input,
    /// Increasing right end in each left block of width floor(sqrt(n)).
    Classic,
    /// Reverse right-end order on odd blocks at the classic width.
    Alternate,
    /// Alternate with width n / floor(sqrt(q)), clamped to at least one.
    Snake,
    /// Sweep right ends, storing one mark per latest occurrence.
    Latest,
}

/// Operation counts from a separate untimed execution.
#[derive(Default, Debug)]
pub struct Work {
    /// Value reads on a scan or sweep, or endpoint edits on a window.
    pub visits: usize,
    /// Fenwick cell reads and updates, excluding array reads.
    pub cells: usize,
    /// Heap vectors with nonzero capacity including the result.
    pub buffers: usize,
    /// Total live vector capacity in bytes including the result.
    pub bytes: usize,
    /// Left block width, zero for strategies without blocks.
    pub width: usize,
}

impl Work {
    fn count<T>(&mut self, buffer: &Vec<T>) {
        self.buffers += usize::from(buffer.capacity() > 0);
        self.bytes += buffer.capacity() * size_of::<T>();
    }
}

impl<'a> Batch<'a> {
    /// Validate the common input once. Storage for the dense alphabet must fit.
    ///
    /// # Errors
    /// Reports bad IDs before checking endpoints. Empty slices are valid.
    pub fn new(
        ids: &'a [usize],
        alphabet: usize,
        ranges: &'a [(usize, usize)],
    ) -> Result<Self, Invalid> {
        if let Some(i) = ids.iter().position(|&x| x >= alphabet) {
            return Err(Invalid::Value(i));
        }
        if let Some(i) = ranges.iter().position(|&(l, r)| l > r || r > ids.len()) {
            return Err(Invalid::Range(i));
        }
        Ok(Self {
            ids,
            alphabet,
            ranges,
        })
    }

    /// Rebuild an ordered set from each original slice, independently of all plans.
    #[must_use]
    pub fn oracle(&self) -> Vec<usize> {
        self.ranges
            .iter()
            .map(|&(l, r)| {
                self.ids[l..r]
                    .iter()
                    .copied()
                    .collect::<BTreeSet<_>>()
                    .len()
            })
            .collect()
    }

    /// Return one answer per request in the order supplied.
    #[must_use]
    pub fn solve(&self, plan: Plan) -> Vec<usize> {
        self.execute::<false>(plan).0
    }

    /// Run the same plan with operation and storage accounting enabled.
    #[must_use]
    pub fn profile(&self, plan: Plan) -> (Vec<usize>, Work) {
        self.execute::<true>(plan)
    }

    fn execute<const COUNT: bool>(&self, plan: Plan) -> (Vec<usize>, Work) {
        let q = self.ranges.len();
        let mut work = Work::default();
        let mut out = vec![0; q];
        if q == 0 {
            return (out, work);
        }
        if COUNT {
            work.count(&out);
        }
        let mut freq = vec![0usize; self.alphabet];
        if COUNT {
            work.count(&freq);
        }
        match plan {
            Plan::Scan => {
                for (i, &(l, r)) in self.ranges.iter().enumerate() {
                    if COUNT {
                        work.visits += r - l;
                    }
                    let stamp = i + 1;
                    let mut distinct = 0;
                    for &x in &self.ids[l..r] {
                        distinct += usize::from(freq[x] != stamp);
                        freq[x] = stamp;
                    }
                    out[i] = distinct;
                }
            }
            Plan::Latest => self.latest::<COUNT>(&mut freq, &mut out, &mut work),
            Plan::Input => self.window::<COUNT>(0..q, &mut freq, &mut out, &mut work),
            Plan::Classic | Plan::Alternate | Plan::Snake => {
                let n = self.ids.len();
                let width = if plan == Plan::Snake {
                    n / q.isqrt()
                } else {
                    n.isqrt()
                }
                .max(1);
                let mut order: Vec<_> = (0..q)
                    .map(|i| {
                        let (l, r) = self.ranges[i];
                        let block = l / width;
                        (
                            block,
                            if plan != Plan::Classic && block % 2 == 1 {
                                n - r
                            } else {
                                r
                            },
                            i,
                        )
                    })
                    .collect();
                order.sort_unstable();
                if COUNT {
                    work.width = width;
                    work.count(&order);
                }
                self.window::<COUNT>(
                    order.into_iter().map(|x| x.2),
                    &mut freq,
                    &mut out,
                    &mut work,
                );
            }
        }
        (out, work)
    }

    fn window<const COUNT: bool>(
        &self,
        order: impl Iterator<Item = usize>,
        freq: &mut [usize],
        out: &mut [usize],
        work: &mut Work,
    ) {
        let (mut lo, mut hi, mut distinct) = (0usize, 0usize, 0usize);
        for i in order {
            let (l, r) = self.ranges[i];
            if COUNT {
                work.visits += lo.abs_diff(l) + hi.abs_diff(r);
            }
            // Grow to cover both windows before dropping either side.
            while lo > l {
                lo -= 1;
                let f = &mut freq[self.ids[lo]];
                distinct += usize::from(*f == 0);
                *f += 1;
            }
            while hi < r {
                let f = &mut freq[self.ids[hi]];
                distinct += usize::from(*f == 0);
                *f += 1;
                hi += 1;
            }
            while lo < l {
                let f = &mut freq[self.ids[lo]];
                *f -= 1;
                distinct -= usize::from(*f == 0);
                lo += 1;
            }
            while hi > r {
                hi -= 1;
                let f = &mut freq[self.ids[hi]];
                *f -= 1;
                distinct -= usize::from(*f == 0);
            }
            out[i] = distinct;
        }
    }

    fn latest<const COUNT: bool>(&self, last: &mut [usize], out: &mut [usize], work: &mut Work) {
        let mut order: Vec<_> = (0..out.len()).collect();
        order.sort_unstable_by_key(|&i| self.ranges[i].1);
        let mut tree = vec![0usize; self.ids.len() + 1];
        if COUNT {
            work.count(&order);
            work.count(&tree);
        }
        let (mut seen, mut end) = (0, 0);
        for i in order {
            let (mut left, r) = self.ranges[i];
            while end < r {
                let x = self.ids[end];
                end += 1;
                // One-based tree positions leave zero for a missing last occurrence.
                let old = std::mem::replace(&mut last[x], end);
                if old == 0 {
                    seen += 1;
                } else {
                    mark::<COUNT>(&mut tree, old, false, work);
                }
                mark::<COUNT>(&mut tree, end, true, work);
            }
            let mut distinct = seen;
            while left > 0 {
                if COUNT {
                    work.cells += 1;
                }
                distinct -= tree[left];
                left &= left - 1;
            }
            out[i] = distinct;
        }
        if COUNT {
            work.visits = end;
        }
    }
}

fn mark<const COUNT: bool>(tree: &mut [usize], mut i: usize, add: bool, work: &mut Work) {
    while i < tree.len() {
        if COUNT {
            work.cells += 1;
        }
        if add {
            tree[i] += 1;
        } else {
            tree[i] -= 1;
        }
        i += i & i.wrapping_neg();
    }
}
