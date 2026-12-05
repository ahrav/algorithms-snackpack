#!/bin/bash
set -euo pipefail
kit=$(cd "$(dirname "$0")/.." && pwd)
dest=$(cd "$1" && pwd)
shift
cd "$kit"
rustc_bin="${RUSTC:-rustc}"
flags=(--edition=2024 -C opt-level=3 -C target-cpu=native)
{
    hostname -f 2>/dev/null || hostname
    uname -a
    if [ -r /proc/cpuinfo ]; then
        lscpu
        sed -n '/^Cpus_allowed_list/p' /proc/self/status
    fi
    "$rustc_bin" -Vv
    python3 -V
    printf 'flags: %s\n' "${flags[*]}"
    "$rustc_bin" "${flags[@]}" --print cfg
} > "$dest/environment.txt"
"$rustc_bin" "${flags[@]}" --crate-name wavelet_trees_and_matrices --crate-type rlib src/lib.rs -o "$dest/libwavelet_trees_and_matrices.rlib"
link=(--extern "wavelet_trees_and_matrices=$dest/libwavelet_trees_and_matrices.rlib")
"$rustc_bin" "${flags[@]}" --test tests/contracts.rs "${link[@]}" -o "$dest/contracts"
"$dest/contracts" | tee "$dest/contracts.txt"
"$rustc_bin" "${flags[@]}" examples/trace.rs "${link[@]}" -o "$dest/trace"
"$dest/trace" | tee "$dest/trace.txt"
"$rustc_bin" "${flags[@]}" examples/measure.rs "${link[@]}" -o "$dest/measure"
if command -v objdump >/dev/null; then
    objdump -d -C "$dest/measure" | awk '
        /<(wavelet_trees_and_matrices::|measure::)/ && /^[[:xdigit:]]/ { routine=$0 }
        /^[[:xdigit:]]/ && !/<(wavelet_trees_and_matrices::|measure::)/ { routine="" }
        routine != "" && /popcnt|[[:space:]]cnt[[:space:]]/ { print routine; print }
    ' > "$dest/popcount-instructions.txt"
fi
python3 benches/run.py "$dest/measure" "$dest/run" "$@" | tee "$dest/run.txt"
