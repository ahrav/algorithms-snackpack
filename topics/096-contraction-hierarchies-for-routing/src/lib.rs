//! Exact travel times and original road IDs on a static directed network.
//! The input slice gives each road its immutable zero-based ID.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Origin, destination and nonnegative minutes. Parallel roads are distinct.
pub type Road = (usize, usize, u32);

/// A minimum-cost walk. Zero-cost ties need no canonical ordering.
#[derive(Debug, PartialEq, Eq)]
pub struct Route {
    /// Sum of the original road costs.
    pub cost: u64,
    /// Input indices in travel order.
    pub roads: Vec<usize>,
    /// Outgoing or reverse adjacency entries examined in the query.
    pub scans: usize,
}

#[derive(Clone, Copy)]
struct Edge {
    from: usize,
    to: usize,
    cost: u64,
    children: Option<(usize, usize)>,
}

type Lists = Vec<Vec<usize>>;
const INF: u64 = u64::MAX;

struct Labels {
    dist: Vec<u64>,
    via: Vec<usize>,
    scans: usize,
}

/// Immutable adjacency lists. Plain search has no reverse lists.
pub struct Network {
    edges: Vec<Edge>,
    up: Lists,
    back: Lists,
    /// Number of two-edge candidates tested at construction.
    pub pairs: usize,
    /// Number of additional stored arcs.
    pub shortcuts: usize,
}

fn attach(edges: &mut Vec<Edge>, out: &mut Lists, inc: &mut Lists, e: Edge) {
    out[e.from].push(edges.len());
    if !inc.is_empty() {
        inc[e.to].push(edges.len());
    }
    edges.push(e);
}

// A single witness search can decide every exit for this predecessor.
// All insertions for this rank wait until every search has finished.
fn witness(
    edges: &[Edge],
    out: &Lists,
    rank: &[usize],
    excluded: usize,
    start: usize,
    limit: u64,
) -> Vec<u64> {
    let mut d = vec![INF; out.len()];
    d[start] = 0;
    let mut q = BinaryHeap::from([Reverse((0, start))]);
    while let Some(Reverse((cost, u))) = q.pop() {
        if cost != d[u] {
            continue;
        }
        for &id in &out[u] {
            let e = edges[id];
            if rank[e.to] <= rank[excluded] {
                continue;
            }
            let next = cost.saturating_add(e.cost);
            if next <= limit && next < d[e.to] {
                d[e.to] = next;
                q.push(Reverse((next, e.to)));
            }
        }
    }
    d
}

fn cheapest(ids: &[usize], edges: &[Edge], rank: &[usize], v: usize, entering: bool) -> Vec<usize> {
    let endpoint = |id: usize| {
        if entering {
            edges[id].from
        } else {
            edges[id].to
        }
    };
    let mut live: Vec<_> = ids
        .iter()
        .copied()
        .filter(|&id| rank[endpoint(id)] > rank[v])
        .collect();
    live.sort_unstable_by_key(|&id| (endpoint(id), edges[id].cost, id));
    live.dedup_by_key(|id| endpoint(*id));
    live
}

impl Network {
    /// Use ordinary target Dijkstra for `None`, or contract in the supplied order.
    /// The vertex bound keeps a simple route and sums of two such routes below INF.
    ///
    /// # Panics
    /// Requires valid endpoints, at most 2^30 vertices and a permutation for the order.
    #[must_use]
    pub fn new(n: usize, roads: &[Road], order: Option<&[usize]>) -> Self {
        assert!(n <= 1 << 30, "vertex bound");
        let mut g = Self {
            edges: Vec::with_capacity(roads.len()),
            up: vec![vec![]; n],
            back: if order.is_some() {
                vec![vec![]; n]
            } else {
                Vec::new()
            },
            pairs: 0,
            shortcuts: 0,
        };
        for &(from, to, w) in roads {
            assert!(from < n && to < n, "road endpoint");
            attach(
                &mut g.edges,
                &mut g.up,
                &mut g.back,
                Edge {
                    from,
                    to,
                    cost: w.into(),
                    children: None,
                },
            );
        }
        let Some(order) = order else { return g };
        assert_eq!(order.len(), n, "order length");
        let mut rank = vec![n; n];
        for (r, &v) in order.iter().enumerate() {
            assert!(v < n && rank[v] == n, "invalid rank");
            rank[v] = r;
        }
        for &v in order {
            g.contract(&rank, v);
        }
        for u in 0..n {
            g.up[u].retain(|&i| rank[g.edges[i].to] > rank[u]);
            g.back[u].retain(|&i| rank[g.edges[i].from] > rank[u]);
        }
        g.shortcuts = g.edges.len() - roads.len();
        g
    }

