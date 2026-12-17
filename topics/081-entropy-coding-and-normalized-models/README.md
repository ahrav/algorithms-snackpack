# 081 Entropy coding and normalized symbol models

Encode a four-symbol block reversibly under an explicit integer model. Compare
complete frame bytes and warm whole-block time. The candidates are raw bytes,
fixed two-bit packing, canonical Huffman, bit-renormalized arithmetic range
coding, and bytewise range asymmetric numeral systems (rANS).

## Contract

Inputs contain symbols 0 through 3 and at most 1,048,576 symbols. Coded models
have four positive frequencies summing exactly to 256. Current models use the
whole block; stale models use [253,1,1,1]. Normalization floors scaled counts,
reserves positive frequencies and adjusts the largest integer deficit/excess.
Ties use symbol order. Empty blocks receive [64,64,64,64].

Raw/packed frames begin with method:u8 and output-length:u32 little-endian.
Coded frames add four frequencies:u16 little-endian and payload-bit-length:u32
little-endian. Raw and packed have five-byte headers; coded methods have
17-byte headers. Payload bits use most-significant-bit-first order, except
rANS stores its initial 32-bit state little-endian followed by refill bytes.
rANS state bytes are included in its payload length. These formats are specific
to this crate.

`decode(frame, limit)` checks model and output limits before output allocation.
Every format checks exact payload boundaries and partial-byte zero padding.
Huffman consumes exactly its declared bits. Range decoding checks the two
remaining finalization guard bits. rANS consumes exactly its refill bytes and
returns to state 2^23. Successful parsing establishes structural validity;
some corruptions can yield another message. Applications requiring identity
must add a checksum or authentication.

## Running example

`ABACABADABACABAD` maps to byte symbols 0,1,0,2,0,1,0,3 repeated twice.
Counts [8,4,2,2] normalize to [128,64,32,32]. Huffman lengths [1,2,3,3]
give canonical codes A=0, B=10, C=110, D=111. Its payload costs
8*1+4*2+2*3+2*3=28 bits. It packs into four bytes and a 21-byte frame.
Fixed packing costs 32 payload bits and nine total bytes. Raw costs 21 bytes.

| Phase | Exact state |
|---|---|
| Before | Shared frequencies [128,64,32,32], cumulative starts [0,128,192,224] |
| During A | Ideal range [0,0.5) |
| During AB | Ideal range [0.25,0.375) |
| During ABAC | Ideal range [0.296875,0.3046875) |
| After | Decode exactly 16 symbols under the serialized model and length |

The rendered chat figure presents the same states. The table's labels and
endpoints were checked against that inspected figure.

## Mechanisms and costs

Huffman merges the smallest weights, then assigns codes by length and symbol.
Every symbol takes one to three bits here. A dominant symbol still takes one
bit. Range coding repeatedly selects a proportional interval, emits resolved
bits and defers middle-half bits. Its inclusive interval uses 32 bits; products
use u64. This educational bitwise implementation has a different wire format
from bytewise Opus range coding.

rANS encodes in reverse order. For symbol s, frequency f, cumulative start c
and model total M, it maps x to floor(x/f)*M+(x mod f)+c. Decoding uses the
remainder modulo M to find s and recovers f*floor(x/M)+(x mod M)-c.
With x=300, M=256, f=128 and c=0, the forward result is 556 and the inverse
is 128*2+44=300. Byte emission keeps state in [2^23,2^31).

Let n be symbols, p their observed proportions, q the model probabilities,
h metadata bytes, b payload bits, and t separate state bytes. Ideal model cost
is sum(count[s]*log2(1/q[s])) bits, or n*(H(p)+D(p||q)). H is entropy and D
is divergence, the cost of model mismatch. The example costs 28 bits under its
own model and 16*2=32 under the uniform model. Total frame size is
h+ceil(b/8)+t. Huffman gives 17+ceil(28/8)+0=21 bytes. rANS counts state in b.

Each implementation is linear in n under this fixed alphabet. Model construction
has bounded additional storage. Outputs require linear storage. Operation and
timing boundaries are declared in [BENCHMARK.md](BENCHMARK.md).

## Run

```sh
cargo test -p topic-081
cargo run --release -p topic-081 --example trace
cargo build --release -p topic-081 --examples
target/release/examples/vectors | python3 topics/081-entropy-coding-and-normalized-models/measurements/oracle.py
python3 topics/081-entropy-coding-and-normalized-models/measurements/run.py --binary target/release/examples/bench --out run081
```

## Selection and revisit scope

Use complete frame bytes to decide whether a model repays its header. Packed
is the simple four-symbol size baseline. Raw is the simple CPU baseline.
Measure Huffman for prefix-code decoding, range coding for fractional costs and
forward model updates, and rANS for blocks permitting reverse encoding.
See [measurements](measurements/README.md) for obtained results and boundaries.

Revisit larger alphabets, compressed Huffman length headers, alternative model
totals, length-limited Huffman construction, adaptive range models, interleaved
rANS, tabled ANS, separate half-block frames, true cold starts and production
corpora. The present experiment measures one model per block and two specific
model policies. It supports no universal speed ranking or codec interoperability.

## Primary sources

- [RFC 1951 section 3.2.2](https://www.rfc-editor.org/rfc/rfc1951.html#section-3.2.2): canonical Huffman construction.
- [RFC 6716 section 4.1](https://www.rfc-editor.org/rfc/rfc6716.html#section-4.1): integer cumulative models and range decoding.
- [Duda 2009](https://arxiv.org/abs/0902.0271) and [Duda 2013](https://arxiv.org/html/1311.2540): asymmetric numeral systems and range variants.
- [Giesen bytewise rANS](https://github.com/rygorous/ryg_rans/blob/master/rans_byte.h): bounded state, byte renormalization and reverse order.
