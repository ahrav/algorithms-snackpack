# Test strategy

Scope: exact closed nonvertical segment pairs over signed 16-bit endpoints.

Contract and failure classes: preserve input IDs and multiplicity. Reject
verticals and points at construction. Catch event coalescing, missed
contacts, repeated overlaps, overflow and failures to restore adjacency.

Primary technique: independent all-pairs orientation and box tests.
Secondary techniques: literal fixtures, exhaustive triples, deterministic
generated batches and reversal with mapped IDs.

Oracle: the model shares endpoint normalization and the result container.
It uses neither interpolation nor event construction. Literal answers and
constructor checks cover these shared boundaries.

Input/model/schedule domain and bounds: all 27 nonvertical normalized
segments on a three by three grid give 19,683 ordered triples. Seed 84
generates 500 batches of up to 25 segments at each of three ranges.
Reverse each batch. Check every benchmark input before timing.

Replay assets: tests/agreement.rs, benches/paths.rs and measurements/run.py.

What a green run establishes: exact agreement within those sampled and
enumerated domains. Known gaps and delegated skills: vertical, floating
point, streaming and memory exhaustion behavior lie outside the contract.
Concrete tests to add: compare per-event order against rational probes in
open intervals before substituting a balanced status tree.

## Invariant test audit

Each row names the claim, plausible violation, smallest discriminating
observation and mutation backstop. The comparator for literal and model
checks sorts actual pairs without deduplication. Event counts independently
check the point representation. Violations below are test designs.

| Test | Violation | Independent observation and mutation backstop |
|---|---|---|
| group_and_new_neighbor | Emit only adjacent records or keep incoming order | ABC requires AC. Adding D requires AD next. Check five literal pairs and eleven events. |
| same_x_distinct_points | Key only by x | Two disjoint crosses at x = 2 need ten events and exactly two pairs. |
| boundaries | Accept zero width, discard ends early, repeat a collinear pair, or compare unreduced fractions structurally | A point and a vertical return None. Empty and singleton give zero. Duplicate diagonals with a transverse crossing and two touching segments give eight pairs. Three lines at (3/2,1/2) give seven events. |
| exhaustive_small_and_sampled | Use a strict interval, lose duplicate IDs or make discovery depend on input order | Two segments sharing only an end exercise equality. Compare each sorted vector to the independent model and reverse mapped IDs back to original positions. |
