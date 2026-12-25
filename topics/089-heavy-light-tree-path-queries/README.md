# 089 Heavy-light decomposition and tree path queries

Apply one function per vertex along a directed path in a fixed tree.
Replace a single function between queries. Return the whole function.
The result must work for every input.

## Read the path in order

Let A append 1, B append 2 and so on. Each row here starts at zero.

| Tree with edges AB, AC, BD, BE, CF, CG | Path | Result |
|---|---|---:|
| Original | D B A C G | 42137 |
| Reverse endpoints | G C A B D | 73124 |
| Set A to append 9 | D B A C G | 42937 |

A map (a,b) sends x to ax+b with wrapping unsigned 32-bit arithmetic.
D then B gives (100,42) because (a,b) followed by (c,d) gives (ca,cb+d).
Regrouping preserves the result. Reordering can change it. A constant
map discards its input. Reversing a path still works for that map.

`Paths::new` requires a nonempty parent vector, root 0 pointing to itself,
parent[i] below i for every other vertex, and one map per vertex. It
returns `None` on invalid construction. Index operations require valid
vertices and panic on invalid indices. A singleton returns its map.

## One array, two directions

Compute subtree sizes in descending vertex order. Continue through a
largest child, choosing the smallest ID on ties. Write each heavy chain
in consecutive slots, parent first. For the example the slots are
`A B D | E | C F | G`. The explicit stack holds light children while
the current chain is written.

Take the deeper chain head first. On the destination side, take G then
C. Prepend each forward piece to the saved suffix to get CG. On the
source side, append pieces in reverse slot order. Finish with the
oriented interval joining the remaining vertices, here DBA. The two
saved ends surround that interval. This counts the common ancestor A
once. An edge variant storing each label at its child would skip A
only in that final interval.

Each range stores forward and reverse maps. Join neighbors L and R
as L then R forward and R then L backward. Rebuild both on replacement.
The tree uses half-open ranges and pads with (1,0). Blocks scan partial
ends and read precomputed maps for aligned full groups of 32.

## Costs and choice

A light child has a sibling at least its own size. With child size s
and parent size p, 2s+1 ≤ p. For C under A, 2(3)+1 = 7. At most
2 floor(log₂ n)+1 chain pieces cover any path on n vertices. The
seven-vertex example uses three of at most five.

All builds and retained sizes are linear in n. For k visited vertices,
r pieces, and block width b, the walk costs O(k) per query and O(1)
per replacement. Blocks cost O(k/b + rb) and O(b). The tree costs
O(r log n) and O(log n), with O(log² n) worst-case queries. Here k=5,
r=3 and b=32. The blocks read five individual values. The tree searches
three intervals on an eight-leaf layout.

Use walks on short paths. Test the tree on long paths with repeated
queries. Blocks won the warmed update-heavy line on both hosts.
Include construction for short-lived indexes. A change to the edges
requires a new layout. See [measurements](measurements/README.md) for
all results and unresolved comparisons.

## Run from the workspace root

```sh
cargo run -p topic-089 --example path
cargo test -p topic-089
cargo bench -p topic-089 --bench replay -- chain check all
cd topics/089-heavy-light-tree-path-queries
bash measurements/native.sh /tmp/path089-$(date +%s)
```

The final command needs Linux, Rust 1.99.0 through rustup, Python 3.9
or later, taskset, lscpu and objdump. Choose a fresh output directory.
The [benchmark plan](BENCHMARK.md) fixes the selection rule.

## Primary sources

* [Sleator and Tarjan, Lemma 1](https://www.cs.cmu.edu/~sleator/papers/dynamic-trees.pdf#page=9)
  use strict majority edges. The sibling argument above proves the bound
  for this static largest-child variant.
* [AtCoder's ordered range product](https://github.com/atcoder/ac-library/blob/master/atcoder/segtree.hpp#L52-L65)
  accumulates partial answers from both ends of the interval.
* [Library Checker, vertex set path composite](https://github.com/yosupo06/library-checker-problems/blob/master/tree/vertex_set_path_composite/task.md)
  specifies the order for point changes and directed composition. This
  version changes the modulus, admits constants and returns coefficients.
