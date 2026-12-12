"""Run fresh, paired process blocks and retain all timing observations."""

import hashlib
import json
import os
from pathlib import Path
import statistics
import subprocess
import sys

WORKLOADS = ("tiny", "wide", "narrow", "periodic")
CANDIDATES = ("scan", "sa", "fm16-8", "fm64-8", "fm64-64")
PHASES = ("build", "count", "locate")
PAIRS = 8


def execute(command, log):
    result = subprocess.run(command, text=True, capture_output=True, check=False)
    log.write(json.dumps(dict(argv=command, code=result.returncode, stdout=result.stdout,
                              stderr=result.stderr)) + "\n")
    log.flush()
    result.check_returncode()
    return result.stdout


def summarize(samples):
    median = statistics.median
    order = sorted(samples, key=lambda name: median(samples[name]))
    fastest = order[0]
    comparisons = {}
    for name in order[1:]:
        ratios = [b / a for a, b in zip(samples[fastest], samples[name])]
        comparisons[name] = {
            "paired": [min(ratios), median(ratios), max(ratios)],
            "forward": median(ratios[::2]),
            "reverse": median(ratios[1::2]),
            "wins": sum(ratio > 1 for ratio in ratios),
        }
    winner = fastest if all(
        min(result["forward"], result["reverse"]) >= 1.03 and result["wins"] >= 7
        for result in comparisons.values()
    ) else "unresolved"
    return {
        "winner": winner, "lowest_median": fastest,
        "candidates": {
            name: dict(median=median(values), mad=median(abs(v - median(values)) for v in values))
            for name, values in samples.items()
        },
        "comparisons": comparisons,
    }


def run(binary, root, log):
    summary = {}
    for case_index, case in enumerate(WORKLOADS):
        raw = execute([binary, case, "verify"], log)
        trips = [line.split(",") for line in raw.splitlines()]
        model = {name: (int(size), int(matches), int(steps))
                 for name, size, matches, steps in trips[:-1]}
        _, count, locate, queries = trips[-1]
        summary[case] = dict(capacity_matches_lf=model, queries=int(queries))
        for phase_index, phase in enumerate(PHASES):
            names = list(CANDIDATES[1:] if phase == "build" else CANDIDATES)
            rotation = (case_index + phase_index) % len(names)
            names = names[rotation:] + names[:rotation]
            samples = {name: [] for name in names}
            for block in range(-1, PAIRS):
                order = names if block % 2 == 0 else names[::-1]
                for name in order:
                    observed = execute([binary, case, phase, name], log)
                    ns, operations, digest = map(int, observed.strip().split(","))
                    assert ns > 0 and operations > 0
                    if phase == "build":
                        assert operations == 1 and digest == model[name][0]
                    else:
                        assert operations % int(queries) == 0
                        expected = int(count if phase == "count" else locate)
                        assert digest == expected * (operations // int(queries))
                    if block >= 0:
                        samples[name].append(ns / operations)
            summary[case][phase] = summarize(samples)
    install = dict(binary_sha256=hashlib.sha256(Path(binary).read_bytes()).hexdigest(),
                   pinned_cpu=sorted(os.sched_getaffinity(0)) if sys.platform == "linux" else None,
                   warmup_batches=1, measured_blocks=PAIRS, discarded_blocks=1)
    (root / "summary.json").write_text(json.dumps(dict(metadata=install, workloads=summary), indent=2))


def main():
    binary = str(Path(sys.argv[1]).resolve())
    root = Path(sys.argv[2])
    with (root / "attempts.jsonl").open("x") as log:
        run(binary, root, log)


if __name__ == "__main__":
    main()
