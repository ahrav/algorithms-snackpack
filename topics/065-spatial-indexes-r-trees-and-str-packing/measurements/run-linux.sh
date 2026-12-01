#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C
{
  hostname -f
  uname -srmv
  lscpu
  nproc
  taskset -pc "$$"
  rustc +1.93.0 -vV
  rustc +1.93.0 --print cfg -C opt-level=3
  python3 --version
  printf '%s\n' 'rustc: default target, --edition=2024 -C opt-level=3 -C debuginfo=1'
} > environment.txt
sha256sum -c SOURCE.sha256
mkdir -p image
flags=(--edition=2024 -C opt-level=3 -C debuginfo=1)
rustc +1.93.0 "${flags[@]}" --crate-name spatial_indexes --crate-type rlib src/lib.rs -o image/libspatial_indexes.rlib
ext=(--extern spatial_indexes=image/libspatial_indexes.rlib)
rustc +1.93.0 "${flags[@]}" "${ext[@]}" benches/replay.rs -o image/replay
rustc +1.93.0 "${flags[@]}" "${ext[@]}" examples/witness.rs -o image/witness
rustc +1.93.0 "${flags[@]}" "${ext[@]}" --test tests/contracts.rs -o image/contracts
sha256sum image/* > binaries.sha256
image/witness > example.txt
image/contracts > contracts.txt
python3 measurements/run.py image/replay
objdump -Cd image/replay | gzip -c > replay-disassembly.gz
if command -v perf >/dev/null; then
  perf stat -e cycles,instructions,branches,branch-misses -- image/replay clustered str > perf.txt 2>&1 || true
fi
