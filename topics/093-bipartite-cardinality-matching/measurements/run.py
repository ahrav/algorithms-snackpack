"""One assignment per fresh process. Retain execution order and failures."""
import csv
from pathlib import Path
import random
import subprocess
import sys

SHAPES = "tiny small medium easy contested duplicates sparse dense diagonal scarce deep".split()
LABELS = "Single Layered Copy".split()


def schedule():
    rng = random.Random(93)
    for group in range(3):
        rows = {s: rng.sample(LABELS, 3) for s in SHAPES}
        shifts = {s: rng.sample(range(3), 3) for s in SHAPES}
        for offset in range(3):
            for shape in rng.sample(SHAPES, len(SHAPES)):
                start = shifts[shape][offset]
                row = rows[shape]
                for label in row[start:] + row[:start]:
                    yield shape, 3 * group + offset, label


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
                first, warm = map(int, subprocess.check_output(cmd, timeout=60).split())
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
