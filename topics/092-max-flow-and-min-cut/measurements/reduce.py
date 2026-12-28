"""Require a complete schedule. All reported times are per solve."""
import csv
import json
from statistics import median
import sys
from run import schedule, LABELS, SHAPES


def reduce_rows(rows):
    actual = [(r["shape"], int(r["block"]), r["label"]) for r in rows]
    if actual != list(schedule()):
        raise ValueError("incomplete or reordered schedule")
    output = []
    for shape in SHAPES:
        for boundary, field, divisor in [("first", "first_ns", 1), ("warm", "three_ns", 3)]:
            values = {label: [int(r[field]) / divisor for r in rows
                              if r["label"] == label and r["shape"] == shape] for label in LABELS}
            if min(map(min, values.values())) <= 0:
                raise ValueError("invalid duration")

            def beats(a, b):
                return sum(100 * x <= 95 * y for x, y in zip(values[a], values[b])) >= 8

            split = beats("EK", "Copy") or beats("Copy", "EK")
            decision = "unresolved"
            if split:
                decision = "split"
            elif all(beats(x, "Dinic") for x in ("EK", "Copy")):
                decision = "EK"
            elif all(beats("Dinic", x) for x in ("EK", "Copy")):
                decision = "Dinic"
            summary = {k: [min(v), median(v), max(v)] for k, v in values.items()}
            output.append(dict(shape=shape, boundary=boundary, decision=decision, ns=summary))
    return output


if __name__ == "__main__":
    with open(sys.argv[1]) as f:
        print(json.dumps(reduce_rows(list(csv.DictReader(f))), indent=2))
