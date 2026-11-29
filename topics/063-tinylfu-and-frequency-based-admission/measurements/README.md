# Measurements

Measured executable source `7c51ab769492a1e23cc098a2f3d8ffcd6aed08d9`. Both native hosts verified the source
archive and file identities, ran Rust 1.93.0 with `-C target-cpu=native`,
and pinned replay to CPU 0. A source-preserving follow-up at `c4b5b8a5ccdd265d22f7f3a2bcfac04c498037c5`
strengthened the demotion test. Both hosts passed all five final contracts.

Each host ran 224 timed, 112 identical-policy control and 28 disposable
warmup processes, plus 284 per-request oracle processes. All assignments
and hit counts matched across hosts. The oracle checked 64 seeded small
traces per policy and all seven timed traces per policy. The operation counts,
phase counts, cold setup and teardown times, hashes, and linked-image
disassembly are in the retained archives named in the receipt.

Cells are **hits / median [minimum, maximum] ns/request**. For each winner,
the median paired ratio must be below 0.97 and at least seven of eight paired
comparisons must favor it against every other policy. The second cost model
adds an assumed 1,000 ns per miss. It can resolve a policy-family improvement
while leaving its members unresolved at the 3% cutoff.

### Arm

| Workload (requests) | LRU | Tiny | Unaged | Window | A/A max | CPU pick | +1 µs miss pick |
| --- | ---: | ---: | ---: | ---: | ---: | --- | --- |
| cold-eight (512) | 507 / 7.66[7.54,19.73] | 507 / 14.07[13.96,14.21] | 507 / 13.20[13.06,17.29] | 507 / 20.88[18.96,21.04] | 61.6% | lru | lru |
| fit-64 (49152) | 49152 / 6.87[6.84,7.31] | 49152 / 13.25[13.15,13.44] | 49152 / 12.42[12.39,12.63] | 49152 / 19.17[19.03,19.79] | 4.0% | lru | lru |
| scan-64 (28672) | 8192 / 39.51[38.72,51.44] | 12288 / 46.92[46.65,47.44] | 12288 / 45.67[44.97,46.29] | 12288 / 47.25[46.73,47.81] | 11.7% | lru | unresolved |
| scan-512 (43008) | 12288 / 235.93[233.86,236.36] | 18432 / 217.75[211.89,221.85] | 18432 / 202.96[200.66,204.26] | 18432 / 191.03[186.70,194.22] | 1.6% | window | unresolved |
| shift-64 (32768) | 32704 / 6.98[6.94,7.22] | 32256 / 13.80[13.77,14.53] | 0 / 51.41[50.81,52.39] | 32156 / 45.27[44.42,46.26] | 4.0% | lru | lru |
| burst-64 (36864) | 24576 / 43.66[43.08,44.36] | 1927 / 57.01[56.47,57.41] | 0 / 51.61[51.22,52.70] | 24576 / 35.29[34.99,35.49] | 10.9% | window | unresolved |
| cycle-65 (33280) | 0 / 43.14[42.35,46.05] | 31161 / 16.13[16.09,16.30] | 32704 / 13.20[13.16,13.60] | 27272 / 52.43[51.95,56.25] | 7.0% | unaged | unaged |

### x86-64

| Workload (requests) | LRU | Tiny | Unaged | Window | A/A max | CPU pick | +1 µs miss pick |
| --- | ---: | ---: | ---: | ---: | ---: | --- | --- |
| cold-eight (512) | 507 / 7.89[7.82,8.19] | 507 / 13.50[13.36,13.85] | 507 / 12.42[12.32,33.58] | 507 / 17.07[16.77,21.09] | 8.7% | lru | lru |
| fit-64 (49152) | 49152 / 7.08[6.60,7.19] | 49152 / 12.16[12.12,14.66] | 49152 / 11.43[11.36,11.90] | 49152 / 16.76[16.46,17.19] | 7.7% | lru | lru |
| scan-64 (28672) | 8192 / 43.85[42.79,48.76] | 12288 / 36.55[36.24,37.07] | 12288 / 37.19[36.25,39.78] | 12288 / 40.31[38.14,51.66] | 2.1% | unresolved | unresolved |
| scan-512 (43008) | 12288 / 180.03[179.57,188.02] | 18432 / 181.75[180.94,183.18] | 18432 / 177.69[176.69,181.31] | 18432 / 163.11[162.22,167.92] | 8.0% | window | unresolved |
| shift-64 (32768) | 32704 / 6.94[6.37,7.49] | 32256 / 12.68[12.65,13.50] | 0 / 41.31[40.90,53.19] | 32156 / 55.20[54.75,56.53] | 7.5% | lru | lru |
| burst-64 (36864) | 24576 / 37.12[36.46,50.28] | 1927 / 54.85[52.28,60.37] | 0 / 41.21[40.35,41.95] | 24576 / 29.64[28.31,32.98] | 3.2% | window | unresolved |
| cycle-65 (33280) | 0 / 60.42[59.12,70.44] | 31161 / 22.67[21.75,24.29] | 32704 / 18.30[17.66,18.98] | 27272 / 72.86[71.92,73.86] | 24.3% | unaged | unaged |

A scan of 128 unique keys between 32-key reuse phases reduced LRU to
8,192 hits. All three frequency policies retained 12,288 hits. At 512
entries with 1,024-key scans, the analogous counts were 12,288 and 18,432.
On the first 1,024 accesses after the 64-key shift, LRU hit 960 times, Tiny
512, Unaged zero and Window 412. Unaged missed all 32,768 accesses in that
shift. In the same experiment, Unaged led the stable 65-key cycle.

For `scan-64`, Tiny's replay including the warm prefix observes 30,208
requests, makes 16,352 contests and performs 29 resets. With four counter
rows of width 256, that is 120,832 update slots, 130,816 estimate reads and
29,696 reset visits. The counts follow the specified mechanism and the
oracle's contest and reset counts. Preallocation requires one queue buffer
for LRU, one queue and four row buffers for direct gates, and three queues
plus four row buffers for Window at the benchmark capacities. Access stays
within those capacities. No allocator instrumentation ran.

The small Arm case had one large A/A difference (61.6%). Treat fine timing
differences there with caution. Timed results describe the in-memory key
simulator. Window and segmented main evict and touch different keys. Queue
scan lengths and removals can therefore change with the policy. The
disassembly captures the linked binary, and the timing establishes an
elapsed-cost difference for these traces. Neither identifies a hardware
cause or measures payload retrieval, cache concurrency or tail latency.
