# Test strategy

- Scope: exact lower bound over sorted, immutable unsigned 64-bit rows.
- Contract and failure classes: first duplicate, absent integer within a gap,
  inclusive upper rank, lower and terminal boundaries and unsigned extremes.
- Primary technique: compare the original row rank with an independent full
  count. Verify window containment independently of invoking correction.
- Secondary techniques: exhaustive small multisets, translation, replay of
  large seeded workloads with an independent Python binary search.
- Input/model domain: 1,024 multiplicity assignments, five distinct keys,
  queries 0 through 25, epsilon 0, 1, 8, 64 and maximum. Add long duplicate
  runs and large gaps spanning the unsigned domain.
- Replay assets: `tests/contracts.rs`, `benches/replay.sh` and its oracle runner.
- Green establishes: sampled candidates agree on exact ranks, while the proof
  of knot coverage extends to the supported sorted domain.
- Known gaps: production recursion, persistent formats and updates.
- Revisit: compare packed recursive PGM routing on sampled production data
  and test serialization against exact unsigned boundary fixtures.

| Claim | Plausible violation | Observation and comparator | Discriminating case |
|---|---|---|---|
| Inclusive upper rank | Treat the end rank as outside the correction result | Model returns linear-count rank and window contains it | Query 30 gives exact rank 3 and a certified interval ending at 3 |
| First duplicate | Directory routes past equal sampled keys | Fence result equals linear count | Key 7 first appears at rank 255 and occupies three sampled fences |
| Whole query domain | Fit only stored keys and omit the first absent key after a run | Assured window contains the full count at every enumerated query | A duplicate run followed by a gap has a jump at the first absent integer |
| Unsigned endpoints | Narrow differences to floating-point absolute keys or omit terminal rank | Rank and translated bounds match full counts and original bounds | Last key is the maximum integer, and shifted adjacent keys retain their order |

The exact mutation witnesses and native replay limits are recorded with the
measurement evidence.
