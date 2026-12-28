# Test strategy

- Scope: directed integral maximum flow, exact edge flows as a witness,
  reachable-side certificate and search reuse.
- Contract and failure classes: reject equal terminals and invalid
  endpoints. Preserve parallel edges, direction, loops and wide totals.
- Primary technique: compare both solvers to an enumeration of every
  source cut. Check each witness independently.
- Secondary techniques: edge-order reversal, exhaustive binary graphs,
  generated multigraphs, targeted faults and separate instrumented runs.
- Oracle: sum original outgoing capacities by subset mask. The verifier
  computes balances and a reachability fixed point by scanning inputs.
- Input/model/schedule domain and bounds: all 4,096 loop-free simple
  directed graphs on four labeled vertices with unit edges. Also 720
  generated graphs on 2 to 10 vertices and their reversed input orders.
  Seed 92, capacities 0 through 7, 64-bit generator state on both hosts.
- Replay assets: `cargo test -p topic-092`, both integration test files
  and the native recipe in [measurements](measurements/README.md).
- What a green run establishes: agreement on these inputs and rejection
  of the invalid witnesses below.
- Known gaps and delegated skills: allocation failure, floating capacities,
  changing graphs and minimum cost lie outside the contract.
- Concrete tests to add: generate families with many successive sink
  distances before making phase-count claims about larger graphs.

## Invariant test audit

Each row names the claim and scope, a plausible violation, the smallest
targeted input used and the independent comparator. The mutation column
records a locally injected error rejected by the indicated observation.

| Claim | Input | Observation and independent comparator | Mutation |
|---|---|---|---|
| Directed cut agreement | Four labeled vertices | Compare values with all four cuts | Count internal edges instead |
| Cancellation in both methods | Six vertices with A→Y open | Exact flows, one reversal and value two | Omit reverse credit or traverse only forward slots |
| Exact reached set | Same graph with A→Y closed | s, A, B, X by hand and full scans | Ignore cancellation in verifier |
| Blocking flow reuses levels | A shared prefix of capacity three, branches one and two | Two pushes, two searches including termination, versus three for EK | Stop a phase after one push |
| Wide total and edge identity | Two parallel maximum capacities, a loop and an opposite edge | Exact input-order flows and twice u64 maximum | Truncate accumulated value |
| Endpoint rejection | Two vertices and endpoint two | Exact error at index one | Accept equality with vertex count |
| Internal conservation | Disjoint two-edge cycle and a direct unit flow | Accept circulation (1,1), reject (1,0) at equal cut and terminals | Omit internal balance |
| Independent edge bounds | Same graph | Reject balanced (2,2) at unit capacities | Omit capacity check |
| Witness integrity | Three-edge path | Refuse a different equal cut, wrong length and wrong value | Replace source side or payload in the returned witness |
| Depth | 50,000 edges | Capacity 17 gives value 17, checked with a full scan | A call stack per edge risks exhaustion. Depth test only |

The original path fixture caught a bad flow through reachability even
after removing conservation. The isolated cycle separates these conditions.
All nine injected source changes failed their targeted tests after adding
that fixture. The depth test exercises one finite size.
