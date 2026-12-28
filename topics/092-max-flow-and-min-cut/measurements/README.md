# Measured maximum flow

The [receipt](EVIDENCE_RECEIPT.json) identifies the source, builds, hosts,
environment hashes, manifests and native archives relative to the automation
evidence store. Both hosts verified the same topic archive, passed eight
tests and validated all 36 solver preflights. Each also ran the later
isolated balance test against its original library. Timing used the original
benchmark throughout. Independent reduction matched every decision, order
balance, median and range across 648 child processes.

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

| Host | Graph | Call | Edmonds-Karp | Dinic | EK copy | Pick |
|---|---|---|---:|---:|---:|---|
| arm | repair | first | 4.28 [3.79, 5.03] | 4.71 [4.50, 5.27] | 4.26 [3.42, 4.79] | unresolved |
| arm | repair | warm | 0.56 [0.52, 0.78] | 0.70 [0.64, 0.72] | 0.55 [0.51, 0.59] | EK |
| arm | ordered | first | 3.99 [3.76, 4.21] | 4.07 [3.76, 5.19] | 4.07 [3.62, 4.52] | unresolved |
| arm | ordered | warm | 0.52 [0.50, 0.77] | 0.56 [0.53, 0.59] | 0.52 [0.51, 0.56] | unresolved |
| arm | closed | first | 4.06 [3.75, 37.34] | 4.15 [3.78, 5.49] | 4.11 [3.73, 4.56] | unresolved |
| arm | closed | warm | 0.53 [0.47, 0.56] | 0.59 [0.56, 0.64] | 0.51 [0.50, 0.55] | EK |
| arm | two | first | 2.46 [2.20, 7.43] | 2.58 [2.23, 2.88] | 2.36 [2.16, 2.68] | unresolved |
| arm | two | warm | 0.42 [0.40, 0.48] | 0.47 [0.44, 0.54] | 0.41 [0.40, 0.44] | unresolved |
| arm | eight | first | 4.58 [4.43, 5.10] | 4.35 [4.06, 4.84] | 4.78 [4.54, 5.24] | unresolved |
| arm | eight | warm | 0.89 [0.84, 0.95] | 0.93 [0.90, 1.01] | 0.90 [0.82, 0.93] | unresolved |
| arm | wide | first | 154.44 [148.09, 189.97] | 37.59 [33.73, 41.02] | 154.44 [151.43, 163.76] | Dinic |
| arm | wide | warm | 135.38 [133.42, 3475.55] | 21.30 [21.07, 21.62] | 135.45 [134.11, 138.32] | Dinic |
| arm | sparse | first | 82.58 [81.19, 87.71] | 29.12 [27.79, 33.33] | 88.28 [82.10, 89.63] | Dinic |
| arm | sparse | warm | 69.43 [69.03, 71.82] | 16.04 [15.87, 16.23] | 69.72 [67.92, 71.49] | Dinic |
| arm | dense | first | 1209.47 [978.16, 2088.40] | 460.92 [333.87, 1642.57] | 1346.99 [947.03, 2208.57] | Dinic |
| arm | dense | warm | 753.83 [736.01, 4087.19] | 122.99 [119.66, 136.79] | 762.19 [742.55, 4090.67] | Dinic |
| arm | skew | first | 5814.53 [5418.86, 15612.52] | 584.51 [365.17, 1337.81] | 5771.23 [5053.61, 15945.36] | Dinic |
| arm | skew | warm | 5010.77 [4760.05, 11541.72] | 166.20 [164.23, 190.80] | 4809.53 [4732.14, 8827.09] | Dinic |
| arm | chain | first | 576.05 [459.93, 1719.48] | 1031.19 [505.53, 2501.98] | 491.57 [456.81, 1630.88] | unresolved |
| arm | chain | warm | 812.26 [338.48, 1607.59] | 878.01 [381.35, 4869.25] | 644.44 [334.52, 934.31] | unresolved |
| arm | early | first | 99.75 [91.25, 126.28] | 111.75 [109.69, 121.68] | 99.47 [91.75, 106.46] | unresolved |
| arm | early | warm | 46.48 [46.32, 47.84] | 63.14 [62.31, 1995.11] | 46.90 [46.15, 47.26] | EK |
| arm | late | first | 101.44 [97.28, 105.55] | 113.43 [111.09, 124.91] | 99.93 [98.27, 113.76] | unresolved |
| arm | late | warm | 49.20 [48.65, 3389.28] | 62.40 [62.05, 63.21] | 49.45 [48.78, 49.87] | EK |
| x86 | repair | first | 3.48 [3.28, 4.29] | 3.76 [3.68, 4.05] | 3.39 [3.19, 3.65] | EK |
| x86 | repair | warm | 0.51 [0.46, 0.61] | 0.60 [0.55, 0.71] | 0.49 [0.44, 0.58] | unresolved |
| x86 | ordered | first | 3.35 [3.24, 4.04] | 3.48 [3.29, 5.35] | 3.29 [3.15, 3.36] | unresolved |
| x86 | ordered | warm | 0.51 [0.41, 0.63] | 0.52 [0.48, 0.89] | 0.47 [0.40, 0.52] | unresolved |
| x86 | closed | first | 3.29 [3.11, 4.21] | 3.48 [3.36, 4.24] | 3.34 [3.20, 5.17] | unresolved |
| x86 | closed | warm | 0.47 [0.40, 0.62] | 0.58 [0.46, 0.68] | 0.49 [0.40, 0.52] | unresolved |
| x86 | two | first | 1.93 [1.88, 1.99] | 2.00 [1.96, 2.08] | 1.90 [1.84, 2.13] | unresolved |
| x86 | two | warm | 0.43 [0.36, 0.47] | 0.43 [0.39, 0.50] | 0.42 [0.35, 0.47] | unresolved |
| x86 | eight | first | 3.94 [3.79, 4.20] | 3.85 [3.76, 4.89] | 4.06 [3.87, 5.12] | unresolved |
| x86 | eight | warm | 0.75 [0.70, 0.91] | 0.81 [0.68, 1.17] | 0.75 [0.72, 1.14] | unresolved |
| x86 | wide | first | 124.85 [123.32, 162.33] | 28.80 [28.24, 31.48] | 124.80 [123.02, 200.37] | Dinic |
| x86 | wide | warm | 111.03 [109.29, 149.68] | 15.03 [14.70, 20.39] | 110.24 [109.39, 176.39] | Dinic |
| x86 | sparse | first | 71.78 [67.81, 83.74] | 24.53 [23.85, 33.56] | 73.55 [68.64, 102.34] | Dinic |
| x86 | sparse | warm | 58.14 [54.38, 72.07] | 12.28 [11.56, 21.32] | 58.37 [55.99, 213.51] | Dinic |
| x86 | dense | first | 944.12 [861.98, 1185.12] | 252.22 [240.26, 314.51] | 924.93 [888.31, 1057.82] | Dinic |
| x86 | dense | warm | 787.96 [702.94, 792.70] | 111.63 [108.04, 353.48] | 794.57 [762.91, 814.21] | Dinic |
| x86 | skew | first | 4297.76 [3961.32, 4972.30] | 300.55 [281.89, 346.51] | 4248.94 [3963.03, 4947.81] | Dinic |
| x86 | skew | warm | 4377.89 [4042.87, 4669.16] | 151.88 [147.16, 157.40] | 4422.70 [3804.07, 4521.48] | Dinic |
| x86 | chain | first | 387.73 [370.41, 561.12] | 421.05 [396.39, 555.57] | 390.01 [367.75, 507.29] | unresolved |
| x86 | chain | warm | 283.63 [276.10, 580.64] | 314.21 [306.88, 417.21] | 281.08 [276.09, 386.81] | unresolved |
| x86 | early | first | 80.40 [78.62, 95.31] | 98.21 [96.45, 102.68] | 80.10 [78.34, 88.61] | EK |
| x86 | early | warm | 39.81 [38.19, 43.33] | 56.93 [55.88, 65.96] | 39.26 [38.34, 39.75] | EK |
| x86 | late | first | 81.84 [81.12, 86.01] | 97.41 [95.89, 129.74] | 82.39 [81.37, 89.73] | EK |
| x86 | late | warm | 41.93 [40.98, 51.46] | 57.28 [55.81, 76.10] | 42.09 [41.27, 49.25] | EK |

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
the slow warm EK process on Arm wide.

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
