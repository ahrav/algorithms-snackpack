# Verification

Scope: One immutable cost table or a fixed-volume directed network.

Contract and failure classes: Distinguish bad shape, oracle size limit
and infeasible demand. Accept any eligible optimum. Check the claimed
objective, balances and witness separately.

Primary technique: Exhaust all 1 + 3 + 81 + 19,683 = 19,768 square
tables through order three over absent, zero and seven.

Secondary techniques: Enumerate all edge amounts on 1,024 three-node
networks at demands zero through five. Exercise full-width products,
ties, forbidden pairs, deficient cuts and altered proofs.

Oracle: Permute columns recursively for assignments. Enumerate base-three
arc quantities, filter bounds and balances and minimize original cost
for networks. Both models avoid tree labels and residual search.

Input/model/schedule domain and bounds: Single thread. Five arcs, including
parallel and opposite arcs, with capacities zero through two in the flow
model. The large product is an exact single-edge calculation.

Replay assets: Run cargo test -p topic-094. The example changes one
unused price. Every timed input passes a separate witness check.

What a green run establishes: Objective and feasibility agreement on
these domains. The label and residual tests reject specific bad witnesses.

Known gaps and delegated skills: Large graph enumeration, allocation
failure, arbitrary signed initial costs and concurrent changes are outside scope.

Concrete tests to add: Exhaust four-node networks with a disconnected
cycle before extending the solver to signed costs.

## Invariant audit

Each row names the claim, plausible violation, observation, independent
oracle, comparison, smallest discriminating case and mutation backstop.
Twelve local source mutations failed their named tests.

| Claim and scope | Violation and mutation | Observation and independent comparison | Small case |
|---|---|---|---|
| Small table agreement | Charge positive cancellation | Compare cost or infeasibility to all permutations | A cheap first pair must be undone |
| Assignment proof | Skip unused inequality, accept slack total, reuse job or ignore reported sum | Reject each altered plan against original cells and exact bound | Two rows, BY drops to 3 |
| Tree exit | Drop earlier slack at a forbidden cell | Match enumeration at cost 5 | Rows [0, absent] and [1, 5] |
| Network agreement | Leave unreachable potential unchanged | Compare exact demand with enumerated amounts and inspect remaining prices | Unreachable node with arc to sink |
| Bounds and balance | Skip forward sign, capacity, balance or total | Reject each corrupted witness against original three arcs | One unit on a capacity-two path |
| Saturated reverse | Skip reverse sign | Reject zero potentials despite correct wide product | Single full arc at maximum price |
