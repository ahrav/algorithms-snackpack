# 086 Exact spatial nearest-neighbor search

Return the first min(k, n) rows ordered by (Manhattan distance, original
offset) for a fixed snapshot of n points. Each row has 1 to 64 signed
16-bit coordinates. Duplicate points keep separate offsets. Zero requested
rows or an empty source gives an empty answer. Each gap is at most 65,535,
so the largest sum is 4,194,240. The example uses explicit IDs for clarity.

A sorted vector keeps the best k rows seen. Once full, its final distance
can only decrease or stay fixed. Skip a group when its lower bound exceeds
that distance. At equality, a smaller offset can replace the last row.
For the origin, (3,0) and (0,3) tie. The example shows ID 2 displacing
ID 9. The library tests force the same choice across child nodes.

- Scan reads every row. Start here for a single query.
- The k-d tree splits the widest coordinate at its median. Sum the gaps
  to each closed coordinate range. Every row pays at least these gaps.
- The ball tree uses the same split. Measure the largest distance to the
  rounded box midpoint. Subtract this radius from the distance to that
  midpoint, clamping at zero. The triangle inequality proves the bound.
- The vantage-point tree scores the first row as a pivot and splits the
  remaining rows by pivot distance. Every child stores a closed interval
  of those distances. The gap from the query's pivot distance to that
  interval bounds every child score by the reverse triangle inequality.

Visit the smaller bound first. Recheck the second against the updated
cutoff. The partitions cover each row once, including internal pivots.
The metric proofs require conservative bounds. Derive Euclidean radial
bounds before squaring. Squared distances can violate the triangle inequality.

For d coordinates, scoring m rows takes m times d coordinate differences.
Each box or ball check also visits d coordinates. Pivot checks reuse one
score for two scalar interval tests. A full visit can score all n rows.
Each admitted result can shift up to k entries. A bounded heap can reduce
that cost at larger k and needs a final ordering step. Trees partition
by median down to 16 rows, processing O(n d) work per level. They keep
a permutation and O(d) space per node in this shared representation.

A reused index must save enough per query to pay for construction.
Both machines selected boxes for large two-dimensional uniform and
clustered queries. Both selected scans for large uniform 32-dimensional
queries and all one-shot workloads. See [measurements](measurements/README.md)
for the other choices, unresolved cases and cost boundaries.

Run from the workspace root with Rust 1.93.

```sh
cargo test -p topic-086
cargo run -p topic-086 --example trace
cargo bench -p topic-086 --bench paths -- check cluster 4096 2 1 0
```

## Sources

[Friedman, Bentley and Finkel](https://doi.org/10.1145/355744.355745)
analyze expected work for nearest matches. [Yianilos](https://www.academia.edu/66783495/Data_structures_and_algorithms_for_nearest_neighbor_search_in_general_metric_spaces)
uses metric pivots. Compare scikit-learn's [coordinate bounds](https://raw.githubusercontent.com/scikit-learn/scikit-learn/main/sklearn/neighbors/_kd_tree.pyx.tp)
and [ball bounds](https://raw.githubusercontent.com/scikit-learn/scikit-learn/main/sklearn/neighbors/_ball_tree.pyx.tp).
This experiment uses integer distances, its own midpoint centers and an
explicit offset tie rule.
