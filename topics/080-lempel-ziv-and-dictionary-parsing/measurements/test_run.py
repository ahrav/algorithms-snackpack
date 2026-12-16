#!/usr/bin/env python3
"""Behavioral check for run.py and replay.sh against stub processes.

A stub `taskset` drops its CPU arguments and runs the command, and stub `rustc` and
`lscpu` print their arguments, so the test needs no toolchain. A stub binary plays
`portfolio`: it counts its calls and prints a record with an all-zero input, a literal
stream, and the six-byte optimal stream for the 32-byte optimal candidate. In the failure
cases its fifth call exits 3, sleeps past a one-second limit, or prints a record the runner
must refuse. The runner must leave the four earlier ok rows and that attempt's row in
records.jsonl and start no further process. A complete run must produce the 816 rows of the
declared schedule. replay.sh must create its output directory where the caller names it.
Run from anywhere: python3 topics/080-lempel-ziv-and-dictionary-parsing/measurements/test_run.py
"""
import json
import os
import pathlib
import shutil
import subprocess
import sys
import tempfile
import unittest

HERE = pathlib.Path(__file__).resolve().parent
RUNNER = HERE / "run.py"
REPLAY = HERE / "replay.sh"
FLAGS = "--edition=2024 -C opt-level=3 -C target-cpu=native"

TASKSET = '#!/bin/sh\nshift 2\nexec "$@"\n'
PRINT_ARGS = '#!/bin/sh\necho "$(basename "$0") $*"\n'

OPTIMAL_STREAM = 'if [ "$name" = optimal ] && [ "$n" = 32 ]; then encoded=00000101001f; fi\n'

# FIFTH marks the shell command each test supplies for the fifth call.
PORTFOLIO = """#!/bin/sh
echo call >> "$STUB_CALLS"
name=$1 shape=$2 n=$3 operation=$4 reps=$5 ns=1000
input=$(printf "%0$((2 * n))d" 0)
encoded=$(printf "%0$((4 * n))d" 0)
OPTIMAL_STREAMif [ "$(wc -l < "$STUB_CALLS")" -eq 5 ]; then
    :
    FIFTH
fi
printf '{"candidate":"%s","shape":"%s","n":%s,"operation":"%s","reps":%s,"ns":%s,"size":%s,' \\
    "$name" "$shape" "$n" "$operation" "$reps" "$ns" $((${#encoded} / 2))
printf '"probes":0,"comparisons":0,"input_hex":"%s","encoded_hex":"%s"}\\n' "$input" "$encoded"
"""

# replay.sh runs the files its compiler writes, so this rustc leaves a script at the -o path.
BUILDING_RUSTC = """#!/bin/sh
out=
while [ $# -gt 0 ]; do [ "$1" = -o ] && out=$2; shift; done
if [ -n "$out" ]; then printf '#!/bin/sh\\necho stub\\n' > "$out"; chmod +x "$out"; else echo 'rustc stub'; fi
"""


def schedule():
    """The declared order as (candidate, shape, n, operation, reps, block, position, role)."""
    names = ["greedy", "lazy", "optimal", "chain4"]
    orders = ["0123", "1230", "2301", "3210", "0321", "1032"]
    for n, reps in [(32, 512), (512, 64), (4096, 8)]:
        for shape in ["random", "run", "trap", "prefix"]:
            for operation in ["encode", "decode"]:
                for block in range(-1, 6):
                    seq = [(names[int(k)], "main") for k in orders[max(block, 0)]]
                    if block >= 0 and block % 2 == 0:
                        seq.insert(0, ("greedy", "duplicate"))
                    elif block >= 0:
                        seq.append(("greedy", "duplicate"))
                    for position, (name, role) in enumerate(seq):
                        yield name, shape, n, operation, reps, block, position, role


def labels(rows):
    return [(v["candidate"], v["shape"], v["n"], v["operation"], v["reps"], v["block"],
             v["position"], v["role"]) for v in rows]


