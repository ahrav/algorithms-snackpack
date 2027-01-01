#!/usr/bin/env bash
set -euo pipefail
mkdir "$1"
out=$(cd "$1" && pwd)
cpu=$(awk '/Cpus_allowed_list/ {print $2}' /proc/self/status | cut -d, -f1 | cut -d- -f1)
compiler=(rustc +1.93.0 --edition 2024 -C opt-level=3 -C target-cpu=native)
{
 hostname; uname -a; lscpu; head -20 /proc/cpuinfo; grep Cpus_allowed_list /proc/self/status
 cc --version; echo "cpu=$cpu"; echo "${compiler[*]}"; rustc +1.93.0 -Vv
 "${compiler[@]}" --print cfg
} > "$out/environment"
"${compiler[@]}" --crate-name topic_096 --crate-type lib src/lib.rs -o "$out/libtopic_096.rlib"
compiler+=(--extern "topic_096=$out/libtopic_096.rlib")
"${compiler[@]}" --test tests/contracts.rs -o "$out/tests"
"$out/tests" > "$out/contracts"
"${compiler[@]}" examples/trip.rs -o "$out/trip"
"$out/trip" > "$out/example"
"${compiler[@]}" benches/replay.rs -o "$out/replay"
objdump -Cd "$out/replay" > "$out/code"
export PYTHONDONTWRITEBYTECODE=1
cc -fPIC -O2 -Wall -Wextra -Werror -c measurements/alloc.c -o "$out/alloc.o"
"${compiler[@]}" benches/replay.rs -C "link-arg=$out/alloc.o" \
    -C link-arg=-Wl,--wrap=malloc,--wrap=calloc,--wrap=realloc -o "$out/probe"
for tag in D ID Sep; do
    for repeat in 0 1; do
        taskset -c "$cpu" "$out/probe" 576 far "$tag" "$repeat" \
            > "$out/work-$tag-$repeat" 2> "$out/alloc-$tag-$repeat"
    done
done
taskset -c "$cpu" python3 measurements/run.py "$out"
python3 measurements/reduce.py "$out" > "$out/decisions.json"
