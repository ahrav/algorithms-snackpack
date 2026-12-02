# Benchmark decision

Benchmark required. Compare three implementations of the same completed
join-count query as update density and repetition change. See the workload
specification in `benches/replay.rs`; each workload has 64 batches.

| Workload | Key slots | Records per batch | Nonzero keys per batch |
|---|---:|---:|---:|
| Tiny | 8 | 6 | 6 |
| Sparse | 32,768 | 12 | 12 |
| Dense | 32,768 | 32,768 | 32,768 |
| Skew | 32,768 | 1,024 | 16 |
| Cancel | 32,768 | 4,096 | 1 |

One process is one sample. Each process builds the fixture and warms its own
candidate once. A timed fresh setup clones and scans the input counts and
reserves scratch for the sort candidate only. A second timer covers all
64 updates and their answer writes. Dropping state and serializing answers
happen outside both timers. Replay uses prebuilt inputs, one count buffer,
one fixed answer array and, for sorting, one reserved batch buffer. Stable
scratch capacity covers all timed batches. The runner pins one allowed CPU,
checks every answer against an independent Python snapshot model and uses
all six candidate orders once per workload after one discarded process block.

The median replay time is the selection metric. A unique winner must be at
least 5% faster than each alternative by median and in at least five of six
paired blocks per alternative. Report min/median/max and unresolved outcomes.
End the campaign after these blocks. Setup times are descriptive. Retain
native assembly and operation counts. The claim concerns this count query,
in-memory inputs and the observed hosts. Allocation and instruction effects
beyond the named buffers and inspected assembly require separate evidence.
