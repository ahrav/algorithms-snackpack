# Test strategy

Scope and contract cover ordered vertex maps, wrapping arithmetic,
immutable rooted topology and point replacements. Failures include
reversals, duplicated vertices, stale summaries and invalid parents.
The primary technique is an independent traversal after each change.
Exact boundaries, exhaustive small trees and mutation checks supplement it.

The oracle builds undirected adjacency, starts at the source, and uses
64-bit arithmetic with explicit reduction to apply each value at inputs
0 and 1. An affine map's value at 0 is its offset. Subtract that from
its value at 1 to get the multiplier, even with wraparound. The oracle
shares the value representation and neither the chain layout nor the
composition helper. Compare both coefficients exactly.

Replay `cargo test -p topic-089` and the commands in the topic guide.
A green run covers the following finite inputs and both native replays.
Other tree sizes, arbitrary renumberings and histories remain outside
the exhaustive claim. No delegated checks. For an edge-valued API, add
a non-root meeting vertex with a distinct incoming label and a zero-edge
path before accepting that extension.

## Invariant audit

| Claim and scope | Plausible violation and smallest witness | Observation, independent comparator and mutation backstop |
|---|---|---|
| Construction and singleton | Accept root parent 1 on one vertex, or count a singleton twice | Assert exact absence on five invalid arrays and exact map before and after replacement. Relaxing the root test failed. |
| Direction and meeting slot | Append G before C on D to G, reverse a merged node incorrectly or apply A twice | Exact hand-derived maps in both directions and across a constant replacement. All three mutations failed. |
| Ordered model agreement | Leave a stale tree leaf on replacement | Enumerate all 720 parent-before-child trees on seven vertices. Compare all 49 directed pairs before and after each of three replacements. Replacing the new tree leaf with identity failed. |
| Full blocks and padding | Clear a block summary on change. Query at least 32 aligned slots | On a 97-vertex line, check 11 endpoints pairwise before and after each of 11 changes. Clearing the block failed. The 100000-vertex reverse path also returns exactly (1,100000) with iterative construction. |

Trace admission checks the complete output vector twice with one reset
between executions. Resets restore written vertices even on duplicate
updates. The example and doctest give exact arithmetic witnesses.
