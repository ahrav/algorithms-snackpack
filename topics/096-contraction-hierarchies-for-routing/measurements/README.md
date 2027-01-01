# First use and warm route timings

Source `b8acdeba427fdb35a60c59cb7cdae9704d9119ec`. The
[receipt](EVIDENCE_RECEIPT.json) names both archives under the Algorithms
automation evidence store. The source tar contains the topic at that
commit. The first link attempt on both hosts required position independent
code for the allocation probe. No timed sample preceded the fix.

From the topic directory on Linux with Rust 1.93.0, cc, binutils, Python 3,
bash and taskset, choose a fresh output directory.

```sh
bash measurements/native.sh /tmp/routes-096-samples
python3 -B measurements/reduce.py /tmp/routes-096-samples
```

Arm used Neoverse V1, CPUs 0 to 63. x86-64 used Xeon Platinum 8488C,
CPUs 0 to 191. Both used CPU 0, Linux 6.12.120 and Rust 1.93.0 with
edition 2024, opt-level 3 and target-cpu native. Full target features,
environment and disassembly are in the archives. The binaries contain
separate route and search routines. The route routine calls search and
contains conditional selects on Arm and conditional moves on x86. These
instructions establish code shape only.

D runs target Dijkstra. ID contracts in numerical order. Sep removes
separators last. The control column under ID is a second copy of D.
Map names start with vertex count. Near pairs are horizontal neighbors.
Far pairs use reflected indices. Ties use unit weights. Line uses a
single row. Hub uses a star centered at vertex zero. See the
[fixed design](../BENCHMARK.md) for scheduling and exclusions.

Both hosts passed nine contract tests and the preflight for every query.
Each completed 156 measured processes. Values are microseconds per route,
median (minimum to maximum) across six processes. First includes build,
one query and teardown. Warm includes output and per-query frees.
Open means the paired 5% and five-of-six screen gave no winner. All
identical-code controls stayed open. Arm control times differed from
the earlier reflected run, so avoid comparing unpaired windows.

On the weighted 576-vertex reflected workload both hosts counted 128,
256 and 256 extra linked malloc or calloc calls for D, ID and Sep per
additional batch of 32. Realloc calls were 252, 427 and 412. These are
differences in separate probe processes. They give no timing attribution.

### Arm

Map | Phase | D | ID | Sep | Choice
---|---|---:|---:|---:|---
16-far | first | 6.006 (5.216 to 6.096) | 29.081 (27.723 to 31.244) | 30.123 (29.701 to 31.129) | D
16-far | warm | 0.475 (0.460 to 0.503) | 0.593 (0.577 to 0.839) | 0.480 (0.457 to 0.639) | open
144-near | first | 21.351 (20.410 to 307.011) | 1290.348 (1207.912 to 1949.237) | 1944.079 (1779.516 to 2093.272) | D
144-near | warm | 0.381 (0.347 to 0.448) | 11.698 (11.095 to 12.503) | 3.274 (3.113 to 4.649) | D
144-far | first | 32.151 (30.330 to 47.556) | 1378.747 (1131.881 to 2417.487) | 1950.471 (1861.999 to 2019.943) | D
144-far | warm | 8.468 (7.763 to 8.871) | 12.832 (11.846 to 13.871) | 3.622 (3.518 to 4.022) | Sep
576-near | first | 83.147 (76.678 to 1594.218) | 4905.771 (4217.361 to 10080.549) | 24899.303 (22824.421 to 43362.273) | D
576-near | warm | 0.458 (0.438 to 0.493) | 44.764 (40.917 to 76.500) | 11.651 (10.826 to 20.146) | D
576-far | first | 125.748 (124.547 to 129.819) | 3653.675 (3538.921 to 10021.139) | 22251.489 (22113.630 to 29211.378) | D
576-far | warm | 39.264 (39.011 to 78.043) | 43.474 (41.172 to 62.815) | 11.660 (11.541 to 11.720) | Sep
576-ties | first | 110.592 (101.401 to 152.168) | 561.382 (555.345 to 610.958) | 3609.821 (3602.614 to 14033.418) | D
576-ties | warm | 22.494 (21.885 to 25.680) | 9.596 (9.543 to 19.327) | 5.625 (5.560 to 15.477) | Sep
512-line | first | 61.766 (59.915 to 64.835) | 227.906 (223.508 to 234.908) | 476.832 (467.791 to 2235.501) | D
512-line | warm | 10.603 (6.465 to 16.232) | 17.625 (11.051 to 21.127) | 4.558 (4.492 to 14.299) | Sep
48-hub | first | 10.058 (8.818 to 11.469) | 5045.962 (4858.743 to 16049.030) | 71.441 (70.734 to 73.718) | D
48-hub | warm | 0.821 (0.810 to 2.068) | 3.165 (3.078 to 6.303) | 0.329 (0.325 to 1.557) | Sep
144-control | first | 32.154 (30.485 to 33.667) | 32.344 (31.291 to 34.589) |  | open
144-control | warm | 17.323 (7.578 to 17.390) | 17.330 (7.584 to 17.381) |  | open

### x86-64

