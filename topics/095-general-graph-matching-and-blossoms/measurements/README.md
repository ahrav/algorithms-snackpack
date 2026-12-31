# Paired time per complete solve

Source `434718e30b10c7e02dd1f68b6171f4ab8a99159f`. [Receipt](EVIDENCE_RECEIPT.json)
identifies the nine files, linked images, environment and retained
archives under the automation evidence store. From this crate on Linux
with Rust 1.93.0, Python 3.9+, taskset and objdump installed, run
`bash measurements/native.sh /tmp/solve095-new` with a new output path.
Run `python3 -B measurements/reduce.py /tmp/solve095-new` to check the schedule.
Use the [declared rule](../BENCHMARK.md) across six fresh-process blocks.

Both machines used Linux 6.12.120-145.220.amzn2023, logical CPU 0,
Rust 1.93.0, edition 2024, optimization level 3 and native CPU features.
Arm reported part 0xd40, identified by rustc as Neoverse V1, CPUs 0 to 63.
The Xeon Platinum 8488C exposed CPUs 0 to 191. Both passed five tests.
Each ran 240 measured processes. We verified every member hash and
recomputed the decisions. No attempts failed. Both identical-code
controls were unresolved in both modes.

Seed won 44 of 56 comparisons and 27 of 28 warm ones. Branch won the
first Arm triangle. Empty won the first x86 run on three middle-first
paths. Ten comparisons stayed open. These observations apply to these
fixed images, inputs and time windows. They do not isolate hardware
causes. In blossom, the disassembly shows rbit and clz on Arm and
tzcnt on x86 for finding set bits. Solvers use fixed arrays and zero
heap allocations by construction. Counters run inside the timed code.
The first call includes timer noise. No hardware counters were used.

Medians in nanoseconds per solve with observed minimum and maximum.
Each warm time divides a batch by its iteration count. A blank means
the method was outside this comparison. Copy executes Seed.

## arm

| Vertices and input | Mode | Branch | Empty | Seed | Copy | Winner |
|---|---|---|---|---|---|---|
| 3-dense | first | 694.0 [642.0, 761.0] | 1081.0 [937.0, 1187.0] | 948.5 [891.0, 1098.0] |  | Branch |
| 3-dense | warm | 110.1 [109.2, 110.8] | 109.3 [106.0, 133.6] | 87.2 [86.6, 95.6] |  | Seed |
| 4-dense | first | 1307.0 [1074.0, 1401.0] | 1005.0 [922.0, 1151.0] | 759.0 [749.0, 832.0] |  | Seed |
| 4-dense | warm | 271.4 [269.6, 303.3] | 109.0 [106.7, 176.3] | 60.1 [59.5, 294.9] |  | Seed |
| 6-dense | first | 5699.0 [4846.0, 7043.0] | 1216.5 [1061.0, 1308.0] | 801.0 [710.0, 957.0] |  | Seed |
| 6-dense | warm | 3679.9 [3637.4, 3844.8] | 165.1 [162.8, 340.1] | 76.3 [75.9, 109.4] |  | Seed |
| 8-dense | first | 72041.5 [69808.0, 72393.0] | 1365.0 [1282.0, 1423.0] | 790.5 [623.0, 906.0] |  | Seed |
| 8-dense | warm | 65529.3 [64735.7, 79141.3] | 249.0 [247.6, 252.0] | 109.1 [100.6, 118.0] |  | Seed |
| 10-dense | first | 1311623.5 [1304509.0, 1332553.0] | 1618.5 [1410.0, 1765.0] | 830.5 [730.0, 921.0] |  | Seed |
| 10-dense | warm | 1282863.2 [1280525.8, 1284610.0] | 367.9 [365.9, 722.8] | 132.3 [131.3, 134.2] |  | Seed |
| 6-nested | first | 1990.5 [1511.0, 2082.0] | 1116.0 [874.0, 1278.0] | 1036.5 [961.0, 1148.0] |  | open |
| 6-nested | warm | 761.5 [758.9, 820.8] | 189.6 [187.7, 191.8] | 134.4 [132.6, 136.4] |  | Seed |
| 6-reversed | first | 2138.0 [1635.0, 2168.0] | 1180.5 [1147.0, 1299.0] | 587.0 [486.0, 911.0] |  | Seed |
| 6-reversed | warm | 772.5 [768.8, 828.8] | 186.6 [183.4, 194.8] | 64.7 [63.7, 65.6] |  | Seed |
| 12-path | first | 12274.0 [11875.0, 12669.0] | 1010.0 [901.0, 1118.0] | 777.5 [749.0, 824.0] |  | Seed |
| 12-path | warm | 10973.3 [10969.7, 81586.0] | 190.6 [183.3, 193.6] | 72.3 [71.9, 72.5] |  | Seed |
| 12-triangles | first | 14823.0 [14136.0, 23971.0] | 1604.0 [1242.0, 1662.0] | 1514.0 [1256.0, 1621.0] |  | open |
| 12-triangles | warm | 13676.6 [13395.9, 23645.3] | 306.4 [294.3, 357.8] | 232.6 [231.4, 233.2] |  | Seed |
| 12-badorder | first | 6608.0 [6125.0, 6839.0] | 999.5 [841.0, 1111.0] | 1058.5 [982.0, 1351.0] |  | open |
| 12-badorder | warm | 5327.8 [5320.6, 5738.7] | 191.2 [181.7, 214.1] | 174.2 [168.7, 192.0] |  | Seed |
| 63-triangles | first |  | 2990.5 [2584.0, 3903.0] | 2712.0 [2402.0, 3920.0] |  | open |
| 63-triangles | warm |  | 1856.6 [1826.6, 1996.3] | 1537.8 [1474.8, 1721.1] |  | Seed |
| 64-path | first |  | 1232.5 [1153.0, 1385.0] | 585.5 [479.0, 696.0] |  | Seed |
| 64-path | warm |  | 761.2 [742.8, 823.0] | 178.2 [175.9, 190.2] |  | Seed |
| 64-badorder | first |  | 1169.0 [1107.0, 1247.0] | 1184.5 [1016.0, 1246.0] |  | open |
| 64-badorder | warm |  | 757.3 [717.5, 768.7] | 626.5 [610.2, 775.6] |  | Seed |
| 64-dense | first |  | 52360.0 [48318.0, 56222.0] | 4209.0 [4160.0, 4263.0] |  | Seed |
| 64-dense | warm |  | 38846.3 [38275.4, 41495.4] | 3724.0 [3706.8, 3874.6] |  | Seed |
| 32-control | first |  |  | 1270.0 [1225.0, 1303.0] | 1268.0 [1242.0, 1381.0] | open |
| 32-control | warm |  |  | 918.5 [916.1, 922.1] | 921.4 [915.7, 931.6] | open |

