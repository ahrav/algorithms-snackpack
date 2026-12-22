# Full builds on two Linux hosts

Frozen topic tree at ac13413e3b0802b6aaf5b776c65bf2e38ebb71de. See
[EVIDENCE_RECEIPT.json](EVIDENCE_RECEIPT.json) for external archives,
verified member counts, hashes, host aliases, kernels and compilers. Archive
paths are relative to the automation-owned evidence store outside Git. The
kernel text omits the host name. The archived environment file, bound by
environment_sha256, holds the full identity. Each archive has
a complete manifest, CPU flags, tool versions, disassembly, images, test
logs, counts and raw samples. Rust 1.99.0, edition 2024, -O and native CPU
target. CPU 0 pinned from 0-63 on Arm (Neoverse V1) and 0-191 on x86-64
(Xeon Platinum 8488C). Kernel 6.12.120 on both.

Run from the topic directory on Linux with rustup toolchain 1.99.0,
Python 3.9+, cc, taskset and objdump. Use a fresh output path. native.sh
prints the reduced table and saves it as summary in that directory. The
second command repeats the reduction from the saved samples.

```sh
bash measurements/native.sh /tmp/mesh-085
python3 -B measurements/analyze.py /tmp/mesh-085
```

## Schedule and terms

analyze.py defines the schedule. Each of three cycles shuffles the nine shape
and size workloads. Within a cycle every workload gets its own shuffled label
order, and its four rotations run back to back in rotation order. One workload
therefore runs 16 consecutive processes per cycle, and slow host drift can
affect a whole group. Each process reports the first and the warm phase.
The 36 decision cells of BENCHMARK.md are two hosts, three shapes, three sizes
and two phases.

## Decisions

See [Arm](arm.txt) and [x86-64](x86.txt) for every median and interquartile
range in nanoseconds. Each host ran 432 timing processes. Within each cell,
12 matched blocks compare the methods and an identical Direct control.
The [decision rule](../BENCHMARK.md) requires a median paired time ratio
at most 0.90 with at least 10 wins against each competitor. No control split.

| Interior sites and phase | Arm winner, ns | x86-64 winner, ns |
|---|---:|---:|
| 4 on a line, warm | Direct 849 | unresolved |
| 64 grid, warm | Shuffle 46,618 | Shuffle 49,392 |
| 512 grid, first | Shuffle 2,174,926 | Shuffle 1,497,918 |
| 512 grid, warm | Shuffle 2,098,658 | Shuffle 1,446,474 |
| All remaining rows | unresolved | unresolved |

The first measurement includes the first build after input generation.
Warm measurements include constructing and dropping new meshes. They
exclude the distance certificate and dual extraction. The x86-64 warm
512 grid Direct interquartile range was 832,992 ns around a median of
2,058,396 ns. Treat the ranking as descriptive for these runs.

[Counts](counts.txt) list shape, size, arm, tests, removed faces and output
faces. The 512 grid needed 262,656 tests and produced 1,026 faces in every
arm. Shuffling cut removals from 6,043 to 1,544. The 512 line always
removed 1,024. Allocation logs for [Arm](arm-alloc.txt) and [x86-64](x86-alloc.txt)
give requests and requested bytes for zero builds, one build and the
difference. For the 512 grid Cached requested 610,048 bytes versus
227,584 shuffled on both hosts. These are cumulative linked requests.
alloc.c adds the full new size of every realloc call. Direct and Copy shrink
their collected faces once per build when the block size is not a multiple of
24 bytes. A call trace on the Arm host shows this in-place shrink on the grid:
384 of 1,616 bytes at 4 sites and 5,184 of 23,456 at 64. The 512 grid has no
such call. Peak live memory and allocator internals remain unmeasured.

Both disassemblies contain separate vector retention loops for translated
triangles and cached coefficients. Direct uses in-place collection for its
output. Cached has a separate collection path. Fewer cavity edits and
allocation requests plausibly explain part of the grid result. The data
cannot isolate those effects or predict other insertion seeds.

## The fixed permutation

Shuffle draws each swap partner as the generator state modulo i+1. The state's
low bit alternates, so for every odd i the partner's parity equals the parity
of the number of sites. At 4, 64 and 512 sites every odd position swaps with an
even one. With seed 853 and a site count divisible by 16, every position
i with i mod 16 = 15 swaps with a multiple of 16.

A later check on the Arm host, outside the archived campaign, counted removed
faces for 200 other seeds under this draw and under a draw from the high bits,
`(state * (i + 1)) >> 32`. Each entry is minimum / median / maximum.

| Input | Recorded, seed 853 | Modulo draw | High-bit draw |
|---|---:|---:|---:|
| 64 cloud | 234 | 191 / 216 / 252 | 195 / 217 / 246 |
| 512 cloud | 1,959 | 1,888 / 1,956 / 2,051 | 1,878 / 1,951.5 / 2,050 |
| 64 grid | 170 | 164 / 176 / 192 | 165 / 175 / 191 |
| 512 grid | 1,544 | 1,462 / 1,537 / 1,589 | 1,498 / 1,548.5 / 1,602 |

Coordinate order removes 239, 2,543, 282 and 6,043 faces on these inputs. The
check covers removals only. No timing was repeated, so the effect of the draw
on time is unmeasured.

## Files at HEAD and at the measured commit

src/lib.rs, benches/paths.rs and measurements/alloc.c, the inputs of the
measured and profiled programs, are byte-identical to ac13413 at HEAD, and so
are BENCHMARK.md and Cargo.toml. The recorded text files came from that
campaign, were first committed in 8bc70b2 and are unchanged since. A rebuild
on the Arm host with native.sh at HEAD has the receipt's linked_image_sha256
and profile_sha256, and its counts equal counts.txt. These files differ from the
archived ones, and `git show ac13413:<path> | sha256sum`, run from the topic
directory with `./` before the path, reproduces the archived hashes:

- tests/agreement.rs and TEST_STRATEGY.md add cases and the executed mutations.
- examples/trace.rs calls the library incircle function in place of a copy.
- measurements/run.py checks every child's output, records the reason for a
  failed attempt, stops at the first failure and refuses a directory that holds
  earlier results.
- measurements/analyze.py validates every row before it prints. The checks of
  both scripts raise errors in every Python mode.
- measurements/native.sh checks its argument, resolves the output path from the
  caller's directory, links the trace against the library and saves the summary
  of a complete run.

measurements/test_run.py checks these scripts with stub processes.

## Next measured revision

These items change an input of a measured or profiled program, so they wait
for new timings, counts and allocation logs on both hosts.

- src/lib.rs: draw swap partners from the high bits of the state, and update
  the pinned counts in tests/agreement.rs. In valid, check the face count and
  the range before allocating, and skip the repeated distance of the first
  corner.
- benches/paths.rs: fail on a wrong argument count except for Cargo's probe,
  check the mode and shape before generating input, reject a zero count in time
  mode and compute the grid width once.
- measurements/alloc.c: count successful calls only, check the calloc product,
  report realloc calls separately and wrap the aligned allocation functions.
