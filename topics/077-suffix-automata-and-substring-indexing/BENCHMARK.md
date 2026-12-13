benchmark_required: true

## Question and controls

Which correct implementation returns one batch of overlapping byte counts
fastest here? Compare backwards enumeration, a windows scan, and sparse
and direct suffix automata on each of two Linux machines. Verify every
pattern individually before timing. Consume each count and verify the
sum again in every fresh process. An identical sparse control follows the
same binary, input, scheduling, parser and decision rule.

Use abb with b, ab, bb and ba. Then use 64 and 4096 bytes of xorshift32
(seed 77, high byte capped at 254), its high byte's low bit, alternating
bits and a zero followed by ones (many clones). Query once with an
existing four-byte slice or use 64 requests. Repeat this quartet at
starts (37i + 5) modulo the number of possible starts for zero-based
query i. Use a four-byte hit, a four-byte first-byte miss, a 32-byte hit
and a 32-byte last-byte miss. Byte 255 forces misses.

Start with generated slices resident. First use times index allocation,
append, count propagation including temporary buffer disposal, and the
first batch. Scans borrow input. No output allocation. Discard three
batches, then time lookups on that same index. Use 300000 divided by
text size and query count for scan and model, 12000 divided by query
count for indexed arms. Floor to at least two batches. Report final
index drop separately. Exclude process startup, generation, verification
and printing. First use includes clock overhead and ordinary page faults.
No cache flush, storage access, position lists or repeated updates.

## Fixed descriptive selection

Pin each fresh process to the first allowed CPU. Discard one process per
label and input. Shuffle all five rotations and their reversals with
Python seed 7713. Ten complete blocks balance positions. Each process
receives one label. Compare paired blocks, treating loop iterations as
subsamples. Fresh address spaces reset heap state. Other tenants, CPU
frequency and shared caches can still affect adjacent processes.

For each host, input and phase, the lowest median wins only if every
other candidate loses at least nine blocks and its median paired time
ratio to that leader is at least 1.05 in both order directions. Apply
the same rule in both directions to the identical sparse pair. Separation
there or any zero first duration leaves the affected phase unresolved.
Report medians, median absolute deviation and paired ranges. Abort on
errors or incomplete data, preserve attempts and withhold decisions
for incomplete cells. Fixed budget, one look, no pilot variance,
confidence bounds, power, multiplicity guarantee or population claims.

Inspect linked code. Count starts, query bytes, states, clones, edges,
reserved payload and live allocations outside timing. Capacity omits
allocator headers, transient growth and length ordering scratch.
Do not attribute timing differences to cache or branch events.
