"""Build fixed fixtures, check individual answers, and time balanced processes."""

import bisect
import hashlib
import json
import math
import os
from pathlib import Path
import random
import statistics
import subprocess
import sys

METHODS = ("plain", "delta", "global", "partitioned")
# Each method visits every position, and each ordered pair occurs adjacently.
ORDERS = ((0, 1, 3, 2), (1, 2, 0, 3), (2, 3, 1, 0), (3, 0, 2, 1))
CELLS = (
    ("tiny-mix", 24, "dense", "mixed"),
    ("dense-access", 8192, "dense", "access"),
    ("dense-pred", 8192, "dense", "pred"),
    ("uniform-wide-mix", 65536, "uniform", "mixed"),
    ("cluster-mix", 65536, "cluster", "mixed"),
    ("duplicate-pred", 65536, "duplicate", "pred"),
    ("gap-pred", 65536, "gap", "pred"),
    ("large-mix", 1048576, "cluster", "mixed"),
)
Q = 256
BLOCKS = 12
AA_PAIRS = 8
MASK = (1 << 64) - 1


def fixture(root, name, n, shape, mix):
    rng = random.Random(71071)
    values = []
    value = 3
    for i in range(n):
        if shape == "dense":
            value += 1 + rng.randrange(3)
        elif shape == "uniform":
            value += 1 + rng.randrange(1 << 18)
        elif shape == "cluster":
            value += (1 << 21) if i % 128 == 0 else rng.randrange(3)
        elif shape == "duplicate":
            value += 7 if i % 4096 == 11 else 0
        elif shape == "gap":
            value += (1 << 43) if i == n - 1 else rng.randrange(3)
        else:
            raise ValueError(shape)
        values.append(value)

    queries = []
    for j in range(Q):
        if mix == "access" or (mix == "mixed" and j % 2 == 0):
            query = (0, n - 1, n)[j % 3] if j < 6 else rng.randrange(n)
            queries.append(("a", query))
        else:
            at = rng.randrange(n)
            if j < 8:
                query = (0, values[0], values[-1], values[-1] + 1)[j % 4]
            elif j % 5 == 0:
                query = rng.randrange(values[-1] + 1)
            else:
                query = values[at] + (j % 3) - 1
            queries.append(("p", query))

    answers = []
    for kind, query in queries:
        if kind == "a":
            answers.append(values[query] if query < n else None)
        else:
            answer = bisect.bisect_right(values, query) - 1
            answers.append(answer if answer >= 0 else None)
    path = root / (name + ".fixture")
    with path.open("w", encoding="ascii") as stream:
        stream.write(str(n) + "\n")
        stream.writelines(str(value) + "\n" for value in values)
        stream.writelines(f"{kind} {number}\n" for kind, number in queries)
    return path, answers, values[-1]


def digest(answers, rounds):
    result = 0
    for _ in range(rounds):
        for answer in answers:
            result = (((result << 7) | (result >> 57)) & MASK) ^ (
                MASK if answer is None else answer
            )
    return result


def pin():
    if not hasattr(os, "sched_getaffinity"):
        return None
    allowed = sorted(os.sched_getaffinity(0))
    cpu = int(os.environ.get("TOPIC071_CPU", allowed[min(2, len(allowed) - 1)]))
    os.sched_setaffinity(0, {cpu})
    return cpu


def timing(binary, method, path, expected):
    raw = subprocess.check_output([binary, "time", method, path], text=True)
    first, batch, rounds, build, drop, builds, q, size, allocs, d1, d2 = map(
        int, raw.split(",")
    )
    assert q == Q and (d1, d2) == (expected[1], expected[rounds])
    return dict(
        first=first / q, query=batch / rounds / q, build=build / builds,
        drop=drop / builds, first_total=(build + drop) / builds + first,
        bytes=size, allocations=allocs, raw=raw.strip(),
    )


