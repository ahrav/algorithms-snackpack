# Verification

Scope: Fixed ordered adjacency lists, one unit per endpoint.

Contract and failure classes: Maximum valid pairs and a minimum cover.
Reject missing edges, repeated slots, invalid IDs, bad lengths and
uncovered edges. Equal optima may choose different pairs.

Primary technique: Enumerate 74,963 simple ordered-by-ID graphs with
zero through four jobs and slots, including empty sides.

Secondary techniques: Targeted search traces, reordered lists, duplicates,
invalid shapes, hostile certificates and a 50,000-job path.

Oracle: Recursively skip or assign each job with a used-slot bitmask.
Separately enumerate all vertex subsets for minimum cover. Neither uses
the search code. On larger inputs compare valid matching and cover sizes.

Input/model/schedule domain and bounds: Assignment recursion stays in
the small tests. Cover enumeration admits at most 16 vertices.
One thread, fixed rows, no concurrent mutation.

Replay assets: Run `cargo test -p topic-093` and the example in README.

What a green run establishes: Agreement on the enumerated domain and the
specific larger traces. Each successful certificate proves that answer.

Known gaps and delegated skills: Memory exhaustion, arbitrary weighted
costs, mutable graphs and all adjacency permutations remain outside scope.

Concrete tests to add: If accepting warmed matchings, reject inconsistent
initial owner maps and check feasibility after every update.

## Invariant audit

Each row gives the claim and scope, plausible violation, observation,
independent oracle and comparator, smallest discriminating case and
mutation backstop. The local fault campaign ran against temporary copies.

| Claim and scope | Plausible violation | Observation, oracle and comparator | Small case | Mutation backstop |
|---|---|---|---|---|
| Exhaustive optimum | Conflate left and right IDs | Compare actual cardinality and subset cover with direct recursion | Job zero uses slot one and job one uses slot zero | Removed slot mask offset |
| Two repairs in one phase | Rebuild after one path | Compare exact two productive phases, seven assignments and both hand-derived witnesses | Two independent three-edge repairs | End each phase at first success and invert a cover bit separately |
| Overlapping paths | Stop at a maximal set | Compare hand trace with three phases and exact slots after the five-edge repair | Two roots compete for one repair and a longer alternative | End after first phase |
| Duplicates and isolates | Count one slot twice | Check optimum by independent assignments and disjointness for both orders | Repeated slot and one empty row | Reused-slot certificate below |
| Range and model limits | Admit slot equal to bound | Compare None or exact empty optimum | One ID equal to two with two slots, 16 and 17 vertices | Relaxed slot bound |
| Certificate verification | Trust sizes or ignore invalid data | Require false after one edit to a hand-checked solution | Replace slot r with job 3, leaving 4r uncovered | Disable coverage, uniqueness, edge membership, exact size and ID checks separately |
| Long path | Skip final root | Compare rotation and 99,999 writes with the forced reassignment | Two jobs suffice for skipped root, 50,000 exercise stack size | Drop last job |
