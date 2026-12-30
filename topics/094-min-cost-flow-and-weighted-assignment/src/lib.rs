//! Exact, square assignment and nonnegative input cost flow.
//! A missing cell forbids the pair. Ties allow any minimizer.
//!
//! ```
//! let table = vec![vec![Some(1), Some(3)], vec![Some(2), Some(10)]];
//! let a = topic_094::hungarian(&table).unwrap();
//! assert_eq!(a.jobs, [1, 0]);
//! assert!(topic_094::valid_assignment(&table, &a));
//! ```
use std::{cmp::Reverse, collections::BinaryHeap};

/// A row for each worker and a column for each job.
pub type Row = Vec<Option<u32>>;

/// Contract errors and infeasibility are distinct.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    /// Ragged, oversized or invalid endpoints.
    Input,
    /// The reference model accepts at most nine rows.
    Budget,
    /// The required volume cannot be delivered.
    Infeasible,
}

/// A complete selection and its original cost.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    /// Zero-based job per worker.
    pub jobs: Vec<usize>,
    /// Total before reweighting.
    pub cost: i128,
    /// Row and column labels, present on the Hungarian result.
    pub labels: Option<(Vec<i64>, Vec<i64>)>,
    /// Cell inspections or residual records scanned, including blocked ones.
    pub scans: u64,
}

fn square(c: &[Row]) -> Result<usize, Error> {
    let n = c.len();
    if n > 32_766 || c.iter().any(|r| r.len() != n) {
        return Err(Error::Input);
    }
    Ok(n)
}

/// Enumerate every eligible permutation independently.
///
/// # Errors
/// Rejects malformed matrices, more than nine rows and infeasible requests.
pub fn enumerate(c: &[Row]) -> Result<Plan, Error> {
    fn visit(c: &[Row], order: &mut [usize], i: usize, sum: i128, best: &mut Plan) {
        if i == order.len() {
            if sum < best.cost {
                best.cost = sum;
                best.jobs.copy_from_slice(order);
            }
            return;
        }
        for j in i..order.len() {
            best.scans += 1;
            if let Some(w) = c[i][order[j]] {
                order.swap(i, j);
                visit(c, order, i + 1, sum + i128::from(w), best);
                order.swap(i, j);
            }
        }
    }
    let n = square(c)?;
    if n > 9 {
        return Err(Error::Budget);
    }
    let mut best = Plan {
        jobs: vec![0; n],
        cost: i128::MAX,
        labels: None,
        scans: 0,
    };
    visit(c, &mut (0..n).collect::<Vec<_>>(), 0, 0, &mut best);
    if best.cost == i128::MAX {
        Err(Error::Infeasible)
    } else {
        Ok(best)
    }
}

/// Grow one tight alternating tree at a time. Column zero tracks its root.
///
/// # Errors
/// Rejects malformed inputs or a tree with no eligible exit.
pub fn hungarian(c: &[Row]) -> Result<Plan, Error> {
    let n = square(c)?;
    let mut u = vec![0i64; n];
    let mut v = vec![0i64; n];
    let mut owner = vec![n; n + 1];
    let mut parent = vec![0; n + 1];
    let mut seen = vec![false; n + 1];
    let mut slack = vec![i64::MAX; n + 1];
    let mut scans = 0;
    for root in 0..n {
        owner[0] = root;
        seen.fill(false);
        slack.fill(i64::MAX);
        let mut col = 0;
        loop {
            seen[col] = true;
            let row = owner[col];
            let mut delta = i64::MAX;
            let mut next = 0;
            for j in 1..=n {
                if seen[j] {
                    continue;
                }
                scans += 1;
                if let Some(w) = c[row][j - 1] {
                    let gap = i64::from(w) - u[row] - v[j - 1];
                    if gap < slack[j] {
                        slack[j] = gap;
                        parent[j] = col;
                    }
                }
                // An earlier row can still provide the cheapest exit.
                if slack[j] < delta {
                    delta = slack[j];
                    next = j;
                }
            }
            if next == 0 {
                return Err(Error::Infeasible);
            }
            for j in 0..=n {
                if seen[j] {
                    u[owner[j]] += delta;
                    if j > 0 {
                        v[j - 1] -= delta;
                    }
                } else if slack[j] != i64::MAX {
                    slack[j] -= delta;
                }
            }
            col = next;
            if owner[col] == n {
                break;
            }
        }
        while col != 0 {
            owner[col] = owner[parent[col]];
            col = parent[col];
        }
    }
    let mut jobs = vec![0; n];
    for j in 1..=n {
        jobs[owner[j]] = j - 1;
    }
    let cost = u.iter().chain(&v).copied().map(i128::from).sum();
    Ok(Plan {
        jobs,
        cost,
        labels: Some((u, v)),
        scans,
    })
}

