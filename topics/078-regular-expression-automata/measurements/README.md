# Prefix matching on Arm and x86-64

The timing unit is nanoseconds per record. Each entry gives the median with
the median absolute deviation in parentheses. First includes construction
and the first complete result. Warm repeats the same record on a live engine.
Both include output allocation and destruction. Engine destruction was timed
separately. See [the predeclared design](../BENCHMARK.md) for decisions and
[the verified receipt](EVIDENCE_RECEIPT.json) for external archives, source,
runner, compiler, kernel, binary and manifest hashes.

Run from the crate with a fresh output path.

```sh
bash measurements/replay.sh result078
```

The committed runner builds with Rust edition 2024, optimization level 3
and native CPU features. Both Linux runs used CPU 0. Arm reported part
0xd40 model 1, CPUs 0 through 63 and rustc 1.98.1. The Xeon Platinum 8488C
reported CPUs 0 through 191 and rustc 1.99.0. The hosts and compilers differ.
Each ran five contracts, 21 workload verification processes, 105 discarded
processes and 1050 measured processes. The archive checks verified all members.
All 84 decisions were reconstructed. No identical-code control flagged.

The shape suffix gives byte length then distance. Zero denotes the fixed
choice, nullable or late program. Cycle alternates a and b. Binary and wide
draw from two and 256 possible bytes. Distance 4 and 10 check the fourth and
tenth byte from each prefix end. Unresolved includes close or noisy results.

## Work and limits

On both hosts the second binary scan of 4096 bytes at distance 4 returned
2013 ends. Large reused all 4096 transitions. At distance 10 it reused 968,
recomputed 3128 and returned 2010 ends. Table executed 26301 byte tests with
zero dynamic closure visits in the latter scan. Direct needed the same tests
plus 32413 visits. Small reused 11 transitions. Large's additional lookup
and miss work is consistent with Table winning here. These counts came from
a separate instrumented second scan. They exclude preprocessing.

Every plan allocated one program buffer and one result buffer per scan
on first use. The program persists. Table adds one closure buffer and the
cached plans each add one entry buffer. Subsequent scans allocate only the
result. This follows from the explicit capacities. The distance-10 engine
capacities were 312, 416, 504 and 12600 bytes respectively, excluding the
32776-byte result capacity and allocator metadata. The linked ends routine
contains rbit and clz on Arm and tzcnt and blsr on x86-64. Both contain
integer multiplication. These observations establish code shape only.
No hardware counters, cache-miss attribution, capture timing, cross-machine
ranking or streaming generalization. The warm workload replays identical data.

## Arm

