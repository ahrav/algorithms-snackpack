//! Ordered vertex functions on an immutable rooted tree with point replacements.
//! Each query returns both coefficients in the ring of wrapping 32-bit integers.
//!
//! ```
//! use topic_089::{Map, Method, Paths};
//! let mut p = Paths::new(&[0,0], &[Map(10,1), Map(10,2)], Method::Tree).unwrap();
//! assert_eq!(p.query(1,0), Map(100,21));
//! p.set(0, Map(0,7));
//! assert_eq!(p.query(1,0), Map(0,7));
//! ```

/// Multiply by the first coefficient, then add the second.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Map(pub u32, pub u32);

impl Map {
    /// Leave the input unchanged.
    pub const ID: Self = Self(1, 0);
    /// Apply self before the next map.
    #[must_use]
    pub fn then(self, next: Self) -> Self {
        Self(
            next.0.wrapping_mul(self.0),
            next.0.wrapping_mul(self.1).wrapping_add(next.1),
        )
    }
}

#[derive(Clone, Copy)]
struct Pair {
    forward: Map,
    reverse: Map,
}
impl Pair {
    const EMPTY: Self = Self::single(Map::ID);
    const fn single(m: Map) -> Self {
        Self {
            forward: m,
            reverse: m,
        }
    }
    fn join(self, rhs: Self) -> Self {
        Self {
            forward: self.forward.then(rhs.forward),
            reverse: rhs.reverse.then(self.reverse),
        }
    }
}

/// Range representations to compare on the same operations.
#[derive(Copy, Clone, Debug)]
pub enum Method {
    /// Climb through parent pointers, one vertex at a time.
    Walk,
    /// Store summaries for full groups of 32 slots.
    Blocks,
    /// Store summaries for both directions in a segment tree.
    Tree,
}

const WIDTH: usize = 32;
fn fold(values: &[Map]) -> Pair {
    values
        .iter()
        .fold(Pair::EMPTY, |s, &m| s.join(Pair::single(m)))
}

enum Ranges {
    Blocks { values: Vec<Map>, group: Vec<Pair> },
    Tree(Vec<Pair>),
}
impl Ranges {
    fn new(values: Vec<Map>, method: Method) -> Self {
        if matches!(method, Method::Blocks) {
            let group = values.chunks(WIDTH).map(fold).collect();
            return Self::Blocks { values, group };
        }
        let start = values.len().next_power_of_two();
        let mut nodes = vec![Pair::EMPTY; 2 * start];
        for (dest, m) in nodes[start..].iter_mut().zip(values) {
            *dest = Pair::single(m);
        }
        for i in (1..start).rev() {
            nodes[i] = nodes[i * 2].join(nodes[i * 2 + 1]);
        }
        Self::Tree(nodes)
    }
    fn set(&mut self, i: usize, m: Map) {
        match self {
            Self::Blocks { values, group } => {
                values[i] = m;
                let b = i / WIDTH;
                group[b] = fold(&values[b * WIDTH..values.len().min((b + 1) * WIDTH)]);
            }
            Self::Tree(nodes) => {
                let mut j = i + nodes.len() / 2;
                nodes[j] = Pair::single(m);
                while j > 1 {
                    j /= 2;
                    nodes[j] = nodes[2 * j].join(nodes[2 * j + 1]);
                }
            }
        }
    }
    // Half-open intervals. End pieces arrive in the opposite order.
    fn get(&self, mut lo: usize, mut hi: usize) -> Pair {
        let mut left = Pair::EMPTY;
        let mut right = Pair::EMPTY;
        match self {
            Self::Blocks { values, group } => {
                while lo < hi {
                    if lo.is_multiple_of(WIDTH) && hi - lo >= WIDTH {
                        left = left.join(group[lo / WIDTH]);
                        lo += WIDTH;
                    } else {
                        left = left.join(Pair::single(values[lo]));
                        lo += 1;
                    }
                }
            }
            Self::Tree(nodes) => {
                lo += nodes.len() / 2;
                hi += nodes.len() / 2;
                while lo < hi {
                    if lo % 2 == 1 {
                        left = left.join(nodes[lo]);
                        lo += 1;
                    }
                    if hi % 2 == 1 {
                        hi -= 1;
                        right = nodes[hi].join(right);
                    }
                    lo /= 2;
                    hi /= 2;
                }
            }
        }
        left.join(right)
    }
}

struct Chains {
    head: Vec<usize>,
    pos: Vec<usize>,
    ranges: Ranges,
}
impl Chains {
    fn build(parent: &[usize], values: &[Map], method: Method) -> Self {
        let n = parent.len();
        let mut size = vec![1usize; n];
        let mut heavy = vec![n; n];
        for i in (1..n).rev() {
            let p = parent[i];
            size[p] += size[i];
            if heavy[p] == n || size[i] >= size[heavy[p]] {
                heavy[p] = i;
            }
        }
        let mut head = vec![0; n];
        let mut pos = vec![0; n];
        let mut flat = Vec::with_capacity(n);
        // Visit each chain once. A head is the root or a light child.
        // Finish all chains in heavy-first depth-first order using sibling links.
        let mut first = vec![n; n];
        let mut next = vec![n; n];
        for i in (1..n).rev() {
            let p = parent[i];
            if heavy[p] != i {
                next[i] = first[p];
                first[p] = i;
            }
        }
        let mut stack = Vec::with_capacity(n);
        stack.push(0);
        while let Some(h) = stack.pop() {
            let mut i = h;
            while i < n {
                head[i] = h;
                pos[i] = flat.len();
                flat.push(values[i]);
                let mut j = first[i];
                while j < n {
                    stack.push(j);
                    j = next[j];
                }
                i = heavy[i];
            }
        }
        Self {
            head,
            pos,
            ranges: Ranges::new(flat, method),
        }
    }
    fn piece(&self, a: usize, b: usize) -> Map {
        let (x, y) = (self.pos[a], self.pos[b]);
        if x <= y {
            self.ranges.get(x, y + 1).forward
        } else {
            self.ranges.get(y, x + 1).reverse
        }
    }
}

