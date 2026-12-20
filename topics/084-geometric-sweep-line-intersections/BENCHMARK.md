# Benchmark required: true

Measure the time to materialize all closed contact pairs once on one CPU.
The decision is per host, fixture and call state. Use the independent
all-pairs model, sorted spans, and the event queue with vector status.
Compare sorted result vectors including duplicates in separate processes
on every fixture before timing. Reject disagreements. A control label runs
the same all-pairs function in the same linked binary.

The fixed permutation in benches/paths.rs places short disjoint spans,
wide rising parallel lines, and reversed groups of eight at sizes 16, 128,
512 and 2048. The fan shares one point at sizes 16, 128 and 512. Dense
uses distinct pair crossings at sizes 16, 64 and 160, with linear starting
heights and negative square end heights. Equal sums of indices tie the
crossing x. All long segments share both endpoint x coordinates.

Generate and normalize rows before starting the clock. Measure the first
invocation, warm twice more, then time a fixed batch. Divide batch time
by 500, 12, 20, 3, 4 or 2 calls at sizes 16, 64, 128, 160, 512 or 2048.
Each call includes candidate preprocessing, allocations, counters, output
consumption through black_box and destruction. Exclude process startup,
parsing, input construction and presentation. First call means first use
in this process. Operating system caches may persist.

Use a fresh pinned process per assignment. Each of three epochs shuffles
cells, permutes four labels and runs all four cyclic rotations in shuffled
order per cell. Python seed 20261220. Each label appears three times in
each position. Compare within rotation. A fresh address space resets
allocator state. Shared host and frequency effects can persist. Report
12 process values per arm by median and inclusive quartiles. The 12
paired blocks describe one host window. Iterations are subsamples.

Select only a method with median paired time ratio at most 0.90 against
each competitor and strictly faster in at least 10 of 12 pairs against
each. Apply the same rule in either direction to the identical controls.
An A/A separation suspends that cell. The control checks the procedure
and cannot establish statistical calibration. No variance pilot, power,
confidence level, error allocation, pooled inference or significance claims.
The 10% threshold is a practical sensitivity choice across 72 descriptive
cells. One look at completion. Keep failures and timeouts (30 s per
process), stop on error, withhold incomplete cells and retain attempts.

Profile separately through linker wrappers for malloc, calloc and realloc.
Subtract a same-input empty process for approximate request totals. These
counts include runtime effects and miss calls internal to shared libraries.
They measure requested bytes including growth, not peak memory. Inspect
linked disassembly. Use operation counts for algorithmic comparisons.
No cache, branch or instruction-rate claim. Limit conclusions to these
builds, input orders, memory-resident outputs, two Linux CPUs and hosts.
