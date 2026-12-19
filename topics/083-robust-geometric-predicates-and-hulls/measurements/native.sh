#!/usr/bin/env bash
# Run in the topic directory. Supply an unused output path on Linux.
set -euo pipefail
mkdir "$1"
dest=$(cd "$1" && pwd)
cpu=$(python3 -c 'import os; print(sorted(os.sched_getaffinity(0))[2:3][0] if len(os.sched_getaffinity(0))>2 else min(os.sched_getaffinity(0)))')
flags=(--edition=2024 -C opt-level=3 -C target-cpu=native -D warnings)
{
    hostname; uname -a; lscpu; head -26 /proc/cpuinfo; grep Cpus_allowed_list /proc/self/status
    rustc -Vv; cargo -V; python3 -V
    echo "${flags[@]}"; rustc "${flags[@]}" --print cfg
    taskset -c "$cpu" python3 -c 'import os; print("Pinned CPUs", sorted(os.sched_getaffinity(0)))'
} > "$dest/environment"
rustc "${flags[@]}" --crate-name topic_083 --crate-type lib src/lib.rs -o "$dest/libtopic_083.rlib"
flags+=(--extern "topic_083=$dest/libtopic_083.rlib")
rustc "${flags[@]}" --test tests/contracts.rs -o "$dest/tests"
"$dest/tests" > "$dest/test.log"
rustc "${flags[@]}" examples/trace.rs -o "$dest/trace"
"$dest/trace" >> "$dest/test.log"
rustc "${flags[@]}" benches/paths.rs -o "$dest/paths"
sha256sum "$dest/paths" > "$dest/image.sha256"
objdump -dC "$dest/paths" > "$dest/assembly"
taskset -c "$cpu" python3 measurements/run.py "$dest" > "$dest/results.csv"
sha256sum -c "$dest/image.sha256"
