# Measured batches

Run `bash measurements/replay.sh /tmp/topic077-new` from the crate root.
[Protocol](../BENCHMARK.md) fixes the process design. The
[receipt](EVIDENCE_RECEIPT.json) identifies the source, runner, linked
binaries, environment and external raw archives. Both verified archives
contain the disassembly, contracts, flags, target features, ordered attempts,
paired ranges, separate drop medians and control results.

Linux 6.12.120-145.219.amzn2023, CPU 0. Arm part 0xd40, 64 CPUs, rustc
1.98.1. Intel Xeon Platinum 8488C, 192 CPUs, rustc 1.99.0. Both used
`--edition=2024 -C opt-level=3 -C target-cpu=native`. Each ran five
contracts, 17 verification processes, 85 discarded processes and
850 timed processes. All 524 query instances per host matched individually
for each of the three implementations compared with backwards enumeration.

## Work and storage

The 64-query batch contains 1,152 pattern bytes. Each scan visits
3,008 starts on 64 bytes or 261,056 on 4096. Indexed misses can stop
early. The table reports live state and edge counts and reserved bytes
after freezing. Each sparse layout retains as many heap buffers as
states here, one state array plus one edge list per state
with outgoing edges. Direct uses one heap buffer. Two temporary vectors
hold one machine word per text boundary and one per state during freezing.

| Text | States | Clones | Edges | Sparse bytes | Direct bytes |
|---|---:|---:|---:|---:|---:|
| abb | 5 | 1 | 5 | 488 | 8,384 |
| Wide 64 | 70 | 5 | 131 | 8,808 | 134,144 |
| Binary 64 | 119 | 54 | 166 | 9,480 | 134,144 |
| Chain 64 | 127 | 62 | 127 | 8,688 | 134,144 |
| Alternating 64 | 65 | 0 | 65 | 8,192 | 134,144 |
| Wide 4096 | 4,473 | 376 | 8,566 | 575,200 | 8,585,216 |
| Binary 4096 | 8,170 | 4,073 | 11,273 | 620,344 | 8,585,216 |
| Chain 4096 | 8,191 | 4,094 | 8,191 | 557,040 | 8,585,216 |
| Alternating 4096 | 4,097 | 0 | 4,097 | 524,288 | 8,585,216 |

Both linked scan loops call bcmp. The backwards loops compare individual
bytes. Both images contain separate sparse and dense builds. The timing
data establish no cache or branch cause. Final drop on the alternating
4096-byte batch of 64 cost 71.0 and 249.0 microseconds for sparse and
direct on Arm, 42.1 and 177.9 on x86. Scans borrow their input.

## Reading the tables

Each entry is median nanoseconds per batch (median absolute deviation).
First includes construction and one batch. Warm reuses the same index
and patterns. Model is backwards enumeration, scan is windows, dense
is direct. Chain is zero followed by ones. Periodic is alternating.
Identical sparse labels separated on x86 warm binary 4096 with one
query. That comparison stays unresolved. Other unresolved rows failed
the paired margin or consistency rule. Results apply to these resident
synthetic inputs, pinned binaries and machines.

## Arm

