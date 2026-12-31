#!/usr/bin/env bash
set -euo pipefail
mkdir "$1"
out=$(cd "$1" && pwd)
cpu=$(awk '/Cpus_allowed_list/ {print $2}' /proc/self/status | cut -d, -f1 | cut -d- -f1)
compiler=(rustc +1.93.0 --edition 2024 -C opt-level=3 -C target-cpu=native)
{
 hostname; uname -a; lscpu; head -20 /proc/cpuinfo; grep Cpus_allowed_list /proc/self/status
 echo "cpu=$cpu"; echo "${compiler[*]}"; rustc +1.93.0 -Vv
 "${compiler[@]}" --print cfg
} > "$out/environment"
"${compiler[@]}" --crate-name topic_095 --crate-type lib src/lib.rs -o "$out/libtopic_095.rlib"
compiler+=(--extern "topic_095=$out/libtopic_095.rlib")
"${compiler[@]}" --test tests/contracts.rs -o "$out/tests"
"$out/tests" > "$out/contracts"
"${compiler[@]}" examples/pairs.rs -o "$out/pairs"
"$out/pairs" > "$out/example"
"${compiler[@]}" benches/replay.rs -o "$out/replay"
objdump -Cd "$out/replay" > "$out/code"
taskset -c "$cpu" python3 measurements/run.py "$out"
python3 measurements/reduce.py "$out" > "$out/decisions.json"
