#!/usr/bin/env python3
"""Order-balanced process replay with an independent Python oracle."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import random
import statistics
import subprocess
import time

CANDIDATES = ["sort", "select", "tree", "matrix"]
ORDERS = [(0, 1, 3, 2), (1, 2, 0, 3), (2, 3, 1, 0), (3, 0, 2, 1)]
# name, elements, width, alphabet bound, skew, query mix
SHAPES = [
    ("tiny-quantile", 128, 8, 4, False, "q"),
    ("narrow-quantile", 8192, 8, 256, False, "q"),
    ("wide-quantile", 8192, 2048, 256, False, "q"),
    ("wide-quantile-skew", 8192, 2048, 256, True, "q"),
    ("full-span-mixed", 8192, 8192, 4, True, "qrf"),
    ("large-alphabet-mixed", 131072, 2048, 4096, False, "qrf"),
    ("large-alphabet-mixed-skew", 131072, 2048, 4096, True, "qrf"),
    ("narrow-counts", 131072, 8, 4096, True, "rf"),
]
MEASURED_ROUNDS = 8
QUERY_COUNT = 96
REPEATS = 8

def fixture(shape):
    name, size, width, alphabet, skew, mix = shape
    rng = random.Random(52969)
    values = [
        0 if skew and rng.randrange(10) else rng.randrange(alphabet)
        for _ in range(size)
    ]
    # Keep declared endpoint codes in both distributions.
    values[0], values[-1] = 0, alphabet - 1
    lines = [f"{size} {alphabet} {QUERY_COUNT}", " ".join(map(str, values))]
    expected = []
    for i in range(QUERY_COUNT):
        left = rng.randrange(size - width + 1)
        right = left + width
        operation = mix[i % len(mix)]
        if operation == "q":
            k = [0, width // 2, width - 1][i % 3]
            lines.append(f"q {left} {right} {k}")
            expected.append(sorted(values[left:right])[k])
        elif operation == "r":
            value = rng.choice([0, rng.randrange(alphabet), alphabet])
            end = rng.randrange(max(1, width // 2), width + 1)
            lines.append(f"r {value} {end}")
            expected.append(values[:end].count(value))
        else:
            low, high = sorted([rng.randrange(alphabet + 1) for _ in range(2)])
            lines.append(f"f {left} {right} {low} {high}")
            expected.append(sum(low <= value < high for value in values[left:right]))
    return ("\n".join(lines) + "\n").encode(), expected

def selection(rows, metric):
    samples = {
        candidate: [row[metric] for row in rows if row["candidate"] == candidate]
        for candidate in CANDIDATES
    }
    stats = {
        candidate: {
            "median": statistics.median(vals),
            "min": min(vals),
            "max": max(vals),
        }
        for candidate, vals in samples.items()
    }
    fastest = min(CANDIDATES, key=lambda candidate: stats[candidate]["median"])
    paired = {
        other: [test / base for test, base in zip(samples[fastest], samples[other])]
        for other in CANDIDATES if other != fastest
    }
    wins = all(max(ratios) <= 0.95 for ratios in paired.values())
    return {
        "selection": fastest if wins else "unresolved",
        "lowest_median": fastest,
        "stats_ns_per_batch": stats,
        "lowest_median_paired_ratios": paired,
    }

def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("binary", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--preflight", action="store_true")
    args = parser.parse_args()
    args.output.mkdir()
    binary = args.binary.resolve()
    cpu = min(os.sched_getaffinity(0)) if hasattr(os, "sched_getaffinity") else None
    if cpu is not None:
        os.sched_setaffinity(0, {cpu})
    summary = {"pinned_cpu": cpu, "binary_sha256": hashlib.sha256(binary.read_bytes()).hexdigest(), "shapes": {}}
    with (args.output / "processes.jsonl").open("w") as raw:
        for shape in SHAPES[:1] if args.preflight else SHAPES:
            name = shape[0]
            workload, oracle = fixture(shape)
            digest = hashlib.sha256(workload).hexdigest()
            (args.output / (name + ".input")).write_bytes(workload)
            (args.output / (name + ".oracle.json")).write_text(json.dumps(oracle) + "\n")
            rows = []
            rounds = 1 if args.preflight else MEASURED_ROUNDS + 1
            for round_id in range(rounds):
                order = ORDERS[(round_id - 1) % len(ORDERS)]
                for position, candidate_id in enumerate(order):
                    candidate = CANDIDATES[candidate_id]
                    start = time.monotonic_ns()
                    output = subprocess.check_output(
                        [str(binary), candidate, str(REPEATS)], input=workload
                    ).decode().splitlines()
                    elapsed = time.monotonic_ns() - start
                    assert [int(answer) for answer in output[1:]] == oracle, (name, candidate)
                    build, first, warm, drop, heap = map(int, output[0].split())
                    row = {
                        "shape": name, "candidate": candidate, "round": round_id,
                        "position": position, "discarded": round_id == 0,
                        "workload_sha256": digest, "oracle_answers": len(oracle),
                        "build_ns": build, "first_ns": first, "steady_total_ns": warm,
                        "warm_ns": warm / REPEATS, "drop_ns": drop, "heap_capacity_bytes": heap,
                        "one_batch_ns": build + first + drop, "process_elapsed_ns": elapsed,
                        "answers": [int(answer) for answer in output[1:]],
                    }
                    raw.write(json.dumps(row) + "\n")
                    if round_id:
                        rows.append(row)
            if rows:
                summary["shapes"][name] = {
                    "shape": shape,
                    "query_count": len(oracle),
                    "one_batch": selection(rows, "one_batch_ns"),
                    "reuse": selection(rows, "warm_ns"),
                    "build_median_ns": {
                        c: statistics.median(row["build_ns"] for row in rows if row["candidate"] == c)
                        for c in CANDIDATES
                    },
                    "heap_capacity_bytes": {
                        c: next(row["heap_capacity_bytes"] for row in rows if row["candidate"] == c)
                        for c in CANDIDATES
                    },
                }
            print(f"{name}: {rounds * len(CANDIDATES)} processes matched {len(oracle)} answers each", flush=True)
    (args.output / "summary.json").write_text(json.dumps(summary, indent=2) + "\n")

if __name__ == "__main__":
    main()
