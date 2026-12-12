# Benchmark decision

**Performance comparison required:** true. Measure exact batch count, matched
offset enumeration, and construction. Compare direct scan, a suffix array,
and checkpoint FM-index layouts with block/stride pairs 16/8, 64/8, and 64/64.

| Workload | Text bytes | Byte alphabet | Pattern bytes | Batch queries |
|---|---:|---:|---:|---:|
| Tiny | 48 | 4 | 3 | 24 |
| Wide | 32768 | 256 | 12 | 32 |
| Narrow | 32768 | 4 | 32 | 32 |
| Periodic | 8192 | 4, repeated abcd | 8 | 12 |

Three quarters of patterns come from the text. Flip the last byte's low bit
in the remaining quarter. Verify every answer against independent prefix
checks before running timers. Retain actual cardinality and LF steps.

Run one discard block and eight measured blocks per workload and phase.
Each block runs every eligible candidate in fresh processes. Reverse the fixed
rotation on alternating blocks. Use a single available logical CPU on Linux.
For queries, build first, warm once, then time the fixed number of reused batches.
Include writing offsets to a preallocated buffer and an equal checksum pass in
locate. Exclude fixture generation, index construction, output allocation,
sorting, and teardown from the query timer. Time construction from input bytes
through the completed index, including FM construction temporaries and excluding
output index drop. A scan has no index build.

Pick the lowest median only when it beats every alternative in at least seven
paired blocks and the median ratio is at least 1.03 in both order groups.
Otherwise report unresolved. Keep median, median absolute deviation, and paired
range. These are descriptive results. The same native binary supplies disassembly
and checksums. No attribution to cache misses or instruction counts follows
from these elapsed-time measurements.
