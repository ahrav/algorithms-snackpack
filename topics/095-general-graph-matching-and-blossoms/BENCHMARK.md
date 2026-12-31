benchmark_required: true

# Cost per full solve

Given a resident edge list, time validation, construction, search, work
counters, return of the complete partner array and release of private
workspace. No solver heap allocation. Caller input generation, process
startup, output checks, printing and timing analysis are outside. The first
call has fresh process state and includes timer overhead. It does not imply
a flushed cache. Validate it, warm three calls, then time a fixed batch
and divide by repetitions. Consume every result. No state survives a call.

Compare Branch (enumeration), Empty (unseeded) and Seed (greedy first)
through 12 vertices. Use both polynomial solvers at 63 and 64. Include
complete graphs at 3, 4, 6, 8 and 10, both edge orders of the nested six,
paths, disconnected triangles and four-vertex paths whose middle edges
come first. See measurements/run.py for exact cases and repetitions.
A separate 32-clique control passes Seed and Copy through the same path.
It checks the machinery and reveals noise in this one cell.

Run tests, then validate every workload with both solvers where feasible.
A perfect or near-perfect witness attains the vertex bound. For triangles
use the sum of the component bounds. Each sequential fresh process pinned
to one allowed CPU receives one label. Shuffle all six permutations for
three labels and three copies of each order for two labels with seed 95.
Use six paired blocks per host and workload. Keep failed and 60-second
timed-out attempts, stop on error and withhold incomplete comparisons.
No rerolls or optional stopping. Shared machine load can persist across
processes. A block is the analysis unit. Inner calls are subsamples.

For each machine, graph and mode, require a median of paired time ratios
at most 0.95 and at least five strict wins in six against every rival.
Otherwise leave selection open. Show medians and ranges. No variance
pilot, confidence bound, multiplicity-adjusted inference or population
claim. Six blocks resolve order positions, not small effects. No latency
tail claim. Record work counts, disassembly, compiler, flags, affinity,
linked binary and archive identities. Avoid causal hardware claims.
