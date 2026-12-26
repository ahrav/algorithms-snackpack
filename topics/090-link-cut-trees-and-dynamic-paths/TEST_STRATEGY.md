# Test strategy

- Scope: vertex-only undirected forests with fixed wrapping affine functions.
- Contract and failure classes: ordered coefficients, distinct absence and singleton results, exact-edge cuts, rejected cycle links and preserved branches.
- Primary technique: compare a stateful sequence against an independent reference.
- Secondary techniques: explicit examples, finite enumeration, fixed-seed traces and local source mutations.
- Oracle: breadth-first search with predecessor reconstruction. Apply labels to 0 and 1 with direct arithmetic. The value at 0 is the offset. Subtract it from the value at 1 modulo 2^32 to recover the multiplier. This avoids the candidates' composition helper.
- Input/model/schedule domain and bounds: valid indices, four edits over six distinct-endpoint undirected operations, all 1296 histories on three vertices, and 20000 seeded mixed operations on 31 vertices. The examples also exercise self edits and both endpoint orders.
- Replay assets: `tests/path.rs`, `examples/path.rs` and a driver that compares all 1024 replies twice on each workload before the timing schedule.
- What a green run establishes: agreement for these sequences, labels and operation orders.
- Known gaps and delegated skills: unrestricted histories, concurrent callers, edge labels, bulk input and individual latency guarantees remain outside scope.
- Concrete tests to add: enumerate four-vertex branch histories with interleaved repeated reroots and shrink failing traces.

## Invariant-test audit

| Claim and scope | Plausible violation | Observation and comparator | Oracle and independence | Smallest discriminating case | Mutation backstop |
|---|---|---|---|---|---|
| detour_and_preserved_side_branch | discard an old preferred child | exact replies and both coefficients after edits | hand-composed functions | switch between two leaves then revisit the first | clearing the displaced parent fails |
| every_four_edit_history_on_three_vertices | delete the wrong edge or accept a redundant link | exact edit flag and all ordered pairs after every edit | separate breadth-first search and two input evaluations | two edges and an attempted endpoint cut | mixed trace also detects missing adjacency test |
| singleton_and_self_edits | accept a self link | exact edit flags, path and empty capacity | one isolated vertex and independent model | one vertex | removing the equality case fails |
| long_mixed_trace_without_intervening_probes | mishandle pending reversal or accept a path as an edge | each reply before the next operation | independent graph with identical seed stream | reverse a two-label sequence or expose a three-vertex path with the middle in the first node's right subtree | broken backward order, stale swapped summary and missing adjacency check each fail |
| example and benchmark traces | reverse endpoints or lose a component | two directions on the detour and full vectors on two replays | hand results and independent model | path through two noncommuting functions | omitted child propagation fails the detour test |

The external mutation runner compiles each variant separately. All six
failed with an assertion locally and on both Linux hosts. Tests compare
public outcomes. Internal trees can differ after a rejection.
