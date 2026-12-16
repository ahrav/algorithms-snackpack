# Benchmark decision: true

Compare bit arithmetic and coefficient tables under identical erasure-code
semantics. Report XOR separately under its one-erasure contract. Freeze source,
runner and workload before timing. The two declared Linux hosts use their
available first CPU, native target features and optimized Rust code.

Fixed workloads: k/r of 3/2 and 6/3; B of 64, 4096 and 65536 bytes; mixed
periodic bytes `(13*shard+29*offset) mod 256` and all zeros. Warm measures a
prepared parity plan. First includes a fresh codec, parity plan, output and
destruction. Recovery includes selected-input copies, matrix inversion, plan
construction, all-data output and destruction. Its first min(k,r) data shards
are absent. All phases include output allocation and destruction. Startup,
builds, independent contract tests and untimed candidate checks are separate.
First denotes preparation on a running process; the checks touch code and data
before timing. Cold-cache and storage latency remain unmeasured.

One discarded process per candidate and cell. Six blocks execute all six
permutations of bit, table and identical bit control. Each process averages
clamp(262144/(k*B),2,200) iterations, which are subsamples. The process mean is
the sample unit. XOR uses six processes per input shape. No extra sampling.

Select the lower median correct kernel only when all six paired rival/winner
ratios exceed 1.05, the duplicate-control median ratio is within [0.95,1.05]
and each control ratio is within [0.8,1.25]. Otherwise retain unresolved.
Report medians, ranges and median absolute deviations. These are descriptive
finite-run selections with no population confidence claim. One planned look
across 36 cells per host. Abort on contract failure, process failure or a
120-second process timeout. Preserve failed attempts. The runner writes each
timed process as a flushed row, then halts on a failed, timed-out or malformed
row. A timing that is not a positive finite number is malformed. A halted run
is incomplete and supplies no selection. This runner rule was recorded after
the two-host runs of source f243063, which completed all 840 processes on each
host.

The arithmetic count and table byte count explain algorithmic differences.
Retain disassembly. Hardware causes, peak resident memory, production codecs,
vector instruction comparisons and universal thresholds require separate work.
