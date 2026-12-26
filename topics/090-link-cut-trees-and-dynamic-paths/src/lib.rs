//! Ordered vertex functions on an undirected forest with online edge edits.
//! All endpoints must index the original slice. An invalid index panics.

use std::collections::VecDeque;

const NIL: usize = usize::MAX;

/// Multiply by the first field, then add the second, modulo 2^32.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct Map(pub u32, pub u32);
impl Map {
    /// Apply this map to one input.
    #[must_use]
    pub fn apply(self, x: u32) -> u32 {
        self.0.wrapping_mul(x).wrapping_add(self.1)
    }
    fn then(self, next: Self) -> Self {
        Self(next.0.wrapping_mul(self.0), next.apply(self.1))
    }
}

/// Choose an implementation with the same public contract.
#[derive(Clone, Copy, Debug)]
pub enum Method {
    /// Depth-first search carrying prefix functions.
    Walk,
    /// Reverse a parent chain before walking.
    Parents,
    /// Splay preferred paths with deferred reversal.
    LinkCut,
}

/// A change or an inclusive vertex query.
#[derive(Debug, Clone, Copy)]
pub enum Op {
    /// Add a single edge between different components.
    Link(usize, usize),
    /// Remove this exact undirected edge.
    Cut(usize, usize),
    /// Apply vertices from the first endpoint to the second.
    Path(usize, usize),
}

/// The full observable result of an operation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reply {
    /// True exactly when the edge set changed.
    Edited(bool),
    /// The ordered function, or None for separate components.
    Value(Option<Map>),
}

struct Node {
    child: [usize; 2],
    up: usize,
    own: Map,
    summary: [Map; 2],
    reversed: bool,
}
struct Paths {
    nodes: Vec<Node>,
    ancestors: Vec<usize>,
}
impl Paths {
    // A nonreciprocal up pointer links whole paths. Never rotate through it.
    fn side(&self, x: usize) -> Option<usize> {
        self.nodes
            .get(self.nodes[x].up)?
            .child
            .iter()
            .position(|&y| y == x)
    }
    fn pull(&mut self, x: usize) {
        let node = &self.nodes[x];
        let get =
            |child: usize, dir: usize| self.nodes.get(child).map_or(Map(1, 0), |v| v.summary[dir]);
        let [left, right] = node.child;
        let f = get(left, 0).then(node.own).then(get(right, 0));
        let b = get(right, 1).then(node.own).then(get(left, 1));
        self.nodes[x].summary = [f, b];
    }
    fn flip(&mut self, x: usize) {
        if let Some(v) = self.nodes.get_mut(x) {
            v.child.swap(0, 1);
            v.summary.swap(0, 1);
            v.reversed ^= true;
        }
    }
    fn push(&mut self, x: usize) {
        if self.nodes[x].reversed {
            self.nodes[x].reversed = false;
            for v in self.nodes[x].child {
                self.flip(v);
            }
        }
    }
    fn rotate(&mut self, x: usize) {
        let p = self.nodes[x].up;
        let g = self.nodes[p].up;
        let side = self.side(x).unwrap();
        if let Some(d) = self.side(p) {
            self.nodes[g].child[d] = x;
        }
        self.nodes[x].up = g;
        let inner = self.nodes[x].child[1 - side];
        self.nodes[p].child[side] = inner;
        if inner != NIL {
            self.nodes[inner].up = p;
        }
        self.nodes[x].child[1 - side] = p;
        self.nodes[p].up = x;
        self.pull(p);
        self.pull(x);
    }
    fn splay(&mut self, x: usize) {
        let mut v = x;
        self.ancestors.push(v);
        while self.side(v).is_some() {
            v = self.nodes[v].up;
            self.ancestors.push(v);
        }
        while let Some(i) = self.ancestors.pop() {
            self.push(i);
        }
        while let Some(a) = self.side(x) {
            let p = self.nodes[x].up;
            if let Some(b) = self.side(p) {
                self.rotate(if a == b { p } else { x });
            }
            self.rotate(x);
        }
    }
    fn access(&mut self, x: usize) {
        let mut suffix = NIL;
        let mut v = x;
        while v != NIL {
            self.splay(v);
            // The old right child keeps its path parent. The new suffix
            // already points up to v, which now reciprocates that link.
            self.nodes[v].child[1] = suffix;
            self.pull(v);
            suffix = v;
            v = self.nodes[v].up;
        }
        self.splay(x);
    }
    fn expose(&mut self, u: usize, v: usize) -> bool {
        self.access(u);
        self.flip(u);
        self.access(v);
        // In another component u remains an auxiliary root with no parent.
        // In the same one v is the auxiliary root of the entire path.
        u == v || self.nodes[u].up != NIL
    }
    fn step(&mut self, op: Op) -> Reply {
        match op {
            Op::Link(u, v) => {
                let ok = !self.expose(u, v);
                if ok {
                    self.nodes[u].up = v;
                }
                Reply::Edited(ok)
            }
            Op::Cut(u, v) => {
                let mut ok = self.expose(u, v) && self.nodes[v].child[0] == u;
                if ok {
                    self.push(u);
                    ok = self.nodes[u].child[1] == NIL;
                    if ok {
                        self.nodes[v].child[0] = NIL;
                        self.nodes[u].up = NIL;
                        self.pull(v);
                    }
                }
                Reply::Edited(ok)
            }
            Op::Path(u, v) => Reply::Value(self.expose(u, v).then_some(self.nodes[v].summary[0])),
        }
    }
}

