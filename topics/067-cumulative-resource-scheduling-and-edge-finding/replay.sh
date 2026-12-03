#!/bin/sh
set -eu
printf 'Host and build metadata\n'
hostname
uname -smr
lscpu | sed -n '/^Architecture:/p; /^CPU(s):/p; /^Model name:/p'
nproc
rustc -vV
printf 'rustc flags: --edition 2024 -C opt-level=3 -C target-cpu=native\n'
rustc --print cfg -C target-cpu=native
mkdir -p build
rustc --edition 2024 -C opt-level=3 -C target-cpu=native \
  --crate-name cumulative_scheduling --crate-type rlib src/lib.rs -o build/libcumulative_scheduling.rlib
for name in contracts schedule propagation-bench; do
  case "$name" in
    contracts) set -- --test tests/contracts.rs ;;
    schedule) set -- examples/schedule.rs ;;
    propagation-bench) set -- src/bin/propagation-bench.rs ;;
  esac
  rustc --edition 2024 -C opt-level=3 -C target-cpu=native "$@" \
    --extern cumulative_scheduling=build/libcumulative_scheduling.rlib -o "build/$name"
done
build/contracts
build/schedule
python3 bench.py ./build/propagation-bench > samples.csv
python3 bench.py --report samples.csv
