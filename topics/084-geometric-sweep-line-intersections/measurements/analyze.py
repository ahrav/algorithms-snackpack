"""Replay a verified raw directory. Output in microseconds, including dispersion."""
import json
from pathlib import Path
from statistics import median, quantiles
import sys
from run import ARMS, CELLS, schedule


def summarize(folder):
    data = [json.loads(line) for line in (Path(folder) / "samples").read_text().splitlines()]
    assert [tuple(row[:5]) for row in data] == list(schedule())
    print("shape n call pairs control spans sweep choice")
    for shape, size in CELLS:
        for mode in ["first", "warm"]:
            groups = {a: [] for a in ARMS}
            for kind, n, _, _, arm, first, total, count in data:
                if (kind, n) == (shape, size):
                    groups[arm].append((first if mode == "first" else total / count) / 1000)
            assert all(len(values) == 12 for values in groups.values())
            def beats(a, b):
                ratios = [x/y for x, y in zip(groups[a], groups[b])]
                return median(ratios) <= 0.90 and sum(r < 1 for r in ratios) >= 10
            def summary(xs):
                q1, mid, q3 = quantiles(xs, n=4, method="inclusive")
                return f"{mid:.3f}[{q1:.3f},{q3:.3f}]"
            real = ["pairs", "spans", "sweep"]
            winners = [a for a in real if all(beats(a, b) for b in real if b != a)]
            choice = winners[0] if winners else "unresolved"
            if beats("pairs", "control") or beats("control", "pairs"):
                choice = "AA-unresolved"
            print(shape, size, mode, *(summary(xs) for xs in groups.values()), choice)


if __name__ == "__main__":
    summarize(sys.argv[1])
