#!/usr/bin/env bash
set -euo pipefail
output=${1:?supply a fresh output directory}
here=$(cd -- "$(dirname -- "$0")/.." && pwd)
mkdir -- "$output"
output=$(cd -- "$output" && pwd)
flags=(--edition=2024 -C opt-level=3 -C target-cpu=native)

{
  hostname -f
  uname -a
  rustc -Vv
  printf 'flags=%s\n' "${flags[*]}"
  rustc "${flags[@]}" --print cfg
  if [[ $(uname -s) == Linux ]]; then
    nproc
    lscpu
    grep -m 1 -E "CPU part|model name" /proc/cpuinfo || true
    taskset -pc "$$"
  fi
} > "$output/environment.txt"

name=suffix_automata_and_substring_indexing
rustc "${flags[@]}" --crate-name "$name" --crate-type rlib "$here/src/lib.rs" -o "$output/lib$name.rlib"
link=(--extern "$name=$output/lib$name.rlib")
rustc "${flags[@]}" "${link[@]}" --test "$here/tests/contracts.rs" -o "$output/contracts"
rustc "${flags[@]}" "${link[@]}" "$here/benches/portfolio.rs" -o "$output/portfolio"
rustc "${flags[@]}" "${link[@]}" "$here/examples/split.rs" -o "$output/split"
"$output/contracts" > "$output/contracts.txt"
"$output/split" > "$output/split.txt"

if [[ $(uname -s) == Linux ]]; then
  objdump -d --demangle "$output/portfolio" > "$output/disassembly.txt"
  cpu=$(python3 -c 'import os; print(min(os.sched_getaffinity(0)))')
  taskset -c "$cpu" python3 "$here/measurements/run.py" "$output/portfolio" "$output"
else
  python3 "$here/measurements/run.py" "$output/portfolio" "$output"
fi
