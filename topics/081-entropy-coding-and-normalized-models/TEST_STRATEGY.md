# Correctness strategy

Scope: four symbols, current/stale models, bounded independent frames.
Contract and failure classes: `Symbol`, `Limit`, `Model`, `Format`, `Truncated`.
Primary technique: exhaustive source enumeration and exact known vectors.
Secondary techniques: independent-language decoding, full prefix-length cost
enumeration, boundary tables, long refill sequences and sampled byte mutation.
Oracle: Python independently builds Huffman subtrees, enumerates all length
vectors 1..3 satisfying Kraft equality, decodes arithmetic ranges by direct
interval-bound selection, and inverts rANS by quotient/remainder.
Input/model domain: Rust enumerates all 21,845 blocks of length 0..7 under
five methods and both policies. Python checks 13,650 frames from all 1,365
blocks of length 0..5. The campaign checks all 144 unique workload/method frames
per host, counting raw-aa as a separate label; they represent 120 unique method
choices. Limits cover exactly 1,048,576 symbols for raw/packed and 4,096-symbol
refill sequences for every codec/policy. Five thousand generated raw byte
strings and all single-bit mutations of five seeded frames exercise parsing.
Replay assets: `tests/contracts.rs`, `examples/vectors.rs`, `measurements/oracle.py`.
A green run establishes these bounded comparisons and parser safety observations.
Known gaps: arbitrary adversarial streams, exhaustive u32 arithmetic, complete
corruption detection, larger alphabets and production codec compatibility.
Concrete additions for expanded scope: model-total sweeps, larger alphabets,
interleaving/state boundaries, adaptive model synchronization and fuzz campaigns.

## Invariant audit

| Test | Claim and plausible violation | Observation and independent comparator | Smallest discriminator |
|---|---|---|---|
| exact_model_and_canonical_vector | Normalization sum/ties and canonical ordering; equal-weight merges can reorder codes | Exact frequencies, code tuples, 28-bit payload length and literal four payload bytes | Counts [8,4,2,2] |
| exhaustive_small_blocks_and_model_invariants | Positive model, total 256, original order; reverse rANS traversal can invert output | Exact byte equality after every complete frame; separate Python decode adds independence | Source [0,1] |
| malformed_boundaries_and_limits | Allocate only within cap, reject wrong model/padding/trailing data; permissive padding or ignored final state can accept malformed input | Exact Error variants for named errors; every truncation must fail; source bytes stay immutable | One Huffman symbol plus a nonzero padding bit |
| sampled_corrupt_inputs_stay_bounded | Corrupt header/payload can panic or exceed output/alphabet limits | Return value checked for length and symbol domain; Rust bounds enforce indexing | Changed declared length with caller cap eight |
| maximum_block_and_long_refill_sequences | Off-by-one cap or refill ordering | Exact full-limit raw/packed recovery, oversize Limit, exact 4096-symbol recovery | Limit+1, or a refill boundary under stale model |

Mutation backstops are these literal expected values and source comparisons.
No mutation-testing campaign is claimed. Parser sampling establishes only the
recorded corpus. Python shares the wire specification, not Rust helpers or its
Huffman mask-based builder. Its arithmetic equations still implement the same
specified recurrence; independent representation does not constitute a proof.
