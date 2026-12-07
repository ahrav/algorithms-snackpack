# Measurements

Frozen source `e283b1f2259a55e186cef4753caa0b4c08dcadd3`. Both native runs matched the six runtime file
hashes and the same fixtures and schedule. Each ran four contract groups,
8,192 individual Python-oracle checks, 384 timed processes, 32 discarded
processes and 128 plain/plain controls. Both timed digests matched the
oracle for every process. See the [replay plan](../BENCHMARK.md) and
[raw evidence identities](EVIDENCE_RECEIPT.json).

- Arm. EC2 c7g.16xlarge, CPU implementer 0x41 and part 0xd40, Linux
  6.12.115-140.213.amzn2023.aarch64, 64 available CPUs, Rust 1.98.1.
- x86-64. Intel Xeon Platinum 8488C, Linux 6.12.116-143.222.amzn2023.x86_64,
  192 available CPUs, Rust 1.99.0.

Both used Python 3.9.25, `-C opt-level=3 -C target-cpu=native` and
pinned to CPU 2 on Arm and CPU 2 on x86-64.
The raw environments retain target features and allowed CPU lists.

## Reused queries

Median nanoseconds per warmed query. Ratio is the paired lead/nearest
median rival with a 95% interval. The A/A column is the positive margin
applied to each ratio interval, including the 3% floor.

| Host | Workload | Plain | Delta | Global | Partitioned | Ratio and interval | A/A margin | Selection |
| --- | --- | ---: | ---: | ---: | ---: | --- | ---: | --- |
| arm | tiny-mix | 6.30 | 19.21 | 34.65 | 36.33 | 0.328 [0.326, 0.329] | 3.0% | plain |
| arm | dense-access | 3.67 | 74.99 | 29.57 | 27.54 | 0.133 [0.132, 0.135] | 3.0% | plain |
| arm | dense-pred | 22.69 | 85.37 | 65.28 | 58.38 | 0.390 [0.387, 0.392] | 3.0% | plain |
| arm | uniform-wide-mix | 24.37 | 141.37 | 55.78 | 47.73 | 0.511 [0.502, 0.513] | 3.0% | plain |
| arm | cluster-mix | 24.51 | 83.28 | 64.38 | 37.39 | 0.658 [0.652, 0.663] | 5.9% | plain |
| arm | duplicate-pred | 46.13 | 29.93 | 58.73 | 49.13 | 0.643 [0.643, 0.654] | 3.0% | delta |
| arm | gap-pred | 44.23 | 104.32 | 109.31 | 60.34 | 0.739 [0.730, 0.741] | 4.8% | plain |
| arm | large-mix | 35.31 | 96.39 | 79.33 | 45.57 | 0.771 [0.746, 0.784] | 50.4% | unresolved (plain, partitioned) |
| x86 | tiny-mix | 5.99 | 12.25 | 19.97 | 20.93 | 0.499 [0.488, 0.655] | 44.4% | plain |
| x86 | dense-access | 3.19 | 50.07 | 18.57 | 14.39 | 0.224 [0.221, 0.234] | 4.6% | plain |
| x86 | dense-pred | 20.62 | 86.00 | 42.96 | 54.40 | 0.482 [0.477, 0.543] | 29.4% | plain |
| x86 | uniform-wide-mix | 24.93 | 124.75 | 38.95 | 47.61 | 0.605 [0.578, 0.655] | 13.1% | plain |
| x86 | cluster-mix | 25.08 | 75.76 | 48.08 | 39.04 | 0.606 [0.543, 0.678] | 24.6% | plain |
| x86 | duplicate-pred | 43.62 | 46.47 | 43.29 | 59.49 | 1.001 [0.984, 1.043] | 8.1% | unresolved (global, plain, delta) |
| x86 | gap-pred | 36.74 | 108.31 | 80.33 | 69.24 | 0.529 [0.514, 0.586] | 23.8% | plain |
| x86 | large-mix | 48.63 | 86.75 | 56.23 | 63.42 | 0.872 [0.846, 0.900] | 50.0% | unresolved (plain, global, partitioned) |

