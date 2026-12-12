# Measurements

The [frozen protocol](../BENCHMARK.md) compares whole inputs. In this
sample expand won the tiny and both varied warmed summaries on both
machines at every tested size. For long repeats first use favored radii.
Warm repeated inputs favored the tree on Arm and remained unresolved
on x86. The tree won every prefix cell against the owned-key baseline.

Run `bash measurements/replay.sh "$(mktemp -d)/results"` in the crate.
The [receipt](EVIDENCE_RECEIPT.json) records external archives and digests.
Source 670dd3b481c6154a7a1ae78ae46131bb3822b7d2 used Rust 2024, opt-level
3, target-cpu native. Each Linux run pinned CPU 0. Arm part 0xd40 exposed
64 CPUs with rustc 1.98.1. Intel Xeon Platinum 8488C exposed 192 logical
CPUs with rustc 1.99.0. Separate compiler versions and machines preclude
attributing differences to architecture alone.

Each host passed four contracts and 18 verification processes. There were
612 measured and 63 discarded processes. All first-use and warmed results
come from the same invocations. The duplicate radii labels separated for
x86 first use on 64 wide bytes. That result stays unresolved. First-use
medians and paired ranges for every path are in the raw summaries.

## Work and storage

At 4,096 bytes, wide, binary, equal and alternating text produced 4,130,
12,381, 8,390,656 and 4,196,352 occurrences. Expansion performs one
successful pair test for each occurrence beyond the 4,096 singletons.
The two radius passes visit 8,192 centers. The tree performs 4,096 appends,
creating 289, 384, 4,096 and 4,096 ordinary nodes respectively. Its measured
two-vector capacity was 200,800 bytes at this size. This implementation
reserves for the maximum even on varied input.

For nonempty summaries expansion needs zero heap allocations. The radii
method requests one zeroed vector per parity, 32,768 bytes each here,
one live at a time. The tree reserves two vectors and the prefix variant
adds the returned vector. The set copies one key per match plus storage
for the ordered set. At 512 equal bytes that means 131,328 copied keys,
512 unique. These allocation counts follow from source, excluding
allocator internals. The linked Arm code calls radii twice with deallocation
between calls. The x86 body has two matching pairs of indirect calls.
Both binaries contain separate expand and tree routines. The sparse
tree's wide-alphabet slowdown is consistent with sibling scans. Branch
and cache effects were unmeasured.

## Read the tables

Warm cells show median nanoseconds per input with median absolute deviation
in parentheses. Baseline means expand for summary and set for prefix.
First and warm winners use the paired rule. The inputs are resident and
synthetic. A different edge layout, borrowing keys or reusing allocations
could change the choice.

## Arm

| Task and input | First winner | Warm winner | Warm baseline | Warm radii | Warm tree |
|---|---|---|---:|---:|---:|
| summary tiny 11 | expand | expand | 46.3 (0.1) | 153.9 (1.0) | 168.0 (1.2) |
| summary wide 64 | expand | expand | 264.1 (0.2) | 611.1 (2.8) | 4,143.8 (62.2) |
| summary binary 64 | expand | expand | 336.1 (1.4) | 821.1 (3.1) | 838.3 (2.5) |
| summary equal 64 | unresolved | tree | 1,537.5 (7.9) | 879.3 (1.8) | 765.5 (18.7) |
| summary alternating 64 | expand | unresolved | 874.1 (1.6) | 733.0 (6.5) | 734.0 (2.6) |
| summary wide 4096 | expand | expand | 16,956.0 (38.5) | 33,795.2 (72.6) | 1,282,038.4 (1,217.0) |
| summary binary 4096 | expand | expand | 26,285.2 (82.5) | 57,521.0 (339.3) | 65,695.4 (495.4) |
| summary equal 4096 | radii | tree | 5,523,462.0 (4,564.0) | 53,630.9 (193.1) | 44,885.2 (175.3) |
| summary alternating 4096 | radii | unresolved | 2,508,925.5 (3,283.0) | 42,819.4 (153.4) | 43,038.2 (213.5) |
| prefix tiny 11 | tree | tree | 812.2 (2.9) | n/a | 186.6 (1.2) |
| prefix wide 64 | tree | tree | 7,525.1 (48.6) | n/a | 4,057.6 (63.0) |
| prefix binary 64 | tree | tree | 13,855.5 (98.3) | n/a | 857.5 (6.8) |
| prefix equal 64 | tree | tree | 124,185.5 (966.6) | n/a | 769.8 (1.8) |
| prefix alternating 64 | tree | tree | 66,368.7 (494.4) | n/a | 740.5 (0.7) |
| prefix wide 512 | tree | tree | 269,058.0 (641.5) | n/a | 118,386.0 (198.7) |
| prefix binary 512 | tree | tree | 622,860.0 (2,570.5) | n/a | 5,482.2 (37.4) |
| prefix equal 512 | tree | tree | 25,559,262.5 (50,842.5) | n/a | 5,659.3 (15.4) |
| prefix alternating 512 | tree | tree | 12,691,964.5 (26,532.0) | n/a | 5,420.6 (40.2) |

## x86-64

| Task and input | First winner | Warm winner | Warm baseline | Warm radii | Warm tree |
|---|---|---|---:|---:|---:|
| summary tiny 11 | expand | expand | 40.0 (0.4) | 107.6 (0.7) | 115.0 (2.2) |
| summary wide 64 | unresolved | expand | 199.9 (12.9) | 379.9 (3.4) | 3,858.3 (152.7) |
| summary binary 64 | expand | expand | 394.6 (11.4) | 758.5 (21.1) | 795.8 (34.4) |
| summary equal 64 | unresolved | unresolved | 1,229.5 (13.6) | 663.6 (5.1) | 651.2 (20.4) |
| summary alternating 64 | expand | unresolved | 950.1 (49.0) | 717.3 (12.4) | 694.3 (118.4) |
| summary wide 4096 | expand | expand | 15,014.0 (2,719.2) | 24,862.2 (2,522.3) | 1,497,192.2 (11,109.2) |
| summary binary 4096 | expand | expand | 24,152.5 (1,522.5) | 71,614.0 (2,501.7) | 52,903.1 (1,205.4) |
| summary equal 4096 | radii | unresolved | 6,392,717.0 (207,792.5) | 51,225.1 (2,333.7) | 47,950.7 (1,719.0) |
| summary alternating 4096 | radii | radii | 3,041,128.0 (75,356.5) | 41,374.9 (699.0) | 48,824.6 (1,569.9) |
| prefix tiny 11 | tree | tree | 774.5 (6.0) | n/a | 128.0 (1.5) |
| prefix wide 64 | tree | tree | 6,846.5 (103.9) | n/a | 3,712.7 (40.4) |
| prefix binary 64 | tree | tree | 12,029.5 (148.0) | n/a | 632.1 (6.9) |
| prefix equal 64 | tree | tree | 87,279.3 (1,200.5) | n/a | 649.0 (4.3) |
| prefix alternating 64 | tree | tree | 77,213.2 (1,634.4) | n/a | 1,102.5 (14.1) |
| prefix wide 512 | tree | tree | 511,345.0 (7,697.5) | n/a | 150,188.3 (602.4) |
| prefix binary 512 | tree | tree | 1,303,075.0 (5,169.5) | n/a | 7,014.7 (40.7) |
| prefix equal 512 | tree | tree | 26,950,855.5 (3,201,338.5) | n/a | 7,234.7 (1,112.7) |
| prefix alternating 512 | tree | tree | 8,988,908.0 (27,869.5) | n/a | 4,163.6 (13.0) |
