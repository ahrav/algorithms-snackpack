# Benchmark decision

Benchmark required: true.

Compare scan, incremental R-tree construction using quadratic splitting, and
Sort-Tile-Recursive (STR) packing. All three use the same closed bounding-box
filter, exact segment-window refinement, and commutative digest of row pairs.
Capacity is eight. The candidate and output IDs must match the independent
oracle for every query before the process scheduler records timings.

| Workload | Routes | Query windows |
|---|---:|---|
| tiny | 32 compact routes across 64 clusters | small |
| clustered | 4,096 compact routes across 64 clusters | small |
| elongated | 4,096 long, nearly horizontal routes | small |
| wide | same elongated routes | broad |
| overlap | 4,096 envelopes that cover every query window | small |
| large | 16,384 compact routes across 64 clusters | small |

Each workload generates 128 fixed queries from seed 65001. One block consists
of one fresh process for each method. The first block is warmup. The 12 measured
blocks use all six execution orders twice. The runner selects the second CPU
in each host's current affinity mask. The two host campaigns are independent.

Each process records build, first query, steady-state batch and teardown, using
the monotonic clock. It executes one complete query pass before steady-state
timing. It repeats the fixed query batch 256 times for tiny, four times for
large and 12 times for the other workloads. These are repetitions inside a
single process sample. Data generation, correctness checks, allocations for
delivered output, printing and startup are outside the query timer. Index
allocations are included in build. The first query follows the build and can
inherit its cache state. The query workload consumes a digest per result,
without sorting or materializing the output.

For each workload and host report medians and interquartile ranges. A method
wins a boundary if it is at least 5% faster than each alternative in at
least 10 of 12 paired blocks; otherwise mark unresolved. Compare warm
nanoseconds per query, one-query build + first + teardown, and build +
128 steady-state queries + teardown. The 128-query outcome is a model using
measured components. Reject candidates with any ID mismatch. One campaign
per host is the stopping rule. Count node boxes, object boxes, refinement
candidates, and output pairs outside timing. Retain the linked image and
disassembly. Optional PMU counters cover a whole process and cannot establish
a candidate-only cause.
