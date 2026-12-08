# Minimal perfect hashing for static keys

Assign distinct fixed keys to all slots in `0..n` exactly once. An arbitrary
query can propose an occupied slot, so the exact dictionary checks the full key
before returning its payload. Slot numbers belong to the current build. Store
a stable identifier as the payload if it must survive a rebuild.

| Layout | Build and query | Choose when |
|---|---|---|
| Sorted | Sort pairs and binary-search the complete keys. | Build time, a small set, or ordered queries matter. |
| Peeling | Hash keys to three-vertex edges. Peel degree-one vertices, label in reverse, and rank the selected pivots. | Many point queries share the immutable generation. Check the measured build and lookup crossover. |
| Recursive splitting | Match exact child sizes, then find a bijection in each leaf of up to four keys. | The build can search for seeds and gives a useful measured tradeoff. Evaluate compressed RecSplit separately when metadata size dominates. |

Each layout accepts unsorted `u64` keys with associated `u64` payloads, rejects
duplicates, and treats an empty index as missing for every query. Each build
sorts a copy to check canonical keys. Hash layouts fail if their seed budget
expires or verified placement fails.

For keys `7, 21, 44, 90`, suppose their unique peel pivots are `6, 4, 1, 2`.
Counting occupied pivots strictly below vertex `4` gives slot `2`. A miss that
proposes slot `2` still needs to equal its stored key, `21`. In a split tree,
one possible first partition is `[7, 44]` and `[21, 90]`, with two separate
ranges of two slots each.

A peel attempt visits the vertices and the three incidences per key. For four
keys and nine vertices it visits 12 incidences, with work proportional to
vertices plus incidences. Sorted queries take logarithmic comparisons.
Recursive lookup follows one bucket and one path, with work proportional to
split depth. Under independent uniform trials, a leaf with `k` keys succeeds
with probability `k! / k^k`. For a two-key leaf this is `2 / 4 = 1/2`. These
implementations keep byte labels and explicit trees to make the invariants
visible. See [measurements](measurements/README.md) for their measured footprint.

```bash
cargo test -p minimal-perfect-hashing
cargo run -p minimal-perfect-hashing --example slots
cd topics/072-minimal-perfect-hashing
bash build.sh
python3 run.py bin/portfolio smoke --smoke
taskset -c 0 python3 run.py bin/portfolio full
```

The example shows a member permutation and absent keys that propose valid
slots. Use `candidate_slot` only for guaranteed members or as input to a
separate key check. A finite fingerprint supports probabilistic membership.

- [Botelho, Pagh, and Ziviani, Simple and Space-Efficient Minimal Perfect Hash Functions](https://cmph.sourceforge.net/papers/wads07.pdf)
- [Esposito, Mueller Graf, and Vigna, RecSplit](https://arxiv.org/pdf/1910.06416)
