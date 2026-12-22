"""Behavioral check for run.py, analyze.py and native.sh against stub processes.

A stub child plays the `paths` and `profile` executables. It logs its arguments and prints
fixed counts and times, with half the time for shuffle. STUB_AT selects one call by number
and STUB_DO is the shell command that call runs first. Calls 1 to 108 are check, profile 0
and profile 1 for each of 36 shape, size and method combinations; calls 109 to 540 are the
timed schedule. After a refused call the runner must keep the accepted rows and the attempt,
and start no further child.
Stub rustc, cc, objdump, lscpu, hostname and taskset let native.sh run without a toolchain.
Run from anywhere: python3 topics/085-delaunay-triangulation-and-voronoi/measurements/test_run.py
"""
import hashlib
import os
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from analyze import faster, schedule

MODES = [(), ("-O",)]
# The 432 schedule rows of the recorded runs, from analyze.py at commit 8bc70b20.
SCHEDULE_SHA256 = "73f05990161576a1ca937426422ad61855e4e04e4c3da969f77eaae6dadaaa17"
SUMMARY = "shape n phase direct copy cached shuffle (ns median[IQR]) decision\n" + "".join(
    f"{shape} {n} {phase} 1000[0] 1000[0] 1000[0] 500[0] shuffle\n"
    for shape in ["line", "cloud", "grid"] for n in [4, 64, 512] for phase in ["first", "warm"])

CHILD = """#!/bin/sh
[ $# -eq 5 ] || exit 0
echo "$*" >> "$STUB_CALLS"
if [ "$(wc -l < "$STUB_CALLS")" -eq "$STUB_AT" ]; then eval "$STUB_DO"; fi
case $1 in
check) echo "$(($3 * ($3 + 1))) 5 $((2 * $3 + 2))" ;;
profile) echo "$((7 + 2 * $5)) $((70 + 20 * $5))" >&2 ;;
time) if [ "$4" = shuffle ]; then ns=500; else ns=1000; fi; echo "$ns $((ns * $5))" ;;
esac
"""

# A build tool that logs its arguments and leaves the stub child at its -o path.
TOOL = """#!/bin/sh
echo "$(basename "$0") $*" >> "$STUB_TOOLS"
while [ $# -gt 0 ]; do
    if [ "$1" = -o ]; then cp "$STUB_CHILD" "$2"; fi
    shift
done
"""

# The test process already runs on one CPU, so this only checks and drops the CPU arguments.
TASKSET = '#!/bin/sh\n[ "$1" = -c ] || exit 9\nshift 2\nexec "$@"\n'


def child_arguments():
    """The declared child arguments in order, one string per call."""
    calls = [f"{mode} {shape} {n} {arm} {count}"
             for shape in ["line", "cloud", "grid"] for n in [4, 64, 512]
             for arm in ["direct", "copy", "cached", "shuffle"]
             for mode, count in [("check", 1), ("profile", 0), ("profile", 1)]]
    return calls + [f"time {shape} {n} {arm} {count}" for shape, n, _, arm, count in schedule()]


def pin():
    os.sched_setaffinity(0, {min(os.sched_getaffinity(0))})


def executable(path, body):
    path.write_text(body)
    path.chmod(0o755)


