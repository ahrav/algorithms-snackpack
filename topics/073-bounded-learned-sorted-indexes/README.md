# Learned sorted indexes and bounded search

An exact lower bound gives the first row at or above a key, or the end of the
array. It counts original rows, so a duplicate lookup returns the first row of
the run. All inputs are immutable nondecreasing `u64` slices.

For `[10,10,20,30,30,30,100,110]`, the answers to 30, 31 and 111 are 3, 6 and
8. Binary search uses the whole array. A sampled directory searches for the
first fence at or above the query, then corrects over at most 256 rows. A
piecewise linear model predicts a rank and searches within its certified error.

For a run at key `a` and the next distinct key `b`, lower bound is constant
from `a+1` through `b`. Emit both endpoints with the first rank of `b`.
Emit the first key at rank zero. Resolve queries outside the stored range
directly. Each accepted knot constrains an anchored fixed-point line to an
error of at most epsilon before rounding. Monotonicity covers the interiors
of constant-rank runs. If a fit splits across a gap, the two consecutive
knots have the same rank, so holding the earlier prediction covers the gap.
At a unit-distance split there is no interior query. Flooring preserves the
integer error envelope and clamping to the rank domain preserves containment.

Rank bounds are inclusive. Search `keys[lo..hi]` and add `lo` to the returned
offset. If the answer is `hi`, the slice search returns its length. For a
window of `w` rows, conventional binary search needs at most
`ceil(log2(w+1))` comparisons. The model adds binary routing through its
segments and one fixed-point prediction, then searches at most `2*epsilon`
rows. Each knot intersects a range of slopes, and the builder scans rows once.
Build work is linear in rows and retained auxiliary storage is linear in
segment count. Sampled fences take one sample per 256 rows.

The full Piecewise Geometric Model index uses optimal piecewise linear
approximation and can fit further levels over segment starts. This exercise
uses fixed anchors, quantized slopes, and a flat directory. Use plain binary
search for low reuse. Compare fences when you want a fixed correction width.
Compare learned models when narrow rank windows justify build and routing.
See [measurements](measurements/README.md) for the measured workload choices.

```sh
cargo run -p bounded-learned-sorted-indexes --example demo
cargo test -p bounded-learned-sorted-indexes
bash benches/replay.sh /tmp/topic073-new-replay
```

Run the replay command from this topic directory on Linux. Use an unused
output directory. The demo prints ranks 0, 3, 6, 7 and 8 for queries
10, 30, 31, 110 and 111. The test uses an independent linear count.
The replay independently checks every generated query with Python bisect.

[Ferragina and Vinciguerra, PGM-index](https://www.vldb.org/pvldb/vol13/p1162-ferragina.pdf).
[Kraska et al., The Case for Learned Index Structures](https://arxiv.org/abs/1712.01208).
[Kipf et al., RadixSpline](https://arxiv.org/abs/2004.14541).
