# Test strategy

Scope: read-only exact nearest rows on integer points.
Contract and failure classes: preserve ties, empty outputs, full width,
pivot membership, pruning safety and ordered results.
Primary technique: independent signed full scan and complete sort.
Secondary techniques: literal cases, work counts and local mutations.
Oracle: subtract in signed 64 bits and take unsigned magnitudes. The
candidates use unsigned differences, bounded insertion and optional bounds.
Input/model/schedule domain and bounds: 11 lengths across split thresholds,
23 seeds, four queries, six limits and four methods, 24,288 comparisons.
Another 3,072 comparisons per host use all timed inputs before measurement.
Replay assets: tests/agreement.rs and the native runner.
What a green run establishes: exact ordered equality on these inputs.
Known gaps and delegated skills: fixed snapshots and bounded input samples.
Floating rounding, concurrent updates and resource exhaustion need separate tests.
Concrete tests to add: enumerate small grids under different leaf sizes.

## Invariant-test audit

Each row names the claim and scope, plausible violation, observation,
independent oracle and comparator, smallest discriminating fixture used,
and the mutation rejected by a separate scratch build.

| Test and claim | Violation | Observation and independent comparator | Fixture | Mutation backstop |
|---|---|---|---|---|
| extremes_and_empty | Narrow gaps or reading a zero-capacity result | Literal maximum pair, zero scores and empty output | One extreme row or no rows | Half gaps and remove zero guard, separately |
| equal_bound_in_second_child_can_win | Skip ties or lose the pivot | Literal ordered offsets 0,1 and all 32 scores | Two halves at +3 and -3 | Replace strict comparison with inclusive or drop pivot score |
| skips_distant_rows | Always descend | Three literal zero pairs, positive skips and fewer than 128 scores | Two groups of 64 | Block every skip |
| agrees_on_duplicates_splits_and_full_outputs | Drop rows in a split | Compare whole vectors directly with independent sort | First split at 17 rows with full output | Remove internal pivot from output |

The generated cases use input offsets as identity. Sorting by row contents
before checking would erase identity errors. The manual example compares
the strict guard with the inclusive error on identical groups.
