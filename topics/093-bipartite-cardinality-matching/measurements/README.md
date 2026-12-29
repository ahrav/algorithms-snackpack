# Measurements for Topic 093

At 1,024 jobs the same graph reverses the warm winner on both hosts.
With each job's own slot first, use Single. With the preceding slot first,
use Layered. The former ordering lets Single finish in 1,024 probes. The
latter makes it inspect 1,048,576 entries. Layered needs 4,094 in the
latter order. Density alone also fails to predict the result. Compare
dense and diagonal on the complete 256 by 256 graph.

## Protocol and limits

The [receipt](EVIDENCE_RECEIPT.json) records the exact topic source,
builds, manifests and external archive paths relative to the automation
evidence store. Both hosts passed seven tests and all 33 candidate
preflights per host. The independent reduction checked every paired
decision, median, range and position balance. All 594 processes returned.
No identical-label comparison met the split rule.

Arm used Neoverse V1 with 64 available logical CPUs. x86 used Xeon
Platinum 8488C with 192. Both ran Linux 6.12.120, Rust 1.99.0, edition
2024, opt-level 3 and target-cpu native. Each ran on logical CPU zero
without exclusive reservation. The linked disassemblies have separate
solve and profile routines. The counters come from separate calls.
There is one build per host. Timing cannot attribute cache, predictor
or instruction effects.

## Time per solve

Microseconds, median [minimum, maximum] of nine process observations.
First includes one call on resident input. Warm is the per-process mean
of three calls after three earlier calls. Both include allocation,
ID checks, matching, cover construction and teardown. Copy repeats
Single. A win needs at least 5% less time in eight of nine pairs against
each opposing label. See the [protocol](../BENCHMARK.md).

## Arm

| Shape | Call | Single | Layered | Copy | Selection |
|---|---|---:|---:|---:|---|
| tiny | first | 1.07 [1.01, 1.18] | 1.61 [1.53, 1.83] | 1.10 [1.01, 1.42] | Single |
| tiny | warm | 0.35 [0.31, 0.51] | 0.44 [0.42, 0.50] | 0.33 [0.31, 0.36] | Single |
| small | first | 2.43 [2.27, 3.07] | 1.35 [1.31, 1.47] | 2.57 [2.31, 3.49] | Layered |
| small | warm | 1.77 [1.72, 1.93] | 0.59 [0.56, 0.64] | 1.75 [1.70, 1.88] | Layered |
| medium | first | 92.37 [91.68, 92.80] | 4.04 [3.88, 6.16] | 92.00 [91.70, 93.71] | Layered |
| medium | warm | 91.01 [90.67, 94.83] | 2.37 [2.34, 2.39] | 91.15 [90.70, 95.05] | Layered |
| easy | first | 17.84 [17.74, 22.53] | 24.36 [23.61, 26.64] | 17.94 [17.68, 19.20] | Single |
| easy | warm | 9.23 [9.16, 10.64] | 14.18 [14.12, 14.47] | 9.25 [9.14, 10.07] | Single |
| contested | first | 5762.22 [5736.57, 5850.53] | 27.04 [26.62, 27.13] | 5747.81 [5702.53, 6064.04] | Layered |
| contested | warm | 5758.78 [5720.59, 5824.61] | 16.93 [16.77, 17.24] | 5734.63 [5717.39, 5810.21] | Layered |
| duplicates | first | 8507.58 [8415.94, 8850.26] | 35.43 [33.80, 38.66] | 8510.56 [8439.03, 8560.78] | Layered |
| duplicates | warm | 8507.62 [8399.94, 9051.20] | 21.33 [21.17, 21.65] | 8460.12 [8386.09, 8537.45] | Layered |
| sparse | first | 24.75 [23.95, 31.12] | 35.92 [35.11, 38.20] | 24.45 [24.26, 30.11] | Single |
| sparse | warm | 10.00 [9.95, 11.17] | 20.39 [19.96, 20.77] | 10.02 [9.97, 10.75] | Single |
| dense | first | 7681.90 [7641.61, 27745.42] | 153.27 [152.36, 166.04] | 7671.69 [7621.02, 7753.76] | Layered |
| dense | warm | 7634.48 [7603.76, 7689.61] | 145.12 [144.41, 146.53] | 7633.43 [7601.83, 7681.52] | Layered |
| diagonal | first | 23.55 [23.16, 25.54] | 70.40 [69.72, 609.57] | 23.52 [22.82, 24.65] | Single |
| diagonal | warm | 18.76 [18.10, 19.20] | 64.92 [64.60, 65.59] | 18.97 [18.26, 19.76] | Single |
| scarce | first | 2836.69 [2810.66, 2853.61] | 202.63 [200.43, 215.85] | 2833.75 [2815.36, 2855.52] | Layered |
| scarce | warm | 2813.09 [2810.47, 2978.26] | 192.83 [192.47, 196.78] | 2813.72 [2806.23, 2880.72] | Layered |
| deep | first | 574.99 [563.06, 617.68] | 821.18 [804.75, 860.39] | 581.98 [566.11, 1510.39] | Single |
| deep | warm | 477.46 [469.26, 489.20] | 724.55 [713.41, 770.54] | 479.85 [473.37, 539.33] | Single |

## x86

