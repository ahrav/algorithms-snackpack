benchmark_required: true

## Decision before collection

Compare direct wide integer turns, a binary64 comparison with exact tie resolution,
and a six-product signed area expansion on fixed i32 data. Validate each sign
against the expansion and each ordered hull against a separate boundary walk.
The walk is a test oracle. The performance question concerns the turn arithmetic
in identical scans. Reject any mismatch before timing.

Xorshift32 seed 83 gives 8, 256 or 4096 triples of scattered points. At 4096
also replace every fourth triple or all triples with unit turns, or use points
on one line. The latter shapes repeat the origin. Flatten each batch for a
separate hull experiment. Count ties, turns and output vertices outside the timer.

A fresh pinned process builds the input outside the timer. First use times one
batch on resident input, including timer overhead. Warm use discards one full
epoch and times one equal epoch. An epoch runs floor(1000000 / triples) batches
of signs or floor(100000 / triples) whole hulls. Charge the sign reduction or
the input copy, sort, deduplication, scans, output exposure and destruction.
Report ns per triple or per input point. Exclude process launch, input generation,
oracle, printing and disk. Each turn reads six i32 values and allocates nothing.
A hull copies three points per triple then reserves one output vector for
unique points plus one when there are at least three. Inspect the linked code
and count paths. No hardware-counter attribution or tail claim.

## Assignment and stopping

Use three independently shuffled four-block balanced orders per cell with
Python seed 83. Each label occupies each position once per cycle and follows
each other label once within the four blocks. A block pairs four fresh processes
including the direct path under a second label. Inner repetitions are subsamples.
New processes reset private state. Shared hardware and load can still couple runs.

Stop at 12 blocks per cell. Select only if the median paired time ratio against
each competitor is at most 0.95 with at least 10 strictly faster pairs each.
Apply the same rule in both directions to the identical direct labels. A flag
or lack of separation leaves that cell unresolved. Retain failures, abort on
a 20 second timeout, invalid identity or incomplete schedule, and withhold
selection for incomplete runs. Report medians and inclusive quartiles. The
5 percent margin is a practical threshold. First use at small sizes is sensitive
to timer noise. No pilot, significance tests, confidence level, correction for
multiple comparisons or optional extension. These are descriptive decisions
for 24 cells per host on these two builds, with no population inference.
