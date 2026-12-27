# 091 Offline range queries with Mo ordering

Count distinct IDs in each range of one fixed array. The requests can wait
until the full batch arrives. Keep their original indices for output.

## Trace

Read ABACBDDA with requests [5,7), [0,4), [4,8), [2,6). A direct scan reads
14 values. Moving the endpoints from [0,0) in input order costs 32 edits.
Group left ends in blocks of four. Sort by increasing right end in even
blocks and decreasing right end in odd blocks. The request order becomes
1, 3, 2, 0. Charge 4, 4, 4 and 2 edits. Store [1,3,3,4] in caller order.

From [0,4) extend to [0,6) before trimming to [2,6). Counts of A,B,C,D
change from (2,1,1,0) through (2,2,1,1) to (1,1,1,1). Each extension
adds one occurrence. Each trim removes a present occurrence, including
when two ranges are disjoint. Only crossing zero changes distinctness.
A threshold of two would count crossings between one and two instead.

## Contract

Batch::new validates dense IDs below the alphabet size, then half-open
bounds 0 <= left <= right <= length. It reports the first invalid index
in that order. Repeated and empty ranges retain their slots. Empty batches
return no answers. All lengths, vector sizes and working storage must fit.
Map sparse keys to dense IDs separately and charge that mapping. A write
between requests needs separate snapshots or a time-aware algorithm.

## Which work to pay for

For n values, q requests, alphabet size k and total requested length L,
Scan uses a unique stamp per request. It takes O(k + q + L) time.
Here k=4, q=4 and L=14. Input uses O(k + q + M), where M sums the
absolute changes of both endpoints, including the initial move. M=32 here.
Both allocate k + q words, eight for the example.

Mo plans sort q triples in O(q log q) time and add 3q words. For width B,
left movement is O(qB + n). The right side sweeps and repositions at most
once per block, costing O(n ceil(n/B)). Balance qB with n²/B. Both terms
are 16 at n=8, q=4 and B=4. This estimates growth, not the exact trace.
Classic uses floor(sqrt(n)) and increasing right ends. Alternate reverses
odd blocks. Snake also changes width to floor(n / floor(sqrt(q))).
Here the widths are 2, 2 and 4. Clamp to one and skip empty batches.
Even a useful order can lose when sorting dominates.

Latest sorts by right end. Mark the latest position of each ID in a
Fenwick tree, which stores partial sums. After reading a prefix, every
seen ID has exactly one mark. Subtract marks strictly before the left
end from the number seen. At right end 6 the marks at 2,3,4,5 give four
for [2,6). One mark loses multiplicity. Allow O(k + n + q log(q+1)
+ (n+q) log(n+1)) time and k + n + 1 + 2q words, or 21 words here.

## Replay from the workspace root

```sh
cargo run -p topic-091 --example ranges
cargo test -p topic-091 --all-targets
cargo bench -p topic-091 --bench replay -- broad
```

The bench command checks all six plans and prints operation counts.
[Measurements](measurements/README.md) gives the timed protocol and results.
Start with scans for small slices, input order for nearby windows and
a last-occurrence sweep for many broad distinct queries. Compare Mo
orders when state is reversible or a sweep would lose required frequencies.

## Sources and revisit

- [AtCoder range set problem](https://atcoder.jp/contests/abc174/tasks/abc174_f?lang=en)
  and [last-occurrence sweep](https://img.atcoder.jp/abc174/editorial.pdf#page=7).
- [AtCoder window ordering](https://atcoder.jp/contests/awc0015/editorial/16356?lang=en).
  The alternating direction and width comparison are local variants.

On a revisit, vary block size independently of direction. Test reversible
frequency thresholds and time-ordered edits against snapshot scans.
