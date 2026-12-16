# Exact-source LZ77 measurements

Times are microseconds per complete call, median [minimum, maximum] across six process samples.
Full per-candidate values and work counters are in results.csv. Each cell includes a duplicate control.
In decode rows the probes and comparisons columns repeat the counters of that process's untimed validation encode; decoding performs no search.
A Selected value marked (note) is explained under "Decode selections on identical streams".

| Host | N | Shape | Operation | Fastest median | Selected | Control |
|---|---:|---|---|---|---|---|
| arm | 32 | random | encode | chain4 0.759 [0.743, 0.768] | chain4 | pass |
| arm | 32 | random | decode | chain4 0.121 [0.117, 0.123] | unresolved | pass |
| arm | 32 | run | encode | greedy 0.062 [0.062, 0.063] | greedy | pass |
| arm | 32 | run | decode | chain4 0.107 [0.105, 0.109] | chain4 (note) | pass |
| arm | 32 | trap | encode | greedy 0.219 [0.217, 0.222] | greedy | pass |
| arm | 32 | trap | decode | chain4 0.111 [0.109, 0.111] | chain4 (note) | pass |
| arm | 32 | prefix | encode | greedy 0.485 [0.476, 0.488] | greedy | pass |
| arm | 32 | prefix | decode | chain4 0.107 [0.107, 0.109] | chain4 (note) | pass |
| arm | 512 | random | encode | chain4 3.135 [3.092, 3.387] | chain4 | pass |
| arm | 512 | random | decode | chain4 0.778 [0.774, 0.787] | unresolved | pass |
| arm | 512 | run | encode | chain4 2.938 [2.928, 2.968] | chain4 | pass |
| arm | 512 | run | decode | lazy 0.939 [0.931, 0.946] | unresolved | pass |
| arm | 512 | trap | encode | chain4 2.985 [2.961, 3.200] | unresolved | fail |
| arm | 512 | trap | decode | greedy 0.604 [0.598, 0.614] | unresolved | pass |
| arm | 512 | prefix | encode | chain4 3.302 [3.291, 3.383] | chain4 | pass |
| arm | 512 | prefix | decode | greedy 0.732 [0.719, 0.744] | unresolved | fail |
| arm | 4096 | random | encode | chain4 26.979 [26.293, 27.610] | chain4 | pass |
| arm | 4096 | random | decode | lazy 4.665 [4.626, 4.751] | unresolved | pass |
| arm | 4096 | run | encode | chain4 19.648 [19.536, 19.840] | chain4 | pass |
| arm | 4096 | run | decode | lazy 6.815 [6.795, 6.845] | unresolved | pass |
| arm | 4096 | trap | encode | chain4 19.754 [19.742, 21.212] | chain4 | pass |
| arm | 4096 | trap | decode | lazy 3.631 [3.610, 3.997] | unresolved | pass |
| arm | 4096 | prefix | encode | chain4 22.667 [22.605, 22.841] | chain4 | pass |
| arm | 4096 | prefix | decode | lazy 4.726 [4.691, 4.758] | unresolved | pass |
| x86 | 32 | random | encode | chain4 0.435 [0.426, 0.488] | chain4 | pass |
| x86 | 32 | random | decode | chain4 0.092 [0.086, 0.125] | unresolved | pass |
| x86 | 32 | run | encode | greedy 0.052 [0.049, 0.082] | unresolved | fail |
| x86 | 32 | run | decode | chain4 0.080 [0.078, 0.170] | unresolved | fail |
| x86 | 32 | trap | encode | greedy 0.189 [0.185, 0.192] | greedy | pass |
| x86 | 32 | trap | decode | chain4 0.084 [0.082, 0.086] | chain4 (note) | pass |
| x86 | 32 | prefix | encode | greedy 0.359 [0.349, 0.407] | unresolved | pass |
| x86 | 32 | prefix | decode | chain4 0.091 [0.089, 0.153] | unresolved | pass |
| x86 | 512 | random | encode | chain4 2.639 [2.488, 2.767] | chain4 | pass |
| x86 | 512 | random | decode | greedy 0.766 [0.670, 0.863] | unresolved | fail |
| x86 | 512 | run | encode | chain4 2.625 [2.291, 4.217] | chain4 | pass |
| x86 | 512 | run | decode | chain4 1.130 [1.123, 1.218] | unresolved | fail |
| x86 | 512 | trap | encode | chain4 2.331 [2.316, 2.524] | chain4 | pass |
| x86 | 512 | trap | decode | greedy 0.534 [0.531, 0.554] | unresolved | pass |
| x86 | 512 | prefix | encode | chain4 2.611 [2.572, 2.657] | unresolved | fail |
| x86 | 512 | prefix | decode | chain4 0.645 [0.640, 1.091] | unresolved | fail |
| x86 | 4096 | random | encode | chain4 25.676 [24.802, 30.048] | chain4 | pass |
| x86 | 4096 | random | decode | greedy 5.131 [4.509, 5.412] | unresolved | pass |
| x86 | 4096 | run | encode | chain4 16.840 [16.660, 31.490] | chain4 | pass |
| x86 | 4096 | run | decode | optimal 9.054 [8.301, 9.822] | unresolved | fail |
| x86 | 4096 | trap | encode | chain4 17.109 [16.777, 17.387] | chain4 | pass |
| x86 | 4096 | trap | decode | lazy 3.151 [3.119, 4.571] | unresolved | pass |
| x86 | 4096 | prefix | encode | chain4 19.913 [19.702, 26.079] | unresolved | fail |
| x86 | 4096 | prefix | decode | greedy 4.459 [4.415, 7.692] | unresolved | fail |