## Build, first batch and drop

Median time in microseconds for the modeled first use. Each process sums
its mean build time, first 256-query batch and mean drop time. First
queries ran immediately after construction. Pages and caches were not
evicted. The archive preserves the three measurements individually.

| Host | Workload | Plain | Delta | Global | Partitioned | Selection |
| --- | --- | ---: | ---: | ---: | ---: | --- |
| arm | tiny-mix | 2.09 | 7.38 | 9.69 | 10.33 | plain |
| arm | dense-access | 5.26 | 29.88 | 39.09 | 35.45 | plain |
| arm | dense-pred | 10.50 | 41.11 | 56.71 | 52.70 | plain |
| arm | uniform-wide-mix | 50.24 | 250.74 | 224.98 | 275.26 | plain |
| arm | cluster-mix | 49.89 | 109.24 | 234.75 | 184.03 | plain |
| arm | duplicate-pred | 54.11 | 95.16 | 153.94 | 193.08 | plain |
| arm | gap-pred | 57.29 | 120.82 | 247.57 | 194.50 | plain |
| arm | large-mix | 1165.20 | 1426.22 | 3331.28 | 2758.35 | plain |
| x86 | tiny-mix | 2.20 | 8.06 | 7.15 | 7.47 | plain |
| x86 | dense-access | 3.58 | 25.27 | 35.26 | 29.20 | plain |
| x86 | dense-pred | 9.00 | 34.79 | 51.33 | 41.71 | plain |
| x86 | uniform-wide-mix | 41.78 | 317.14 | 210.91 | 239.28 | plain |
| x86 | cluster-mix | 47.48 | 107.11 | 246.02 | 162.35 | plain |
| x86 | duplicate-pred | 43.72 | 101.69 | 144.88 | 169.96 | plain |
| x86 | gap-pred | 43.89 | 111.28 | 238.22 | 153.46 | plain |
| x86 | large-mix | 1887.54 | 1757.55 | 3199.70 | 2718.83 | unresolved (delta, plain) |

## Retained heap capacity

Both hosts report the same retained bytes and retained allocation counts.
Parentheses give the count of retained allocations. Directory and word
padding are included.

| Workload | Plain | Delta | Global | Partitioned |
| --- | ---: | ---: | ---: | ---: |
| tiny-mix | 192 (1) | 56 (2) | 24 (3) | 144 (4) |
| dense-access | 65,536 (1) | 9,728 (2) | 3,344 (3) | 11,512 (160) |
| dense-pred | 65,536 (1) | 9,728 (2) | 3,344 (3) | 11,512 (160) |
| uniform-wide-mix | 524,288 (1) | 274,432 (2) | 157,720 (3) | 223,000 (1,537) |
| cluster-mix | 524,288 (1) | 77,824 (2) | 133,136 (3) | 83,992 (1,025) |
| duplicate-pred | 524,288 (1) | 77,824 (2) | 9,240 (2) | 77,824 (1,025) |
| gap-pred | 524,288 (1) | 77,824 (2) | 239,632 (3) | 84,496 (1,026) |
| large-mix | 8,388,608 (1) | 1,245,184 (2) | 2,129,936 (3) | 1,342,032 (16,385) |

The plain array leads on six reused workloads on both hosts. Arm
selects delta for duplicate-heavy predecessor. The same x86-64 case
leaves global Elias-Fano, plain and delta unresolved. Plain leads the
median on large mixed queries, with partitioned unresolved on Arm and
global and partitioned unresolved on x86-64. Across all eight cells
delta or global Elias-Fano uses the least retained heap capacity.
Fixed partitioning reduces global capacity on clusters and on the final
outlier, but substantial local metadata offsets some of that gain.

Linked disassembly contains an out-of-line select path on each host
and x86-64 emits popcount instructions. Delta gap reconstruction appears
inline in the query path. The samples do not isolate which instructions
or memory events explain a timing difference. The selection applies to
these four layouts, fixtures and resident query boundaries.