class Stubbed(unittest.TestCase):
    def setUp(self):
        self.fresh()

    def fresh(self):
        """Give the next run its own scratch tree; a test with several cases calls this per case."""
        scratch = tempfile.TemporaryDirectory()
        self.addCleanup(scratch.cleanup)
        self.scratch = Path(scratch.name).resolve()
        self.calls = self.scratch / "calls"
        self.out = self.scratch / "out"
        self.out.mkdir()
        for name in ["paths", "profile"]:
            executable(self.out / name, CHILD)

    def execute(self, command, at=0, do=":", pinned=True, **env):
        """Return the exit status, stdout and stderr of command, run from the scratch directory."""
        env = dict(os.environ, STUB_CALLS=str(self.calls), STUB_AT=str(at), STUB_DO=do, **env)
        done = subprocess.run(command, env=env, cwd=self.scratch, timeout=300, check=False, text=True,
                              capture_output=True, preexec_fn=pin if pinned else None)
        return done.returncode, done.stdout, done.stderr

    def script(self, name, *arguments, python=(), **options):
        return self.execute([sys.executable, "-B", *python, str(HERE / name), *map(str, arguments)], **options)

    def lines(self, name):
        return (self.out / name).read_text().splitlines()

    def started(self):
        return self.calls.read_text().splitlines() if self.calls.exists() else []

    def files(self):
        return {path.name: path.read_bytes() for path in self.out.iterdir()}


