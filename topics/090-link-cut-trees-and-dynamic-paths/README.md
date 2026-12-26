# 090 Link-cut trees and dynamic path aggregates

Keep the current forest separate from its preferred paths. A query can
reorganize the preferred paths. Only a successful link or cut changes edges.

## Contract

Start with isolated vertices. Use valid, zero-based indices. Each vertex
multiplies by its first coefficient and adds the second with wrapping u32
arithmetic. A query returns the composed function from source to destination,
including both ends. A singleton contributes its own function. Disconnected
endpoints give `Value(None)`. Reject links inside a component and cuts of
absent edges with `Edited(false)`. Rejections can still change the internal
root. The forest, indices and labels stay fixed in size.

Use A (+1), B (×2), C (+3) and D (×4). Link AB, BC and BD. At input 1,
ABC gives 7 and CBA gives 9. Cutting AC must fail because B intervenes.
Cutting BC isolates C. Link DC and read ABDC (19) and CDBA (33).

## Three implementations

* Walk stores both directions of each edge. A depth-first search carries
  a composed prefix through each visited vertex. A query or cycle check
  may scan the component. A cut searches two neighbor lists.
* Parents reverses the chain from the destination to its old root. Follow
  parents from the source and stop at the destination or a different root.
  A cut tests both parent pointers. Links and queries can cross the entire
  tree. This includes moving the root between consecutive local queries.
* LinkCut stores each preferred path in a binary tree in depth order.
  Access splays each join point, replaces its right suffix and splays the
  endpoint. Keep the displaced suffix's parent pointer. A pointer with no
  reciprocal child link connects paths and stops rotations. Push deferred
  reversals top down. Swap child order and forward/backward summaries
  together. After a rotation rebuild the lower summary first.

Expose the first endpoint, reverse its path and access the second.
For distinct connected vertices, the first is now below the second in
the same auxiliary tree. For separate components it remains parentless.
To cut, require the first endpoint as the second's left child with no
intervening right subtree. Push reversal flags before testing orientation.

With n vertices, Parents and LinkCut use linear space. Walk has at most
2(n−1) live neighbor entries for n ≥ 1. Its retained capacity can grow
quadratically because [Rust vectors keep their allocation after removals](https://doc.rust-lang.org/std/vec/struct.Vec.html#guarantees).

To reproduce this, start with 256 isolated vertices. For each hub in order,
link each other vertex to it as a leaf, then cut those edges in the same
order. Call `bytes()` after each star is gone. Every neighbor list has held
255 entries by the end. On both tested hosts Walk retained 18,496 bytes
after the first star and 532,576 after the last. Parents finished at 4,096
and LinkCut at 14,368. These are vector capacities in bytes, excluding
allocator metadata. This separate check measures storage only.

Walk and Parents take
O(n) worst-case time. On a chain built by appending one vertex at a time,
Parents checks successive ancestor chains of lengths 1 through n−1.
For 4096 vertices that is 8,386,560 vertex visits. LinkCut costs O(log n)
amortized per operation with constant-size summaries. One access can
still be linear. Its query mutates the representation.

## Run and select

From the repository root, use Rust 1.93 or later.

```sh
cargo test -p topic-090
cargo run --release -p topic-090 --example path
cargo bench -p topic-090 --bench replay -- split check all
```

Use Parents for the measured shallow trees and short chains. LinkCut won
warm traces on every 4096-vertex line workload, including local queries.
Keep Walk for a simple baseline and check build costs separately. See the
[full decisions](measurements/README.md) and [test scope](TEST_STRATEGY.md).
This comparison assumes online edits, fixed labels and serial access.
General graphs need replacement-edge handling. Fixed edges also admit
heavy-light decomposition.

Sleator and Tarjan define [dynamic trees and expose in sections 2 and 3](https://www.cs.cmu.edu/~sleator/papers/dynamic-trees.pdf)
and derive [the splay variant in section 6](https://www.cs.cmu.edu/~sleator/papers/self-adjusting.pdf#page=23).
The vertex functions, two-direction summary and experiment are local choices.
