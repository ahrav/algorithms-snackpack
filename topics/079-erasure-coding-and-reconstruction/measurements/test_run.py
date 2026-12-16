#!/usr/bin/env python3
"""Behavioral check for run.py attempt retention against stub processes.

Stub `rustc`, `objdump` and `lscpu` keep the real toolchain out of the test. A stub
`taskset` plays every timed process and counts its calls. In the failure cases its fifth
call exits 3 after diagnostic output that is not UTF-8, prints partial output and sleeps
past the one second limit set through TOPIC_079_PROCESS_TIMEOUT_S, or prints text that is
not one positive finite float. One case removes `taskset` from PATH. The runner must leave
the earlier ok rows and that attempt's row in attempts.jsonl, start no further process and
write no summary. One case blocks the fifth call and kills the runner; the four flushed
rows must stay readable. A failing `objdump` must leave its output in failure.json. An
unusable limit or an existing output directory must stop the runner before it writes
anything. Stubs that answer every call must produce the 840 rows of the declared schedule
and the bit, table and unresolved selections of the BENCHMARK.md rule. Run from anywhere:
python3 topics/079-erasure-coding-and-reconstruction/measurements/test_run.py
"""
import contextlib
import itertools
import json
import os
import pathlib
import shutil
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
case "$4" in
    table) echo "${STUB_TABLE:-200.0}" ;;
    control) echo "${STUB_CONTROL:-100.0}" ;;
    xor) echo 50.0 ;;
    *) echo "${STUB_BIT:-100.0}" ;;
