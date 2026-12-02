#!/usr/bin/env bash
set -euo pipefail

topic=$(cd "$1" && pwd)
output=$(mkdir -p "$2" && cd "$2" && pwd)
flags=(--edition 2024 -C opt-level=3 -C target-cpu=native)
{
    hostname
    uname -a
    nproc
    lscpu
    rustc +1.93.0 -vV
    printf 'flags: %s\n' "${flags[*]}"
    rustc +1.93.0 "${flags[@]}" --print cfg
    python3 -V
} > "$output/host.txt"
cd "$topic"
rustc +1.93.0 "${flags[@]}" --crate-name incremental_multiset --crate-type rlib \
    --emit "link=$output/libincremental_multiset.rlib,asm=$output/library.s" src/lib.rs
link=(--extern "incremental_multiset=$output/libincremental_multiset.rlib")
rustc +1.93.0 "${flags[@]}" "${link[@]}" --test tests/contracts.rs -o "$output/contracts"
rustc +1.93.0 "${flags[@]}" "${link[@]}" examples/witness.rs -o "$output/witness"
rustc +1.93.0 "${flags[@]}" "${link[@]}" benches/replay.rs -o "$output/replay"
sha256sum "$output"/{replay,witness,contracts,library.s,libincremental_multiset.rlib} > "$output/binaries.sha256"
"$output/contracts" | tee "$output/contracts.txt"
"$output/witness" | tee "$output/witness.txt"
python3 measurements/replay.py "$output/replay" "$output"
