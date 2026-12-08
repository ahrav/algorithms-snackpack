# Benchmark decision

Benchmark: **true**. Compare sorted, three-way peel with a rank directory,
and explicit-node recursive splitting on the same exact key/value contract.

| Workload | Keys | Queries | Hits | Query pattern |
|---|---:|---:|---:|---|
| tiny-mixed | 16 | 32 | 16 | Uniform |
| medium-hit | 4,096 | 1,024 | 1,024 | Uniform |
| medium-miss | 4,096 | 1,024 | 0 | Uniform |
| large-mixed | 131,072 | 4,096 | 2,048 | Uniform |
| large-hot | 131,072 | 4,096 | 3,686 | 64-key hot set, gapped canonical keys |

Fixture materialization and answer-buffer allocation precede all timers.
Build includes copying, sorting and duplicate checks, construction allocation,
seed trials, and full placement checks. Initial lookup is a batch immediately
after build. After three warmup passes, the warmed timer includes exact queries
and writes to a reused answer buffer. A separate destructor timer measures
index drop. First use adds build, initial lookup and drop. Process startup,
fixture reads and answer formatting stay outside these timers. Retained heap
is vector capacity including keys and values. Peak build memory and serialized
size require separate experiments.

Per cell, discard one process per method, then run 12 fresh process blocks
with each of the six method orders twice. Interleave six pairs of duplicate
sorted processes as an A/A noise check. Stop at the declared count. Select a
winner only if all 12 paired values are more than 5% lower than both rivals.
Report medians, minima, maxima and unresolved cells. Each process supplies one
sample per phase. An independent Python dictionary checks every returned value.
Keep whole-process outputs and linked-image/source hashes in external evidence.

This experiment ranks implementations in these fixtures. The source uses
fixed seeds and synthetic 64-bit keys. Collection retains assembly and seed
work counts. It does not attribute the timing differences to a single CPU
event. Cold caches, variable-length keys, adversarial hashing, packed RecSplit,
and insertion or deletion performance require separate measurements.
