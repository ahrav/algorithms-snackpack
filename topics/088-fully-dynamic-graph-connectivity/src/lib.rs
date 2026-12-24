//! Online connectivity on a fixed set of vertices with reusable edge slots.
//!
//! All vertex and edge IDs must fit the bounds passed to the constructor.
//! Insertion requires a vacant slot and removal requires a live slot.
//! Parallel edges have distinct IDs. Self loops never enter the forest.
//!
//! ```
//! use topic_088::{Graph, Method};
//! let mut g = Graph::new(3, 3, Method::Levels);
//! g.insert(0, [0,1]);
//! g.insert(1, [1,2]);
//! g.insert(2, [0,2]);
//! g.remove(1);
//! assert!(g.connected(1,2));
//! g.remove(2);
//! assert!(!g.connected(1,2));
//! ```
mod tour;
use tour::Tour;

/// Select the index at construction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Method {
    /// Traverse live adjacency on each query.
    Walk,
    /// One Euler-tour forest and a smaller-side incidence scan.
    Single,
    /// Nested Euler-tour forests with level promotion.
    Levels,
}

/// All implementations in reference-first order.
pub const METHODS: [Method; 3] = [Method::Walk, Method::Single, Method::Levels];

#[derive(Clone, Copy, Default)]
struct Edge {
    ends: [usize; 2],
    pos: [usize; 2],
    level: usize,
    tree: bool,
}

/// Online index. Slots are reserved at construction in all three implementations.
pub struct Graph {
    edges: Vec<Option<Edge>>,
    tours: Vec<Tour>,
    adj: Vec<Vec<(usize, usize)>>,
    queue: Vec<usize>,
    seen: Vec<bool>,
    vertices: usize,
    growths: usize,
    inspected: usize,
    promotions: usize,
}

impl Graph {
    /// Reserve space for n vertices and slots possible edge IDs.
    #[must_use]
    pub fn new(n: usize, slots: usize, method: Method) -> Self {
        let count = match method {
            Method::Walk => 0,
            Method::Single => 1,
            Method::Levels => 1 + n.max(1).ilog2() as usize,
        };
        let walk = if count == 0 { n } else { 0 };
        Self {
            edges: vec![None; slots],
            tours: (0..count).map(|_| Tour::new(n, slots)).collect(),
            adj: vec![vec![]; walk],
            queue: Vec::with_capacity(walk),
            seen: vec![false; walk],
            vertices: n,
            growths: 0,
            inspected: 0,
            promotions: 0,
        }
    }

    /// Insert a distinct live edge. Reusing a removed slot starts a new lifetime.
    ///
    /// # Panics
    /// Panics for occupied slots and out-of-range IDs.
    pub fn insert(&mut self, id: usize, ends: [usize; 2]) {
        assert!(self.edges[id].is_none());
        let [u, v] = ends;
        assert!(u < self.vertices && v < self.vertices);
        let mut e = Edge {
            ends,
            ..Edge::default()
        };
        if self.tours.is_empty() {
            for (side, (a, b)) in [(u, v), (v, u)].into_iter().enumerate() {
                e.pos[side] = self.adj[a].len();
                self.growths += usize::from(self.adj[a].capacity() == e.pos[side]);
                self.adj[a].push((b, id));
            }
        } else if u != v {
            if self.tours[0].root(u) == self.tours[0].root(v) {
                self.add_spare(id, &mut e);
            } else {
                e.tree = true;
                self.tours[0].link(id, ends, true);
            }
        }
        self.edges[id] = Some(e);
    }

    fn add_spare(&mut self, id: usize, e: &mut Edge) {
        let t = &mut self.tours[e.level];
        for (s, v) in e.ends.into_iter().enumerate() {
            e.pos[s] = t.spare[v].len();
            self.growths += usize::from(t.spare[v].capacity() == e.pos[s]);
            t.spare[v].push(id);
            if e.pos[s] == 0 {
                t.incident_changed(v);
            }
        }
    }

    fn moved(&mut self, id: usize, v: usize, at: usize, old: usize) {
        let moved = self.edges[id].as_mut().unwrap();
        let side = usize::from(moved.ends[0] != v || moved.pos[0] != old);
        moved.pos[side] = at;
    }

    fn drop_spare(&mut self, e: Edge) {
        for (s, v) in e.ends.into_iter().enumerate() {
            let t = &mut self.tours[e.level];
            let at = e.pos[s];
            t.spare[v].swap_remove(at);
            let old = t.spare[v].len();
            if old == 0 {
                t.incident_changed(v);
            } else if at < old {
                let id = t.spare[v][at];
                self.moved(id, v, at, old);
            }
        }
    }

