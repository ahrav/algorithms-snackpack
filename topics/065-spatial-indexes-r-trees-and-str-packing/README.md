# Spatial indexes, R-trees, and STR packing

For a spatial join, use enclosing rectangles to discard groups of routes that
cannot intersect a query window. Then run the exact geometry predicate for
every surviving route. For routes from (0,0) to (4,4) and from (0,4) to (4,0),
both bounding boxes contain (1,1). Only the first route intersects the point.

The crate uses closed rectangles and integer segment endpoints, including
points and horizontal or vertical segments. Equal geometry at distinct slice
positions yields distinct IDs. Results are streamed in unspecified order.
A spatial join repeats the query for each left row and emits left/right IDs.
With a positive horizontal extent, refinement clips the segment to the
window's horizontal interval and compares the two endpoint heights to the
window's vertical interval after multiplying by that extent. Wide integer
arithmetic preserves exact comparisons. A vertical segment that passes the
box test is already an exact hit.

- Scan tests all N object boxes and refines every candidate. Its setup is a
  borrowed slice. Use it for small input, low reuse, or poorly selective queries.
- Incremental R-tree construction chooses the least-area-enlargement child
  and uses quadratic splitting. It models insertion into an existing tree.
  This crate exposes construction into an immutable index.
- Sort-Tile-Recursive (STR) packing sorts by X center, slices into groups
  spanning whole nodes, sorts each slice by Y center, and packs nodes. It
  repeats the procedure over the new node bounds. Use it for a stable batch
  when selective queries reuse the index.

The scan performs N box checks and C exact tests for C candidates. A tree
substitutes V internal box checks plus L leaf entry checks for the N box
checks. The visit count can grow to every node when bounds overlap. Result
output is proportional to the number of matches. To select over Q queries,
compare construction cost plus Q times the query cost. Check shape, selectivity,
update pattern, and how many queries serve each snapshot.

```bash
cargo run -p spatial-indexes --example witness
cargo test -p spatial-indexes
cargo bench -p spatial-indexes --bench replay -- clustered str
cargo bench -p spatial-indexes --bench replay -- overlap incremental check
```

The independent oracle checks segment endpoints and all four window edges.
See [the benchmark protocol](BENCHMARK.md) and [the test strategy](TEST_STRATEGY.md).

- [Guttman, R-trees](https://sigmodrecord.org/1984/06/01/r-trees-a-dynamic-index-structure-for-spatial-searching/)
- [Leutenegger, Edgington and Lopez, STR](https://citeseerx.ist.psu.edu/document?doi=e680839472e7f5cab0f12fcc7c4aba6834a2e096&repid=rep1&type=pdf)
- [PostGIS geometry intersection contract](https://postgis.net/docs/ST_Intersects.html)
