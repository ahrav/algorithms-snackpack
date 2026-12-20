"""Run on a single assigned CPU. Each observation starts a new executable."""
import json
from pathlib import Path
import random
import subprocess
import sys

CELLS = [(kind, size) for kind in ("short", "wide", "cluster", "fan", "dense")
         for size in ((16, 64, 160) if kind == "dense" else
                      (16, 128, 512) if kind == "fan" else (16, 128, 512, 2048))]
ARMS = ["pairs", "control", "spans", "sweep"]


def schedule():
    rng = random.Random(20261220)
    for epoch in range(3):
        cells = CELLS.copy()
        rng.shuffle(cells)
        for kind, size in cells:
            order = rng.sample(ARMS, 4)
            for rotation in rng.sample(range(4), 4):
                for label in order[rotation:] + order[:rotation]:
                    yield kind, size, epoch, rotation, label


def execute(out):
    def call(binary, label, kind, size, count):
        return subprocess.run([str(out / binary), label, kind, str(size), str(count)],
                              capture_output=True, text=True, timeout=30, check=True)

    with (out / "checks").open("x") as log:
        for kind, size in CELLS:
            print(kind, size, call("paths", "check", kind, size, 0).stdout, file=log)
    with (out / "profiles").open("x") as log:
        for kind, size in CELLS:
            for label in ["empty", "pairs", "spans", "sweep"]:
                print(kind, size, label, call("profile", label, kind, size, 0).stderr.strip(), file=log)
    with (out / "samples").open("x") as log:
        for key in schedule():
            kind, size, _, _, label = key
            count = {16: 500, 64: 12, 128: 20, 160: 3, 512: 4, 2048: 2}[size]
            try:
                first, total, reps = map(int, call("paths", label, kind, size, count).stdout.split())
                assert first > 0 and total > 0 and reps == count
                print(json.dumps([*key, first, total, reps]), file=log, flush=True)
            except Exception as exc:
                print(json.dumps([*key, str(exc)]), file=log, flush=True)
                raise


if __name__ == "__main__":
    execute(Path(sys.argv[1]).resolve())
