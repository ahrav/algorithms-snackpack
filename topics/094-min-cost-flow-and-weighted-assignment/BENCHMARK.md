benchmark_required: true

## Decision before timing

Choose a solver for one exact square assignment per call. All start
with the same resident matrix and return the job vector and original
total. Keep their native extra outputs and scan accounting. Count
matrix construction outside timing. Include solver setup, allocation,
network conversion, extraction, result consumption and drop inside.
Report first call in a new process and mean per repeated call after
three further warmups. Neither measures process startup or cold DRAM.

[The driver](measurements/run.py) fixes sizes, repetitions and order.
Use the two-job trap, seeded dense tables at 3, 4, 6, 16, 64 and 128,
three eligible cyclic neighbors per row at 7 and 128, plus 128 identical
rows of ones and a unique zero diagonal with positive alternatives.
Enumerate through seven. Above seven use generic flow as the baseline
against Hungarian and check both witnesses. Enumerating 16 dense jobs
would already require 20,922,789,888,000 permutations. The matrix remains
dense in memory even with missing entries.

Each machine uses one native build, one allowed CPU and one time window.
A process gets one treatment. Each complete block contains every label
in fresh processes. Use six blocks per table, all six permutations of
three labels or three of each order for two. Shuffle whole permutations
with Python seed 94. This balances position. Processes share hardware
and OS state. Assume negligible carryover after process exit. Repeat
calls are subsamples. Preserve order, failures and partial logs. Stop
on first error or 120 second process timeout. Withhold incomplete results.

Report process median and full range in nanoseconds. Select a label
only if each rival takes at least 1.05 times its time in at least five
of six paired blocks. Otherwise report unresolved. A separate 16-row
A/A control sends Hung and Copy through the same binary and reducer.
A split suspends recommendations for that mode on that host. This
checks gross bias, with little sensitivity to small drift. Fixed budget,
one look, no pilot or variance estimate, no confidence level, error
budget or population inference. Treat all 44 host, table and mode
choices as descriptive.

Check operation counts before interpreting timing. Record linked
disassembly, build, compiler, features, affinity and raw samples in
the external archive. Compare logical buffer counts and requested
storage by source inspection. Make no claim about hardware causes,
actual allocator calls, memory residency, tails, other compilers,
negative input costs or throughput under concurrent load.
