# Native replay results

The frozen source is `66eab26378a34311845ace8be9402a9c86bf53f7`.
Both hosts used Rust 1.93.0 and native CPU features on CPU 0. Arm was
`dev-dsk-ahrav-2b-7dc7bd93.us-west-2.amazon.com` with 64 logical CPUs.
Alias `xxl` resolved to `dev-dsk-ahrav-2c-32182091.us-west-2.amazon.com`,
an Intel Xeon Platinum 8488C host with 192 logical CPUs. Full kernel, CPU
and target-feature output is in each archive. The Arm host reports
vendor ARM and model 1 through lscpu, without a model name.

Reproduce on either Linux host from the workspace root.

```bash
topic=topics/066-incremental-multiset-computation-and-differential-dataflow
bash "$topic/measurements/native.sh" "$topic" /tmp/topic066-replay
```

Three native contracts and the witness passed on each machine. Each
machine checked 6,720 completed answers from 90 measured and 15 discarded
process runs. The runner checks all 64 answers per process.

Each value is min / median / max in microseconds for a 64-batch replay.
| Host | Workload | Rebuild | Raw | Consolidated | Selection |
|---|---|---:|---:|---:|---|
| arm | tiny | 0.880 / 0.894 / 1.043 | 0.811 / 0.831 / 0.883 | 2.831 / 3.054 / 3.079 | raw |
| arm | sparse | 545.694 / 548.218 / 587.075 | 1.927 / 1.989 / 2.265 | 6.432 / 6.561 / 6.728 | raw |
| arm | dense | 3995.321 / 4054.707 / 4088.684 | 3449.869 / 3509.255 / 3532.526 | 69869.795 / 70015.223 / 70198.674 | raw |
| arm | skew | 612.899 / 616.668 / 627.564 | 77.010 / 77.665 / 78.928 | 731.147 / 733.739 / 742.375 | raw |
| arm | cancel | 877.299 / 896.471 / 917.642 | 318.283 / 325.267 / 332.454 | 2747.615 / 2755.397 / 2785.602 | raw |
| x86 | tiny | 1.395 / 1.422 / 1.649 | 0.668 / 0.770 / 1.488 | 2.990 / 3.042 / 4.152 | raw |
| x86 | sparse | 627.084 / 653.178 / 773.008 | 1.559 / 1.700 / 1.786 | 8.229 / 8.432 / 9.802 | raw |
| x86 | dense | 8775.915 / 9094.184 / 9498.433 | 8378.457 / 8893.763 / 9303.509 | 60556.958 / 65975.692 / 73651.321 | unresolved |
| x86 | skew | 716.559 / 720.486 / 754.057 | 85.941 / 88.418 / 90.421 | 494.949 / 523.183 / 943.584 | raw |
| x86 | cancel | 987.026 / 1002.067 / 1091.965 | 360.594 / 379.380 / 422.091 | 2011.169 / 2038.045 / 2260.271 | raw |

For the dense workload the raw method had the lowest x86 median. Its
advantage over rebuild was 2.2%, below the predeclared 5% threshold.
For sparse updates, median setup for the raw method was 127.2 µs on Arm
and 180.7 µs on x86. Setup can dominate a short-lived replay.

The cancel workload processed 262,144 raw records but changed only 64
keys across all batches. Sorted consolidation still copied and grouped
each record. The repeated keys already occupied a small set of count
slots. The scan performed 2,097,152 key products on the 32,768-key
workloads. In the generated native code the x86 rebuild reduction uses
packed `vpmullq` and `vpaddq`. The Arm reduction uses scalar `madd`.
That shows code generation for the scan. It leaves the cause of the
observed times unmeasured.

Use the raw method for these dense-key count workloads when the measured
lead holds. Keep rebuild as the reference and compare it at high update
density. Re-evaluate grouping when the updates drive more expensive key
lookups, history maintenance, or output. Timings describe one warm process
replay of fixed inputs on each host. The experiment measures aggregate
answers in local arrays. Distributed arrangement costs, iterative work,
emitted row-pair costs, and cold latency need their own measurements.

See [the receipt](EVIDENCE_RECEIPT.json) for verified archive locations
and hashes. Raw samples, exact binaries, generated assembly, source
archive, and process schedule are retained outside Git.
