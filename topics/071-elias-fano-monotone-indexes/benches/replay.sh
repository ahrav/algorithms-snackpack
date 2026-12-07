#!/usr/bin/env bash
# Compile and run a regular checkout or the path-limited committed archive.
set -euo pipefail
topic=$(cd "$(dirname "$0")/.." && pwd)
root=${1:?supply a fresh output directory}
mkdir "$root"
root=$(cd "$root" && pwd)
cd "$topic"

hash_files() {
    if command -v sha256sum >/dev/null; then
        sha256sum "$@"
    else
        shasum -a 256 "$@"
    fi
}
flags=(--edition=2024 -D warnings -C opt-level=3 -C target-cpu=native)
{
    hostname -f
    uname -a
    if command -v lscpu >/dev/null; then
        lscpu
        nproc
        awk '/^Cpus_allowed_list/ { print }' /proc/self/status
        for field in machine family soc_id; do
            field_file="/sys/devices/soc0/$field"
            if [[ -r "$field_file" ]]; then
                printf '%s: ' "$field"
                cat "$field_file"
            fi
        done
    fi
    rustc -vV
    python3 --version
    printf 'rustc %s\n' "${flags[*]}"
    rustc -C target-cpu=native --print cfg
} > "$root/environment.txt"
hash_files src/lib.rs examples/demo.rs examples/measure.rs tests/contracts.rs \
    benches/run.py benches/replay.sh > "$root/source.sha256"
rustc "${flags[@]}" --crate-name elias_fano_monotone_indexes --crate-type rlib \
    src/lib.rs -o "$root/libelias_fano_monotone_indexes.rlib"
for example in demo measure; do
    rustc "${flags[@]}" -L "$root" --extern elias_fano_monotone_indexes \
        "examples/$example.rs" -o "$root/$example"
done
rustc "${flags[@]}" --test -L "$root" --extern elias_fano_monotone_indexes \
    tests/contracts.rs -o "$root/contracts"
"$root/contracts" > "$root/contracts.txt"
"$root/demo" > "$root/demo.txt"
(
    cd "$root"
    hash_files measure demo contracts > binary.sha256
)
if command -v objdump >/dev/null; then
    objdump -Cd "$root/measure" | gzip -c > "$root/linked-disassembly.txt.gz"
fi
python3 benches/run.py "$root/measure" "$root" | tee "$root/run.log"
(
    cd "$root"
    hash_files fixtures/*.fixture samples.jsonl summary.json > run.sha256
)
