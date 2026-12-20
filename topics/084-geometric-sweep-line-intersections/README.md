# 084 Sweep-line algorithms for geometric intersections

Report each unordered pair of intersecting closed segments once. Positions
in the input identify the segments, even for duplicate geometry. The smaller
ID comes first within each pair. Pair order across the output is free.
Segment::new accepts either endpoint order with signed 16-bit coordinates.
It returns None for equal horizontal coordinates, including points. A
vertical segment requires a height range query with endpoint ties.

## One event can report several pairs

On 0 through 6 let A rise from 0 to 6, B stay at 3, C fall from 6 to 0
and D stay at 5. CD meets at (1,5). At x = 2 the bottom-to-top order
is ABCD. Even though B separates A and C, both neighbor meetings
identify (3,3). All three share the point. Report AB, AC and BC. Order
by increasing slope to get CBAD. The new neighbors AD meet at (5,5).

Between events the vertical order stays fixed. Any active segment still
between two approaching segments at contact also passes through their
meeting point. A neighbor can discover that point. A start or end already
has an event. Find the entire equal-height interval by binary search.
At a fixed x, lower groups already processed still have the same heights
at x, so the interval search remains valid at the next height.

Group by exact x and y. Include arrivals and departures in the output.
For a shared line, emit the pair at the later start, including a tied
start. Skip old equal-slope pairs because they already met. Remove ends,
restore the block in right-side order, then check the boundaries or the
newly exposed gap. Straight lines meeting now have no separate later
meeting. Queue only later contacts within both spans. Even a prediction
whose original witnesses lost adjacency is a real point on both segments.

For each line, width times height equals rise times x plus an offset.
Width and absolute rise are below 2^16. The offset has magnitude below
2^32. Eliminating height produces a denominator below 2^33 in magnitude
and both numerators below 2^49. Normalize the sign of the denominator.
The cross products for comparing rational coordinates stay below 2^82.
Signed 128-bit arithmetic suffices. The model uses 64-bit signed turns,
and the span test uses 64-bit weighted endpoint heights. Both multiply
only signs when checking for opposite sides. Widen before arithmetic.

## Choose by input and output

* All pairs checks boxes and orientations. Four segments need six probes.
  Use this simple model on small or dense inputs.
* Sort on left endpoints and stop each scan at the first strictly later
  start beyond its right endpoint. Linear interpolation at both ends of
  the common interval detects sign changes and contact. Sorting n rows
  costs O(n log n) plus one test per overlapping span pair. All six
  survive here. Prefer this when short spans eliminate most checks.
* The Bentley-Ottmann sweep uses an ordered event map and a vector of
  active IDs. Eight endpoints and three contact points give eleven events.
  The textbook O((n + k) log n) bound for k isolated pair intersections
  assumes logarithmic status updates. Here k is five output pairs at
  three points. Each of e events can shift up to n IDs. A group of g
  costs O(g log g) to reorder plus g(g-1)/2 visits. Repeated overlaps
  can cause repeated visits. Budget for queued points, linear status
  storage and the full output. Prefer this version for many concurrent
  segments and relatively few events. Measure the crossover locally.

## Replay

From the workspace root run

```sh
cargo run -p topic-084 --example crossing
cargo test -p topic-084 --all-targets
cd topics/084-geometric-sweep-line-intersections
bash measurements/native.sh /tmp/segments-084
python3 measurements/analyze.py /tmp/segments-084
```

Use a fresh output directory on Linux with Rust 1.99.0 via rustup, a GNU
compatible C toolchain, objdump, taskset and Python 3.9 or newer. The
example prints ABCD, AB AC BC and CBAD followed by the next AD contact.
See BENCHMARK.md and measurements/README.md for controls and outcomes.

[Bentley and Ottmann](https://doi.org/10.1109/TC.1979.1675432) describe
reporting and counting. [CGAL](https://doc.cgal.org/6.1.3/Surface_sweep_2/index.html)
documents certified constructions and a broader curve contract. Its
point count and this pair count differ at shared contacts.
