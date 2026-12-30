# 094 Minimum-cost flow and weighted assignment

Assign every worker one distinct job at minimum total cost. A complete
assignment can still overpay.

| Worker | X | Y |
|---|---:|---:|
| A | 1 | 3 |
| B | 2 | 10 |

Keeping AX forces BY and costs 11. Starting with AX, send the next
unit through B, X, A and Y. Reverse XA cancels AX. Pay 2, credit 1
and pay 3. The change costs 4. The new total is 5.

## Run

```sh
cargo run -p topic-094 --example assign
cargo test -p topic-094
cargo bench -p topic-094 --bench replay -- 4 dense Hung 1024
```

As BY falls through 10, 4 and 3 the example prints best costs 5, 5
and 4. The original proof passes twice and then fails. The benchmark
prints cost, scans, first nanoseconds and total nanoseconds for the
requested repeats. Use the [paired runner](measurements/README.md)
for comparisons.

## Contracts

Supply a square matrix of optional unsigned 32-bit prices. None forbids
a pair. Zero rows cost zero. Accept any minimizer. At most 32,766 rows
fit the network convention. Input errors, insufficient capacity and
the nine-row reference budget have separate errors. Callers must budget
memory before allocation.

For general flow supply 2 to 65,534 nodes, at most 1,100,000,000 directed
arcs, unsigned 32-bit prices and capacities and an exact unsigned 32-bit
demand from zero to the last node. All other nodes balance. Parallel
and opposite edges keep separate identities. Totals and witness sums
use signed 128-bit arithmetic. Simple paths have fewer than 65,534
edges. Starting with nonnegative prices, the sink potential is the
current original shortest path cost. Each potential update is capped
by the sink increment, keeping node prices in signed 64-bit range.

## Compare and verify

- Enumerate eligible permutations. At most n factorial leaves and linear
  stack space for n workers. Two rows give two leaves.
- [Hungarian assignment](https://doi.org/10.1002/nav.3800020109) grows
  a tree of pairs where row plus column label equals price. For each
  unused column keep the least gap over **all** reached rows, even if
  the latest row lacks that edge. Raise reached row labels and lower
  reached column labels by the least finite gap. This keeps the tree
  tight and gives a new edge. A free column ends the search. No exit
  means the reached rows have too few neighboring columns. Each of n
  searches can scan n rows of n cells. Extra storage is linear.
- [Flow conversion](https://developers.google.com/optimization/flow/assignment_min_cost_flow)
  adds a source and sink, with a unit arc for each worker, allowed pair
  and job. For m allowed pairs there are E = m + 2n original arcs and
  V = 2n + 2 nodes, here 8 and 6. Conversion scans the matrix twice.
  [Successive shortest paths](https://web.eecs.umich.edu/~pettie/matching/Edmonds-Karp-network-flow.pdf)
  uses a heap with stale entries. Each search takes order V + E log(E+1)
  work and linear graph space. Each successful search sends at least
  one unit, so this bound repeats at most twice here. Large integral
  demand can make that bound expensive.

Check the chosen jobs, total and every allowed inequality. Labels
A=3, B=4, X=-2 and Y=0 sum to 5. Every allowed pair costs at least
its label sum. A complete assignment uses every label once. This proves
5 is minimal. The verifier checks feasibility alone for unlabeled plans.
Use the original network and valid_flow to check the flow proof.

For a positive residual move from u to v, add potential at u and
subtract potential at v from its signed price. Dijkstra starts with
zero potentials. After each search add distances capped at the sink
distance, using that cap for unreachable nodes. The triangle inequality
keeps adjusted prices nonnegative. New reverse moves cost zero after
adjustment. Any cheaper flow with the same balances would contain a
negative residual cycle. Potentials cancel on cycles. Check residual
prices globally, including edges outside the source search.

## Choose

On both tested machines enumeration won through three rows and on
the first four-row solve. Hungarian won the repeated four-row solve
and all larger tested tables. Use general flow when shared capacities
or a separate demand require a network. No timing here covers those
extra constraints. [Results and controls](measurements/README.md)
give the exact inputs, limits and dispersion. Revisit signed initial
prices, rectangular tables and sparse edge-list inputs separately.
