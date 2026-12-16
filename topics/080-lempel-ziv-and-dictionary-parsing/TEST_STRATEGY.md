# Test strategy and invariant audit

Four integration groups cover the observable contract.

- Exhaust all 9841 ternary strings of length 0..8. A recursive parse enumerator
  uses periodic source-pattern equality, independently of encoder extension.
  Every encoder round-trips, every size respects the oracle lower bound, and
  optimal equals it. This rejects skipped shorter transitions and false matches.
- The ten-byte example distinguishes greedy/lazy/optimal cost. A hand-written
  distance-one copy checks growing-output overlap and rejects frozen-slice copy.
- Malformed tags/truncation/distance/length and exact output caps reject parser
  overread, source underflow, and output growth past the caller's cap. Explicit
  distance64 and length32 cases pin inclusive limits. Empty output is legal.
- Seeded inputs across window and match boundaries check long blocks, expired
  references, and four alphabets against complete optimal cost and round trips.

Every native process also emits full input/stream bytes for independent Python
reconstruction. The runner checks 32-byte optimal costs independently. These
checks are finite evidence. They cover resident block semantics, with caller
memory/CPU budgets and allocator behavior described in README.
