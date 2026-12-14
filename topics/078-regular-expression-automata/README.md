# 078 Regular expression automata and bounded matching

Return every accepted prefix of one byte record as an increasing vector of
exclusive end offsets. Zero is valid. Test full membership by checking whether
the last end equals the record length. Start each record at zero, even when
reusing an engine. Dot accepts all 256 bytes.

## One program, two observable results

For `(a|aa)a*` on `aa`, both alternatives can finish at offset two.
The short alternative can also finish at one. The capture from the first
successful alternative is `0..1`. Reversing the alternatives selects `0..2`.
The endpoint vector stays `[1, 2]`. The separate full-record capture function
replays these two alternatives in order.

A Thompson nondeterministic finite automaton (NFA) keeps the instructions
reachable after each input prefix. Take the epsilon closure by following
splits that consume zero bytes. Mark each visited instruction before expanding
it to terminate cycles. Keep only byte and accept instructions ready.

| Bytes consumed | Ready instruction numbers | Meaning |
|---|---|---|
| Empty | 4, 5 | Begin the long or short alternative |
| a | 0, 2, 3 | Accept, read a tail byte or finish the long alternative |
| aa | 0, 2 | Accept or continue the tail |

Each step follows exactly the byte edges matching the next input, then expands
the splits again. Each reachable instruction at a given offset has the same
possible continuations regardless of the path used to get there. That
justifies merging for endpoint enumeration. Captures require priority and
boundary information. Backreferences can change future acceptance.

## Four implementations

- Direct follows the splits at each boundary, using bit sets in a machine word.
- Table precomputes each instruction's closure and unions the needed entries.
  Closure distributes over union because every reachable path has a starting
  instruction in one of the input sets.
- Small and Large cache deterministic finite automaton (DFA) transitions by
  ready set and byte. Each engine fixes the program. Compare the complete
  key after indexing. A miss computes the exact Direct step and replaces
  one slot. The active set and successor live by value. Eviction affects
  reuse only. Small has 8 entries and Large has 512.

For m instructions and n bytes, initial closure visits at most m instructions.
Each byte tests at most m instructions and visits at most m more in closure.
The example has m = 7 and n = 2, so at most 21 closure visits and 14 tests.
It needs four actual tests. Table builds at most m squared visits (49 here).
Each hit avoids the dynamic tests and closure. The number of possible subsets
is bounded by 2 to the power m (128 here). This example visits three. An
entry costs 24 bytes on both hosts, so the caches add 192 or 12,288 bytes.
Every plan reserves n + 1 result words (three here).

## Replay and selection

From the workspace root, run

```sh
cargo test -p regular-expression-automata
cargo run -p regular-expression-automata --example trace
bash topics/078-regular-expression-automata/measurements/replay.sh result078
```

Expect two misses then two hits, endpoints 1 and 2 both times and distinct
capture spans. Choose Direct for a first two-byte scan. On the tested 4096-byte
binary record, Large won the fourth-from-end scan and Table won the tenth.
See [all selections](measurements/README.md), the [design](BENCHMARK.md)
and [test audit](TEST_STRATEGY.md). Five fixed programs fit in one word.
General parsing, Unicode, unanchored search and general capture histories
remain outside the experiment.

## Sources

[Cox on Thompson matching and lazy transitions](https://swtch.com/~rsc/regexp/regexp1.html)
and [ordered capture tracking](https://swtch.com/~rsc/regexp/regexp2.html)
explain the algorithms. See [RE2's DFA budget](https://github.com/google/re2/blob/main/re2/dfa.cc)
and [NFA capture paths](https://github.com/google/re2/blob/main/re2/nfa.cc)
for production designs. [Bringmann, Grønlund and Larsen](https://people.csail.mit.edu/virgi/6.s078/papers/regexp2.pdf)
study membership complexity as both expression size and input length vary.
