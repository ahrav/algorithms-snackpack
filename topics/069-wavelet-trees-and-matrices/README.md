# Wavelet trees and matrices

Find order statistics inside a fixed sequence while preserving the original
position boundaries. The two layouts use rank, the number of bits of one type
before a boundary, to route a subrange through ordered value partitions.

For `[2,0,3,1,2,0,1,3]`, positions `[1,7)` contain `[0,3,1,2,0,1]`.
The fourth-smallest value has zero-based rank three and is one.
At the high bit, four active values route to zero. At the next bit, two of
those four route to zero. Take the one branch and subtract two from the rank.
The selected bits are `01`.

## Contract

- Codes are integers in `[0, alphabet)`. Use increasing codes for increasing
  original values. Use lower-bound searches in the sorted original alphabet to
  encode absent thresholds.
- Position ranges and value bands are half-open. Quantiles count duplicates.
  Invalid positions, reversed ranges, and invalid quantile ranks return `None`.
- Alphabet rank counts occurrences before an exclusive endpoint. An absent
  code in a valid prefix counts as zero. The zero-code alphabet accepts the
  empty sequence. The one-code alphabet needs no routing levels.
- Frequency counts occurrences whose codes fall inside a value interval. Count
  below the upper bound and subtract the count below the lower bound.

## Layouts

A tree stores the next-bit vector at each occupied node. Each child's rank
starts at its own zero boundary. A matrix stably partitions the entire current
level. Map both ends of a zero interval with their zero ranks. Map both ends
of a one interval with their one ranks plus the level's global zero count.
The matrix's terminal groups can differ from numeric order. Prefix rank tracks
both boundaries through the same branches and returns their difference.

With sequence length `n` and code width `h`, construction inspects `O(nh)`
entries and initially packs `nh` logical routing bits. Node or word padding,
directory counts and child offsets or level boundaries cost additional space.
For eight entries and two levels, the logical count is sixteen bits. A prefix
directory plus a masked word popcount gives constant work per endpoint.
Quantile and fixed-symbol rank visit at most `h` levels each. Frequency can
take two passes. Empty intervals can finish early.

A direct sort copies a window of width `m` and sorts it. Direct selection also
copies `m` values and partitions to the requested order statistic. Both direct
candidates scan when asked for counts. Use direct selection or scans for a small
query budget and test both indexed layouts when wide queries reuse a snapshot.
Budget construction, code mapping, and index space before choosing a layout.
See [the measured results](measurements/README.md) for the tested workloads.

```bash
cargo test -p wavelet-trees-and-matrices
cargo run -p wavelet-trees-and-matrices --example trace
mkdir -p /tmp/topic069-replay
bash topics/069-wavelet-trees-and-matrices/benches/replay.sh /tmp/topic069-replay
```

## Sources

- [Claude, Navarro, and Ordóñez, The Wavelet Matrix](https://repositorio.uchile.cl/bitstream/handle/2250/133661/The-wavelet-matrix.pdf)
- [Gagie, Puglisi, and Turpin, Range Quantile Queries](https://arxiv.org/abs/0903.4726)