/// Check feasibility and total. If labels are supplied, also prove minimality.
#[must_use]
pub fn valid_assignment(c: &[Row], a: &Plan) -> bool {
    let Ok(n) = square(c) else { return false };
    if a.jobs.len() != n {
        return false;
    }
    let mut seen = vec![false; n];
    let mut cost = 0;
    for (row, &j) in c.iter().zip(&a.jobs) {
        let Some(&Some(w)) = row.get(j) else {
            return false;
        };
        if seen[j] {
            return false;
        }
        seen[j] = true;
        cost += i128::from(w);
    }
    if cost != a.cost {
        return false;
    }
    if let Some((u, v)) = &a.labels {
        if u.len() != n
            || v.len() != n
            || u.iter().chain(v).copied().map(i128::from).sum::<i128>() != cost
        {
            return false;
        }
        for (row, &x) in c.iter().zip(u) {
            for (&w, &y) in row.iter().zip(v) {
                if w.is_some_and(|k| i128::from(x) + i128::from(y) > i128::from(k)) {
                    return false;
                }
            }
        }
    }
    true
}

/// Directed input edge. Parallel and opposite edges have independent identities.
#[derive(Clone, Copy, Debug)]
pub struct Arc {
    /// Tail.
    pub from: usize,
    /// Head.
    pub to: usize,
    /// Integral upper bound.
    pub cap: u32,
    /// Cost of one unit.
    pub price: u32,
}

/// Flow witness. The source is node zero and the sink is the last node.
#[derive(Clone, Debug)]
pub struct Flow {
    /// Amount on each original arc.
    pub sent: Vec<u32>,
    /// Original objective.
    pub cost: i128,
    /// Potential per node.
    pub potential: Vec<i64>,
    /// Residual records examined.
    pub scans: u64,
}

struct Edge {
    to: usize,
    next: usize,
    cap: u32,
    price: i64,
}
const END: usize = usize::MAX;

fn legal(n: usize, arcs: &[Arc]) -> bool {
    (2..=65534).contains(&n)
        && arcs.len() <= 1_100_000_000
        && arcs.iter().all(|a| a.from < n && a.to < n)
}

