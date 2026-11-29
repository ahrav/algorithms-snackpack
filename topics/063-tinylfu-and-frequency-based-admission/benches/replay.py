#!/usr/bin/env python3
"""Generate fixed traces, verify per-request outcomes, and run fresh-process blocks."""

import argparse
import hashlib
import itertools
import json
import os
from pathlib import Path
import random
import statistics
import subprocess

POLICIES = ["lru", "tiny", "unaged", "window"]
ORDERS = ((0, 1, 3, 2), (1, 2, 0, 3), (2, 3, 1, 0), (3, 0, 2, 1))


def workloads():
    yield "cold-eight", 8, [], [i % 5 for i in range(512)]
    hot = [i % 32 for i in range(8192)]
    yield "fit-64", 64, hot, hot * 6
    for capacity in (64, 512):
        hot = list(range(capacity // 2))
        warm = hot * 48
        keys = []
        for batch in range(max(24, 8192 // capacity)):
            first = 10_000 + 2 * capacity * batch
            keys.extend(range(first, first + 2 * capacity))
            keys.extend(hot * 3)
        yield f"scan-{capacity}", capacity, warm, keys

    warm = list(range(64)) * 48
    yield "shift-64", 64, warm, list(range(1000, 1064)) * 512
    bursts = []
    for batch in range(3072):
        base = 1000 + 4 * batch
        bursts.extend(list(range(base, base + 4)) * 3)
    yield "burst-64", 64, warm, bursts
    yield "cycle-65", 64, [], list(range(65)) * 512


def location(key, row, width):
    """Return the same specified hash slot through integer arithmetic."""
    mod = 2**32
    value = (key + row * 2654435769) % mod
    for shift, factor in ((16, 2146121005), (15, 2221713035)):
        value = ((value ^ (value // 2**shift)) * factor) % mod
    return row, (value ^ (value // 65536)) % width


def oracle(policy, capacity, width, period, keys):
    """Use timestamped resident records and sparse counters for independent replay."""
    counts = {}
    resident = {}
    window = max(1, capacity // 8) if policy == "window" else 0
    main = capacity - window
    protected = main * 3 // 4 if window else 0
    sizes = [0, 0, 0]
    result = []
    contests = wins = resets = 0

    def scores(key):
        return min(counts.get(location(key, r, width), 0) for r in range(4))

    def oldest(segment):
        return min(
            (k for k, (s, _) in resident.items() if s == segment),
            key=lambda k: resident[k][1],
        )

    for step, key in enumerate(keys, start=1):
        if policy != "lru":
            for row in range(4):
                slot = location(key, row, width)
                counts[slot] = min(15, counts.get(slot, 0) + 1)
            if policy != "unaged" and step % period == 0:
                resets += 1
                counts = {slot: value // 2 for slot, value in counts.items() if value > 1}

        if key in resident:
            result.append("1")
            segment, _ = resident[key]
            if window and protected and segment == 1:
                if sizes[2] == protected:
                    # Demotion moves the previous protected oldest behind the
                    # prior probation entries in this same request.
                    old = oldest(2)
                    resident[old] = (1, step)
                else:
                    sizes[2] += 1
                    sizes[1] -= 1
                segment = 2
            resident[key] = (segment, step)
            continue

        result.append("0")
        candidate = key
        if window:
            if sizes[0] == window:
                candidate = oldest(0)
                del resident[candidate]
            else:
                sizes[0] += 1
                resident[key] = (0, step)
                continue
            resident[key] = (0, step)

        if sizes[1] + sizes[2] == main:
            victim = oldest(1)
            if policy != "lru":
                contests += 1
                if scores(candidate) <= scores(victim):
                    continue
                wins += 1
            del resident[victim]
        else:
            sizes[1] += 1
        resident[candidate] = (1, step)
    return "".join(result), (contests, wins, resets)


def invoke(binary, policy, cap, width, period, warm, path, audit=False):
    argv = [str(binary), policy, str(cap), str(width), str(period), str(warm), str(path)]
    if audit:
        argv.append("--audit")
    return subprocess.check_output(argv, text=True).strip()


def digest(value):
    return hashlib.sha256(value.encode()).hexdigest()


def correctness(binary, traces):
    rng = random.Random(775)
    for case in range(64):
        cap = 2 + case % 9
        width = 1 << (case % 6)
        period = 1 + case % 13
        keys = [rng.randrange(1 + case % 23) for _ in range(193)]
        path = traces / f"random-{case}.txt"
        path.write_text(" ".join(map(str, keys)) + "\n")
        for policy in POLICIES:
            actual = invoke(binary, policy, cap, width, period, 0, path, audit=True)
            expected, _ = oracle(policy, cap, width, period, keys)
            assert actual == expected, (case, cap, width, period, policy)
    print("64 generated traces × 4 policies matched per request", flush=True)


def measure(binary, directory, trials):
    traces = directory / "traces"
    traces.mkdir(parents=True, exist_ok=False)
    if hasattr(os, "sched_getaffinity"):
        cpus = sorted(os.sched_getaffinity(0))
        os.sched_setaffinity(0, {cpus[0]})
        print(f"pinned CPU {cpus[0]} from {len(cpus)} permitted CPUs", flush=True)

    correctness(binary, traces)
    with (directory / "runs.jsonl").open("w") as output:
        for name, cap, warm, keys in workloads():
            width, period = 4 * cap, 16 * cap
            trace = " ".join(map(str, itertools.chain(warm, keys))) + "\n"
            path = traces / f"{name}.txt"
            path.write_text(trace)
            expected_hits = {}
            for policy in POLICIES:
                actual = invoke(binary, policy, cap, width, period, len(warm), path, audit=True)
                expected, operations = oracle(policy, cap, width, period, warm + keys)
                assert actual == expected, (name, policy)
                expected_hits[policy] = (
                    expected[:len(warm)].count("1"),
                    expected[len(warm):].count("1"),
                )
                early_hits = expected[len(warm):len(warm) + 1024].count("1")
                print(name, policy, digest(actual), *expected_hits[policy], len(keys),
                      f"early_hits={early_hits}", f"contests,wins,resets={operations}", flush=True)

            def sample(kind, block, position, policy):
                values = [int(x) for x in invoke(
                    binary, policy, cap, width, period, len(warm), path
                ).split()]
                hits, ns, setup, warm_hits, warm_ns, teardown = values
                assert (warm_hits, hits) == expected_hits[policy]
                record = dict(case=name, policy=policy, kind=kind, block=block,
                              position=position, requests=len(keys), hits=hits, ns=ns,
                              setup_ns=setup, warm_ns=warm_ns, teardown_ns=teardown,
                              warm_hits=warm_hits, warm_requests=len(warm),
                              trace_sha256=digest(trace), capacity=cap, period=period, width=width)
                output.write(json.dumps(record, sort_keys=True) + "\n")
                output.flush()

            for position, policy in enumerate(POLICIES):
                sample("warmup", 0, position, policy)
            for block in range(trials):
                for position, index in enumerate(ORDERS[block % 4]):
                    sample("timed", block, position, POLICIES[index])
                # These are separately launched identical-policy controls.
                for position in range(2):
                    sample("aa", block, position, "lru")


def summarize(directory):
    records = [json.loads(line) for line in (directory / "runs.jsonl").read_text().splitlines()]
    print("case  hit-count/requests  median [min,max] ns/request by policy  A/A max  CPU  +1000ns miss")
    for case in dict.fromkeys(r["case"] for r in records):
        rows = [r for r in records if r["case"] == case]
        first = rows[0]
        n = first["requests"]
        groups = {
            p: [r for r in rows if r["kind"] == "timed" and r["policy"] == p]
            for p in POLICIES
        }
        times = {p: [r["ns"] / n for r in group] for p, group in groups.items()}
        hits = {p: group[0]["hits"] for p, group in groups.items()}
        aa = [r["ns"] for r in rows if r["kind"] == "aa"]
        spread = max(abs(a - b) / max(a, b) for a, b in zip(aa[::2], aa[1::2]))

        def pick(miss_ns):
            costs = {p: [x + (1 - hits[p] / n) * miss_ns for x in seq] for p, seq in times.items()}
            fastest = min(POLICIES, key=lambda p: statistics.median(costs[p]))
            for other in POLICIES:
                if fastest == other:
                    continue
                ratios = [a / b for a, b in zip(costs[fastest], costs[other])]
                if statistics.median(ratios) >= 0.97 or sum(x < 1 for x in ratios) < 7:
                    return "unresolved"
            return fastest

        print(case, f"{n} refs", "  ".join(
            f"{p}={hits[p]}/{statistics.median(seq):.2f}[{min(seq):.2f},{max(seq):.2f}]"
            for p, seq in times.items()), f"AA-max={spread:.1%}", pick(0), pick(1000))
        print("  setup/teardown median ns:", " ".join(
            f'{p}={statistics.median([r["setup_ns"] for r in group]):g}/'
            f'{statistics.median([r["teardown_ns"] for r in group]):g}'
            for p, group in groups.items()))


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("directory", type=Path)
    parser.add_argument("--binary", type=Path)
    args = parser.parse_args()
    if args.binary is None:
        summarize(args.directory)
    else:
        measure(args.binary.resolve(), args.directory, 8)
        summarize(args.directory)


if __name__ == "__main__":
    main()
