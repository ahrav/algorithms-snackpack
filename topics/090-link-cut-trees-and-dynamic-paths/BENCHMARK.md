benchmark_required: true

# Fixed experiment

Which implementation minimizes elapsed time for a complete operation stream
on each of two Linux machines? Compare W (adjacency walk), P (parent reversal)
and L (link-cut). A repeats W through the same binary. Before timing, compare
all replies with the independent breadth-first model on each workload twice.
Stop on any difference.

## Input and boundary

Use xorshift32 seed 90 for endpoint pairs. Labels are affine functions of
the vertex number as defined in the driver. Add each successive vertex to its
parent in increasing order through the checked link API. This ordering gives
an isolated first endpoint and can make the parent implementation climb a
long chain during construction. A trusted bulk loader would change that cost.

* tiny, short, medium and chain use lines of 8, 64, 512 and 4096 vertices.
* All remaining shapes use 4096. Star and balanced use a hub or binary tree.
  Local confines each pair to one aligned group of eight on a line. Hot
  alternates almost the full line. Churn and split start on lines.
* Each 1024-operation trace moves the last vertex away and back every 64
  operations, with 32 cuts, 32 links and 960 paths. Churn uses groups of
  eight, with 256 cuts, 256 links and 512 paths. Split moves the second half
  at its first vertex instead, waits 15 queries before each link and always
  queries the two ends. Each trace restores the undirected edges.
* Build includes allocation, labels, checked links and destruction. First
  includes build, one trace and destruction. Warm times the second trace,
  retaining representation changes from one untimed replay. Both traces
  include output allocation, writes, consumption and disposal. Process
  startup, input generation, correctness checks and printing stay outside.
  First means a fresh data structure. Hardware cache contents are uncontrolled.

## Assignment and decision

Pin to the first allowed CPU. Run six complete blocks per shape, phase and
host. A treatment is one fresh process, with one elapsed observation.
Randomize cell order per block and pair each order with its reverse.
Use all six outer-label pairs once per cell (Python seed 90). The two
placements of each label have the same mean position, cancelling additive
linear drift. Processes reset private state. Shared machine load, frequency
and cache carryover may still correlate blocks. Average the two placements
before comparing blocks. Keep the median and inclusive quartiles of the six
means. An arm wins only with a median paired time ratio at most 0.95 against
each rival and lower time in at least five of six blocks against each.
Apply the same rule to W and A first. Withhold the cell on a duplicate split
or when no arm qualifies.

One fixed look at 60 host, shape and phase cells. The five percent and
five-block cutoffs are descriptive sensitivity choices. No pilot variance,
power guarantee, confidence level, directional statistical test, family
error budget or pooled population claim. A/A checks instability and label
handling only. Keep partial output and stop on failure, timeout (30 seconds
per timed process) or invalid schedule. No selective replacement. Report
operation counts, retained vector capacities, binary identity and generated
code. No latency tail, cache, branch, allocator or peak memory inference.
