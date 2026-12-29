#!/usr/bin/env bash
set -euo pipefail
out=$1
mkdir "$out"
out=$(cd "$out" && pwd)
flags=(--edition=2024 -C opt-level=3 -C target-cpu=native)
cc=(rustc +1.99.0)
cpu=$(python3 -c 'import os; print(min(os.sched_getaffinity(0)))')
{
    hostname
    uname -a
    lscpu
    grep Cpus_allowed_list /proc/self/status
    echo "cpu $cpu"
    taskset -c "$cpu" grep Cpus_allowed_list /proc/self/status
    "${cc[@]}" -Vv
    echo "${flags[*]}"
    "${cc[@]}" "${flags[@]}" --print cfg
    "${cc[@]}" "${flags[@]}" --print target-cpus | grep -i "native" || true
    python3 --version
} > "$out/environment"
"${cc[@]}" "${flags[@]}" --crate-type=lib --crate-name topic_093 src/lib.rs -o "$out/libtopic_093.rlib"
build() {
    "${cc[@]}" "${flags[@]}" --extern topic_093="$out/libtopic_093.rlib" "$@"
}
build --test tests/matching.rs -o "$out/tests"
"$out/tests" > "$out/tests.log"
build examples/matching.rs -o "$out/matching"
"$out/matching" > "$out/matching.log"
build benches/replay.rs -o "$out/replay"
objdump -Cd "$out/replay" > "$out/disassembly"
taskset -c "$cpu" python3 -B measurements/run.py "$out/replay" "$out"
python3 -B measurements/reduce.py "$out/times.csv" > "$out/result"