## 4096-byte encode details

| Host | Shape | Greedy us | Lazy us | Optimal us | Chain4 us | Encoded bytes G/L/O/C |
|---|---|---:|---:|---:|---:|---|
| arm | random | 537.070 | 537.218 | 509.496 | 26.979 | 8192 / 8192 / 8192 / 8192 |
| arm | run | 268.212 | 575.509 | 16783.850 | 19.648 | 514 / 514 / 514 / 514 |
| arm | trap | 56.825 | 125.735 | 3087.510 | 19.754 | 528 / 526 / 526 / 836 |
| arm | prefix | 177.040 | 274.625 | 761.918 | 22.667 | 2996 / 2996 / 2996 / 3040 |
| x86 | random | 448.815 | 451.595 | 443.272 | 25.676 | 8192 / 8192 / 8192 / 8192 |
| x86 | run | 195.056 | 342.664 | 9392.077 | 16.840 | 514 / 514 / 514 / 514 |
| x86 | trap | 42.804 | 81.548 | 1861.033 | 17.109 | 528 / 526 / 526 / 836 |
| x86 | prefix | 136.534 | 194.253 | 586.222 | 19.913 | 2996 / 2996 / 2996 / 3040 |

Measured source commit: 56897be (full identity in EVIDENCE_RECEIPT.json).
Hosts: Arm rustc 1.98.1 and x86-64 rustc 1.99.0. Kernel 6.12.120-145.219.amzn2023.
Native compiler versions differ, so cross-host differences combine hardware and toolchain effects.
All streams and source hashes verified. Four contract groups passed on each host.
Size-optimal means this fixed-token model. Native counters instrument the measured search.
Timing screens are descriptive. Peak RSS, allocation events, hardware counters and cold-cache behavior remain unmeasured.
Arm CPU identity: implementer 0x41, part 0xd40, variant 0x1, revision 1.
x86 CPU model: Intel Xeon Platinum 8488C. CPU 0 selected on each host.

## Decode selections on identical streams

The campaign has 24 decode cells, 12 per host, in 96 rows of results.csv. Four cells
selected chain4: arm/32/run, arm/32/trap, arm/32/prefix and x86/32/trap. These are the
recorded outcomes of the predeclared rule, and the table and results.csv keep them.

In those cells the selected stream equals another candidate's stream byte for byte.
On 32/run all four candidates emit `00610101001f`. On 32/prefix all four emit the same
32 bytes. On 32/trap greedy and chain4 emit the same 20 bytes, and lazy and optimal emit
18 bytes each. The stream bytes therefore do not explain a faster chain4 decode against
greedy in any of the four cells, or against any candidate on run and prefix.

A decode process differs between candidates in one step: the untimed validation
`encode(&input, parser)` that examples/portfolio.rs runs before the timer. Chain4
allocates and frees a 4096-entry table there (32 KiB on these hosts); greedy and lazy
allocate the output only. The duplicate control runs greedy in both arms, so both arms
share that step and the control passes.

