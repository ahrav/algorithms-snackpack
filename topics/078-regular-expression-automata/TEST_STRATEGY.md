# Test strategy

**Scope and contract.** Five fixed byte programs, four plans, exclusive ordered
prefix ends, independent records and ordered full-match group replay for the
two choice orders. Compilation selects a fixed program. Empty input, arbitrary
bytes, cache collisions and late failure are ordinary cases.

**Primary technique and oracle.** Compare exact vectors against the language
definition. A choice followed by a star accepts every nonempty all-a prefix.
The nullable star adds zero. A repeated choice followed by b accepts exactly
through the first b after the initial run of a bytes, if present. The remaining
programs inspect a fixed byte before each end. These checks use neither the
instruction graph nor closure. Exhaust all 8191 binary records of length 0
through 12 per plan and program, reusing the engine. This yields 163820
record comparisons. Also verify the profiled and timed paths on every workload.

**Secondary techniques and replay assets.** Run the integration tests and trace
from the README. Use the following fixed regression witnesses. Each listed
single edit in a separate copy compiled and failed its named assertion.

| Claim and test | Plausible violation and mutation | Observation and independent comparator |
|---|---|---|
| Initial and final closure, initial_and_final_closure | Emit 1 instead of 0 for the initial accept | Empty input on the nullable cycle has literal ends [0]. Late success emits [5] on aaaab and late failure emits nothing. |
| Priority, exact_priority | Invert long_first | On aa, literal ranges 0..1 and 0..2 distinguish the orders. On a the long branch must yield to the short one. |
| Reuse, repeated_cache_and_record_reset | Set the accept bit on every reset | On aa the first vector must be [1,2] with two misses and four tests. Repetition must hit twice with zero tests. Empty input then rejects. |
| Collision safety, collisions_and_arbitrary_bytes | Compare state alone on a cache hit | Enumerate all leading bytes followed by 0, 255, 7 twice in eight slots. Only a yields [4]. Check capacity before and after. |
| Model agreement, every_short_record | Use raw destinations in place of singleton closure | Choice on a must yield [1] after a split. Compare the full vector after each record. |

**What a green run establishes.** Exact agreement on this finite domain and
the listed workloads. No claim about an arbitrary compiler, general group
disambiguation, multibyte offsets or concurrent access.

**Known gaps and delegated skills.** No external verifier. Add generated
programs with an independent syntax-tree interpreter and ordered capture
histories before generalizing. Add word-boundary and record-split tests
before enabling streamed or context-dependent matching.
