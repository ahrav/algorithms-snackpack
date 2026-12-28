benchmark_required: true

# Decide between two complete flow solvers

Measure time to return and release a maximum flow, every edge's flow and
the reachable source side. Compare Edmonds-Karp (EK) with Dinic. Expect
shared searches to help when many shortest routes coexist. Both solvers
build the same adjacency lists. The independent cut enumerator checks
small graphs and returns only a value. It cannot deliver the required flow.

## Fixed experiment

Use the twelve deterministic graphs in `benches/replay.rs`.

- repair requires cancellation. ordered swaps two edges. closed removes
  the alternative by setting its capacity to zero.
- two, eight and wide have 2, 8 and 256 independent two-edge routes.
- sparse and dense connect two 96-vertex layers with three cyclic neighbors
  or all neighbors. skew raises every eighth terminal link from 1 to 96
  in dense. Internal capacities stay at one.
- chain has 4,096 edges of capacity 17. early and late place the only
  sink edge before or after 1,024 dead ends.

Each fresh child builds one resident input outside timing. Time the first
solve separately. Warm up twice more and time three solves together.
Divide by three for the warm observation. Every solve includes allocation,
initialization, searches, updates, output and drop. Exclude process start,
input construction, printing and verification. First use leaves operating
system and processor caches uncontrolled. The warm runs reuse the allocator,
with fresh logical state. Assume negligible interference across child exits.
Keep the same CPU affinity, compiler flags and executable per machine.

Use nine blocks per graph per host. In each of three groups, randomly
permute EK, Dinic and an identical EK copy. Rotate through all positions
in random order. Shuffle graph order each round with Python seed 92.
Assign one fresh process per label and block, 324 per host. A process
supplies both boundaries. Pair labels by block. Repeated calls within a
process are subsamples. Use one build per machine. Report the median and
range across nine processes per label, graph and boundary.

Choose a solver when it takes at least 5% less time in at least eight of
nine matched blocks against each opposing label. If either EK copy beats
the other by that rule, report a split and withhold selection. Otherwise
report unresolved when neither solver qualifies. Stop at the fixed schedule.
Record a failure or 60-second timeout, stop and withhold that host's timing
decisions. Reject incomplete or reordered input. No outlier removal.
This is a descriptive screen for 48 cells, without a variance pilot,
confidence claims, multiplicity inference or calibrated false-positive rate.
The identical labels check the process and analysis path.

Run tests and certificate checks before timing. Record neighbor probes,
path reversals, searches and buffer requests in a separate execution.
Archive optimized disassembly. Conclusions cover these inputs on these
machines. Elapsed time and probe counts cannot identify cache miss rates.
