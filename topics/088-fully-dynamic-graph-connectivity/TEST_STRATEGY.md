# Verification

Scope: sequential insert, remove and reachability by edge ID.
Contract and failure classes: valid calls, slot reuse, loops, parallel
copies, stale paths, invalid promotions and incomplete repair.
Primary technique: compare all ordered vertex pairs after every update.
Secondary techniques: rebuild the witness at every threshold, check the
component size bound, verify a spare path at its own level and require
one fewer tree edge than vertices per tree in aggregate.
Oracle: independent Boolean transitive closure over live endpoint pairs.
Each benchmark also rebuilds a disjoint-set partition from all live IDs
before a group of reads and compares the complete output twice.
Input/model/schedule domain and bounds: all 7776 length-five toggle traces
on the six simple edges of four vertices. Another 1500 updates per size
at 1, 2, 3, 6, 9, 16 and 23 vertices with seed 88 per method.
Replay assets: tests/connectivity.rs and benches/replay.rs.
What a green run establishes: exact answers on these traces and the tested
structural certificates. The audit derives forests from public slot metadata.
Known gaps and delegated skills: internal copies at unqueried thresholds,
invalid caller inputs, stack depth and concurrent access are outside this audit.
Concrete tests to add: expose a test-only tour validator for each threshold
and compare arbitrary split and join sequences against explicit vertex sets.

## Invariant audit

Each row names a claim, a plausible violation, the independent observation
and comparator, a discriminating trace, and the exercised mutation.
All six scratch variants compiled and failed their named tests.

| Test | Claim and violation | Observation and independent comparator | Discriminating trace and mutation |
|---|---|---|---|
| all_four | Every live path survives repair. A scan can skip an incidence. | Compare ordered pairs with closure after each toggle. | Cycle then cut. Omit the right subtree from the scan. |
| mixed_streams | Each promoted side fits. Promoting the larger side can exceed its limit. | Rebuild threshold components and compare sizes with the bound. | Unequal split. Reverse the size test. |
| promoted_spare | Internal edges rise with their paths. A missing promotion strands a spare. | Check slot 7 against the hand-derived level after a 4+4 split. | Cut the middle of an eight-node chain with chord 02. Skip spare promotion. |
| promoted_spare | A high replacement restores lower forests. | Check reachability from 0 to 7 using the live chord. | Cut 01 next with spare 07. Link only the highest copy. |
| promoted_spare | Lower levels can rescue a cut. | Require slot 9 as the level-zero tree edge. | Cut 02 next. Stop after searching the deleted level. |
| parallel_ids | One remaining parallel edge suffices. | Check both endpoint pairs by hand through deletion and loop slot reuse. | Two parallel IDs. Suppress spare markers. |
