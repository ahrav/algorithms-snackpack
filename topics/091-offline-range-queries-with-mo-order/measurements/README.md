# Measurements

The [receipt](EVIDENCE_RECEIPT.json) binds both native runs to the
source commit, nine source files, archive manifests, linked images and
environments. Paths are relative to the automation evidence store.
Both hosts verified the same source archive before extraction. All tests
and 70 preflight rows per machine passed. A second implementation checked
the archived hashes, all position balances, medians and 40 decisions.

Run from this crate on Linux with Rust 1.99.0, Python 3.9, taskset and
objdump. Use a new output directory. The two hosts used CPU 0.
Arm had 64 available CPUs on Neoverse V1. x86 had 192 on Xeon Platinum
8488C. Both used Linux 6.12.120, Rust edition 2024, optimization level 3
and target-cpu=native. The archives include every target feature.

```sh
bash measurements/native.sh /tmp/range091-run
python3 measurements/reduce.py /tmp/range091-run/times.csv
```

## Timings

Each entry gives the median in microseconds per batch. The last column
gives the full seven-round range of the lowest median plan. A plan needs
a 5% lead over every competitor in six of seven paired rounds against
each. Neither identical Scan label beat the other under this rule.
Unresolved rows retain the lowest median for context. All seven ranges
and both labels are in each archive's result file. See [design](../BENCHMARK.md)
for boundary, workload definitions and controls. No failed attempts.

| Host | Shape | Batch | Scan | Input | Classic | Alternate | Snake | Latest | Decision | Lowest median plan and range |
|---|---|---|---:|---:|---:|---:|---:|---:|---|---|
| arm | tiny | first | 0.39 | 0.57 | 0.79 | 0.94 | 0.91 | 1.04 | Scan | Scan 0.34 to 0.43 |
| arm | tiny | warm | 0.17 | 0.18 | 0.20 | 0.20 | 0.21 | 0.60 | unresolved | Scan 0.13 to 0.21 |
| arm | short | first | 29.61 | 20157.13 | 163.78 | 202.44 | 211.54 | 649.02 | Scan | Scan 28.93 to 32.74 |
| arm | short | warm | 18.23 | 20189.74 | 127.02 | 166.83 | 167.07 | 521.19 | Scan | Scan 18.04 to 23.91 |
| arm | medium | first | 414.80 | 20172.47 | 162.94 | 213.90 | 213.53 | 654.79 | Classic | Classic 160.10 to 171.07 |
| arm | medium | warm | 404.03 | 20211.65 | 122.20 | 173.55 | 177.46 | 522.70 | Classic | Classic 119.67 to 124.44 |
| arm | broad | first | 8157.21 | 16240.43 | 1881.19 | 1139.14 | 729.47 | 654.42 | Latest | Latest 649.60 to 661.86 |
| arm | broad | warm | 8128.03 | 16230.60 | 1855.42 | 1103.40 | 704.35 | 519.96 | Latest | Latest 512.21 to 560.55 |
| arm | hot | first | 8258.60 | 17500.78 | 2017.18 | 1199.15 | 761.71 | 648.65 | Latest | Latest 643.31 to 659.63 |
| arm | hot | warm | 8235.75 | 17507.28 | 1982.85 | 1173.83 | 742.40 | 525.35 | Latest | Latest 521.56 to 531.13 |
| arm | few | first | 134.03 | 283.76 | 136.50 | 139.15 | 97.59 | 558.78 | Snake | Snake 97.23 to 145.20 |
| arm | few | warm | 124.51 | 273.19 | 124.24 | 126.96 | 85.64 | 448.02 | Snake | Snake 85.56 to 89.65 |
| arm | many | first | 595.84 | 1191.75 | 676.96 | 739.20 | 650.14 | 241.76 | Latest | Latest 239.37 to 245.62 |
| arm | many | warm | 584.29 | 1175.46 | 570.60 | 612.17 | 538.42 | 192.72 | Latest | Latest 191.07 to 197.50 |
| arm | near | first | 12336.71 | 25.64 | 44.48 | 95.14 | 97.74 | 379.44 | Input | Input 25.39 to 29.22 |
| arm | near | warm | 12308.22 | 14.98 | 21.94 | 62.77 | 62.52 | 273.43 | Input | Input 14.96 to 15.00 |
| arm | jump | first | 25.41 | 60979.82 | 113.00 | 102.46 | 111.37 | 581.76 | Scan | Scan 25.15 to 25.82 |
| arm | jump | warm | 15.29 | 60921.07 | 76.20 | 76.03 | 77.10 | 461.72 | Scan | Scan 15.15 to 15.38 |
| arm | repeat | first | 12349.63 | 28.42 | 46.97 | 48.77 | 48.32 | 433.35 | Input | Input 28.14 to 28.61 |
| arm | repeat | warm | 12360.26 | 18.16 | 24.12 | 24.10 | 25.07 | 326.09 | Input | Input 18.15 to 18.20 |
| x86 | tiny | first | 0.58 | 0.73 | 1.18 | 1.32 | 1.16 | 1.24 | Scan | Scan 0.57 to 0.72 |
| x86 | tiny | warm | 0.18 | 0.20 | 0.23 | 0.27 | 0.24 | 0.68 | unresolved | Scan 0.16 to 0.27 |
| x86 | short | first | 31.15 | 14399.05 | 179.73 | 213.62 | 228.83 | 595.35 | Scan | Scan 29.80 to 32.75 |
| x86 | short | warm | 15.01 | 14509.24 | 111.13 | 151.50 | 158.40 | 495.82 | Scan | Scan 14.64 to 21.87 |
| x86 | medium | first | 372.15 | 15266.50 | 185.35 | 223.55 | 221.35 | 592.58 | Classic | Classic 181.18 to 238.55 |
| x86 | medium | warm | 361.15 | 15248.18 | 113.97 | 148.09 | 157.00 | 489.38 | Classic | Classic 108.13 to 167.49 |
| x86 | broad | first | 7242.56 | 11948.26 | 1485.04 | 919.42 | 607.96 | 598.68 | unresolved | Latest 578.82 to 685.72 |
| x86 | broad | warm | 7294.74 | 11959.25 | 1569.30 | 892.46 | 589.70 | 498.29 | Latest | Latest 492.96 to 525.75 |
| x86 | hot | first | 7995.21 | 11870.94 | 1472.23 | 925.07 | 640.99 | 570.41 | Latest | Latest 533.82 to 625.79 |
| x86 | hot | warm | 7355.00 | 12127.29 | 1552.11 | 875.18 | 615.63 | 462.69 | Latest | Latest 451.55 to 543.75 |
| x86 | few | first | 122.19 | 204.56 | 106.17 | 108.63 | 77.39 | 483.64 | unresolved | Snake 76.17 to 170.77 |
| x86 | few | warm | 111.74 | 196.80 | 94.96 | 106.96 | 64.81 | 418.15 | unresolved | Snake 61.70 to 118.85 |
| x86 | many | first | 562.49 | 948.39 | 779.44 | 824.37 | 726.23 | 251.71 | Latest | Latest 235.19 to 305.33 |
| x86 | many | warm | 532.77 | 921.68 | 642.02 | 705.53 | 591.92 | 180.05 | Latest | Latest 174.01 to 230.53 |
| x86 | near | first | 11138.76 | 29.39 | 45.26 | 94.89 | 100.00 | 329.46 | Input | Input 27.18 to 318.87 |
| x86 | near | warm | 11243.38 | 12.51 | 18.25 | 52.09 | 51.47 | 252.10 | Input | Input 12.36 to 24.65 |
| x86 | jump | first | 26.71 | 42884.30 | 116.01 | 106.13 | 110.75 | 507.35 | Scan | Scan 26.31 to 28.75 |
| x86 | jump | warm | 12.15 | 43021.70 | 65.36 | 65.25 | 64.94 | 419.96 | Scan | Scan 12.11 to 12.16 |
| x86 | repeat | first | 11378.99 | 28.89 | 47.25 | 52.67 | 49.56 | 382.95 | Input | Input 28.35 to 42.10 |
| x86 | repeat | warm | 11375.57 | 13.94 | 20.02 | 19.82 | 19.92 | 305.57 | unresolved | Input 13.66 to 22.98 |

