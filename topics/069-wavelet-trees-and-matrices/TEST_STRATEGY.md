# Test strategy and invariant audit

| Invariant | Defect the check can detect |
|---|---|
| Endpoint rank counts bits strictly before the endpoint | Treating a right boundary as inclusive changes counts at the last element. |
| Exact 64-bit endpoints use the directory sentinel | Reading a word after the last complete word causes an out-of-bounds access. |
| Stable routing maps both endpoints with the same branch | Remapping one endpoint in a different partition adds or drops occurrences. |
| The matrix one branch includes the level's zero offset | Omitting the offset sends queries into another value group. |
| Quantile rank is local to the active branch | Carrying the old rank to the one branch returns the wrong value. |
| Threshold and position upper bounds are exclusive | Counting equal threshold values changes frequency in duplicate-heavy windows. |
| Empty branches and degenerate alphabets finish correctly | Descending through an empty child or constructing a level for width zero can panic. |

Compare both layouts independently with direct Rust sort and scans across all
364 ternary sequences through length five, including invalid quantile ranks
and value bounds. Exercise separate edge cases for word boundaries, one-symbol
and empty inputs, unused codes, invalid positions, and 32-bit code width.
Each measurement process also checks first and final timed answers outside the
timer. Python checks each returned answer with an independent sorted slice,
prefix count, or value band scan.
