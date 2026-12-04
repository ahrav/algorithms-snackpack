#!/usr/bin/env python3
"""Run paired fresh processes and report descriptive medians and ranges."""
import csv
import json
import statistics
import subprocess
import sys
from pathlib import Path

CANDIDATES = ("scan", "sparse", "blocked", "shape")
WORKLOADS = ("tiny", "narrow", "few-wide", "many-wide", "ties-wide", "equal-wide", "larger")
FIELDS = ("repeats", "build_ns", "query_ns", "total_ns", "reused_ns", "bytes", "shapes", "sum")

def orders():
    for shift in range(len(CANDIDATES)):
        row = CANDIDATES[shift:] + CANDIDATES[:shift]
        yield row
        yield row[::-1]

def pick(samples):
    rank = sorted(samples, key=lambda name: statistics.median(samples[name]))
    best = rank[0]
    # The lower median is descriptive. All paired margins must clear 5%.
    winner = best if all(
        a * 100 <= b * 95
        for name in rank[1:]
        for a, b in zip(samples[best], samples[name])
    ) else "unresolved"
    return {
        "lowest_median": best,
        "winner": winner,
        "candidates": {
            name: [round(x, 1) for x in (statistics.median(values), min(values), max(values))]
            for name, values in samples.items()
        },
    }

def run(binary, raw, summary):
    report = {}
    with raw.open("x", newline="") as stream:
        writer = csv.writer(stream)
        writer.writerow(("workload", "round", "position", "candidate", *FIELDS))
        for workload in WORKLOADS:
            samples = {metric: {name: [] for name in CANDIDATES} for metric in FIELDS[1:5]}
            capacity = {}
            checksums = set()
            for attempt, order in enumerate((CANDIDATES, *orders())):
                for pos, name in enumerate(order):
                    line = subprocess.check_output([binary, name, workload], text=True)
                    columns = line.strip().split(",")
                    assert len(columns) == len(FIELDS), line
                    row = dict(zip(FIELDS, map(int, columns)))
                    checksums.add(row["sum"])
                    assert row["repeats"] > 0
                    writer.writerow((workload, attempt, pos, name, *row.values()))
                    capacity[name] = [row["bytes"], row["shapes"]]
                    if attempt:
                        for metric, per_candidate in samples.items():
                            per_candidate[name].append(row[metric] / row["repeats"])
                stream.flush()
            assert len(checksums) == 1
            assert all(len(xs) == 8 for metric in samples.values() for xs in metric.values())
            report[workload] = {metric: pick(timings) for metric, timings in samples.items()}
            report[workload]["capacity"] = capacity
    summary.write_text(json.dumps(report, indent=2) + "\n")

if __name__ == "__main__":
    run(str(Path(sys.argv[1]).resolve()), Path(sys.argv[2]), Path(sys.argv[3]))
