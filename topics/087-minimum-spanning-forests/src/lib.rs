//! Minimum spanning forests of static undirected multigraphs.
//! Edge IDs are zero-based positions. All choices break ties by smaller ID.
#![forbid(unsafe_code)]

/// Endpoints and signed cost of one undirected link.
pub type Edge = (usize, usize, i64);

/// Edge selection strategy.
#[derive(Clone, Copy, Debug)]
pub enum Method {
    /// Sort edge IDs once and merge components.
    Kruskal,
    /// Scan the best incoming edge of each outside vertex.
    Prim,
    /// Nominate one outgoing edge per component in each round.
    Boruvka,
}

/// All three solvers in baseline-first order.
pub const METHODS: [Method; 3] = [Method::Kruskal, Method::Prim, Method::Boruvka];

struct Sets {
    parent: Vec<usize>,
    size: Vec<usize>,
}

impl Sets {
    fn new(n: usize) -> Self {
        Self {
            parent: (0..n).collect(),
            size: vec![1; n],
        }
    }

    fn root(&mut self, mut v: usize) -> usize {
        while self.parent[v] != v {
            self.parent[v] = self.parent[self.parent[v]];
            v = self.parent[v];
        }
        v
    }

    fn join(&mut self, a: usize, b: usize) -> bool {
        let (mut x, mut y) = (self.root(a), self.root(b));
        if x == y {
            return false;
        }
        if self.size[x] < self.size[y] {
            std::mem::swap(&mut x, &mut y);
        }
        self.parent[y] = x;
        self.size[x] += self.size[y];
        true
    }
}

fn kruskal(n: usize, edges: &[Edge], out: &mut Vec<usize>) {
    let mut sets = Sets::new(n);
    let mut order: Vec<_> = (0..edges.len()).collect();
    order.sort_unstable_by_key(|&id| (edges[id].2, id));
    for id in order {
        let (a, b, _) = edges[id];
        if sets.join(a, b) {
            out.push(id);
            if out.len() + 1 == n {
                break;
            }
        }
    }
}

fn prim(n: usize, edges: &[Edge], out: &mut Vec<usize>) {
    let mut adj = vec![Vec::new(); n];
    for (id, &(a, b, w)) in edges.iter().enumerate() {
        adj[a].push((b, w, id));
        adj[b].push((a, w, id));
    }
    let mut used = vec![false; n];
    // The sentinel ID exceeds every real ID, even at maximum weight.
    let absent = (i64::MAX, usize::MAX);
    let mut best = vec![absent; n];
    for _ in 0..n {
        let Some(v) = (0..n).filter(|&v| !used[v]).min_by_key(|&v| best[v]) else {
            break;
        };
        if best[v] != absent {
            out.push(best[v].1);
        }
        used[v] = true;
        for &(u, w, id) in &adj[v] {
            if !used[u] {
                best[u] = best[u].min((w, id));
            }
        }
    }
}

fn boruvka(n: usize, edges: &[Edge], out: &mut Vec<usize>) {
    let mut sets = Sets::new(n);
    let mut best = vec![None; n];
    while out.len() + 1 < n {
        best.fill(None);
        for (id, &(a, b, w)) in edges.iter().enumerate() {
            let (x, y) = (sets.root(a), sets.root(b));
            if x != y {
                for r in [x, y] {
                    if best[r].is_none_or(|old| (w, id) < old) {
                        best[r] = Some((w, id));
                    }
                }
            }
        }
        let before = out.len();
        for &(_, id) in best.iter().flatten() {
            let (a, b, _) = edges[id];
            if sets.join(a, b) {
                out.push(id);
            }
        }
        if before == out.len() {
            break;
        }
    }
}

/// Return selected IDs in acceptance order. The vertex count includes isolates.
///
/// # Errors
/// Return the first edge ID whose endpoint lies outside 0..n.
pub fn forest(n: usize, edges: &[Edge], method: Method) -> Result<Vec<usize>, usize> {
    if let Some(id) = edges.iter().position(|&(a, b, _)| a >= n || b >= n) {
        return Err(id);
    }
    let mut out = Vec::with_capacity(edges.len().min(n.saturating_sub(1)));
    match method {
        Method::Kruskal => kruskal(n, edges, &mut out),
        Method::Prim => prim(n, edges, &mut out),
        Method::Boruvka => boruvka(n, edges, &mut out),
    }
    Ok(out)
}

/// Check membership, acyclicity, spanning and path maxima independently.
/// Accept any minimum forest. Return its widened cost, or None on failure.
/// Each traversal computes all path maxima from one source.
#[must_use]
pub fn certify(n: usize, edges: &[Edge], ids: &[usize]) -> Option<i128> {
    let mut tree = vec![Vec::new(); n];
    let mut queries = vec![Vec::new(); n];
    for &(a, b, w) in edges {
        if a >= n || b >= n {
            return None;
        }
        queries[a].push((b, w));
    }
    let mut total = 0_i128;
    for &id in ids {
        let &(a, b, w) = edges.get(id)?;
        tree[a].push((b, w));
        tree[b].push((a, w));
        total += i128::from(w);
    }
    let mut high = vec![None; n];
    let mut stack = Vec::new();
    for (source, incident) in queries.iter().enumerate() {
        high.fill(None);
        high[source] = Some(i64::MIN);
        stack.push((source, n, i64::MIN));
        while let Some((u, parent, peak)) = stack.pop() {
            for &(v, w) in &tree[u] {
                if v == parent {
                    continue;
                }
                let next = peak.max(w);
                if high[v].replace(next).is_some() {
                    return None;
                }
                stack.push((v, u, next));
            }
        }
        for &(v, w) in incident {
            if high[v]? > w {
                return None;
            }
        }
    }
    Some(total)
}

/// Exhaustive reference for up to 16 edges. Recompute partitions by
/// relabeling entire classes. Return None for invalid or oversized inputs.
#[must_use]
pub fn exhaustive(n: usize, edges: &[Edge]) -> Option<i128> {
    if edges.len() > 16 || edges.iter().any(|e| e.0.max(e.1) >= n) {
        return None;
    }
    let mut best = None;
    for mask in 0..(1_u32 << edges.len()) {
        let mut color: Vec<_> = (0..n).collect();
        let mut sum = 0_i128;
        let mut cycle = false;
        for (i, &(a, b, w)) in edges.iter().enumerate() {
            if mask & (1 << i) == 0 {
                continue;
            }
            let (x, y) = (color[a], color[b]);
            if x == y {
                cycle = true;
                break;
            }
            for c in &mut color {
                if *c == y {
                    *c = x;
                }
            }
            sum += i128::from(w);
        }
        if !cycle
            && edges.iter().all(|&(a, b, _)| color[a] == color[b])
            && best.is_none_or(|old| sum < old)
        {
            best = Some(sum);
        }
    }
    best
}