A later check on the Arm host, outside the archived campaign, rebuilt the measured
binary (sha256 8ca55a20a7b26e9d2361d9848402b0883099689de0b6405aabe4ce39dbe362ee, equal
to the receipt) and repeated the decode schedule of three cells: one discarded block and
six orders, CPU 0, 512 repetitions. Median nanoseconds per call for greedy, lazy, optimal
and chain4 were 118.8, 117.9, 119.5, 105.6 on 32/run (chain4 107.4 and 107.9 in two
repeats), 118.3, 118.1, 117.0, 107.6 on 32/prefix and 122.7, 119.2, 117.8, 110.5 on
32/trap. A scratch copy of the example that adds one untimed
`drop(black_box(vec![usize::MAX; 4096]))` after the validation decode for every
candidate gave 106.1, 106.9, 108.0, 106.3 and 108.3, 106.0, 106.6, 107.3 on 32/run. One
untimed allocation of the table's size before the timer removes the difference on
that cell. The allocator mechanism behind it is inferred. The x86 cell has the same
stream identity and no x86 repeat of this check.

Read every decode row as the time of the declared process, validation encode included.
All 24 decode cells share this dependence on the pre-timer state, and no decode cell
isolates the effect of the stream. The sizes and the encode rows are unaffected:
an encode process runs the same encoder before and inside the timer.

## Files at HEAD and at the measured commit

src/lib.rs and examples/portfolio.rs, the inputs of the measured binary, and
examples/trace.rs are byte-identical to the measured commit 56897be at HEAD.
tests/contracts.rs, run.py and replay.sh differ from the archived files as follows.
`git show 56897be:<path> | sha256sum` reproduces the archived hashes.

tests/contracts.rs keeps the four archived groups and adds exact error strings, the
distance and high-byte rejections, exact streams for the running example, the distance
64 and 65 and length 32 encoder limits, the lazy deferral threshold, search counters,
the four-probe chain limit, a hash collision, and a table oracle that checks optimal
cost on every seeded block. The archived runs used the 56897be checks.

run.py keeps the schedule, the process arguments and the stream checks. The archived
runs wrote one row per accepted process. HEAD writes one flushed row per process to
records.jsonl with a status and the invocation arguments, and halts after the first row
that is not `ok`: `failed` for a non-zero exit or a process that cannot start, `timeout`
after the `--timeout` limit (120 seconds by default), and `malformed` for output that is
not a record, a record whose candidate, shape, length, operation or repetitions differ
from the invocation, a time that is not a positive integer, an input that differs from
an earlier process of the same size and shape, or a stream that fails reconstruction or
the 32-byte cost check. These checks raise errors in every Python mode. HEAD resolves
the binary path before hashing and running it, refuses an output directory that already
holds records.jsonl, and takes the build flags from `--flags`. The archived
environment.json files carry a fixed flags string and a `target_features` text from
`rustc --print cfg -C target-cpu=native`. That query ran without the optimization
flags, so its `debug_assertions` line describes the query. replay.sh built every
measured binary with `-C opt-level=3`, and the same query with the build flags prints
no `debug_assertions` line. The receipt keeps the archived text. The receipt counts 11
archive members per host and lists nine member hashes. A replay output directory holds
ten regular files; the tenth, environment.json, is embedded in the receipt as
`environment`. An eleventh member is consistent with the archive's directory entry;
the archives were not reread for this note.

replay.sh keeps its build commands. HEAD creates the output directory from the
caller's working directory before changing directory, requires that it is new, and
passes the build flags to run.py. measurements/test_run.py checks the runner and
replay.sh with stub processes.

The measured commit carried benches/portfolio.rs, a copy of the example launcher that
no measurement used. HEAD removes that bench target; timing runs through the example.

## Next measured revision

These items change an input of the measured binary, so they wait for a new two-host
measurement. In examples/portfolio.rs: prepare each decode stream with the same
pre-timer work for every candidate, and add a decode control with distinct candidate
labels on one stream; reject a selector count other than five, an unknown operation or
shape and zero repetitions; choose the timed operation before starting the timer;
report zero search counters in decode records. In src/lib.rs: carry the lazy lookahead
match into the next position and skip a lookahead that cannot exceed the current
length by two; count probes and comparisons in `u64`; in optimal, relax only lengths
above the longest already evaluated at the position, store choices as two bytes and
reserve the output; in chain4, skip the table for blocks under three bytes and size
the links to the positions that are read; in decode, reserve each copy once and copy
non-overlapping ranges in one call. With the runner: commit the reducer that writes
results.csv and this table from records.jsonl.
