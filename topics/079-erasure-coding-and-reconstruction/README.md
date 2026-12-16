# 079 Erasure coding and reconstruction

Recover exact original shards from known erasures. A shard position identifies
its encoding equation. Validate integrity, code identity, generation and byte
length before marking a shard available. This decoder accepts intact survivors
and uses `None` for absence. Zero bytes and empty shards are valid.

## Three data shards, two repair shards

The data `[5, 7, 9]` encodes as `[5, 7, 9, 11, 61]`. Erase positions zero and
two. Positions one, three and four supply three independent equations and
recover `[5, 7, 9]`. See the inspected [before/during/after figure](trace.svg).

XOR parity computes `5 XOR 7 XOR 9 = 11`. It recovers one missing shard.
Two absent data bytes leave two unknowns in one equation. Duplicate parity
equations preserve that ambiguity.

Reed-Solomon uses arithmetic in GF(256), a field with 256 elements. Addition
is XOR. Multiplication reduces byte polynomials by `0x11d`. A nonzero element
has inverse `a^254`. Ordinary integer arithmetic modulo 256 gives different
results. Elimination swaps nonzero pivots, scales and clears each column.

Build V with row `[1,x,...,x^(k-1)]` for byte points x=0 through k+r-1.
Let T contain its first k rows. The generator is `G=V*T^-1`. Its first k rows
are the identity, preserving data unchanged. Any k selected rows are invertible:
distinct evaluation points determine a polynomial of degree below k, and
right multiplication by invertible T^-1 preserves independence.

The API accepts k>=1, r>=1 and k+r<=255. It selects the first k available
positions, inverts their rows and reconstructs all k data shards. It rejects
insufficient survivors, wrong shard counts and unequal available lengths.
Unmarked corruption can produce wrong output. This is an erasure decoder.

## Costs and choices

Let B be bytes per shard. Storage is (k+r)B, or 5 bytes for the 3+2 one-byte
example. Encoding scales as rkB: six products and accumulations per example.
The bit kernel performs eight bit steps per product. Tables precompute 256
products per coefficient, using 256rk=1536 parity-table bytes in the example,
plus containers. The plan can be reused. Reconstruction scales as k^3+k^2B,
with example terms 27+9, plus copies and allocations. Table reconstruction
also builds k^2 tables on every call, 256k^2=2304 products in the example.
Building a codec costs (k+r)k^2+k^3 products. These are growth terms.

XOR has a single-erasure contract. The two Reed-Solomon kernels share the
multiple-erasure contract. Choose between bit arithmetic and tables using
shard size and preparation reuse. Count metadata, validation, network and
storage costs separately for deployment. Placement determines how many
distinct fragments a device or rack failure removes.

## Replay

```sh
cargo test -p erasure-coding-and-reconstruction
cargo run -p erasure-coding-and-reconstruction --example trace
bash topics/079-erasure-coding-and-reconstruction/measurements/replay.sh result079
```

`replay.sh` is the timing path. Its runner compiles benches/portfolio.rs with
rustc and passes six selectors. `cargo bench --no-run` builds the same source.
Plain `cargo bench -p erasure-coding-and-reconstruction` passes `--bench`
alone, and the binary exits with an index panic at benches/portfolio.rs:11.

The trace prints the encoded five shards and the recovered three. Results,
host identities, dispersion and evidence limits are in
[measurements](measurements/README.md). The [benchmark contract](BENCHMARK.md)
defines controls and the [test audit](TEST_STRATEGY.md) describes the oracle.

## Sources and revisit scope

[Reed and Solomon](https://sites.math.rutgers.edu/~zeilberg/akherim/reed.pdf)
derive polynomial evaluation codes. [RFC 5510 Section 8](https://www.rfc-editor.org/rfc/rfc5510.html#section-8)
specifies field, systematic construction and erasure decoding. This lesson's
point and row convention defines its own format.
[Backblaze's generator](https://github.com/Backblaze/JavaReedSolomon/blob/master/src/main/java/com/backblaze/erasure/ReedSolomon.java)
normalizes the top square matrix.

Named coverage: XOR parity, Reed-Solomon, finite-field matrix inversion and
systematic codes. Revisit SIMD kernels, cached decoding plans, missing-row-only
reconstruction, authenticated shard metadata, format interoperability, streaming,
partial updates, repair traffic and error-locating decoding.
