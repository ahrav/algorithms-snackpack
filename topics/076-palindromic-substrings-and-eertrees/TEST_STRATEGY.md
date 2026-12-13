# Test strategy

Scope: exact byte intervals, earliest ties, wide totals, both radii and each prefix.
Contract and failure classes: empty and overlapping answers, clipping, wrong
root, stale links, repeated values, count overflow and alphabet collisions.
Primary technique: exhaustively compare all 2,047 binary strings through length ten.
Secondary techniques: hand counts, boundary tables and assertion-killed mutants.
Oracle: direct slice reversal and a set of borrowed slices. A separate
interval recurrence checks all timed summaries, including large inputs.
Input/model/schedule domain and bounds: one writer appending bytes, all 256
symbols and one 100,000-byte repeated run followed by a mismatch.
Replay assets: tests/contracts.rs and measurements/replay.sh.
What a green run establishes: agreement on these cases and all measured inputs.
Known gaps and delegated skills: no text normalization, edits or allocation
failure injection. No external harness is needed for the contracts.
Concrete tests to add: long random appends interleaved with snapshot reads.

## Invariant-test audit

The comparator is exact equality on ranges, totals, radii and ordered counts.
The exhaustive check builds radii by grouping reversed matching intervals
at their midpoints. It compares the tree after each append with a fresh
enumeration. The set baseline uses pair tests and owns its keys. The oracle
uses iterators in reverse order and borrows keys.

| Claim and scope | Plausible violation | Observation and independent check | Smallest discriminating case or boundary witness |
|---|---|---|---|
| Earliest longest | Replace on equality | Compare range with first maximal reversed slice | Two different bytes |
| Both radius arrays | Use reflected radius past boundary | Compare every slot with grouped intervals | Four equal bytes expose the odd overrun |
| Occurrence sum | Count only the longest suffix | Compare tree after each push with all reversed matches | Two equal bytes give three |
| Distinct counts | Include a root | Compare every prefix with the borrowed set | One byte gives one |
| Ties and node reuse | Add a node for every append | Literal counts and independent slices | Final b in aabacb |
| All byte values | Conflate 0 and 255 or allocate a duplicate | One increasing cycle reaches 256 and the next stays there | Two cycles of all bytes |
| Wide total and fallback | Wrap at 32 bits or lose the best on a mismatch | Triangular count plus one singleton | 100,000 equal bytes then a different byte |

Mutation backstop: compiled separate copies that overwrite ties, drop
the radius cap, replace suffix depth with one or subtract only one root.
The exhaustive test rejected all four at equality assertions on lengths
two, four, two and one. The larger boundary tests use direct expectations.