struct Parents {
    up: Vec<usize>,
    maps: Vec<Map>,
}
impl Parents {
    fn reroot(&mut self, mut x: usize) {
        let mut prev = NIL;
        while x != NIL {
            let p = self.up[x];
            self.up[x] = prev;
            prev = x;
            x = p;
        }
    }
    fn step(&mut self, op: Op) -> Reply {
        match op {
            Op::Link(u, mut v) => {
                self.reroot(u);
                let target = v;
                while self.up[v] != NIL {
                    v = self.up[v];
                }
                if u != v {
                    self.up[u] = target;
                }
                Reply::Edited(u != v)
            }
            Op::Cut(u, v) => {
                if self.up[u] == v {
                    self.up[u] = NIL;
                } else if self.up[v] == u {
                    self.up[v] = NIL;
                } else {
                    return Reply::Edited(false);
                }
                Reply::Edited(true)
            }
            Op::Path(mut u, v) => {
                self.reroot(v);
                let mut value = Map(1, 0);
                while u != NIL {
                    value = value.then(self.maps[u]);
                    if u == v {
                        return Reply::Value(Some(value));
                    }
                    u = self.up[u];
                }
                Reply::Value(None)
            }
        }
    }
}
struct Walk {
    adj: Vec<Vec<usize>>,
    maps: Vec<Map>,
    stack: Vec<(usize, usize, Map)>,
}
impl Walk {
    fn path(&mut self, u: usize, v: usize) -> Option<Map> {
        self.stack.clear();
        self.stack.push((u, NIL, Map(1, 0)));
        while let Some((i, prev, prefix)) = self.stack.pop() {
            let value = prefix.then(self.maps[i]);
            if i == v {
                return Some(value);
            }
            for &j in &self.adj[i] {
                if j != prev {
                    self.stack.push((j, i, value));
                }
            }
        }
        None
    }
    fn step(&mut self, op: Op) -> Reply {
        match op {
            Op::Path(u, v) => Reply::Value(self.path(u, v)),
            Op::Link(u, v) => {
                let ok = self.path(u, v).is_none();
                if ok {
                    self.adj[u].push(v);
                    self.adj[v].push(u);
                }
                Reply::Edited(ok)
            }
            Op::Cut(u, v) => {
                let Some(i) = self.adj[u].iter().position(|&x| x == v) else {
                    return Reply::Edited(false);
                };
                self.adj[u].swap_remove(i);
                let j = self.adj[v].iter().position(|&x| x == u).unwrap();
                self.adj[v].swap_remove(j);
                Reply::Edited(true)
            }
        }
    }
}
enum Storage {
    Walk(Walk),
    Parents(Parents),
    LinkCut(Paths),
}
/// Online forest with fixed vertex labels.
pub struct Forest(Storage);
impl Forest {
    /// Start with one isolated vertex per entry.
    #[must_use]
    pub fn new(maps: &[Map], method: Method) -> Self {
        let n = maps.len();
        Self(match method {
            Method::Walk => Storage::Walk(Walk {
                adj: vec![vec![]; n],
                maps: maps.to_vec(),
                stack: vec![],
            }),
            Method::Parents => Storage::Parents(Parents {
                up: vec![NIL; n],
                maps: maps.to_vec(),
            }),
            Method::LinkCut => Storage::LinkCut(Paths {
                nodes: maps
                    .iter()
                    .map(|&own| Node {
                        child: [NIL; 2],
                        up: NIL,
                        own,
                        summary: [own; 2],
                        reversed: false,
                    })
                    .collect(),
                ancestors: vec![],
            }),
        })
    }
    /// Apply an operation. Rejections preserve all logical paths.
    ///
    /// # Panics
    /// Panics when an endpoint is outside the original slice.
    pub fn step(&mut self, op: Op) -> Reply {
        let (u, v) = match op {
            Op::Link(u, v) | Op::Cut(u, v) | Op::Path(u, v) => (u, v),
        };
        let n = match &self.0 {
            Storage::Walk(w) => w.maps.len(),
            Storage::Parents(p) => p.maps.len(),
            Storage::LinkCut(l) => l.nodes.len(),
        };
        assert!(u < n && v < n);
        match &mut self.0 {
            Storage::Walk(w) => w.step(op),
            Storage::Parents(p) => p.step(op),
            Storage::LinkCut(l) => l.step(op),
        }
    }
    /// Retained vector capacity in bytes, excluding allocator metadata and inline fields.
    #[must_use]
    pub fn bytes(&self) -> usize {
        fn heap<T>(v: &Vec<T>) -> usize {
            v.capacity() * size_of::<T>()
        }
        match &self.0 {
            Storage::Walk(w) => {
                heap(&w.stack)
                    + heap(&w.maps)
                    + heap(&w.adj)
                    + w.adj.iter().map(heap).sum::<usize>()
            }
            Storage::Parents(p) => heap(&p.up) + heap(&p.maps),
            Storage::LinkCut(l) => heap(&l.nodes) + heap(&l.ancestors),
        }
    }
}

