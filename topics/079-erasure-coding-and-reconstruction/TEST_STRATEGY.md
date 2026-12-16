# Correctness and invariant audit

**Oracle and independence.** The unit suite compares all 65536 byte products
with independent polynomial expansion and long reduction, checks a singular
matrix, checks dimensions and reconstructs the running example. The
integration oracle uses Lagrange interpolation with brute-force inverses. It
shares no matrix-elimination code. Encoding is compared at every position.
Recovery is compared with the original data for every erasure mask of 1+1,
2+2, 2+3, 3+2, 4+2 and 6+3 codes. The 2+2 and 2+3 masks include recovery from
repair shards alone. The 1+254 and 128+127 codes use evaluation points through
254, and 128+127 recovers from its largest tolerated loss.

**Plausible violations and mutation backstop.** The selected rows must stay
independent. Each listed single edit, in a separate copy of src/lib.rs,
compiled and failed the named test.

| Claim and test | Plausible violation | Observation and comparator | Discriminating case |
|---|---|---|---|
| Field products, all_field_products | Reduce by 0x1b | Each product equals polynomial expansion and long reduction | mul(2, 128) is 0x1d |
| Singular rows are rejected, matrix_edges | Continue without a nonzero pivot | invert returns None | Rows [1, 1] and [1, 1] |
| Survivor positions select equations, all_small_erasure_masks_and_independent_encoding | Take generator rows by survivor rank | Recovery equals the original data for every mask | 3+2 with positions 0 and 2 absent |
| Systematic generator, same test | Multiply by the transposed inverse, or invert a pivot with integer division | Each shard equals Lagrange interpolation at its point | The 3+2 one-byte example |
| Zero and empty shards are present, malformed_zero_and_empty | Treat a shard without nonzero bytes as absent | Recovery returns the original shards | Three empty shards |
| Length and count validation, malformed_zero_and_empty and one_plan_serves_repeated_inputs_and_rejects_malformed_ones | Drop the equal-length check or the input-count check | The call returns None | Shards [1], [] and [3]; two shards for a 3+2 code |
| XOR parity value, xor_contract | Start parity from a nonzero mask | Parity equals bytes computed in the test | [5, 200], [7, 31], [9, 64] gives [11, 151] |
| Largest code, largest_codes_use_points_through_254 | Stop the evaluation points at 253 | A 1+254 code stores 255 shards | One data shard |

**Contract and domain.** Both multiplication kernels implement the same
equations, and the contract tests exercise both. All masks up to r erasures
must recover the original, and fewer than k survivors must fail. One prepared
plan serves repeated inputs. The XOR tests compare parity with independently
computed bytes, remove each individual shard and verify exact rebuilding; two
erasures must fail. Empty inputs, empty shards, wrong counts and unequal
lengths have explicit tests for the codec, the plan and the XOR helpers, and
checked dimension overflow has a codec test. Timed processes check
Reed-Solomon kernel agreement and recovery before starting their timer. XOR
processes run those same checks; the contract tests check the XOR routines.

**Replay assets.** `cargo test -p erasure-coding-and-reconstruction` runs the
unit and contract tests. measurements/test_run.py checks runner attempt
retention and the selection rule with stub processes.

**What a green run establishes.** This is bounded evidence for these
dimensions and inputs. It establishes neither hostile-metadata authentication
nor correction of unlocated corruption.
