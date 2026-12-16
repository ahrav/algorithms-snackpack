# Lempel-Ziv parsing and dictionary compression

## What this lesson is trying to teach

Choose a parse by total encoded cost. Match search determines legal copies;
parsing selects among them. This topic covers LZ77, match-finder search,
greedy parsing, lazy parsing, and optimal parse cost.

## If you remember only these things

- Greedy maximizes the current match length. The resulting suffix can cost more.
- Lazy checks one later position. Its lookahead remains bounded.
- Optimal parsing requires complete transitions and the declared cost model.
- Overlap copies read from growing decoded output.
- Measure bytes, encode time, and decode time separately.

## Contract and example

Input is an arbitrary resident byte block. History resets at each block.
This teaching format encodes literals as `[0, byte]` (two bytes) and copies
as `[1, distance_low, distance_high, length]` (four bytes). Distance is little
endian, 1..=64, and within the decoded prefix. Length is 3..=32. Copies may
overlap. The decoder validates tags, token boundaries, history, length, and a
caller-owned output cap. Allocation failure follows Rust's allocator policy.
Callers own input-size and CPU budgets. The probe and comparison counters are
`usize`. Optimal performs up to W*L=2048 comparisons per input byte, so a
32-bit target holds the count for blocks below 2 MiB. A complete object also
needs trusted length and integrity metadata. The stream alone accepts a valid
shorter prefix.

Running input: `aaabaaaaaa`. The table shows the same parse decision in order.

| Phase | Decoded bytes and remaining input | Decision | Encoded bytes |
|---|---|---|---:|
| Before | `aaab` then `aaaaaa` | Four literals consumed | 8 |
| During greedy | `aaab` then two runs of `aaa` | Copy(4,3), Copy(1,3) | 16 total |
| During lazy | `aaaba` then `aaaaa` | One literal, Copy(1,5) | 14 total |
| After | `aaabaaaaaa` | Both streams reconstruct ten bytes | 16 or 14 |

Copy(1,5) repeatedly reads the newest byte. A single copy of a previously
frozen slice would fail when the requested length exceeds the distance.

## Candidates and costs

Full-window greedy scans every legal distance, extends matches, and takes the
longest. Lazy uses the same search and defers when the next match is more than
one byte longer. Chain4 prebuilds a 4096-bucket hash chain, checks actual bytes,
and examines at most four prior entries per visited position. Hash collisions
consume probes; old entries end traversal. Every link points backward, including
positions inside a previously emitted match. This offline index uses O(n) links.

Optimal scans positions backward, considers every legal distance and length,
and retains a transition for reconstruction. Ties keep the first decision.
Let n be input bytes, W the history limit, L the maximum copy length, a the
literal count, b the copy count, and D[i] minimum bytes for suffix i.

```text
C = 2a + 4b
D[n] = 0
D[i] = min(2 + D[i+1], 4 + D[i+l] for each legal copy (d,l))
```

For greedy on our example, C=2*4+4*2=16. Lazy and optimal give
C=2*5+4*1=14. At position 4, a copy plus the remaining copy costs 8;
one literal plus a five-byte copy costs 6. The common prefix costs 8.
The loose O(nWL) product is 10*64*32=20480 steps for the example; actual
loops shrink at block edges. Optimal has O(nWL) worst-case time and O(n)
cost/choice storage. Greedy has O(nW) worst-case time. A literal step compares
at most three bytes per distance. A copy of M bytes compares at most M+1 bytes
per distance and advances M positions. Comparisons therefore stay within 3nW.
On the 4096-byte run, greedy made 259072 comparisons and optimal 8290304, a
factor of L=32. Lazy scans the window a second time at a position with a
match, and a deferred position is scanned again as the next current position:
518144 comparisons on that run. Chain4 uses O(n+4096) auxiliary storage and
O(n+4096) work: the 4096-entry table fill, n links, at most four probes per
visited position and at most 12n comparisons. The table fill is the larger
term for a 32-byte block. The encoded output is at most 2n bytes for these
encoders.

The cost optimality claim covers this fixed-token model. Dynamic entropy
codes, literal runs, distance histories, external dictionaries, and streaming
index retention require separate models and experiments. LZ78/LZW belong to
explicit future dictionary-algorithm scope; this catalog entry names LZ77.

## Run

```bash
cargo test -p topic-080-lempel-ziv
cargo run -p topic-080-lempel-ziv --example trace
cargo build --release -p topic-080-lempel-ziv --example portfolio
python3 topics/080-lempel-ziv-and-dictionary-parsing/measurements/run.py \
  --binary target/release/examples/portfolio --out /tmp/lz080-results \
  --flags='-C opt-level=3'
```

The process runner requires Linux `taskset`. Its `--flags` value names the
rustc flags that built the binary; the runner records it and queries the
compiler configuration with it. The portfolio example reads five selectors:
candidate (greedy, lazy, optimal, chain4), shape (random, run, trap, prefix),
length, operation (encode; any other word times decode) and repetitions. The
runner passes exactly these. The exact native experiment uses
`measurements/replay.sh <fresh output directory>`, including direct rustc
native builds. Cargo's default release flags produce a different binary.
Trace sizes are 16,14,14,16 for greedy,lazy,optimal,chain4. See BENCHMARK.md
and measurements/README.md for measurements and selection. Choose optimal for
minimum bytes under this model; choose a faster encoder only after checking
its size. Decode time in this campaign depends on the untimed validation
encode of each process, so its decode rows rank process state, as
measurements/README.md explains under "Decode selections on identical
streams".

## Sources and revisit scope

- [RFC 1951 sections 3.2.3 and 4](https://www.rfc-editor.org/rfc/rfc1951.txt):
  overlap references and encoder search/lazy policy. This format has its own
  smaller limits and fixed byte costs.
- [LZ4 block specification](https://raw.githubusercontent.com/lz4/lz4/dev/doc/lz4_Block_format.md):
  byte-oriented lengths/distances, overlap, and format-specific boundaries.
- [zlib technical details](https://www.zlib.net/zlib_tech.html):
  expansion and stored-block fallback.

Revisit with real entropy costs, literal runs, search-depth/window sweeps,
production corpora, and peak-memory measurements. The current experiment
isolates parse policy and bounded match search under one exact decoder.