class Runner(Stubbed):
    def commands(self, calls):
        """The attempts line of each child call: the program path and its arguments."""
        return [f"{self.out / ('profile' if c.startswith('profile') else 'paths')} {c}" for c in calls]

    def assert_stopped(self, at, reason, result):
        """Call `at` failed: the attempt is kept, earlier rows are kept and no later child started."""
        status, stdout, stderr = result
        self.assertNotEqual(status, 0)
        self.assertEqual(stdout, "")
        expected = child_arguments()[:at]
        self.assertEqual(self.started(), expected, "a child started after the refused one")
        *commands, last = self.lines("attempts")
        self.assertEqual(commands, self.commands(expected))
        self.assertTrue(last.startswith("failed: "), last)
        self.assertIn(reason, last)
        self.assertIn(last, stderr)
        untimed = min(at - 1, 108)
        self.assertEqual(len(self.lines("checks")), (untimed + 2) // 3)
        self.assertEqual(len(self.lines("profiles")), untimed // 3)
        self.assertEqual(len(self.lines("samples")), max(at - 109, 0))

    def test_complete_run_writes_the_declared_schedule_and_a_summary(self):
        text = "".join(" ".join(row) + "\n" for row in schedule())
        self.assertEqual(hashlib.sha256(text.encode()).hexdigest(), SCHEDULE_SHA256)
        for python in MODES:
            with self.subTest(python=python):
                self.fresh()
                self.assertEqual(self.script("run.py", self.out, python=python), (0, SUMMARY, ""))
                expected = child_arguments()
                self.assertEqual(len(expected), 540)
                self.assertEqual(self.started(), expected)
                self.assertEqual(self.lines("attempts"), self.commands(expected))
                self.assertEqual(self.lines("checks")[:5], [
                    "line 4 direct 20 5 10", "line 4 copy 20 5 10", "line 4 cached 20 5 10",
                    "line 4 shuffle 20 5 10", "line 64 direct 4160 5 130"])
                self.assertEqual(len(self.lines("checks")), 36)
                self.assertEqual(self.lines("profiles")[0], "line 4 direct 7 70 9 90 2 20")
                self.assertEqual(len(self.lines("profiles")), 36)
                times = [500 if row[3] == "shuffle" else 1000 for row in schedule()]
                self.assertEqual(self.lines("samples"), [
                    " ".join([*row, str(ns), str(ns * int(row[4]))]) for row, ns in zip(schedule(), times)])
                self.assertRegex((self.out / "affinity").read_text(), r"\A\{\d+\}\n\Z")

    def test_refused_child_output_stops_the_run(self):
        # Calls 4, 5 and 6 are check, profile 0 and profile 1 of line 4 copy; 112 is the fourth timed child.
        cases = [
            (4, "exit 0", "refused output ''"),
            (4, "echo 20 5; exit 0", "3 integers"),
            (4, "echo 20 5 10 1; exit 0", "3 integers"),
            (4, "echo 20 0 10; exit 0", "3 integers"),
            (4, "echo 20 -5 10; exit 0", "3 integers"),
            (4, "echo 20 5.0 10; exit 0", "3 integers"),
            (4, "echo 21 5 10; exit 0", "20 tests and 10 faces"),
            (4, "echo 20 5 11; exit 0", "20 tests and 10 faces"),
            (5, "exit 0", "refused output ''"),
            (5, "echo 7 >&2; exit 0", "2 integers"),
            (5, "echo 7 70 1 >&2; exit 0", "2 integers"),
            (5, "echo -1 70 >&2; exit 0", "2 integers"),
            (6, "echo 6 90 >&2; exit 0", "at least [7, 70]"),
            (6, "echo 9 69 >&2; exit 0", "at least [7, 70]"),
            (6, "echo nine 90 >&2; exit 0", "at least [7, 70]"),
            (112, "exit 0", "refused output ''"),
            (112, "echo 1000; exit 0", "2 integers"),
            (112, "echo 1000 1000 1000; exit 0", "2 integers"),
            (112, "echo 0 1000; exit 0", "2 integers"),
            (112, "echo 1000 0; exit 0", "2 integers"),
            (112, "echo 1_000 1000; exit 0", "2 integers"),
            (112, "printf '1000\\n1000\\n'; exit 0", "2 integers"),
            (112, "printf '\\377 1000\\n'; exit 0", "2 integers"),
            (112, "printf '\\331\\242 1000\\n'; exit 0", "2 integers"),  # U+0662, a non-ASCII digit
        ]
        for at, do, reason in cases:
            for python in MODES:
                with self.subTest(at=at, do=do, python=python):
                    self.fresh()
                    self.assert_stopped(at, reason, self.script("run.py", self.out, python=python, at=at, do=do))

    def test_nonzero_exit_stops_the_run_and_keeps_its_error_output(self):
        good = {1: "echo 20 5 10", 5: "echo 7 70; echo 7 70 >&2", 112: "echo 1000 1000"}
        for at, output in good.items():
            for python in MODES:
                with self.subTest(at=at, python=python):
                    self.fresh()
                    do = f"{output}; echo stub panic >&2; exit 3"
                    self.assert_stopped(at, "exit status 3", self.script("run.py", self.out, python=python, at=at, do=do))
                    self.assertIn("stub panic", self.lines("attempts")[-1])
                    self.assertIn(" stdout ", self.lines("attempts")[-1])

    def test_timeout_stops_the_run(self):
        # The limit is a module constant, so this launcher shortens it before it calls main.
        launcher = f"import sys; sys.path.insert(0, {str(HERE)!r}); import run; run.LIMIT = 1; run.main()"
        for at in [4, 112]:
            for python in MODES:
                with self.subTest(at=at, python=python):
                    self.fresh()
                    command = [sys.executable, "-B", *python, "-c", launcher, str(self.out)]
                    result = self.execute(command, at=at, do="echo 1000 1000; exec sleep 5")
                    self.assert_stopped(at, "timed out after 1 seconds", result)

    def test_child_that_cannot_start_stops_the_run(self):
        for python in MODES:
            with self.subTest(python=python):
                self.fresh()
                (self.out / "paths").unlink()
                status, stdout, _ = self.script("run.py", self.out, python=python)
                self.assertNotEqual(status, 0)
                self.assertEqual(stdout, "")
                command, reason = self.lines("attempts")
                self.assertEqual(command, f"{self.out / 'paths'} check line 4 direct 1")
                self.assertIn("No such file", reason)
                self.assertEqual(self.started(), [])

    def test_second_run_changes_no_file(self):
        for at, do in [(0, ":"), (6, "exit 3")]:
            with self.subTest(first_run_fails=at > 0):
                self.fresh()
                status, _, stderr = self.script("run.py", self.out, at=at, do=do)
                self.assertEqual(status != 0, at > 0, stderr)
                before, started = self.files(), self.started()
                status, stdout, stderr = self.script("run.py", self.out)
                self.assertNotEqual(status, 0)
                self.assertEqual(stdout, "")
                self.assertIn("earlier results: attempts", stderr)
                self.assertEqual(self.files(), before)
                self.assertEqual(self.started(), started)

    def test_each_earlier_file_stops_the_run_before_any_child(self):
        for name in ["attempts", "checks", "profiles", "samples", "affinity"]:
            with self.subTest(name=name):
                self.fresh()
                (self.out / name).write_text("earlier run\n")
                before = self.files()
                status, stdout, stderr = self.script("run.py", self.out)
                self.assertNotEqual(status, 0)
                self.assertEqual(stdout, "")
                self.assertIn(f"earlier results: {name}", stderr)
                self.assertEqual(self.files(), before)
                self.assertEqual(self.started(), [])
            with self.subTest(name=name, dangling_link=True):
                self.fresh()
                target = self.scratch / "target"
                (self.out / name).symlink_to(target)
                before = sorted(os.listdir(self.out))
                status, stdout, stderr = self.script("run.py", self.out)
                self.assertNotEqual(status, 0)
                self.assertEqual(stdout, "")
                self.assertIn(f"earlier results: {name}", stderr)
                self.assertEqual(sorted(os.listdir(self.out)), before)
                self.assertEqual(os.readlink(self.out / name), str(target))
                self.assertFalse(target.exists())
                self.assertEqual(self.started(), [])

    def test_wrong_argument_count_is_a_usage_error(self):
        before = self.files()
        for arguments in [(), (self.out, "extra")]:
            for python in MODES:
                with self.subTest(arguments=len(arguments), python=python):
                    status, stdout, stderr = self.script("run.py", *arguments, python=python)
                    self.assertNotEqual(status, 0)
                    self.assertEqual(stdout, "")
                    self.assertTrue(stderr.startswith("usage: "), stderr)
                    self.assertEqual(self.files(), before)
                    self.assertEqual(self.started(), [])

    @unittest.skipIf(len(os.sched_getaffinity(0)) == 1, "this process may use only one CPU")
    def test_more_than_one_allowed_cpu_is_refused(self):
        before = self.files()
        for python in MODES:
            with self.subTest(python=python):
                status, stdout, stderr = self.script("run.py", self.out, python=python, pinned=False)
                self.assertNotEqual(status, 0)
                self.assertEqual(stdout, "")
                self.assertIn("exactly one allowed CPU", stderr)
                self.assertEqual(self.files(), before)
                self.assertEqual(self.started(), [])


class Analyzer(Stubbed):
    def rows(self):
        return [[*row, "1000", str(1000 * int(row[4]))] for row in schedule()]

    def analyze(self, rows, python):
        (self.out / "samples").write_text("".join(" ".join(row) + "\n" for row in rows))
        return self.script("analyze.py", self.out, python=python)

    def test_complete_samples_are_reduced(self):
        for python in MODES:
            with self.subTest(python=python):
                expected = SUMMARY.replace("500[0] shuffle", "1000[0] unresolved")
                self.assertEqual(self.analyze(self.rows(), python), (0, expected, ""))

    def test_bad_samples_print_nothing(self):
        good = self.rows()
        first, second = good[200:202]
        cases = {
            "late zero first time": (432, good[:-1] + [[*good[-1][:5], "0", "1000"]]),
            "late zero warm time": (432, good[:-1] + [[*good[-1][:6], "0"]]),
            "negative time": (432, good[:-1] + [[*good[-1][:6], "-5"]]),
            "short last row": (432, good[:-1] + [good[-1][:6]]),
            "long last row": (432, good[:-1] + [[*good[-1], "1"]]),
            "truncated file": (301, good[:300]),
            "empty file": (1, []),
            "extra row": (433, good + [good[-1]]),
            "non-ASCII digit": (432, good[:-1] + [[*good[-1][:6], "\u0662"]]),
            "swapped pair": (201, good[:200] + [second, first] + good[202:]),
        }
        for name, (number, rows) in cases.items():
            for python in MODES:
                with self.subTest(name=name, python=python):
                    status, stdout, stderr = self.analyze(rows, python)
                    self.assertNotEqual(status, 0)
                    self.assertEqual(stdout, "")
                    self.assertIn(f"ValueError: samples row {number} is ", stderr)

    def test_faster_requires_twelve_pairs(self):
        self.assertTrue(faster([1] * 12, [2] * 12))
        for x, y in [(11, 12), (12, 11), (11, 11), (13, 13)]:
            with self.subTest(x=x, y=y), self.assertRaises(ValueError):
                faster([1] * x, [2] * y)

    def test_wrong_argument_count_is_a_usage_error(self):
        for arguments in [(), (self.out, "extra")]:
            with self.subTest(arguments=len(arguments)):
                status, stdout, stderr = self.script("analyze.py", *arguments)
                self.assertNotEqual(status, 0)
                self.assertEqual(stdout, "")
                self.assertTrue(stderr.startswith("usage: "), stderr)


class Native(Stubbed):
    def native(self, *arguments, **options):
        """Run native.sh from the scratch directory; its output directory becomes self.out."""
        stubs = self.scratch / "bin"
        stubs.mkdir()
        for name in ["rustc", "cc", "objdump", "lscpu", "hostname"]:
            executable(stubs / name, TOOL)
        executable(stubs / "taskset", TASKSET)
        executable(self.scratch / "child", CHILD)
        # A decoy of the same name on CDPATH catches a cd that searches it.
        decoy = self.scratch / "decoy"
        for argument in arguments:
            (decoy / argument).mkdir(parents=True)
        self.out = self.scratch / (arguments[0] if arguments else "none")
        result = self.execute(["bash", str(HERE / "native.sh"), *arguments], CDPATH=str(decoy),
                              PATH=f"{stubs}{os.pathsep}{os.environ['PATH']}",
                              STUB_TOOLS=str(self.scratch / "tools"), STUB_CHILD=str(self.scratch / "child"), **options)
        self.assertEqual([p for p in decoy.glob("*/*")], [], "native.sh wrote to the CDPATH decoy")
        for argument in arguments:
            self.assertFalse((HERE.parent / argument).exists(), "native.sh wrote inside the topic directory")
        return result

    def test_relative_output_path_belongs_to_the_caller(self):
        # The leading dash needs `--` and the space needs quotes.
        status, stdout, stderr = self.native(f"-native {os.getpid()}")
        self.assertEqual((status, stdout), (0, SUMMARY), stderr)
        self.assertEqual((self.out / "summary").read_text(), SUMMARY)
        self.assertEqual(self.started(), child_arguments())
        self.assertEqual(len(self.lines("samples")), 432)
        tools = (self.scratch / "tools").read_text().splitlines()
        trace = [line for line in tools if "examples/trace.rs" in line]
        self.assertEqual(len(trace), 1)
        self.assertIn(f"--extern topic_085={self.out}/libtopic_085.rlib", trace[0])

    def test_failing_runner_fails_the_script(self):
        status, stdout, stderr = self.native(f"native-{os.getpid()}", at=4, do="exit 3")
        self.assertNotEqual(status, 0)
        self.assertEqual(stdout, "")
        self.assertIn("exit status 3", stderr)
        self.assertFalse((self.out / "summary").exists(), "a failed run left a summary")
        self.assertEqual(self.started(), child_arguments()[:4])

    def test_wrong_argument_count_is_a_usage_error(self):
        for arguments in [(), (f"one-{os.getpid()}", f"two-{os.getpid()}")]:
            with self.subTest(arguments=len(arguments)):
                self.fresh()
                status, stdout, stderr = self.native(*arguments)
                self.assertEqual((status, stdout), (2, ""))
                self.assertTrue(stderr.startswith("usage: "), stderr)
                for argument in arguments:
                    self.assertFalse((self.scratch / argument).exists())
                self.assertFalse((self.scratch / "tools").exists(), "a build tool started")


if __name__ == "__main__":
    unittest.main()
