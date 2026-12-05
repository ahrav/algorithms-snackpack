# Native measurements

The source identity, archive hashes, binary hashes, processors, and flags are
in [the evidence receipt](EVIDENCE_RECEIPT.json). Each host checked four Rust
contracts and every one of 27,648 process answers against the Python oracle.
Both hosts used identical input bytes. Each used 256 timed and 32 discarded
fresh processes, pinned to CPU 0. The seven build, test, and documentation
gates and the additional workspace all-targets test are separate local checks.

The measured source is commit `a77d599`. Review fixes after measurement added
the workspace lint table to `Cargo.toml`, `#[must_use]` to the eight public
functions in `src/lib.rs`, crate-level doc comments to `examples/measure.rs`,
`examples/trace.rs` and `tests/contracts.rs`, and a checked integer conversion
to `tests/contracts.rs`. They also named the drop timer position here and in
`BENCHMARK.md`. `benches/run.py`, `benches/replay.sh` and every executable
line of `examples/measure.rs` are unchanged.

Each cell gives the winning candidate and median [minimum, maximum] in
microseconds per 96-query batch. Unresolved cells give the lowest median in
parentheses. A candidate wins only when every timed round is at least 5%
faster than all three alternatives in the same round.

| Shape | Arm first use | Arm reuse | x86 first use | x86 reuse |
|---|---|---|---|---|
| tiny-quantile | unresolved (select) 4.49 [4.31, 5.34] | unresolved (select) 1.95 [1.86, 2.06] | unresolved (select) 5.46 [5.17, 6.80] | unresolved (select) 1.77 [1.60, 2.12] |
| narrow-quantile | select 4.76 [4.57, 5.42] | select 2.05 [1.93, 2.12] | select 6.62 [4.66, 7.39] | select 2.20 [1.48, 2.62] |
| wide-quantile | select 203.40 [203.16, 204.17] | unresolved (matrix) 10.54 [10.48, 12.06] | select 246.82 [199.49, 256.24] | unresolved (tree) 12.43 [11.15, 12.87] |
| wide-quantile-skew | select 188.08 [186.62, 200.00] | unresolved (matrix) 10.12 [10.07, 10.44] | select 179.25 [177.85, 183.26] | unresolved (tree) 11.12 [11.04, 13.27] |
| full-span-mixed | tree 60.75 [59.68, 63.04] | unresolved (tree) 2.15 [2.13, 2.21] | tree 62.15 [60.14, 76.48] | unresolved (tree) 2.85 [2.84, 4.57] |
| large-alphabet-mixed | select 83.12 [82.96, 331.91] | unresolved (matrix) 25.03 [24.49, 56.99] | select 57.90 [40.30, 86.92] | unresolved (tree) 27.30 [25.45, 29.93] |
| large-alphabet-mixed-skew | select 83.35 [82.84, 83.94] | matrix 22.43 [22.19, 22.73] | select 41.80 [37.56, 53.18] | unresolved (matrix) 25.49 [23.13, 26.50] |
| narrow-counts | unresolved (select) 2.26 [2.17, 2.48] | unresolved (select) 0.64 [0.58, 1.05] | unresolved (select) 2.30 [1.68, 3.06] | unresolved (sort) 0.67 [0.58, 0.92] |

First use adds three separately timed stages: build, first batch, and drop.
Reuse averages eight further batches once per process. The drop timer runs
after those eight reuse batches. Prefix rank workload endpoints are sized
separately from the location of the quantile and frequency windows. The input
and oracle are outside the timer. There is no cache-eviction stage.

On the uniform 8,192-value workload with 2,048-value windows, each direct
batch copies 196,608 values and sort or selection touches that scratch.
Each indexed quantile uses eight splits, for 768 splits and 1,536 endpoint
rank calls per batch. Arm median reuse was 199.28 µs for selection, 10.63 µs
for the tree and 10.54 µs for the matrix. On x86 it was 240.01 µs, 12.43 µs,
and 12.87 µs respectively. Arm build medians were 565.96 µs for the tree and
203.53 µs for the matrix. On x86 they were 790.71 µs and 271.83 µs.
The retained heap capacities were 36,728 and 16,896 bytes for tree and matrix
on both hosts, excluding inline headers, allocator overhead and build
temporaries. The tested matrix uses a global pair of build buffers. The
tree builds child buffers per node. The capacity measurement covers the
retained object and does not attribute elapsed time to those allocations.

The linked native splits include population-count instructions, `cnt` on Arm
and `popcnt` on x86. The timings measure stage durations. They do not isolate
cache behavior, total allocation count, or the latency of one instruction.
Candidate-level rank paths and the sorted-slice oracle are independently
verified for correctness. The two native toolchains differ.

Replay with `bash benches/replay.sh /tmp/topic069-replay` from this crate after
creating a fresh output directory. Raw inputs, samples, distributions, and
assembly excerpts are retained outside Git at the paths in the receipt.
