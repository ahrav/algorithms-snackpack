# Cumulative resource scheduling, timetables, and edge finding

Given an integer start range for each task, rule out starts that would exceed
one shared resource's capacity. A task occupies `[start, start + duration)`
with fixed positive duration and demand. A required task consumes capacity in
every schedule. An optional task consumes it only if present.

The intersection of all placements is the compulsory part
`[latest_start, earliest_start + duration)`, empty when the left endpoint
reaches the right. Dense and sweep timetable methods build the same compulsory
profile. Dense takes one prefix-sum step per tick. Sweep sorts two boundary
events per nonempty part and emits constant-load spans. Self-load correction
splits spans around a task's own compulsory part, including merged spans whose
net load stays constant at that part's boundaries.

The window pass starts with the compulsory area in each window. It adds the
remaining area of required tasks whose whole allowed execution fits within
that window. Required work above capacity times window length proves overload.
To test possible placements, remove the candidate's existing contribution,
then bound its overlap with the window by the remaining capacity. If its
minimum violating overlap is `k`, range `[a + k - duration, b - k]` is
forbidden for window `[a, b)`, provided `k` fits both intervals.

The direct pass uses the timetable edge-finding energy split and scans windows
with boundaries from required tasks that have free work. Production solvers
can also account for partially forced free work and update bounds repeatedly.
This implementation uses one snapshot, preserves holes, and reports absence
when an optional task has no surviving starts. The fully absent domain is empty.
The caller must search for a feasible schedule when necessary bounds survive.

Let `n` be task count, `H` be the last possible finish measured from zero,
`S` be the number of nonzero profile spans, and `W` be the number of windows.
Construction costs `O(H + n)` for dense or `O(n log n)` for sweep. All methods
scan up to `n S` task/span pairs. Windows add `O(W(n + S))` work, with
`W <= n²` and `S < 2n` for nonempty inputs. All methods sort candidate
exclusions before returning ranges. The bounded dense baseline accepts horizons
up to one million ticks. Use sweep for larger horizons.

Start with a timetable for cheap compulsory-load checks. Add window reasoning
when tasks must share a tight window despite wide individual bounds. For small
schedules, enumerate complete start and presence assignments to get an
independent exact answer.

```sh
cargo test -p cumulative-scheduling
cargo run -p cumulative-scheduling --example schedule
python3 topics/067-cumulative-resource-scheduling-and-edge-finding/bench.py > /tmp/topic-067.csv
python3 topics/067-cumulative-resource-scheduling-and-edge-finding/bench.py --report /tmp/topic-067.csv
```

The example keeps five starts under timetable filtering and one under the
window pass. See [the measurement record](measurements/README.md).

## Primary sources

- [Vilím, Timetable Edge Finding Filtering Algorithm for Discrete Cumulative Resources](https://vilim.eu/petr/cpaior2011.pdf)
- [Schutt, Feydy and Stuckey, Explaining Time-Table-Edge-Finding Propagation](https://arxiv.org/abs/1208.3015)
- [Mercier and Van Hentenryck, Edge Finding for Cumulative Scheduling](https://pubsonline.informs.org/doi/10.1287/ijoc.1070.0226)
