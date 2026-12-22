# Measurements

Frozen commit 19fada794db3f4e3ef070199f32dcddf74fb4230 includes the plan,
source and runner. The receipt records archive paths relative to the
external evidence store, host aliases, kernel text without the host name,
hashes and compiler identity. Both Linux runs used logical CPU 0, Rust
1.99.0, edition 2024, -O and -C target-cpu=native. Arm had 64 CPUs,
part 0xd40 r1p1, kernel 6.12.120-145.219. Intel Xeon Platinum 8488C had
192 logical CPUs, kernel 6.12.120-145.220. Each raw environment records
the full target features. Both transfers, all source and archive entries,
test results, ordered schedules and reductions were verified.

From the topic directory on Linux with Python 3.9+, Rust 1.99.0 via rustup,
a C toolchain, objdump and taskset, use a fresh output directory.

```sh
bash measurements/native.sh /tmp/nearest-086-run
python3 -B measurements/analyze.py /tmp/nearest-086-run
```

Read arm.txt and x86.txt as median microseconds [lower quartile, upper
quartile] across ten fresh processes per label. First includes construction,
one query and drop. Build is a second build with the index retained.
Warm is per query. Control repeats scan. Each host ran 1,200 processes.
A choice requires at least 10% lower median paired time and eight of ten
wins against each rival. No identical-scan pair passed that threshold.

| Workload | Warm choice on both hosts unless specified |
|---|---|
| Tied distances, every size and dimension | Scan |
| 64 uniform, 2 coordinates | Box |
| 64 uniform, 8 coordinates | Scan on x86, unresolved on Arm |
| 64 clustered, 32 coordinates | Ball |
| Other 64-row inputs | Unresolved |
| 4096 uniform or clustered, 2 coordinates, k=1 or 16 | Box |
| 4096 clustered, 8 coordinates, k=1 | Pivot |
| 4096 uniform, 32 coordinates, k=1 or 16 | Scan |
| Remaining 4096-row inputs | Unresolved |

All 48 first calls selected scan. For 4096 clustered rows, two coordinates
and one hit, warm scan and box took 11.448 and 0.249 microseconds on Arm,
12.901 and 0.221 on x86. A box build took 263.909 and 179.229 microseconds
respectively. Dividing those medians by the per-query savings suggests about
24 and 15 queries to repay the build. This estimate omits final index drop
and assumes warm query costs. The crossover itself was not timed.

In counts.txt each block starts with shape, n, dimensions and k. The four
method rows give scores, child bounds, skipped subtrees and retained index
capacity in bytes for 32 queries. Both hosts agreed. In the clustered
example, boxes scored 608 rows versus 131072 for scan, testing 538 bounds.
With 4096 uniform rows and 32 coordinates, all trees scored all 131072
rows and tested 16320 bounds. In the linked 32-coordinate search routine
Arm uses sabd and x86 uses vpminsw, vpmaxsw and vpsubw. These are observed
vector operations. Their contribution to elapsed time remains unmeasured.

The allocation files give whole-process wrapped request counts and requested
bytes after the label. The empty arm generates inputs. Other profiles include
two constructions, one first query and 64 warmup queries. In the clustered
example, both machines recorded 13 empty, 78 scan and 96 box requests.
The box index retained 65536 heap bytes. Counts include runtime work.
Cumulative requested bytes differ from peak live memory.
