# Measurement record

Run `sh replay.sh` from this topic directory on a Linux host with Rust and
Python 3. This uses edition 2024 and native target settings. It checks the
independent oracle and example before collecting timing samples.

The benchmark source, runner and four workloads are frozen together.

Both Linux hosts ran frozen source commit
`4918769446df3cc42fe203a6a22819ff54f7c789`. Arm used kernel
6.12.115-140.210.amzn2023.aarch64 and Rust 1.98.1. x86-64 used kernel
6.12.115-140.213.amzn2023.x86_64 and Rust 1.99.0. The logs retain CPU and target
details. Compare methods within each host.

Median nanoseconds per call [interquartile range], 12 timed processes per
method and workload. Each host ran 144 timed and 12 discarded processes.

| Shape | Host | Dense | Sweep | Windows | Timetable selection |
|---|---|---:|---:|---:|---|
| tiny | Arm | 306.7 [305.8, 310.7] | 263.4 [261.7, 265.6] | 475.5 [472.9, 477.6] | Sweep |
| tiny | x86-64 | 217.4 [216.3, 219.4] | 188.2 [187.6, 190.7] | 357.3 [352.6, 361.5] | Sweep |
| dense | Arm | 16060.6 [16042.0, 16122.6] | 16256.3 [16212.2, 16334.4] | 16195.5 [16183.0, 16216.8] | Unresolved |
| dense | x86-64 | 11470.7 [11236.5, 11845.5] | 11552.7 [11472.6, 11677.0] | 11179.1 [11021.6, 11469.1] | Unresolved |
| sparse | Arm | 82029.8 [81878.7, 82419.3] | 16851.2 [16702.8, 16948.7] | 16937.3 [16867.2, 17136.8] | Sweep |
| sparse | x86-64 | 66816.8 [66505.7, 67982.9] | 12120.1 [12075.1, 12402.1] | 12402.4 [12138.3, 13205.0] | Sweep |
| windows | Arm | 1997.6 [1982.6, 2009.9] | 1824.4 [1797.0, 1843.4] | 4439.9 [4429.6, 4451.8] | Sweep |
| windows | x86-64 | 1663.1 [1641.8, 1688.5] | 1526.9 [1491.8, 1908.5] | 3851.7 [3833.3, 3968.0] | Unresolved |

The timetable kept 12 starts across all four tasks in tiny; windows kept eight.
All methods kept 72 starts in dense and 49,128 in sparse. In windows the
timetable kept 264 starts. The window pass proved overload. As an independent
check, those 24 tasks require 240 unit-ticks in a 39-tick horizon of capacity 5,
which supplies 195. Every reported process produced the expected summary.
Each host also passed four contracts including exhaustive search on 4,096
deterministic small inputs.

Operation bounds explain why a sparse profile can avoid scanning the empty
horizon. The experiment measures elapsed whole-call cost. Solver search and
the contribution of hardware mechanisms remain unmeasured.