## Work per batch

Columns count ID visits, including both endpoint directions. Latest also
pays tree-cell operations. All figures come from a separate profiled
execution checked against the oracle. Both hosts agreed.

| Shape | Scan | Input | Classic | Alternate | Snake | Latest | Tree cells |
|---|---:|---:|---:|---:|---:|---:|---:|
| tiny | 14 | 32 | 14 | 14 | 14 | 8 | 36 |
| short | 16373 | 22143774 | 32771 | 61336 | 63142 | 16384 | 247847 |
| medium | 519481 | 22134486 | 33929 | 62289 | 66380 | 16384 | 247847 |
| broad | 11050996 | 17825124 | 1915473 | 1070849 | 624642 | 16382 | 246768 |
| hot | 11050996 | 17825124 | 1915473 | 1070849 | 624642 | 16382 | 275383 |
| few | 169165 | 300822 | 136826 | 139856 | 93645 | 16373 | 233620 |
| many | 710934 | 1121441 | 47097 | 45533 | 20499 | 256 | 31033 |
| near | 16777216 | 12286 | 12286 | 16096 | 15644 | 10239 | 154654 |
| jump | 16384 | 67076104 | 32760 | 32760 | 32760 | 16384 | 244780 |
| repeat | 16777216 | 16384 | 16384 | 16384 | 16384 | 12288 | 176450 |

The broad trace used two nonempty vectors and 49,152 bytes for Scan and
Input. Sorted window plans used three and 98,304 bytes. Latest used four
and 196,616 bytes. These are vector capacity bytes including output.
Allocator metadata, stack, input and validation are outside those counts.

On medium ranges the endpoints rise together within each block.
Reversing direction nearly doubled moves. On broad ranges, alternating
at fixed width instead cut moves from 1,915,473 to 1,070,849. Width 364
reduced them further to 624,642. Latest won both warm comparisons there.
Its tree operations have different costs from window moves.

Both linked images contain distinct solve, profile and oracle routines.
Inside solve, Arm uses conditional increments and x86 uses condition
codes for count changes. These instructions establish code shape only.
No cache or branch event attribution. The first call uses resident inputs
and includes allocation. These measurements exclude ID compression,
service queueing and repeated calls with retained scratch storage.
