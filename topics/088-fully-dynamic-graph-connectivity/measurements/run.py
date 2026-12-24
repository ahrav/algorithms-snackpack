"""One process per label. Keep every attempt in assignment order."""
import csv
import random
import subprocess
import sys
from pathlib import Path

SHAPES = "tiny bridge128 bridge replace mixed smallside internal alternate readmany readfew".split()
MODES = ("build", "first", "warm")

def schedule():
    # Every label occupies the outside positions in three of six blocks.
    from itertools import combinations
    rng = random.Random(88)
    cells = [(s, mode) for s in SHAPES for mode in MODES]
    outer = list(combinations("WSLA", 2))
    orders = {cell: rng.sample(outer, 6) for cell in cells}
    for block in range(6):
        rng.shuffle(cells)
        for shape, mode in cells:
            edge = orders[shape, mode][block]
            middle = [x for x in "WSLA" if x not in edge]
            rng.shuffle(middle)
            order = [edge[0], *middle, edge[1]]
            if rng.randrange(2):
                order.reverse()
            for label in order + order[::-1]:
                yield shape, mode, block, label

def run(binary, dest):
    with (dest / "checks.txt").open("x") as out:
        for shape in SHAPES:
            subprocess.run([binary, shape, "check", "all"], check=True, stdout=out)
    with (dest / "times.csv").open("x", newline="") as out:
        writer = csv.writer(out)
        writer.writerow(["shape","mode","block","label","count","ns"])
        for shape, mode, block, label in schedule():
            command = [binary, shape, mode, label]
            try:
                count, elapsed = subprocess.check_output(command, timeout=30).split()
                writer.writerow([shape,mode,block,label,int(count),int(elapsed)])
            except Exception:
                writer.writerow([shape,mode,block,label,"failed","failed"])
                raise
            out.flush()

if __name__ == "__main__":
    run(sys.argv[1], Path(sys.argv[2]))
