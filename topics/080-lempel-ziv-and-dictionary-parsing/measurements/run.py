#!/usr/bin/env python3
"""Frozen six-process paired experiment with independent stream verification."""
import argparse
import hashlib
import json
import math
import os
import pathlib
import platform
import subprocess

NAMES = ["greedy", "lazy", "optimal", "chain4"]
ORDERS = [[0, 1, 2, 3], [1, 2, 3, 0], [2, 3, 0, 1], [3, 2, 1, 0], [0, 3, 2, 1], [1, 0, 3, 2]]


def decode(raw, cap):
    result = []
    i = 0
    while i < len(raw):
        tag = raw[i]
        i += 1
        if tag == 0:
            if i >= len(raw):
                raise ValueError("truncated literal")
            result.append(raw[i])
            i += 1
        elif tag == 1:
            if i + 3 > len(raw):
                raise ValueError("truncated copy")
            distance = raw[i] + 256 * raw[i + 1]
            length = raw[i + 2]
            i += 3
            if not (1 <= distance <= min(64, len(result)) and 3 <= length <= 32):
                raise ValueError("invalid copy")
            seed = result[-distance:]
            result.extend(seed[k % distance] for k in range(length))
        else:
            raise ValueError("unknown tag")
        if len(result) > cap:
            raise ValueError("output cap")
    return bytes(result)


def validate(r, invoked, inputs):
    """Raise ValueError unless the record repeats its invocation and its stream reconstructs the cell input."""
    for key, value in invoked.items():
        if r[key] != value:
            raise ValueError(f"{key} is {r[key]!r}, invoked with {value!r}")
    if type(r["ns"]) is not int or r["ns"] <= 0:
        raise ValueError("ns is not a positive integer")
    source = bytes.fromhex(r["input_hex"])
    encoded = bytes.fromhex(r["encoded_hex"])
    if len(source) != r["n"] or len(encoded) != r["size"]:
        raise ValueError("n or size disagrees with the hex fields")
    if inputs.setdefault((r["n"], r["shape"]), source) != source:
        raise ValueError("input differs from an earlier process of this size and shape")
    if decode(encoded, len(source)) != source:
        raise ValueError("stream reconstructs other bytes")
    if len(source) == 32:
        costs = [0] * (len(source) + 1)
        for i in range(len(source) - 1, -1, -1):
            choices = [2 + costs[i + 1]]
            for d in range(1, min(i, 64) + 1):
                for length in range(3, min(32, len(source) - i) + 1):
                    if all(source[i + k] == source[i - d + k % d] for k in range(length)):
                        choices.append(4 + costs[i + length])
            costs[i] = min(choices)
        if r["size"] < costs[0] or (r["candidate"] == "optimal" and r["size"] != costs[0]):
            raise ValueError(f"size {r['size']} against optimal cost {costs[0]}")


def text(captured):
    return (captured or b"").decode(errors="replace")


def attempt(command, invoked, labels, timeout, inputs):
    """Run one process. Return its records.jsonl row; status is ok, failed, timeout or malformed."""
    try:
        done = subprocess.run(command, capture_output=True, timeout=timeout)
    except subprocess.TimeoutExpired as expired:
        output = text(expired.stdout) + text(expired.stderr)
        detail = {"status": "timeout", "timeout_s": timeout, "output": output}
    except OSError as error:
        detail = {"status": "failed", "error": str(error)}
    else:
        output = text(done.stdout)
        if done.returncode:
            detail = {"status": "failed", "returncode": done.returncode, "output": output + text(done.stderr)}
        else:
            try:
                r = json.loads(output)
                validate(r, invoked, inputs)
                return {**r, **labels, "status": "ok", "args": command}
            except (ValueError, KeyError, TypeError) as error:
                detail = {"status": "malformed", "reason": f"{type(error).__name__}: {error}", "output": output}
    return {**invoked, **labels, **detail, "args": command}


def environment(binary, cpus, cpu, flags, timeout):
    return {
        "hostname": platform.node(),
        "architecture": platform.machine(),
        "uname": platform.uname()._asdict(),
        "available_cpus": cpus,
        "selected_cpu": cpu,
        "compiler": subprocess.check_output(["rustc", "-vV"], text=True),
        "lscpu": subprocess.check_output(["lscpu"], text=True),
        "flags": flags,
        "target_features": subprocess.check_output(["rustc", *flags.split(), "--print", "cfg"], text=True),
        "binary_sha256": hashlib.sha256(binary.read_bytes()).hexdigest(),
        "runner_sha256": hashlib.sha256(pathlib.Path(__file__).read_bytes()).hexdigest(),
        "process_timeout_s": timeout,
    }


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--binary", required=True)
    p.add_argument("--out", required=True)
    p.add_argument("--flags", required=True, help="rustc flags that built the binary; recorded and passed to --print cfg")
    p.add_argument("--timeout", type=float, default=120, help="seconds allowed per timed process")
    a = p.parse_args()
    if not 0 < a.timeout < math.inf:
        p.error("--timeout must be a positive finite number of seconds")
    binary = pathlib.Path(a.binary).resolve()
    out = pathlib.Path(a.out)
    out.mkdir(parents=True, exist_ok=True)
    cpus = sorted(os.sched_getaffinity(0))
    cpu = cpus[0]
    count = 0
    inputs = {}
    with (out / "records.jsonl").open("x") as f:
        meta = environment(binary, cpus, cpu, a.flags, a.timeout)
        (out / "environment.json").write_text(json.dumps(meta, indent=2) + "\n")
        for n, reps in [(32, 512), (512, 64), (4096, 8)]:
            for shape in ["random", "run", "trap", "prefix"]:
                for operation in ["encode", "decode"]:
                    for block in range(-1, 6):
                        seq = [(NAMES[k], "main") for k in ORDERS[max(block, 0)]]
                        if block >= 0:
                            seq.insert(0 if block % 2 == 0 else len(seq), ("greedy", "duplicate"))
                        for position, (name, role) in enumerate(seq):
                            invoked = {"candidate": name, "shape": shape, "n": n, "operation": operation, "reps": reps}
                            labels = {"block": block, "position": position, "role": role, "warmup": block < 0}
                            command = ["taskset", "-c", str(cpu), str(binary), name, shape, str(n), operation, str(reps)]
                            row = attempt(command, invoked, labels, a.timeout, inputs)
                            f.write(json.dumps(row, separators=(",", ":")) + "\n")
                            f.flush()
                            if row["status"] != "ok":
                                kept = {k: v for k, v in row.items() if k != "output"}
                                raise SystemExit("attempt " + row["status"] + "; retained in records.jsonl: " + json.dumps(kept))
                            count += 1
    print(json.dumps({"host": platform.node(), "records": count, "out": str(out)}))


if __name__ == "__main__":
    main()
