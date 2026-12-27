"""Require a complete schedule. All reported times are per batch."""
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
                return sum(x <= 0.95*y for x, y in zip(values[a], values[b])) >= 6

            split = beats("Scan", "Copy") or beats("Copy", "Scan")
            winners = [a for a in LABELS[:-1] if all(beats(a, b) for b in LABELS[:-1] if b != a)]
            decision = "split" if split else (winners or ["unresolved"])[0]
            summary = {k: [min(v), median(v), max(v)] for k, v in values.items()}
            output.append(dict(shape=shape, boundary=boundary, decision=decision, ns=summary))
    return output


if __name__ == "__main__":
    with open(sys.argv[1]) as f:
        print(json.dumps(reduce_rows(list(csv.DictReader(f))), indent=2))
