# Correctness and invariant audit

The unit suite compares all 65536 byte products with independent polynomial
expansion and long reduction, checks a singular matrix, checks dimensions and
reconstructs the running example. The integration oracle uses Lagrange
interpolation with brute-force inverses. It shares no matrix-elimination code.
Encoding is compared at every position. Recovery is compared with the original
data for every erasure mask of 1+1, 3+2, 4+2 and 6+3 codes.

The selected rows must stay independent. Replacing top rows with identity
without normalization, using integer division for inverses or mapping survivor
positions incorrectly can violate the mask checks. Rejecting zero as missing
fails the zero-shard test. Dropping length validation fails the malformed
available-shard test. Reusing a singular inverse fails its unit check.

Both multiplication kernels implement the same equations. All masks up to r
erasures must recover the original, and fewer than k survivors must fail.
The XOR test removes each individual shard and verifies exact rebuilding;
two erasures must fail. Empty shards, wrong counts, checked dimension overflow
and unequal lengths have explicit tests. Timed processes check kernel
agreement and recovery before starting their timer.
measurements/test_run.py checks runner attempt retention with stub processes.

This is bounded evidence for these dimensions and inputs. It establishes
neither hostile-metadata authentication nor correction of unlocated corruption.
