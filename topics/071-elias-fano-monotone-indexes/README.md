# Elias-Fano and compressed monotone indexes

Index sorted byte offsets without expanding the entire list at query time.
The public index accepts nondecreasing `u64` input and preserves occurrences.
For `[3, 5, 5, 9, 26, 30]`, access at index 2 returns 5. Inclusive
predecessor at 5 or 8 returns index 2. A target below the first value or an
out-of-range access returns `None`. Construction rejects descending pairs.

## Layouts

| Layout | Access | Inclusive predecessor |
| --- | --- | --- |
| Plain sorted array | One value read | Binary search for the first value greater than the target |
| Delta blocks | Read an anchor and add gaps up to the requested position | Find the first block maximum greater than the target, then decode its prefix |
| Global Elias-Fano | Select a one and read one packed low part | Select bucket delimiters and binary-search the packed lows in the bucket |
| Partitioned Elias-Fano | Route by occurrence number and decode locally | Find the first block maximum greater than the target, then search that block |

The block size is 128 occurrences. A block with maximum equal to the target is
fully eligible. Search past it so a duplicate run crossing the boundary can
return its final occurrence. The partitioned layout stores a plain directory and
uses each block's first value as its base. The research implementation includes
a compressed first level and variable-size partitioning.

## Cost model

For a nonempty list with count `n` and inclusive maximum `M`, take the integer
base-2 logarithm of `max(1, M / n)` for low width `L`. Integer division rounds
down. Put a one at `(x >> L) + i` for occurrence `i`. The high part is the
position of the `i`th one minus `i`. Store the low bits in occurrence order.
With the final zero delimiter, the two vectors use exactly
`n*L + n + (M >> L) + 1` logical bits before padding and directories. In the
example `L=2`, so `12 + 6 + 7 + 1 = 26` bits.

The zero at position `select0(q)` closes high bucket `q`. It is preceded by
`q` zeros, so `select0(q)-q` gives its exclusive occurrence end. The query
searches lows in this bucket. A bucket with `k` occurrences takes
`O(log(k+1))` comparisons. Duplicates can put the entire sequence in one
bucket. The select implementation binary-searches cumulative counts for
groups of eight words, scans up to eight words, then selects within a word
in six popcount steps. Select therefore adds a logarithmic directory search
plus bounded within-group work. Empty buckets and full-width values are legal.

Start with plain for latency. Measure delta for small gaps and modest prefix
decoding cost. Compare global Elias-Fano for evenly spaced values and
partitioning for dense clusters or outlier gaps. Compare physical bytes,
build and drop separately. See [results](measurements/README.md) and
[experiment design](BENCHMARK.md).

## Run

```bash
cargo test -p elias-fano-monotone-indexes
cargo run --release -p elias-fano-monotone-indexes --example demo
bash topics/071-elias-fano-monotone-indexes/benches/replay.sh "$PWD/topic-071-replay"
```

The example prints the same answers for every layout. The replay also verifies
each generated answer against Python's sorted list and records native samples,
fixtures and the linked binary. It accepts a new output directory.

- Sebastiano Vigna, [Quasi-Succinct Indices](https://vigna.di.unimi.it/ftp/papers/QuasiSuccinctIndices.pdf).
- Giuseppe Ottaviano and Rossano Venturini, [Partitioned Elias-Fano Indexes](https://pages.di.unipi.it/rossano/assets/pdf/papers/SIGIR14.pdf).
