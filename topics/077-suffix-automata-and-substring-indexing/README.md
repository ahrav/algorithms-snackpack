# 077 Suffix automata and substring occurrence

A byte buffer grows. A caller can ask whether any contiguous byte pattern
occurs after each append. At close, the caller wants exact overlapping
counts. An empty pattern matches at all byte boundaries. This single-text
index assumes enough memory and fewer than 2^32 states. It returns counts,
with no list of positions or character normalization.

## One split

In `ab`, both `ab` and `b` end at position 1, counting from zero.
They have the same possible continuations. A suffix automaton groups
strings by their exact set of ending positions. Each edge consumes one
byte. Any path from the root answers membership. A suffix link leads to
the longest proper suffix in a different group.

Appending another `b` adds one prefix endpoint. The root's existing
`b` edge reaches a state with maximum length two. The new suffix needs
length one. Split that state. Preserve the `ab` path and copy the old
outgoing edges and suffix link into a shorter clone. Redirect the root's
`b` edge to the clone. Link the old and new prefix states to it.

| Class in abb | Ends | Initial hits | After propagation |
|---|---|---:|---:|
| a | 0 | 1 | 1 |
| ab | 1 | 1 | 1 |
| abb, bb | 2 | 1 | 1 |
| b | 1, 2 | 0 | 2 |

Each endpoint belongs to one full prefix. Its suffix chain visits each
group ending there exactly once. Pass hits to suffix parents in decreasing
maximum length. Clones can be newer than their children. The root gets
one additional empty boundary before byte zero. Consuming the builder
keeps callers from propagating totals twice.

## Costs and choice

For n bytes and a nonempty m-byte pattern, both scans examine
max(0, n − m + 1) starts, with up to m byte comparisons each. The model
compares backwards at each end. The windows scan uses slice equality.
For b in abb both try three positions.

There are 1 + n + c states for c clones, here 1 + 3 + 1 = 5. At most
one clone appears per append. Construction takes linear total work
for a fixed alphabet. Individual appends may traverse many links.
Length buckets and propagation take linear time and temporary space.
Direct states spend 256 four-byte slots each to make one lookup per
pattern byte. Sparse states scan present edges, at most two per step
here, and copy lists on splits.

Start with a scan for a single batch. Compare a sparse snapshot on
long repetitive batches. Reuse a direct index for the fastest measured
warm batches when its allocation fits. See [measurements](measurements/)
for the host exceptions and memory costs. For live counts, budget a
fresh pass from seeds per snapshot or use dynamic aggregation.

## Run from this directory

```sh
cargo run --example split
cargo test --tests
bash measurements/replay.sh /tmp/topic077-new
```

The example prints 2, 1, 1, 0, 4 for each layout. Use a fresh directory
for every replay. Linux needs Rust 2024, Python 3, Bash, taskset, lscpu
and objdump. See [benchmark design](BENCHMARK.md).

[Blumer et al. on construction](https://doi.org/10.1016/0304-3975(85)90157-4)
and [Hendrian et al. on end-position equivalence and suffix links](https://arxiv.org/pdf/1710.03395#page=4).
