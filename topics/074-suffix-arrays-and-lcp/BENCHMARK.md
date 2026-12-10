# Benchmark decision

`benchmark = true`. Select a constructor, an adjacent LCP method, and a
count-query method on the declared synthetic workloads. Keep the three
boundaries separate.

| Corpus | Bytes | Shape |
|---|---:|---|
| Tiny | 32 | Deterministic varied bytes |
| Wide | 16,384 | Deterministic varied bytes |
| Small alphabet | 16,384 | Four symbols |
| Periodic | 16,384 | Repeated 16-byte block |
| Equal | 16,384 | One repeated symbol |
| Large | 262,144 | Deterministic varied bytes |

Each independent sample is a fresh process. Discard one full process per
method and cell. Run twelve paired blocks, using each order equally. Verify
all workloads before running timing processes. Report per-block-normalized
medians and interquartile ranges. Select the median leader only if it beats
each alternative in at least ten blocks and each median paired ratio is at
least 1.05. The fixed block count is the stopping rule.

Build times include allocation and output teardown. LCP times include its
workspace and teardown, with its input suffix array already constructed.
Queries count 128 fixed patterns per batch with the corpus resident and
index built. Use input lengths 1, 4, 16 and 24, mutate the last byte of one
third, and retain overlaps. The batch consumes counts. Location
enumeration, text-order sorting, process launch, corpus generation, and
file I/O are outside the timer. Compare first use by charging the separate
construction cost to the query method. That estimate comes from medians
of separate boundaries.

The independent diagnostic replays the direct comparator to count prefix
byte pairs. The sum of adjacent LCP lengths counts successful pairs for the
direct LCP pass. Retain the optimized library assembly as a build artifact.
Elapsed time alone supports the selection within these controls. The
experiment does not attribute the gap to specific hardware events.