## x86

| Vertices and input | Mode | Branch | Empty | Seed | Copy | Winner |
|---|---|---|---|---|---|---|
| 3-dense | first | 667.5 [643.0, 730.0] | 662.5 [633.0, 678.0] | 630.0 [597.0, 10070.0] |  | open |
| 3-dense | warm | 86.9 [78.7, 92.0] | 95.7 [64.9, 107.9] | 77.3 [65.8, 83.5] |  | Seed |
| 4-dense | first | 1254.0 [1179.0, 1317.0] | 641.5 [586.0, 745.0] | 509.5 [486.0, 607.0] |  | Seed |
| 4-dense | warm | 232.5 [222.8, 242.4] | 98.0 [67.1, 110.1] | 64.4 [51.1, 67.6] |  | Seed |
| 6-dense | first | 6091.5 [5352.0, 6369.0] | 863.0 [849.0, 934.0] | 513.5 [500.0, 593.0] |  | Seed |
| 6-dense | warm | 2130.6 [2024.1, 3205.0] | 96.6 [95.2, 143.1] | 68.2 [52.7, 75.4] |  | Seed |
| 8-dense | first | 60854.0 [59078.0, 67379.0] | 1128.5 [1031.0, 1156.0] | 528.5 [509.0, 787.0] |  | Seed |
| 8-dense | warm | 50182.5 [39077.6, 55310.7] | 179.7 [146.0, 211.3] | 74.3 [65.0, 107.7] |  | Seed |
| 10-dense | first | 1137508.5 [949640.0, 1309490.0] | 1331.5 [1197.0, 1572.0] | 569.0 [541.0, 655.0] |  | Seed |
| 10-dense | warm | 1212547.6 [1139788.5, 1311250.8] | 232.1 [223.2, 291.4] | 96.8 [88.5, 103.1] |  | Seed |
| 6-nested | first | 1736.0 [1598.0, 2507.0] | 1094.0 [1013.0, 1353.0] | 893.0 [845.0, 1186.0] |  | Seed |
| 6-nested | warm | 592.0 [459.2, 781.6] | 156.4 [123.6, 190.8] | 86.0 [80.2, 125.0] |  | Seed |
| 6-reversed | first | 2485.5 [2315.0, 2703.0] | 1367.5 [1360.0, 1442.0] | 635.5 [572.0, 714.0] |  | Seed |
| 6-reversed | warm | 789.5 [752.7, 883.2] | 202.1 [183.3, 211.1] | 75.3 [68.5, 109.5] |  | Seed |
| 12-path | first | 11718.0 [11253.0, 13453.0] | 840.5 [793.0, 916.0] | 668.0 [588.0, 723.0] |  | Seed |
| 12-path | warm | 9770.0 [9479.5, 11513.7] | 218.5 [151.9, 271.8] | 90.9 [83.3, 93.1] |  | Seed |
| 12-triangles | first | 13814.0 [13469.0, 14017.0] | 1514.5 [1442.0, 1762.0] | 1559.0 [1493.0, 1635.0] |  | open |
| 12-triangles | warm | 11476.4 [11382.0, 13509.2] | 255.7 [253.4, 351.7] | 218.6 [213.2, 249.6] |  | Seed |
| 12-badorder | first | 6810.5 [6493.0, 7252.0] | 858.0 [831.0, 901.0] | 983.0 [941.0, 1115.0] |  | Empty |
| 12-badorder | warm | 4974.4 [4943.0, 5437.9] | 153.8 [147.5, 228.3] | 154.5 [132.4, 181.4] |  | open |
| 63-triangles | first |  | 4552.5 [4448.0, 4936.0] | 4427.5 [4162.0, 4745.0] |  | open |
| 63-triangles | warm |  | 2237.3 [2112.9, 2561.4] | 1996.3 [1850.9, 2058.7] |  | Seed |
| 64-path | first |  | 1766.5 [1326.0, 1914.0] | 885.0 [843.0, 987.0] |  | Seed |
| 64-path | warm |  | 1104.5 [623.7, 1233.8] | 258.4 [250.9, 264.6] |  | Seed |
| 64-badorder | first |  | 1599.0 [1314.0, 1692.0] | 1465.0 [1352.0, 1678.0] |  | open |
| 64-badorder | warm |  | 930.9 [588.2, 946.0] | 520.1 [487.8, 721.8] |  | Seed |
| 64-dense | first |  | 62327.5 [59725.0, 63074.0] | 5809.5 [5701.0, 5870.0] |  | Seed |
| 64-dense | warm |  | 49496.3 [48493.4, 52137.7] | 5019.6 [4976.1, 5191.0] |  | Seed |
| 32-control | first |  |  | 1956.5 [1928.0, 2106.0] | 1986.0 [1864.0, 2113.0] | open |
| 32-control | warm |  |  | 1256.9 [1237.6, 1266.0] | 1251.8 [1231.0, 1323.1] | open |

