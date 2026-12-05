# Benchmark decision

Benchmark: true.

Compare direct window sort, direct selection, a node-local binary wavelet
tree, and a level-wise wavelet matrix. Use the exact Rust source and one
Python-generated fixture per workload on each required Linux host.

Eight shapes vary sequence length, alphabet, window width, 90% zero skew, and
quantile/rank/frequency mix. Counts use direct scans for both direct candidates.
A quantile starts with a scratch copy of its window. The budget for a query batch
includes copying, candidate work, and writing scalar answers to a common buffer.
Process startup, fixture parsing, answer buffer allocation, and result export
are outside its timer. The recorded process duration includes them.
A fixture starts in memory, and each new index is constructed before the
first query. First use is the sum of three separately timed stages: build,
the first batch, and teardown. Reuse measures eight more batches averaged
inside the same process. The teardown timer runs after those eight reuse
batches.

Use one discarded order and eight timed rounds per workload. The four
candidate orders balance positions and immediate predecessors. Pin children
to the first allowed CPU on Linux. Each candidate runs in its own process.
Choose the lowest median only when it is at least 5% faster than every other
candidate in every paired round. Record the median, minimum, and maximum
across processes. The eight batches within a process give one process sample.
Stop after the declared eight rounds.

The independent Python oracle uses sorted slices, prefix counts, and direct
interval membership. It checks every answer from every process. The workload
also checks that the last repeated batch matches the first. Keep payload
capacity, compiler flags, exact binaries, input fixtures, paired raw samples,
and generated-code excerpts. The experiment measures warm reuse and a first
batch immediately after setup on two native builds. Capacity excludes allocator
headers, temporary builder storage and inline object headers. Times measure
these concrete implementations. Attribute differences to execution stages only
at the granularity of the timers.
