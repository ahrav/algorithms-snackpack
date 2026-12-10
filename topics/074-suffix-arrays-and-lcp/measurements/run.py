"""Validate every workload, then compare fresh processes in balanced orders."""

import argparse
import itertools
import json
from pathlib import Path
import statistics
import subprocess
import tempfile

TOPIC = Path(__file__).resolve().parents[1]
SHAPES = ("tiny", "wide", "small-alpha", "periodic", "equal", "large")
GROUPS = {
    "build": ("direct", "doubling", "induced"),
    "lcp": ("adjacent", "kasai"),
    "query": ("scan", "array"),
}
REPEATS = {
    "tiny": {"build": 512, "lcp": 2048, "query": 64},
    "large": {"build": 1, "lcp": 1, "query": 1},
}
DEFAULT_REPEATS = {"build": 3, "lcp": 2, "query": 2}
FLAGS = ("--edition=2024", "-C", "opt-level=3", "-C", "target-cpu=native")


def compile_driver(directory):
    library = directory / "libsuffix_arrays_and_lcp.rlib"
    binary = directory / "portfolio"
    subprocess.run(
        ["rustc", *FLAGS, "--crate-name=suffix_arrays_and_lcp", "--crate-type=rlib",
         str(TOPIC / "src/lib.rs"), "-o", str(library)], check=True,
    )
    subprocess.run(
        ["rustc", *FLAGS, "--extern", f"suffix_arrays_and_lcp={library}",
         str(TOPIC / "benches/portfolio.rs"), "-o", str(binary)], check=True,
    )
    return binary


def summarize(rows, methods):
    values = {m: [row[m] for row in rows] for m in methods}
    medians = {m: statistics.median(data) for m, data in values.items()}
    first = min(methods, key=medians.__getitem__)
    factors = {}
    for other in methods:
        if first == other:
            continue
        ratio = [row[other] / row[first] for row in rows]
        factors[other] = {
            "median": statistics.median(ratio),
            "wins": sum(value > 1 for value in ratio),
        }
    clear = all(item["median"] >= 1.05 and item["wins"] >= 10 for item in factors.values())
    iqr = {
        method: (q[0], q[2])
        for method, data in values.items()
        for q in [statistics.quantiles(data, method="inclusive")]
    }
    return {"winner": first if clear else "unresolved", "median_ns": medians,
            "iqr_ns": iqr, "leader_ratios": factors}


def run(binary):
    def process(group, shape, method, repeats):
        return subprocess.check_output(
            [str(binary), group, shape, method, str(repeats)], text=True,
        ).strip()

    verification = {s: json.loads(process("verify", s, "-", 1)) for s in SHAPES}
    discarded = []
    raw = []
    summary = {}
    for shape in SHAPES:
        summary[shape] = {}
        for group, methods in GROUPS.items():
            repeats = REPEATS.get(shape, DEFAULT_REPEATS)[group]
            for method in methods:
                nanos = int(process(group, shape, method, repeats))
                discarded.append([shape, group, method, repeats, nanos])
            rows = []
            orders = list(itertools.permutations(methods))
            for block in range(12):
                order = orders[block % len(orders)]
                row = {}
                for method in order:
                    nanos = int(process(group, shape, method, repeats))
                    row[method] = nanos / repeats
                    raw.append([shape, group, block, method, repeats, nanos])
                rows.append(row)
            summary[shape][group] = summarize(rows, methods)
    return {"verification": verification, "discarded": discarded, "raw": raw,
            "summary": summary}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, help="use an existing release driver")
    parser.add_argument("--output", type=Path, help="write raw samples and summary as JSON")
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="suffix-array-build-") as scratch:
        binary = args.binary.resolve() if args.binary else compile_driver(Path(scratch))
        results = run(binary)
    if args.output:
        args.output.write_text(json.dumps(results, indent=2) + "\n")
    print(json.dumps(results["summary"], indent=2))


if __name__ == "__main__":
    main()
