# Measured decisions

Run in this topic directory on Linux with Rust 1.99.0, Python 3.9+,
taskset and objdump. Use an unused output path.

```sh
RUSTUP_TOOLCHAIN=1.99.0 bash measurements/native.sh /tmp/hull-083
python3 measurements/run.py --reduce /tmp/hull-083
```

[Receipt](EVIDENCE_RECEIPT.json) binds the external archives, images and
source at 66aeb75e01d0ec845b1207d189de7ad05eebf88a. Both runs used
Linux 6.12.120-145.219.amzn2023, rustc 1.99.0 b940084d7, edition 2024,
opt-level 3, native targeting and logical CPU 2. Arm reported implementer
0x41, part 0xd40, r1p1 and allowed CPUs 0 to 63. The x86 host reported
Intel Xeon Platinum 8488C and CPUs 0 to 191. Each archive holds target
features, disassembly, 1152 fresh timed processes and verification output.
The first Arm compiler, 1.98.1, crashed in LLVM loop vectorization while
building the benchmark. No samples came from that attempt. The retry used
1.99.0 and the identical source archive. Both reductions reproduced exactly.

[Results](results.csv) contain medians and lower and upper quartiles in
ns per triple for turns and ns per input point for hulls. Each hull uses
three input points per triple. [Counts](counts.csv) record exact fallbacks,
scan tests and output vertices per batch. The [plan](../BENCHMARK.md)
sets the comparison rule. No identical-label check flagged.

| Triples and input | Arm turn first / warm | x86 turn first / warm | Arm hull first / warm | x86 hull first / warm |
|---|---|---|---|---|
| 8 cloud | ? / ? | W / F | W / W | W / W |
| 256 cloud | W / ? | F / F | W / W | W / W |
| 4096 cloud | ? / ? | F / F | W / W | W / W |
| 4096 mixed | W / W | F / F | W / W | W / W |
| 4096 unit turns | W / W | W / W | W / W | W / ? |
| 4096 straight | W / W | W / W | W / W | ? / ? |

W means direct widening, F means filtered and ? means unresolved. The area
expansion never cleared the margin against both alternatives.

For 4096 scattered triples the warmed x86 filter took 2.473 ns per turn
against 4.276 direct. In the full scan direct took 38.135 ns per point
against 69.646 filtered. All 49123 scan comparisons resolved without a
fallback. Fallback frequency alone cannot explain the reversal. The x86
filter contains vmulpd and an integer path. The Arm filter uses fmul and
fcmp. Both filtered batch loops call a function while the wide loops
contain integer multiplies. These observations describe the linked builds.
The experiment isolates neither call cost nor branch behavior. It measures
resident first use and repeated batches. Input loading and cold storage
need separate measurements.
