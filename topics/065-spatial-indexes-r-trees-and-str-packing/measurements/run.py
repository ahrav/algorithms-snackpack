"""Run the frozen process schedule after building the standalone replay image."""
import csv
import itertools
import os
from pathlib import Path
import subprocess
import sys

CASES = ("tiny", "clustered", "elongated", "wide", "overlap", "large")
METHODS = ("scan", "incremental", "str")
ORDERS = tuple(itertools.permutations(METHODS)) * 2


def main():
    binary = str(Path(sys.argv[1]).resolve())
    bound_cpu = sorted(os.sched_getaffinity(0))[1]
    print(f"replay_cpu={bound_cpu}", flush=True)
    os.sched_setaffinity(0, {bound_cpu})

    with open("counts.csv", "w", newline="") as countfile, open(
        "processes.csv", "w", newline=""
    ) as timings:
        counts = csv.writer(countfile)
        counts.writerow(("case", "method", "node_boxes", "object_boxes", "candidates", "hits"))
        records = csv.writer(timings)
        records.writerow(("case", "block", "position", "method", "build_ns",
                          "first_ns", "batch_ns", "drop_ns", "queries", "digest"))
        for case in CASES:
            expected = None
            for method in METHODS:
                result = subprocess.check_output([binary, case, method, "check"], text=True).split()
                assert len(result) == 4
                if expected is None:
                    expected = result[2:]
                assert result[2:] == expected
                counts.writerow((case, method, *result))
            expected = None
            for block, order in enumerate((METHODS, *ORDERS)):
                for position, method in enumerate(order):
                    result = subprocess.check_output([binary, case, method], text=True).split()
                    assert len(result) == 6
                    if expected is None:
                        expected = result[-2:]
                    assert expected == result[-2:]
                    records.writerow((case, block, position, method, *result))
                timings.flush()


if __name__ == "__main__":
    main()
