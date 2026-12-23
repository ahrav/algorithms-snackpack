"""One process per label. Keep every attempt in assignment order."""
import csv
import random
import subprocess
import sys
from pathlib import Path

SHAPES = "tiny sparse128 sparse512 sorted islands levels dense128 dense512 ties".split()
MODES = ("first", "warm")
ORDERS = ("KPAB", "PBKA", "BAPK", "AKBP")

def schedule():
    rng = random.Random(87)
    cells = [(s, mode) for s in SHAPES for mode in MODES]
    for cycle in range(3):
        orders = {cell: rng.sample(ORDERS, 4) for cell in cells}
        for row in range(4):
            rng.shuffle(cells)
            for shape, mode in cells:
                for label in orders[shape, mode][row]:
                    yield shape, mode, cycle*4+row, label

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
