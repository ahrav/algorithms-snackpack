#!/usr/bin/env bash
set -euo pipefail
if [ $# -ne 1 ]; then
  echo "usage: bash native.sh NEW_OUTPUT_DIRECTORY" >&2
  exit 2
fi
unset CDPATH
mkdir -- "$1"
out=$(cd -- "$1" && pwd)
cd -- "$(dirname -- "$0")/.."
export RUSTUP_TOOLCHAIN=1.99.0
cpu=$(python3 -c 'import os; print(min(os.sched_getaffinity(0)))')
flags=(--edition=2024 -O -C target-cpu=native)
{
  hostname; uname -a; lscpu; grep Cpus_allowed_list /proc/self/status
  rustc --print target-cpus | sed -n "1,2p"
  echo "CPU $cpu"; rustc -Vv; rustc --print cfg -C target-cpu=native
  cc --version; python3 -V; printf '%s\n' "${flags[*]}"
} > "$out/environment"
rustc "${flags[@]}" --crate-name topic_085 --crate-type lib src/lib.rs -o "$out/libtopic_085.rlib"
link=(--extern "topic_085=$out/libtopic_085.rlib")
rustc "${flags[@]}" "${link[@]}" --test tests/agreement.rs -o "$out/tests"
"$out/tests" > "$out/tests.log"
rustc "${flags[@]}" "${link[@]}" examples/trace.rs -o "$out/demo"
"$out/demo" > "$out/demo.log"
rustc "${flags[@]}" "${link[@]}" benches/paths.rs -o "$out/paths"
cc -Wall -Wextra -Werror -fPIC -O2 -c measurements/alloc.c -o "$out/alloc.o"
rustc "${flags[@]}" "${link[@]}" benches/paths.rs -C link-arg="$out/alloc.o" \
  -C link-arg=-Wl,--wrap=malloc,--wrap=calloc,--wrap=realloc -o "$out/profile"
objdump -Cd "$out/paths" > "$out/disassembly"
summary=$(taskset -c "$cpu" python3 -B measurements/run.py "$out")
printf '%s\n' "$summary" | tee "$out/summary"
