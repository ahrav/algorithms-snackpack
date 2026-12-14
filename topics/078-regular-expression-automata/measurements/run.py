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
seed = 7814
rng = random.Random(seed)
median = statistics.median
rows = {}
log = (directory / "attempts.jsonl").open("x")


def call(shape, n, task, name, rounds, block):
    args = [str(binary), shape, str(n), str(task), name, str(rounds)]
    try:
        r = subprocess.run(args, capture_output=True, text=True, check=False, timeout=30)
    except (subprocess.TimeoutExpired, OSError) as exc:
        log.write(json.dumps(dict(args=args, block=block, failure=str(exc))) + "\n")
        log.flush()
        raise
    log.write(json.dumps(dict(args=args, block=block, code=r.returncode, out=r.stdout,
                              err=r.stderr)) + "\n")
    log.flush()
    r.check_returncode()
    return list(map(int, r.stdout.split(",")))


def blocks(names):
    # All rotations with their reversals.
    orders = []
    for i in range(len(names)):
        order = names[i:] + names[:i]
        orders.extend([(order, 0), (order[::-1], 1)])
    rng.shuffle(orders)
    return orders


def assess(data, directions, reference):
    stats = {name: [median(v), median(abs(x - median(v)) for x in v)]
             for name, v in data.items()}

    def contrast(a, b):
        ratios = [y / x for x, y in zip(data[a], data[b])]
        sides = [median(v for v, direction in zip(ratios, directions) if direction == k)
                 for k in (0, 1)]
        required = 9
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


def run(shape, n, width):
    names = ["direct", "table", "small", "large", "control"]
    model = call(shape, n, width, "verify", 0, -2)
    first, warm, drop = ({name: [] for name in names} for _ in range(3))
    directions = []
    orders = blocks(names)
    for i, (order, direction) in enumerate([(names, -1)] + orders, start=-1):
        if i >= 0:
            directions.append(direction)
        for name in order:
            rounds = max(8, 262144 // n)
            cold, elapsed, count, result, teardown = call(shape, n, width, name, rounds, i)
            if count != rounds or elapsed <= 0 or result != model[0]:
                raise ValueError((name, i, count, elapsed, result, model))
            if i >= 0:
                first[name].append(cold)
                warm[name].append(elapsed / rounds)
                drop[name].append(teardown)
    rows[f"{shape}-{n}-{width}"] = dict(model=model, orders=orders,
        first=assess(first, directions, "direct") if min(itertools.chain(*first.values())) else None,
        warm=assess(warm, directions, "direct"), drop_ns={k: median(v) for k,v in drop.items()})


run("choice", 2, 0)
for length in (64, 4096):
    for kind in ("choice", "nullable", "late", "success"):
        run(kind, length, 0)
    for distance in (4, 10):
        for kind in ("cycle", "binary", "wide"):
            run(kind, length, distance)
log.close()
meta = dict(seed=seed, binary=hashlib.sha256(binary.read_bytes()).hexdigest(),
            affinity=sorted(os.sched_getaffinity(0)) if hasattr(os, "sched_getaffinity") else None)
(directory / "summary.json").write_text(json.dumps(dict(meta=meta, rows=rows), indent=2))