## Work per solve on both hosts

Each cell gives calls / visits / contractions / nested contractions.
Branch counts recursive calls and raw edge visits. Blossom counts
root searches and neighbor visits after construction. Include one input
pass per solver in addition to these counts. A path uses consecutive
edges. Badorder uses disjoint four-vertex paths with the middle edge
first. Triangles are disjoint. Dense uses all pairs in index order.

| Input | Branch | Empty | Seed |
|---|---|---|---|
| 3-dense | 9 / 15 / 0 / 0 | 2 / 7 / 1 / 0 | 1 / 6 / 1 / 0 |
| 4-dense | 22 / 72 / 0 / 0 | 2 / 4 / 1 / 0 | 0 / 0 / 0 / 0 |
| 6-dense | 170 / 1410 / 0 / 0 | 3 / 9 / 3 / 1 | 0 / 0 / 0 / 0 |
| 8-dense | 1716 / 26656 / 0 / 0 | 4 / 16 / 6 / 3 | 0 / 0 / 0 / 0 |
| 10-dense | 21362 / 533970 / 0 / 0 | 5 / 25 / 10 / 6 | 0 / 0 / 0 / 0 |
| 6-nested | 53 / 245 / 0 / 0 | 3 / 21 / 3 / 1 | 1 / 11 / 2 / 1 |
| 6-reversed | 53 / 245 / 0 / 0 | 3 / 21 / 3 / 1 | 0 / 0 / 0 / 0 |
| 12-path | 609 / 4136 / 0 / 0 | 6 / 11 / 0 / 0 | 0 / 0 / 0 / 0 |
| 12-triangles | 681 / 5100 / 0 / 0 | 8 / 28 / 4 / 0 | 4 / 24 / 4 / 0 |
| 12-badorder | 342 / 1953 / 0 / 0 | 6 / 9 / 0 / 0 | 3 / 9 / 0 / 0 |
| 63-triangles |  | 42 / 147 / 21 / 0 | 21 / 126 / 21 / 0 |
| 64-path |  | 32 / 63 / 0 / 0 | 0 / 0 / 0 / 0 |
| 64-badorder |  | 32 / 48 / 0 / 0 | 16 / 48 / 0 / 0 |
| 64-dense |  | 32 / 1024 / 496 / 465 | 0 / 0 / 0 / 0 |
| 32-control |  |  | 0 / 0 / 0 / 0 |