| Shape, bytes, distance | Phase | Selection | Direct | Table | Small | Large |
|---|---|---|---:|---:|---:|---:|
| choice-2-0 | first | direct | 570.0 (36.5) | 1,682.0 (94.0) | 1,626.5 (45.0) | 3,744.5 (273.5) |
| choice-2-0 | warm | unresolved | 44.1 (0.1) | 29.0 (0.0) | 26.8 (0.1) | 26.7 (0.1) |
| choice-64-0 | first | unresolved | 2,249.5 (62.5) | 1,862.5 (55.5) | 1,805.5 (16.5) | 4,567.0 (60.0) |
| choice-64-0 | warm | large | 823.7 (3.0) | 374.6 (2.0) | 308.3 (0.5) | 288.9 (0.2) |
| nullable-64-0 | first | unresolved | 2,569.0 (54.5) | 1,859.0 (38.0) | 1,839.0 (41.0) | 4,664.5 (60.0) |
| nullable-64-0 | warm | unresolved | 1,101.3 (0.8) | 372.2 (1.7) | 290.5 (0.6) | 290.6 (0.6) |
| late-64-0 | first | small | 3,083.5 (116.0) | 2,163.5 (9.0) | 1,881.0 (33.5) | 4,601.5 (46.5) |
| late-64-0 | warm | large | 1,479.2 (5.3) | 617.4 (6.8) | 323.1 (2.1) | 286.4 (1.5) |
| success-64-0 | first | small | 3,012.0 (61.0) | 2,241.0 (84.5) | 1,927.0 (19.5) | 4,752.0 (95.0) |
| success-64-0 | warm | large | 1,479.3 (4.2) | 625.9 (5.1) | 321.2 (0.9) | 285.6 (0.3) |
| cycle-64-4 | first | table | 2,733.5 (84.0) | 2,241.0 (60.5) | 2,911.5 (39.0) | 4,838.5 (83.0) |
| cycle-64-4 | warm | large | 1,157.0 (3.4) | 561.4 (1.8) | 1,184.2 (5.6) | 284.7 (0.5) |
| binary-64-4 | first | unresolved | 2,955.5 (217.0) | 2,779.5 (53.5) | 3,743.5 (178.5) | 5,835.0 (137.5) |
| binary-64-4 | warm | large | 1,257.2 (5.0) | 585.0 (2.2) | 1,170.1 (9.2) | 287.3 (2.7) |
| wide-64-4 | first | table | 2,522.5 (73.5) | 2,185.0 (58.0) | 2,821.0 (89.5) | 5,636.5 (62.0) |
| wide-64-4 | warm | large | 881.3 (2.1) | 452.1 (1.5) | 954.5 (6.0) | 402.5 (0.9) |
| cycle-64-10 | first | small | 3,390.0 (93.5) | 2,642.0 (77.0) | 2,370.0 (82.0) | 5,012.5 (49.0) |
| cycle-64-10 | warm | large | 1,626.5 (9.6) | 790.8 (4.8) | 435.7 (2.8) | 285.8 (1.9) |
| binary-64-10 | first | unresolved | 3,813.0 (566.0) | 3,451.5 (68.5) | 4,516.0 (244.5) | 6,951.5 (369.5) |
| binary-64-10 | warm | large | 1,764.9 (11.5) | 831.3 (3.2) | 1,848.3 (4.4) | 339.1 (2.2) |
| wide-64-10 | first | table | 2,514.0 (65.0) | 2,176.0 (62.0) | 2,723.5 (78.5) | 5,479.5 (89.0) |
| wide-64-10 | warm | large | 894.4 (2.4) | 460.3 (2.7) | 948.4 (7.4) | 393.2 (2.6) |
| choice-4096-0 | first | small | 57,135.0 (146.0) | 29,596.0 (106.5) | 24,273.5 (112.5) | 26,264.0 (196.5) |
| choice-4096-0 | warm | unresolved | 50,887.1 (387.2) | 22,921.9 (123.5) | 16,961.1 (33.4) | 16,867.6 (89.4) |
| nullable-4096-0 | first | small | 74,982.5 (192.0) | 29,675.0 (110.0) | 24,155.0 (119.0) | 26,209.0 (110.5) |
| nullable-4096-0 | warm | unresolved | 68,723.6 (134.7) | 22,919.5 (63.7) | 17,033.1 (138.6) | 17,104.5 (146.5) |
| late-4096-0 | first | small | 96,170.0 (919.0) | 39,516.0 (473.5) | 19,360.5 (214.5) | 20,938.5 (419.5) |
| late-4096-0 | warm | unresolved | 94,080.4 (211.6) | 38,333.2 (287.9) | 17,121.8 (238.8) | 17,080.7 (93.5) |
| success-4096-0 | first | small | 95,536.5 (958.0) | 40,010.5 (1,151.0) | 19,152.5 (403.5) | 21,372.0 (173.0) |
| success-4096-0 | warm | unresolved | 94,220.5 (595.1) | 38,266.5 (189.8) | 16,941.2 (101.6) | 16,857.6 (170.3) |
| cycle-4096-4 | first | large | 76,801.5 (595.5) | 39,460.0 (258.0) | 82,363.5 (366.5) | 23,984.5 (39.5) |
| cycle-4096-4 | warm | large | 73,532.4 (168.4) | 34,768.5 (248.0) | 77,827.8 (205.2) | 16,857.5 (61.9) |
| binary-4096-4 | first | large | 93,917.0 (1,892.5) | 54,903.0 (731.5) | 106,970.0 (846.5) | 39,650.0 (149.0) |
| binary-4096-4 | warm | large | 87,953.9 (242.3) | 43,357.5 (155.8) | 79,359.8 (943.0) | 17,399.3 (129.6) |
| wide-4096-4 | first | table | 56,775.0 (517.0) | 29,699.0 (257.0) | 60,790.5 (266.0) | 55,863.0 (747.5) |
| wide-4096-4 | warm | table | 54,257.0 (101.5) | 27,186.3 (144.5) | 57,427.9 (1,048.5) | 39,571.5 (95.5) |
| cycle-4096-10 | first | small | 110,906.5 (300.5) | 56,592.0 (731.5) | 22,474.5 (127.0) | 25,110.0 (136.5) |
| cycle-4096-10 | warm | unresolved | 104,711.2 (689.7) | 50,667.8 (291.4) | 16,982.0 (254.0) | 16,689.1 (236.3) |
| binary-4096-10 | first | table | 147,512.0 (738.0) | 94,320.5 (1,219.0) | 153,566.5 (2,037.5) | 141,602.0 (845.5) |
| binary-4096-10 | warm | table | 135,075.8 (634.8) | 72,111.7 (498.9) | 139,375.8 (577.4) | 112,946.4 (645.8) |
| wide-4096-10 | first | table | 57,442.5 (735.0) | 30,679.5 (131.5) | 61,771.5 (223.5) | 56,282.5 (493.5) |
| wide-4096-10 | warm | table | 55,036.7 (269.6) | 27,490.8 (177.6) | 57,194.8 (200.1) | 39,932.6 (293.0) |

