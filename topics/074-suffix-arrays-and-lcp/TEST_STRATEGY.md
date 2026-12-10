# Test strategy

Materialize suffix bytes and sort complete records for small cases. Compare
all three builders. Independently test uniqueness and order on every replay
corpus by checking adjacent (first byte, rank of tail) pairs. This recurrence
determines order by induction from the empty suffix.

| Invariant | Plausible failure | Discriminating check |
|---|---|---|
| Shorter matching prefix sorts first | Treat the missing doubling rank as a real symbol | Exhaustive ternary strings and `banana` |
| Every byte remains distinct from the sentinel | Reuse zero for the sentinel | Corpus with all 256 byte values plus zero-heavy texts |
| LMS names preserve full-suffix ties until recursion | Treat repeated samples as distinct | Repeated `mmiissiissiippii` |
| Equal runs inherit the correct type | Classify equal adjacent symbols locally | Exhaustive ternary strings and long equal runs |
| Match interval includes each overlapping start once | Use the complete suffix for an upper bound | `ana`, `aaa`, exact whole text and end misses |
| LCP is exact in rank order | Carry the old length without decrement | Direct adjacent prefix tests and exact `banana` LCP |

The native replay compares all 768 pattern intervals with independent
sliding-window offsets on each host. The small model enumerates all 9,841
texts over three symbols through length eight. These bounds are finite.
