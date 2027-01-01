benchmark_required: true

# Which route index pays for its construction?

Compare time to return original road IDs and cost on one unchanged directed
map. D runs target Dijkstra. ID contracts in vertex order. Sep contracts each
side before the middle row or column, and the hub last on the star. Each
index exhausts both upward searches and scans the distance arrays. The
Bellman-Ford oracle checks every planned query separately before assignment.

The runner generates bidirectional grids of side 4, 12 and 24, a 512-vertex
line and a 48-vertex star. Directions have independent deterministic costs
from 1 through 9, except the unit grid. Use 32 reflected endpoint pairs
(start index 37j+3 modulo n), horizontal neighbors for near, and leaf pairs
for the star. Reflected endpoints include short trips. Source generation,
process startup, oracle and printing are outside both clocks.

- First use includes order, adjacency, witness searches, one full query,
  consuming the result, and frees. Record build as a separate split. No
  warmup. Allocator and OS pages may already be resident.
- Rebuild and warm up one 32-query batch. Time 32 batches, or 256 for at
  most 48 vertices. Include fresh labels, heap operations, meeting scan,
  path materialization, consumption and per-query drops. Exclude index drop.
- One process per arm per block, one build per host. Use six paired blocks,
  all permutations shuffled with seed 96. Pin to first allowed CPU. Treat
  blocks as repetitions and inner trips as subsamples. New processes reset
  program state. Cache, frequency and neighbor effects may persist.
- Compare median paired ratios in each host, workload and phase. Select an
  arm only if it beats each rival in at least five blocks and each median
  ratio is at most 0.95. Otherwise report unresolved. Show min, median and
  max. Repeat the 12 by 12 reflected case with identical D and Copy labels,
  three orders each. Flag any control crossing the decision threshold.
- Fixed descriptive screen over 32 decisions plus four controls. No pilot,
  population intervals, tail estimates, null calibration or familywise
  confidence claim. Retain every attempt. Abort on failure, mismatch or
  60-second process timeout. Make no selection from partial blocks.
- Report candidate pairs, shortcut count, reserved buffer bytes, scanned
  adjacency entries and emitted roads. Inspect the linked assembly. Count
  calls to malloc, calloc and realloc in a separate Linux image. Difference
  two otherwise matched invocations with zero and one additional batch on
  the large weighted grid. Exclude allocator internals, dynamic library
  calls and peak memory from those counts. Collect no cycle attribution.
