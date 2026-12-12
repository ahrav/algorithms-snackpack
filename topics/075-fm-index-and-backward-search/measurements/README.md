# Measurement and selection

Exact executable source commit `163c2f1d068548960b8017a384648aff490f7fa3`. The path-limited archive includes
the unchanged Topic 074 induced sorter and the Topic 075 implementation and
runner. See [the receipt](EVIDENCE_RECEIPT.json) for hashes, host identity and
external raw archive paths.

Both required Linux hosts verified four Rust contracts and 500 candidate/pattern
answers for each operation. Each ran 448 measured, 56 discarded, and four
separate oracle processes. The native builds use opt-level 3 and target-cpu
native. One available logical CPU per host pins the query processes. Exact
flags, kernel, toolchain, CPU count, linked disassembly and raw samples are
retained. Build measurements are ns/index. Count and locate are ns/query.
The table gives the selected candidate and median ± median absolute deviation.
An unresolved cell includes the lowest observed median.

| Host | Workload | Build | Count | Locate |
|---|---|---|---|---|
| arm | tiny | sa 7832 ± 89 | fm16-8 31 ± 0 | fm16-8 82 ± 0 |
| arm | wide | sa 1890830 ± 14058 | fm16-8 148 ± 1 | fm16-8 193 ± 3 |
| arm | narrow | sa 1953272 ± 16076 | sa 309 ± 1 | sa 319 ± 3 |
| arm | periodic | sa 226240 ± 1330 | Unresolved (fm64-8 57) | sa 1635 ± 2 |
| x86 | tiny | sa 9410 ± 248 | fm16-8 27 ± 0 | fm16-8 70 ± 1 |
| x86 | wide | sa 2144092 ± 61842 | fm16-8 165 ± 5 | fm16-8 204 ± 4 |
| x86 | narrow | sa 2254372 ± 24077 | Unresolved (fm16-8 439) | sa 459 ± 2 |
| x86 | periodic | sa 253864 ± 1781 | Unresolved (fm16-8 70) | sa 1414 ± 9 |

Capacity includes retained vector capacities and the FM alphabet map. It
excludes object headers, allocator overhead, and peak builder workspace.
The last column is the LF walk cost per locate batch at strides 8 and 64.

| Workload | Scan B | SA B | FM 16/8 B | FM 64/8 B | FM 64/64 B | Hits | LF steps 8 / 64 |
|---|---:|---:|---:|---:|---:|---:|---:|
| tiny | 48 | 440 | 884 | 764 | 716 | 32 | 100 / 532 |
| wide | 32768 | 294920 | 4321836 | 1163820 | 1135148 | 24 | 72 / 808 |
| narrow | 32768 | 294920 | 189036 | 127596 | 98924 | 24 | 104 / 832 |
| periodic | 8192 | 73736 | 47724 | 32364 | 25196 | 18419 | 49104 / 564472 |

Suffix arrays won every measured construction cell. The 16/8 FM layout won
count and locate on tiny and wide inputs on both hosts. Suffix arrays won
narrow and periodic locate on both hosts, and narrow count on Arm. Periodic
count on both hosts and narrow count on x86 were unresolved under the declared
criterion. The wide 16/8 win costs 4.32 MB of capacity versus 0.295 MB for the
suffix array. Choose a rank layout against the space budget before applying a
latency result.

The periodic batch returned 18,419 offsets. With the same FM rank layout,
stride 64 cut sample capacity and raised the batch from 49,104 to 564,472 LF
steps. Both samplers still returned every offset. Positions are materialized
into a preallocated vector and checksummed. Timings apply to resident synthetic
text and batches. Cold page faults, serialized size, text-order sorting, output
allocation, and peak build memory need their own measurements. Median absolute
deviation and paired ratios are descriptive.


## All medians and median absolute deviations

| Host | Workload | Phase | Candidate ns/op |
|---|---|---|---|
| arm | tiny | build | sa 7832±89 · fm16-8 9018±92 · fm64-8 8916±258 · fm64-64 9019±115 |
| arm | tiny | count | sa 93±1 · fm16-8 31±0 · fm64-8 57±0 · fm64-64 57±0 · scan 146±0 |
| arm | tiny | locate | fm16-8 82±0 · fm64-8 134±0 · fm64-64 448±1 · scan 155±1 · sa 96±1 |
| arm | wide | build | fm16-8 3318108±6210 · fm64-8 2393035±8524 · fm64-64 2370174±8878 · sa 1890830±14058 |
| arm | wide | count | fm16-8 148±1 · fm64-8 231±4 · fm64-64 237±3 · scan 67160±34 · sa 317±1 |
| arm | wide | locate | fm64-8 296±9 · fm64-64 875±10 · scan 72412±75 · sa 326±0 · fm16-8 193±3 |
| arm | narrow | build | fm64-8 2196077±18636 · fm64-64 2189206±22734 · sa 1953272±16076 · fm16-8 2205928±11454 |
| arm | narrow | count | fm64-8 739±15 · fm64-64 740±16 · scan 71140±1500 · sa 309±1 · fm16-8 425±6 |
| arm | narrow | locate | fm64-64 1528±59 · scan 71441±259 · sa 319±3 · fm16-8 498±14 · fm64-8 820±31 |
| arm | periodic | build | fm64-64 271528±2974 · sa 226240±1330 · fm16-8 273275±3472 · fm64-8 271084±1124 |
| arm | periodic | count | fm64-64 59±1 · scan 16723±4 · sa 259±2 · fm16-8 59±2 · fm64-8 57±0 |
| arm | periodic | locate | scan 18494±26 · sa 1635±2 · fm16-8 42614±139 · fm64-8 68625±311 · fm64-64 864668±1727 |
| x86 | tiny | build | sa 9410±248 · fm16-8 11368±322 · fm64-8 11352±164 · fm64-64 10961±140 |
| x86 | tiny | count | sa 130±0 · fm16-8 27±0 · fm64-8 48±0 · fm64-64 48±0 · scan 125±2 |
| x86 | tiny | locate | fm16-8 70±1 · fm64-8 118±4 · fm64-64 437±5 · scan 143±2 · sa 132±1 |
| x86 | wide | build | fm16-8 3799896±139850 · fm64-8 2665558±54436 · fm64-64 2729999±80929 · sa 2144092±61842 |
| x86 | wide | count | fm16-8 165±5 · fm64-8 237±12 · fm64-64 230±8 · scan 80340±1848 · sa 460±10 |
| x86 | wide | locate | fm64-8 276±2 · fm64-64 818±39 · scan 92377±928 · sa 462±8 · fm16-8 204±4 |
| x86 | narrow | build | fm64-8 2504809±48948 · fm64-64 2461980±58236 · sa 2254372±24077 · fm16-8 2465100±25176 |
| x86 | narrow | count | fm64-8 625±7 · fm64-64 621±3 · scan 76256±2341 · sa 453±7 · fm16-8 439±6 |
| x86 | narrow | locate | fm64-64 1288±17 · scan 92745±1696 · sa 459±2 · fm16-8 495±10 · fm64-8 698±22 |
| x86 | periodic | build | fm64-64 314488±16682 · sa 253864±1781 · fm16-8 312346±15408 · fm64-8 296609±1924 |
| x86 | periodic | count | fm64-64 70±3 · scan 18612±986 · sa 276±1 · fm16-8 70±2 · fm64-8 71±5 |
| x86 | periodic | locate | scan 22148±54 · sa 1414±9 · fm16-8 38798±1140 · fm64-8 66606±3573 · fm64-64 866032±3865 |
