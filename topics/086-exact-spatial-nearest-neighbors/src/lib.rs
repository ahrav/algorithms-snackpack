//! Exact nearest rows under integer Manhattan distance.
//!
//! The immutable row offset breaks ties. Each method returns the smallest
//! (distance, offset) pairs in order, up to the requested count.
//! A point has 1 through 64 signed 16-bit coordinates.
//!
//! ```
//! use topic_086::{Index, Method};
//! let rows = [[3, 0], [-1, 0], [0, 3]];
//! let tree = Index::new(&rows, Method::Box);
//! assert_eq!(tree.search(&[0, 0], 2).hits, [(1, 1), (3, 0)]);
//! ```

/// A distance and the original row offset.
pub type Hit = (u64, usize);

/// Sort all scores with independent signed arithmetic. Same dimension contract as the index.
#[must_use]
pub fn oracle<const D: usize>(rows: &[[i16; D]], q: &[i16; D], k: usize) -> Vec<Hit> {
    const { assert!(D >= 1 && D <= 64) }
    let mut scores = Vec::new();
    for (id, p) in rows.iter().enumerate() {
        let mut value = 0;
        for j in 0..D {
            value += (i64::from(q[j]) - i64::from(p[j])).unsigned_abs();
        }
        scores.push((value, id));
    }
    scores.sort_unstable();
    scores.truncate(k);
    scores
}

/// Partition and bound used for every query.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    /// Read the source rows in order.
    Scan,
    /// Median on the widest axis. Test all coordinate gaps.
    Box,
    /// Same partition as Box. Test a covering radius around the box midpoint.
    Ball,
    /// Partition by pivot distance. Test child distance intervals.
    Pivot,
}

/// Ordered output plus logical work. A pivot used for a split counts as a score.
#[derive(Default, Debug)]
pub struct Answer {
    /// Pairs in increasing order.
    pub hits: Vec<Hit>,
    /// Full point scores.
    pub scored: usize,
    /// Child lower bounds evaluated.
    pub bounds: usize,
    /// Subtrees skipped.
    pub skipped: usize,
}
impl Answer {
    fn add(&mut self, hit: Hit, k: usize) {
        self.scored += 1;
        if self.hits.len() == k {
            if hit >= self.hits[k - 1] {
                return;
            }
            self.hits.pop();
        }
        let at = self.hits.partition_point(|&v| v < hit);
        self.hits.insert(at, hit);
    }
}
fn distance<const D: usize>(p: &[i16; D], q: &[i16; D]) -> u64 {
    p.iter()
        .zip(q)
        .map(|(&x, &y)| u64::from(x.abs_diff(y)))
        .sum()
}

enum Bound<const D: usize> {
    Rect([i16; D], [i16; D]),
    Ball([i16; D], u64),
    Shell(u64, u64),
}
impl<const D: usize> Bound<D> {
    fn gap(&self, q: &[i16; D], pivot_distance: u64) -> u64 {
        match self {
            Self::Rect(lo, hi) => (0..D)
                .map(|j| u64::from(q[j].abs_diff(q[j].clamp(lo[j], hi[j]))))
                .sum(),
            Self::Ball(center, r) => distance(q, center).saturating_sub(*r),
            Self::Shell(lo, hi) => pivot_distance.abs_diff(pivot_distance.clamp(*lo, *hi)),
        }
    }
}

struct Node<const D: usize> {
    bound: Bound<D>,
    range: std::ops::Range<usize>,
    children: Option<(usize, usize)>,
}
/// A read-only view. The scan borrows the same rows without building nodes.
pub struct Index<'a, const D: usize> {
    rows: &'a [[i16; D]],
    order: Vec<usize>,
    nodes: Vec<Node<D>>,
    method: Method,
}
impl<'a, const D: usize> Index<'a, D> {
    /// Construct an index. Dimension must be in 1..=64 at compile time.
    #[must_use]
    pub fn new(rows: &'a [[i16; D]], method: Method) -> Self {
        const { assert!(D >= 1 && D <= 64) }
        let mut index = Self {
            rows,
            order: Vec::new(),
            nodes: Vec::new(),
            method,
        };
        if method != Method::Scan && !rows.is_empty() {
            index.order = (0..rows.len()).collect();
            index.build(0, rows.len(), 0);
        }
        index
    }
    /// Heap capacity in bytes excluding source data, allocator overhead and output.
    #[must_use]
    pub fn bytes(&self) -> usize {
        self.order.capacity() * size_of::<usize>() + self.nodes.capacity() * size_of::<Node<D>>()
    }

