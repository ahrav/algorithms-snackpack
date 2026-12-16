#!/usr/bin/env python3
"""Behavioral check for run.py attempt retention against stub processes.

Stub `rustc`, `objdump` and `lscpu` keep the real toolchain out of the test. A stub
`taskset` plays every timed process and counts its calls. In the failure cases its fifth
call exits 3 after diagnostic output that is not UTF-8, prints partial output and sleeps
past the one second limit set through TOPIC_079_PROCESS_TIMEOUT_S, or prints text that is
not one float. The runner must leave four ok rows and that attempt's row in
attempts.jsonl, start no sixth process and write no summary. One case blocks the fifth
call and kills the runner; the four flushed rows must stay readable. One stub answers
every call, and the 840 rows must follow the declared schedule. Run from anywhere:
python3 topics/079-erasure-coding-and-reconstruction/measurements/test_run.py
"""
import itertools
import json
import os
import pathlib
import signal
import subprocess
import sys
import tempfile
import time
import unittest

RUNNER = pathlib.Path(__file__).resolve().parent / "run.py"

RUSTC = """#!/bin/sh
if [ "$1" = --version ]; then echo 'rustc stub'; exit 0; fi
while [ $# -gt 1 ]; do [ "$1" = -o ] && out=$2; shift; done
printf '#!/bin/sh\\necho stub\\n' > "$out"
chmod +x "$out"
"""

ECHO = "#!/bin/sh\necho stub\n"

# The runner invokes `taskset -c <cpu> <portfolio> <mode> ...`, so $4 is the mode.
TASKSET = """#!/bin/sh
echo call >> "$STUB_CALLS"
if [ "$(wc -l < "$STUB_CALLS")" -eq 5 ]; then
    FIFTH
fi
case "$4" in table) echo 200.0 ;; xor) echo 50.0 ;; *) echo 100.0 ;; esac
"""

FAILED = "printf 'stub failure \\377\\n'; exit 3"
HANGING = "echo partial; exec sleep 5"
MALFORMED = "echo 'not a float'; exit 0"
BLOCKED = "exec sleep 60"


def schedule():
    """The declared order as (mode, phase, k, r, bytes, shape, block, discard)."""
    modes = ["bit", "table", "control"]
    for k, r in [(3, 2), (6, 3)]:
        for size in [64, 4096, 65536]:
            for shape in ["mixed", "zero"]:
                for phase in ["warm", "first", "recover"]:
                    for mode in modes:
                        yield mode, phase, k, r, size, shape, -1, True
                    for block, order in enumerate(itertools.permutations(modes)):
                        for mode in order:
                            yield mode, phase, k, r, size, shape, block, False
                yield "xor", "warm", k, r, size, shape, -1, True
                for block in range(6):
                    yield "xor", "warm", k, r, size, shape, block, False


def labels(rows):
    return [(v["mode"], v["phase"], v["k"], v["r"], v["bytes"], v["shape"], v["block"],
             v["discard"]) for v in rows]


class RunnerRetention(unittest.TestCase):
    def setUp(self):
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        self.scratch = pathlib.Path(scratch.name).resolve()
        self.out = self.scratch / "out"
        self.calls = self.scratch / "calls"

    def start(self, fifth, limit="1", own_session=False):
        stubs = self.scratch / "bin"
        stubs.mkdir()
        scripts = {"rustc": RUSTC, "objdump": ECHO, "lscpu": ECHO,
                   "taskset": TASKSET.replace("FIFTH", fifth)}
        for name, body in scripts.items():
            (stubs / name).write_text(body)
            (stubs / name).chmod(0o755)
        env = dict(os.environ, PATH=f"{stubs}{os.pathsep}{os.environ['PATH']}",
                   STUB_CALLS=str(self.calls), TOPIC_079_PROCESS_TIMEOUT_S=limit)
        return subprocess.Popen([sys.executable, str(RUNNER), str(self.out)], env=env,
                                stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                                start_new_session=own_session)

    def run_runner(self, fifth):
        process = self.start(fifth)
        output = process.communicate(timeout=300)[0].decode(errors="replace")
        return process.returncode, output

    def rows(self):
        return [json.loads(line) for line in (self.out / "attempts.jsonl").read_text().splitlines()]

    def halted(self, fifth, status):
        """Run with a fifth process that misbehaves; return that attempt's row."""
        code, output = self.run_runner(fifth)
        self.assertNotEqual(code, 0, output)
        self.assertTrue((self.out / "attempts.jsonl").exists(), output)
        rows = self.rows()
        expected = list(schedule())[:5]
        self.assertEqual(labels(rows), expected)
        self.assertEqual([v["status"] for v in rows], ["ok"] * 4 + [status])
        self.assertEqual([v["ns"] for v in rows[:4]], [100.0, 200.0, 100.0, 100.0])
        last = rows[4]
        self.assertNotIn("ns", last)
        mode, phase, k, r, size, shape = expected[4][:6]
        self.assertEqual(last["args"][-7:],
                         [str(self.out / "portfolio"), mode, phase, str(k), str(r), str(size), shape])
        self.assertEqual(len(self.calls.read_text().splitlines()), 5, "a sixth process started")
        self.assertFalse((self.out / "summary.json").exists())
        return last

    def test_nonzero_exit_is_retained_before_halting(self):
        last = self.halted(FAILED, "failed")
        self.assertEqual(last["returncode"], 3)
        self.assertIn("stub failure", last["output"])

    def test_timed_out_process_is_retained_before_halting(self):
        last = self.halted(HANGING, "timeout")
        self.assertEqual(last["timeout_s"], 1.0)
        self.assertEqual(last["output"], "partial\n")

    def test_output_that_is_not_one_float_is_retained_before_halting(self):
        last = self.halted(MALFORMED, "malformed")
        self.assertEqual(last["output"], "not a float\n")

    def test_flushed_rows_outlive_a_killed_runner(self):
        process = self.start(BLOCKED, limit="120", own_session=True)
        try:
            deadline = time.monotonic() + 60
            while not (self.calls.exists() and len(self.calls.read_text().splitlines()) == 5):
                self.assertIsNone(process.poll(), "runner exited before the fifth process")
                self.assertLess(time.monotonic(), deadline, "fifth process never started")
                time.sleep(0.05)
            self.assertTrue((self.out / "attempts.jsonl").exists())
            before = self.rows()
        finally:
            os.killpg(process.pid, signal.SIGKILL)
            process.communicate()
        self.assertEqual([v["status"] for v in before], ["ok"] * 4)
        self.assertEqual(self.rows(), before)

    def test_complete_schedule_writes_every_row_and_the_summary(self):
        code, output = self.run_runner(":")
        self.assertEqual(code, 0, output)
        rows = self.rows()
        expected = list(schedule())
        self.assertEqual(len(expected), 840)
        self.assertEqual(labels(rows), expected)
        self.assertEqual({v["status"] for v in rows}, {"ok"})
        self.assertEqual(sum(v["discard"] for v in rows), 120)
        summary = json.loads((self.out / "summary.json").read_text())
        self.assertEqual([v["selection"] for v in summary if "selection" in v], ["bit"] * 36)
        self.assertEqual(sum(v["phase"] == "xor-single-erasure" for v in summary), 12)
        self.assertEqual(json.loads(output.splitlines()[-1])["records"], 840)
        environment = json.loads((self.out / "environment.json").read_text())
        self.assertEqual(environment["process_timeout_s"], 1.0)


if __name__ == "__main__":
    unittest.main()