## x86-64

| Shape, bytes, distance | Phase | Selection | Direct | Table | Small | Large |
|---|---|---|---:|---:|---:|---:|
| choice-2-0 | first | direct | 826.5 (23.5) | 1,994.0 (139.5) | 2,065.0 (148.0) | 4,584.5 (235.0) |
| choice-2-0 | warm | unresolved | 33.2 (0.5) | 27.1 (0.5) | 21.6 (0.2) | 21.4 (0.3) |
| choice-64-0 | first | unresolved | 2,874.5 (92.5) | 2,408.0 (89.5) | 2,337.0 (76.0) | 6,192.0 (373.0) |
| choice-64-0 | warm | large | 896.7 (0.8) | 396.2 (2.1) | 292.5 (3.4) | 268.1 (3.0) |
| nullable-64-0 | first | small | 3,189.0 (73.0) | 2,385.5 (132.5) | 2,228.5 (97.5) | 6,504.0 (186.5) |
| nullable-64-0 | warm | unresolved | 1,318.6 (2.4) | 390.6 (3.7) | 268.4 (3.5) | 269.6 (4.9) |
| late-64-0 | first | unresolved | 3,513.5 (82.5) | 2,635.5 (113.5) | 2,318.5 (113.5) | 5,959.0 (255.5) |
| late-64-0 | warm | large | 1,479.1 (6.3) | 542.2 (2.1) | 309.2 (3.4) | 271.2 (4.5) |
| success-64-0 | first | unresolved | 3,682.0 (193.5) | 2,988.0 (342.0) | 2,803.5 (221.5) | 7,059.5 (1,038.0) |
| success-64-0 | warm | large | 1,515.2 (28.5) | 590.9 (29.8) | 324.8 (11.0) | 272.4 (8.3) |
| cycle-64-4 | first | table | 3,436.0 (266.5) | 3,061.5 (339.0) | 3,772.0 (204.0) | 7,335.0 (1,018.5) |
| cycle-64-4 | warm | large | 1,070.5 (33.4) | 573.7 (35.9) | 1,092.0 (24.8) | 294.4 (7.1) |
| binary-64-4 | first | table | 4,661.5 (382.5) | 3,969.0 (460.5) | 4,791.5 (367.0) | 8,317.5 (757.0) |
| binary-64-4 | warm | large | 1,102.9 (44.2) | 577.7 (37.7) | 1,070.2 (21.1) | 297.4 (4.7) |
| wide-64-4 | first | table | 3,161.0 (121.0) | 2,572.0 (54.5) | 3,603.5 (213.0) | 6,977.0 (193.5) |
| wide-64-4 | warm | large | 921.3 (7.7) | 456.2 (4.7) | 970.0 (7.4) | 391.2 (1.0) |
| cycle-64-10 | first | unresolved | 3,699.0 (162.5) | 2,899.5 (77.0) | 3,029.5 (176.0) | 6,097.5 (179.5) |
| cycle-64-10 | warm | large | 1,239.2 (6.7) | 643.8 (2.5) | 386.5 (2.8) | 266.8 (2.2) |
| binary-64-10 | first | table | 5,173.5 (450.5) | 4,175.5 (106.0) | 5,005.5 (127.5) | 9,133.5 (386.5) |
| binary-64-10 | warm | large | 1,334.2 (8.0) | 665.8 (4.3) | 1,379.0 (7.1) | 316.6 (1.1) |
| wide-64-10 | first | unresolved | 3,265.5 (194.5) | 2,997.0 (160.0) | 3,819.5 (432.0) | 7,611.0 (928.0) |
| wide-64-10 | warm | large | 950.9 (22.6) | 470.0 (9.7) | 988.4 (8.8) | 391.4 (12.7) |
| choice-4096-0 | first | unresolved | 65,809.0 (419.0) | 34,825.5 (679.5) | 28,808.5 (1,235.5) | 30,226.0 (1,129.5) |
| choice-4096-0 | warm | unresolved | 57,434.2 (173.0) | 26,159.5 (121.5) | 18,164.1 (199.0) | 18,124.2 (101.2) |
| nullable-4096-0 | first | small | 92,345.5 (297.0) | 34,300.5 (515.0) | 27,127.0 (248.0) | 29,234.5 (189.0) |
| nullable-4096-0 | warm | unresolved | 84,415.1 (359.9) | 26,260.2 (175.0) | 17,947.0 (2.8) | 17,978.0 (31.9) |
| late-4096-0 | first | small | 95,717.0 (167.0) | 36,006.5 (61.0) | 20,970.5 (183.0) | 23,491.5 (505.5) |
| late-4096-0 | warm | unresolved | 94,277.5 (296.5) | 34,278.7 (147.1) | 18,142.5 (89.4) | 18,012.4 (65.2) |
| success-4096-0 | first | small | 95,764.0 (120.0) | 36,221.0 (163.5) | 21,085.0 (153.0) | 23,917.0 (615.5) |
| success-4096-0 | warm | unresolved | 94,345.9 (311.0) | 34,712.0 (304.6) | 18,021.0 (23.9) | 18,135.3 (89.2) |
| cycle-4096-4 | first | large | 96,658.5 (4,649.5) | 50,600.0 (1,683.0) | 104,280.5 (4,483.0) | 32,626.0 (1,479.0) |
| cycle-4096-4 | warm | large | 83,773.0 (3,171.1) | 42,135.5 (3,089.4) | 92,756.0 (4,468.4) | 18,866.6 (318.7) |
| binary-4096-4 | first | large | 100,547.0 (5,964.0) | 66,184.5 (4,652.0) | 111,338.0 (6,277.5) | 51,131.0 (2,536.0) |
| binary-4096-4 | warm | large | 81,697.7 (2,274.6) | 44,805.7 (1,654.9) | 66,920.1 (3,871.0) | 18,753.9 (82.5) |
| wide-4096-4 | first | table | 61,134.0 (576.0) | 31,695.5 (377.5) | 65,652.0 (340.5) | 64,061.5 (1,168.5) |
| wide-4096-4 | warm | table | 58,004.7 (288.0) | 28,346.6 (136.4) | 61,643.0 (202.2) | 41,174.4 (351.8) |
| cycle-4096-10 | first | small | 86,545.0 (522.0) | 48,143.0 (438.5) | 25,883.5 (590.0) | 29,207.5 (268.5) |
| cycle-4096-10 | warm | unresolved | 80,187.0 (507.4) | 41,304.2 (334.4) | 18,167.7 (28.4) | 18,115.2 (95.1) |
| binary-4096-10 | first | table | 142,219.0 (11,052.0) | 97,540.0 (10,493.0) | 144,712.0 (13,448.5) | 140,772.0 (10,872.0) |
| binary-4096-10 | warm | table | 122,559.4 (3,611.1) | 67,051.0 (4,851.8) | 118,294.0 (3,320.2) | 91,459.4 (2,260.0) |
| wide-4096-10 | first | table | 61,097.5 (196.0) | 32,009.5 (254.0) | 66,748.0 (574.0) | 64,966.5 (1,071.0) |
| wide-4096-10 | warm | table | 58,918.2 (437.8) | 28,329.1 (117.2) | 62,779.9 (396.2) | 41,298.5 (435.3) |
