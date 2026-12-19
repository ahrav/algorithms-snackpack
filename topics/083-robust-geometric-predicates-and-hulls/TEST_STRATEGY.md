# Verification

Scope and failure classes cover signed 32-bit Cartesian triples, exact
sign, corner identity, order and multiplicity. Primary technique is
exhaustive small-domain comparison. Secondary checks include direct
fixtures, permutations and duplicated inputs. Run the integration suite
and example in the guide. Native verification also checks each data set
before measurement. Green runs establish agreement on those finite sets.
Floating inputs and all-edge output remain outside the contract. A future
test could exhaust small translations at each signed limit.

## Invariant audit

| Claim and test | Plausible violation | Independent observation and comparator | Small discriminating input |
|---|---|---|---|
| endpoints_duplicates_and_order | Join both chains with repeated endpoints | Compare the complete vector with literal corners | Two ends with repeated and intermediate vertical points |
| unit_turn_survives_cancellation | Accept a rounded tie as zero | Known +1, reversed -1, repeated zero and literal vertices | Origin, (2^27,2^27-1), (2^27+1,2^27) |
| full_width_turns | Subtract before widening or use signed 64-bit products | Compare exact ordering to six unshifted products over 25^3 triples and to literal box corners | Three extreme box corners |
| all_grid_subsets_match_walk | Pop once or preserve straight middle points | Compare ordered vectors for every 3 by 3 grid subset and its reversed doubled list against a farthest-end supporting-edge walk | Three straight points or two consecutive pops |

The trace executes the rounded-zero mutant and checks the missing vertex.
The boundary walk shares the area reference, so the literal sign and corner
checks also cover a shared arithmetic failure. Neither sorting both answers
nor comparing only their lengths would check the output contract.
