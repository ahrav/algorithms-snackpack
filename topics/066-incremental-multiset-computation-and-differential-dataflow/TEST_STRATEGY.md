# Test strategy

| Invariant | Independent check | Violation detected |
|---|---|---|
| The completed count equals literal row pairs, including duplicate rows. | Enumerate pairs over 625 old/new multiplicity combinations, both batch orders, and all three methods. Then test an empty batch and a follow-on change. | Missing cross term, set semantics, stale counts and clipping an intermediate negative weight. |
| Product-order completion includes equality and incomparable coordinates. | Check a hand-derived witness on both sides of the frontier and an empty frontier. | Lexicographic ordering or treating an equal frontier entry as complete. |
| Compaction preserves supported scalar snapshots. | Compare original and compacted historical queries at four times for two records. Check cancellation and the exact compacted weight. | Shifting a surviving weight past its retention bound or retaining a zero record. |

The independent native runner verifies every completed answer on five
larger workload shapes. The preflight uses SQLite's literal duplicate-row
join. The timed code keeps the oracle and result serialization outside
the measured interval. Contract tests sample a bounded domain.
