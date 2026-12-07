# Benchmark decision

Benchmark: true. Compare plain sorted storage, delta blocks, a global
Elias-Fano index and fixed-block Elias-Fano. Select by an identical query
contract, and report retained allocation capacities in bytes.

## Workloads and controls

One fresh process is one sample. Python generates eight fixtures with 256
queries each. Tiny mixed has 24 densely spaced offsets. Dense access and dense
predecessor each have 8,192 offsets. Uniform-wide, aligned clusters, long
duplicate runs and a final outlier gap each have 65,536 offsets. Large mixed has
1,048,576 clustered offsets. The mixed cells alternate access and predecessor.
Predecessor includes exact hits, nearby misses, broad probes and end conditions.

Verify all replies in separate native processes against Python's list indexing
and `bisect_right`. Retain the same fixtures on both hosts. Use native release
compilation and pin each host's parent process to one permitted CPU for replay.
Discard one process per layout and cell. Run twelve balanced blocks per cell,
each with four timed processes. Repeat every four-order cycle three times. Run
eight adjacent plain/plain pairs per cell to estimate same-implementation
variation. Keep all results and stop at the scheduled count.

The first query batch runs immediately after index construction. The warmed
measurement follows four internal warmup batches and averages 32 batches per
process, or 128 for tiny. Both query times include query dispatch, bounds checks
and digest accumulation. Build and drop use repeated allocations and separate
timers after the query experiment. Build includes validation and materializing
the layout from an existing sorted slice. File reads, parsing, process launch,
fixture generation and oracle checks are outside these intervals. The first-use
model adds build, immediate-first batch and drop from one process. It is a
model of these measured phases with allocator reuse and no cache eviction.

For each decision use the layout with the lowest observed median as the lead.
Require its paired median-ratio bootstrap interval (2,000 resamples, middle
95 percent) against each rival to clear the practical margin. The margin is
the greater of 3 percent and the observed 80th percentile of absolute
plain/plain log-ratios. Retain unresolved rivals. Intervals are pairwise and
descriptive at these sample counts, without a simultaneous coverage claim.

Storage counts retained vector capacity including directory and word padding.
The common inline handle, allocation headers and temporary memory are outside
this count. Plain access reads one value. Delta reconstructs at most 127 gaps.
Select examines at most eight words after finding a group and uses six
in-word popcount steps. Inspect linked disassembly to confirm the select and
delta paths remain in the binary. Elapsed time does not attribute CPU cycles
to the cache or branch predictor. The raw receipt retains the linked image,
fixture and run identities. Disk I/O, cold-cache latency, peak memory and
production posting-list intersections require separate workloads.
