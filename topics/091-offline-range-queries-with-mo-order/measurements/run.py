"""One assignment per fresh process. Retain execution order and failures."""
import csv
from pathlib import Path
import random
import subprocess
import sys

SHAPES = "tiny short medium broad hot few many near jump repeat".split()
LABELS = "Scan Input Classic Alternate Snake Latest Copy".split()


def schedule():
    rng = random.Random(91)
    rows = {s: rng.sample(LABELS, 7) for s in SHAPES}
    shifts = {s: rng.sample(range(7), 7) for s in SHAPES}
    for block in range(7):
        for shape in rng.sample(SHAPES, len(SHAPES)):
            start = shifts[shape][block]
            row = rows[shape]
            for label in row[start:] + row[:start]:
                yield shape, block, label


def run(binary, dest):
    with (dest / "checks.txt").open("x") as f:
        for shape in SHAPES:
            subprocess.run([binary, shape], check=True, stdout=f)
    with (dest / "times.csv").open("x", newline="") as f:
        writer = csv.writer(f)
        writer.writerow(["shape", "block", "label", "first_ns", "three_ns"])
        for shape, block, label in schedule():
            try:
                cmd = [binary, shape, str(LABELS.index(label))]
                first, warm = map(int, subprocess.check_output(cmd, timeout=30).split())
                if min(first, warm) <= 0:
                    raise ValueError("nonpositive duration")
                writer.writerow([shape, block, label, first, warm])
            except Exception:
                writer.writerow([shape, block, label, "failed", "failed"])
                raise
            finally:
                f.flush()


if __name__ == "__main__":
    run(sys.argv[1], Path(sys.argv[2]))
