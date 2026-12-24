benchmark_required: true

## Decision before measurement

Measure elapsed nanoseconds on each of two Linux hosts. Compare complete
answer vectors from live traversal (W), a single tour forest (S) and nested
levels (L) with fresh union by root on each queried snapshot. A repeats W
with the same image. Reject the run on any mismatch before timing.

Each trace starts with a chain. Each round deletes its designated edge, asks
across the cut, restores the edge and asks back. Replacement rounds add
a link from first to last before the cut and remove it after restoration.
The two deletions in those rounds both have replacements. Other rounds
remove one bridge. Endpoints vary deterministically within the two pieces.

| Trace | Vertices | Left size | Extra gaps within each side | Replacement rounds | Queries per round |
|---|---:|---:|---|---|---|
| tiny | 8 | 4 | 2 | none | 2 |
| bridge128 | 128 | 64 | none | none | 2 |
| bridge | 1024 | 512 | none | none | 2 |
| replace | 1024 | 512 | none | all | 2 |
| mixed | 1024 | 512 | none | even including zero | 2 |
| smallside | 1024 | 8 | 2 to 5 | none | 2 |
| internal | 1024 | 512 | 2 to 5 | none | 2 |
| alternate | 1024 | 512 | 2 to 5 | all | 2 |
| readmany | 1024 | 512 | 2 to 5 | none | 32 |
| readfew | 1024 | 512 | 2 to 5 | none | one after restoration every 16 rounds |

Use 16 rounds for tiny and 96 for all others. Extra gap g inserts every
pair at distance g within each side. The repeated internal scan is adversarial
for one forest. Use three separate process populations per trace.

* Build times allocation, initial insertions, consumption and destruction.
* First times build and a complete replay including output and destruction.
* Warm builds and runs one full trace before timing the second trace. The
  live slots repeat. Promotions persist. Include updates, queries, output
  allocation, consumption and drop. Exclude final index destruction.

All exclude program launch, input generation, checks and printing. First use
is process-local. OS page caches can persist. The same counters run in every
sample. Record capacity, buffer growths, inspected entries, promotions and
aggregate recomputations separately. Retain disassembly. Limit explanations
to observed work counts. No tail, instruction, allocator or cache claims.

## Assignment and selection

Pin each process to the first allowed CPU. Rust 1.99.0, edition 2024,
optimization 3, native CPU. Seed 88 shuffles cells and the six choices of
outer labels. Per block run all four labels then reverse the order, each in
a fresh process. Each label occupies every position three times across
forward and reverse orders. Mirroring balances additive linear drift.
Assume negligible carryover beyond shared host noise. Average the two
same-label processes within each block. Analyze six paired blocks per cell,
never the individual operations. Report medians and inclusive quartiles.

Select only if the median paired time ratio is at most 0.95 against each
distinct rival and the method wins at least five blocks against each. If
either traversal label beats the other by that rule, withhold the cell.
This identical-image control checks for large splits. It cannot establish
null calibration. Fixed descriptive budget, 30 cells per host, one look,
1440 timing processes per host. No pilot variance estimate, power target,
confidence bound, pooled inference or family error guarantee. Keep every
attempt. Stop on failure or a 30 second process timeout. The receipt fixes
source, image, environment, run IDs and archives. Generalize only to the
recorded traces, machines and build.
