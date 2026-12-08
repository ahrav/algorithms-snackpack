#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
mkdir -p bin
rustc --edition=2024 -C opt-level=3 -C target-cpu=native --crate-type=lib \
  --crate-name minimal_perfect_hashing src/lib.rs -o bin/libminimal_perfect_hashing.rlib
rustc --edition=2024 -C opt-level=3 -C target-cpu=native benches/portfolio.rs \
  --extern minimal_perfect_hashing=bin/libminimal_perfect_hashing.rlib -o bin/portfolio
