# Native suffix-array evidence

Each host verified four Rust contracts, including all 9,841 ternary
texts up to length eight, and 768 exact query intervals across the six
benchmark corpora. Every candidate passed the suffix-order recurrence
and the two LCP methods agreed. The runner retained 504 timed processes
and 42 discarded processes per host.

Arm used a 64-core ARM model 1 r1p1 host. x86 used an Intel Xeon Platinum
8488C host. Both pinned measurement processes to logical CPU 0. See the
receipt and archived manifests for complete hardware, toolchain, target
features, compiler flags, hashes and command controls.

Entries are median [first quartile, third quartile] in microseconds. Query
units are 128-pattern batches. Bold indicates the predeclared winner.
A cell with plain values remains unresolved.

## Build

| Corpus | Host | direct | doubling | induced |
|---|---|---:|---:|---:|
| tiny | arm | 0.587 [0.579, 0.592] | 0.591 [0.590, 0.594] | 1.523 [1.518, 1.528] |
| tiny | x86 | 0.822 [0.805, 0.845] | **0.668 [0.642, 0.678]** | 1.615 [1.592, 1.636] |
| wide | arm | 859.024 [855.266, 862.266] | **491.331 [490.378, 497.526]** | 603.442 [600.557, 606.550] |
| wide | x86 | 1505.936 [1491.188, 1534.243] | **642.355 [627.900, 652.134]** | 847.674 [831.457, 858.449] |
| small-alpha | arm | 863.104 [860.115, 865.162] | **778.494 [776.019, 781.791]** | 900.377 [896.395, 905.518] |
| small-alpha | x86 | 1545.783 [1529.264, 1568.258] | **1011.240 [971.726, 1047.127]** | 1293.078 [1271.346, 1298.562] |
| periodic | arm | 38787.264 [38754.037, 38838.081] | 2635.858 [2630.721, 2645.666] | **453.615 [451.537, 457.079]** |
| periodic | x86 | 21803.973 [20686.469, 22249.841] | 3111.699 [3016.140, 3149.657] | **646.988 [601.082, 655.200]** |
| equal | arm | 5009.170 [4987.509, 5150.471] | 2507.799 [2402.103, 2677.197] | **445.087 [428.250, 538.407]** |
| equal | x86 | 2154.947 [2081.916, 2251.946] | 2919.032 [2840.583, 3075.449] | **492.145 [485.333, 516.518]** |
| large | arm | **18117.438 [18091.070, 18261.323]** | 23751.401 [23393.947, 23852.383] | 21667.411 [21380.355, 21939.322] |
| large | x86 | 24323.258 [23410.244, 28948.405] | 39151.033 [37866.801, 40945.740] | 26885.704 [25047.182, 28802.813] |

## Adjacent LCP

| Corpus | Host | adjacent | kasai |
|---|---|---:|---:|
| tiny | arm | **0.098 [0.098, 0.099]** | 0.156 [0.156, 0.157] |
| tiny | x86 | **0.096 [0.096, 0.098]** | 0.171 [0.167, 0.171] |
| wide | arm | **52.770 [52.699, 53.071]** | 122.598 [121.418, 123.871] |
| wide | x86 | 213.880 [213.564, 217.429] | **158.231 [155.606, 160.710]** |
| small-alpha | arm | **169.587 [167.894, 172.549]** | 212.830 [212.427, 219.241] |
| small-alpha | x86 | 273.276 [263.097, 280.182] | 300.253 [241.587, 309.524] |
| periodic | arm | 53985.679 [52640.925, 54942.553] | **82.049 [80.988, 82.199]** |
| periodic | x86 | 54234.763 [52496.438, 59389.034] | **121.928 [118.692, 124.812]** |
| equal | arm | 52183.604 [52119.119, 52323.673] | **75.139 [74.339, 75.649]** |
| equal | x86 | 60685.312 [53165.207, 63245.604] | **103.272 [88.469, 117.630]** |
| large | arm | **1851.140 [1842.017, 1860.743]** | 4465.426 [4438.668, 4498.752] |
| large | x86 | **4413.891 [4332.705, 4766.029]** | 4969.829 [4776.372, 5343.395] |

## Count queries

| Corpus | Host | scan | array |
|---|---|---:|---:|
| tiny | arm | **7.426 [7.387, 7.529]** | 11.155 [11.146, 11.250] |
| tiny | x86 | **7.980 [7.815, 8.226]** | 16.564 [16.434, 16.607] |
| wide | arm | 4665.613 [4660.081, 4673.740] | **36.064 [35.850, 36.133]** |
| wide | x86 | 5144.880 [5016.212, 5473.892] | **54.542 [53.023, 56.373]** |
| small-alpha | arm | 4679.898 [4668.364, 4807.704] | **34.378 [34.288, 34.648]** |
| small-alpha | x86 | 6152.979 [6032.196, 6265.986] | **51.575 [48.929, 52.684]** |
| periodic | arm | 4926.622 [4924.847, 4963.522] | **36.233 [36.024, 36.331]** |
| periodic | x86 | 4791.181 [4756.676, 4818.100] | **43.635 [43.183, 44.348]** |
| equal | arm | 4844.719 [4842.846, 4849.869] | **29.607 [29.538, 29.835]** |
| equal | x86 | 4643.354 [4343.253, 4784.629] | **30.049 [29.454, 30.166]** |
| large | arm | 74641.863 [74549.882, 74676.518] | **288.688 [282.212, 291.489]** |
| large | x86 | 83527.814 [80832.565, 85365.302] | **477.248 [454.308, 491.953]** |

## Diagnostic work counts

| Corpus | Direct-sort comparisons | Direct-sort equal byte pairs | Direct LCP equal byte pairs |
|---|---:|---:|---:|
| tiny | 156 | 1 | 1 |
| wide | 238,910 | 105,342 | 18,008 |
| small-alpha | 239,717 | 734,378 | 101,557 |
| periodic | 243,379 | 1,377,679,970 | 133,963,924 |
| equal | 16,383 | 134,209,536 | 134,209,536 |
| large | 4,884,939 | 3,274,237 | 461,685 |

The counts come from a separate replay and describe algorithmic work.
The periodic sort reread 1.38 billion equal byte pairs, while the fixed
width and induced builders avoid comparing complete suffixes. The sum
of the build median and the resident query-batch median favors the index
for the five larger workloads. This is a first-use estimate for a batch
of 128. The measured boundaries retain generated assembly and exclude
file I/O, peak resident memory, and location output from timing.

Replay from the repository root with:

```bash
python3 topics/074-suffix-arrays-and-lcp/measurements/run.py --output /tmp/suffix-arrays.json
```
