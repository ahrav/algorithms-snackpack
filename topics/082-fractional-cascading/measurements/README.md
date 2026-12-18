# Measured choices

On this fixed snapshot, reuse and input order changed the selection.
For warmed queries across four lists of 256 or 4096 keys, links won
on both hosts. Across sixteen lists of 4096 mixed keys, binary won on
Arm and links won on x86. At the same size, restricting the key domain
to eight values favored links on both. Links never won first use.

| Keys per list | Lists | Cutoffs | First Arm | First x86 | Warm Arm | Warm x86 |
|---:|---:|---|---|---|---|---|
| 8 | 1 | Mixed | ? | ? | ? | Binary |
| 8 | 4 | Mixed | Binary | ? | Scan | ? |
| 8 | 16 | Mixed | Binary | Binary | Linked | ? |
| 256 | 1 | Mixed | Binary | Binary | Binary | Binary |
| 256 | 4 | Mixed | Binary | Control | Linked | Linked |
| 256 | 16 | Mixed | Binary | Binary | Linked | Linked |
| 4096 | 1 | Mixed | Control | Binary | Binary | ? |
| 4096 | 4 | Mixed | Binary | Binary | Linked | Linked |
| 4096 | 16 | Mixed | Binary | Binary | Binary | Linked |
| 4096 | 16 | Eight values | Binary | Binary | Linked | Linked |
| 4096 | 16 | Sorted | Scan | ? | Linked | Linked |
| 4096 | 16 | Beyond end | Binary | Binary | Linked | Linked |

A question mark means unresolved under the [paired rule](../BENCHMARK.md).
Control means unresolved because identical binary labels separated.
First use takes only the first cutoff, hence the minimum for sorted input.
First use includes build and drop. Warm queries reuse the same index.
The [results](results.csv) give nanoseconds per complete path as median,
lower quartile and upper quartile across 12 processes per label. Each host
ran 1,152 timed processes. The 512 queries inside a warm pass share a process.

## Work and cost

With 16 lists of 4096 keys, the mixed pass performed 17,451,122 scan tests
and 106,496 independent binary comparisons. The linked first array has
8191 keys. The native partition search needs at most 14 key comparisons
there and the remaining 15 links need at most one each. That gives an
upper bound of 29 per query against 208 independent comparisons.
[Counts](counts.csv) come from a separate pass. Scan counts derive from
the oracle rank. Binary counts instrument the partition predicate.

The linked build requests 33 vector buffers for this case, one directory,
16 key arrays and 16 link arrays. The 122,878 indexed keys and their
metadata occupy 2,458,584 bytes of vector capacities versus 262,144
original key bytes. Both coexist during construction. The timed methods
allocate zero query buffers internally. Input, allocator overhead, caller
storage and stack space are outside the capacity count.

For mixed 4096 by 16, Arm measured 310.3 ns for binary and 380.7 ns for
links. On x86 the respective medians were 279.9 and 207.9 ns. The x86
duplicate binary median was 395.9 ns with wide dispersion. The paired
control did not flag this cell. Treat the size of that gain cautiously.
Both linked binaries load the next position from the current rank pair.
The Arm correction uses a conditional branch at 0x18620 and x86 uses a
conditional move at 0x1afdb. These observations establish the dependency.
No hardware counters identify a cause of the timing difference.

## Reproduce and verify

The [receipt](EVIDENCE_RECEIPT.json) binds source commit
`372b22ad5da5cd9d320a52fb09af35441120b032`, the transferred topic archive,
each file, linked image and raw archive. Both machines ran Linux
6.12.120-145.219.amzn2023 and Python 3.9.25. Arm reported implementer
0x41, part 0xd40 revision 1, CPUs 0 to 63 and rustc 1.98.1. The x86-64
host reported Xeon Platinum 8488C, CPUs 0 to 191 and rustc 1.99.0.
Both used logical CPU 2, edition 2024, opt-level 3 and target-cpu native.
The environment file records the complete feature list and kernel.
The first setup attempt failed during affinity readback before compilation.
The measured revision reads the CPU mask in a pinned child process.

From the topic directory run

```sh
out=$(mktemp -d)
bash measurements/native.sh "$out/raw"
python3 measurements/run.py --reduce "$out/raw" > "$out/check.csv"
cmp "$out/check.csv" "$out/raw/results.csv"
```

For a retained archive, extract its raw directory and run the last two
commands. Compare its SHA-256 and manifest with the receipt first. The
reducer checks the schedule, process status, counts, checksums and image
consistency. Independent replay matched both archived summaries byte for
byte. The timing rule describes these runs only.
