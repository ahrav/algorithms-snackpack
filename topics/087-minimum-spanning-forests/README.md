# 087 Minimum spanning forests and cut certificates

Keep the cheapest acyclic subset of an undirected edge list that preserves
all connected components. Include isolated vertices. The input gives a
vertex count and triples of two endpoints and a signed 64-bit cost.
An out-of-range endpoint returns the first offending zero-based edge index.
Keep parallel links distinct. Ignore loops, even negative ones. Return input
indices in acceptance order. Compare sets for the shared (weight, index)
tie rule. For reproducibility across input permutations use stable IDs.

## Check one decision

AB, AC and BC cost 1 each. CD costs 2 and BD costs 4. E is isolated.
After taking AB and AC, split ABC from DE. The two crossings are CD and
BD. CD is mandatory. Any two triangle edges work. Three edges in total
cost 4. Taking the entire triangle also gives three edges, but strands D.

A cut divides vertices into two sides. Keep each chosen edge within one
side. In an optimum containing the chosen edges, adding a cheapest crossing
creates a cycle if the crossing was absent. Remove another crossing on the
cycle. The removed edge was outside the chosen set and cost at least as
much. This exchange preserves an optimum. If the cheapest crossing is
unique, every optimum uses it.

For a finished forest, check IDs, cycles and connectivity first. Compare
every unused non-loop edge with the maximum weight on its tree path. A
cheaper edge improves that path by exchange. Equality permits another
optimum if the other checks pass. Each alternative crossing of a tree
edge's removal cut has that tree edge on its path. Thus passing all path
checks certifies every chosen edge on its own cut.

## Select a solver

Let n count vertices and m count links. Each successful join removes one
group, so c original components require n minus c links. Here 5 minus 2
gives 3 links. All solvers read all m endpoints and allocate the output.

| Solver | Work and extra storage | Decision |
|---|---|---|
| [Kruskal](https://www.cs.yale.edu/homes/lans/readings/routing/kruskal-1956.pdf) | Sort m IDs, then test up to m joins. Sorting costs O(m log m). The arrays use O(n + m) space. | Start with unsorted sparse or already sorted edge lists. |
| [Prim](https://doi.org/10.1002/j.1538-7305.1957.tb01515.x) | Build 2m adjacency records, scan n slots n times. O(n² + m) time and O(n + m) space. | Consider when adjacency is already available. Charge its construction here. Restart on an absent best link. |
| [Borůvka](https://algs4.cs.princeton.edu/code/javadoc/edu/princeton/cs/algs4/BoruvkaMST.html) | Scan m links and n nomination slots per round. O(n) extra space. At most logarithmically many productive rounds plus a possible empty scan. | Test on dense edge lists. Freeze component membership while nominating and recheck each union to suppress duplicates. |

The two merging methods also pay for union-find. Joining by size bounds
depth by the number of times a set can double, at most log₂ n. Path
halving shortens later searches. In a productive round every group with
a crossing joins at least one other group. The count of groups still
needing a link at least halves. In this example four active groups become
one finished tree. Isolates never nominate a link.

The independent [path check](https://www.cs.princeton.edu/courses/archive/fall09/cos521/Handouts/simplerminimum.pdf)
uses repeated traversals, O(n² + m) time for a forest, and signed 128-bit
sums. The exhaustive model tests each subset up to 16 edges.

## Replay

From the workspace root run

```sh
cargo run --release -p topic-087 --example cut
cargo test -p topic-087 --tests
```

Expect IDs 0, 1 and 3 and cost 4 from every solver. See the
[measurement design](BENCHMARK.md), [host results](measurements/README.md)
and [test strategy](TEST_STRATEGY.md).