    /// Remove the live edge in this slot, repairing the forest before returning.
    ///
    /// # Panics
    /// Panics on an absent or out-of-range slot.
    pub fn remove(&mut self, id: usize) {
        let edge = self.edges[id].take().unwrap();
        if self.tours.is_empty() {
            // Remove the higher loop position first even after swap-removals.
            let order = if edge.pos[0] > edge.pos[1] {
                [0, 1]
            } else {
                [1, 0]
            };
            for s in order {
                let v = edge.ends[s];
                let at = edge.pos[s];
                self.adj[v].swap_remove(at);
                let old = self.adj[v].len();
                if at < old {
                    self.moved(self.adj[v][at].1, v, at, old);
                }
            }
        } else if edge.tree {
            for tour in &mut self.tours[..=edge.level] {
                tour.cut(id);
            }
            for level in (0..=edge.level).rev() {
                let [u, v] = edge.ends;
                let tour = &self.tours[level];
                let small = if tour.size(u) <= tour.size(v) { u } else { v };
                if let Some(replacement) = self.search(level, small) {
                    let mut crossing = self.edges[replacement].unwrap();
                    self.drop_spare(crossing);
                    crossing.tree = true;
                    self.edges[replacement] = Some(crossing);
                    for lower in 0..=level {
                        self.tours[lower].link(replacement, crossing.ends, lower == level);
                    }
                    break;
                }
            }
        } else if edge.ends[0] != edge.ends[1] {
            self.drop_spare(edge);
        }
    }

    fn search(&mut self, level: usize, v: usize) -> Option<usize> {
        if self.tours.len() == 1 {
            let tour = &self.tours[0];
            return tour.visit(tour.root(v), &mut |id| {
                self.inspected += 1;
                let [a, b] = self.edges[id].unwrap().ends;
                tour.root(a) != tour.root(b)
            });
        }
        while let Some(id) = self.tours[level].promote_tree(v) {
            let edge = self.edges[id].as_mut().unwrap();
            edge.level += 1;
            self.tours[level + 1].link(id, edge.ends, true);
            self.promotions += 1;
        }
        while let Some(id) = self.tours[level].next_spare(v) {
            self.inspected += 1;
            let mut edge = self.edges[id].unwrap();
            let [a, b] = edge.ends;
            if self.tours[level].root(a) != self.tours[level].root(b) {
                return Some(id);
            }
            self.drop_spare(edge);
            edge.level += 1;
            self.add_spare(id, &mut edge);
            self.edges[id] = Some(edge);
            self.promotions += 1;
        }
        None
    }

    /// Test reachability, including a zero-edge path to the same vertex.
    ///
    /// # Panics
    /// Panics for an out-of-range vertex.
    pub fn connected(&mut self, u: usize, v: usize) -> bool {
        assert!(u < self.vertices && v < self.vertices);
        if let Some(t) = self.tours.first() {
            return t.root(u) == t.root(v);
        }
        if u == v {
            return true;
        }
        self.seen.fill(false);
        self.queue.clear();
        self.queue.push(u);
        self.seen[u] = true;
        let mut pos = 0;
        while pos < self.queue.len() {
            let x = self.queue[pos];
            pos += 1;
            for &(y, _) in &self.adj[x] {
                self.inspected += 1;
                if y == v {
                    return true;
                }
                if !self.seen[y] {
                    self.queue.push(y);
                    self.seen[y] = true;
                }
            }
        }
        false
    }

    /// Live slot metadata (tree membership, level). Walk keeps every edge outside a forest.
    #[must_use]
    pub fn slot(&self, id: usize) -> Option<(bool, usize)> {
        self.edges[id].map(|e| (e.tree, e.level))
    }

    /// Adjacency or spare inspections, promotions and sequence aggregate recomputations.
    #[must_use]
    pub fn work(&self) -> [usize; 3] {
        [
            self.inspected,
            self.promotions,
            self.tours.iter().map(|t| t.pulls).sum(),
        ]
    }

    /// Count adjacency and spare buffer allocation or growth requests.
    #[must_use]
    pub fn growths(&self) -> usize {
        self.growths
    }

    /// Count nonempty backing buffers and reserved payload bytes, excluding allocator metadata.
    #[must_use]
    pub fn storage(&self) -> (usize, usize) {
        let mut bytes = self.edges.capacity() * size_of::<Option<Edge>>()
            + self.tours.capacity() * size_of::<Tour>()
            + self.adj.capacity() * size_of::<Vec<(usize, usize)>>()
            + self.seen.capacity()
            + self.queue.capacity() * size_of::<usize>();
        let mut buffers = [
            self.edges.capacity(),
            self.tours.capacity(),
            self.adj.capacity(),
            self.seen.capacity(),
            self.queue.capacity(),
        ]
        .into_iter()
        .filter(|&c| c > 0)
        .count();
        for row in &self.adj {
            bytes += row.capacity() * size_of::<(usize, usize)>();
            buffers += usize::from(row.capacity() > 0);
        }
        for t in &self.tours {
            bytes += t.bytes();
            buffers += 1
                + usize::from(t.spare.capacity() > 0)
                + t.spare.iter().filter(|r| r.capacity() > 0).count();
        }
        (buffers, bytes)
    }
}