def contrast(a, b):
    logs = [math.log(i / j) for i, j in zip(a, b)]
    rng = random.Random(710710)
    bootstrap = sorted(
        statistics.median(rng.choices(logs, k=len(logs))) for _ in range(2000)
    )
    return [math.exp(value) for value in (
        statistics.median(logs), bootstrap[50], bootstrap[1949]
    )]


def summarize(samples, aa, phase):
    middle = {method: statistics.median(d[phase] for d in samples[method]) for method in METHODS}
    fastest = min(METHODS, key=middle.__getitem__)
    aa_logs = sorted(abs(math.log(a[phase] / b[phase])) for a, b in aa)
    margin = math.exp(max(math.log(1.03), aa_logs[math.ceil(0.8 * len(aa_logs)) - 1]))
    comparisons = {}
    unresolved = [fastest]
    for method in METHODS:
        if method == fastest:
            continue
        comparisons[method] = contrast(
            [row[phase] for row in samples[fastest]],
            [row[phase] for row in samples[method]],
        )
        if comparisons[method][2] >= 1 / margin:
            unresolved.append(method)
    return dict(medians=middle, lead=fastest, unresolved=unresolved,
                ratio_interval=comparisons, aa_margin=margin)


def main():
    binary, out = sys.argv[1:]
    root = Path(out)
    fixture_dir = root / "fixtures"
    fixture_dir.mkdir()
    cpu = pin()
    report = {"cpu": cpu, "measured": 0, "discarded": 0, "aa": 0,
              "oracle_answers": 0, "cells": {}}
    with (root / "samples.jsonl").open("w", encoding="ascii") as raw:
        for name, n, shape, mix in CELLS:
            path, answers, maximum = fixture(fixture_dir, name, n, shape, mix)
            expected = {rounds: digest(answers, rounds) for rounds in (1, 32, 128)}
            for method in METHODS:
                individual = subprocess.check_output([binary, "answers", method, path], text=True)
                assert individual.splitlines() == [
                    "none" if v is None else str(v) for v in answers
                ], (name, method)
                report["oracle_answers"] += Q

            def run(method, kind, block, position):
                row = timing(binary, method, path, expected)
                raw.write(json.dumps(dict(row, cell=name, method=method,
                                          kind=kind, block=block, position=position)) + "\n")
                return row

            for position, method in enumerate(METHODS):
                run(method, "warmup", 0, position)
                report["discarded"] += 1
            samples = {method: [] for method in METHODS}
            aa = []
            for block in range(BLOCKS):
                for position, method_i in enumerate(ORDERS[block % len(ORDERS)]):
                    method = METHODS[method_i]
                    samples[method].append(run(method, "timed", block, position))
                    report["measured"] += 1
                if block < AA_PAIRS:
                    pair = [run("plain", "aa", block, position) for position in range(2)]
                    aa.append(pair if block % 2 == 0 else pair[::-1])
                    report["aa"] += 2
            report["cells"][name] = dict(
                n=n, maximum=maximum, sha256=hashlib.sha256(path.read_bytes()).hexdigest(),
                query=summarize(samples, aa, "query"),
                first_total=summarize(samples, aa, "first_total"),
                first={m: statistics.median(r["first"] for r in samples[m]) for m in METHODS},
                build={m: statistics.median(r["build"] for r in samples[m]) for m in METHODS},
                drop={m: statistics.median(r["drop"] for r in samples[m]) for m in METHODS},
                bytes={m: samples[m][0]["bytes"] for m in METHODS},
                allocations={m: samples[m][0]["allocations"] for m in METHODS},
            )
            (root / "partial.json").write_text(json.dumps(report, indent=2) + "\n", encoding="ascii")
            print(f"{name}: query {report['cells'][name]['query']['unresolved']}", flush=True)
    (root / "summary.json").write_text(json.dumps(report, indent=2) + "\n", encoding="ascii")


if __name__ == "__main__":
    main()
