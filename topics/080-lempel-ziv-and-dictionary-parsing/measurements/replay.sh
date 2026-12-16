#!/bin/sh
set -eu
out=${1:?supply a fresh output directory}
mkdir -- "$out"
out=$(cd -- "$out" && pwd)
cd -- "$(dirname -- "$0")/.."
rustc --edition=2024 -C opt-level=3 -C target-cpu=native --crate-name topic_080_lempel_ziv --crate-type rlib src/lib.rs -o "$out/libtopic_080_lempel_ziv.rlib"
rustc --edition=2024 -C opt-level=3 -C target-cpu=native examples/portfolio.rs --extern topic_080_lempel_ziv="$out/libtopic_080_lempel_ziv.rlib" -o "$out/portfolio"
rustc --edition=2024 -C opt-level=3 -C target-cpu=native --test tests/contracts.rs --extern topic_080_lempel_ziv="$out/libtopic_080_lempel_ziv.rlib" -o "$out/contracts"
"$out/contracts" > "$out/tests.log"
rustc --edition=2024 examples/trace.rs --extern topic_080_lempel_ziv="$out/libtopic_080_lempel_ziv.rlib" -o "$out/trace"
"$out/trace" > "$out/trace.log"
rustc --edition=2024 -C opt-level=3 -C target-cpu=native --crate-name topic_080_lempel_ziv --crate-type rlib --emit=asm src/lib.rs -o "$out/library.s"
sha256sum src/lib.rs tests/contracts.rs examples/*.rs measurements/run.py measurements/replay.sh > "$out/inputs.sha256"
python3 measurements/run.py --binary "$out/portfolio" --out "$out" --flags='--edition=2024 -C opt-level=3 -C target-cpu=native'
