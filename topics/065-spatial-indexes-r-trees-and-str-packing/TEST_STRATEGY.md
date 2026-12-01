# Test strategy

| Invariant | Test or evidence | Defect detected |
|---|---|---|
| Touching is intersection | Corner, point, line-window and reversed-corner tests | Strict overlap loses boundary IDs |
| Every exact hit is a candidate, and refinement rejects in-box misses | Two diagonals share one envelope, but a point hits only one | Returning envelope matches emits invalid pairs |
| Equal geometry retains each row ID | Reversed duplicate segments | Deduplication by shape loses row identity |
| Segment coordinates use the full input range | Extreme signed coordinates, fractional crossings, and vertical segments | Overflow, division rounding, or skipped vertical logic changes exact pairs |
| Search keeps every intersecting branch and every leaf entry | Per-query ID comparisons across overflow boundaries and a 337-row multi-level tree | Losing sibling or stale parent bounds omits rows |
| A disjoint root prunes all object checks | Disjoint query after an all-overlap workload | Root traversal repeats avoidable work |

The independent geometry oracle uses endpoint containment and orientation tests
against all four rectangle edges. It recomputes candidate envelopes from
endpoints. The native driver compares candidate IDs and exact IDs independently
for each of 128 windows, on each method in each workload.