class Runner(unittest.TestCase):
    def setUp(self):
        self.fresh()

    def fresh(self):
        """Give the next run its own scratch tree; a test with several cases calls this per case."""
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        self.scratch = pathlib.Path(scratch.name).resolve()
        self.out = self.scratch / "out"
        self.calls = self.scratch / "calls"
        self.binary = self.scratch / "portfolio"
        self.stubs = self.scratch / "bin"
        self.stubs.mkdir()

    def env(self, fifth=":", taskset=True, rustc=PRINT_ARGS, optimal_stream=OPTIMAL_STREAM):
        bodies = {"rustc": rustc, "lscpu": PRINT_ARGS}
        path = f"{self.stubs}{os.pathsep}{os.environ['PATH']}"
        if taskset:
            bodies["taskset"] = TASKSET
        else:
            # The stubs call basename; this PATH holds nothing else.
            os.symlink(shutil.which("basename") or "/usr/bin/basename", self.stubs / "basename")
            path = str(self.stubs)
        for name, body in bodies.items():
            (self.stubs / name).write_text(body)
            (self.stubs / name).chmod(0o755)
        self.binary.write_text(PORTFOLIO.replace("OPTIMAL_STREAM", optimal_stream).replace("FIFTH", fifth))
        self.binary.chmod(0o755)
        return dict(os.environ, PATH=path, STUB_CALLS=str(self.calls))

    def run_runner(self, fifth=":", options=(), python=(), binary=None, **env):
        command = [sys.executable, *python, str(RUNNER), "--binary", binary or str(self.binary),
                   "--out", str(self.out), f"--flags={FLAGS}", *options]
        done = subprocess.run(command, env=self.env(fifth, **env), cwd=self.scratch, timeout=300,
                              stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        return done.returncode, done.stdout.decode(errors="replace")

    def rows(self):
        return [json.loads(line) for line in (self.out / "records.jsonl").read_text().splitlines()]

    def halted(self, fifth, status, **options):
        """Run with a fifth process that misbehaves; return that attempt's row."""
        code, output = self.run_runner(fifth, **options)
        self.assertNotEqual(code, 0, output)
        rows = self.rows()
        expected = list(schedule())[:5]
        self.assertEqual(labels(rows), expected, output)
        self.assertEqual([v["status"] for v in rows], ["ok"] * 4 + [status], output)
        last = rows[4]
        self.assertEqual(last["args"][3:], [str(self.binary), *map(str, expected[4][:5])])
        self.assertNotIn("encoded_hex", last)
        self.assertEqual(len(self.calls.read_text().splitlines()), 5, "a sixth process started")
        return last

    def test_complete_schedule_writes_every_row_with_declared_selectors(self):
        code, output = self.run_runner()
        self.assertEqual(code, 0, output)
        self.assertEqual(json.loads(output.splitlines()[-1])["records"], 816)
        rows = self.rows()
        expected = list(schedule())
        self.assertEqual(len(expected), 816)
        self.assertEqual(labels(rows), expected)
        self.assertEqual({v["status"] for v in rows}, {"ok"})
        self.assertEqual(sum(v["warmup"] for v in rows), 96)
        self.assertEqual(sum(v["role"] == "duplicate" for v in rows), 144)
        for index, selectors in enumerate(expected):
            row = rows[index]
            self.assertEqual(row["args"][:2] + row["args"][3:],
                             ["taskset", "-c", str(self.binary), *map(str, selectors[:5])])

    def test_environment_records_the_supplied_flags_and_their_cfg(self):
        code, output = self.run_runner("exit 3")
        self.assertNotEqual(code, 0, output)
        environment = json.loads((self.out / "environment.json").read_text())
        self.assertEqual(environment["flags"], FLAGS)
        self.assertEqual(environment["target_features"], f"rustc {FLAGS} --print cfg\n")
        self.assertEqual(environment["process_timeout_s"], 120.0)

    def test_nonzero_exit_is_retained_before_halting(self):
        last = self.halted("printf 'stub failure \\377\\n'; exit 3", "failed")
        self.assertEqual(last["returncode"], 3)
        self.assertEqual(last["output"], "stub failure \ufffd\n")

    def test_timed_out_process_is_retained_before_halting(self):
        last = self.halted("echo partial; exec sleep 5", "timeout", options=["--timeout", "1"])
        self.assertEqual(last["timeout_s"], 1.0)
        self.assertEqual(last["output"], "partial\n")

    def test_process_that_cannot_start_is_retained_before_halting(self):
        code, output = self.run_runner(taskset=False)
        self.assertNotEqual(code, 0, output)
        rows = self.rows()
        self.assertEqual(labels(rows), list(schedule())[:1])
        self.assertEqual(rows[0]["status"], "failed")
        self.assertIn("taskset", rows[0]["error"])
        self.assertFalse(self.calls.exists(), "a timed process started")

    def test_record_the_runner_cannot_accept_is_retained_before_halting(self):
        cases = {
            "echo not json; exit 0": "JSONDecodeError",
            "echo '{}'; exit 0": "KeyError",
            "name=lazy": "candidate is 'lazy', invoked with 'greedy'",
            "shape=run": "shape is 'run', invoked with 'random'",
            "operation=decode": "operation is 'decode', invoked with 'encode'",
            "reps=1": "reps is 1, invoked with 512",
            "ns=0": "ns is not a positive integer",
            "ns=1.5": "ns is not a positive integer",
            "input=${input}00": "n or size disagrees with the hex fields",
            "input=01${input#00}": "input differs from an earlier process of this size and shape",
            "encoded=0001${encoded#0000}": "stream reconstructs other bytes",
            "encoded=${encoded%0000}01410003": "invalid copy",
            "encoded=000001000003${encoded#000000000000}": "invalid copy",
            "encoded=${encoded}0000": "output cap",
            "encoded=00000101001e": "stream reconstructs other bytes",
        }
        for fifth, reason in cases.items():
            for python in [(), ("-O",)]:
                with self.subTest(fifth=fifth, python=python):
                    self.fresh()
                    last = self.halted(fifth, "malformed", python=python)
                    self.assertIn(reason, last["reason"])
                    self.assertIn("output", last)

    def test_optimal_record_above_the_optimal_cost_is_refused(self):
        # The third process is the optimal candidate on 32 bytes; its literal stream costs 64.
        code, output = self.run_runner(python=["-O"], optimal_stream="")
        self.assertNotEqual(code, 0, output)
        rows = self.rows()
        self.assertEqual([v["status"] for v in rows], ["ok", "ok", "malformed"])
        self.assertEqual(rows[2]["reason"], "ValueError: size 64 against optimal cost 6")

    def test_unusable_limit_stops_before_the_output_directory_exists(self):
        for limit in ["nan", "inf", "-inf", "0", "-1", "soon", ""]:
            with self.subTest(limit=limit):
                self.fresh()
                code, output = self.run_runner(options=[f"--timeout={limit}"])
                self.assertNotEqual(code, 0, output)
                self.assertIn("--timeout", output)
                self.assertFalse(self.out.exists())

    def test_earlier_records_are_kept(self):
        self.out.mkdir()
        (self.out / "records.jsonl").write_text("earlier run\n")
        code, output = self.run_runner()
        self.assertNotEqual(code, 0, output)
        self.assertEqual((self.out / "records.jsonl").read_text(), "earlier run\n")
        self.assertFalse((self.out / "environment.json").exists())
        self.assertFalse(self.calls.exists(), "a timed process started")

    def test_relative_binary_path_names_the_hashed_file(self):
        code, output = self.run_runner("exit 3", binary="portfolio")
        self.assertNotEqual(code, 0, output)
        rows = self.rows()
        self.assertEqual([v["status"] for v in rows], ["ok"] * 4 + ["failed"], output)
        self.assertEqual(rows[0]["args"][3], str(self.binary))

    def replay(self, argument):
        env = self.env(rustc=BUILDING_RUSTC)
        done = subprocess.run(["sh", str(REPLAY), argument], env=env, cwd=self.scratch, timeout=300,
                              stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        return done.returncode, done.stdout.decode(errors="replace")

    def test_replay_writes_into_the_directory_the_caller_names(self):
        name = f"replay-{os.getpid()}"
        stray = HERE.parent / name
        self.addCleanup(shutil.rmtree, stray, ignore_errors=True)
        code, output = self.replay(name)
        # The stub build prints no record, so the runner halts on its first process.
        self.assertNotEqual(code, 0, output)
        self.assertFalse(stray.exists(), "replay.sh wrote inside the topic directory")
        produced = self.scratch / name
        rows = [json.loads(line) for line in (produced / "records.jsonl").read_text().splitlines()]
        self.assertEqual([v["status"] for v in rows], ["malformed"])
        self.assertEqual(rows[0]["args"][3], str(produced / "portfolio"))
        self.assertEqual(json.loads((produced / "environment.json").read_text())["flags"], FLAGS)

    def test_replay_refuses_an_existing_directory(self):
        self.out.mkdir()
        code, output = self.replay(str(self.out))
        self.assertNotEqual(code, 0, output)
        self.assertEqual(list(self.out.iterdir()), [])


if __name__ == "__main__":
    unittest.main()
