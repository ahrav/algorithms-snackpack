#!/usr/bin/env bash
set -euo pipefail
output=${1:?supply a fresh output directory}
here=$(cd -- "$(dirname -- "$0")/.." && pwd)
dependency="$here/../074-suffix-arrays-and-lcp"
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
    taskset -pc "$$"
  fi
} > "$output/environment.txt"

rustc "${flags[@]}" --crate-name suffix_arrays_and_lcp --crate-type rlib \
  "$dependency/src/lib.rs" -o "$output/libsuffix_arrays_and_lcp.rlib"
rustc "${flags[@]}" --crate-name topic_075_fm_index_and_backward_search --crate-type rlib \
  --extern "suffix_arrays_and_lcp=$output/libsuffix_arrays_and_lcp.rlib" -L "$output" \
  "$here/src/lib.rs" -o "$output/libtopic_075_fm_index_and_backward_search.rlib"
link=(-L "$output" --extern "topic_075_fm_index_and_backward_search=$output/libtopic_075_fm_index_and_backward_search.rlib")
rustc "${flags[@]}" "${link[@]}" --test "$here/tests/contracts.rs" -o "$output/contracts"
rustc "${flags[@]}" "${link[@]}" "$here/benches/portfolio.rs" -o "$output/portfolio"
rustc "${flags[@]}" "${link[@]}" "$here/examples/banana.rs" -o "$output/banana"
"$output/contracts" > "$output/contracts.txt"
"$output/banana" > "$output/banana.txt"

if [[ $(uname -s) == Linux ]]; then
  objdump -d --demangle "$output/portfolio" > "$output/disassembly.txt"
  cpu=$(python3 -c 'import os; print(min(os.sched_getaffinity(0)))')
  taskset -c "$cpu" python3 "$here/measurements/run.py" "$output/portfolio" "$output"
else
  python3 "$here/measurements/run.py" "$output/portfolio" "$output"
fi
