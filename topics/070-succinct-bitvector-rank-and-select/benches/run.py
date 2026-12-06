"""Build fixtures, verify every answer, and summarize fresh process pairs."""

import bisect
import hashlib
import json
from pathlib import Path
import random
import statistics
import subprocess
import sys

METHODS = ("scan", "dense", "block", "sampled")
ORDER = (0, 1, 3, 2)
BLOCKS = 8
QUERIES = 128
SHAPES = (
    ("tiny_mixed", 63, "dense", "mixed"),
    ("dense_rank", 65_537, "dense", "rank"),
    ("dense_select", 65_537, "dense", "select"),
    ("sparse_rank", 65_537, "sparse", "rank"),
    ("sparse_select", 65_537, "sparse", "select"),
    ("gap_select", 65_537, "gap", "gap"),
    ("clustered_boundary", 65_537, "clustered", "boundary"),
    ("large_mixed", 262_145, "clustered", "mixed"),
)


def make_fixture(length, shape, mix):
    rng = random.Random(29070)
    if shape == "gap":
        positions = [*range(16), *range(length - 33, length)]
    else:
        positions = [0]
        for pos in range(1, length - 1):
            period = {"dense": 2, "sparse": 128, "clustered": 96}[shape]
            if shape == "clustered" and pos % 1024 < 128:
                period = 2
            if rng.randrange(period) == 0:
                positions.append(pos)
        positions.append(length - 1)

    words = [0] * ((length + 63) // 64)
    for pos in positions:
        words[pos // 64] |= 1 << (pos % 64)
    if length % 64:
        words[-1] |= ((1 << 64) - 1) ^ ((1 << (length % 64)) - 1)
    queries, answers = [], []
    for i in range(QUERIES):
        kind = ("R", "S", "B")[i % 3] if mix == "mixed" else {
            "rank": "R", "select": "S", "gap": "S", "boundary": "B"
        }[mix]
        if kind == "R":
            value = rng.randrange(length + 1)
            answer = (bisect.bisect_left(positions, value), 0, 0)
        elif kind == "S":
            value = rng.randrange(16, 32) if mix == "gap" else rng.randrange(len(positions))
            answer = (positions[value], 0, 0)
        else:
            value = rng.randrange(length - 1)
            ordinal = bisect.bisect_right(positions, value) - 1
            answer = (ordinal, positions[ordinal], positions[ordinal + 1])
        queries.append(f"{kind} {value}\n")
        answers.append(answer)
    header = f"{length}\n" + " ".join(f"{word:016x}" for word in words) + "\n"
    return (header + "".join(queries)).encode(), answers, positions


def summarize(samples):
    result = {}
    for key in ("query_ns", "build_plus_query_plus_drop_ns"):
        medians, ranges, pair_results = {}, {}, {}
        for method, records in samples.items():
            values = [record[key] for record in records]
            medians[method] = statistics.median(values)
            ranges[method] = [min(values), max(values)]
            pair_results[method] = {}
            for other, rivals in samples.items():
                if method == other:
                    continue
                ratios = [record[key] / rival[key] for record, rival in zip(records, rivals)]
                pair_results[method][other] = {
                    "median_ratio": statistics.median(ratios),
                    "ratio_range": [min(ratios), max(ratios)],
                    "faster_blocks": sum(ratio < 1 for ratio in ratios),
                }
        winners = [
            method for method in METHODS
            if all(pair["median_ratio"] <= 0.95 and pair["faster_blocks"] >= 7
                   for pair in pair_results[method].values())
        ]
        result[key] = {
            "selection": winners[0] if winners else "unresolved",
            "median": medians, "range": ranges, "pairs": pair_results,
        }
    return result


def main():
    binary, root = Path(sys.argv[1]), Path(sys.argv[2])
    summary = {}
    with (root / "records.jsonl").open("w") as log:
        for shape_id, (name, length, shape, mix) in enumerate(SHAPES):
            fixture, expected, positions = make_fixture(length, shape, mix)
            (root / f"{name}.input").write_bytes(fixture)
            samples = {method: [] for method in METHODS}
            storage = {}
            for block in range(-1, BLOCKS):
                for slot, offset in enumerate(ORDER):
                    method = METHODS[(offset + block + shape_id) % len(METHODS)]
                    output = subprocess.run(
                        [binary, method], input=fixture, stdout=subprocess.PIPE, check=True
                    ).stdout.decode().splitlines()
                    answers = [tuple(map(int, line.split())) for line in output[1:]]
                    if answers != expected:
                        raise AssertionError(f"{name} {method} block {block}: independent answers differ")
                    build, query, drop, raw, directory, extra, capacity = map(int, output[0].split())
                    record = {
                        "shape": name, "block": block, "slot": slot, "method": method,
                        "build_ns": build, "query_ns": query, "drop_ns": drop,
                        "build_plus_query_plus_drop_ns": build + query + drop,
                        "checked_answers": len(answers),
                    }
                    print(json.dumps(record, sort_keys=True), file=log, flush=True)
                    storage[method] = [raw, directory, extra, capacity]
                    if block >= 0:
                        samples[method].append(record)
            max_sample_span_words = max(
                pos // 64 - positions[i // 32 * 32] // 64 + 1
                for i, pos in enumerate(positions)
            )
            summary[name] = {
                "bits": length, "ones": len(positions), "queries": len(expected),
                "fixture_sha256": hashlib.sha256(fixture).hexdigest(),
                "max_sample_span_words": max_sample_span_words,
                "storage_bytes": storage, **summarize(samples),
            }
            selection = summary[name]["query_ns"]["selection"]
            print(f"{name}: {selection}", flush=True)
    (root / "summary.json").write_text(json.dumps(summary, indent=2, sort_keys=True) + "\n")


if __name__ == "__main__":
    main()
