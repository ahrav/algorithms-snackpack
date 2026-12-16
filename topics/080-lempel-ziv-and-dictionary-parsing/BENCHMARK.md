# Benchmark decision: true

Compare full-window greedy, lazy, cost-optimal, and four-probe-chain greedy.
All share a fixed format and byte-correct decoder. Report size and encoding
and decoding CPU separately. Fastest means the correct measured candidate
under each workload and host; minimum size refers to this model only.

Frozen workloads: lengths 32,512,4096; xorshift random bytes, a repeated byte,
`aaabaaaaaa` repeated, and seven repeated prefix bytes with a changing eighth
byte. The last shape stresses search and bounded chains. Seed is fixed.
There are 12 shapes/sizes and two operation boundaries, 24 cells per host.

Encoding includes index building, allocation, instrumented search counters,
serialization and disposal. Decoding includes allocation and disposal. Input
construction, one validation encode/decode, and hex printing are outside the
timer. Both are warm resident CPU experiments. First-use validation primes the
allocator and data. Per-call work still constructs a fresh index and output.
Process startup is excluded. Tiny 32-byte blocks expose fixed per-call costs.
External storage, transport, container integrity, and cold-cache time need
separate end-to-end work.

One discarded fresh process per candidate per cell; six measured process
blocks with orders 0123,1230,2301,3210,0321,1032. Every candidate pair has
three orders in each direction. Repetitions 512,64,8 for lengths 32,512,4096
produce one process sample each. A duplicate greedy control is alternately
before/after the main order, three each. Total per host: 720 measured and
96 warmup processes. Stop after the fixed campaign. Retain failed attempts.

Selection: a candidate must be >5% faster than every other candidate in each
of six paired samples. Duplicate greedy B/A median must be within [0.9,1.1]
and every pair within [0.8,1.25]. Otherwise report unresolved. Report fastest
median even when unresolved, all medians/ranges, byte sizes and deterministic
probe/comparison counts. These are descriptive finite-sample screens.

Pin the first available CPU. Record host, kernel, available CPU mask, CPU model,
rustc version, target features and exact native flags. Native builds use
`-C opt-level=3 -C target-cpu=native`. Keep assembly as descriptive code-shape
evidence. Search counters establish algorithmic work only; hardware causes,
branch/cache counts, and allocator event counts require separate measurement.
Logical auxiliary storage is described in README. Peak RSS is unmeasured.

Independent recursive enumeration checks minimum cost on all ternary strings
through length eight. A Python decoder replays each process's complete stream.
Python also independently checks 32-byte optimal costs. Reject broken streams
before interpreting timings. Retain source/runner/binary and archive hashes.
