benchmark_required: true

# Solve one immutable edge list

Select among serial Kruskal (K), array Prim (P) and Borůvka (B) on each
host, input and boundary. A calls the identical K implementation. Return a
vector of original edge IDs. The same key resolves ties. Check every shape
with independent path maxima and ID-set agreement before measuring.
The subset oracle covers at most 16 edges and serves as a correctness check.

Start after input generation. Include validation, allocation, sorting or
adjacency construction, selection, materialization and drop. Exclude process
startup, compilation, workload generation, checks and printing. First times
one call in a fresh process with resident input. Warm does three untimed calls,
then reports batch time per solve. First includes allocator startup effects.
Neither boundary flushes caches or reuses a prepared index.

The tiny case uses the five-site example. The sparse lists have 128 or 512
vertices, a ring and three random destinations per vertex. Sorted orders
the sparse 512 list by weight. Islands restricts the same generator to 32
groups of 16. Levels assigns each edge of a 1024-vertex path the trailing
zero count of its upper endpoint, forcing ten successive pairing rounds.
Dense lists contain all pairs on 128 or 512 vertices. Ties reduces the
dense 512 weights modulo four. The generator seed is 87. Warm batches use
20000, 64, 16, 16, 16, 8, 12, 2 and 2 solves in that order.

Run 12 process blocks per cell. Randomize cell order and shuffle four
position-balanced orders in each of three cycles with seed 87. Pin the
processes to the first allowed CPU. The process receives the treatment.
The block supplies the paired contrast. Inner solves are subsamples. A new
process resets heap and solver state. Shared caches and host load may persist.
Keep all attempts. Abort on missing data, nonzero exit or 30 second timeout.
Require the exact complete schedule before selection.

Report median nanoseconds and inclusive quartiles. Require a paired median
time ratio at most 0.95 and at least 10 strictly faster blocks out of 12
against each other solver. Flag the entire cell if either identical label
beats the other by that rule. Use K alone as the baseline for selection.
This fixed exploratory comparison covers 18 cells per host. One look,
no pilot variance estimate, power claim, confidence bound or significance
test. The duplicate label checks for conspicuous shifts within this run.
It cannot calibrate a family error rate.

Record exact input and output counts, Prim slot visits and stored adjacency
entries before timing. Archive the linked image and disassembly. Attribute
elapsed time to the whole solve. No hardware bottleneck claim or prediction
for other hosts, graph distributions, parallel code or prepared adjacency.
