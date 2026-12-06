# Benchmark decision

**benchmark: true**

Compare scan, dense prefixes, an eight-word rank directory, and the same
directory with one select sample per 32 ones. Run the lab on Arm64 and x86-64
Linux. Use native CPU code generation and one process at a time. Record OS,
hardware, available CPUs, target features, source and binary hashes, and
the final linked disassembly when available.

Use eight named shapes with 128 queries per shape. Compare dense and sparse
rank and select with the same fixture per density. The other shapes cover a
small mixed query set, select across a long empty span, clustered boundary
lookups, and a larger mixed working set. The Python runner builds a sorted
list of set positions and checks every answer by direct ordinal indexing or
binary search. It dirties high padding in every partial final word.

Each process parses its fixture first. Time one index build, warm the query
set once, time 16 query batches and divide by 16. Read every answer for the
oracle after timing. Time the index drop separately. Query timing includes
the public operation and consuming its result. Resident fixture parsing,
oracle work, output, and process startup are outside the timer. A first-use
model adds build, one warmed batch, and teardown. It estimates a one-batch
cost with already resident input and warmed queries.

Each block contains one fresh process per method. Run one discarded block
and eight measured blocks per shape. Rotate the four-method order so every
method occupies each process slot twice and every pair is order-balanced.
Keep every run. Select a unique winner only when its paired median time ratio
is at most 0.95 and it wins at least seven of eight blocks against each
rival. Report the median, observed range, and structural bytes. Each process
is one sample. The 16 batches inside it amortize timer overhead.

Operation counts are structural. Dense rank touches at most one data word.
Block rank touches at most eight. Sampled select can cross every word between
a sample and the requested ordinal. The runner records the maximum sample
span and initialized and allocated metadata bytes. Timing alone leaves the
microarchitectural cause unknown. This test uses warmed queries and ordinary
host scheduling.
