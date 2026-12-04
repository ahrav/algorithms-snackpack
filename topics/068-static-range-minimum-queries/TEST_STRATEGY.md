# Test strategy and invariant audit

The oracle finds the minimum value first and then searches independently for
its first occurrence. Compare the position from every candidate for every
possible pair of bounds in each small array, including invalid pairs.

| Invariant | Defect the case detects |
|---|---|
| Equal values choose the lowest index | Replacing on equality yields an index on the right. |
| Sparse windows cover both ends | An incorrect right anchor drops a valid last item. |
| Block edges and middle cover the query exactly | An off-by-one admits an outside minimum or misses a block winner. |
| Shape IDs preserve first minima and terminal length | Popping on equality or ignoring trace length aliases distinct answers. |
| Shape reuse ignores numeric magnitudes | Same-shape blocks get separate copies if values enter the key. |

Exhaust all 6,561 ternary length-eight arrays. For cross-block cases use
fixed tests and seeded arrays with 18 through 77 elements. Cover zero, singleton,
partial tails, integer extremes, and sorted plateaus. A workload process also
compares every timed candidate answer with the oracle outside the timer.
