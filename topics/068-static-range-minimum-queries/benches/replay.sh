#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
out=$(realpath "$1")
mkdir "$out"
flags=(--edition 2024 -C opt-level=3 -C target-cpu=native)
allowed=$(awk '/^Cpus_allowed_list:/ {print $2}' /proc/self/status)
cpu=${allowed%%[-,]*}
{
    hostname
    uname -a
    lscpu
    nproc
    printf 'allowed=%s pinned=%s\n' "$allowed" "$cpu"
    rustc -vV
    printf 'flags=%s\n' "${flags[*]}"
    rustc "${flags[@]}" --print cfg
    python3 --version
} > "$out/environment.txt"
rustc "${flags[@]}" --crate-type lib --crate-name static_range_minimum_queries src/lib.rs -o "$out/libstatic_range_minimum_queries.rlib"
link=(--extern "static_range_minimum_queries=$out/libstatic_range_minimum_queries.rlib")
rustc "${flags[@]}" "${link[@]}" --test tests/contracts.rs -o "$out/contracts"
rustc "${flags[@]}" examples/quick.rs -o "$out/quick"
rustc "${flags[@]}" "${link[@]}" examples/measure.rs -o "$out/measure"
"$out/contracts" > "$out/contracts.txt"
"$out/quick" > "$out/quick.txt"
objdump -d -C "$out/measure" > "$out/linked.asm"
taskset -c "$cpu" python3 benches/run.py "$out/measure" "$out/samples.csv" "$out/summary.json"
(cd "$out" && sha256sum * > SHA256SUMS)
