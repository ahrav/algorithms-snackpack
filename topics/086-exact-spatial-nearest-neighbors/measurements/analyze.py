"""Reduce a complete run. Report median and inclusive quartiles, in microseconds."""
import json
from pathlib import Path
from statistics import median, quantiles
import sys
from run import ARMS, CELLS, schedule


def summarize(folder):
    data = [json.loads(line) for line in (Path(folder) / "samples").read_text().splitlines()]
    assert [tuple(row[:7]) for row in data] == list(schedule())
    print("shape n d k mode scan control box ball pivot choice")
    for cell in CELLS:
        for mode in ["first", "build", "warm"]:
            groups = {a: [] for a in ARMS}
            for row in data:
                if tuple(row[:4]) == cell:
                    arm, first, build, total, count = row[6:]
                    assert first > 0 and total > 0 and build >= 0
                    assert count == (80 if cell[1] == 64 else 4)
                    us = dict(first=first, build=build, warm=total/(32*count))[mode]/1000
                    groups[arm].append(us)
            assert all(len(values) == 10 for values in groups.values())

            def beats(a, b):
                ratios = [x/y for x, y in zip(groups[a], groups[b])]
                return median(ratios) <= 0.90 and sum(r < 1 for r in ratios) >= 8

            def summary(xs):
                q1, mid, q3 = quantiles(xs, n=4, method="inclusive")
                return f"{mid:.3f}[{q1:.3f},{q3:.3f}]"

            choice = "diagnostic"
            if mode != "build":
                real = ["scan", "box", "ball", "pivot"]
                winners = [a for a in real if all(beats(a, b) for b in real if b != a)]
                choice = winners[0] if winners else "unresolved"
                if beats("scan", "control") or beats("control", "scan"):
                    choice = "AA-unresolved"
            print(*cell, mode, *(summary(xs) for xs in groups.values()), choice)


if __name__ == "__main__":
    summarize(sys.argv[1])
