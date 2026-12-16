# Test strategy and invariant audit

**Oracle and independence.** A recursive enumerator computes the minimum cost
of every parse. It compares each candidate copy with a periodic source
pattern, `s[i+k] == s[start + k mod d]`, and shares no code with the encoder's
match extension. All 9841 ternary strings of length 0..=8 pass through it.
A table form of the same recurrence equals the enumerator on those strings and
gives the minimum cost of longer blocks. The decoder cases are hand-written
streams with expected bytes or the expected error string. Encoder limit cases
compare whole streams with tokens written in the test.

**Plausible violations and mutation backstop.** Each listed single edit, in a
separate copy of src/lib.rs, compiled and failed the named test. The first
twelve edits pass the four test groups of the measured commit 56897be.

| Claim and test | Plausible violation | Observation and comparator | Discriminating case |
|---|---|---|---|
| A copy distance stays inside the window, malformed_and_exact_boundaries | Accept a distance above 64 | decode returns `invalid copy` | 65 literals, then distance 65 |
| A copy distance stays inside the decoded prefix, same test | Reject only an empty prefix | decode returns `invalid copy` | One literal, then distance 2 |
| The distance is two bytes, same test | Read the low byte only | decode returns `invalid copy` | Distance bytes 1, 1 after one literal |
| Each failure class has its own error, same test | Report a truncated copy as a truncated literal | decode returns `truncated copy` | Stream `[1]` |
| The nearest longest match is kept, running_example_and_overlap | Keep the farthest longest match | The stream equals the README tokens | `aaabaaaaaa` ends with Copy(1,3) |
| Distance 64 is searched, encoder_window_and_length_limits | Stop the full-window search at 63, or the chain at 63 | The stream ends with Copy(64,3) | 1,2,3, 61 distinct bytes, 1,2,3 |
| Lazy defers for a gain above one byte, lazy_defers_for_a_gain_above_one_byte | Defer for a one-byte gain | The stream ends with Copy(9,3) and two literals | `abcXbcdeYabcde` |
| Chain4 examines four entries, search_counters_and_chain_limits | Examine five | The stream ends with Copy(4,3) and a literal; 14 probes | `abcdabc1abc2abc3abc4abcd` |
| Chain4 checks bytes after a bucket hit, same test | Trust the bucket | Six literals, one probe, two comparisons | `[7,0,251,7,1,0]` |
| Counters count search work, same test | Drop the probe count or the comparison count | Counts equal the 32-byte run rows of results.csv | 32 bytes of `a` |
| Distance 65 is expired, encoder_window_and_length_limits and seeded_long_and_window_expiry | Search through distance 65 | The stream ends with three literals; every stream decodes | 1,2,3, 62 distinct bytes, 1,2,3 |
| A copy holds at most 32 bytes, same tests | Extend to 33 | The stream is one literal, Copy(1,32) and one literal | 34 bytes of `a` |
| Optimal searches the whole window, seeded_long_and_window_expiry | Search distances through 8 | Optimal size equals the table oracle | Seeded blocks of 31 to 512 bytes |
| Optimal emits its parse, running_example_and_overlap and seeded_long_and_window_expiry | Emit an empty stream above 8 bytes | Every optimal stream decodes to the input | The ten-byte example |

One edit keeps every test green: optimal relaxing only the longest length at
each distance. The minimum suffix cost never rises toward the block start, so
the longest copy at a position costs at most as much as a shorter one. That
edit keeps every cost and can move a tie. The tests therefore pin optimal cost
and leave optimal tie placement to the running example.

**Contract and domain.** Every encoder round-trips on all ternary strings
through length eight and on seeded blocks of 1 to 512 bytes over alphabets of
1, 2, 7 and 256 symbols. Every size respects the oracle lower bound and
optimal equals it. Seeded blocks also bound the counters: greedy within nW
probes and 3nW comparisons, chain4 within 4n probes and 12n comparisons,
optimal within nW probes and nWL comparisons. The decoder cases cover
truncation, unknown tags, distance 0, distance past the prefix, distance past
the window, the high distance byte, lengths 2 and 33, and exact output caps.
Distance 64 and length 32 decode. Empty output is legal.

**Replay assets.** `cargo test -p topic-080-lempel-ziv` runs the seven
contract groups. measurements/test_run.py checks the runner's attempt
retention, record validation and schedule, and replay.sh's output directory,
with stub processes.

**What a green run establishes.** These checks are finite evidence for
resident block semantics. Every native process also emits its full input and
stream for independent Python reconstruction, and the runner checks 32-byte
optimal costs independently. Caller memory and CPU budgets and allocator
behavior are described in README.
