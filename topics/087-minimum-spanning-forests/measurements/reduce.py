"""Verify assignment and compute medians and paired decisions."""
import csv
import sys
from collections import defaultdict
from statistics import median, quantiles
from run import schedule, SHAPES, MODES

def reduce_file(path):
    rows = defaultdict(lambda: defaultdict(list))
    with open(path, newline="") as f:
        data = list(csv.DictReader(f))
    assert [(d["shape"],d["mode"],int(d["block"]),d["label"]) for d in data] == list(schedule())
    for d in data:
        count, ns = int(d["count"]), int(d["ns"])
        assert count > 0 and ns > 0 and (count==1)==(d["mode"]=="first")
        rows[d["shape"],d["mode"]][d["label"]].append(ns/count)
    for shape in SHAPES:
        for mode in MODES:
            arms = rows[shape,mode]
            assert all(len(arms[k]) == 12 for k in "KAPB")
            def beats(x, y):
                ratios = [a/b for a,b in zip(arms[x],arms[y])]
                return median(ratios)<=0.95 and sum(t<1 for t in ratios)>=10
            def describe(k):
                lo,mid,hi = quantiles(arms[k], n=4, method="inclusive")
                return f"{mid:.1f} [{lo:.1f}, {hi:.1f}]"
            choice = "unresolved"
            if beats("K","A") or beats("A","K"):
                choice="control"
            else:
                for k in "KPB":
                    if all(beats(k,y) for y in "KPB" if y!=k):
                        choice=k
            yield [shape,mode,*(describe(k) for k in "KPBA"),choice]

if __name__ == "__main__":
    for row in reduce_file(sys.argv[1]):
        print("| "+" | ".join(row)+" |")
