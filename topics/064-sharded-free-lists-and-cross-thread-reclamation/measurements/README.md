# Native measurements

Executable source: `a02a9b2efc629f87945eb9b622fee63836a3f1b7`.
Both hosts verified the scoped source archive before compiling. Each used Rust
1.93.0, opt-level 3, native target features, and four distinct cores (0–3) on
NUMA node 0. Each passed four Rust tests, the handoff example and 15 benchmark
slot-conservation runs. Each measured 180 timed, 120 A/A and 15 warmup processes.

The values are median [25th, 75th percentile] elapsed milliseconds per
process. Setup and teardown sit outside this interval.

| Host | Workload | Central | Direct | Batch | Selection | A/A spread |
| --- | --- | ---: | ---: | ---: | --- | ---: |
| arm | cold | 0.104 [0.093, 0.121] | 0.095 [0.085, 0.098] | 0.098 [0.093, 0.110] | unresolved | 24.2% |
| arm | local | 13.760 [13.455, 14.733] | 2.183 [2.151, 2.196] | 2.164 [2.140, 2.209] | unresolved | 2.8% |
| arm | mixed | 14.340 [13.740, 14.821] | 2.324 [2.286, 2.376] | 2.237 [2.201, 2.251] | unresolved | 4.5% |
| arm | striped | 15.006 [14.520, 16.018] | 6.264 [6.021, 6.546] | 2.371 [2.319, 2.419] | batch | 3.4% |
| arm | hot | 13.574 [13.317, 14.047] | 3.514 [3.412, 3.611] | 2.232 [2.204, 2.256] | batch | 6.6% |
| x86 | cold | 0.081 [0.074, 0.100] | 0.085 [0.073, 0.100] | 0.084 [0.072, 0.098] | unresolved | 36.0% |
| x86 | local | 17.410 [16.101, 18.158] | 1.667 [1.643, 1.735] | 1.791 [1.700, 1.841] | unresolved | 6.5% |
| x86 | mixed | 17.163 [15.920, 18.750] | 2.049 [1.933, 2.150] | 1.909 [1.793, 2.131] | unresolved | 5.4% |
| x86 | striped | 16.474 [14.686, 17.176] | 5.397 [5.321, 5.777] | 2.103 [1.962, 2.155] | batch | 6.5% |
| x86 | hot | 15.537 [15.128, 16.342] | 2.850 [2.711, 3.017] | 1.818 [1.768, 1.915] | batch | 4.6% |

Both sharded paths beat the central baseline in all 12 local and mixed
blocks on both hosts. The direct and batch differences failed the full
selection rule on those shapes. Batching won striped and hot on both hosts.
Cold A/A spread exceeded the declared threshold on both hosts.

| Workload | Central return locks | Direct remote publications | Batch remote publications |
| --- | ---: | ---: | ---: |
| Cold | 96 | 0 | 0 |
| Local | 73,728 | 0 | 0 |
| Mixed | 73,728 | 9,216 | 576 |
| Striped | 73,728 | 73,728 | 4,608 |
| Hot | 73,728 | 18,432 | 1,152 |

The counts exclude owner collection and the common handoff locks. The
archived linked disassembly and a separate whole-process perf smoke run
bound code and counter availability. They do not attribute elapsed time
to coherence traffic or characterize a production allocator.

See [the evidence receipt](EVIDENCE_RECEIPT.json) for archive and binary
hashes, toolchain identity and setup medians. Replay commands and the
selection rule appear in [BENCHMARK.md](../BENCHMARK.md) and the
[topic guide](../README.md).
