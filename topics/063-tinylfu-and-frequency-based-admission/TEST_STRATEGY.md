# Test strategy

The Rust integration tests isolate admission, collision and saturation, the
reset boundary, immediate window reuse, and protected demotion. The Python
oracle uses sparse counter cells and timestamped resident records. It shares
the specified hash and policy contract and uses different data structures and
control flow. It checks the per-request outcomes on 64 generated traces and
all seven timing traces before their results enter the summary.

| Invariant | Counterexample the test detects |
| --- | --- |
| A rejected miss contributes to future frequency | Observe hits only |
| Ties preserve the resident | Replace on greater or equal |
| Observe, reset, then compare on the boundary request | Compare before reset |
| Counter updates saturate | Wrap a counter on the sixteenth update |
| Window misses enter the window at once | Gate the incoming key directly against the main cache |
| Protected overflow demotes the oldest protected entry | Discard the demoted entry or choose a different demotion order |

Generated inputs include widths as small as one, high collision rates, reset
periods as low as one, and minimum window and main capacity. The oracle and
longer traces bound empirical agreement. They do not prove every possible
trace.
