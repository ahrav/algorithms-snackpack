# Exact-source Arm and x86 results

The bit kernel was selected in 33/36 Arm cells and 16/36 x86 cells. Tables
were selected in zero cells. Three Arm and twenty x86 cells were unresolved
because their identical-code control failed. Keep those cells unresolved even
when the raw median gap is large. Sampling ended at the declared count.

[summary.csv](summary.csv) names the selection for every workload and host,
with bit, table and XOR medians and observed ranges in nanoseconds per call.
XOR has a separate single-erasure contract. It is a baseline for the storage
and protection tradeoff. The XOR rows time `xor_parity`, the parity
computation; `xor_recover` is untimed.

For mixed 3+2 shards of 64 bytes, Arm first-use bit median was 1747.4075 ns
(range 1735.875 to 1824.430), versus table 8043.625 ns (8010.320 to 8945.895).
The corresponding x86 cell was unresolved. For mixed 3+2 shards of 65536
bytes, Arm prepared bit was 114923.750 ns (114543.000 to 115274.500), versus
table 320374.250 ns (320324.000 to 323066.000). Arm full reconstruction bit
was 250799.750 ns (249641.000 to 258137.500), versus table 571282.000 ns
(569402.000 to 687234.000). Those two x86 cells were unresolved.

For mixed 3+2 shards of 4096 bytes, both hosts selected prepared bit: Arm
7232.143 ns (7208.667 to 7250.952) versus table 20104.500 ns (20094.810 to
20619.429); x86 2633.405 ns (2625.762 to 2892.762) versus table 16418.048 ns
(16384.238 to 17857.571).

Every host completed 720 measured processes and 120 discarded processes.
Each of 36 Reed-Solomon cells has six paired blocks and three labels, including
the duplicate bit control. Twelve XOR cells each have one discarded process
and six process samples.
Each native run passed two unit tests and four integration groups. The tests
cover 65536 field products, independent interpolation, all 612 small masks
under both kernels, XOR recovery and malformed input. Timed processes also
check Reed-Solomon kernel equality and reconstruction outside the timing
boundary; XOR processes run those same checks.

The [receipt](EVIDENCE_RECEIPT.json) hashes bind all six transferred source and
runner files at frozen commit f243063bf36ae06ee4524a0c1c1ae3ae0db53bbe. Archive
member, binary and source identities were verified locally. A separate reducer
reconstructed every selection, median, range and control result from attempts.
The full attempts, median absolute deviations, generated code and environment
remain in the external native archives named in the receipt.

src/lib.rs and benches/portfolio.rs, the inputs of the measured binary, and
examples/trace.rs and measurements/replay.sh are byte-identical at HEAD.
tests/contracts.rs and run.py differ from the archived files as follows.

tests/contracts.rs adds the 2+2 and 2+3 codes to the mask check, the 1+254 and
128+127 codes, plan reuse and plan rejections, both kernels on malformed, empty
and zero inputs, an XOR parity value computed in the test, and XOR boundaries.
The archived runs used the f243063 checks, which cover 612 masks.

run.py keeps the schedule, build commands, binary inputs and selection rule.
The archived runs wrote attempts.json after a complete schedule. HEAD writes
one flushed row per timed process to attempts.jsonl, with the invocation
arguments and a status, and halts after the first row that is not `ok`:
`failed` for a non-zero exit or a process that cannot start, `timeout`, and
`malformed` for output that is not one positive finite number. A flushed row
stays readable when the runner process stops on a running host. HEAD writes
binary.sha256 before timing, keeps the output of a failed or timed-out build,
test or tool command in failure.json, and adds the XOR median absolute
deviation to summary.json. TOPIC_079_PROCESS_TIMEOUT_S replaces the 120-second
limit of every process the runner starts, and environment.json records the
limit used. A limit that is not a positive finite number stops the runner
before it creates the output directory. measurements/test_run.py checks this
behavior and the selection rule with stub processes.

Both builds use edition 2024, optimization level 3 and target-cpu=native.
Arm: dev-dsk-ahrav-2b-7dc7bd93.us-west-2.amazon.com, aarch64, rustc 1.98.1.
x86: alias xxl resolved to dev-dsk-ahrav-2c-32182091.us-west-2.amazon.com,
x86_64, rustc 1.99.0. See the receipt for kernel, CPU model, allowed CPUs and
the chosen CPU. The hosts and compilers differ.

The source uses bit arithmetic; the compiler can transform its loops. Final
Plan::apply disassembly was inspected and retained. Scalar operation counts,
eight bit steps against one lookup per product, predict a faster prepared
table kernel. Every resolved prepared cell selected the bit kernel, so those
counts do not explain these selections, and these runs leave the mechanism
unattributed. These timings establish implementation-specific selections.
Cache behavior, instruction attribution, peak resident memory, cold start,
actual storage and network repair remain unmeasured. The prepared kernel
excludes its plan construction; first and reconstruction include the declared
preparation and destruction costs.

Use bit arithmetic for selected cells. Treat unresolved cells as requiring
application-specific evidence. Revisit vectorized production codecs and cached
decode plans before claiming an optimum beyond these two implementations.

## Next measured revision

These items change an input of the measured binary, so they wait for a new
two-host measurement. In benches/portfolio.rs: accept Cargo's `--bench`
argument and reject any other selector count and any unknown mode, phase or
shape; check `xor_parity` before timing XOR; build the timed plan after the
untimed checks and run one untimed iteration; lengthen the timed window, which
is two iterations at 65536 bytes; choose the timed operation before starting
the timer and pass `black_box` inputs to the fresh codec. In src/lib.rs: bind
the coefficient table once per input shard and skip zero coefficients in
Plan::apply; validate inputs before allocating in encode; take borrowed
shards; state the rejection rules in the Plan::apply, xor_parity and
xor_recover rustdoc.
