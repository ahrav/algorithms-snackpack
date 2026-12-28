//! Maximum flow from vertex zero to the last vertex of a directed multigraph.
//! Each solve starts empty and preserves input edge order.

/// Tail, head and nonnegative capacity of one directed edge.
pub type Edge = (usize, usize, u64);

/// Search strategy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    /// Augment one shortest residual path per search.
    EdmondsKarp,
    /// Block all shortest paths before relabeling.
    Dinic,
}

/// A feasible flow and a cut of equal capacity.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Solution {
    /// Net units delivered to the last vertex.
    pub value: u128,
    /// One flow per input edge, including zero-capacity edges and loops.
    pub flow: Vec<u64>,
    /// Vertices reachable from zero by positive residual capacity.
    pub side: Vec<bool>,
}

/// Structural input failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Error {
    /// Distinct terminals require at least two vertices.
    Terminals,
    /// First edge with an endpoint outside the declared vertex range.
    Endpoint(usize),
}

/// Work measured in a separate instrumented solve.
#[derive(Default, Debug, PartialEq, Eq)]
pub struct Work {
    /// Breadth-first searches, including the final failed search.
    pub searches: usize,
    /// Neighbor slots tested in searches and blocking traversals.
    pub probes: usize,
    /// Completed path updates.
    pub pushes: usize,
    /// Backward slots used in those updates.
    pub reversals: usize,
    /// Nonempty vector buffers requested, including the result.
    pub buffers: usize,
    /// Total requested payload bytes over all vector buffers.
    pub bytes: usize,
}

#[derive(Clone, Copy)]
struct Arc {
    to: usize,
    left: u64,
}

struct Network {
    adj: Vec<Vec<usize>>,
    arcs: Vec<Arc>,
    level: Vec<usize>,
    parent: Vec<usize>,
    queue: Vec<usize>,
    cursor: Vec<usize>,
}

const UNSEEN: usize = usize::MAX;
impl Network {
    fn new(n: usize, edges: &[Edge]) -> Result<Self, Error> {
        if n < 2 {
            return Err(Error::Terminals);
        }
        let mut degree = vec![0; n];
        for (i, &(a, b, _)) in edges.iter().enumerate() {
            if a >= n || b >= n {
                return Err(Error::Endpoint(i));
            }
            degree[a] += 1;
            degree[b] += 1;
        }
        let mut adj: Vec<Vec<usize>> = degree.iter().copied().map(Vec::with_capacity).collect();
        let mut arcs = Vec::with_capacity(2 * edges.len());
        for &(a, b, c) in edges {
            adj[a].push(arcs.len());
            arcs.push(Arc { to: b, left: c });
            adj[b].push(arcs.len());
            arcs.push(Arc { to: a, left: 0 });
        }
        Ok(Self {
            adj,
            arcs,
            level: vec![UNSEEN; n],
            parent: vec![0; n],
            queue: Vec::with_capacity(n),
            cursor: degree,
        })
    }

    fn search<const COUNT: bool>(&mut self, t: usize, single: bool, work: &mut Work) -> bool {
        if COUNT {
            work.searches += 1;
        }
        self.level.fill(UNSEEN);
        self.level[0] = 0;
        self.queue.clear();
        self.queue.push(0);
        let mut head = 0;
        while head < self.queue.len() {
            let a = self.queue[head];
            head += 1;
            if self.level[a] >= self.level[t] {
                break;
            }
            for &id in &self.adj[a] {
                if COUNT {
                    work.probes += 1;
                }
                let Arc { to, left } = self.arcs[id];
                if left > 0 && self.level[to] == UNSEEN {
                    self.level[to] = self.level[a] + 1;
                    self.parent[to] = id;
                    if single && to == t {
                        return true;
                    }
                    self.queue.push(to);
                }
            }
        }
        self.level[t] != UNSEEN
    }

    // Walk the current level graph iteratively. A failed child stays dead
    // until the next search because each new reverse arc goes down a level.
    fn next_path<const COUNT: bool>(&mut self, t: usize, work: &mut Work) -> bool {
        let mut a = 0;
        while a != t {
            if self.cursor[a] == self.adj[a].len() {
                if a == 0 {
                    return false;
                }
                a = self.arcs[self.parent[a] ^ 1].to;
                self.cursor[a] += 1;
            } else {
                let id = self.adj[a][self.cursor[a]];
                let Arc { to, left } = self.arcs[id];
                if COUNT {
                    work.probes += 1;
                }
                if left > 0
                    && self.level[to] == self.level[a] + 1
                    && self.level[to] <= self.level[t]
                {
                    self.parent[to] = id;
                    a = to;
                } else {
                    self.cursor[a] += 1;
                }
            }
        }
        true
    }