    fn contract(&mut self, rank: &[usize], v: usize) {
        let exits = cheapest(&self.up[v], &self.edges, rank, v, false);
        let Some(max_exit) = exits.iter().map(|&i| self.edges[i].cost).max() else {
            return;
        };
        let mut additions = vec![];
        for left in cheapest(&self.back[v], &self.edges, rank, v, true) {
            let a = self.edges[left];
            let d = witness(
                &self.edges,
                &self.up,
                rank,
                v,
                a.from,
                a.cost.saturating_add(max_exit),
            );
            for &right in &exits {
                let b = self.edges[right];
                let cost = a.cost.saturating_add(b.cost);
                self.pairs += 1;
                if d[b.to] > cost {
                    additions.push(Edge {
                        from: a.from,
                        to: b.to,
                        cost,
                        children: Some((left, right)),
                    });
                }
            }
        }
        for e in additions {
            attach(&mut self.edges, &mut self.up, &mut self.back, e);
        }
    }

    /// Reserved bytes for edge and adjacency buffers, excluding allocator metadata and query scratch.
    #[must_use]
    pub fn bytes(&self) -> usize {
        self.edges.capacity() * size_of::<Edge>()
            + [&self.up, &self.back]
                .iter()
                .map(|adj| {
                    adj.capacity() * size_of::<Vec<usize>>()
                        + adj
                            .iter()
                            .map(|row| row.capacity() * size_of::<usize>())
                            .sum::<usize>()
                })
                .sum::<usize>()
    }

    fn search(&self, start: usize, target: Option<usize>, reverse: bool) -> Labels {
        let adj = if reverse { &self.back } else { &self.up };
        let mut l = Labels {
            dist: vec![INF; adj.len()],
            via: vec![usize::MAX; adj.len()],
            scans: 0,
        };
        l.dist[start] = 0;
        let mut q = BinaryHeap::from([Reverse((0, start))]);
        while let Some(Reverse((cost, u))) = q.pop() {
            if cost != l.dist[u] {
                continue;
            }
            if Some(u) == target {
                break;
            }
            l.scans += adj[u].len();
            for &i in &adj[u] {
                let e = self.edges[i];
                let v = if reverse { e.from } else { e.to };
                let next = cost.saturating_add(e.cost);
                if next < l.dist[v] {
                    l.dist[v] = next;
                    l.via[v] = i;
                    q.push(Reverse((next, v)));
                }
            }
        }
        l
    }

    /// Return a cheapest route or `None` for an unreachable destination.
    ///
    /// # Panics
    /// Both junctions must exist.
    #[must_use]
    pub fn route(&self, source: usize, target: usize) -> Option<Route> {
        assert!(
            source < self.up.len() && target < self.up.len(),
            "query endpoint"
        );
        let plain = self.back.is_empty();
        let forward = self.search(source, plain.then_some(target), false);
        let mut scans = forward.scans;
        let mut stack = vec![];
        let (mut u, cost) = if plain {
            (target, forward.dist[target])
        } else {
            let backward = self.search(target, None, true);
            scans += backward.scans;
            let (best, peak) = forward
                .dist
                .iter()
                .zip(&backward.dist)
                .enumerate()
                .map(|(v, (&x, &y))| (x.saturating_add(y), v))
                .min()?;
            if best == INF {
                return None;
            }
            let mut v = peak;
            while v != target {
                let id = backward.via[v];
                stack.push(id);
                v = self.edges[id].to;
            }
            stack.reverse();
            (peak, best)
        };
        if cost == INF {
            return None;
        }
        while u != source {
            let id = forward.via[u];
            stack.push(id);
            u = self.edges[id].from;
        }
        let roads = if plain {
            stack.reverse();
            stack
        } else {
            let mut path = vec![];
            while let Some(i) = stack.pop() {
                if let Some((left, right)) = self.edges[i].children {
                    stack.push(right);
                    stack.push(left);
                } else {
                    path.push(i);
                }
            }
            path
        };
        Some(Route { cost, roads, scans })
    }
}

/// Independent Bellman-Ford relaxation over the unsorted input roads.
///
/// # Panics
/// Requires valid endpoints and source, with at most 2^30 vertices.
#[must_use]
pub fn oracle(n: usize, roads: &[Road], s: usize) -> Vec<Option<u64>> {
    assert!(s < n && n <= 1 << 30);
    let mut d = vec![None; n];
    d[s] = Some(0);
    for _ in 1..n {
        let mut changed = false;
        for &(a, b, w) in roads {
            if let Some(cost) = d[a] {
                let next = cost + u64::from(w);
                if d[b].is_none_or(|x| x > next) {
                    d[b] = Some(next);
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
    d
}

/// Check distance, every original road ID, continuity, final endpoint and sum.
///
/// # Panics
/// Fails on any mismatch. Pass a separately computed distance.
pub fn verify(
    roads: &[Road],
    source: usize,
    target: usize,
    want: Option<u64>,
    got: Option<&Route>,
) {
    assert_eq!(want, got.map(|r| r.cost));
    if let Some(r) = got {
        let mut at = source;
        let mut sum = 0_u64;
        for &id in &r.roads {
            let (u, v, w) = roads[id];
            assert_eq!(at, u);
            sum += u64::from(w);
            at = v;
        }
        assert_eq!((at, sum), (target, r.cost));
    }
}