enum Storage {
    Walk(Vec<Map>),
    Indexed(Chains),
}

/// An immutable tree layout with mutable vertex maps.
pub struct Paths {
    parent: Vec<usize>,
    depth: Vec<usize>,
    store: Storage,
}

impl Paths {
    /// Return `None` for empty input, a length mismatch, a root other than
    /// `parent[0] = 0` or any non-root whose parent index is at least its own.
    #[must_use]
    pub fn new(parent: &[usize], values: &[Map], method: Method) -> Option<Self> {
        if values.len() != parent.len() || parent.first() != Some(&0) {
            return None;
        }
        let mut depth = vec![0; parent.len()];
        for (i, &p) in parent.iter().enumerate().skip(1) {
            if p >= i {
                return None;
            }
            depth[i] = depth[p] + 1;
        }
        let store = match method {
            Method::Walk => Storage::Walk(values.to_vec()),
            _ => Storage::Indexed(Chains::build(parent, values, method)),
        };
        Some(Self {
            parent: parent.to_vec(),
            depth,
            store,
        })
    }
    /// Replace a single vertex value.
    /// # Panics
    /// Panics for an out-of-range index.
    pub fn set(&mut self, i: usize, m: Map) {
        match &mut self.store {
            Storage::Walk(values) => values[i] = m,
            Storage::Indexed(c) => c.ranges.set(c.pos[i], m),
        }
    }
    /// Compose the unique path from u to v, including both vertices.
    /// # Panics
    /// Panics for an out-of-range index.
    #[must_use]
    pub fn query(&self, mut u: usize, mut v: usize) -> Map {
        let (mut prefix, mut suffix) = (Map::ID, Map::ID);
        let middle = match &self.store {
            Storage::Walk(values) => {
                while u != v {
                    if self.depth[u] >= self.depth[v] {
                        prefix = prefix.then(values[u]);
                        u = self.parent[u];
                    } else {
                        suffix = values[v].then(suffix);
                        v = self.parent[v];
                    }
                }
                values[u]
            }
            Storage::Indexed(chains) => {
                while chains.head[u] != chains.head[v] {
                    let (a, b) = (chains.head[u], chains.head[v]);
                    if self.depth[a] >= self.depth[b] {
                        prefix = prefix.then(chains.piece(u, a));
                        u = self.parent[a];
                    } else {
                        suffix = chains.piece(b, v).then(suffix);
                        v = self.parent[b];
                    }
                }
                chains.piece(u, v)
            }
        };
        prefix.then(middle).then(suffix)
    }
    /// Retained vector buffer capacity in bytes. Excludes allocator overhead.
    #[must_use]
    pub fn bytes(&self) -> usize {
        fn bytes<T>(v: &Vec<T>) -> usize {
            v.capacity() * size_of::<T>()
        }
        bytes(&self.parent)
            + bytes(&self.depth)
            + match &self.store {
                Storage::Walk(v) => bytes(v),
                Storage::Indexed(c) => {
                    bytes(&c.head)
                        + bytes(&c.pos)
                        + match &c.ranges {
                            Ranges::Blocks { values, group } => bytes(values) + bytes(group),
                            Ranges::Tree(nodes) => bytes(nodes),
                        }
                }
            }
    }
}

/// Independent check for valid input. Visit the undirected graph from the
/// source and evaluate the maps at 0 and 1 using widened arithmetic.
pub struct Oracle {
    neighbors: Vec<Vec<usize>>,
    values: Vec<Map>,
}
impl Oracle {
    /// Build from a valid parent array and one map per vertex.
    /// # Panics
    /// Panics for an out-of-range parent.
    #[must_use]
    pub fn new(parent: &[usize], values: &[Map]) -> Self {
        let mut neighbors = vec![vec![]; parent.len()];
        for (i, &p) in parent.iter().enumerate().skip(1) {
            neighbors[p].push(i);
            neighbors[i].push(p);
        }
        Self {
            neighbors,
            values: values.to_vec(),
        }
    }
    /// Set a vertex map. Requires a valid index.
    pub fn set(&mut self, i: usize, m: Map) {
        self.values[i] = m;
    }
    /// Return the composed map and number of path vertices for valid endpoints.
    /// # Panics
    /// Panics for an invalid or unreachable endpoint.
    #[must_use]
    pub fn query(&self, u: usize, v: usize) -> (Map, usize) {
        fn apply(Map(a, b): Map, x: u32) -> u32 {
            let z = (u64::from(a) * u64::from(x) + u64::from(b)) % (1_u64 << 32);
            u32::try_from(z).unwrap()
        }
        let mut todo = vec![(u, usize::MAX, 0, 1, 1)];
        while let Some((i, prev, x, y, k)) = todo.pop() {
            let zero = apply(self.values[i], x);
            let one = apply(self.values[i], y);
            if i == v {
                return (Map(one.wrapping_sub(zero), zero), k);
            }
            for &j in &self.neighbors[i] {
                if j != prev {
                    todo.push((j, i, zero, one, k + 1));
                }
            }
        }
        panic!("endpoints must be connected")
    }
}
