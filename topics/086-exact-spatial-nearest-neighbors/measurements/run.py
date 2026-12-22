"""One pinned process per treatment assignment, with complete rotations."""
import json
import os
from pathlib import Path
import random
import subprocess
import sys

CELLS = [(s, n, d, k) for n in (64, 4096) for d in (2, 8, 32)
         for s in ("cluster", "uniform", "ties")
         for k in ((1, 16) if n == 4096 and s != "ties" else (4,))]
ARMS = ["scan", "control", "box", "ball", "pivot"]


def schedule():
    rng = random.Random(20261222)
    for epoch in range(2):
        cells = CELLS.copy()
        rng.shuffle(cells)
        for cell in cells:
            order = rng.sample(ARMS, 5)
            for rotation in rng.sample(range(5), 5):
                for label in order[rotation:] + order[:rotation]:
                    yield (*cell, epoch, rotation, label)


def execute(out):
    assert len(os.sched_getaffinity(0)) == 1
    (out / "affinity").write_text(str(min(os.sched_getaffinity(0)))+"\n")

    def call(binary, label, cell, count):
        return subprocess.run([str(out / binary), label, *map(str, cell), str(count)],
                              capture_output=True, text=True, timeout=30, check=True)

    with (out / "checks").open("x") as log:
        for cell in CELLS:
            print(*cell, call("paths", "check", cell, 0).stdout, file=log)
    with (out / "profiles").open("x") as log:
        for cell in CELLS:
            for label in ["empty", "scan", "box", "ball", "pivot"]:
                print(*cell, label, call("profile", label, cell, 0).stderr.strip(), file=log)
    with (out / "samples").open("x") as log:
        for key in schedule():
            count = 80 if key[1] == 64 else 4
            try:
                first, build, total = map(int, call("paths", key[-1], key[:4], count).stdout.split())
                assert first > 0 and total > 0 and build >= 0
                print(json.dumps([*key, first, build, total, count]), file=log, flush=True)
            except Exception as exc:
                print(json.dumps([*key, str(exc)]), file=log, flush=True)
                raise


if __name__ == "__main__":
    execute(Path(sys.argv[1]).resolve())
