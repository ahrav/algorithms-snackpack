# Benchmark decision

Benchmark required. Compare a strict-leftmost scan, full sparse table, block
winners with scanned edges, and block winners with shared Cartesian-shape tables.
The fixed block length is eight. All four return a position.

| Workload | Values | Queries per build | Width | Value alphabet | Episodes per process |
|---|---:|---:|---:|---:|---:|
| tiny | 32 | 8 | 8 | 4 | 4096 |
| narrow | 32768 | 16384 | 4 | 1073741824 | 16 |
| few-wide | 32768 | 8 | 8192 | 1073741824 | 16 |
| many-wide | 32768 | 4096 | 8192 | 1073741824 | 8 |
| ties-wide | 32768 | 4096 | 8192 | 4 | 8 |
| equal-wide | 32768 | 4096 | 8192 | 1 | 8 |
| larger | 262147 | 4096 | 512 | 1073741824 | 4 |

Use deterministic input and query starts, pin one allowed CPU per host, and
compile at optimization level 3 with the native target. Discard the first
four-process block per workload. Each process runs one candidate and warms one
build and batch before measurement. The measured blocks use four cyclic orders
and their reversals, eight fresh processes per candidate and workload. Each
candidate occupies each order position twice. Stop at eight blocks.

The snapshot metric includes construction, the fixed batch with checksum,
teardown, and timer overhead. Also report build and query portions, and the
same batch repeated against a retained index after those episodes. Input and
query generation, the oracle, binary startup, and output printing run outside
the timed regions. A second verification checks every answer. Report warm
medians and min/max across processes. Select a winner only when the median
leader beats every peer by at least 5% in every paired block. This margin rule
is descriptive and applies to the declared host and workload.

Record heap capacity, retained shape count, comparison bounds, and linked
assembly. The benchmark makes workload-level observations. Instruction,
branch, and cache-event attribution would require separate candidate-scoped
counter collection. Cold builds after file I/O and online updates are outside
the workload.
