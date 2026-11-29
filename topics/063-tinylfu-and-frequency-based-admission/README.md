# TinyLFU and frequency-based cache admission

A cache miss must get the value. A cache admission policy decides whether to
retain it. On `A A B B C A` with two slots, LRU proposes `A` when `C`
arrives. Always-admit LRU evicts it. The aged frequency gate counts the
request for `C` and keeps `A` because 1 is below 2.

This serial model stores equal-size keys and starts empty. A hit reports prior
residency. Every request updates the optional sketch once before the admission
decision. Four fixed power-of-two rows use byte counters capped at 15. The
minimum of a key's four counters is its estimate. The aged modes floor-halve
every counter after each fixed period of requests. A tie retains a full main
cache's victim. Any miss can fill available space. This model uses byte
counters and drops the paper's Bloom-filter doorkeeper to expose the effect of
aging directly.

| Policy | Entry rule and resident policy |
| --- | --- |
| LRU | Admit every miss and replace the oldest resident when full |
| Tiny | Apply the strict frequency gate to that same LRU victim |
| Unaged | Apply the same gate with counters that never age |
| Window | Admit to an LRU window, then gate its outgoing key against the oldest main probation key |

Window reserves `max(1, capacity / 8)` entries for immediate reuse. A
probation hit promotes to protected when that segment exists. Protected
overflow demotes its oldest entry. Protected leaves at least one main slot
available to probation. This fixed split illustrates the original composite
policy. It has no adaptive window sizing.

With `d` rows, `w` counters per row and reset period `R`, observation
updates `d` counters, the contest reads `2d`, and full resets add
`d*w/R` counter visits per request on average. For the witness with four
rows, width 64 and period 32, that is four update slots, eight estimate reads
on a contest and eight reset visits per request on average. Queues use
linear lookup and rearrangement. They allocate at construction only.

```sh
cargo test -p tinylfu-and-frequency-based-admission
cargo run -p tinylfu-and-frequency-based-admission --example witness
bash topics/063-tinylfu-and-frequency-based-admission/benches/run-linux.sh /tmp/tinylfu-results
```

The witness prints `MHMHMMMH` (LRU), `MHMHMHMM` (Tiny), and
`MHMHMHMH` (Window). The aged counts are `1` and `0`.

Test always-admit LRU for active sets that fit, the aged gate for scans and
changing hot sets, and the window for short repeated bursts. Use per-phase
misses plus CPU and the cost of misses to make the choice. The experiment
covers this queue implementation and synthetic equal-size workloads.
Production comparison needs representative ordered traces, real payload
accounting, and miss-latency measurements.

Sources: [TinyLFU paper](https://arxiv.org/html/1512.00727),
[Count-Min Sketch paper](https://people.cs.umass.edu/~mcgregor/711S12/countmin.pdf),
and [Caffeine 3.2.3 sketch source](https://raw.githubusercontent.com/ben-manes/caffeine/v3.2.3/caffeine/src/main/java/com/github/benmanes/caffeine/cache/FrequencySketch.java).
