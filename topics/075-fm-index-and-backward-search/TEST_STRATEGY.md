# Test strategy

The byte-scan oracle starts a fresh prefix comparison at each text offset. It
shares no rank, sorted suffix, symbol mapping, or navigation logic with either
index. Direct sort of materialized suffix views independently establishes row
identity and expected suffix order. Benchmark verification checks each individual
result before launching any timed process.

| Invariant | Distinguishing input | Incorrect behavior caught |
|---|---|---|
| Occurrence rank is exclusive at both endpoints | All binary texts through length 7, all patterns through length 4, three checkpoint sizes | A missing code, last block, or endpoint shifts a matching range |
| LF decrements the actual text offset | Compare every row and exact walk length to independently sorted suffixes | Inclusive rank, wrong C lookup, and sample-row coordinate errors |
| Sample by offset, with zero always sampled | Banana row 1 and strides up to 1024 on repeated and varied texts | Row-periodic sampling exceeds its advertised bound |
| Terminator is outside the byte alphabet | NUL, 255, literal dollar, empty text, and overlapping matches | Symbol collision, wraparound match, and incorrect empty policy |

The exhaustive tests cover 255 texts and 31 patterns with three block widths.
Larger generated tests vary alphabet width, result density, and checkpoint
alignment. These bounded checks are evidence for the stated byte contract.
