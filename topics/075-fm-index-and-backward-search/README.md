# FM-index and backward search

Count exact overlapping nonempty byte matches in one immutable text. Locate
returns offsets in suffix order. Scans visit text order. Empty patterns yield
zero matches, and every byte value is searchable.

Sort suffix offsets and add the empty suffix as row zero. Put the preceding
symbol in each row of the Burrows–Wheeler transform, or BWT. Use a unique
smallest internal terminator at the text boundary. In `banana$`,
`SA = [6,5,3,1,0,4,2]` and the BWT is `annb$aa`.

Let `C[c]` count symbols smaller than `c` and `Occ(c,i)` count occurrences of
`c` before row boundary `i`. Backward search prepends `c` and updates
`[lo,hi)` to `[C[c]+Occ(c,lo), C[c]+Occ(c,hi))`. Search for `ana` gives
`[0,7) → [1,4) → [5,7) → [2,4)`. The answer count is two.

To locate a row `r`, read its BWT symbol `c` and follow last-to-first
navigation `r = C[c] + Occ(c,r)`. Each step decrements its suffix offset.
Sample rows whose **text offsets** are divisible by stride `s`. Offset zero
is sampled, so the walk from offset `p` stops after `p % s` steps and
recovers `p = sampled_offset + steps`. The example uses stride 4 and
returns offsets 3 and 1 after three and one steps.

A pattern of length `m` uses at most `2m` rank calls; returning `z` hits
adds up to `z(s-1)` calls. With checkpoint spacing `B`, rank reads one
counter and scans fewer than `B` BWT symbols. For `ana`, these limits are
six count ranks and six locate ranks, with four locate ranks used.
The resident table has `sigma * (floor(N/B)+1)` counters, where `sigma` is
the present alphabet size and `N` is the terminated length. Add the BWT,
alphabet map, sample bitset, rank directory, and sampled offsets. This
layout stores fixed-width symbols and counters.

Use scans for small or rarely queried text. A suffix array keeps text plus
offsets and enumerates results directly after two binary bounds. Compare an FM
layout for count-heavy reuse and when the full resident size fits. Test dense
sampling for locate-heavy workloads, or retain the suffix array if direct
offsets pay for their storage. For wide or repetitive alphabets, compare wavelet
rank or run-length indexing with its own locate structure. A multi-document
index needs a separate boundary policy.

```bash
cargo test -p topic-075-fm-index-and-backward-search
cargo run -p topic-075-fm-index-and-backward-search --example banana
bash topics/075-fm-index-and-backward-search/measurements/replay.sh /tmp/fm-index-replay
```

[Measurement and selection](measurements/README.md) · [Benchmark design](BENCHMARK.md) · [Test strategy](TEST_STRATEGY.md)

[Ferragina and Manzini](https://people.unipmn.it/manzini/fmindex/) ·
[Manber and Myers](https://users.cs.fiu.edu/~giri/teach/6936/S10/SuffixArrays_MyersManber.pdf) ·
[Claude, Navarro, and Ordóñez](https://users.dcc.uchile.cl/~gnavarro/ps/is14.pdf) ·
[Gagie, Navarro, and Prezza](https://arxiv.org/abs/1809.02792)
