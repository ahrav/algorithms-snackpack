//! Maximum-cardinality matching for small undirected graphs.
//!
//! Vertices have consecutive indices starting at zero. Repeated edges are
//! legal. Every call owns its workspace. A matching need not be unique.
//!
//! ```
//! let result = topic_095::blossom(4, &[(0,1),(1,2),(0,2),(1,3)], true).unwrap();
//! assert_eq!(result.size, 2);
//! assert_eq!(result.partner(1), Some(3));
//! ```

const LIMIT: usize = 64;
const FREE: usize = LIMIT;
type Row = [usize; LIMIT];

/// Invalid graph shape. The first invalid edge wins.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// More than 64 vertices.
    TooLarge,
    /// Index of an edge outside the vertex domain.
    Endpoint(usize),
    /// Index of a self-loop.
    Loop(usize),
}

/// Concrete witness and work counts. Counters describe this implementation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Matching {
    mate: Row,
    /// Number of disjoint pairs.
    pub size: usize,
    /// Root searches or recursive calls, including leaf calls.
    pub calls: u64,
    /// Neighbor visits or input edge visits during search, excluding seeding.
    pub visits: u64,
    /// Number of contractions across all searches.
    pub shrinks: usize,
    /// Contractions absorbing an earlier blossom in the same search.
    pub nested: usize,
}
impl Matching {
    fn empty() -> Self {
        Self {
            mate: [FREE; LIMIT],
            size: 0,
            calls: 0,
            visits: 0,
            shrinks: 0,
            nested: 0,
        }
    }
    /// Partner of a matched vertex. Free and out-of-domain indices return None.
    #[must_use]
    pub fn partner(&self, v: usize) -> Option<usize> {
        self.mate.get(v).copied().filter(|&p| p != FREE)
    }
}

fn enumerate_from(
    n: usize,
    edges: &[(usize, usize)],
    first: usize,
    current: &mut Row,
    size: usize,
    best: &mut Matching,
) {
    best.calls = best.calls.saturating_add(1);
    let Some(v) = (first..n).find(|&i| current[i] == FREE) else {
        if size > best.size {
            best.size = size;
            best.mate = *current;
        }
        return;
    };
    enumerate_from(n, edges, v + 1, current, size, best);
    for &(a, b) in edges {
        best.visits = best.visits.saturating_add(1);
        let w = if a == v {
            b
        } else if b == v {
            a
        } else {
            continue;
        };
        if w > v && current[w] == FREE {
            current[v] = w;
            current[w] = v;
            enumerate_from(n, edges, v + 1, current, size + 1, best);
            current[v] = FREE;
            current[w] = FREE;
        }
    }
}

/// Enumerate every pairing, including the choice to leave a vertex single.
/// The search can take exponential time. Use only on tiny instances.
///
/// # Errors
/// Rejects more than 64 vertices, out-of-range endpoints and loops.
#[inline(never)]
pub fn exhaustive(n: usize, edges: &[(usize, usize)]) -> Result<Matching, Error> {
    if n > LIMIT {
        return Err(Error::TooLarge);
    }
    for (i, &(a, b)) in edges.iter().enumerate() {
        if a.max(b) >= n {
            return Err(Error::Endpoint(i));
        }
        if a == b {
            return Err(Error::Loop(i));
        }
    }
    let mut best = Matching::empty();
    enumerate_from(n, edges, 0, &mut [FREE; LIMIT], 0, &mut best);
    Ok(best)
}

struct Search {
    n: usize,
    base: Row,
    parent: Row,
    outer: u64,
    queued: u64,
    composite: u64,
}
impl Search {
    fn new(n: usize, root: usize) -> Self {
        Self {
            n,
            base: std::array::from_fn(|i| i),
            parent: [FREE; LIMIT],
            outer: 1 << root,
            queued: 1 << root,
            composite: 0,
        }
    }

