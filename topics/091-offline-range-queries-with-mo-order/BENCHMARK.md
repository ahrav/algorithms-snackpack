benchmark_required: true

## Decision before timing

For a validated immutable array of dense IDs, which plan returns all
distinct counts fastest on each named input and host? Compare Scan, Input,
Classic, Alternate, Snake and Latest. Copy runs the identical Scan binary
path under another label. Each label uses the same generator seed 91.
Check all outputs against per-slice ordered sets before timing.

Use the four-request example and nine synthetic batches. Default to 16,384
items, alphabet 4,096 and 2,048 requests. Short and medium cap widths at
8 and 256 from a random start. Broad orders two random endpoints. Hot
changes only the alphabet to 8. Few changes only the query count to 32.
Many uses 256 items, 64 IDs and 8,192 requests. Near slides a half-array
by one. Jump alternates the last and first eight. Repeat reads the same
middle half. Endpoints can coincide. The generator in benches/replay.rs
uses high bits modulo each domain. These are fixed traces.

One timed call allocates fresh state and output, orders queries as needed,
computes, exposes the result to an optimization barrier and drops it.
Exclude loading, process startup, generation, common validation and the
separate oracle. First measures one initial call on resident input. Then
warm up twice and average three calls in the same process. These are two
correlated boundaries. Neither flushes caches. Pin to the first allowed CPU.
Record all attempts. A timeout at 30 s, failed check or incomplete sequence
stops the run without selection.

Run seven paired rounds per shape and host. Randomize the initial row and
cyclic shifts per shape and shuffle shape order per round with seed 91.
Each label occupies each position once. Fresh processes reset private state.
Shared load and cache carryover remain possible. Use rounds as paired units.
Report median and full range in ns per batch. A plan must take at most 95%
of each rival's time in at least six of seven pairs against that rival.
Apply the same rule to Scan versus Copy in either direction. A split there
invalidates selection for that cell. Otherwise report unresolved if no
plan qualifies. Copy only tests repeatability. Stop after 490 processes
per host regardless of winners. No pilot, variance estimate, confidence
level, power, multiple-testing claim or population inference. All 40
decisions describe these runs. Archive linked code, disassembly, CPU
features, vector capacities, value visits and tree-cell operations.
