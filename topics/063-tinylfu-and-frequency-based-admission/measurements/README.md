# Measurements

Measured executable source `c4650f3dc592de47ce1545f97d8bf8eea5cef3ea`. Both native hosts verified the source
archive and file identities, ran Rust 1.93.0 with `-C target-cpu=native`,
and pinned replay to CPU 0. Both hosts passed all five final contracts and
the Cargo all-targets invocation. This campaign reruns the original fixed
schedule after handling Cargo's argument-free bench entry point. The earlier
campaign remains in the evidence directory.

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
| cold-eight (512) | 507 / 7.65[7.52,19.77] | 507 / 14.12[14.08,14.26] | 507 / 13.21[13.06,22.84] | 507 / 19.35[19.10,19.68] | 59.3% | lru | lru |
| fit-64 (49152) | 49152 / 6.89[6.87,7.39] | 49152 / 13.14[13.12,13.25] | 49152 / 12.49[12.42,12.71] | 49152 / 19.17[19.08,19.85] | 47.8% | lru | lru |
| scan-64 (28672) | 8192 / 39.70[38.53,41.24] | 12288 / 47.08[46.65,47.76] | 12288 / 45.94[44.86,48.54] | 12288 / 47.65[46.99,59.84] | 26.8% | lru | unresolved |
| scan-512 (43008) | 12288 / 235.42[234.10,238.22] | 18432 / 216.91[211.95,227.51] | 18432 / 202.62[201.05,210.30] | 18432 / 193.42[190.52,195.34] | 1.8% | window | unresolved |
| shift-64 (32768) | 32704 / 6.97[6.93,7.22] | 32256 / 13.79[13.76,14.16] | 0 / 51.58[50.57,52.36] | 32156 / 45.35[44.27,47.63] | 7.3% | lru | lru |
| burst-64 (36864) | 24576 / 43.70[43.27,45.65] | 1927 / 57.05[56.53,65.57] | 0 / 51.39[50.70,53.06] | 24576 / 35.15[35.05,44.33] | 2.4% | window | unresolved |
| cycle-65 (33280) | 0 / 43.32[41.96,45.48] | 31161 / 16.44[16.10,16.96] | 32704 / 13.42[13.19,13.67] | 27272 / 52.26[51.85,52.72] | 2.9% | unaged | unaged |

### x86-64

| Workload (requests) | LRU | Tiny | Unaged | Window | A/A max | CPU pick | +1 µs miss pick |
| --- | ---: | ---: | ---: | ---: | ---: | --- | --- |
| cold-eight (512) | 507 / 7.58[7.47,8.81] | 507 / 13.57[13.47,13.76] | 507 / 12.39[12.29,15.78] | 507 / 16.99[16.81,21.58] | 33.6% | lru | lru |
| fit-64 (49152) | 49152 / 6.56[6.38,7.19] | 49152 / 12.20[12.14,17.78] | 49152 / 11.46[11.36,16.75] | 49152 / 16.98[16.64,24.96] | 15.3% | lru | lru |
| scan-64 (28672) | 8192 / 28.90[28.23,46.01] | 12288 / 35.95[35.29,36.71] | 12288 / 36.58[36.04,37.95] | 12288 / 37.11[36.47,45.37] | 21.8% | lru | unresolved |
| scan-512 (43008) | 12288 / 188.96[183.39,208.36] | 18432 / 180.17[178.26,185.37] | 18432 / 177.09[175.76,180.46] | 18432 / 171.14[151.77,187.55] | 18.4% | unresolved | unresolved |
| shift-64 (32768) | 32704 / 6.69[6.37,10.90] | 32256 / 12.75[12.68,13.28] | 0 / 41.97[41.28,77.44] | 32156 / 36.36[35.18,44.82] | 12.8% | lru | lru |
| burst-64 (36864) | 24576 / 32.97[32.22,36.81] | 1927 / 49.70[48.80,60.28] | 0 / 41.94[41.40,76.56] | 24576 / 31.62[30.50,34.08] | 3.6% | window | unresolved |
| cycle-65 (33280) | 0 / 32.67[30.81,41.79] | 31161 / 15.09[14.98,15.29] | 32704 / 12.26[12.16,16.91] | 27272 / 52.88[52.59,54.54] | 6.7% | unaged | unaged |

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

Treat fine timing differences with caution where same-policy controls show
large swings. Timed results describe the in-memory key simulator. Window and segmented main evict and touch different keys. Queue
scan lengths and removals can therefore change with the policy. The
disassembly captures the linked binary, and the timing establishes an
elapsed-cost difference for these traces. Neither identifies a hardware
cause or measures payload retrieval, cache concurrency or tail latency.

Host repeatability differs by workload. The first x86-64 campaign left
scan-64 CPU unresolved and selected Window for scan-512. The final
campaign selected LRU for scan-64 and left scan-512 unresolved. Both
campaigns agree on all hit counts and on the modeled decisions. Treat
the x86-64 CPU-only scan rankings as sensitive to the run.
