## Test strategy

Scope: Four fixed outer sites plus distinct interior integer pairs in [-900,900] squared. The public incircle and center functions accept any i16 coordinates.

Contract and failure classes: Every face winds counterclockwise and has an empty open disk. The faces use every site, and their unmatched directed edges are the four outer edges. Tied faces stay. build returns Error::Range when any site is out of range, then Error::Duplicate for a repeated site. valid returns false for a wrong mesh or an illegal input.

Primary technique: Exhaustive subsets of a 3 by 3 grid in forward and reverse input order.

Secondary techniques: Hand-derived numeric examples, hand-built wrong meshes, equality of the Direct and Cached meshes, and recorded counts for larger shapes.

Oracle: valid builds rational circumcenters from absolute coordinates and compares scaled squared distances. It then checks site coverage and the directed boundary. It shares no predicate with the builder. Hand-derived values and wrong meshes check center and valid themselves. The larger shapes also use the counts in measurements/counts.txt. This crate produced those counts, so they detect changes in the insertion history. valid supplies the independent check of each larger mesh.

Input/model/schedule domain and bounds: 512 grid subsets, two presentations, three methods and the one permutation seed, 853. The larger shapes are the line and grid of benches/paths.rs at 64 and 512 sites. The line starts at (-200,0). The grids have 8 and 22 columns. The full-width cases use corners of the i16 box, a point next to a corner, and the origin.

Replay assets:

- tests/agreement.rs runs with `cargo test -p topic-085`.
- examples/trace.rs checks six values of the library incircle function.
- benches/paths.rs in check mode builds one shape, runs valid and checks the number of circle tests. It also holds the cloud generator, seeded with 8591.
- measurements/run.py runs that check mode for the line, cloud and grid at 4, 64 and 512 sites and every arm. measurements/native.sh builds the programs and starts it.
- measurements/test_run.py checks run.py, analyze.py and native.sh with stub processes.

What a green run establishes: Every mesh built from the listed inputs satisfies the contract, including those with cocircular ties. Direct and Cached return equal meshes on every grid subset and larger shape. Shuffled repeats its result and matches the recorded removals.

Known gaps and delegated skills: cargo test builds no cloud. Only the check mode of benches/paths.rs covers it. Other permutation seeds, arbitrary hulls, repeated sites with distinct payloads, floating coordinates and constraints are untested.

Concrete tests to add: Vary the permutation seed if the builder exposes it.

## Invariant audit

Each edit in the last column was applied alone to a copy of src/lib.rs. Each compiled and failed the test in its row in a debug build. An edit can also fail other tests.

| Claim and scope | Plausible violation | Observation | Oracle and independence | Comparator | Smallest discriminating case | Mutation backstop |
|---|---|---|---|---|---|---|
| flip_and_dual: signs, centers and the outer flip | Negative denominator or wrong diagonal | Four incircle and seven center results, and the seed faces | Hand calculation | Exact integers and faces | Three sites, listed clockwise | Keep the sign of a clockwise denominator. Negate a counterclockwise one. Start from diagonal AC. Drop the empty-disk check in valid. |
| full_width_coordinates: exact arithmetic for all i16 inputs | Overflow or rounding | Six incircle and two center results | Closed form for a right triangle, in the test comment | Exact integers | Four corners of the i16 box | incircle in i64 with overflow checks. incircle in f64. One center term truncated to i32. |
| rejection_and_invalid_meshes: build errors | Check one side of a limit, only adjacent repeats, or stop at the first repeat | Error value | Documented limits | Exact error | (0,0), (0,0), (901,0) | Accept y above 900. Accept x from -2000 to -901. Check range and repeats in one pass. Check repeats first. Skip the sort. |
| rejection_and_invalid_meshes: valid rejects | Accept an illegal input or a damaged mesh | Boolean | Hand-built faces. The same four faces pass for (900,0). | Exact | (901,0) with its correct mesh | Drop the range check of valid, or its x half, or its y half. Drop the index check. |
| overlapping_faces_fail_the_boundary_check: valid checks the boundary | Accept overlapping faces that pass every per-face check | Boolean for a fan and for an overlapping set | Hand-listed directed edges | Exact | Six cocircular sites with triangles 468, 579, 678 and 894 | Return true for the boundary check alone, and for the boundary and coverage checks together. |
| edge_split: a site on a shared edge | Split only one face | Counts, and all four faces use the new site | Direct incidence count | Exact integers | Midpoint of BD | Keep both directions of a shared cavity edge. |
| ties_keep_the_existing_face: strict circle test | Remove a face whose circle passes through the new site | The face of the first three sites remains | Hand-derived insertion history | Exact index set | Unit square | Use >= in Direct, in Cached, and in both. |
| every_grid_subset: contract, and Direct equals Cached | Wrong topology or different predicates | valid, number of circle tests, and two meshes | Distance certificate for the contract. Equality compares two builders. | Boolean and exact Mesh equality | Unit square | Use >= in Direct or in Cached. Keep both directions of a shared cavity edge. |
| larger_shapes_match_recorded_counts: insertion history and repeatability | Lose or change the permutation | Tests, removals, face count, valid, and a second Shuffled build | valid for the mesh, recorded counts for the history | Exact integers and Mesh equality | 64-site grid, 282 removals sorted and 170 shuffled | Skip the shuffle. Seed it with 854. Change the seed on each call. Skip the sort. |

## Equivalent edits

These single edits kept every test green. Each leaves the result unchanged for every input, because the remaining checks or the coordinate bounds imply it. n is the number of interior sites.

- Skip the coverage check in valid. The other checks make the faces tile the outer quadrilateral. An unused site would lie in some closed face away from its corners. It would then lie strictly inside that face's circle and fail the empty-disk check.
- Skip the repeated-site check in valid. Faces that pass the other checks tile the quadrilateral, and each site touches a face only at a corner. For k distinct interior positions the face angles sum to 2k+2 half turns, so there are 2k+2 faces. A repeated site makes k smaller than n, and the required count 2n+2 fails.
- Skip the face count in valid. The same angle sum gives 2n+2 faces for n distinct sites.
- Skip the repeated-edge check in valid. The empty-disk check puts each face inside one group of k cocircular sites. Following matched edges from any face reaches every side of its group, then the neighboring groups. So each group has connected faces that use all k sites, which takes at least k-2 faces. These minimums sum to 2n+2, so each group has exactly k-2 faces. After the first face, each face then adds one site and two edges. That gives k sides and k-3 chords. The k sides and both directions of the chords fill all 3k-6 directed edges, so none repeats.
- Use < for <= in the area test, or skip that test. center returns None for a zero-area face. In each group of k cocircular sites, the matched distinct edges fix the counterclockwise faces minus the clockwise faces at k-2. These sum to 2n+2, so a clockwise face would raise the total above the required count.
- Compute incircle in wrapping 64-bit arithmetic. The magnitude for four i16 points is at most 65535^4/2, the value for three box corners and a query at the center of their circle. This is below 2^63, so the wrapped result is exact. The same code with overflow checks fails full_width_coordinates, because one term reaches -2*65535^4.
- Compute center in 64-bit arithmetic. Its numerators stay below 2^49 and its denominator below 2^34.