Map | Phase | D | ID | Sep | Choice
---|---|---:|---:|---:|---
16-far | first | 5.363 (5.131 to 5.390) | 28.500 (27.506 to 30.142) | 30.706 (29.692 to 34.884) | D
16-far | warm | 0.412 (0.383 to 0.423) | 0.478 (0.450 to 0.503) | 0.356 (0.349 to 0.364) | Sep
144-near | first | 17.474 (17.035 to 18.637) | 974.908 (971.092 to 1023.439) | 1610.762 (1585.260 to 1759.388) | D
144-near | warm | 0.283 (0.272 to 0.300) | 9.173 (8.506 to 9.600) | 2.006 (1.933 to 2.307) | D
144-far | first | 27.046 (26.500 to 27.433) | 973.054 (968.288 to 990.752) | 1647.880 (1592.664 to 1717.552) | D
144-far | warm | 4.905 (4.781 to 5.087) | 9.376 (8.852 to 9.540) | 2.219 (2.177 to 2.384) | Sep
576-near | first | 77.156 (66.803 to 107.962) | 2922.611 (2725.853 to 3188.825) | 18818.373 (18363.589 to 20691.583) | D
576-near | warm | 0.378 (0.330 to 0.517) | 31.936 (30.821 to 32.639) | 8.855 (8.233 to 10.467) | D
576-far | first | 114.493 (107.695 to 141.178) | 2910.153 (2648.653 to 3940.107) | 19041.599 (18224.009 to 21740.941) | D
576-far | warm | 27.577 (26.571 to 32.749) | 34.058 (31.114 to 38.476) | 9.616 (9.355 to 12.469) | Sep
576-ties | first | 85.790 (83.900 to 89.803) | 483.928 (425.569 to 556.386) | 3034.588 (3011.332 to 3165.256) | D
576-ties | warm | 14.363 (13.973 to 15.309) | 8.608 (8.524 to 8.748) | 3.657 (3.526 to 3.736) | Sep
512-line | first | 54.892 (54.536 to 55.315) | 187.096 (184.642 to 205.841) | 409.275 (403.555 to 448.768) | D
512-line | warm | 7.947 (7.794 to 8.132) | 11.863 (11.815 to 12.619) | 3.241 (3.146 to 3.369) | Sep
48-hub | first | 8.916 (8.354 to 9.058) | 3752.981 (3738.885 to 3865.863) | 59.152 (57.194 to 62.744) | D
48-hub | warm | 0.879 (0.853 to 0.920) | 2.547 (2.513 to 2.641) | 0.227 (0.223 to 0.230) | Sep
144-control | first | 26.925 (26.345 to 27.167) | 27.026 (26.783 to 27.204) |  | open
144-control | warm | 4.860 (4.789 to 4.924) | 4.913 (4.794 to 5.049) |  | open

## Build costs and reuse

Median build time in microseconds. The final column estimates the first trip count at which Sep saves total time over D. Divide extra build time by warm savings, round down and add one. This estimate assumes constant warm times and excludes final index destruction. A blank means the median saving was nonpositive or the comparison was unresolved.

Host | Map | D | ID | Sep | Trips
---|---|---:|---:|---:|---:
arm | 16-far | 2.763 | 26.436 | 27.430 |
arm | 144-near | 15.505 | 1257.763 | 1923.379 |
arm | 144-far | 15.792 | 1346.215 | 1937.754 | 397
arm | 576-near | 67.103 | 4741.993 | 24779.963 |
arm | 576-far | 61.741 | 3541.455 | 22151.917 | 801
arm | 576-ties | 64.668 | 514.306 | 3542.339 | 207
arm | 512-line | 38.219 | 195.826 | 455.274 | 69
arm | 48-hub | 5.083 | 5013.122 | 68.514 | 129
x86 | 16-far | 2.568 | 26.005 | 28.261 | 459
x86 | 144-near | 13.463 | 947.715 | 1598.187 |
x86 | 144-far | 13.511 | 955.721 | 1635.324 | 604
x86 | 576-near | 65.385 | 2803.995 | 18754.650 |
x86 | 576-far | 64.503 | 2814.811 | 18978.215 | 1054
x86 | 576-ties | 55.522 | 449.505 | 2977.867 | 273
x86 | 512-line | 33.440 | 159.137 | 393.156 | 77
x86 | 48-hub | 4.628 | 3728.119 | 56.922 | 81

## Work per map

Both hosts recorded identical counts. Each cell lists D / ID / Sep. Pairs include return trips to the same vertex. Buffer bytes include unused capacity. Scans and output cover 32 queries. Equal costs can yield different lengths.

Map | Candidate pairs | Shortcuts | Bytes | Scans | Roads emitted
---|---|---|---|---|---
16-far | 0 / 63 / 63 | 0 / 10 / 10 | 3200 / 6592 / 6656 | 1102 / 748 / 456 | 128 / 128 / 128
144-near | 0 / 1550 / 2951 | 0 / 366 / 680 | 33408 / 76800 / 134080 | 459 / 12855 / 4495 | 44 / 44 / 44
144-far | 0 / 1550 / 2951 | 0 / 366 / 680 | 33408 / 76800 / 134080 | 12305 / 13029 / 4386 | 384 / 394 / 412
576-near | 0 / 4740 / 21586 | 0 / 1018 / 4146 | 138240 / 306944 / 587968 | 494 / 42364 / 17103 | 40 / 40 / 40
576-far | 0 / 4740 / 21586 | 0 / 1018 / 4146 | 138240 / 306944 / 587968 | 53620 / 42656 / 17245 | 824 / 830 / 908
576-ties | 0 / 2162 / 6300 | 0 / 0 / 1460 | 138240 / 170496 / 318208 | 54945 / 17878 / 4299 | 790 / 790 / 790
512-line | 0 / 511 / 1993 | 0 / 0 / 988 | 77728 / 106400 / 167552 | 22711 / 16352 / 762 | 8732 / 8732 / 8732
48-hub | 0 / 35720 / 47 | 0 / 2162 / 0 | 7680 / 195840 / 10848 | 2240 / 23280 / 64 | 64 / 64 / 64
