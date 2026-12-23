# Edge-list solve times

Kruskal won 21 of 36 comparisons. Borůvka won all 12 dense cases.
Three x86 comparisons were unresolved. Array Prim built adjacency from
scratch every time. The results apply to these lists and these two hosts.

## Reproduce on Linux

Use Rust 1.99.0 through rustup, Python 3.9 or newer, taskset and objdump.
From this topic directory choose a fresh output directory.

```sh
bash measurements/native.sh /tmp/forest-087
python3 -B measurements/reduce.py /tmp/forest-087/times.csv
```

The [receipt](EVIDENCE_RECEIPT.json) pins the source commit, archive and
binary hashes. Raw files live under the Algorithms automation evidence
store. Both hosts used CPU 0, native target features and optimization level
3. Arm reported Neoverse V1 through rustc with CPUs 0 to 63 available.
The x86 host reported Xeon Platinum 8488C with CPUs 0 to 191 available.
The disassemblies contain the forest routine. We measured whole calls and
make no attribution to caches, branches or specific instructions.

Each host passed three test groups and checked all 27 method and graph
pairs before 864 fresh timing processes. The benchmark [plan](../BENCHMARK.md)
defines input generation, batches, order and the 5% and 10-of-12 rule.
Times are median nanoseconds per solve with the middle half in brackets.
K, P and B denote Kruskal, Prim and Borůvka. A repeats K. Neither host
flagged the identical-code control. A small median alone cannot select a winner.

## Work counts

The example checks 5 edge records. Prim visits 25 slots and builds 10
adjacency entries. Sparse 128 and 512 use 512 and 2048 edges. Sorted and
islands also have 2048 edges. Islands returns 480 chosen IDs. Levels
returns all 1023 after ten Borůvka scans. The 128 and 512 complete lists
have 8128 and 130816 edges. At 512 vertices Prim visits 262144 slots on
both sparse and dense inputs. Its adjacency count rises from 4096 to
261632. These counts follow from loop bounds. The timings include storage
construction and disposal. Changing the storage contract can change the ranking.

## Reconstruct selection work

A separate replay of the generator and class merges matched all nine
costs, edge counts and the two merge methods' ID sets. K counts joins
attempted after sorting. B counts edges visited during nomination.
A repeated terminal component count marks a final empty round. These
derived counts exclude sorting and union-find parent accesses.

| Input | K join attempts | B edge visits | Components after each B scan |
|---|---:|---:|---|
| tiny | 5 | 10 | 2, 2 |
| sparse128 | 275 | 2048 | 36, 9, 2, 1 |
| sparse512 | 1072 | 10240 | 144, 36, 11, 2, 1 |
| sorted | 1072 | 10240 | 144, 36, 11, 2, 1 |
| islands | 2048 | 8192 | 141, 38, 32, 32 |
| levels | 1023 | 10230 | 512, 256, 128, 64, 32, 16, 8, 4, 2, 1 |
| dense128 | 408 | 24384 | 35, 6, 1 |
| dense512 | 1609 | 523264 | 127, 26, 4, 1 |
| ties | 3025 | 261632 | 3, 1 |

On the same complete graph, reducing the weights to four values halved
the number of scans. The tie order favors earlier edges. This observation
depends on the input order. It cannot isolate the effect of ties alone.

## Arm

| Input | Mode | K | P | B | A | Choice |
|---|---|---|---|---|---|---|
| tiny | first | 948.0 [895.8, 987.0] | 1458.5 [1425.0, 1621.8] | 1162.5 [1117.5, 1242.5] | 917.5 [884.2, 958.8] | K |
| tiny | warm | 112.4 [112.0, 112.9] | 272.0 [271.3, 272.3] | 139.4 [138.6, 140.0] | 112.8 [112.2, 113.3] | K |
| sparse128 | first | 17125.0 [16974.0, 17717.0] | 68078.0 [67492.2, 68959.5] | 25735.0 [25234.2, 26395.8] | 17259.5 [16961.5, 17819.5] | K |
| sparse128 | warm | 9502.6 [9472.3, 9567.9] | 41102.0 [40997.6, 41156.2] | 10983.8 [10902.6, 11020.6] | 9469.3 [9448.3, 9551.4] | K |
| sparse512 | first | 66042.5 [65544.0, 66987.8] | 512335.5 [511618.5, 514828.0] | 107058.5 [105045.0, 107428.2] | 66395.0 [65932.5, 67445.8] | K |
| sparse512 | warm | 45125.9 [44869.0, 45285.5] | 453263.9 [451353.7, 453851.0] | 82417.6 [82146.3, 83122.6] | 45215.2 [44745.2, 45661.1] | K |
| sorted | first | 21771.0 [21687.0, 22070.5] | 533912.0 [532588.0, 537560.5] | 87200.0 [85907.5, 88310.5] | 22100.0 [21700.5, 22596.0] | K |
| sorted | warm | 10765.2 [10636.4, 10892.7] | 457053.0 [455040.6, 458283.4] | 65928.2 [65505.9, 66228.1] | 10648.6 [10584.2, 10955.7] | K |
| islands | first | 71737.0 [70680.5, 72574.0] | 519333.0 [518271.8, 527874.2] | 81922.0 [80943.0, 82372.0] | 71559.5 [71100.0, 71837.8] | K |
| islands | warm | 50134.0 [49960.7, 50432.3] | 475379.5 [474682.1, 496500.3] | 55435.4 [54415.5, 56826.8] | 50238.6 [49834.2, 50399.5] | K |
| levels | first | 36680.0 [36464.0, 36993.5] | 1544755.5 [1543320.0, 1555959.8] | 64744.0 [64389.2, 65380.8] | 37122.0 [36855.0, 37773.0] | K |
| levels | warm | 24060.1 [23949.7, 24181.1] | 1499680.4 [1499094.3, 1508871.1] | 52367.1 [52016.3, 52912.1] | 23919.5 [23856.3, 24003.6] | K |
| dense128 | first | 227751.0 [225403.0, 229349.5] | 271450.0 [268143.2, 273762.0] | 130252.0 [129528.2, 130723.8] | 227147.0 [225503.5, 228618.8] | B |
| dense128 | warm | 202337.7 [198404.5, 204986.2] | 195817.2 [195005.0, 196442.0] | 118723.2 [117979.5, 119342.0] | 204352.2 [203266.4, 204983.7] | B |
| dense512 | first | 6461186.0 [6439667.5, 6517690.8] | 4107622.5 [4074818.8, 4163366.0] | 2516992.0 [2510850.8, 2521259.0] | 6552251.0 [6419851.2, 6778705.0] | B |
| dense512 | warm | 6029601.2 [5995811.2, 6056839.0] | 3249417.2 [3240579.6, 3256642.4] | 2473357.5 [2468683.0, 2476576.6] | 6043165.0 [6011550.6, 6142683.6] | B |
| ties | first | 4978864.0 [4962569.2, 5062623.2] | 4014648.0 [3956723.8, 4028412.0] | 1286653.5 [1273596.2, 1293319.0] | 4971180.0 [4942459.2, 4996377.8] | B |
| ties | warm | 4542642.2 [4535978.8, 4545588.4] | 3189710.2 [3178557.1, 3198788.9] | 1258320.2 [1255904.1, 1263408.6] | 4552906.0 [4546776.4, 4591059.6] | B |

