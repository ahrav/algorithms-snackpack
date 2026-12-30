# 093 Bipartite cardinality matching and vertex covers

Assign as many jobs as possible. Every job can use one eligible slot and
every slot accepts one job. The two sides are disjoint. All pairs have the
same value. The input stays fixed and choices can change during the solve.

## Two repairs

Give A the options X and Y, B only X, C the options Z and W, D only Z,
and both E and F only V. Taking the first free choice gives AX, CZ, EV.
This matching is maximal. Every remaining job needs an occupied slot.

Walk from a job to a slot on an unused edge. Return to a job on the
current assignment. B to X to A to Y ends at a free slot. Move A to Y,
then assign B to X. Internal vertices keep one assignment. Both free
endpoints gain one. The disjoint path D to Z to C to W works in the
same round. Now AY, BX, CW, DZ, EV serve five jobs.

## Two searches

* Single visits each job as a new root. A depth-first search tries one
  option at a time. A search number marks visited jobs within that attempt.
  Adding one job increases the prefix optimum by at most one. Any
  improvement must start there since the old prefix was already optimal.
* [Hopcroft and Karp](https://web.eecs.umich.edu/~pettie/matching/Hopcroft-Karp-bipartite-matching.pdf)
  search from every free job together. Breadth-first search finishes the
  first terminal layer. After the first three pairs, the layers are B/D/F,
  X/Z/V, A/C/E, Y/W. Layered stores distances on jobs, so one transition
  crosses two edges except the last. Follow only increasing layers to the
  shortest terminal depth. Retire used and exhausted jobs for that phase.
  Each row cursor moves forward. Rebuild after taking a maximal set of
  disjoint shortest paths. Early termination can lose the phase bound.

Both use an explicit job stack. On success walk it backward, assigning
the free slot to the last job, then its former slot to the preceding job.

## Check both witnesses

After the final change, search again from every free job. From F reach
V and E. Select all unreached jobs and reached slots, here A, B, C, D, V.
Every edge from a reached job has a reached slot. Unused edges are
traversable and a reached matched job was entered from its own slot.
Thus every edge touches this set, a vertex cover. Every reached slot
is matched or a further improvement exists. Each matched pair contributes
exactly one selected endpoint. See the [NetworkX construction](https://networkx.org/documentation/stable/_modules/networkx/algorithms/bipartite/matching.html#to_vertex_cover).

Check actual input edges, distinct endpoints, every covered edge and equal
sizes. Each disjoint pair requires a distinct cover vertex. Five pairs
prove feasibility and the five-vertex cover rules out six. Substituting E
for V would miss FV despite the same size.

## Cost and choice

Let L count jobs, R slots, n all vertices and m adjacency entries including
duplicates. Here L = 6, R = 5, n = 11, m = 8. Single inspects at most
L times m entries during path searches, here 48. Setup and the cover add
linear work. Layered initializes the vertices and scans each list at most
twice per phase. A complete phase increases the shortest path length.
Discard common edges with an optimum. Alternating paths and cycles remain,
with a disjoint improving path for each missing pair. Once shortest paths
use at least the square root of n vertices, at most that many disjoint
improvements fit. The [bound](https://doi.org/10.1137/0202019) is
O((n + m) sqrt(n)), here scaled by 19 times sqrt(11), about 63.
The scale omits constants. The example takes two productive phases.

Storage beyond the supplied lists is linear. On these 64-bit hosts, four
job arrays and one slot array use eight bytes per entry. Two cover
arrays add one byte per vertex. Here 8 times (4 times 6 plus 5) plus 11
gives 243 requested bytes. Inputs and allocator overhead are separate.

Choose Single for easy first choices or one deep repair. Try Layered when
many jobs try the same busy slots first. At 1,024 jobs with identical
edges, list order reversed the warm winner on both hosts. See the
[results](measurements/README.md) and [protocol](BENCHMARK.md).
Weighted assignment, irrevocable arrivals and general graphs need other
contracts. Return any optimum. IDs outside the slot range or an owner
array too large to represent return None. Available memory must suffice.

## Run from the workspace

```sh
cargo run -p topic-093 --example matching
cargo test -p topic-093
cargo bench -p topic-093 --bench replay -- contested
```

Expect AY BX CW DZ EV and cover A B C D V. The last command checks the
graph and prints counts for both methods and the duplicate control.
