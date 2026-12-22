benchmark_required: true

Compare elapsed time for ordered Manhattan nearest rows in memory on each
of two Linux hosts. Scan, a second scan label as the identical-image A/A
control, k-d boxes, balls and vantage points share a sorted result vector.
First compare every query with an independent full sort. Abort on mismatch.

Use the fixed generator and seed 20261222 in benches/paths.rs. Run 64 and
4096 points at 2, 8 and 32 dimensions. Uniform coordinates, eight diagonal
clusters with queries from the same populations, and equal-distance points
around an origin query exercise selectivity. Ask for four hits on tiny or
tied inputs. Otherwise ask for one and sixteen. The leaf limit is 16.
One immutable snapshot, no writes, one CPU and one native release image
per host. Verify inherited affinity. Collect work, heap capacity, separate
allocation profiles and disassembly. The baseline uses bounded selection.
The full sort is a correctness oracle outside timing.

A fresh process generates the same inputs before the clock. First measures
one build, first query, result and index destruction. This includes first
use of code and allocator with resident inputs. No cache flush. Build
diagnoses construction of a second retained index. Warm measures mean time
per query including result allocation, ordered materialization and drop,
after two untimed batches of 32. Time 80 batches at 64 points and four at
4096. Exclude startup, data generation and retained index teardown there.
The counters in the answer are common instrumentation. Profile separately
with a wrapped binary at zero timed batches and an empty-process control.

Two shuffled epochs per host. Within each workload, choose a random order
and run all five cyclic rotations in shuffled order using Python Random
seed 20261222. Each rotation pairs five fresh processes. Positions balance
within epoch. Assume little carryover after process exit. Keep each failure,
timeout (30 s) or incomplete schedule and withhold selection for that run.
Stop at ten pairs per contrast. Batches and queries are subsamples.

For first and warm separately require a median paired time ratio at most
0.90 and strictly faster in at least eight of ten pairs against every
other real method. Either direction passing between identical scans voids
that decision. Report unresolved cells and inclusive quartiles. No pilot,
variance estimate, confidence claims, multiple-testing inference, tail
claims or generalization to other binaries or machines. The effect size
is a practical threshold. The control can flag noise but cannot calibrate
a false-positive rate. Build times are diagnostic only.
