# Succinct bitvectors and rank/select

An immutable byte file stores record starts as set bits. With starts at 0, 3,
and 6 and a terminal marker at 10, byte 7 belongs to record 2 at `[6,10)`.

## Contract

`rank1(i)` counts ones in `[0,i)`. The logical endpoint is valid. `rank0(i)`
subtracts that count from `i`. `select1(j)` finds the zero-based `j`th one.
Invalid requests return `None`. The bitmap borrows exactly enough 64-bit words
and masks unused bits in the final word. The boundary lookup requires starts
of nonempty records and a terminal marker at the payload length. For byte
`x` in the payload, `rank1(x+1)-1` gives the record ordinal. Two adjacent select
queries give the range. An empty file has only its terminal bit. This lab
implements one-select and both ranks.

## Layouts and cost

Let `W` be the packed word count, `g=8` the block width in words, and `m`
the number of ones. Each word uses eight bytes. On a 64-bit host:

| Layout | Metadata payload | Rank | Select |
|---|---:|---|---|
| Scan | 0 | Scan words from the start | Scan words until the destination |
| Dense | `8(W+1)` bytes | One prefix and at most one partial word | Binary search over word prefixes, then one word |
| Block | `8(ceil(W/g)+1)` bytes | One prefix and up to eight words | Binary search over block prefixes, then up to eight words |
| Sampled | Block metadata plus `8 ceil(m/32)` bytes | Same as block | Jump to every 32nd one, then scan forward |

The search finds the first prefix strictly above the ordinal. That skips
duplicate counts at empty words and blocks. Select over one word clears its
lowest set bit once per skipped one. Samples limit skipped ones to 31. They
can still cross a long gap. The example stores one data word and four ones.
Its dense and block directories each store two counts. Sampled adds one
position. The fixed-width directories use linear metadata at scale.

## Run

```bash
cargo run --example trace
cargo test --test contracts
bash benches/replay.sh /tmp/topic-070-replay
```

The trace prints `rank1(8)=3 select1(1)=3 byte7_record=2 range=6..10`.
Run the [benchmark](BENCHMARK.md) for the full comparison. For small bitmaps
or short-lived indexes, start with a scan. Compare dense and block layouts
when repeated rank queries justify a build. Include gap-heavy data when
testing sampled select. Measure sparse encodings, zero-select, bounded
long-span fallback, and larger working sets in a separate study.

## Sources

- Guy Jacobson, [Space-efficient static trees and graphs](https://gwern.net/doc/cs/algorithm/information/compression/1989-jacobson.pdf).
- Sebastiano Vigna, [Broadword Implementation of Rank/Select Queries](https://vigna.di.unimi.it/ftp/papers/Broadword.pdf).
- Zhou, Andersen, and Kaminsky, [Space-Efficient, High-Performance Rank & Select Structures on Uncompressed Bit Sequences](https://www.cs.cmu.edu/~dga/papers/zhou-sea2013.pdf).
- Okanohara and Sadakane, [Practical Entropy-Compressed Rank/Select Dictionary](https://arxiv.org/abs/cs/0610001).
