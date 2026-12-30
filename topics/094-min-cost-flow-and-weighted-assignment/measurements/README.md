# Measured assignment costs

Enumeration won on the two and three row inputs. At four rows it won
only on first use. Hungarian won the other comparisons, including the
sparse inputs. Both machines chose the same solver in every row below.

## Reproduction

From the topic directory on Linux with Rust 1.93.0, Python 3.9 or
newer, taskset, rustup and objdump, use a fresh output directory.

```sh
bash measurements/native.sh /tmp/assignment-094-run
python3 measurements/reduce.py /tmp/assignment-094-run
```

See [the fixed design](../BENCHMARK.md) and [external archive hashes](EVIDENCE_RECEIPT.json).
Both hosts ran Linux 6.12.120 on CPU 0 with Rust 1.93.0, edition 2024,
optimization level 3 and target-cpu native. The Arm host exposed 64
Neoverse V1 logical CPUs. The Intel Xeon Platinum 8488C host exposed
192. Each archive contains the source manifest, CPU features, toolchain,
linked images, disassembly, six passing tests, example, workload totals,
174 process samples and the reduction. Replaying both reductions and
an independent paired check agreed on medians, ranges, position counts
and all decisions. All processes completed.

## Microseconds per solve

Each cell gives the median [minimum, maximum] across six processes.
Warm uses the within-process mean. Each call builds and drops all solver
storage. Input generation and validation are separate. A dash means
enumeration exceeded the declared size limit. Control rows compare a
second copy of Hungarian in the Flow column. Neither control split.

## Arm

| Matrix | Call | Enum | Hungarian | Flow or control copy | Choice |
|---|---|---:|---:|---:|---|
| 2-trap | first | 0.697 [0.584, 0.838] | 1.107 [0.961, 1.220] | 3.656 [3.419, 3.956] | Enum |
| 2-trap | warm | 0.078 [0.076, 0.079] | 0.202 [0.200, 0.207] | 0.454 [0.450, 0.460] | Enum |
| 3-dense | first | 0.754 [0.724, 1.016] | 1.537 [1.273, 1.649] | 4.378 [4.161, 5.355] | Enum |
| 3-dense | warm | 0.146 [0.143, 0.149] | 0.252 [0.250, 0.261] | 0.726 [0.718, 0.736] | Enum |
| 4-dense | first | 1.086 [1.016, 1.176] | 1.363 [1.211, 1.585] | 5.174 [4.596, 5.593] | Enum |
| 4-dense | warm | 0.462 [0.457, 0.464] | 0.284 [0.283, 0.288] | 1.091 [1.088, 1.127] | Hung |
| 6-dense | first | 12.982 [12.836, 13.046] | 2.643 [2.413, 3.061] | 8.737 [7.178, 9.667] | Hung |
| 6-dense | warm | 12.304 [12.290, 12.480] | 0.477 [0.474, 0.491] | 2.228 [2.186, 2.258] | Hung |
| 7-sparse | first | 4.232 [3.308, 4.562] | 3.452 [3.104, 3.633] | 9.819 [7.232, 10.067] | Hung |
| 7-sparse | warm | 1.371 [1.368, 1.424] | 0.498 [0.494, 0.541] | 2.183 [2.170, 2.198] | Hung |
| 16-dense | first | - | 9.529 [5.774, 9.763] | 56.208 [38.523, 57.862] | Hung |
| 16-dense | warm | - | 3.946 [3.840, 4.066] | 21.997 [20.590, 22.249] | Hung |
| 64-dense | first | - | 140.658 [137.368, 141.318] | 1660.525 [1648.556, 1987.997] | Hung |
| 64-dense | warm | - | 125.965 [125.294, 127.576] | 1427.226 [1418.821, 1437.837] | Hung |
| 128-dense | first | - | 654.043 [650.398, 662.521] | 11168.316 [10813.296, 11323.240] | Hung |
| 128-dense | warm | - | 646.260 [645.301, 653.556] | 10640.531 [10561.049, 10733.220] | Hung |
| 128-ties | first | - | 3677.279 [3637.367, 3743.611] | 16450.290 [16424.907, 16494.652] | Hung |
| 128-ties | warm | - | 3707.288 [3628.938, 3751.105] | 20285.032 [20112.654, 20554.861] | Hung |
| 128-diagonal | first | - | 62.461 [61.726, 63.294] | 10107.005 [10044.708, 10127.100] | Hung |
| 128-diagonal | warm | - | 60.064 [59.273, 60.503] | 11558.219 [11462.839, 11639.680] | Hung |
| 128-sparse | first | - | 158.921 [155.817, 160.063] | 996.423 [990.380, 1008.369] | Hung |
| 128-sparse | warm | - | 151.589 [150.086, 175.832] | 960.240 [957.663, 966.929] | Hung |
| 16-control | first | - | 4.750 [4.675, 5.316] | 4.819 [4.702, 9.743] | unresolved |
| 16-control | warm | - | 3.872 [3.848, 3.900] | 3.886 [3.857, 4.045] | unresolved |

## x86-64

