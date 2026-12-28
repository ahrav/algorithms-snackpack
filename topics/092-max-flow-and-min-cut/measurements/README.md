# Measured maximum flow

The [receipt](EVIDENCE_RECEIPT.json) identifies the source, builds, hosts,
environment hashes, manifests and native archives relative to the automation
evidence store. Both hosts verified the same topic archive per build, passed eight tests and validated all 36
preflight rows. Both passed the additional balance test with both libraries.
Cargo supplies a --bench flag that the first driver parsed as a number.
The native runner passes only numeric solver IDs. After correcting the
parser, we repeated the same protocol once. All other measured source
files match. Each build used 324 processes per host. An independent
reduction verified every decision, label position, median and range.

Arm used Neoverse V1 with 64 available logical CPUs. x86 used Xeon
Platinum 8488C with 192 available. Both ran Linux 6.12.120, rustc 1.99.0,
edition 2024, opt-level 3 and target-cpu native. Each timed child ran on
logical CPU 0. No exclusive reservation. The separate observations retain
host variation and scheduling delays.

## Times

Microseconds per solve, median [minimum, maximum] across nine fresh
processes per label. First is one solve on resident inputs. Warm is the
per-process mean of three solves after three earlier calls. Results include
building, returning and dropping all solver state. Copy repeats EK in the
same binary. Each win needs a 5% lead in eight of nine paired blocks
against both opposing labels as applicable. See the [protocol](../BENCHMARK.md).
All children completed. Neither host showed an identical-label split.

The times and Pick column use the corrected driver. Original records the
first build's independent decision. Of 48 pairs, 44 agree. Four initial
unresolved results favored EK on the repeat. Use the 25 repeated winners
for selection. Retain the other 23 comparisons as unresolved across runs.