| Input, bytes, queries | Phase | Selection | Backward | Windows | Sparse | Direct |
|---|---|---|---:|---:|---:|---:|
| tiny-3-4 | first | unresolved | 277.5 (8.0) | 295.0 (19.5) | 2,519.5 (96.0) | 4,038.5 (154.5) |
| tiny-3-4 | warm | dense | 23.5 (0.1) | 32.1 (0.8) | 18.8 (0.1) | 12.3 (0.1) |
| wide-64-1 | first | model | 243.0 (19.0) | 306.0 (2.0) | 13,253.0 (276.5) | 40,069.5 (508.0) |
| wide-64-1 | warm | dense | 78.8 (0.1) | 147.3 (0.4) | 15.2 (0.1) | 6.9 (0.1) |
| wide-64-64 | first | model | 6,579.5 (132.0) | 7,951.0 (26.5) | 19,762.5 (612.0) | 42,517.5 (472.0) |
| wide-64-64 | warm | dense | 4,059.8 (31.3) | 7,626.4 (39.1) | 6,113.0 (60.3) | 1,668.0 (2.7) |
| binary-64-1 | first | scan | 557.0 (20.0) | 304.5 (7.0) | 13,856.0 (323.5) | 54,316.0 (301.5) |
| binary-64-1 | warm | dense | 101.5 (0.3) | 147.3 (0.4) | 13.8 (0.0) | 6.9 (0.1) |
| binary-64-64 | first | unresolved | 14,999.0 (860.5) | 7,997.5 (98.0) | 19,806.5 (267.5) | 56,469.0 (200.5) |
| binary-64-64 | warm | dense | 5,380.1 (60.7) | 7,634.8 (30.9) | 5,645.1 (27.5) | 1,667.1 (2.4) |
| chain-64-1 | first | scan | 349.5 (6.0) | 303.5 (12.5) | 10,208.5 (103.5) | 56,166.0 (1,067.0) |
| chain-64-1 | warm | dense | 185.5 (0.7) | 147.0 (0.2) | 12.6 (0.1) | 6.9 (0.0) |
| chain-64-64 | first | scan | 17,741.0 (128.5) | 8,130.5 (88.5) | 15,236.5 (387.5) | 57,765.5 (841.5) |
| chain-64-64 | warm | dense | 16,683.5 (72.6) | 7,742.9 (17.0) | 5,154.4 (18.2) | 1,668.9 (3.3) |
| periodic-64-1 | first | unresolved | 342.0 (46.0) | 297.0 (11.5) | 7,081.0 (86.0) | 39,987.5 (474.0) |
| periodic-64-1 | warm | dense | 134.3 (2.3) | 148.0 (1.4) | 13.0 (0.1) | 6.9 (0.1) |
| periodic-64-64 | first | scan | 11,934.0 (270.5) | 8,093.0 (53.0) | 12,267.0 (126.5) | 41,277.0 (490.5) |
| periodic-64-64 | warm | dense | 10,457.0 (72.1) | 7,680.2 (40.0) | 5,188.8 (16.6) | 1,667.6 (2.7) |
| wide-4096-1 | first | model | 4,947.5 (39.5) | 9,621.5 (12.5) | 1,028,092.5 (9,832.5) | 1,654,587.0 (13,257.0) |
| wide-4096-1 | warm | dense | 4,714.3 (5.7) | 9,460.5 (3.0) | 14.4 (0.1) | 6.9 (0.1) |
| wide-4096-64 | first | model | 310,320.5 (166.5) | 580,113.5 (694.0) | 1,032,622.0 (4,960.0) | 1,751,170.0 (35,502.5) |
| wide-4096-64 | warm | dense | 307,694.5 (371.2) | 584,026.0 (2,271.8) | 13,229.9 (99.0) | 3,019.0 (32.1) |
| binary-4096-1 | first | scan | 23,199.5 (648.5) | 9,615.0 (5.5) | 756,272.5 (2,315.0) | 3,110,200.0 (57,389.5) |
| binary-4096-1 | warm | dense | 7,194.9 (49.7) | 9,458.2 (2.8) | 13.7 (0.1) | 6.9 (0.0) |
| binary-4096-64 | first | scan | 1,057,731.5 (13,033.0) | 580,421.0 (1,173.5) | 779,647.0 (5,964.5) | 3,221,324.0 (48,817.5) |
| binary-4096-64 | warm | dense | 985,332.8 (4,480.5) | 585,236.0 (725.0) | 9,428.1 (38.3) | 2,774.1 (32.8) |
| chain-4096-1 | first | scan | 12,294.0 (142.0) | 9,639.5 (22.5) | 500,047.5 (2,941.0) | 2,841,249.0 (56,489.0) |
| chain-4096-1 | warm | dense | 11,900.5 (118.8) | 9,459.0 (2.4) | 13.0 (0.0) | 6.9 (0.1) |
| chain-4096-64 | first | sparse | 1,712,314.5 (8,513.5) | 624,432.5 (826.0) | 509,190.5 (3,879.5) | 2,915,554.5 (69,073.5) |
| chain-4096-64 | warm | dense | 1,708,505.8 (5,719.0) | 623,577.8 (292.0) | 5,104.8 (17.2) | 1,668.8 (5.0) |
| periodic-4096-1 | first | unresolved | 8,881.5 (360.5) | 9,618.0 (7.5) | 273,498.0 (2,209.5) | 1,420,786.0 (14,399.5) |
| periodic-4096-1 | warm | dense | 8,671.1 (9.5) | 9,458.2 (0.9) | 13.2 (0.3) | 6.9 (0.0) |
| periodic-4096-64 | first | sparse | 997,563.5 (8,370.5) | 601,363.5 (516.5) | 281,371.0 (3,611.0) | 1,480,927.0 (27,841.5) |
| periodic-4096-64 | warm | dense | 1,002,640.5 (6,684.2) | 601,982.5 (522.0) | 5,037.1 (52.1) | 1,670.7 (3.5) |

## x86-64

