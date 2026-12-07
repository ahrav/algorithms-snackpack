# Native replay

Frozen source `c728b4d2cf1beee9325444d27e3eaffd0f11e830`. Both hosts verified the
source archive, six executable inputs, the linked image, fixtures, balanced
order, and all output values. The [receipt](EVIDENCE_RECEIPT.json) contains
archive locations and identities. Run `bash benches/replay.sh <fresh-directory>`
for a native replay.

- Arm64, `dev-dsk-ahrav-2b-7dc7bd93.us-west-2.amazon.com`, Linux
  `6.12.115-140.213.amzn2023.aarch64`, EC2 `c7g.16xlarge`, Arm CPU part
  `0xd40`, 64 available CPUs, rustc 1.98.1, LLVM 22.1.8.
- x86-64, `dev-dsk-ahrav-2c-32182091.us-west-2.amazon.com`, Linux
  `6.12.116-143.222.amzn2023.x86_64`, Xeon Platinum 8488C, 192 available
  CPUs, rustc 1.99.0, LLVM 23.1.1.
- Both use `-C opt-level=3 -C target-cpu=native`. The linked select loop
  contains vector `cnt` on Arm and `popcnt` on x86. This identifies emitted
  instructions. The size and timing comparison uses the complete query path.

Each host passed four contract groups and checked 36,864 independent answers
over 256 measured and 32 discarded processes. Values below are median
microseconds per batch, with observed min–max in parentheses. The one-batch
model adds build, a warmed batch, and drop. The run retains all per-method
medians, ranges, paired ratios, and source and host metadata in the archives.

| 128-query batch | Arm64 warmed | x86-64 warmed | Arm64 one-batch model | x86-64 one-batch model |
|---|---|---|---|---|
| Tiny mixed | scan, 1.96 (1.86–2.03) | Unresolved | Scan | Unresolved |
| Dense rank | dense, 0.55 (0.55–0.56) | dense, 0.72 (0.57–1.00) | Dense | Unresolved |
| Dense select | sampled, 1.71 (1.52–1.76) | sampled, 1.48 (1.15–1.72) | Unresolved | Unresolved |
| Sparse rank | dense, 0.56 (0.55–0.56) | dense, 0.70 (0.56–1.12) | Dense | Unresolved |
| Sparse select | dense, 3.78 (3.75–3.81) | block, 2.93 (2.89–3.68) | Dense | Unresolved |
| Long-gap select | dense, 4.80 (4.67–4.89) | dense, 3.42 (3.06–4.45) | Dense | Unresolved |
| Clustered boundary | sampled, 6.54 (6.08–7.79) | sampled, 5.01 (4.28–7.59) | Dense | Unresolved |
| Large mixed | sampled, 3.26 (3.17–3.37) | sampled, 2.54 (2.31–2.98) | Unresolved | Block |

The long-gap shape's largest sample span covered 1,024 words. Sampled select
took a median of 187.94 µs on Arm and 99.41 µs on x86, versus 4.80 and 3.42 µs
for dense prefixes. In dense select, the maximum sample span fell to three
words, and sampled won on both hosts. Sample count alone cannot predict
traversals. Timing here covers warmed synthetic workloads under ordinary host
scheduling. The experiment leaves cold storage and hardware bottleneck
attribution open.

For the 65,537-bit dense case, packed words use 8,200 bytes. Dense prefixes
use 8,208 metadata bytes, the block directory 1,040, and sampled select 9,160
initialized metadata bytes with 9,232 bytes of allocated metadata capacity.
The block directory reduces index bytes at the cost of counting several
words on a rank query. Benchmarks exclude scalar and vector headers, allocator
bookkeeping, and the source buffer's allocation.
