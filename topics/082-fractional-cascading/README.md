# 082 Fractional cascading over sorted catalogs

Find the first record at or after one timestamp in each sorted log. Return a
zero-based position in each original log. Count strictly smaller keys. A miss
above the maximum returns the length. Empty rows return zero. The caller
supplies sorted, nondecreasing `u32` arrays and one output slot per row.
The index owns its snapshot. Rebuild for changes.

## One uncertain key per link

Search for 5. Stars mark linked copies. A vertical line marks the lower bound.

```text
    Original             Expanded before and after the boundary     Rank
A   1 9                  1 4* | 5* 8* 9                               1
B   2 5 5 8              2 4* | 5 5 5* 8 10*                          1
C   0 4 5 5 7 10         0 4  | 5 5 7 10                              2
```

Build upward. Merge positions 1, 3, 5 and so on from each expanded successor.
Take original keys first on ties. Never collapse duplicates. Store the number
of preceding originals and the next sample position at each boundary, including
the end. Clamp that position to the successor length.

Search the first expanded array with a strict less-than predicate. Report
only the preceding originals. A sample below 5 ends a pair below 5. From A
one sample is smaller, so the first two B entries are smaller. The next sample
is at position 3. Position 2 contains 5, so use position 2. The same check
in C yields position 2. Counting copies inflates A's rank. Accepting an
arbitrary equal key can skip B's first 5.

More generally, if s samples precede the boundary, the next rank is 2s or
2s + 1, capped at the next length m. The first 2s entries are smaller. Two
more smaller entries would include another sampled key. Check the predecessor
of b = min(2s + 1, m) when b is positive. Move left for equality or greater.
This handles an odd last key. Induction gives an exact boundary in every row.

## Costs and choice

For k rows of at most n keys each and N original keys, independent binary
searches take O(k log(n + 1) + k). A prefix scan reads up to N keys. For
the example, k = 3, n = 6, N = 12. The scan tests 2 + 2 + 3 = 7 keys at 5.
Expanded lengths from bottom to top are 6, 4 + 3 = 7 and 2 + 3 = 5.
The index holds 18 keys and 21 boundary pairs. Each expansion copies at most
half a successor, giving fewer than 2N keys for N positive. Construction
takes O(N + k) time and space. A query costs O(log(m0 + 1) + k) with first
length m0 = 5. It writes k ranks, an unavoidable linear output cost.

Use independent search when cutoffs change between rows, rows change often,
or paths skip levels. A copied position only brackets the same cutoff in
the linked version. Try a scan on tiny lists or frequent near-start answers.
Test links for repeated traversals. Their extra storage and dependent loads
can cost more than saved comparisons. See the [measured choices](measurements/README.md).

## Replay

From the repository root run

```sh
cargo test -p topic-082
cargo run -p topic-082 --example trace
cd topics/082-fractional-cascading
bash measurements/native.sh "$(mktemp -d)/raw"
```

The trace prints `q=5 [1, 1, 2]` and `q=6 [1, 3, 4]`. The Linux runner
needs Python 3.9 or newer, taskset, rustc supporting edition 2024 and
objdump. It verifies results before producing a summary.

[Chazelle and Guibas](https://www.cs.princeton.edu/~chazelle/pubs/FractionalCascading1.pdf)
give the general graph construction. This example specializes to one static
chain. [Rust slice search](https://doc.rust-lang.org/std/primitive.slice.html#method.binary_search)
permits any equal hit. The strict partition predicate fixes the first position.