| Host | Graph | Call | Edmonds-Karp | Dinic | EK copy | Pick | Original |
|---|---|---|---:|---:|---:|---|---|
| arm | repair | first | 4.07 [3.88, 4.33] | 4.66 [4.05, 5.57] | 4.12 [3.78, 7.03] | unresolved | unresolved |
| arm | repair | warm | 0.55 [0.52, 0.59] | 0.71 [0.65, 0.75] | 0.55 [0.50, 0.66] | EK | EK |
| arm | ordered | first | 4.01 [3.71, 5.20] | 4.39 [3.80, 5.32] | 4.24 [3.84, 4.54] | unresolved | unresolved |
| arm | ordered | warm | 0.51 [0.49, 0.57] | 0.58 [0.56, 0.62] | 0.52 [0.49, 0.57] | EK | unresolved |
| arm | closed | first | 3.94 [3.52, 4.60] | 4.66 [3.62, 5.33] | 4.18 [3.43, 4.66] | unresolved | unresolved |
| arm | closed | warm | 0.50 [0.48, 0.54] | 0.61 [0.57, 0.66] | 0.50 [0.48, 0.56] | EK | EK |
| arm | two | first | 2.30 [1.74, 2.61] | 2.49 [1.83, 2.96] | 2.44 [1.70, 2.61] | unresolved | unresolved |
| arm | two | warm | 0.43 [0.38, 0.54] | 0.46 [0.44, 0.48] | 0.44 [0.40, 0.51] | unresolved | unresolved |
| arm | eight | first | 4.59 [4.12, 5.14] | 4.44 [4.05, 5.20] | 4.77 [4.17, 5.48] | unresolved | unresolved |
| arm | eight | warm | 0.86 [0.84, 0.91] | 0.91 [0.85, 1.00] | 0.87 [0.85, 0.95] | unresolved | unresolved |
| arm | wide | first | 153.07 [148.86, 167.94] | 35.09 [32.84, 37.13] | 151.86 [147.81, 161.00] | Dinic | Dinic |
| arm | wide | warm | 135.49 [133.76, 3475.09] | 21.32 [20.86, 21.54] | 135.29 [132.82, 239.00] | Dinic | Dinic |
| arm | sparse | first | 84.59 [82.07, 99.49] | 28.66 [27.47, 29.31] | 88.33 [83.34, 10108.22] | Dinic | Dinic |
| arm | sparse | warm | 69.18 [68.21, 70.83] | 16.02 [15.94, 16.12] | 69.10 [68.69, 74.07] | Dinic | Dinic |
| arm | dense | first | 1150.56 [1015.18, 1409.74] | 372.86 [311.37, 741.34] | 1080.06 [969.92, 1289.02] | Dinic | Dinic |
| arm | dense | warm | 752.70 [737.01, 832.18] | 124.04 [120.52, 132.68] | 754.51 [736.27, 4398.91] | Dinic | Dinic |
| arm | skew | first | 7790.98 [5136.54, 16242.87] | 697.82 [368.69, 1401.44] | 5492.49 [5260.78, 15880.16] | Dinic | Dinic |
| arm | skew | warm | 4774.65 [4713.58, 8040.83] | 165.88 [164.62, 177.39] | 4852.59 [4668.40, 8108.53] | Dinic | Dinic |
| arm | chain | first | 500.31 [453.34, 1677.77] | 720.00 [489.97, 5857.60] | 757.93 [434.19, 11690.33] | unresolved | unresolved |
| arm | chain | warm | 382.67 [339.34, 4298.35] | 665.99 [381.48, 1037.24] | 412.58 [336.35, 1081.20] | unresolved | unresolved |
| arm | early | first | 94.79 [90.54, 102.01] | 117.03 [107.16, 11819.91] | 100.65 [95.01, 108.71] | EK | unresolved |
| arm | early | warm | 46.46 [46.16, 47.80] | 62.80 [62.19, 66.43] | 46.71 [46.18, 47.41] | EK | EK |
| arm | late | first | 98.58 [95.35, 109.81] | 113.09 [111.36, 133.78] | 99.07 [97.11, 106.05] | EK | unresolved |
| arm | late | warm | 49.36 [48.79, 56.36] | 62.73 [62.37, 64.25] | 49.44 [48.70, 53.71] | EK | EK |
| x86 | repair | first | 3.36 [3.22, 4.29] | 3.77 [3.61, 30.61] | 3.34 [3.23, 3.43] | EK | EK |
| x86 | repair | warm | 0.55 [0.46, 0.62] | 0.65 [0.60, 0.84] | 0.52 [0.44, 0.57] | EK | unresolved |
| x86 | ordered | first | 3.26 [3.21, 4.45] | 3.36 [3.26, 13.47] | 3.28 [3.15, 4.33] | unresolved | unresolved |
| x86 | ordered | warm | 0.55 [0.43, 0.64] | 0.53 [0.49, 0.78] | 0.47 [0.43, 0.74] | unresolved | unresolved |
| x86 | closed | first | 3.34 [3.26, 4.03] | 3.44 [3.39, 4.42] | 3.21 [3.16, 4.30] | unresolved | unresolved |
| x86 | closed | warm | 0.49 [0.41, 0.68] | 0.50 [0.45, 0.71] | 0.47 [0.43, 0.65] | unresolved | unresolved |
| x86 | two | first | 1.96 [1.85, 2.51] | 2.02 [1.94, 2.52] | 1.87 [1.81, 2.37] | unresolved | unresolved |
| x86 | two | warm | 0.46 [0.38, 0.52] | 0.51 [0.38, 0.69] | 0.43 [0.37, 0.60] | unresolved | unresolved |
| x86 | eight | first | 4.04 [3.76, 5.36] | 3.82 [3.65, 4.89] | 3.86 [3.65, 5.44] | unresolved | unresolved |
| x86 | eight | warm | 0.86 [0.71, 1.20] | 0.70 [0.64, 1.18] | 0.75 [0.69, 1.15] | unresolved | unresolved |
| x86 | wide | first | 126.73 [123.92, 163.93] | 29.60 [27.90, 40.55] | 125.81 [123.51, 171.04] | Dinic | Dinic |
| x86 | wide | warm | 109.80 [109.19, 129.18] | 15.45 [14.79, 25.25] | 110.86 [109.40, 158.02] | Dinic | Dinic |
| x86 | sparse | first | 72.64 [70.60, 88.95] | 23.98 [23.40, 27.66] | 72.07 [68.63, 142.37] | Dinic | Dinic |
| x86 | sparse | warm | 56.07 [55.25, 75.48] | 11.96 [11.46, 15.83] | 56.41 [55.05, 93.17] | Dinic | Dinic |
| x86 | dense | first | 930.38 [903.05, 1113.75] | 242.54 [236.18, 384.73] | 907.98 [772.00, 1111.09] | Dinic | Dinic |
| x86 | dense | warm | 789.65 [712.59, 813.97] | 111.01 [107.42, 116.06] | 758.91 [733.43, 875.70] | Dinic | Dinic |
| x86 | skew | first | 4337.03 [3980.69, 4828.86] | 287.49 [282.42, 426.85] | 4244.66 [3995.90, 5209.32] | Dinic | Dinic |
| x86 | skew | warm | 4412.21 [3806.84, 4881.45] | 151.73 [148.18, 168.91] | 4411.14 [3811.29, 4771.63] | Dinic | Dinic |
| x86 | chain | first | 379.04 [367.33, 449.82] | 403.56 [394.89, 466.34] | 392.80 [363.94, 504.58] | unresolved | unresolved |
| x86 | chain | warm | 280.90 [276.53, 326.56] | 313.23 [307.79, 324.05] | 283.56 [276.97, 304.14] | unresolved | unresolved |
| x86 | early | first | 80.24 [78.71, 123.09] | 98.08 [96.97, 131.30] | 80.12 [78.97, 99.74] | EK | EK |
| x86 | early | warm | 39.42 [38.29, 58.37] | 57.11 [55.68, 72.38] | 38.80 [38.10, 49.01] | EK | EK |
| x86 | late | first | 82.54 [81.04, 101.42] | 99.89 [96.91, 135.63] | 82.69 [81.32, 97.06] | EK | EK |
| x86 | late | warm | 41.60 [40.66, 51.84] | 61.97 [56.14, 128.91] | 42.56 [41.09, 47.47] | EK | EK |

