# Measured selection

Both hosts passed four contract groups and verified each answer on all seven workloads.
Each host ran 224 timed and 28 discarded processes. Values below are median microseconds
per snapshot or reused query batch. Rows list Scan / Sparse / Blocked / Shape.
The measured winner must clear the 5% margin in all eight paired blocks.

| Host | Workload | Snapshot medians | Winner | Reused batch medians | Winner |
|---|---|---:|---|---:|---|
| arm | tiny | 0.188 / 0.590 / 0.398 / 0.632 | Scan | 0.056 / 0.030 / 0.089 / 0.067 | Sparse |
| arm | narrow | 68.695 / 1693.959 / 326.519 / 682.571 | Scan | 68.764 / 86.047 / 209.008 / 186.928 | Scan |
| arm | few-wide | 39.613 / 1572.924 / 112.484 / 491.757 | Scan | 39.402 / 0.039 / 0.144 / 0.118 | Sparse |
| arm | many-wide | 20230.566 / 1680.628 / 213.684 / 562.269 | Blocked | 20219.702 / 19.322 / 99.725 / 63.999 | Sparse |
| arm | ties-wide | 20234.736 / 1680.082 / 214.299 / 519.421 | Blocked | 20215.944 / 19.428 / 99.651 / 62.256 | Sparse |
| arm | equal-wide | 20234.853 / 1687.704 / 214.105 / 197.872 | Shape | 20219.307 / 20.165 / 100.218 / 56.273 | Sparse |
| arm | larger | 1400.176 / 13921.197 / 2122.990 / 6095.585 | Scan | 1398.494 / 43.395 / 132.373 / 136.111 | Sparse |
| x86 | tiny | 0.210 / 0.753 / 0.428 / 0.673 | Scan | 0.063 / 0.042 / 0.085 / 0.059 | Unresolved |
| x86 | narrow | 86.821 / 2508.560 / 404.777 / 855.926 | Scan | 88.743 / 79.603 / 223.785 / 184.995 | Unresolved |
| x86 | few-wide | 52.024 / 2648.784 / 139.545 / 654.879 | Scan | 53.998 / 0.059 / 0.131 / 0.105 | Sparse |
| x86 | many-wide | 27063.271 / 2228.987 / 256.329 / 673.700 | Blocked | 27175.430 / 17.498 / 90.758 / 59.630 | Sparse |
| x86 | ties-wide | 26924.395 / 2093.478 / 186.359 / 523.717 | Blocked | 28077.713 / 17.886 / 88.155 / 44.469 | Sparse |
| x86 | equal-wide | 26538.352 / 2128.005 / 247.188 / 250.170 | Unresolved | 27091.570 / 19.743 / 104.597 / 60.170 | Sparse |
| x86 | larger | 1605.122 / 23061.186 / 3260.418 / 8416.978 | Scan | 1616.509 / 40.428 / 121.458 / 109.608 | Sparse |

Scan won both snapshot runs for tiny, narrow, few-wide, and larger. Scanned edges
won many-wide and ties-wide on both. The shape index won equal-wide on Arm.
The same x86 comparison was unresolved. Sparse won eleven of fourteen reused
batches and had the lowest median in two unresolved x86 cases. Arm narrow favored scan.

For many-wide, the blocked snapshot median ranged
from 212.6 to 216.2 µs on Arm
and 226.0 to 362.0 µs on x86.
The evidence archives include min/max for every candidate and the build and query portions.

At 32,768 values the sparse table holds 458,769 entries (7,340,688 bytes of
retained heap capacity, including row headers). The block table has 45,070
entries and 721,504 bytes. Shape adds block IDs and local tables. On wide
inputs the index saw 968 mostly distinct shapes, 723 four-value shapes, and
one shape for all-equal input. These are retained capacities. The input array,
allocator metadata, and peak builder workspace are separate.

A width-8192 scan performs 8,191 value comparisons per query. Sparse combines
two stored entries. Blocked scan compares at most 14 edge elements after the
first value in each edge, plus the top and cross-piece merges. Shape lookup
uses one local offset read per edge plus the same top and cross-piece merges.

Both runs use CPU 0 and native release flags. The Arm host has 64 available CPUs
and rustc 1.98.1. The x86 host has 192 available CPUs, Xeon Platinum 8488C, and
rustc 1.99.0. Raw environment metadata and linked assembly identify the builds.
These are warm aggregate batch observations. The experiment estimates neither
first-touch latency nor per-instruction or cache-event costs.

Exact input commit `5f93babcb9b5a935d901c310cefdb49f9314ccd4`. Replay with `bash benches/replay.sh /tmp/rmq-replay`
from the topic directory on Linux. [Receipt](EVIDENCE_RECEIPT.json).
