# Static range minima, Cartesian trees, and RMQ

Given an immutable slice of signed 32-bit values and a half-open range
`start..end`, return the lowest index among all minimum values. Return
`None` for empty, reversed, and out-of-bounds intervals.

For `[7, 2, 6, 2, 5, 4]`, `0..5` returns index 1. The length-four windows
`0..4` and `1..5` cover the query, and both choose index 1. Overlap preserves
minimum under the total order `(value, index)`.

| Candidate | Build time | Query time | Retained index |
|---|---|---|---|
| Direct scan | constant | proportional to width | zero heap bytes |
| Full sparse table | O(n log n) | constant | O(n log n) entries |
| Sparse table over block winners, scanned edges | O(n + m log m) | O(B) | O(m log m) entries |
| Sparse table over block winners, shared edge tables | O(n + m log m) at fixed B | constant | top table, one ID per block, one table per observed shape |

Here `n` is the input length, `B = 8` the block length, and `m = ceil(n/B)`.
An edge scan examines at most two blocks. A crossing query combines a left
suffix, whole middle blocks if present, and a right prefix. The two blocked
candidates borrow the values. The full sparse table stores values and indices.

A minimum Cartesian tree visits positions in array order under in-order
traversal and places the smallest pair at each subtree root. Its lowest
common ancestor for the two inclusive endpoints gives the range minimum.
The shape-table candidate encodes the monotonic stack's push/pop trace with a
leading sentinel. Pop only on a strictly smaller new value so equal values
retain their order. A shape and length determine every local answer. Build each
distinct table once. The last short block uses a distinct trace length.

Start with a scan for short or infrequent queries. Count retained capacity
and compare build plus query cost for one snapshot. When a snapshot serves
many queries, measure steady state on the expected range widths and value
distribution. See [measurement results](measurements/README.md).

The fixed-eight implementation demonstrates the 2006 block method.
The full asymptotic scheme grows the block length with the logarithm of input
size to obtain linear preprocessing and constant queries. The later
`2n + o(n)`-bit result uses a different succinct representation. Revisit
variable-sized microblocks, the Euler-tour depth reduction, and succinct
encoding under a separate space and latency budget.

Run from the workspace root.

```sh
cargo test -p static-range-minimum-queries
cargo run -p static-range-minimum-queries --example quick
cargo build --release -p static-range-minimum-queries --example measure
python3 topics/068-static-range-minimum-queries/benches/run.py target/release/examples/measure /tmp/rmq-samples.csv /tmp/rmq-summary.json
```

On Linux, run `bash topics/068-static-range-minimum-queries/benches/replay.sh /tmp/rmq-new-replay`
for native build flags, CPU affinity, inventories, and linked assembly.

- [Vuillemin, A Unifying Look at Data Structures](https://www.cs.princeton.edu/courses/archive/spr09/cos423/Lectures/geo-st)
- [Bender and Farach-Colton, The LCA Problem Revisited](https://www.ics.uci.edu/~eppstein/261/BenFar-LCA-00.pdf)
- [Fischer and Heun, 2006 blocked range minimum queries](https://static.aminer.org/pdf/PDF/000/118/469/theoretical_and_practical_improvements_on_the_rmq_problem_with_applications.pdf)
- [Fischer and Heun, 2011 space-efficient preprocessing](https://epubs.siam.org/doi/10.1137/090779759)
