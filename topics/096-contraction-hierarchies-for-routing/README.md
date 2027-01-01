# 096 · Contraction hierarchies for route queries

Use ordinary Dijkstra for a first trip. For repeated trips on a fixed map,
measure whether searching fewer roads pays for building and storing an index.

## Contract

A road is a directed pair of valid vertex IDs and a nonnegative u32 cost.
Its position in the input is its ID. Return any minimum-cost walk in original
road IDs or None for unreachable. A zero-length trip costs zero. Ties may
yield different numbers of roads. Use a fixed map, at most 2^30 vertices,
and a permutation for contraction. Invalid inputs panic. A simple path uses
fewer than 2^30 roads, so its cost is below 2^62. Two shortest segments fit
in u64. Saturation to the reserved maximum discards oversized detours.
Strict improvements prevent parent cycles within either search.

## Build, search and expand

1. Rank the junctions B, C, A, T, X, H from first to last. At B the incoming
   road AB costs 2. The exits BC and BX each cost 3. Direct AX at 5 is an
   equal witness for AX. Add AC at 5 because the remaining graph has no
   equally cheap alternative.
2. At C, combine AC with CH at 4. Keep AH at 9 with both child IDs.
   A witness search may use earlier shortcuts. Restrict all visited vertices
   to higher ranks. Insert each rank's batch after its searches.
3. Search from A along outgoing arcs to higher ranks. From T follow incoming
   arcs backward to higher ranks. X costs 5 plus 7. H costs 9 plus 1.
   Exhaust both searches and minimize over shared vertices. The first common
   settled vertex X loses. An empty half is legal.
4. Follow parents to the meeting point and onward to T. A stack visits
   each shortcut's left child first. AH expands through AC and CH. The final
   sequence AB, BC, CH, HT costs 10. Raising CH to 7 and rebuilding makes
   AX, XT cheapest at 12. Keeping AH at 9 would give a false result.

A contraction replaces every affected segment between remaining vertices
with a witness or a shortcut. A shortcut expands at its stated cost.
Distances therefore stay exact. Replace the lowest internal local rank
minimum on a shortest route. Its replacement uses higher ranks. Removing
cycles if necessary leaves a shortest route with fewer occurrences of that
lowest minimum. Repetition gives a route that rises and then falls in rank.
The searches cover its highest vertex.

## Work and choice

One active predecessor with two exits at B gives two candidate pairs.
One predecessor and one exit at C give one. The builder keeps the cheapest
parallel arc per neighbor and runs one bounded search per predecessor with
exits. A high-degree first vertex can create a quadratic number of pairs.
The original roads, added edges, child links and adjacency capacity persist.

A query pays for fresh arrays, scanned entries, heap pushes and pops, and
output. A binary heap push or pop costs at most logarithmic work in its
current size. Both hierarchy searches here finish and scan labels for all
vertices. In the example they scan four adjacency entries against seven
for Dijkstra, then emit four roads. Returning those roads takes at least
four writes. Saving scans alone does not guarantee lower latency.

Compare extra build time against per-query savings times the number of
trips before the next rebuild. On the weighted 24 by 24 grid, saving
27.60 microseconds per reflected trip on Arm requires about 801 trips
to repay 22.09 milliseconds. Horizontal neighbors favor Dijkstra.
[Measurements](measurements/README.md) include both hosts and ranges.
The vertex-ID order, the separator order and ordinary Dijkstra are the
tested choices. A revisit could test order heuristics, bounded witness
effort, early stopping on each side and path unpacking with reused buffers.

## Run from the workspace

```sh
cargo test -p topic-096 --all-targets
cargo run -p topic-096 --example trip
```

The two implementations report costs 10 and 12 in turn. See the
[experiment](BENCHMARK.md) and [test strategy](TEST_STRATEGY.md).

## Primary sources

- [Geisberger, Sanders, Schultes and Delling, 2008](https://publikationen.bibliothek.kit.edu/1000015090)
  introduce contraction hierarchies for route planning.
- [Geisberger, sections 3.3 and 3.5](https://ae.iti.kit.edu/download/diploma_thesis_geisberger.pdf)
  describes witnesses, upward queries, the proof and path expansion.
