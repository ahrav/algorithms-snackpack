# Measured replay

Frozen source commit `e65836d70d91057eda6fadb2475c9922041b0d16`. The final lesson keeps all six runtime
input hashes unchanged. Each host passed four Rust contracts and all 28,672
independent Python rank answers. Each ran 336 paired, 168 A/A, and 28
discarded fresh processes. Fixture, oracle, and schedule files match across
hosts. See the exact [receipt](EVIDENCE_RECEIPT.json).

Both hosts ran generic-target Rust with `-C opt-level=3` pinned to CPU 1.
Arm used AArch64 Linux 6.12.115 and Rust 1.98.1 on 64 available CPUs.
Its CPU reported ARM model 1, stepping r1p1. x86-64 used Linux 6.12.116 and
Rust 1.99.0 on an Intel Xeon Platinum 8488C with 192 available CPUs.
The receipt records exact versions, hashes, and member manifests.

## Results

Warmed medians are nanoseconds per query. First-use selections use the
measured component sum of construction, first 1,024-query batch, and index
drop. The four values in each timing column follow binary, fences, model 8,
model 64. For each warm result, the final column is the lowest-median
candidate divided by the second-lowest, using all 12 paired blocks.

| Host | Workload | Warm medians, ns | Warm selection | First-use medians, µs | First-use selection | Warm paired ratio range |
|---|---|---:|---|---:|---|---:|
| arm | tiny | 9.5 / 15.3 / 18.3 / 23.3 | binary | 10.0 / 16.0 / 21.0 / 25.7 | binary | 0.60–0.64 |
| arm | regular | 80.3 / 61.4 / 20.0 / 29.6 | model 8 | 95.5 / 77.4 / 3039.7 / 3032.7 | fences | 0.62–0.75 |
| arm | clustered | 80.8 / 61.4 / 51.5 / 66.5 | model 8 | 95.5 / 77.7 / 3104.3 / 3017.6 | fences | 0.72–0.87 |
| arm | gapped-miss | 79.8 / 61.1 / 44.5 / 57.6 | model 8 | 95.8 / 78.5 / 3099.0 / 3051.7 | fences | 0.72–0.85 |
| arm | duplicates | 74.1 / 58.7 / 50.9 / 60.3 | model 8 | 91.0 / 70.5 / 186.2 / 199.8 | fences | 0.82–1.05 |
| arm | shifted | 79.7 / 60.8 / 20.8 / 30.0 | model 8 | 98.1 / 77.2 / 3041.5 / 3043.1 | fences | 0.58–0.76 |
| arm | hot-cluster | 43.2 / 44.3 / 30.9 / 36.6 | model 8 | 43.3 / 48.6 / 3059.4 / 2943.9 | unresolved | 0.69–0.87 |
| x86 | tiny | 5.1 / 7.6 / 10.4 / 13.2 | binary | 5.7 / 8.5 / 12.8 / 15.6 | binary | 0.63–0.74 |
| x86 | regular | 36.9 / 28.8 / 11.8 / 19.5 | model 8 | 56.2 / 51.1 / 1974.7 / 1949.6 | fences | 0.59–1.40 |
| x86 | clustered | 37.2 / 28.8 / 41.3 / 50.9 | fences | 56.7 / 50.6 / 1918.9 / 1921.3 | unresolved | 0.75–0.78 |
| x86 | gapped-miss | 37.0 / 28.9 / 34.9 / 47.6 | fences | 57.0 / 51.5 / 1899.6 / 1894.7 | fences | 0.81–1.27 |
| x86 | duplicates | 37.9 / 30.4 / 39.7 / 51.3 | unresolved | 57.2 / 50.4 / 188.2 / 210.6 | fences | 0.75–1.32 |
| x86 | shifted | 37.3 / 28.8 / 11.8 / 19.5 | model 8 | 56.9 / 52.7 / 1973.3 / 1951.1 | unresolved | 0.42–0.78 |
| x86 | hot-cluster | 19.5 / 22.6 / 35.5 / 42.3 | unresolved | 20.6 / 27.3 / 1929.1 / 1943.0 | unresolved | 0.81–1.49 |

The warm A/A factor ranged from 1.03 to 1.12 on Arm and from 1.03 to
1.24 on x86-64. The x86 duplicate and hot first-choice comparisons failed
the 10-of-12 warm rule. Fences won five of seven first-use cells on Arm
and three on x86-64. Binary search won tiny on both. Four first-use cells
were unresolved across the two hosts. Exact ratios and component
medians are in the retained `native/summary.json` next to the archives.

On 131,072 regular keys, model 8 used one segment and 192 retained heap
bytes. Fences used 512 samples and 4,096 bytes. The 1,024 clustered
segments used 49,152 bytes. Both parameters gave 511 segments on gapped
keys. In the duplicate cell, model 64 reduced 1,024 segments to 513, yet
the vector retained the same 49,152 bytes. Across verified queries the
largest observed correction widths were at most 16 and 128 rows for
model 8 and 64. Fences corrected over at most 256. Data bytes are common.
The report counts vector capacity, rather than allocated pages or peak build storage.

Optimized library assembly lowers the fixed-point query multiply and
scale to integer multiplication and shifts on both targets. The builder
contains wide division calls. These observations identify executed code
paths in the source and instruction shapes in the library assembly. They
do not attribute a host timing difference to a specific hardware event.

The initial scratch witness passed all rank assertions on both hosts.
Its archive included macOS metadata sidecars, so cleanup in that invocation
returned nonzero. The exact committed archives used Git and the native
replays exited successfully.

Local mutation checks rejected dropping the first absent integer after
a run, routing past equal fences, and excluding the upper insertion rank.
This replay measures resident lookups on a fixed synthetic workload. The
first batch does not establish cold-cache, disk-backed or application
latency. The flat model has no recursive PGM routing.
