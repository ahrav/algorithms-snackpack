# Native measurements

Frozen executable source is `94c0e1184a7ba5d66738e7daf3719cd594186195`. Replay used rustc 1.93.0,
default target features and opt-level 3 on Linux Arm64 and x86-64. Both runs
used CPU 1 from the original 64-CPU and 192-CPU affinity masks. Hashes,
kernel identities, binary identities, and archive locations are in the
[evidence receipt](EVIDENCE_RECEIPT.json). The archives retain raw process
samples, oracle counts, binaries, disassembly and a whole-process perf sample.

Four contracts and the two-point witness passed per host. The 18 independent
oracle processes per host compared ordered candidate and result ID sets
for each of 128 windows. Both hosts recorded 216 measured and 18 warmup
processes. Each workload had one digest across both hosts and all methods.

## Warm queries and reuse

Warm times are nanoseconds per query. Values are median (Q1–Q3) across
12 process blocks. The last column models build + 128 warm queries +
teardown. Direct first-query plus build and teardown selects scan in all
12 host/workload cells.

| Host | Workload | Scan | Incremental | STR | Warm selection | 128 queries |
|---|---|---:|---:|---:|---|---|
| arm | tiny | 30.9 (30.8–31.2) | 15.0 (14.8–15.2) | 18.6 (18.4–18.8) | incremental | scan |
| arm | clustered | 3596.9 (3592.6–3602.0) | 381.6 (379.7–390.3) | 210.3 (207.3–214.1) | STR | STR |
| arm | elongated | 3728.8 (3726.9–3735.0) | 535.5 (532.1–538.4) | 737.2 (715.4–757.5) | incremental | unresolved |
| arm | wide | 11204.3 (11162.5–11255.4) | 9956.3 (9941.8–10011.0) | 8234.4 (8228.7–8278.3) | STR | unresolved |
| arm | overlap | 77873.3 (77613.5–78150.9) | 71181.8 (71132.1–71264.7) | 64765.2 (64739.1–64871.5) | STR | STR |
| arm | large | 14508.2 (14413.1–14731.7) | 1567.7 (1561.6–1610.7) | 995.6 (976.8–1015.4) | STR | STR |
| x86 | tiny | 23.5 (23.2–23.8) | 10.8 (10.7–11.0) | 13.6 (13.2–13.7) | incremental | scan |
| x86 | clustered | 2688.6 (2685.7–2694.9) | 210.5 (205.3–217.7) | 124.8 (119.8–130.8) | STR | scan |
| x86 | elongated | 2831.4 (2824.4–2921.8) | 289.9 (287.3–299.0) | 476.5 (458.8–512.3) | incremental | scan |
| x86 | wide | 9544.2 (9513.7–9632.6) | 7331.3 (7268.4–7385.0) | 5332.3 (5309.2–5357.4) | STR | STR |
| x86 | overlap | 53384.3 (52540.3–56415.2) | 40922.5 (40876.7–45018.0) | 34075.7 (33292.7–37348.3) | STR | STR |
| x86 | large | 15778.4 (14386.2–16000.0) | 1255.2 (1126.1–1357.7) | 787.8 (709.7–838.0) | STR | unresolved |

## Counts for 128 windows

Tree counts are node plus object box checks. Each row's candidate and hit
counts agree across the three methods and the two hosts.

| Workload | Scan boxes | Incremental boxes | STR boxes | Candidates | Hits |
|---|---:|---:|---:|---:|---:|
| tiny | 4,096 | 1,241 | 1,524 | 6 | 5 |
| clustered | 524,288 | 9,723 | 7,816 | 669 | 528 |
| elongated | 524,288 | 7,920 | 22,104 | 1,465 | 745 |
| wide | 524,288 | 100,930 | 94,528 | 51,372 | 50,703 |
| overlap | 524,288 | 637,568 | 599,168 | 524,288 | 7,155 |
| large | 2,097,152 | 19,540 | 15,056 | 2,881 | 2,264 |

Incremental insertion reduced box tests on narrow elongated input. STR won
the forced-overlap warm comparison even with every object box tested. Timings
include traversal, exact refinement and a digest. The experiment does not
isolate a CPU mechanism or represent materialized output, cold storage, or
online mutation cost. The first query can inherit the build's cache state.

See [the protocol](../BENCHMARK.md) for commands and timing boundaries.
`bash measurements/run-linux.sh` expects the frozen closure and its SHA-256
manifest at the repository-independent replay root.