## Work per solve

Both hosts matched on every count. The two figures in each pair are
Edmonds-Karp then Dinic. Searches include termination. Probes count
neighbor slots read during search and the blocking walk. Buffers and
bytes are derived requests from the instrumented vector layout on 64-bit
targets. They include the returned vectors and exclude input, allocator
overhead and stack space.

| Graph | Vertices | Edges | Value | Searches | Probes | Pushes | Cancellations | Buffers | Bytes |
|---|---:|---:|---:|---|---|---|---|---:|---:|
| repair | 6 | 7 | 2 | 3 / 3 | 24 / 48 | 2 / 2 | 1 / 1 | 14 | 734 |
| ordered | 6 | 7 | 2 | 3 / 2 | 18 / 27 | 2 / 2 | 0 / 0 | 14 | 734 |
| closed | 6 | 7 | 1 | 2 / 2 | 20 / 31 | 1 / 1 | 0 / 0 | 14 | 734 |
| two | 4 | 4 | 2 | 3 / 2 | 10 / 16 | 2 / 2 | 0 / 0 | 12 | 452 |
| eight | 10 | 16 | 8 | 9 / 2 | 88 / 64 | 8 / 8 | 0 / 0 | 18 | 1466 |
| wide | 258 | 512 | 256 | 257 / 2 | 66304 / 2048 | 256 / 256 | 0 / 0 | 266 | 43378 |
| sparse | 194 | 480 | 96 | 97 / 2 | 28221 / 1629 | 96 / 96 | 0 / 0 | 202 | 37938 |
| dense | 194 | 9408 | 96 | 97 / 2 | 465600 / 23856 | 96 / 96 | 0 / 0 | 202 | 537906 |
| skew | 194 | 9408 | 312 | 313 / 2 | 3714904 / 39419 | 312 / 312 | 0 / 0 | 202 | 537906 |
| chain | 4097 | 4096 | 17 | 2 / 2 | 8192 / 16384 | 1 / 1 | 0 / 0 | 4105 | 462905 |
| early | 1026 | 1025 | 1 | 2 / 2 | 2050 / 5124 | 1 / 1 | 0 / 0 | 1034 | 115882 |
| late | 1026 | 1025 | 1 | 2 / 2 | 3074 / 5124 | 1 / 1 | 0 / 0 | 1034 | 115882 |

## Interpretation and replay

Dinic won all 16 wide, sparse, dense and skew comparisons. On wide it
reduced 257 searches to two. With one direct route among dead ends,
EK won all four warmed comparisons and both first calls on x86. With
eight routes Dinic inspected fewer slots yet neither host resolved a
winner. Keep the long chain unresolved. All samples remain, including
the first build’s slow warm EK process on Arm wide.

The linked solve routine on Arm contains low-bit EOR and conditional
select instructions. The x86 routine contains XOR with one and conditional
moves. Both have separate profiling routines. Probe counts support a
work difference. There is no hardware counter attribution or independent
build replication.

Run from the topic directory on Linux with rustup toolchain 1.99.0,
Python 3.9 or newer, taskset, lscpu and objdump. Use an unused directory.

```sh
bash measurements/native.sh /tmp/flow-092
python3 -B measurements/reduce.py /tmp/flow-092/times.csv
rustc +1.99.0 --edition=2024 -C opt-level=3 -C target-cpu=native \
  --extern topic_092=/tmp/flow-092/libtopic_092.rlib \
  --test tests/balance.rs -o /tmp/flow-092/balance
/tmp/flow-092/balance
```

The reducer prints minimum, median and maximum nanoseconds per solve.
A new run measures the current machine. Check the archived source hashes
before comparing it with either historical build.
