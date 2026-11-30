"""Run fixed native process blocks and compare all pairs against A/A."""
import argparse
import hashlib
import itertools
import json
import os
from pathlib import Path
import platform
import statistics
import subprocess
import tempfile

NAMES = ("central", "direct", "batch")
WORK = {
    "cold": (96, 0, 0),
    "local": (73728, 0, 0),
    "mixed": (73728, 9216, 576),
    "striped": (73728, 73728, 4608),
    "hot": (73728, 18432, 1152),
}
ROOT = Path(__file__).resolve().parent.parent


def call(command, **kwargs):
    return subprocess.check_output(command, text=True, **kwargs).strip()


def measure(binary, out, affinity):
    result = {}
    with (out / "samples.jsonl").open("x") as stream:
        for shape, counts in WORK.items():
            expected = dict(zip(NAMES, counts))

            def one(policy, phase, block, position, verify=False):
                args = [*affinity, str(binary), shape, policy]
                if verify:
                    args.append("--verify")
                ns, setup, observed = map(int, call(args, timeout=20).split())
                assert observed == expected[policy], (shape, policy, observed)
                print(json.dumps(dict(shape=shape, policy=policy, phase=phase, block=block,
                                      position=position, elapsed_ns=ns, setup_ns=setup,
                                      return_publications=observed)), file=stream, flush=True)
                return ns

            for position, name in enumerate(NAMES):
                one(name, "verify", 0, position, verify=True)
                one(name, "warmup", 0, position)
            samples = []
            noise = []
            for block, order in enumerate(list(itertools.permutations(NAMES)) * 2):
                if block % 2:
                    aa = [one("direct", "aa", block, pos) for pos in range(2)]
                samples.append({name: one(name, "timed", block, pos)
                                for pos, name in enumerate(order)})
                if block % 2 == 0:
                    aa = [one("direct", "aa", block, pos) for pos in range(2)]
                noise.append(max(aa) / min(aa) - 1)
            aa_median = statistics.median(noise)
            ratios = {}
            winners = []
            for name in NAMES:
                comparisons = {}
                for other in NAMES:
                    if other == name:
                        continue
                    paired = [sample[name] / sample[other] for sample in samples]
                    comparisons[other] = {
                        "median_ratio": statistics.median(paired),
                        "wins": sum(ratio < 1 for ratio in paired),
                    }
                ratios[name] = comparisons
                if aa_median <= 0.15 and all(
                    pair["median_ratio"] <= 0.90 and pair["wins"] >= 10
                    for pair in comparisons.values()
                ):
                    winners.append(name)
            summary = {}
            for name in NAMES:
                values = [sample[name] / 1_000_000 for sample in samples]
                p25, _, p75 = statistics.quantiles(values, n=4, method="inclusive")
                summary[name] = [round(value, 4) for value in (statistics.median(values), p25, p75)]
            result[shape] = dict(winner=winners[0] if winners else "unresolved",
                                 aa_median=round(aa_median, 4), median_p25_p75_ms=summary,
                                 pairs=ratios, return_publications=expected)
    return result


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--out", type=Path)
    parser.add_argument("--cpus", help="Linux taskset CPU list, confined to one processor locality")
    parser.add_argument("--source", default="working-tree")
    parser.add_argument("--rustc", default=os.environ.get("RUSTC", "rustc"))
    args = parser.parse_args()
    out = (args.out or Path(tempfile.mkdtemp(prefix="free-list-results-"))).resolve()
    out.mkdir(parents=True, exist_ok=True)
    compiler = [args.rustc]
    flags = ["--edition=2024", "-C", "opt-level=3", "-C", "target-cpu=native"]
    affinity = ["taskset", "-c", args.cpus] if args.cpus else []
    library = out / "libsharded_free_lists.rlib"
    binary, tests, demo = (out / name for name in ("returns", "ownership", "handoff"))
    (out / "toolchain.txt").write_text(call([*compiler, "-vV"]) + "\n" +
                                       call([*compiler, "--print", "cfg", *flags]) + "\n")
    for source, target, extra in [
        ("src/lib.rs", library, ["--crate-type=rlib", "--crate-name=sharded_free_lists"]),
        ("benches/returns.rs", binary, []),
        ("tests/ownership.rs", tests, ["--test", "--extern", f"sharded_free_lists={library}"]),
        ("examples/handoff.rs", demo, ["--extern", f"sharded_free_lists={library}"]),
    ]:
        subprocess.run([*compiler, *flags, *extra, str(ROOT / source), "-o", str(target)], check=True)
    (out / "correctness.txt").write_text(call([str(tests)]) + "\n" + call([str(demo)]) + "\n")
    metadata = dict(source=args.source, uname=list(platform.uname()), cpus=args.cpus,
                    flags=flags, image_sha256=hashlib.sha256(binary.read_bytes()).hexdigest())
    (out / "metadata.json").write_text(json.dumps(metadata, indent=2) + "\n")
    results = measure(binary, out, affinity)
    (out / "summary.json").write_text(json.dumps(results, indent=2) + "\n")
    print(out)


if __name__ == "__main__":
    main()
