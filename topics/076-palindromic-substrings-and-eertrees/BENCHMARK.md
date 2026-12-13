benchmark_required: true

## Contracts and cost

Compare complete input calls on two specific Linux builds. Summary returns
the earliest longest interval and the total of nonempty occurrences.
Compare independent expansion, two Manacher passes and append-only tree
construction. Prefix returns the entire vector of distinct counts. Compare
suffix scans inserting owned copies into an ordered set with tree appends.
The set can borrow slices when backed by immutable text. This baseline
models owned keys. Direct reversal of all intervals is an untimed oracle
for the combined contract. An independent interval recurrence verifies
every timed summary input before selection. Full vectors must agree too.

Use the 11-byte example, then 64 and 4096 bytes for summary or 64 and
512 bytes for prefix. At each size use the high byte of xorshift32 seeded
with 76, its low bit, constant zero and alternating zero/one. The smaller
prefix bound limits cubic work for owned repeated keys. No random reads,
chunking, edits, storage I/O or concurrent writers.

## Protocol

The measured operation starts with an existing byte slice. Process startup
and generation are outside. First use times one call through return,
including internal teardown. Output disposal follows the first clock.
Then discard three calls. Warm time includes allocation, construction,
outputs and drop on every call. Consume materialized outputs through
black_box. Normalize by the fixed loop count in run.py. One discarded
process per label precedes measured blocks. First use includes clock
overhead and has no guarantee of cold hardware caches.

One treatment per fresh process, pinned to the first allowed Linux CPU.
Use all rotations and reversals of the four summary labels once and the
three prefix labels twice. Shuffle complete orders with seed 7612.
A block supplies a paired contrast. Eight summary or twelve prefix blocks
per cell balance each label across positions and scan directions.
Within-process calls are subsamples. Shared cache, allocator history
within one process, frequency and neighbors can affect these observations.
Compare identical linked code under control and radii (summary) or tree
(prefix) labels. Require the same settings, output checks and parser.

## Fixed descriptive decision

For each host, phase and input, choose the lowest median only when every
competitor takes at least 1.05 times as long by median paired ratio in
both directions, and loses at least 7/8 or 10/12 blocks. If the same rule
separates identical labels in either direction, leave that cell unresolved.
Zero first-use durations also leave first use unresolved. Save median,
median absolute deviation and paired ranges. Retain failures, abort on
incorrect output or failed execution, and make no selection for incomplete
blocks. No retries for a winner.

This fixed budget detects consistent descriptive differences. No pilot
variance, inferential confidence, power, family error guarantee, repeated
null calibration or host population inference. Inspect linked disassembly,
operation counts and capacity separately. Timing alone cannot attribute
a cache, branch or allocator effect. Keep raw process logs outside Git.