esac
"""

FAILED = "printf 'stub failure \\377\\n'; exit 3"
HANGING = "echo partial; exec sleep 5"
OBJDUMP_FAILURE = "#!/bin/sh\nprintf 'objdump failure \\377\\n'\nexit 2\n"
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
        self.fresh()

    def fresh(self):
        """Give the next runner its own scratch tree; a test with several cases calls this per case."""
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        self.scratch = pathlib.Path(scratch.name).resolve()
        self.out = self.scratch / "out"
        self.calls = self.scratch / "calls"

    def start(self, fifth=":", limit=None, own_session=False, taskset=True, scripts=None, **stub_env):
        """Start the runner. `limit=None` leaves the 120-second default in force."""
        stubs = self.scratch / "bin"
        stubs.mkdir()
        bodies = {"rustc": RUSTC, "objdump": ECHO, "lscpu": ECHO, **(scripts or {})}
        path = f"{stubs}{os.pathsep}{os.environ['PATH']}"
        if taskset:
            bodies["taskset"] = TASKSET.replace("FIFTH", fifth)
        else:
            # The rustc stub needs chmod; nothing else on this PATH provides taskset.
            os.symlink(shutil.which("chmod") or "/bin/chmod", stubs / "chmod")
            path = str(stubs)
        for name, body in bodies.items():
            (stubs / name).write_text(body)
            (stubs / name).chmod(0o755)
        env = dict(os.environ, PATH=path, STUB_CALLS=str(self.calls), **stub_env)
        env.pop("TOPIC_079_PROCESS_TIMEOUT_S", None)
        if limit is not None:
            env["TOPIC_079_PROCESS_TIMEOUT_S"] = limit
        return subprocess.Popen([sys.executable, str(RUNNER), str(self.out)], env=env,
                                stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                                start_new_session=own_session)

    def run_runner(self, fifth=":", **options):
        process = self.start(fifth, **options)
        try:
            output = process.communicate(timeout=300)[0]
        except subprocess.TimeoutExpired:
            process.kill()
            process.communicate()
            raise
        return process.returncode, output.decode(errors="replace")

    def rows(self):
        return [json.loads(line) for line in (self.out / "attempts.jsonl").read_text().splitlines()]

    def halted(self, fifth, status, limit=None):
        """Run with a fifth process that misbehaves; return that attempt's row."""
        code, output = self.run_runner(fifth, limit=limit)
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
        self.assertTrue((self.out / "binary.sha256").exists())
        return last

    def test_nonzero_exit_is_retained_before_halting(self):
        last = self.halted(FAILED, "failed")
        self.assertEqual(last["returncode"], 3)
        self.assertEqual(last["output"], "stub failure \ufffd\n")

    def test_timed_out_process_is_retained_before_halting(self):
        last = self.halted(HANGING, "timeout", limit="1")
        self.assertEqual(last["timeout_s"], 1.0)
        self.assertEqual(last["output"], "partial\n")

    def test_output_that_is_not_one_positive_finite_float_is_retained_before_halting(self):
        for printed in ["not a float", "", "1.0\n2.0", "0.0", "-1.0", "nan", "inf", "-inf"]:
            with self.subTest(printed=printed):
                self.fresh()
                last = self.halted(f"printf '%s\\n' '{printed}'; exit 0", "malformed")
                self.assertEqual(last["output"], printed + "\n")

    def test_process_that_cannot_start_is_retained_before_halting(self):
        code, output = self.run_runner(taskset=False)
        self.assertNotEqual(code, 0, output)
        rows = self.rows()
        self.assertEqual(labels(rows), list(schedule())[:1])
        self.assertEqual(rows[0]["status"], "failed")
        self.assertIn("taskset", rows[0]["error"])
        self.assertFalse((self.out / "summary.json").exists())

    def test_failed_untimed_command_keeps_its_output(self):
        code, output = self.run_runner(scripts={"objdump": OBJDUMP_FAILURE})
        self.assertNotEqual(code, 0, output)
        failure = json.loads((self.out / "failure.json").read_text())
        self.assertEqual(failure["args"][:2], ["objdump", "-d"])
        self.assertEqual(failure["output"], "objdump failure \ufffd\n")
        self.assertFalse(self.calls.exists(), "a timed process started")

    def test_unusable_limit_stops_before_the_output_directory_exists(self):
        for limit in ["nan", "inf", "-inf", "0", "-1", "soon", ""]:
            with self.subTest(limit=limit):
                self.fresh()
                code, output = self.run_runner(limit=limit)
                self.assertNotEqual(code, 0, output)
                self.assertIn("TOPIC_079_PROCESS_TIMEOUT_S", output)
                self.assertFalse(self.out.exists())

    def test_existing_output_directory_is_refused(self):
        self.out.mkdir()
        code, output = self.run_runner()
        self.assertNotEqual(code, 0, output)
        self.assertEqual(list(self.out.iterdir()), [])
        self.assertFalse(self.calls.exists(), "a timed process started")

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
            # The runner dies first, so it cannot record the blocked process as failed.
            process.kill()
            process.communicate()
            with contextlib.suppress(ProcessLookupError):
                os.killpg(process.pid, signal.SIGKILL)
        self.assertEqual([v["status"] for v in before], ["ok"] * 4)
        self.assertEqual(self.rows(), before)

    def complete(self, **stub_env):
        """Run the whole schedule; return the attempt rows and the summary rows."""
        code, output = self.run_runner(**stub_env)
        self.assertEqual(code, 0, output)
        self.assertEqual(json.loads(output.splitlines()[-1])["records"], 840)
        return self.rows(), json.loads((self.out / "summary.json").read_text())

    def test_complete_schedule_writes_every_row_and_the_summary(self):
        rows, summary = self.complete()
        expected = list(schedule())
        self.assertEqual(len(expected), 840)
        self.assertEqual(labels(rows), expected)
        self.assertEqual({v["status"] for v in rows}, {"ok"})
        self.assertEqual(sum(v["discard"] for v in rows), 120)
        for index, (mode, phase, k, r, size, shape, _, _) in enumerate(expected):
            self.assertEqual(rows[index]["args"][3:],
                             [str(self.out / "portfolio"), mode, phase, str(k), str(r), str(size), shape])
        cells = [v for v in summary if "selection" in v]
        self.assertEqual([v["selection"] for v in cells], ["bit"] * 36)
        self.assertEqual({v["control_ok"] for v in cells}, {True})
        xor = [v for v in summary if v["phase"] == "xor-single-erasure"]
        self.assertEqual(len(xor), 12)
        self.assertEqual({(v["medians"]["xor"], v["mad"]["xor"]) for v in xor}, {(50.0, 0.0)})
        environment = json.loads((self.out / "environment.json").read_text())
        self.assertEqual(environment["process_timeout_s"], 120.0)

    def selections(self, **stub_env):
        cells = [v for v in self.complete(**stub_env)[1] if "selection" in v]
        return {(v["selection"], v["control_ok"]) for v in cells}

    def test_faster_table_is_selected(self):
        self.assertEqual(self.selections(STUB_BIT="200.0", STUB_TABLE="100.0", STUB_CONTROL="200.0"),
                         {("table", True)})

    def test_gap_within_five_percent_is_unresolved(self):
        self.assertEqual(self.selections(STUB_TABLE="104.0"), {("unresolved", True)})

    def test_failed_identical_code_control_is_unresolved(self):
        self.assertEqual(self.selections(STUB_CONTROL="130.0"), {("unresolved", False)})


if __name__ == "__main__":
    unittest.main()
