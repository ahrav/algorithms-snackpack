# Measured results

Exact executable inputs came from commit `1fd749066cf524a4429fd76d130849fa8c5286d3`.
Both hosts passed four Rust contracts and checked 523,872 answers each
against a Python dictionary across 180 timed, 60 A/A, and 15 discarded
processes. [The benchmark protocol](../BENCHMARK.md) records the command,
fixtures, pairing, and timing boundaries. The receipt identifies each
native archive and its machine, source, binary, and manifest hashes.

## Warmed exact lookup

Entries show median (minimum, maximum) nanoseconds per query across the
12 paired processes. Winner means more than 5% faster in every paired block
against both other candidates.

| Host | Workload | Sorted | Peeling | Splitting | Observed winner |
|---|---|---:|---:|---:|---|
| arm | tiny-mixed | 6.2 (6.1, 6.3) | 22.1 (22.0, 23.4) | 17.7 (17.5, 18.5) | sorted |
| arm | medium-hit | 49.2 (46.4, 51.2) | 23.0 (23.0, 23.2) | 47.0 (46.7, 47.6) | peeling |
| arm | medium-miss | 46.4 (44.8, 48.2) | 30.7 (30.6, 31.3) | 47.2 (46.5, 47.7) | peeling |
| arm | large-mixed | 182.1 (180.0, 186.5) | 42.6 (42.0, 43.6) | 98.6 (97.2, 99.7) | peeling |
| arm | large-hot | 43.3 (42.8, 46.2) | 27.7 (27.6, 28.3) | 64.6 (64.1, 71.1) | peeling |
| x86 | tiny-mixed | 7.6 (7.3, 9.5) | 15.8 (15.5, 20.9) | 17.5 (17.5, 18.1) | sorted |
| x86 | medium-hit | 24.7 (22.0, 35.2) | 16.8 (16.5, 25.3) | 32.7 (32.1, 42.4) | peeling |
| x86 | medium-miss | 28.6 (22.2, 33.7) | 21.5 (17.8, 27.9) | 37.5 (35.0, 44.5) | unresolved |
| x86 | large-mixed | 89.2 (85.0, 114.6) | 32.7 (30.0, 43.0) | 74.6 (68.5, 88.4) | peeling |
| x86 | large-hot | 34.4 (32.6, 42.0) | 19.6 (18.9, 28.7) | 58.6 (57.5, 61.5) | peeling |

## Build and first use

Sorted won all five build and first-use cells on each host. First use
adds build, one batch immediately after build, and index drop. The table
shows median first-use microseconds in sorted / peeling / splitting order.

| Workload | Arm | x86-64 |
|---|---:|---:|
| tiny-mixed | 1.9 / 4.7 / 5.7 | 1.8 / 5.3 / 7.5 |
| medium-hit | 156.0 / 492.5 / 1152.4 | 127.5 / 528.5 / 1212.5 |
| medium-miss | 155.9 / 513.1 / 1162.6 | 127.0 / 558.7 / 1261.7 |
| large-mixed | 4164.1 / 22129.9 / 39359.8 | 4734.3 / 24474.7 / 41229.4 |
| large-hot | 3596.9 / 21970.2 / 39118.9 | 4531.8 / 25113.5 / 42650.0 |

For 131,072 keys, retained heap capacity was 2,097,152 bytes for sorted,
2,342,931 for peeling and 5,373,952 for splitting on both hosts. These
figures include full keys and payloads. Peeling used one seed in each
fixture. Splitting tested 419,589 seeds in large-mixed and 418,606 in
large-hot across bucket nodes. Seed trials count different work per family.

The x86 medium-hit A/A ratio ranged from 0.40 to 1.32 and medium-miss
from 0.75 to 1.50. Treat the medium-hit peeling win as an observed paired
result on a variable host. The medium-miss comparison is unresolved.
Arm warm A/A ratios across cells ranged from 0.91 to 1.13.
Full timings, A/A samples and linked assembly are retained externally.
Assembly contains variable division and population count in the lookup
paths. Timing differences have no isolated instruction or cache attribution.

Measurements use native optimized Rust, CPU 0, and synthetic integer keys.
Retained heap capacity omits stack, allocator overhead and build scratch.
The published RecSplit space figures describe its compressed format.
The linear estimate of a query-count crossover assumes the same warm query
distribution over a reused generation and excludes I/O and service overhead.
