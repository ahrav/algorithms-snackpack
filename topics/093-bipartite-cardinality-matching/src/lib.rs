//! Maximum cardinality on a fixed bipartite graph, with a checkable cover.
//!
//! Rows are left vertices. Entries are zero-based right IDs, in search order.
//! Each endpoint can occur once. Duplicate entries and isolates are allowed.
//! Memory for the input and linear scratch must fit the process.

/// A free job has this value in the assignment vector.
pub const FREE: usize = usize::MAX;

/// Search policy. Both start empty.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Method {
    /// A fresh depth-first search for each job.
    Single,
    /// A maximal set of shortest disjoint paths per phase.
    Layered,
}

/// A feasible matching and an upper bound of the same size.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Solution {
    /// Slot per job or [FREE].
    pub slots: Vec<usize>,
    /// Selected jobs in the cover.
    pub left: Vec<bool>,
    /// Selected slots in the cover.
    pub right: Vec<bool>,
}

/// Work from a separate, untimed solve.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Work {
    /// Root attempts for Single, successful layer builds for Layered.
    pub rounds: usize,
    /// Edges inspected by the layer builder, including termination.
    pub breadth: u64,
    /// Edges inspected by path searches.
    pub depth: u64,
    /// Edges inspected when building the final cover.
    pub cover: u64,
    /// Assignments written while flipping paths.
    pub writes: u64,
    /// Nonempty vector buffer requests, including output.
    pub buffers: usize,
    /// Requested payload bytes, excluding allocator overhead.
    pub bytes: usize,
}

struct Search<'a> {
    rows: &'a [Vec<usize>],
    slot: Vec<usize>,
    owner: Vec<usize>,
    mark: Vec<usize>,
    next: Vec<usize>,
    path: Vec<usize>,
    work: Work,
}

impl Search<'_> {
    // One left layer step crosses an unused edge and a matched edge.
    // A terminal at step k has physical distance 2k - 1.
    fn layers<const COUNT: bool>(&mut self) -> usize {
        self.path.clear();
        self.mark.fill(FREE);
        self.next.fill(0);
        for (u, &v) in self.slot.iter().enumerate() {
            if v == FREE {
                self.mark[u] = 0;
                self.path.push(u);
            }
        }
        let mut end = FREE;
        let mut i = 0;
        while i < self.path.len() {
            let u = self.path[i];
            i += 1;
            if self.mark[u] >= end {
                break;
            }
            let step = self.mark[u] + 1;
            for &v in &self.rows[u] {
                if COUNT {
                    self.work.breadth += 1;
                }
                let w = self.owner[v];
                if w == FREE {
                    end = step;
                } else if self.mark[w] == FREE {
                    self.mark[w] = step;
                    self.path.push(w);
                }
            }
        }
        end
    }

    // In Single, mark stores the root ID as a search generation.
    // In Layered, mark stores distance until the job is retired.
    fn augment<const COUNT: bool, const BATCH: bool>(&mut self, root: usize, end: usize) {
        self.path.clear();
        if !BATCH {
            self.mark[root] = root;
            self.next[root] = 0;
        }
        self.path.push(root);
        while let Some(&u) = self.path.last() {
            let Some(&v) = self.rows[u].get(self.next[u]) else {
                if BATCH {
                    self.mark[u] = FREE;
                }
                self.path.pop();
                continue;
            };
            self.next[u] += 1;
            if COUNT {
                self.work.depth += 1;
            }
            let w = self.owner[v];
            if w == FREE {
                if BATCH && self.mark[u] + 1 != end {
                    continue;
                }
                // The old slot of each child is the edge its parent tried.
                let mut open = v;
                for &job in self.path.iter().rev() {
                    self.owner[open] = job;
                    open = std::mem::replace(&mut self.slot[job], open);
                    if BATCH {
                        self.mark[job] = FREE;
                    }
                    if COUNT {
                        self.work.writes += 1;
                    }
                }
                return;
            }
            if BATCH {
                if self.mark[u] + 1 >= end || self.mark[w] != self.mark[u] + 1 {
                    continue;
                }
            } else {
                if self.mark[w] == root {
                    continue;
                }
                self.mark[w] = root;
                self.next[w] = 0;
            }
            self.path.push(w);
        }
    }

    fn finish<const COUNT: bool>(mut self) -> (Solution, Work) {
        let mut left = vec![true; self.rows.len()];
        let mut right = vec![false; self.owner.len()];
        self.path.clear();
        for (u, &v) in self.slot.iter().enumerate() {
            if v == FREE {
                left[u] = false;
                self.path.push(u);
            }
        }
        while let Some(u) = self.path.pop() {
            for &v in &self.rows[u] {
                if COUNT {
                    self.work.cover += 1;
                }
                if self.slot[u] == v || right[v] {
                    continue;
                }
                right[v] = true;
                let w = self.owner[v];
                if left[w] {
                    left[w] = false;
                    self.path.push(w);
                }
            }
        }
        (
            Solution {
                slots: self.slot,
                left,
                right,
            },
            self.work,
        )
    }
}

