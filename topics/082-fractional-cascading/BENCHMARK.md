benchmark_required: true

# How much does one repeated cutoff save?

Compare a prefix scan, independent binary searches and a half-sampled chain.
The independent oracle counts all smaller originals. Run tests and compare the
entire 512-query vector for every shape before timing. Recheck every output
slot after timing. A changed rank invalidates the campaign.

## Fixed design

- Use the Cartesian product of 8, 256 and 4096 keys per list and paths of
  1, 4 and 16 lists. Draw keys and cutoffs separately from the same stream
  seeded with 82, on a domain four times as large as one list. Sort each
  row. Repeat 4096 by 16 with eight possible keys, sorted queries or all
  queries beyond the maximum. Keep all duplicates.
- Start with resident sorted input and a caller-owned output buffer.
  First use times one cutoff, including index allocation, merge, lookup,
  writes and destruction. There is no warmup. This is a fresh process,
  with input generation and process startup excluded. Small first-use
  times include timer noise. Hardware caches are uncontrolled.
- Warm measures nanoseconds per whole path including output stores after
  index construction and two 512-query passes. Repeat the batch
  `clamp(floor(131072 / (length * lists)), 1, 128)` times.
  Consume each batch. Reuse storage. Exclude index drop, input and output
  allocation, checks and startup. Requests and repetitions are subsamples.
- Pin one logical CPU per host. Use one native build per host. Each process
  gets one treatment. Each block contains all three and a binary copy
  through the same executable, invocation, parser and checks. Three cycles
  of four balanced orders give 12 paired blocks per cell. Shuffle labels
  and row order each cycle with Python seed 82. Balance position and
  immediate predecessor. Host load, caches and frequency may persist.
- Stop after the fixed schedule. Preserve partial attempts. Abort on wrong
  output, error, missing row, changed image, or 20-second process timeout.
  Reject the affected campaign. No replacement samples.
- For each of 24 cells per host report process medians and inclusive
  quartiles. Require a median paired time ratio at most 0.95 and a lower
  time in at least 10 of 12 blocks against each rival. Apply that same
  rule in both directions to the duplicate binary labels first. A control
  flag or missing winner means unresolved. The copy serves only as a control.
- This is a descriptive selection rule for two machines and these builds.
  The fixed budget gives three position-balanced cycles. A third lost block
  defeats selection. No pilot variance, power target, population inference,
  confidence level, repeated null calibration or familywise error claim.
  The control checks mechanical symmetry and screens gross drift.
- Count comparisons on the untimed path and inspect the linked image.
  Derive allocation and key counts from capacities. Attribute no timing gap
  to cache misses or branch prediction. Preserve image, disassembly, raw
  rows and environment outside Git. See the measurement receipt for identities.
