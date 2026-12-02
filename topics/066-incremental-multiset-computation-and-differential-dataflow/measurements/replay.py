"""Replay exact native binaries in paired order and check every answer."""

import csv
import itertools
import json
import os
from pathlib import Path
import subprocess
import sys

MODES = ("rebuild", "raw", "consolidated")
WORKLOADS = ("tiny", "sparse", "dense", "skew", "cancel")
EPOCHS = 64


def oracle(workload):
    """Build fresh left/right snapshots from signed per-key histories."""
    keys = 8 if workload == "tiny" else 32768
    width = {"tiny": 6, "sparse": 12, "dense": keys, "skew": 1024, "cancel": 4096}[workload]
    offsets = [0] * keys
    expected = []
    changed = []
    for epoch in range(EPOCHS):
        direction = 1 - 2 * (epoch % 2)
        if workload == "cancel":
            # The 2047 pairs on hot keys cancel. The first pair is replaced
            # by one real change and one zero-weight record.
            offsets[16 + epoch] += direction
            changed.append(1)
        elif workload == "skew":
            for key in range(16):
                offsets[key] += 64 * direction
            changed.append(16)
        else:
            for index in range(width):
                offsets[(epoch * 37 - index * (keys - 8191)) % keys] += direction
            changed.append(width)
        left = [128 + key % 7 + change for key, change in enumerate(offsets)]
        right = [128 + key % 11 - change for key, change in enumerate(offsets)]
        assert min(left) >= 0 and min(right) >= 0
        expected.append(sum(a * b for a, b in zip(left, right)))
    return expected, {
        "key_slots": keys,
        "epochs": EPOCHS,
        "raw_updates": width * EPOCHS,
        "nonzero_keys": sum(changed),
        "full_scan_key_products": keys * EPOCHS,
        "max_scratch_updates": width,
        "answer_count": EPOCHS,
    }


def main():
    binary = str(Path(sys.argv[1]).resolve())
    output = Path(sys.argv[2])
    cpu = min(os.sched_getaffinity(0)) if hasattr(os, "sched_getaffinity") else None
    if cpu is not None:
        os.sched_setaffinity(0, {cpu})
    output.mkdir(parents=True, exist_ok=True)
    oracles = {name: oracle(name) for name in WORKLOADS}
    plans = list(itertools.permutations(MODES))
    metadata = {
        "cpu": cpu,
        "orders": plans,
        "workloads": {name: {"answers": answers, **counts}
                      for name, (answers, counts) in oracles.items()},
    }
    (output / "design.json").write_text(json.dumps(metadata, indent=2) + "\n")
    with (output / "samples.tsv").open("w") as stream:
        writer = csv.writer(stream, delimiter="\t")
        writer.writerow(("workload", "block", "position", "method", "setup_ns", "replay_ns", "answers"))
        for index, name in enumerate(WORKLOADS):
            for block in range(-1, len(plans)):
                for position, mode in enumerate(plans[(block + index) % len(plans)]):
                    result = subprocess.check_output([binary, mode, name], text=True).strip()
                    setup, replay, serialized = result.split("\t")
                    actual = [int(value) for value in serialized.split(",")]
                    assert actual == oracles[name][0], (name, block, mode, actual)
                    writer.writerow((name, block, position, mode, setup, replay, serialized))
                    stream.flush()
    print("Verified 90 measured processes, 15 discarded process runs and all 6,720 answers.")


if __name__ == "__main__":
    main()
