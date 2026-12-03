#!/usr/bin/env python3
"""Run all method orders twice, with one fresh process per method and sample."""
import csv
import itertools
import os
from pathlib import Path
import statistics
import subprocess
import sys

HERE = Path(__file__).resolve().parent
METHODS = ("dense", "sweep", "windows")
SHAPES = ("tiny", "dense", "sparse", "windows")

def run(binary, method, shape):
    return tuple(map(int, subprocess.check_output([binary, method, shape], text=True).strip().split(",")))

def measure(binary):
    writer = csv.writer(sys.stdout)
    writer.writerow(("shape", "block", "position", "method", "ns", "iterations", "starts"))
    for shape in SHAPES:
        for position, method in enumerate(METHODS):
            writer.writerow((shape, -1, position, method, *run(binary, method, shape)))
        for block, order in enumerate(list(itertools.permutations(METHODS)) * 2):
            for position, method in enumerate(order):
                writer.writerow((shape, block, position, method, *run(binary, method, shape)))

def report(path):
    with open(path, newline="") as data:
        rows = list(csv.DictReader(data))
    for shape in SHAPES:
        samples = {method: {} for method in METHODS}
        count = {method: set() for method in METHODS}
        for row in (r for r in rows if r["shape"] == shape):
            method, block = row["method"], int(row["block"])
            count[method].add(int(row["starts"]))
            if block >= 0:
                assert block not in samples[method]
                samples[method][block] = int(row["ns"]) / int(row["iterations"])
        assert all(set(s) == set(range(12)) for s in samples.values())
        assert all(len(s) == 1 for s in count.values())
        assert count["dense"] == count["sweep"]
        lead = [samples["dense"][b] / samples["sweep"][b] for b in range(12)]
        winner = "unresolved"
        if statistics.median(lead) > 1.05 and sum(x > 1 for x in lead) >= 10:
            winner = "sweep"
        if statistics.median(1 / x for x in lead) > 1.05 and sum(x < 1 for x in lead) >= 10:
            winner = "dense"
        print(f"{shape} timetable winner: {winner}")
        for method, observations in samples.items():
            values = list(observations.values())
            q1, _, q3 = statistics.quantiles(values, n=4, method="inclusive")
            print(f"  {method:7} {statistics.median(values):9.1f} ns [{q1:.1f}, {q3:.1f}]"
                  f"  surviving starts={next(iter(count[method]))}")

if __name__ == "__main__":
    if len(sys.argv) > 1:
        if sys.argv[1] == "--report":
            report(sys.argv[2])
        else:
            measure(sys.argv[1])
    else:
        target = Path(os.environ.get("CARGO_TARGET_DIR", HERE.parents[1] / "target")).resolve()
        subprocess.run(["cargo", "build", "--release", "--bin", "propagation-bench"],
                       cwd=HERE, check=True)
        measure(target / "release/propagation-bench")
