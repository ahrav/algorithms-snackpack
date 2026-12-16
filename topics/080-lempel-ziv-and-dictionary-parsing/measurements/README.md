# Exact-source LZ77 measurements

Times are microseconds per complete call, median [minimum, maximum] across six process samples.
Full per-candidate values and work counters are in results.csv. Each cell includes a duplicate control.

| Host | N | Shape | Operation | Fastest median | Selected | Control |
|---|---:|---|---|---|---|---|
| arm | 32 | random | encode | chain4 0.759 [0.743, 0.768] | chain4 | pass |
| arm | 32 | random | decode | chain4 0.121 [0.117, 0.123] | unresolved | pass |
| arm | 32 | run | encode | greedy 0.062 [0.062, 0.063] | greedy | pass |
| arm | 32 | run | decode | chain4 0.107 [0.105, 0.109] | chain4 | pass |
| arm | 32 | trap | encode | greedy 0.219 [0.217, 0.222] | greedy | pass |
| arm | 32 | trap | decode | chain4 0.111 [0.109, 0.111] | chain4 | pass |
| arm | 32 | prefix | encode | greedy 0.485 [0.476, 0.488] | greedy | pass |
| arm | 32 | prefix | decode | chain4 0.107 [0.107, 0.109] | chain4 | pass |
| arm | 512 | random | encode | chain4 3.135 [3.092, 3.387] | chain4 | pass |
| arm | 512 | random | decode | chain4 0.778 [0.774, 0.787] | unresolved | pass |
| arm | 512 | run | encode | chain4 2.938 [2.928, 2.968] | chain4 | pass |
| arm | 512 | run | decode | lazy 0.939 [0.931, 0.946] | unresolved | pass |
| arm | 512 | trap | encode | chain4 2.985 [2.961, 3.200] | unresolved | fail |
| arm | 512 | trap | decode | greedy 0.604 [0.598, 0.614] | unresolved | pass |
| arm | 512 | prefix | encode | chain4 3.302 [3.291, 3.383] | chain4 | pass |
| arm | 512 | prefix | decode | greedy 0.732 [0.719, 0.744] | unresolved | fail |
| arm | 4096 | random | encode | chain4 26.979 [26.293, 27.610] | chain4 | pass |
| arm | 4096 | random | decode | lazy 4.665 [4.626, 4.751] | unresolved | pass |
| arm | 4096 | run | encode | chain4 19.648 [19.536, 19.840] | chain4 | pass |
| arm | 4096 | run | decode | lazy 6.815 [6.795, 6.845] | unresolved | pass |
| arm | 4096 | trap | encode | chain4 19.754 [19.742, 21.212] | chain4 | pass |
| arm | 4096 | trap | decode | lazy 3.631 [3.610, 3.997] | unresolved | pass |
| arm | 4096 | prefix | encode | chain4 22.667 [22.605, 22.841] | chain4 | pass |
| arm | 4096 | prefix | decode | lazy 4.726 [4.691, 4.758] | unresolved | pass |
| x86 | 32 | random | encode | chain4 0.435 [0.426, 0.488] | chain4 | pass |
| x86 | 32 | random | decode | chain4 0.092 [0.086, 0.125] | unresolved | pass |
| x86 | 32 | run | encode | greedy 0.052 [0.049, 0.082] | unresolved | fail |
| x86 | 32 | run | decode | chain4 0.080 [0.078, 0.170] | unresolved | fail |
| x86 | 32 | trap | encode | greedy 0.189 [0.185, 0.192] | greedy | pass |
| x86 | 32 | trap | decode | chain4 0.084 [0.082, 0.086] | chain4 | pass |
| x86 | 32 | prefix | encode | greedy 0.359 [0.349, 0.407] | unresolved | pass |
| x86 | 32 | prefix | decode | chain4 0.091 [0.089, 0.153] | unresolved | pass |
| x86 | 512 | random | encode | chain4 2.639 [2.488, 2.767] | chain4 | pass |
| x86 | 512 | random | decode | greedy 0.766 [0.670, 0.863] | unresolved | fail |
| x86 | 512 | run | encode | chain4 2.625 [2.291, 4.217] | chain4 | pass |
| x86 | 512 | run | decode | chain4 1.130 [1.123, 1.218] | unresolved | fail |
| x86 | 512 | trap | encode | chain4 2.331 [2.316, 2.524] | chain4 | pass |
| x86 | 512 | trap | decode | greedy 0.534 [0.531, 0.554] | unresolved | pass |
| x86 | 512 | prefix | encode | chain4 2.611 [2.572, 2.657] | unresolved | fail |
| x86 | 512 | prefix | decode | chain4 0.645 [0.640, 1.091] | unresolved | fail |
| x86 | 4096 | random | encode | chain4 25.676 [24.802, 30.048] | chain4 | pass |
| x86 | 4096 | random | decode | greedy 5.131 [4.509, 5.412] | unresolved | pass |
| x86 | 4096 | run | encode | chain4 16.840 [16.660, 31.490] | chain4 | pass |
| x86 | 4096 | run | decode | optimal 9.054 [8.301, 9.822] | unresolved | fail |
| x86 | 4096 | trap | encode | chain4 17.109 [16.777, 17.387] | chain4 | pass |
| x86 | 4096 | trap | decode | lazy 3.151 [3.119, 4.571] | unresolved | pass |
| x86 | 4096 | prefix | encode | chain4 19.913 [19.702, 26.079] | unresolved | fail |
| x86 | 4096 | prefix | decode | greedy 4.459 [4.415, 7.692] | unresolved | fail |

