# 092 Maximum flow and minimum cut

Send as much as possible from vertex 0 to vertex n−1. Each directed edge
has its own capacity. Every internal vertex sends exactly what it receives.

## Recover an earlier choice

Name the vertices s, A, B, X, Y and t in order. Every edge below has
capacity one. Each row gives the flow in input order.

| State | s→A | s→B | A→X | A→Y | B→X | X→t | Y→t | Value |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| First route | 1 | 0 | 1 | 0 | 0 | 1 | 0 | 1 |
| Change | 0 | +1 | −1 | +1 | +1 | 0 | +1 | +1 |
| Final | 1 | 1 | 0 | 1 | 1 | 1 | 1 | 2 |

After s→A→X→t, every shortest route is blocked. Search the remaining
legal changes. On an edge of capacity c carrying f, these are c−f
forward and f backward. This residual network admits s→B→X→A→Y→t.
The minimum available amount is one. X→A cancels A→X, so A serves Y
and B serves X. The pair for A→X changes from (0,1) to (1,0).
Each original edge owns two consecutive slots. Flipping the low bit
selects its partner, even with an independent X→A edge.

The final residual search reaches only s. A cut separates the source
from the sink. Every original edge leaving the reached set is full.
Every original edge entering it carries zero, since positive flow would
permit cancellation out of the set. Conservation equates net flow across
the cut with the delivered value. The outgoing capacities total two.
A feasible flow of two attains that upper bound.

Set A→Y capacity to zero. The first route now suffices. The residual
search reaches s, A, B and X. The cut charges A→Y at zero and X→t at one.

## Contract and cost

`solve` accepts a resident directed multigraph with u64 capacities.
It reports the first invalid edge index or rejects fewer than two vertices.
Loops and zero capacities are legal. Output includes one flow per edge in
input order, a u128 value and final residual reachability. On a 64-bit
host even summing the largest capacity once per addressable edge fits.
Inputs, outputs and scratch must fit memory. The solver starts empty.
Different legal flows can have equal values. Check a witness with `verify`.
It independently scans original edges to a fixed point.

- Edmonds-Karp uses breadth-first search to find one shortest augmenting
  path, then searches afresh. It can stop a successful search at first
  sink discovery. Repeated searches rescan shared edges.
- Dinic assigns distance levels and sends flow only to the next level.
  Its iterative walk skips exhausted edges and dead children until the
  next phase. Reverse updates go toward lower levels. Once all shortest
  paths are blocked, rebuild levels and reset cursors. A longer route
  can still improve the result.

For V vertices and E edges, both store O(V+E) data. A full search visits
at most V vertices and 2E slots, here 6 and 14. Each shortest augmentation
saturates an edge. Before that direction can saturate again it must be
used backward, raising its tail distance by at least two. This bounds
augmentations by O(VE). The usual connected-graph bound is O(VE²),
with scale 6×7² = 294. Dinic raises the sink distance after each blocking
flow. In a phase at most E pushes walk paths of length below V and cursors
skip at most 2E slots. Fewer than V successful phases give O(V²E),
with scale 6²×7 = 252. These scales describe growth, not instruction counts.
Both pay O(V) to reset labels even with isolated vertices.

## Choose and replay

Use `minimum_cut` for graphs of 2 to 20 vertices. It tries every choice
of internal vertices on the source side, 16 here, scanning all seven
edges each time. It checks the value independently. For sparse or dense
layers with many routes, start with Dinic. On one direct route among dead
ends, try Edmonds-Karp first. Measure small inputs in context.
See [decisions and ranges](measurements/README.md).

From the workspace root run

```sh
cargo test -p topic-092
cargo run --release -p topic-092 --example flow
cargo bench -p topic-092 --bench replay -- wide
```

Expect two units and one reversal, then one unit and zero reversals.
The bench command checks both solvers and a duplicate baseline. It prints
work counts. The [protocol](BENCHMARK.md) defines the separate timing run.

## Sources

[Ford and Fulkerson](https://doi.org/10.4153/CJM-1956-045-5) establish the
cut bound and equality. [Edmonds and Karp](https://web.eecs.umich.edu/~pettie/matching/Edmonds-Karp-network-flow.pdf)
analyze shortest augmentations. [Dinitz](https://www.mathnet.ru/eng/dan35701)
gives the layered algorithm. [AtCoder](https://github.com/atcoder/ac-library/blob/master/atcoder/maxflow.hpp)
shows reverse indices and recovering input flows.