| Input, bytes, queries | Phase | Selection | Backward | Windows | Sparse | Direct |
|---|---|---|---:|---:|---:|---:|
| tiny-3-4 | first | unresolved | 419.0 (27.0) | 434.0 (20.5) | 2,838.5 (115.0) | 4,549.0 (278.0) |
| tiny-3-4 | warm | dense | 24.7 (0.6) | 32.5 (1.4) | 23.4 (0.8) | 8.2 (0.0) |
| wide-64-1 | first | model | 393.5 (11.5) | 519.0 (14.0) | 14,114.0 (506.0) | 48,177.0 (1,973.0) |
| wide-64-1 | warm | dense | 47.9 (0.0) | 158.0 (6.2) | 13.1 (0.6) | 4.7 (0.0) |
| wide-64-64 | first | model | 5,928.0 (611.5) | 9,300.5 (261.0) | 19,849.0 (236.0) | 47,314.0 (766.5) |
| wide-64-64 | warm | dense | 3,077.5 (33.5) | 8,307.2 (13.0) | 4,444.2 (127.0) | 1,730.5 (1.5) |
| binary-64-1 | first | scan | 826.5 (40.0) | 528.0 (20.0) | 16,515.0 (1,141.0) | 65,606.0 (4,270.0) |
| binary-64-1 | warm | dense | 108.1 (0.9) | 154.2 (0.1) | 12.3 (0.4) | 4.7 (0.0) |
| binary-64-64 | first | scan | 19,700.5 (604.5) | 10,014.0 (310.0) | 22,410.0 (1,867.0) | 75,556.5 (5,256.0) |
| binary-64-64 | warm | dense | 6,373.2 (427.4) | 8,161.8 (377.0) | 4,101.7 (220.3) | 1,912.8 (109.2) |
| chain-64-1 | first | scan | 631.0 (44.0) | 456.5 (33.5) | 12,353.5 (1,175.0) | 69,291.5 (6,832.0) |
| chain-64-1 | warm | dense | 236.8 (35.9) | 128.3 (9.4) | 12.1 (1.4) | 5.8 (1.1) |
| chain-64-64 | first | scan | 19,352.0 (652.5) | 7,617.0 (344.0) | 17,087.0 (1,924.0) | 71,822.0 (8,067.0) |
| chain-64-64 | warm | dense | 18,175.7 (225.5) | 7,206.2 (517.5) | 3,643.3 (239.2) | 1,731.7 (4.1) |
| periodic-64-1 | first | unresolved | 540.5 (77.0) | 560.5 (61.0) | 10,432.0 (551.0) | 58,936.0 (10,760.5) |
| periodic-64-1 | warm | dense | 156.3 (4.1) | 143.3 (4.9) | 12.9 (1.7) | 6.9 (1.6) |
| periodic-64-64 | first | scan | 15,124.5 (1,207.5) | 9,377.0 (171.0) | 14,829.0 (619.5) | 56,303.5 (1,884.0) |
| periodic-64-64 | warm | dense | 14,206.7 (497.8) | 8,286.5 (307.7) | 4,348.5 (67.2) | 2,033.3 (78.8) |
| wide-4096-1 | first | model | 3,655.5 (92.5) | 10,678.0 (106.0) | 1,241,787.0 (227,509.0) | 2,600,634.0 (218,492.5) |
| wide-4096-1 | warm | dense | 3,741.7 (597.8) | 10,258.3 (60.3) | 15.5 (2.3) | 4.8 (0.2) |
| wide-4096-64 | first | model | 276,546.5 (7,577.5) | 671,993.0 (19,992.0) | 1,302,670.5 (17,086.5) | 2,790,924.5 (100,547.0) |
| wide-4096-64 | warm | dense | 275,934.5 (7,223.2) | 663,548.5 (6,572.2) | 13,310.6 (178.3) | 4,625.6 (148.1) |
| binary-4096-1 | first | scan | 28,915.5 (780.5) | 13,940.0 (804.5) | 850,467.0 (39,905.5) | 3,852,993.0 (138,428.5) |
| binary-4096-1 | warm | unresolved | 8,239.3 (122.0) | 11,396.8 (574.7) | 12.5 (0.4) | 4.7 (0.0) |
| binary-4096-64 | first | scan | 1,482,793.5 (50,482.0) | 714,500.5 (27,380.0) | 1,039,925.0 (34,668.0) | 4,821,655.5 (275,579.0) |
| binary-4096-64 | warm | dense | 1,448,312.8 (39,301.5) | 710,377.8 (21,117.0) | 9,537.3 (133.5) | 4,581.5 (138.9) |
| chain-4096-1 | first | scan | 13,175.0 (44.0) | 8,001.0 (19.5) | 636,403.0 (41,090.0) | 4,337,069.5 (307,583.0) |
| chain-4096-1 | warm | dense | 13,264.7 (399.9) | 7,802.9 (103.1) | 11.3 (0.0) | 4.7 (0.0) |
| chain-4096-64 | first | scan | 1,851,896.0 (46,700.0) | 569,722.0 (27,113.0) | 651,870.0 (60,399.0) | 3,931,058.0 (553,498.0) |
| chain-4096-64 | warm | dense | 1,856,614.2 (45,245.0) | 538,705.0 (7,046.0) | 3,674.8 (254.1) | 1,728.9 (1.3) |
| periodic-4096-1 | first | unresolved | 9,294.5 (28.5) | 10,075.5 (189.0) | 318,118.5 (10,412.0) | 1,609,648.0 (108,060.5) |
| periodic-4096-1 | warm | dense | 9,080.2 (107.8) | 9,727.1 (154.0) | 11.3 (0.3) | 4.8 (0.0) |
| periodic-4096-64 | first | sparse | 1,074,790.5 (26,149.5) | 625,557.5 (36,394.0) | 363,224.0 (10,753.5) | 2,173,169.5 (165,214.0) |
| periodic-4096-64 | warm | dense | 1,069,591.8 (4,640.8) | 574,685.0 (18,537.5) | 3,471.2 (100.5) | 1,775.2 (50.2) |