## 4096-byte encode details

| Host | Shape | Greedy us | Lazy us | Optimal us | Chain4 us | Encoded bytes G/L/O/C |
|---|---|---:|---:|---:|---:|---|
| arm | random | 537.070 | 537.218 | 509.496 | 26.979 | 8192 / 8192 / 8192 / 8192 |
| arm | run | 268.212 | 575.509 | 16783.850 | 19.648 | 514 / 514 / 514 / 514 |
| arm | trap | 56.825 | 125.735 | 3087.510 | 19.754 | 528 / 526 / 526 / 836 |
| arm | prefix | 177.040 | 274.625 | 761.918 | 22.667 | 2996 / 2996 / 2996 / 3040 |
| x86 | random | 448.815 | 451.595 | 443.272 | 25.676 | 8192 / 8192 / 8192 / 8192 |
| x86 | run | 195.056 | 342.664 | 9392.077 | 16.840 | 514 / 514 / 514 / 514 |
| x86 | trap | 42.804 | 81.548 | 1861.033 | 17.109 | 528 / 526 / 526 / 836 |
| x86 | prefix | 136.534 | 194.253 | 586.222 | 19.913 | 2996 / 2996 / 2996 / 3040 |

Measured source commit: 56897be (full identity in EVIDENCE_RECEIPT.json).
Hosts: Arm rustc 1.98.1 and x86-64 rustc 1.99.0. Kernel 6.12.120-145.219.amzn2023.
Native compiler versions differ, so cross-host differences combine hardware and toolchain effects.
All streams and source hashes verified. Four contract groups passed on each host.
Size-optimal means this fixed-token model. Native counters instrument the measured search.
Timing screens are descriptive. Peak RSS, allocation events, hardware counters and cold-cache behavior remain unmeasured.
One rendered before/during/after figure inspected; the README table and final copy use the same states.

The final bench launcher adds an argument-free smoke path after the measured commit.
All executed source, tests, trace, portfolio and runner bytes remain identical to the measured commit.
The exact experiment uses the example portfolio, so the bench-only guard changes no measured input.
Arm CPU identity: implementer 0x41, part 0xd40, variant 0x1, revision 1.
x86 CPU model: Intel Xeon Platinum 8488C. CPU 0 selected on each host.
