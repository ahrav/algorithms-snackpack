benchmark_required: true

Compare plain binary search, exact 256-row fences, and flat models with
epsilon 8 and 64 at the same exact lower-bound contract. Measure resident
arrays on one allowed pinned CPU per Linux host. The seven cells use 64 rows
or 131,072 rows. Large shapes are evenly spaced, clustered, gapped with mostly
missing lookups, duplicate-heavy, and a translation near the maximum key.
A hot-cluster cell samples the last 256 rows of the clustered data. Each cell
has 1,024 seeded requests and four explicit endpoint probes. The shifted cell
translates the regular keys and matching queries by the same constant.

Each treatment is one fresh process. The same fixture and query order go to
every candidate. Verify complete Python oracle vectors before timing. Within
a process, decode and allocate the input before timing. Time the build, the
first 1,024-query batch, 32 query batches after two discarded batches, and
index teardown separately. The first-use metric sums build, first batch and
teardown. The first batch uses a fresh index over resident decoded data.
Process launch, filesystem input, fixture construction, and output are
outside the clock. Consume every result through a rolling digest. Report
auxiliary vector capacity and correction windows separately from timing.

Run one discarded process per candidate and cell. Use twelve paired blocks of
four candidate processes in a fixed balanced Latin order, with three cycles
of four rows. Run two fresh baseline processes per block as the A/A control.
Alternate whether the A/A pair precedes or follows the candidate block.
Each process supplies one observation. Inner batches amplify signal.
The candidate with lowest median is selected only if it beats every rival
by the A/A threshold in at least 10 of the 12 paired blocks. The threshold
is the larger of log(1.02) and the 90th percentile absolute log A/A ratio.
The rule is applied to first-use and warm times separately. Report median
warm time per query, A/A threshold, and paired ratio dispersion. The run
count is fixed. Unresolved comparisons stay unresolved.

Use `benches/replay.sh` and preserve source hashes, compiler and native
environment, linked-image hash, full schedule, raw samples, and the
independently verified fixture and answer digests. Inspect optimized
arithmetic and record abstract correction width and retained index bytes.
Elapsed time does not identify hardware stalls. This experiment uses
synthetic read-only inputs and a throughput batch. It cannot establish
cold-cache latency, insert cost, peak memory, or recursive PGM performance.
