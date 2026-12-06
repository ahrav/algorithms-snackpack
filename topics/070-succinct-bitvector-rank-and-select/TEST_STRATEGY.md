# Test strategy and invariant audit

The Rust oracle enumerates scalar bits without using packed query code.
For each input it checks all prefixes, all valid ordinals, and invalid calls.
The process runner independently derives all measured-workload answers from
its sorted set positions with Python's binary search.

| Invariant | Fault that violates it | Witness |
|---|---|---|
| Prefixes are half-open and include the endpoint | Count the bit at the endpoint or reject the full length | Every small pattern and word/block seam fixtures |
| High padding is outside the bitmap | Expose padding as set bits during select | Dirty tails and invalid ordinal after the last logical one |
| Prefix search bypasses empty blocks | Stop on the first equal prefix | Repeated prefixes before ordinal zero and between runs |
| Sample ordinals are exact and zero-based | Skip the sampled bit when the residual is zero | Dense words, sparse words, and the transition at ordinal 32 |
| The terminal marker closes the last record | Treat it as a payload position | Verify every byte in the running example and reject byte 10 |
