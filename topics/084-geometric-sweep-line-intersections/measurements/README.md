# Measurement record

Source 9df05586a6b06b8eca967cc025406da15901d379. Both native runs passed
all four tests and matched all 18 fixture outputs before measurement.
The initial profile link failed on both machines. The C counter now uses
-fPIC. No timing from the failed setup entered the results.

Both machines used CPU 0, Rust 1.99.0, edition 2024, -O and native CPU
features. Arm was Neoverse V1 (0xd40) with CPUs 0 through 63 available.
The Intel Xeon Platinum 8488C exposed CPUs 0 through 191. See the receipt
for exact hosts, kernels, binaries, external paths and verified hashes.
The environment member records the toolchain and compiled features.
Run the commands in the topic README on a fresh Linux directory.

## Decision

Read arm.txt and x86.txt for each cell. Numbers are microseconds per call,
median[lower quartile,upper quartile] across 12 processes per label.
First means first invocation after building the input. Warm means after
three invocations. Control repeats pairs. See BENCHMARK.md for the rule.
In the following compact table each entry gives first / warm. P means
all pairs, H sorted horizontal spans, S event sweep and ? unresolved.
A marks an identical-control separation, so the result stays unresolved.

| Shape | n | Arm | x86 |
|---|---:|---|---|
| short | 16 | P / H | ? / H |
| short | 128 | H / H | H / H |
| short | 512 | H / H | H / A |
| short | 2048 | H / H | H / H |
| wide | 16 | P / P | P / P |
| wide | 128 | P / P | P / P |
| wide | 512 | S / S | S / S |
| wide | 2048 | S / S | S / S |
| cluster | 16 | P / P | P / P |
| cluster | 128 | P / P | P / P |
| cluster | 512 | P / P | P / P |
| cluster | 2048 | S / S | S / S |
| fan | 16 | ? / ? | ? / ? |
| fan | 128 | P / H | P / ? |
| fan | 512 | ? / H | ? / ? |
| dense | 16 | ? / ? | ? / ? |
| dense | 64 | ? / H | ? / ? |
| dense | 160 | ? / H | ? / ? |

Wide and short both have zero output. For 2048 wide lines, span sorting
retained 2,096,128 tests. The sweep tried 2,047 neighbors. Warm medians
were 1681 and 1253 microseconds for the sweep on Arm and x86. Short spans
pruned every pair and took 33 and 26 microseconds. In clusters of eight,
the sweep won at 2048 on both hosts. At 512, all pairs won instead.
For 160 dense segments 12,720 distinct contacts required 13,040 events.
The sweep exceeded 4,800 microseconds on both warmed hosts. The other
methods each took less than 80. Arm selected spans. Intel was unresolved.

counts.txt starts each block with shape and size. The method columns give
output pairs, probes, events, peak status length and incident pair visits.
A probe has different cost per method. The separate allocation profiles
list shape, size, label, requests and bytes. At wide 2048 on Arm,
subtracting empty gives 0, 1 and 4834 requests for pairs, spans and sweep.
The latter requested 889184 bytes in total. Peak use remains unknown.

Linked sweep disassembly shows mul and smulh on Arm and imul on Intel.
Both images have distinct method bodies. This confirms integer work.
The lower neighbor count plausibly explains part of the wide advantage.
These runs cannot assign time to individual instructions or predict
other machines, segment distributions or storage limits.
