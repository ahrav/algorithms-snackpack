## Test strategy

Scope: Four fixed outer sites plus distinct interior integer pairs in [-900,900] squared.
Contract and failure classes: Exact empty disks, complete oriented topology, range before duplicate.
Primary technique: Exhaustive subsets of a 3 by 3 grid in forward and reverse input order.
Secondary techniques: Numeric examples, corrupt outputs, deterministic larger shapes.
Oracle: Absolute-coordinate circumcenters, scaled squared distances and directed boundary cancellation.
Input/model/schedule domain and bounds: 512 subsets, two presentations, three methods, one permutation seed.
Replay assets: tests/agreement.rs and measurements/native.sh.
What a green run establishes: All observed outputs satisfy the contract, including cocircular ties.
Known gaps and delegated skills: Arbitrary hulls, repeated sites with distinct payloads, floating coordinates and constraints.
Concrete tests to add: Vary the permutation seed if the builder exposes it.

## Invariant audit

| Claim and scope | Plausible violation | Observation | Oracle and independence | Comparator | Smallest discriminating case | Mutation backstop |
|---|---|---|---|---|---|---|
| flip_and_dual | wrong winding | sign and both rational centers | hand calculation | exact integers | four sites | illegal AC rejected |
| rejection_and_invalid_meshes | accept duplicates or damaged adjacency | error or boolean | specified limits and planted faces | exact | two repeats or two faces | reversed and repeated triangles |
| edge_split | only split one face | all four triangles use the inserted point | direct incidence count | exact indices | midpoint of BD | one missing half fails |
| every_grid_subset | leave internal cavity edges | valid topology and empty disks | distance certificate independent of both predicates | equality on distances allowed | center and grid square | a zero-area face fails the positive area test |
