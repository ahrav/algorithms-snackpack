# Test strategy

- Scope and contract. Query every row of one immutable chain with one cutoff.
  A wrong rank, missing write, stale generation or invalid end read is a failure.
- Primary technique. Enumerate all 20 nondecreasing lists of length zero
  through three over 0, 1 and 2. Check every triple at cutoffs 0 through 3.
- Secondary techniques. Use exact examples, limits, odd tails and snapshot
  replacement. Recheck every timed output on both native builds.
- Oracle. Count every smaller original with a full filter. It shares no
  search, sample, correction or merge logic with any candidate.
- Replay assets. Run `cargo test -p topic-082` and the native runner in the README.
- A green run establishes equality for these cases and stored snapshots.
  Sorting is a caller precondition. Allocation failure, concurrency, changing
  paths and arbitrary graph routing lie outside this test domain.
- Further tests. For a future mutable API, interleave updates with snapshot
  reads and reject links crossing versions. No external test skill is required.

## Invariant audit

Each row names the smallest useful witness or a small regression. The mutation
column describes a wrong change that the observation should reject.

| Claim and scope | Witness | Observation, independent oracle and comparator | Mutation backstop |
|---|---|---|---|
| Original rank and equality | Empty row then [5,5], cutoff 5 | Full counts give [0,0]. Trace at 5 also checks [1,1,2] | Move left only on greater or return a copied rank |
| Empty and odd ends | Empty row then [1], cutoffs 1 and 2 | Counts give [0,0] then [0,1]. Compare all slots | Drop the final check or dereference an end |
| All short chains | Three empties or two empty rows followed by [0,1] | Compare all three results after filling with maximum values. Require fewer than twice the original keys for nonempty data and zero for empty data | Skip a write or copy every key at each level |
| Sampling an expanded successor | Three trace rows | Hand construction gives 18 entries | Sample only original successors |
| Snapshot ownership | [3] then [2,4], replace 2 by 4 at cutoff 3 | Old ranks [0,1], new ranks [0,0], computed by hand | Reuse previous links after replacement |
| Timed equivalence | Every query in each workload | Compare vectors after timing with full counts. Match checksum and request count across processes | Time a different predicate or drop a path suffix |
