#!/usr/bin/env python3
"""Verify every rank with Python bisect, then time a fixed process schedule."""

import bisect
import csv
import hashlib
import json
import os
from pathlib import Path
import random
import struct
import subprocess
import sys

METHODS = ("binary", "fence", "model8", "model64")
ORDERS = ((0, 1, 3, 2), (1, 2, 0, 3), (2, 3, 1, 0), (3, 0, 2, 1))
N = 131072
Q = 1024
TOP = (1 << 64) - 1


def fixtures():
    rng = random.Random(7309)
    regular = [10 + 7 * i for i in range(N)]
    clusters = [1000 + (i // 128) * 65536 + (i % 128) * 3 for i in range(N)]
    gapped = [300 + (i // 257) * 10**9 + (i % 257) * 9 for i in range(N)]
    duplicates = [50 + (i // 256) * 4096 + ((i % 256) // 193) * 3 for i in range(N)]
    shift = TOP - regular[-1] - 2
    shifted = [shift + key for key in regular]
    for label, keys, miss_only in (
        ("tiny", regular[:64], False),
        ("regular", regular, False),
        ("clustered", clusters, False),
        ("gapped-miss", gapped, True),
        ("duplicates", duplicates, False),
        ("shifted", shifted, False),
        ("hot-cluster", clusters, False),
    ):
        if label == "shifted":
            queries = [shift + q for q in regular_queries]
        else:
            first = len(keys) - 256 if label == "hot-cluster" else 0
            queries = []
            for i in range(Q - 4):
                j = rng.randrange(first, len(keys) - 1)
                if miss_only and i % 4 == 0:
                    end = (j // 257 + 1) * 257 - 1
                    if end + 1 < len(keys):
                        queries.append((keys[end] + keys[end + 1]) // 2)
                        continue
                queries.append(keys[j] + int(miss_only or i % 2 == 1))
            queries.extend([keys[0] - 1, keys[0], keys[-1], keys[-1] + 1])
        if label == "regular":
            regular_queries = queries
        yield label, keys, queries


def run(binary, root):
    root.mkdir()
    if hasattr(os, "sched_getaffinity"):
        usable = sorted(os.sched_getaffinity(0))
        cpu = usable[1] if len(usable) > 1 else usable[0]
        os.sched_setaffinity(0, {cpu})
    else:
        usable, cpu = [], None
    (root / "affinity.json").write_text(json.dumps({"allowed": usable, "pinned": cpu}) + "\n")
    checked = {}
    jobs = []
    for label, keys, queries in fixtures():
        path = root / f"{label}.u64le"
        payload = struct.pack(f"<{1 + len(keys) + len(queries)}Q", len(keys), *keys, *queries)
        path.write_bytes(payload)
        ranks = [bisect.bisect_left(keys, q) for q in queries]
        cell = {
            "rows": len(keys),
            "queries": len(queries),
            "hits": sum(r < len(keys) and keys[r] == q for q, r in zip(queries, ranks)),
            "fixture_sha256": hashlib.sha256(payload).hexdigest(),
            "oracle_sha256": hashlib.sha256(struct.pack(f"<{len(ranks)}Q", *ranks)).hexdigest(),
            "verified": {},
        }
        for method in METHODS:
            records = subprocess.check_output([binary, method, path, "verify"], text=True)
            parsed = [tuple(map(int, line.split())) for line in records.splitlines()]
            assert [rank for rank, _ in parsed] == ranks, (label, method)
            widths = [width for _, width in parsed]
            cell["verified"][method] = {
                "ranks": len(parsed),
                "max_window_rows": max(widths),
                "mean_window_rows": sum(widths) / len(widths),
            }
        checked[label] = cell
        jobs.extend((label, "discard", -1, slot, method) for slot, method in enumerate(METHODS))
        for block in range(12):
            paired = [(label, "paired", block, slot, METHODS[order])
                      for slot, order in enumerate(ORDERS[block % len(ORDERS)])]
            control = [(label, "aa", block, slot, "binary") for slot in range(2)]
            jobs.extend(paired + control if block % 2 == 0 else control + paired)
    (root / "verified.json").write_text(json.dumps(checked, indent=2) + "\n")
    (root / "schedule.json").write_text(json.dumps(jobs, indent=2) + "\n")
    with (root / "samples.csv").open("w", newline="") as output:
        writer = csv.writer(output)
        writer.writerow(("workload", "role", "block", "slot", "candidate", "build_ns",
                         "first_ns", "warm_ns", "drop_ns", "entries", "capacity_bytes",
                         "first_digest", "warm_digest"))
        digests = {}
        for label, role, block, slot, method in jobs:
            path = root / f"{label}.u64le"
            metrics = subprocess.check_output([binary, method, path, "measure"], text=True).split()
            assert len(metrics) == 8
            digest = metrics[-2:]
            assert digests.setdefault(label, digest) == digest, (label, method, block)
            writer.writerow((label, role, block, slot, method, *metrics))
            output.flush()
    print(f"{len(jobs)} sample processes; {len(checked) * Q * len(METHODS)} independent answers")


if __name__ == "__main__":
    run(sys.argv[1], Path(sys.argv[2]))
