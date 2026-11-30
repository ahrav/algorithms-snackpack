# Benchmark decision

**Run a timing comparison.** Choose among the three fixed-pool paths using the
cost of allocation, handoff, return and collection per complete round.

Each host runs four workers. Cold is one local round with 24 slots per page.
The remaining shapes use 384 slots per page and 48 rounds. Local returns every
slot to its producer. Mixed sends one eighth to the next worker. Striped sends
equal thirds to the three remote workers. Hot sends page 0 to three remote
workers and keeps all other pages local.

Use Rust 1.93.0, optimization level 3 and native target features. Confine the
process to four distinct physical cores within one NUMA node when available.
Start timing after preallocation and worker readiness. Include barrier wait,
slot allocation, shared handoff lists, returns and collection. Stop before
joining or dropping the workers. Record setup separately. Verify full slot
identity at each round boundary in separate processes. Check synchronized
return publication counts independently in every process. The central count
includes local returns, while the shard counts cover remote publications.

Run each candidate once for correctness and once for warmup per shape.
Execute 12 independent process blocks, using each of the six candidate
permutations twice. Run a paired direct-versus-direct control before or after
each block, alternating location. Stop after the fixed schedule. Report
median and interquartile range. Select a winner only when its paired median
is at least 10% faster than each rival, with at least 10 of 12 faster samples
against each, and median absolute A/A spread at most 15%. Otherwise report
unresolved. Examine the linked code and synchronized publication counts.
This experiment measures integer-slot round throughput. It models neither
the lifetime transfer timing nor a production allocator's page mapping,
purging, footprint, or application latency.
