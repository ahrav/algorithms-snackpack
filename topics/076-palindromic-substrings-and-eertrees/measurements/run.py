"""Paired descriptive comparison. Keep all invocations, including warmups."""
import hashlib
import itertools
import json
import os
from pathlib import Path
import random
import statistics
import subprocess
import sys

binary, directory = Path(sys.argv[1]).resolve(), Path(sys.argv[2])
seed = 7612
rng = random.Random(seed)
median = statistics.median
rows = {}
log = (directory / "attempts.jsonl").open("x")


def call(shape, n, task, name, rounds, block):
    args = [str(binary), shape, str(n), task, name, str(rounds)]
    r = subprocess.run(args, capture_output=True, text=True, check=False)
    log.write(json.dumps(dict(args=args, block=block, code=r.returncode, out=r.stdout,
                              err=r.stderr)) + "\n")
    log.flush()
    r.check_returncode()
    return list(map(int, r.stdout.split(",")))


def blocks(names):
    # All rotations with their reversals, twice for the three-label design.
    orders = []
    for i in range(len(names)):
        order = names[i:] + names[:i]
        orders.extend([(order, 0), (order[::-1], 1)])
    if len(names) == 3:
        orders *= 2
    rng.shuffle(orders)
    return orders


def assess(data, directions, reference):
    stats = {name: [median(v), median(abs(x - median(v)) for x in v)]
             for name, v in data.items()}

    def contrast(a, b):
        ratios = [y / x for x, y in zip(data[a], data[b])]
        sides = [median(v for v, direction in zip(ratios, directions) if direction == k)
                 for k in (0, 1)]
        required = 7 if len(ratios) == 8 else 10
        return dict(ratio=[min(ratios), median(ratios), max(ratios)], sides=sides,
                    passes=min(sides) >= 1.05 and sum(v > 1 for v in ratios) >= required)

    aa = contrast(reference, "control")
    unstable = aa["passes"] or contrast("control", reference)["passes"]
    candidates = [name for name in data if name != "control"]
    low = min(candidates, key=lambda name: stats[name][0])
    comparisons = {name: contrast(low, name) for name in candidates if name != low}
    ok = not unstable and all(v["passes"] for v in comparisons.values())
    return dict(winner=low if ok else "unresolved", median_mad=stats,
                lowest=low, comparisons=comparisons, aa=aa, aa_flag=unstable)


def run(task, shape, n):
    prefix = task == "prefix"
    names = ["set", "tree", "control"] if prefix else ["expand", "radii", "tree", "control"]
    model = call(shape, n, task, "verify", 0, -2)
    reference = "tree" if prefix else "radii"
    first, warm = ({name: [] for name in names} for _ in range(2))
    directions = []
    orders = blocks(names)
    for i, (order, direction) in enumerate([(names, -1)] + orders, start=-1):
        if i >= 0:
            directions.append(direction)
        for name in order:
            rounds = max(1, 300000 // n)
            if name == "set" or (name == "expand" and shape in ("equal", "alternating")):
                rounds = max(1, (500000 if prefix else 4000000) // (n*n))
            cold, elapsed, count, result = call(shape, n, task, name, rounds, i)
            assert count == rounds and elapsed > 0 and result == model[3 if prefix else 2]
            if i >= 0:
                first[name].append(cold)
                warm[name].append(elapsed / rounds)
    rows[f"{task}-{shape}-{n}"] = dict(model=model, orders=orders,
        first=assess(first, directions, reference) if min(itertools.chain(*first.values())) else None,
        warm=assess(warm, directions, reference))


for mode, size in (("summary", 4096), ("prefix", 512)):
    run(mode, "tiny", 11)
    for length in (64, size):
        for kind in ("wide", "binary", "equal", "alternating"):
            run(mode, kind, length)
log.close()
meta = dict(seed=seed, binary=hashlib.sha256(binary.read_bytes()).hexdigest(),
            affinity=sorted(os.sched_getaffinity(0)) if hasattr(os, "sched_getaffinity") else None)
(directory / "summary.json").write_text(json.dumps(dict(meta=meta, rows=rows), indent=2))
