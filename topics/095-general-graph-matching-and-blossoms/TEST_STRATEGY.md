# Checks for complete and partial matchings

Scope and contract. Check a static, unweighted partner map, size, domain
errors and the two contraction counters on the running example. Use exact
error checks and independent edge-subset enumeration as primary techniques.
Verify endpoint domain, symmetry, adjacency and size separately. Allow
different optimal witnesses. Use order changes and extremal graphs as
secondary checks.

Domain and replay. Run `cargo test -p topic-095`. Enumerate 33,868 labeled
simple graphs including the empty graph through six vertices. For seven
through twelve vertices, use 256 ordered streams of 16 edge draws each
per size, seed 95, skipping loops. The oracle skips or takes the first
edge using a used-vertex mask. It shares neither vertex recursion nor
search state with a solver. The 64-clique uses the tight endpoint bound.

## Invariant audit

| Test and claim | Plausible violation and small witness | Independent observation and mutation check |
|---|---|---|
| all_simple_graphs_through_six | Omit the only pair on two vertices, or require a two-pair gain | Compare each valid mate map with the subset maximum. Both enumeration faults fail. |
| lifts_two_cycles | Lose the attachment when reversing the six-vertex path | Require three valid pairs, two contractions and one nested event. Wrong parent, omitted scheduling, one-sided flip, missing nested count and disabled shrinking each fail. |
| sampled_larger_edge_orders | Keep only one direction or update only the literal representatives of an old blossom | Reversed edges must still work. Missing reverse insertion fails. Using vertex bits in place of old base bits passes the small graphs and exceeds a three-second local limit on the larger sample. Bound test time when injecting this fault. |
| high_bit_repeats_and_singletons | Reject 64 vertices or count a repeated 0,63 twice | Compare to edge subsets and require 32 symmetric pairs for a clique. Rejecting 64 fails. |
| invalid_edges | Accept an endpoint equal to n or a loop | Check exact indexed error on all calls including 0,0 with n zero. Removing the boundary or loop check fails. Errors return no partial matching. |

A green run covers these finite inputs only. Future tests can vary the
seed and grow the number of nested cycles with an outside matched base.
No external verifier or concurrency model is needed. The local fault
edits and logs live in the external evidence store.