/// Breadth-first oracle. Reconstruct the path and apply each label to 0 and 1.
/// Those two evaluations determine both coefficients even with wrapping.
pub struct Oracle {
    edges: Vec<Vec<usize>>,
    labels: Vec<Map>,
}
impl Oracle {
    /// Create the reference graph.
    #[must_use]
    pub fn new(labels: &[Map]) -> Self {
        Self {
            edges: vec![Vec::new(); labels.len()],
            labels: labels.to_vec(),
        }
    }
    fn path(&self, u: usize, v: usize) -> Option<Map> {
        let mut parent = vec![NIL; self.edges.len()];
        parent[u] = u;
        let mut queue = VecDeque::from([u]);
        while let Some(x) = queue.pop_front() {
            if x == v {
                break;
            }
            for &i in &self.edges[x] {
                if parent[i] == NIL {
                    parent[i] = x;
                    queue.push_back(i);
                }
            }
        }
        if parent[v] == NIL {
            return None;
        }
        let mut route = vec![v];
        let mut x = v;
        while x != u {
            x = parent[x];
            route.push(x);
        }
        let eval = |input| {
            route.iter().rev().fold(input, |n: u32, &i| {
                let Map(scale, offset) = self.labels[i];
                n.wrapping_mul(scale).wrapping_add(offset)
            })
        };
        let zero = eval(0);
        Some(Map(eval(1).wrapping_sub(zero), zero))
    }
    /// Return the reference outcome for valid indices.
    pub fn step(&mut self, op: Op) -> Reply {
        match op {
            Op::Path(u, v) => Reply::Value(self.path(u, v)),
            Op::Link(u, v) => {
                if self.path(u, v).is_some() {
                    return Reply::Edited(false);
                }
                self.edges[v].push(u);
                self.edges[u].push(v);
                Reply::Edited(true)
            }
            Op::Cut(u, v) => {
                let was = self.edges[u].contains(&v);
                self.edges[u].retain(|&x| x != v);
                self.edges[v].retain(|&x| x != u);
                Reply::Edited(was)
            }
        }
    }
}