    fn build(&mut self, start: usize, end: usize, parent: usize) -> usize {
        let rows = self.rows;
        let ids = &mut self.order[start..end];
        let split = ids.len() > 16;
        let pivot = ids[0];
        let bound = if self.method == Method::Pivot {
            let mut lo = u64::MAX;
            let mut hi = 0;
            for &id in ids.iter() {
                let d = distance(&rows[parent], &rows[id]);
                lo = lo.min(d);
                hi = hi.max(d);
            }
            if split {
                let mid = (ids.len() - 1) / 2;
                ids[1..]
                    .select_nth_unstable_by_key(mid, |&id| (distance(&rows[pivot], &rows[id]), id));
            }
            Bound::Shell(lo, hi)
        } else {
            let mut lo = rows[pivot];
            let mut hi = lo;
            for &id in ids.iter() {
                for j in 0..D {
                    lo[j] = lo[j].min(rows[id][j]);
                    hi[j] = hi[j].max(rows[id][j]);
                }
            }
            if split {
                let axis = (0..D).max_by_key(|&j| hi[j].abs_diff(lo[j])).unwrap();
                ids.select_nth_unstable_by_key(ids.len() / 2, |&id| (rows[id][axis], id));
            }
            if self.method == Method::Box {
                Bound::Rect(lo, hi)
            } else {
                let c = std::array::from_fn(|j| lo[j].midpoint(hi[j]));
                let r = ids.iter().map(|&id| distance(&c, &rows[id])).max().unwrap();
                Bound::Ball(c, r)
            }
        };
        let node = self.nodes.len();
        self.nodes.push(Node {
            bound,
            range: start..end,
            children: None,
        });
        if split {
            let first = start + usize::from(self.method == Method::Pivot);
            let mid = first + (end - first) / 2;
            let left = self.build(first, mid, pivot);
            let right = self.build(mid, end, pivot);
            self.nodes[node].children = Some((left, right));
        }
        node
    }
    /// Return the first min(k, row count) hits. Duplicate coordinates retain distinct IDs.
    #[must_use]
    pub fn search(&self, q: &[i16; D], k: usize) -> Answer {
        let k = k.min(self.rows.len());
        let mut out = Answer {
            hits: Vec::with_capacity(k),
            ..Answer::default()
        };
        if k > 0 {
            if self.method == Method::Scan {
                for (id, p) in self.rows.iter().enumerate() {
                    out.add((distance(p, q), id), k);
                }
            } else {
                self.visit(0, q, k, &mut out);
            }
        }
        out
    }
    fn visit(&self, node: usize, q: &[i16; D], k: usize, out: &mut Answer) {
        let n = &self.nodes[node];
        let Some((left, right)) = n.children else {
            for &id in &self.order[n.range.clone()] {
                out.add((distance(q, &self.rows[id]), id), k);
            }
            return;
        };
        let d = if self.method == Method::Pivot {
            let id = self.order[n.range.start];
            let dist = distance(q, &self.rows[id]);
            out.add((dist, id), k);
            dist
        } else {
            0
        };
        out.bounds += 2;
        let mut children = [left, right].map(|i| (self.nodes[i].bound.gap(q, d), i));
        if children[1].0 < children[0].0 {
            children.swap(0, 1);
        }
        for (lower, child) in children {
            if out.hits.len() == k && lower > out.hits[k - 1].0 {
                out.skipped += 1;
            } else {
                self.visit(child, q, k, out);
            }
        }
    }
}