    fn augment<const COUNT: bool>(&mut self, t: usize, work: &mut Work) -> u128 {
        let mut delta = u64::MAX;
        let mut v = t;
        while v != 0 {
            let id = self.parent[v];
            delta = delta.min(self.arcs[id].left);
            v = self.arcs[id ^ 1].to;
        }
        v = t;
        while v != 0 {
            let id = self.parent[v];
            self.arcs[id].left -= delta;
            self.arcs[id ^ 1].left += delta;
            if COUNT {
                work.reversals += id & 1;
            }
            v = self.arcs[id ^ 1].to;
        }
        if COUNT {
            work.pushes += 1;
        }
        u128::from(delta)
    }
}

fn run<const COUNT: bool>(
    n: usize,
    edges: &[Edge],
    method: Method,
    work: &mut Work,
) -> Result<Solution, Error> {
    let mut graph = Network::new(n, edges)?;
    let t = n - 1;
    let mut value = 0;
    let single = method == Method::EdmondsKarp;
    while graph.search::<COUNT>(t, single, work) {
        if single {
            value += graph.augment::<COUNT>(t, work);
        } else {
            graph.cursor.fill(0);
            while graph.next_path::<COUNT>(t, work) {
                value += graph.augment::<COUNT>(t, work);
            }
        }
    }
    if COUNT {
        // Four vertex arrays, the outer adjacency vector and the output side.
        work.buffers = 6
            + graph.adj.iter().filter(|v| !v.is_empty()).count()
            + 2 * usize::from(!edges.is_empty());
        work.bytes = n * (4 * size_of::<usize>() + size_of::<Vec<usize>>() + size_of::<bool>())
            + edges.len() * (2 * size_of::<Arc>() + 2 * size_of::<usize>() + size_of::<u64>());
    }
    let mut flow = Vec::with_capacity(edges.len());
    flow.extend(graph.arcs.chunks_exact(2).map(|p| p[1].left));
    let mut side = Vec::with_capacity(n);
    side.extend(graph.level.iter().map(|&d| d != UNSEEN));
    Ok(Solution { value, flow, side })
}

/// Solve a resident graph. The input and all linear scratch buffers must fit in memory.
///
/// # Errors
/// Returns [`Error::Terminals`] or [`Error::Endpoint`] for invalid graphs.
///
/// ```
/// use topic_092::{solve, Method};
/// assert_eq!(solve(2, &[(0,1,4)], Method::Dinic).unwrap().value, 4);
/// ```
#[inline(never)]
pub fn solve(n: usize, edges: &[Edge], method: Method) -> Result<Solution, Error> {
    run::<false>(n, edges, method, &mut Work::default())
}

/// Return the same result and count work separately from timing.
///
/// # Errors
/// Returns the same structural errors as [`solve`].
#[inline(never)]
pub fn profile(n: usize, edges: &[Edge], method: Method) -> Result<(Solution, Work), Error> {
    let mut work = Work::default();
    let s = run::<true>(n, edges, method, &mut work)?;
    Ok((s, work))
}

/// Enumerate all directed source cuts for valid graphs with 2 to 20 vertices.
/// Invalid or larger inputs return `None`. Independent of the residual representation.
#[must_use]
pub fn minimum_cut(n: usize, edges: &[Edge]) -> Option<u128> {
    if !(2..=20).contains(&n) || edges.iter().any(|&(a, b, _)| a >= n || b >= n) {
        return None;
    }
    (1usize..1 << (n - 1))
        .step_by(2)
        .map(|mask| {
            edges
                .iter()
                .filter(|&&(a, b, _)| mask >> a & 1 == 1 && mask >> b & 1 == 0)
                .map(|&(_, _, capacity)| u128::from(capacity))
                .sum()
        })
        .min()
}

/// Independently check edge bounds, balances, cut equality and exact residual reachability.
/// Uses repeated full input scans and no solver state.
#[must_use]
pub fn verify(n: usize, edges: &[Edge], s: &Solution) -> bool {
    if n < 2 || s.side.len() != n || s.flow.len() != edges.len() {
        return false;
    }
    let mut incoming = vec![0u128; n];
    let mut outgoing = vec![0u128; n];
    let mut cut = 0;
    for (&(a, b, c), &f) in edges.iter().zip(&s.flow) {
        if a >= n || b >= n || f > c {
            return false;
        }
        incoming[b] += u128::from(f);
        outgoing[a] += u128::from(f);
        if s.side[a] && !s.side[b] {
            cut += u128::from(c);
        }
    }
    if cut != s.value
        || outgoing[0].checked_sub(incoming[0]) != Some(s.value)
        || incoming[n - 1].checked_sub(outgoing[n - 1]) != Some(s.value)
        || incoming[1..n - 1] != outgoing[1..n - 1]
    {
        return false;
    }
    let mut reached = vec![false; n];
    reached[0] = true;
    loop {
        let mut changed = false;
        for (&(a, b, c), &f) in edges.iter().zip(&s.flow) {
            if reached[a] && !reached[b] && f < c {
                reached[b] = true;
                changed = true;
            }
            if reached[b] && !reached[a] && f > 0 {
                reached[a] = true;
                changed = true;
            }
        }
        if !changed {
            return !reached[n - 1] && reached == s.side;
        }
    }
}