    // Move two tree edges at a time, skipping interiors of earlier blossoms.
    fn common_base(&self, mut a: usize, mut b: usize, mate: &Row) -> usize {
        let mut ancestors = 0_u64;
        loop {
            a = self.base[a];
            ancestors |= 1 << a;
            if mate[a] == FREE {
                break;
            }
            a = self.parent[mate[a]];
        }
        loop {
            b = self.base[b];
            if ancestors & (1 << b) != 0 {
                return b;
            }
            b = self.parent[mate[b]];
        }
    }

    // Redirect each outer vertex toward the joining edge. Augmentation can
    // then traverse this side in reverse, using original vertex indices.
    fn mark(&mut self, mut a: usize, mut via: usize, base: usize, mate: &Row) -> u64 {
        let mut members = 0;
        while self.base[a] != base {
            members |= 1 << self.base[a] | 1 << self.base[mate[a]];
            self.parent[a] = via;
            via = mate[a];
            a = self.parent[via];
        }
        members
    }

    fn shrink(&mut self, a: usize, b: usize, m: &mut Matching) {
        let base = self.common_base(a, b, &m.mate);
        let merged = self.mark(a, b, base, &m.mate) | self.mark(b, a, base, &m.mate) | 1 << base;
        m.shrinks += 1;
        m.nested += usize::from(merged & self.composite != 0);
        self.composite = (self.composite & !merged) | (1 << base);
        for i in 0..self.n {
            if merged & (1 << self.base[i]) != 0 {
                self.base[i] = base;
                self.schedule(i);
            }
        }
    }

    fn schedule(&mut self, v: usize) {
        let bit = 1 << v;
        self.queued |= bit & !self.outer;
        self.outer |= bit;
    }

    fn augment(&mut self, graph: &[u64; LIMIT], m: &mut Matching) {
        while self.queued != 0 {
            let a = self.queued.trailing_zeros() as usize;
            self.queued &= self.queued - 1;
            let mut adj = graph[a];
            while adj != 0 {
                let b = adj.trailing_zeros() as usize;
                adj &= adj - 1;
                m.visits += 1;
                if self.base[a] == self.base[b] || m.mate[a] == b {
                    continue;
                }
                if self.outer & (1 << b) != 0 {
                    self.shrink(a, b, m);
                } else if self.parent[b] == FREE {
                    self.parent[b] = a;
                    if m.mate[b] == FREE {
                        let mut tip = b;
                        while tip != FREE {
                            let up = self.parent[tip];
                            let next = m.mate[up];
                            m.mate[tip] = up;
                            m.mate[up] = tip;
                            tip = next;
                        }
                        m.size += 1;
                        return;
                    }
                    self.schedule(m.mate[b]);
                }
            }
        }
    }
}

/// Find a largest matching by shrinking odd cycles in alternating trees.
/// If seeded, first take disjoint input edges in their supplied order.
/// Neighbor and work sets are bit masks, processed by ascending index.
///
/// # Errors
/// Rejects more than 64 vertices, out-of-range endpoints and loops.
#[inline(never)]
pub fn blossom(n: usize, edges: &[(usize, usize)], seeded: bool) -> Result<Matching, Error> {
    if n > LIMIT {
        return Err(Error::TooLarge);
    }
    let mut graph = [0_u64; LIMIT];
    let mut m = Matching::empty();
    for (i, &(a, b)) in edges.iter().enumerate() {
        if a >= n || b >= n {
            return Err(Error::Endpoint(i));
        }
        if a == b {
            return Err(Error::Loop(i));
        }
        graph[a] |= 1 << b;
        graph[b] |= 1 << a;
        if seeded && m.mate[a] == FREE && m.mate[b] == FREE {
            m.mate[a] = b;
            m.mate[b] = a;
            m.size += 1;
        }
    }
    for root in 0..n {
        if m.mate[root] == FREE {
            m.calls += 1;
            Search::new(n, root).augment(&graph, &mut m);
        }
    }
    Ok(m)
}
