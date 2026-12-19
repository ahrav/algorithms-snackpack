"""Run from the topic root. Pass a new directory or use --reduce on retained rows."""
import csv
import hashlib
import json
import random
import statistics
import subprocess
import sys
from pathlib import Path

CASES = [(n, op, shape) for op in ("turn", "hull")
         for n, shape in [(8, "cloud"), (256, "cloud"), (4096, "cloud"),
                          (4096, "mix"), (4096, "near"), (4096, "line")]]
ARMS = ("wide", "filtered", "area", "copy")
BLOCKS = 12


def schedule():
    rng = random.Random(83)
    designs = [(0, 1, 3, 2), (1, 2, 0, 3), (2, 3, 1, 0), (3, 0, 2, 1)]
    for case in CASES:
        for mode in ("first", "warm"):
            for cycle in range(BLOCKS // 4):
                names = list(ARMS)
                rng.shuffle(names)
                rng.shuffle(designs)
                for offset, order in enumerate(designs):
                    for period, index in enumerate(order):
                        yield (*case, mode, cycle * 4 + offset, period, names[index])


def measure(root):
    exe = root / "paths"
    digest = hashlib.sha256(exe.read_bytes()).hexdigest()
    with (root / "counts.csv").open("x") as f:
        print("triples,op,shape,turn_ties,hull_tests,hull_ties,corners", file=f)
        for case in CASES:
            raw = subprocess.check_output([str(exe), *map(str, case), "verify", "-"], text=True)
            print(*case, *map(int, raw.split()), sep=",", file=f, flush=True)
    with (root / "runs.jsonl").open("x") as f:
        for slot in schedule():
            n, k, shape, mode, _, _, name = slot
            arm = "wide" if name == "copy" else name
            cmd = [str(exe), str(n), str(k), shape, arm, mode]
            rec = dict(slot=slot, sha256=digest, arm=arm)
            try:
                p = subprocess.Popen(cmd, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)
                rec["pid"] = p.pid
                try:
                    stdout, stderr = p.communicate(timeout=20)
                except subprocess.TimeoutExpired:
                    p.kill()
                    p.communicate()
                    raise
                rec.update(stdout=stdout, stderr=stderr, code=p.returncode)
                if p.returncode:
                    raise RuntimeError(rec)
            finally:
                print(json.dumps(rec), file=f, flush=True)
    if hashlib.sha256(exe.read_bytes()).hexdigest() != digest:
        raise ValueError("image changed")


def wins(a, b):
    ratios = [x / y for x, y in zip(a, b)]
    return statistics.median(ratios) <= 0.95 and sum(r < 1 for r in ratios) >= 10


def reduce_runs(root):
    rows = [json.loads(line) for line in (root / "runs.jsonl").read_text().splitlines()]
    plan = list(schedule())
    if len(rows) != len(plan) or len({r["sha256"] for r in rows}) != 1:
        raise ValueError("incomplete campaign or mixed images")
    cells = {}
    identities = {}
    for r, slot in zip(rows, plan):
        name = slot[-1]
        if (tuple(r["slot"]) != slot or r["code"] != 0 or r["stderr"]
                or r["arm"] != ("wide" if name == "copy" else name)):
            raise ValueError(r)
        ns, count, checksum = map(int, r["stdout"].split())
        key = slot[:4]
        n, op, _, mode = key
        loops = (1_000_000 if op == "turn" else 100_000) // n if mode == "warm" else 1
        if (ns <= 0 or count != n * loops * (1 if op == "turn" else 3) or
                identities.setdefault(key, (count, checksum)) != (count, checksum)):
            raise ValueError(r)
        sample = cells.setdefault(key, {a: [] for a in ARMS})[name]
        if len(sample) != slot[4]:
            raise ValueError("unpaired")
        sample.append(ns / count)
    writer = csv.writer(sys.stdout, lineterminator="\n")
    writer.writerow(["triples", "op", "shape", "mode", "selection", "aa"] +
                    [a + "_" + x for a in ARMS for x in ("median", "q1", "q3")])
    for key, data in cells.items():
        a, b = data["wide"], data["copy"]
        flag = wins(a, b) or wins(b, a)
        options = ARMS[:3]
        selected = [a for a in options if all(wins(data[a], data[b]) for b in options if a != b)]
        stats = []
        for v in data.values():
            lo, med, hi = statistics.quantiles(v, method="inclusive")
            stats.extend(round(x, 3) for x in (med, lo, hi))
        writer.writerow([*key, selected[0] if selected and not flag else "unresolved",
                         "flag" if flag else "clear", *stats])


if __name__ == "__main__":
    directory = Path(sys.argv[-1]).resolve()
    if sys.argv[1] != "--reduce":
        measure(directory)
    reduce_runs(directory)