## x86

| Input | Mode | K | P | B | A | Choice |
|---|---|---|---|---|---|---|
| tiny | first | 1334.0 [1218.2, 1502.2] | 2352.0 [1941.0, 2443.2] | 1693.5 [1470.2, 2023.0] | 1332.0 [1229.0, 1362.0] | K |
| tiny | warm | 89.4 [88.1, 91.5] | 184.7 [183.6, 187.3] | 112.3 [111.7, 116.9] | 90.4 [88.2, 101.5] | K |
| sparse128 | first | 23935.0 [23146.8, 26927.0] | 72778.5 [71881.5, 78460.5] | 32780.5 [30493.5, 33668.5] | 24874.0 [23762.0, 26604.0] | K |
| sparse128 | warm | 8404.5 [8204.6, 8664.3] | 34404.0 [33133.1, 35981.8] | 8302.8 [8088.2, 9051.9] | 8382.5 [8251.1, 8593.8] | unresolved |
| sparse512 | first | 86321.5 [85406.5, 89163.5] | 462226.0 [457353.0, 473521.5] | 131358.5 [121259.0, 136077.2] | 87942.5 [86742.5, 89527.0] | K |
| sparse512 | warm | 38793.6 [38205.4, 44906.6] | 414594.7 [404480.5, 458706.3] | 82650.2 [81746.6, 86043.1] | 39618.4 [39021.3, 40216.0] | K |
| sorted | first | 22725.5 [22201.2, 22976.8] | 479133.0 [476113.5, 483041.2] | 99234.0 [97454.2, 105186.2] | 23778.0 [22816.0, 24073.8] | K |
| sorted | warm | 8476.8 [8308.8, 8956.3] | 408201.0 [405799.8, 420213.2] | 61155.0 [60307.7, 65328.0] | 8396.6 [8249.8, 8677.8] | K |
| islands | first | 94515.0 [92998.2, 96194.2] | 429175.5 [425690.8, 432127.8] | 91546.5 [90590.0, 95575.5] | 93645.5 [92224.8, 94907.8] | unresolved |
| islands | warm | 44030.1 [42833.8, 46721.7] | 361259.9 [358303.4, 373642.2] | 50888.2 [49975.4, 54827.5] | 44982.9 [43792.5, 47962.8] | unresolved |
| levels | first | 43400.0 [42211.8, 44598.2] | 1029492.5 [1014732.0, 1087418.2] | 59159.0 [58279.2, 61806.0] | 43505.0 [42773.8, 48352.2] | K |
| levels | warm | 21071.5 [20477.3, 21970.4] | 970278.4 [968161.2, 992431.2] | 46462.8 [43797.5, 49680.7] | 20665.5 [20073.1, 23367.9] | K |
| dense128 | first | 279206.0 [274144.2, 281917.5] | 302630.5 [300402.2, 310129.0] | 123674.0 [122076.0, 148594.0] | 281927.5 [278220.0, 302497.0] | B |
| dense128 | warm | 225189.3 [217861.6, 233033.2] | 196616.8 [194134.7, 200693.1] | 100330.0 [99281.7, 102755.9] | 237688.6 [214924.9, 252442.3] | B |
| dense512 | first | 6579617.5 [6262711.0, 6916303.0] | 5294431.5 [5057931.2, 5512609.8] | 2388988.0 [2224594.0, 2820264.2] | 6442267.0 [6321004.0, 6743686.5] | B |
| dense512 | warm | 5831907.5 [5730998.0, 6171271.4] | 3849361.2 [3730655.2, 4044813.9] | 2170991.0 [2133308.6, 2243605.6] | 5730392.5 [5684921.1, 5854673.6] | B |
| ties | first | 5391615.0 [5068945.0, 5690771.5] | 5256094.0 [5031905.0, 5379577.0] | 1091452.0 [1065139.5, 1129051.5] | 5427932.5 [5080541.2, 5698756.5] | B |
| ties | warm | 4566702.5 [4547351.5, 4703710.4] | 3609574.8 [3511490.9, 3767413.8] | 975629.8 [968946.9, 990116.6] | 4603859.5 [4548036.4, 4786967.6] | B |