fn run<const COUNT: bool>(
    rows: &[Vec<usize>],
    r: usize,
    method: Method,
) -> Option<(Solution, Work)> {
    if r > isize::MAX as usize / size_of::<usize>() || rows.iter().flatten().any(|&v| v >= r) {
        return None;
    }
    let l = rows.len();
    let mut s = Search {
        rows,
        slot: vec![FREE; l],
        owner: vec![FREE; r],
        mark: vec![FREE; l],
        next: vec![0; l],
        path: Vec::with_capacity(l),
        work: Work::default(),
    };
    if COUNT {
        s.work.buffers = 5 * usize::from(l > 0) + 2 * usize::from(r > 0);
        s.work.bytes = (4 * l + r) * size_of::<usize>() + (l + r) * size_of::<bool>();
    }
    match method {
        Method::Single => {
            for u in 0..l {
                if COUNT {
                    s.work.rounds += 1;
                }
                s.augment::<COUNT, false>(u, FREE);
            }
        }
        Method::Layered => loop {
            let end = s.layers::<COUNT>();
            if end == FREE {
                break;
            }
            if COUNT {
                s.work.rounds += 1;
            }
            for u in 0..l {
                if s.mark[u] == 0 {
                    s.augment::<COUNT, true>(u, end);
                }
            }
        },
    }
    Some(s.finish::<COUNT>())
}

/// Return a maximum matching and a minimum cover. Invalid slot IDs or
/// unrepresentable owner vectors return `None`. Ties may differ by method.
///
/// ```
/// use topic_093::{solve, verify, Method};
/// let g = [vec![0, 1], vec![0]];
/// let s = solve(&g, 2, Method::Layered).unwrap();
/// assert_eq!(s.slots, [1, 0]);
/// assert!(verify(&g, 2, &s));
/// ```
#[must_use]
pub fn solve(rows: &[Vec<usize>], r: usize, method: Method) -> Option<Solution> {
    run::<false>(rows, r, method).map(|p| p.0)
}

/// Same contract as [solve], with work counts.
#[must_use]
pub fn profile(rows: &[Vec<usize>], r: usize, method: Method) -> Option<(Solution, Work)> {
    run::<true>(rows, r, method)
}

/// Independently check feasibility, full coverage and equality of sizes.
#[must_use]
pub fn verify(rows: &[Vec<usize>], r: usize, s: &Solution) -> bool {
    if s.slots.len() != rows.len() || s.left.len() != rows.len() || s.right.len() != r {
        return false;
    }
    let mut used = vec![false; r];
    let mut k = 0;
    for (u, row) in rows.iter().enumerate() {
        let v = s.slots[u];
        if v != FREE {
            if v >= r || used[v] || !row.contains(&v) {
                return false;
            }
            used[v] = true;
            k += 1;
        }
        if row.iter().any(|&j| j >= r || (!s.left[u] && !s.right[j])) {
            return false;
        }
    }
    k == s.left.iter().chain(&s.right).filter(|&&b| b).count()
}

/// Enumerate all cover subsets on at most 16 vertices. Return `None` for
/// larger graphs or invalid edges. This model uses no assignment logic.
#[must_use]
pub fn minimum_cover(rows: &[Vec<usize>], r: usize) -> Option<usize> {
    let n = rows.len().checked_add(r)?;
    if n > 16 || rows.iter().flatten().any(|&v| v >= r) {
        return None;
    }
    (0usize..(1 << n))
        .filter(|mask| {
            rows.iter().enumerate().all(|(u, row)| {
                mask & (1 << u) != 0 || row.iter().all(|&v| mask & (1 << (rows.len() + v)) != 0)
            })
        })
        .map(|x| x.count_ones() as usize)
        .min()
}
