#!/bin/sh
set -eu
topic=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$topic"
mkdir native-build
hostname > native-build/hostname.txt
uname -a > native-build/uname.txt
lscpu > native-build/lscpu.txt
rustc -Vv > native-build/compiler.txt
rustc --print cfg -C target-cpu=native > native-build/features.txt
find src tests examples measurements -type f ! -path '*/__pycache__/*' -print | sort | xargs sha256sum > native-build/source.sha256
rustc --edition=2024 -O -C target-cpu=native --crate-name topic_081 --crate-type rlib src/lib.rs -o native-build/libtopic_081.rlib
rustc --edition=2024 -O -C target-cpu=native --crate-name topic_081 --emit asm --crate-type rlib src/lib.rs -o native-build/library.s
for name in bench trace vectors; do
    rustc --edition=2024 -O -C target-cpu=native "examples/$name.rs" --extern topic_081=native-build/libtopic_081.rlib -o "native-build/$name"
done
rustc --edition=2024 -O -C target-cpu=native --test tests/contracts.rs --extern topic_081=native-build/libtopic_081.rlib -o native-build/contracts
native-build/contracts > native-build/tests.txt
native-build/trace > native-build/trace.txt
native-build/vectors > native-build/vectors.txt
python3 measurements/oracle.py < native-build/vectors.txt > native-build/oracle.txt
sha256sum native-build/bench native-build/contracts native-build/libtopic_081.rlib > native-build/binaries.sha256
python3 measurements/run.py --binary native-build/bench --out native-build/campaign
sha256sum -c native-build/source.sha256 > native-build/source-verification.txt
