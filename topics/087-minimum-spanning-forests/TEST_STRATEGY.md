# Test strategy

Scope: immutable undirected multigraphs with explicit vertex count.

Contract and failure classes: valid input IDs, identical component partition,
acyclicity, minimum cost, deterministic tie choice and first bad endpoint.
A structural check alone can admit a more expensive tree.

Primary technique: enumerate all 4096 simple labeled graphs on four vertices
with each pair absent or weighted -1, 0 or 1. Check all three solvers.

Secondary techniques: exact multigraph examples, invalid certificates,
signed extremes and independent traversal of every timed shape.

Oracle: enumerate subsets, relabel whole classes on each join, reject cycles
and require all input endpoints to remain connected. Minimize a widened sum.
The traversal checker uses path maxima and permits alternative optimal sets.

Input/model/schedule domain and bounds: the subset oracle stops at 16 edges.
The solver schedule is serial. Tests keep the original edge IDs.

Replay assets: tests/forests.rs, examples/cut.rs and measurements/native.sh.

What a green run establishes: agreement on the enumerated domain and
fixtures, plus certificates for the measured workloads on a native run.

Known gaps and delegated skills: memory exhaustion, mutable inputs, parallel
rounds and persistent external IDs require separate contracts.

Concrete tests to add: before adding parallel rounds, vary nomination order
and compare exact accepted ID sets against the serial order.

## Invariant-test audit

Each row names the claim, plausible violation, independent observation and
comparator, and a smallest discriminating example within the test domain.
The mutation column describes how to falsify the claim.

| Claim and scope | Mutation backstop | Observation and independent oracle | Discriminating case |
|---|---|---|---|
| Minimum cost across methods | Reverse the cost order | Compare the certified sum with full subset enumeration | Triangle with a heavier chord and an isolate |
| Ties and width | Prefer the largest ID or narrow the sum | Exact ID set and twice the signed limit in widened arithmetic | Equal triangle at either extreme |
| Parallel identity and loops | Accept every nomination | Compare indices and reject any cycle by traversal | Repeated best parallel link, loop on a joined vertex |
| Correct grouping | Stop after one tree | Require a path for every input link | Two disjoint nontrivial groups plus isolate |
| Certificate validity | Seed maxima at zero, reject ties, or omit the cycle check | Exact None or expected signed total from hand-built proposals | Negative triangle, repeated ID, alternate extreme-weight tree |
| Input rejection | Return the last invalid ID | Exact first error and immutable input | One valid link followed by two invalid links |

Six separate local mutations failed the suite. They reversed Kruskal's ID
order, seeded path maxima with zero, rejected equal exchanges, overwrote
Prim's best edge, reversed Borůvka's ordering or returned the last bad ID.