| Matrix | Call | Enum | Hungarian | Flow or control copy | Choice |
|---|---|---:|---:|---:|---|
| 2-trap | first | 0.709 [0.636, 0.888] | 1.448 [1.385, 1.530] | 4.617 [4.173, 4.803] | Enum |
| 2-trap | warm | 0.069 [0.060, 0.089] | 0.208 [0.165, 0.216] | 0.463 [0.394, 0.518] | Enum |
| 3-dense | first | 0.898 [0.785, 1.015] | 1.708 [1.692, 2.015] | 5.510 [5.043, 6.797] | Enum |
| 3-dense | warm | 0.144 [0.130, 0.154] | 0.270 [0.222, 0.422] | 0.876 [0.683, 0.928] | Enum |
| 4-dense | first | 1.204 [1.119, 1.318] | 1.820 [1.691, 2.111] | 6.628 [6.401, 8.415] | Enum |
| 4-dense | warm | 0.413 [0.375, 0.452] | 0.321 [0.225, 0.341] | 1.160 [0.982, 1.885] | Hung |
| 6-dense | first | 11.328 [11.144, 11.530] | 3.369 [3.350, 3.444] | 10.799 [10.634, 11.047] | Hung |
| 6-dense | warm | 10.283 [10.144, 10.430] | 0.368 [0.366, 0.373] | 2.087 [2.081, 2.265] | Hung |
| 7-sparse | first | 4.571 [4.278, 4.767] | 4.043 [3.937, 4.328] | 11.036 [10.900, 12.034] | Hung |
| 7-sparse | warm | 1.120 [1.112, 1.124] | 0.412 [0.407, 0.424] | 2.315 [2.300, 2.511] | Hung |
| 16-dense | first | - | 11.230 [10.796, 12.655] | 60.175 [56.262, 67.244] | Hung |
| 16-dense | warm | - | 3.138 [3.121, 3.184] | 20.211 [19.924, 20.576] | Hung |
| 64-dense | first | - | 150.482 [149.219, 152.720] | 1689.082 [1666.568, 1710.440] | Hung |
| 64-dense | warm | - | 122.543 [117.770, 130.045] | 1519.672 [1509.880, 1564.790] | Hung |
| 128-dense | first | - | 665.117 [652.671, 672.809] | 11544.095 [11510.865, 11718.188] | Hung |
| 128-dense | warm | - | 655.240 [647.602, 664.715] | 11125.166 [11072.585, 11227.892] | Hung |
| 128-ties | first | - | 3147.997 [3094.605, 3242.697] | 20125.739 [20064.432, 20154.966] | Hung |
| 128-ties | warm | - | 3122.737 [3117.919, 3171.903] | 22295.058 [22246.590, 22342.435] | Hung |
| 128-diagonal | first | - | 60.397 [59.838, 71.599] | 12394.493 [12356.905, 12514.444] | Hung |
| 128-diagonal | warm | - | 57.466 [55.348, 68.410] | 13308.235 [13234.718, 13377.070] | Hung |
| 128-sparse | first | - | 161.324 [159.384, 165.024] | 813.770 [813.116, 872.708] | Hung |
| 128-sparse | warm | - | 146.679 [145.839, 150.405] | 777.181 [770.394, 792.298] | Hung |
| 16-control | first | - | 12.162 [11.454, 12.624] | 11.559 [7.543, 12.220] | unresolved |
| 16-control | warm | - | 3.136 [3.125, 3.189] | 3.143 [3.117, 3.171] | unresolved |

## Work per call

Enum tries available columns, Hungarian inspects unvisited cells and Flow scans residual records. Units differ. Counts agreed across both builds.

| Matrix | Enum | Hungarian | Flow |
|---|---:|---:|---:|
| 2-trap | 4 | 5 | 25 |
| 3-dense | 15 | 14 | 69 |
| 4-dense | 64 | 22 | 106 |
| 6-dense | 1956 | 59 | 281 |
| 7-sparse | 339 | 73 | 285 |
| 16-dense | - | 761 | 4336 |
| 64-dense | - | 18605 | 236081 |
| 128-dense | - | 100027 | 1851151 |
| 128-ties | - | 707264 | 4243456 |
| 128-diagonal | - | 16384 | 2146432 |
| 128-sparse | - | 45191 | 65436 |

The tied and unique-diagonal 128-row tables have the same dimensions
and density. Hungarian inspects 707,264 cells with ties and 16,384
with the cheap diagonal. This implementation keeps the first minimum,
so equal slacks can extend the search through occupied columns. The
counts measure work. They do not isolate its contribution to latency.

The linked images retain distinct enumeration, Hungarian and flow
routines. For positive n the source requests two vector buffers in
enumeration, seven in Hungarian and nine in the complete flow path
(including the heap, original arcs and result). The flow conversion
counts allowed pairs in one matrix pass and builds arcs in another.
For n=128 the input has 16,384 optional 32-bit costs. Dense conversion
uses 16,640 arcs, 33,280 residual records and space for 33,281 heap
entries. Three neighbors per row reduce those counts to 640, 1,280
and 1,281. These are logical buffer and capacity counts. Actual allocator
traffic, cache behavior and peak resident bytes remain unmeasured.
