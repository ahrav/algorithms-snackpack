# Route correctness

- Scope covers one static directed graph, both search modes and original IDs.
- Contract and failure classes include unreachable pairs, malformed ranks,
  invalid endpoints, zero costs, parallels, ties and sums beyond u32.
- Primary technique is differential testing against an independent oracle.
- Secondary techniques include permutation coverage, boundary examples,
  fault injection and checking returned walks separately.
- Oracle uses repeated relaxation on the original road list. It shares
  neither adjacency, heap, shortcut construction nor reconstruction code.
- Input and bounds cover 729 directed three-vertex maps (absent, zero, one)
  under six orders, 512 deterministic multigraphs of 4 to 14 vertices,
  empty input and fixed regressions. Check every ordered endpoint pair.
- Replay assets are tests/contracts.rs, examples/trip.rs and benches/replay.rs.
  Run cargo test -p topic-096 --all-targets. Native runs also check all
  scheduled trips on each map before sampling.
- A green run establishes agreement on these inputs and exact panic messages.
- Known gaps include allocation failure, concurrent updates and real road
  distributions. No separate skill supplies a correctness verdict.
- Concrete future tests include reusing labels between incompatible maps
  if reusable search state becomes part of the interface.

## Invariant audit

For each row, the observation compares to the independent distance and walk
checks above or the literal expected state named in the row. The mutation
column describes separate local builds rejected by the named tests.

Test and claim | Small discriminating input and observation | Plausible violation and mutation backstop
---|---|---
all_three_vertex_maps, direction | A single one-way arc must work when either endpoint ranks higher | Reverse the upward filter on each side separately
shuffled_multigraphs, additive distance | Two positive edges meeting at a higher vertex require their sum | Use the larger half instead of the sum
nested_witness_and_first_meeting, count and path | The six-junction example has three pairs, two shortcuts and costs 10 then 12 | Admit the current vertex as witness or refuse equality
removed_vertex_cannot_witness_again, active graph | Two tied branches through 1 and 2 need a shortcut through 2 once 1 is gone | Admit every older vertex
original_ids_on_both_halves, ordered IDs and width | Parallel first roads and two maximum costs yield IDs 1,2,3,4 and cost 2^33 | Repeat the left child, retain the first parallel arc or reduce maximum weights to zero
repeated_rank, incomplete_order | Orders [1,1] and [1] on two vertices must panic with the named reason | Drop uniqueness or length check
bad_road, bad_query | Endpoint 2 on two vertices must panic at admission | Admit the upper bound or skip the query check

The first-meeting example also distinguishes stopping at X (12) from
minimizing at H (10). All 13 injected faults failed their targeted tests.
