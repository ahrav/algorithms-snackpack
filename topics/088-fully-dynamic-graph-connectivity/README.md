# 088 Fully dynamic graph connectivity

Use a live crossing edge to repair a cut. Declare a split only after ruling
out every crossing. In the chain AB, BC, CD, DE, EF with spares AC and BF,
cutting CD leaves ABC and DEF. AC stays inside ABC. BF joins the two sides.
Cut BF next and the graph splits.

```sh
cargo run -p topic-088 --example cut
cargo test -p topic-088
cargo test --release -p topic-088 --bench replay -- internal check all
```

The example prints true then false. The check command verifies both replays
of one trace. See [measurements](measurements/README.md) for the full run.

## Contract and proof

Use fixed vertices and edge slots. Supply valid IDs, insert into an empty
slot and remove a live ID. A slot can start a new lifetime. Distinguish
parallel edges. Loops preserve the partition. Every query refers to the
current undirected graph after the preceding operation. A vertex reaches
itself. Callers serialize operations. The API reports a Boolean. Internal
tree IDs and levels can change while answers stay equal.

A forest contains one tree per component. Insert a tree edge only between
different trees. Keep other non-loop edges as spares. Removing a spare leaves
all tree paths intact. Cutting a tree edge makes two trees. Every path between
them must use a crossing. Inspecting all spares incident to one side covers
every possible crossing, including a parallel copy. Linking one restores the
forest without creating a cycle. Ordinary union-find alone loses this evidence.

[An Euler tour](https://arxiv.org/pdf/1810.10738) stores one marker per
vertex and both directions of each tree edge in a circular sequence.
Rotate to each endpoint to link two tours. Rotate to the forward arc and
split out both arcs to cut. The two remaining segments are the two tours.
The sequence tree stores lengths, marker counts and bits for subtrees with
exact-level tree edges or spare incidences. A treap orders nodes by position
and uses priorities to choose the tree shape. Handles survive sequence edits.

[Holm, de Lichtenberg and Thorup, section 3](https://u.cs.biu.ac.il/~rodittl/p723-holm.pdf)
give the level rules. New edges start at zero. Forest F_i contains tree
edges at levels at least i. A spare at i has an F_i path. Each F_i tree
has at most floor(n / 2^i) vertices for n vertices total. On cutting a
level-i edge, higher forests keep their paths. Remove its copies through i
and search down to zero. The smaller fragment at each level fits the next
level because its size at most halves. Promote its exact-level tree edges
before internal spares so those spares keep paths. A crossing at j restores
F_0 through F_j. Exhaustion at positive j leaves lower levels to check.

## Costs and selection

* Walk uses adjacency and fresh breadth-first search. With n vertices and
  m edges a query costs O(n + m) including scratch reset. Slot positions
  give constant amortized updates. Try this for tiny graphs or rare reads.
* Single maintains one tour forest. For height h a query, link or cut uses
  O(h) work. Scanning k spare incidences can cost O((k + 1) h), including
  the search through marked subtrees. Try this for sparse, repeated updates.
* Levels indexes spares by their exact level. Each edge rises at most
  floor(log2 n) times per lifetime. For logarithmic height this gives
  O(log² n) amortized updates and O(log n) queries. Try it for repeated
  expensive cuts. Charge setup and check peak space first.

The paper uses balanced trees. This teaching treap fixes a reproducible
priority sequence. Adversarial order can produce linear height and deep
recursion. With s possible edge IDs this version reserves nodes for every
slot at every level, O((n + s) log n) space including spare storage.
Walk and Single use O(n + s). These choices limit comparisons with the
paper's deterministic bounds and more compact implementations.

A useful revisit would test recycled tour nodes, guaranteed balancing
and changing cut locations. Measure individual deletion tails separately.
