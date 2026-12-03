# Benchmark decision

Benchmark required. Compare equivalent dense and boundary-event timetable
implementations as the time horizon and event density vary. Report the separate
cost and pruning of the stronger window pass. Exhaustive enumeration establishes
soundness on bounded inputs and cannot substitute for a production search-time
comparison.

| Shape | Workload | Calls per process |
|---|---|---:|
| tiny | Four tasks and six ticks | 8192 |
| dense | 24 fixed blockers and 24 optional probes, 4-tick stride | 1024 |
| sparse | Same task count and roles, 2048-tick stride | 64 |
| windows | 24 overlapping required windows with varied endpoints | 32 |

Time in-process calls including profile creation, allocations, filtering, result
creation and destruction. Exclude process launch, input setup, correctness
oracle and summary output. Use one discarded process per method and workload.
Run each of the six method orders twice with a fresh process for each sample.
Report the median and interquartile range of per-process nanoseconds per call.
Name a timetable winner only when its median paired ratio gives a speedup above
5% and it wins at least 10 of 12 paired blocks. Report the window pass with its
surviving-start count or contradiction. A contradiction count of `-1` represents
an empty required schedule domain. These timings cannot measure solver search,
allocation cost in isolation, scheduling objectives or multi-resource models.
