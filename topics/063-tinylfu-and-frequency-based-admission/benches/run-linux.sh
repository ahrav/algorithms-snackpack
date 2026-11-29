#!/usr/bin/env bash
# Build and run one exact-source campaign from the containing workspace.
set -euo pipefail
topic="$(cd "$(dirname "$0")/.." && pwd)"
result_dir="$(mkdir -p "$1" && cd "$1" && pwd)"
cd "$topic"

{
  hostname
  uname -a
  lscpu
  awk '/^Cpus_allowed_list:/{print}' /proc/self/status
  rustc -vV
  cargo -vV
  python3 --version
  export RUSTFLAGS="-C target-cpu=native"
  printf '%s\n' "$RUSTFLAGS"
  rustc --print cfg -C target-cpu=native
} > "$result_dir/environment.txt"
export RUSTFLAGS="-C target-cpu=native"

cargo test --release 2>&1 | tee "$result_dir/tests.txt"
cargo run --quiet --release --example witness | tee "$result_dir/witness.txt"
cargo bench --bench replay --no-run --message-format=json > "$result_dir/build.jsonl"
binary="$(python3 - "$result_dir/build.jsonl" <<'PY'
import json
import sys
with open(sys.argv[1]) as stream:
    builds = (json.loads(line) for line in stream)
    print(next(x["executable"] for x in builds if x.get("executable")
               and x["target"]["name"] == "replay"))
PY
)"
sha256sum "$binary" | tee "$result_dir/image.sha256"
objdump --version | head -1 > "$result_dir/disassembler.txt"
objdump -Cd "$binary" | gzip -c > "$result_dir/image.disassembly.gz"
python3 benches/replay.py "$result_dir" --binary "$binary" | tee "$result_dir/replay.txt"