/// Send exactly `need` units by successive shortest paths on reduced costs.
///
/// # Errors
/// Rejects invalid networks and unreachable remaining demand.
pub fn flow(n: usize, arcs: &[Arc], mut need: u32) -> Result<Flow, Error> {
    if !legal(n, arcs) {
        return Err(Error::Input);
    }
    let sink = n - 1;
    let mut first_edge = vec![END; n];
    let mut edges = Vec::with_capacity(2 * arcs.len());
    for &Arc {
        from,
        to,
        cap,
        price,
    } in arcs
    {
        for (s, t, q, w) in [
            (from, to, cap, i64::from(price)),
            (to, from, 0, -i64::from(price)),
        ] {
            edges.push(Edge {
                to: t,
                next: first_edge[s],
                cap: q,
                price: w,
            });
            first_edge[s] = edges.len() - 1;
        }
    }
    let mut p = vec![0i64; n];
    let mut dist = vec![i64::MAX; n];
    let mut prev = vec![END; n];
    let mut heap = BinaryHeap::with_capacity(2 * arcs.len() + 1);
    let mut scans = 0;
    while need > 0 {
        dist.fill(i64::MAX);
        dist[0] = 0;
        heap.clear();
        heap.push(Reverse((0, 0usize)));
        while let Some(Reverse((du, u))) = heap.pop() {
            if du != dist[u] {
                continue;
            }
            if u == sink {
                break;
            }
            let mut id = first_edge[u];
            while id != END {
                scans += 1;
                let e = &edges[id];
                if e.cap > 0 {
                    let alt = du + e.price + p[u] - p[e.to];
                    if alt < dist[e.to] {
                        dist[e.to] = alt;
                        prev[e.to] = id;
                        heap.push(Reverse((alt, e.to)));
                    }
                }
                id = e.next;
            }
        }
        if dist[sink] == i64::MAX {
            return Err(Error::Infeasible);
        }
        for (x, &d) in p.iter_mut().zip(&dist) {
            *x += d.min(dist[sink]);
        }
        let mut add = need;
        let mut v = sink;
        while v != 0 {
            let id = prev[v];
            add = add.min(edges[id].cap);
            v = edges[id ^ 1].to;
        }
        v = sink;
        while v != 0 {
            let id = prev[v];
            edges[id].cap -= add;
            edges[id ^ 1].cap += add;
            v = edges[id ^ 1].to;
        }
        need -= add;
    }
    let sent: Vec<_> = edges.iter().skip(1).step_by(2).map(|e| e.cap).collect();
    let cost = arcs
        .iter()
        .zip(&sent)
        .map(|(a, &x)| i128::from(a.price) * i128::from(x))
        .sum();
    Ok(Flow {
        sent,
        cost,
        potential: p,
        scans,
    })
}

/// Reconstruct both residual directions and check all balances and the objective.
#[must_use]
pub fn valid_flow(n: usize, arcs: &[Arc], need: u32, f: &Flow) -> bool {
    if !legal(n, arcs) || f.sent.len() != arcs.len() || f.potential.len() != n {
        return false;
    }
    let mut b = vec![0i128; n];
    b[0] = i128::from(need);
    b[n - 1] = -b[0];
    let mut cost = 0;
    for (a, &x) in arcs.iter().zip(&f.sent) {
        let r =
            i128::from(a.price) + i128::from(f.potential[a.from]) - i128::from(f.potential[a.to]);
        if x > a.cap || (x < a.cap && r < 0) || (x > 0 && r > 0) {
            return false;
        }
        b[a.from] -= i128::from(x);
        b[a.to] += i128::from(x);
        cost += i128::from(x) * i128::from(a.price);
    }
    b.iter().all(|&x| x == 0) && cost == f.cost
}

/// Transform the table and return the original network for independent checks.
///
/// # Errors
/// As for [flow] and [hungarian].
pub fn network(c: &[Row]) -> Result<(Vec<Arc>, Flow), Error> {
    let n = square(c)?;
    let m = c.iter().flatten().filter(|w| w.is_some()).count();
    let mut arcs = Vec::with_capacity(m + 2 * n);
    for (i, row) in c.iter().enumerate() {
        arcs.push(Arc {
            from: 0,
            to: i + 1,
            cap: 1,
            price: 0,
        });
        arcs.push(Arc {
            from: n + 1 + i,
            to: 2 * n + 1,
            cap: 1,
            price: 0,
        });
        for (j, &w) in row.iter().enumerate() {
            if let Some(price) = w {
                arcs.push(Arc {
                    from: i + 1,
                    to: n + 1 + j,
                    cap: 1,
                    price,
                });
            }
        }
    }
    let f = flow(
        2 * n + 2,
        &arcs,
        u32::try_from(n).map_err(|_| Error::Input)?,
    )?;
    Ok((arcs, f))
}

/// Return the pairs selected by [network].
///
/// # Errors
/// Propagates the network's errors.
pub fn via_flow(c: &[Row]) -> Result<Plan, Error> {
    let (arcs, f) = network(c)?;
    let n = c.len();
    let mut jobs = vec![n; n];
    for (a, x) in arcs.iter().zip(f.sent) {
        if a.from > 0 && a.from <= n && x == 1 {
            jobs[a.from - 1] = a.to - n - 1;
        }
    }
    Ok(Plan {
        jobs,
        cost: f.cost,
        labels: None,
        scans: f.scans,
    })
}
