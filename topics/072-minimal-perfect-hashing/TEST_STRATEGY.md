# Test strategy and invariant audit

The Rust tests compare the lookup value with an independent ordered map.
The replay builds an independent Python dictionary from fixture rows and
compares individual answers outside the timer.

| Invariant | Defect the test detects |
|---|---|
| Each member consumes one distinct slot in the dense range. | Rank includes the pivot itself, or a split selects the wrong child base. |
| A valid candidate slot still needs full-key equality. | A miss returns the payload of a different key. |
| Every placement is in range and unique before publication. | A colliding or out-of-range slot overwrites data. |
| Duplicate canonical inputs fail, even with different payloads. | Arbitrary last-writer-wins behavior hides a duplicate. |
| Empty input and a one-key set have valid exact behavior. | Zero-slot arithmetic or confusion between payload and empty sentinel. |
| A blocked peel or exhausted seed limit terminates. | The builder accepts a residual core or keeps searching beyond its budget. |

The member permutation check covers construction sizes on both sides of the
bucket and rank-word boundaries and checks keys and payloads across their
full unsigned width. The benchmark separately rejects an incorrect full
payload or any unexpected hit in each measured query batch.
