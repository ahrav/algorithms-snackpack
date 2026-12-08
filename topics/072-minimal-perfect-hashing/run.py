#!/usr/bin/env python3
"""Generate fixed fixtures, verify exact answers, and retain paired samples."""

import hashlib
import itertools
import json
import os
from pathlib import Path
import random
import statistics
import struct
import subprocess
import sys

METHODS = ("sorted", "peeling", "splitting")
PHASES = ("build_ns", "first_ns", "warm_ns_per_query", "drop_ns", "first_use_ns")
WORKLOADS = (
    ("tiny-mixed", 16, 32, 50, False, False),
    ("medium-hit", 4096, 1024, 100, False, False),
    ("medium-miss", 4096, 1024, 0, False, False),
    ("large-mixed", 131072, 4096, 50, False, False),
    ("large-hot", 131072, 4096, 90, True, True),
)


def sha(path):
    with path.open("rb") as stream:
        return hashlib.sha256(stream.read()).hexdigest()


def fixture(path, n, q, hit, gapped, hot):
    rng = random.Random(602072 + n)
    if gapped:
        keys = [i * (1 << 40) for i in range(n)]
    else:
        keys = [((i * 0xd6e8feb86659fd93) << 1) % (1 << 64) for i in range(n)]
    entries = [(key, (i * 97 ^ 0xffff_ffff_ffff_00ff)) for i, key in enumerate(keys)]
    rng.shuffle(entries)
    count = q * hit // 100
    refs = [keys[rng.randrange(64 if hot else n)] for _ in range(q)]
    queries = [key if i < count else key | 1 for i, key in enumerate(refs)]
    rng.shuffle(queries)
    with path.open("wb") as stream:
        for key, value in entries:
            stream.write(struct.pack("<QQ", key, value))
        stream.write(struct.pack("<" + "Q" * len(queries), *queries))
    oracle = dict(entries)
    expected = [str(oracle[key]) if key in oracle else "-" for key in queries]
    return expected


def one(binary, method, path, n, expected):
    output = subprocess.check_output([binary, method, str(path), str(n)], text=True).splitlines()
    if output[1:] != expected:
        raise ValueError(f"exact membership/value mismatch for {method} {path}")
    build, first, warm, drop, heap, trials, repeats = map(int, output[0].split())
    return dict(build_ns=build, first_ns=first, warm_ns_per_query=warm / (len(expected) * repeats),
                drop_ns=drop, heap_bytes=heap, seed_trials=trials, repeats=repeats,
                first_use_ns=build + first + drop, checked=len(expected))


def analyze(records):
    result = {}
    for name, *_ in WORKLOADS:
        rows = [row for row in records if row["shape"] == name]
        summary = {}
        blocks = sorted({r["block"] for r in rows if r["kind"] == "paired"})
        series = {
            method: [next(r for r in rows if r["kind"] == "paired" and r["block"] == i
                          and r["method"] == method) for i in blocks]
            for method in METHODS
        }
        for phase in PHASES:
            samples = {method: [r[phase] for r in series[method]] for method in METHODS}
            summary[phase] = {
                "med_min_max": {m: [statistics.median(v), min(v), max(v)] for m, v in samples.items()},
                "winner": next((m for m in METHODS if all(
                    all(x < 0.95 * y for x, y in zip(samples[m], samples[r]))
                    for r in METHODS if r != m)), "unresolved"),
            }
        summary["heap_bytes"] = {m: sorted({r["heap_bytes"] for r in series[m]}) for m in METHODS}
        summary["seed_trials"] = {m: sorted({r["seed_trials"] for r in series[m]}) for m in METHODS}
        aa = [r for r in rows if r["kind"] == "aa"]
        for phase in ("warm_ns_per_query", "first_use_ns"):
            ratios = [aa[i + 1][phase] / aa[i][phase] for i in range(0, len(aa), 2)]
            summary[phase]["aa_min_max"] = [min(ratios), max(ratios)] if ratios else []
        result[name] = summary
    return result


def run(binary, out, smoke):
    out.mkdir(parents=True, exist_ok=False)
    orders = list(itertools.permutations(METHODS))
    schedule = orders[:1] if smoke else orders + list(reversed(orders))
    metadata = {"binary_sha256": sha(Path(binary)), "cpu_affinity": sorted(os.sched_getaffinity(0))
                if hasattr(os, "sched_getaffinity") else [], "fixtures": {}}
    records = []
    with (out / "samples.jsonl").open("w") as stream:
        for name, n, q, hit, gapped, hot in WORKLOADS[:1] if smoke else WORKLOADS:
            path = out / (name + ".bin")
            expected = fixture(path, n, q, hit, gapped, hot)
            metadata["fixtures"][name] = dict(sha256=sha(path), keys=n, queries=q, hits=q * hit // 100)
            assignments = [("discard", -1, METHODS)] if not smoke else []
            for block, order in enumerate(schedule):
                assignments.append(("paired", block, order))
                if not smoke and block % 2 == 1:
                    assignments.append(("aa", block, ["sorted", "sorted"]))
            for kind, block, order in assignments:
                for position, method in enumerate(order):
                    row = one(binary, method, path, n, expected)
                    row.update(shape=name, kind=kind, block=block, position=position, method=method)
                    records.append(row)
                    stream.write(json.dumps(row) + "\n")
                    stream.flush()
    (out / "manifest.json").write_text(json.dumps(metadata, indent=2) + "\n")
    if not smoke:
        (out / "summary.json").write_text(json.dumps(analyze(records), indent=2) + "\n")
    print(f"{len(records)} processes, {sum(r['checked'] for r in records)} exact answers")


if __name__ == "__main__":
    run(str(Path(sys.argv[1]).resolve()), Path(sys.argv[2]), "--smoke" in sys.argv[3:])