| Shape | Call | Single | Layered | Copy | Selection |
|---|---|---:|---:|---:|---|
| tiny | first | 1.47 [1.42, 1.87] | 2.07 [1.98, 2.53] | 1.48 [1.44, 1.78] | Single |
| tiny | warm | 0.29 [0.29, 0.40] | 0.48 [0.36, 0.59] | 0.31 [0.27, 3.79] | unresolved |
| small | first | 3.50 [3.09, 4.08] | 1.71 [1.62, 2.02] | 3.36 [2.37, 4.22] | Layered |
| small | warm | 1.59 [1.48, 1.89] | 0.53 [0.47, 0.65] | 1.53 [1.47, 1.92] | Layered |
| medium | first | 83.30 [82.39, 93.97] | 4.08 [3.99, 4.73] | 83.21 [82.48, 85.94] | Layered |
| medium | warm | 79.59 [79.34, 84.71] | 1.95 [1.90, 2.31] | 79.50 [79.34, 83.22] | Layered |
| easy | first | 19.05 [17.04, 25.50] | 23.12 [22.21, 33.71] | 17.72 [16.96, 22.73] | unresolved |
| easy | warm | 6.79 [6.06, 10.14] | 11.14 [10.68, 17.94] | 6.62 [6.36, 9.46] | Single |
| contested | first | 5391.53 [5305.67, 6260.56] | 29.50 [25.88, 39.00] | 5530.17 [5189.50, 6080.85] | Layered |
| contested | warm | 5439.28 [5288.15, 5811.36] | 14.25 [13.91, 19.40] | 5382.27 [5245.28, 5587.52] | Layered |
| duplicates | first | 8003.09 [7545.07, 9406.49] | 35.86 [32.81, 51.01] | 7949.39 [7500.87, 9114.76] | Layered |
| duplicates | warm | 7898.20 [7680.11, 8989.00] | 18.86 [18.70, 28.16] | 8131.12 [7448.99, 8736.41] | Layered |
| sparse | first | 22.96 [22.01, 24.21] | 32.32 [31.65, 51.59] | 22.44 [22.25, 26.38] | Single |
| sparse | warm | 9.16 [8.85, 10.06] | 17.74 [17.01, 26.68] | 9.47 [9.15, 10.84] | Single |
| dense | first | 6806.73 [6754.72, 7437.78] | 150.92 [148.78, 200.14] | 7089.08 [6738.62, 7254.82] | Layered |
| dense | warm | 6876.15 [6754.62, 7084.94] | 147.97 [144.39, 213.85] | 6790.44 [6741.08, 7649.33] | Layered |
| diagonal | first | 31.65 [30.83, 50.51] | 76.17 [75.27, 113.36] | 31.57 [31.09, 46.08] | Single |
| diagonal | warm | 27.63 [26.35, 40.88] | 71.47 [71.10, 102.41] | 27.61 [27.30, 34.62] | Single |
| scarce | first | 2619.02 [2589.95, 3411.01] | 174.99 [172.59, 470.08] | 2676.78 [2599.60, 3173.33] | Layered |
| scarce | warm | 2748.82 [2588.78, 2908.59] | 169.43 [162.49, 195.21] | 2629.78 [2585.88, 2908.21] | Layered |
| deep | first | 560.62 [534.97, 639.69] | 797.10 [771.11, 932.48] | 579.90 [526.38, 622.70] | Single |
| deep | warm | 419.61 [414.69, 451.16] | 658.58 [646.98, 707.85] | 421.70 [415.33, 436.22] | Single |

## Work per solve

Counts agree between hosts. Pairs show Single / Layered. Rounds are root
attempts / productive phases. Probes combine layer and path scans and
exclude the separate cover scan and ID validation. Writes count jobs
assigned while flipping paths. Buffer requests and payload bytes follow
the vector layout and exclude input, stack and allocator overhead.
All graphs fill every slot.

| Shape | Jobs | Slots | Edges | Rounds | Probes | Cover scans | Writes | Buffers | Bytes |
|---|---:|---:|---:|---|---|---:|---|---:|---:|
| tiny | 6 | 5 | 8 | 6 / 2 | 11 / 32 | 2 | 7 / 7 | 7 | 243 |
| small | 16 | 16 | 31 | 16 / 1 | 256 / 62 | 0 | 16 / 16 | 7 | 672 |
| medium | 128 | 128 | 255 | 128 / 1 | 16384 / 510 | 0 | 128 / 128 | 7 | 5376 |
| easy | 1024 | 1024 | 2047 | 1024 / 1 | 1024 / 3071 | 0 | 1024 / 1024 | 7 | 43008 |
| contested | 1024 | 1024 | 2047 | 1024 / 1 | 1048576 / 4094 | 0 | 1024 / 1024 | 7 | 43008 |
| duplicates | 1024 | 1024 | 4093 | 1024 / 1 | 2095105 / 7163 | 0 | 1024 / 1024 | 7 | 43008 |
| sparse | 1024 | 1024 | 8192 | 1024 / 1 | 1024 / 9216 | 0 | 1024 / 1024 | 7 | 43008 |
| dense | 256 | 256 | 65536 | 256 / 1 | 2829056 / 98432 | 0 | 32896 / 256 | 7 | 10752 |
| diagonal | 256 | 256 | 65536 | 256 / 1 | 256 / 65792 | 0 | 256 / 256 | 7 | 10752 |
| scarce | 1024 | 32 | 32768 | 1024 / 1 | 1053536 / 97808 | 32768 | 528 / 32 | 7 | 34080 |
| deep | 16384 | 16384 | 32767 | 16384 / 2 | 49150 / 114685 | 0 | 32767 / 32767 | 7 | 688128 |

## Replay from this topic directory

Use Linux with the Rust 1.99.0 toolchain, Python 3.9 or newer, taskset,
lscpu and objdump. Choose an unused output directory.

```sh
bash measurements/native.sh /tmp/matching-093
python3 -B measurements/reduce.py /tmp/matching-093/times.csv
```

The archive preserves every raw duration and the exact environment.
A replay can differ under other compiler versions, clocks and loads.
Do not apply these selections to an unmeasured distribution.
