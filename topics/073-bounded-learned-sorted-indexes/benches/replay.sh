#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
result=${1:?provide an unused output directory}
mkdir "$result"
result=$(cd "$result" && pwd)
compiler=${RUSTC:-rustc}
{
  hostname -f
  uname -a
  lscpu
  nproc
  "$compiler" -Vv
  "$compiler" --print cfg
  python3 --version
  echo 'rustc --edition 2024 -C opt-level=3; generic target; default panic and link'
} > "$result/environment.txt"
sha256sum src/lib.rs examples/demo.rs tests/contracts.rs benches/{portfolio.rs,run.py,replay.sh} > "$result/inputs.sha256"
"$compiler" --edition 2024 --crate-name bounded_learned_sorted_indexes --crate-type rlib -C opt-level=3 src/lib.rs -o "$result/libbounded_learned_sorted_indexes.rlib"
extern="bounded_learned_sorted_indexes=$result/libbounded_learned_sorted_indexes.rlib"
"$compiler" --edition 2024 --test --extern "$extern" tests/contracts.rs -o "$result/contracts"
"$compiler" --edition 2024 --extern "$extern" examples/demo.rs -o "$result/demo"
"$compiler" --edition 2024 --extern "$extern" -C opt-level=3 benches/portfolio.rs -o "$result/portfolio"
"$compiler" --edition 2024 --crate-type rlib -C opt-level=3 --emit asm src/lib.rs -o "$result/library.s"
"$result/contracts" > "$result/contracts.txt"
"$result/demo" > "$result/demo.txt"
sha256sum "$result/portfolio" "$result/library.s" > "$result/linked.sha256"
python3 benches/run.py "$result/portfolio" "$result/measurements" | tee "$result/replay.txt"
