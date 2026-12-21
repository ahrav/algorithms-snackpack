# Full builds on two Linux hosts

Frozen topic tree at ac13413e3b0802b6aaf5b776c65bf2e38ebb71de. See
[EVIDENCE_RECEIPT.json](EVIDENCE_RECEIPT.json) for external archives,
verified member counts, hashes and machine identities. Each archive has
a complete manifest, CPU flags, tool versions, disassembly, images, test
logs, counts and raw samples. Rust 1.99.0, edition 2024, -O and native CPU
target. CPU 0 pinned from 0-63 on Arm (Neoverse V1) and 0-191 on x86-64
(Xeon Platinum 8488C). Kernel 6.12.120 on both.

Run from the topic directory on Linux with rustup toolchain 1.99.0,
Python 3.9+, cc, taskset and objdump. Use a fresh output path.

```sh
bash measurements/native.sh /tmp/mesh-085
python3 -B measurements/analyze.py /tmp/mesh-085
```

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
Peak live memory and allocator internals remain unmeasured.

Both disassemblies contain separate vector retention loops for translated
triangles and cached coefficients. Direct uses in-place collection for its
output. Cached has a separate collection path. Fewer cavity edits and
allocation requests plausibly explain part of the grid result. The data
cannot isolate those effects or predict other insertion seeds.
