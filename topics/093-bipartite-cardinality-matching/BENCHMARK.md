benchmark_required: true

## Question and scope

Which search returns a maximum matching and a minimum cover faster for
each fixed input, host and call position? Single tries one path per root.
Layered batches shortest disjoint paths. Copy runs Single again under
another label in the same executable. Any feasible witnesses with equal
sizes qualify. Reject errors before timing. Check both answers against
direct assignment and cover enumeration on small graphs. For each timed
graph, verify both certificates, saturation of all slots and equality
with the separately counted build. The exponential model is a test oracle.

## Inputs and costs

Keep the lists resident. Use the same rows in the same order for all
arms. Each solve starts empty. See benches/replay.rs for the exact inputs.

* tiny has six jobs and five slots. Two paths repair earlier choices.
* small, medium and contested have 16, 128 and 1,024 jobs. Job zero
  has its own slot. Each later job tries its predecessor's slot first.
  easy reverses the order at 1,024. duplicates repeats the two entries.
* sparse gives 1,024 jobs eight cyclic options with distinct first choices.
* dense and diagonal use all 256 slots for every job. The former starts
  at zero and the latter starts at the job's own index.
* scarce gives 1,024 jobs the same 32 slots. deep ends a 16,384-job
  chain with a request for slot zero.

Time validation of IDs, scratch allocation, matching, cover construction,
return and drop. Exclude process startup, input construction, independent
checks, counters and printing. First means one initial call in a fresh
process. It makes no cache eviction claim. Then run two untimed calls
and time three together. Their mean is one warm observation. One CPU,
one native optimized build per host, default allocator, linear scratch.
The environment file records affinity, target flags and compiler. Archive
the linked image and disassembly. Count logical probes, writes and vector
requests separately. No instruction, memory bandwidth or cache claims.

## Assignment and decision before measurement

Use Python Random seed 93. In each of three groups and for each shape,
shuffle three labels and randomly order all three cyclic rotations.
Shuffle shape order in each pass. Each label runs once per position per
group. The fresh process receives one label. Pair within each adjacent
triple. Address space resets between processes. Scheduling, allocator
state outside the process, frequency and shared caches may still vary.
The nine paired triples are descriptive repetitions on each host.
Neither the three timed calls nor two boundaries give independent builds.

Stop after 297 timed processes per host. Retain failures and partial
schedules. A failure or 60 second timeout stops that host with no decision.
Reject missing, reordered or nonpositive rows. For each of 44 comparisons,
require at least 5% lower duration in at least eight of nine pairs against
each opposing label. A split between identical labels by this rule
suppresses selection. Otherwise report unresolved when neither qualifies.
This tolerates one exceptional pair per contrast. Keep all extremes.
Report median and full range. No prior variance estimate, confidence
level, significance test or family-wide inference. The fixed budget and
threshold define a local selection rule. Copy checks pipeline stability
and gives limited evidence about noise. Generalization needs new builds,
inputs, machines and time windows.
