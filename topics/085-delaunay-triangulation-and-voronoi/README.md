# 085 Delaunay triangulations and Voronoi diagrams

Two nearest-site regions can share a boundary of positive length or meet
at just one point. A triangle mesh can distinguish these cases if every
face has an empty open circumdisk.

## One edge

Take A=(-3,0), B=(0,-2), C=(3,0) and D=(0,2). The circle through ABC
has center (0,5/4) and squared radius 169/16. D is only 9/16 away in
squared distance. Replace AC with BD. The new centers are (-5/6,0) and
(5/6,0). Their segment is the common Voronoi boundary of B and D.
An outer edge contributes an outward ray. When the centers coincide,
the diagonal contributes only a point. Report every tied pair there
if point contact qualifies.

For a counterclockwise triangle a positive incircle sign means inside.
Reverse the interpretation for clockwise input. Keep ties. Reject flat
faces. The sign follows from lifting each site to height x²+y². The
circle becomes a plane section and a site inside lies below the plane.
Flipping a strictly illegal diagonal in a convex quadrilateral lowers
the lifted surface. Recheck affected edges. Local convexity across all
edges of a complete triangulation gives convexity on every line through
the hull, so every face plane supports the sites from below.

## Implementation and costs

Four real outer sites scale the example by 1000. Supply distinct i16
interior pairs in [-900,900]². The range check precedes duplicate
rejection. All returned indices address the outer sites in ABCD order
followed by the original input. These anchors affect the answer.
Arbitrary hulls, constrained edges, floating inputs and full Voronoi
cell clipping need other implementations.

The builder flips AC first. Each insertion removes every face with
the new site strictly inside its circle. Opposite directed edges cancel.
Connect each remaining boundary edge to the new site. Inserting on a
shared edge removes both adjacent faces. Ties may produce different valid
triangulations. The independent checker constructs rational centers and
checks all distances, site coverage, positive orientation and the directed
boundary. Use the public center function to recover dual vertices.

Direct translates each triangle to the new site. Cached stores the
coefficients of its circle relative to its first vertex. Shuffle uses
the same coefficients after permuting the sorted insertion order. The
permutation is fixed and reproducible, and it is not a uniform draw. See
[measurements](measurements/README.md#the-fixed-permutation).
Every i16 difference has magnitude below 2^16. Each squared norm or
cross product is below 2^33 in magnitude. Three products sum to less
than 2^68 in magnitude. A cached circle's two linear coefficients stay
below 2^50 and its area coefficient below 2^33. Its test compares a sum
below 2^67 with a product below 2^66. In the independent center
calculation, each numerator is below 2^49 and the denominator below 2^34.
Scaled distance squares sum to less than 2^101. Signed 128-bit operations
suffice.

Each insertion adds two faces. With m interior points the scan performs
m(m+1) tests, including 2 when m is 1. A cavity of r removed faces
feeds 3r directed edges into an ordered set. For the first insertion
at the origin r is 2, so six edges leave four after cancellation.
If R is total removals, time is O(m² + R log(m+2)) after sorting and
live space is O(m+1). For frequent updates on larger inputs consider
point location with adjacent-face traversal.

## Reproduce

From the workspace root run

```sh
cargo run -p topic-085 --example trace
cargo test -p topic-085
```

Expect AC +120, two -120 results after the flip, and zero for a square.
See [measurements](measurements/README.md) for the three-way comparison.
Choose cached insertion in this fixed shuffled order for the tested larger
grids. Direct keeps less per-face state and won one small line case. Other
decisions remain workload dependent.

## Sources

- [Guibas and Stolfi, incremental flips and the circle test](https://www.wias-berlin.de/people/si/course/files/GuibasStolfi85-QuadEdge.pdf#page=45)
- [Watson, incremental Delaunay tessellation](https://doi.org/10.1093/comjnl/24.2.167)
- [Shewchuk, orientation and incircle signs](https://www.cs.cmu.edu/~quake/robust.html)
- [CGAL, planar triangulations and dual construction](https://doc.cgal.org/latest/Triangulation_2/classCGAL_1_1Delaunay__triangulation__2.html)
