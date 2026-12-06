#!/usr/bin/env bash
# Compile and run the topic from a regular checkout or its path-limited archive.
set -euo pipefail

topic=$(cd "$(dirname "$0")/.." && pwd)
root=${1:?supply a fresh output directory}
mkdir "$root"
root=$(cd "$root" && pwd)
cd "$topic"

{
    hostname
    uname -a
    if command -v lscpu >/dev/null; then
        lscpu
        nproc
        awk -F ': ' '/^Cpus_allowed_list/ { print $0 }' /proc/self/status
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
    printf '%s\n' 'rustc --edition=2024 -C opt-level=3 -C target-cpu=native'
    rustc -C target-cpu=native --print cfg
} > "$root/environment.txt"
hash_files() {
    if command -v sha256sum >/dev/null; then
        sha256sum "$@"
    else
        shasum -a 256 "$@"
    fi
}
hash_files src/lib.rs examples/measure.rs examples/trace.rs tests/contracts.rs benches/run.py benches/replay.sh > "$root/source.sha256"
flags=(--edition=2024 -D warnings -C opt-level=3 -C target-cpu=native)
rustc "${flags[@]}" --crate-name succinct_bitvector_rank_and_select --crate-type rlib \
    src/lib.rs -o "$root/libsuccinct_bitvector_rank_and_select.rlib"
for example in measure trace; do
    rustc "${flags[@]}" -L "$root" --extern succinct_bitvector_rank_and_select \
        "examples/$example.rs" -o "$root/$example"
done
rustc "${flags[@]}" --test -L "$root" --extern succinct_bitvector_rank_and_select \
    tests/contracts.rs -o "$root/contracts"
"$root/contracts" > "$root/contracts.txt"
"$root/trace" > "$root/trace.txt"
hash_files "$root/measure" "$root/trace" "$root/contracts" > "$root/binary.sha256"
if command -v objdump >/dev/null; then
    objdump -Cd "$root/measure" > "$root/linked-disassembly.txt"
fi
python3 benches/run.py "$root/measure" "$root"
