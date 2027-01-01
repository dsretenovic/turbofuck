"""Offline checks for the benchmark inputs, runner and published report."""

import csv
import hashlib
import io
import signal
import subprocess
import sys
import tempfile
import unittest
import xml.etree.ElementTree as ET
from collections import Counter
from contextlib import redirect_stderr
from pathlib import Path
from unittest.mock import patch

import prepare
import report
import run


def digest(data):
    return hashlib.sha256(data).hexdigest()


class CatalogTests(unittest.TestCase):
    def test_manifest_and_sources(self):
        seen = set()
        generated = prepare.generated_inputs()
        for suite, count in [("standard", 15), ("heavy", 36), ("short", 132)]:
            rows = run.cases(suite)
            self.assertEqual(len(rows), count)
            for row in rows:
                name = row["program"]
                self.assertNotIn(name, seen)
                seen.add(name)
                self.assertTrue(prepare.source_url(row["source"]).startswith("https://"))
                for key in ("program_sha256", "stdin_sha256", "stdout_sha256"):
                    self.assertRegex(row[key], r"^[0-9a-f]{64}$")
                stdin = row["stdin"]
                if not stdin:
                    self.assertEqual(row["stdin_sha256"], digest(b""))
                elif stdin.startswith("generated:"):
                    self.assertEqual(row["stdin_sha256"], digest(generated[stdin.split(":")[1]]))
                else:
                    self.assertTrue(prepare.source_url(stdin.removeprefix("code:")).startswith("https://"))
                if row.get("cap"):
                    self.assertEqual(suite, "heavy")
                    self.assertGreater(int(row["cap"]), 0)
                    self.assertFalse(stdin)

    def test_go2bf_is_standard(self):
        programs = {row["program"]: row for row in run.cases("standard")}
        for name in ("fib", "binary_tree", "mandelbrot"):
            row = programs["go2bf-" + name]
            self.assertEqual(row["source"], f"bffsree/comparison/programs/{name}.b")
            self.assertFalse(row["stdin"])
        self.assertEqual(programs["go2bf-fib"]["stdout_sha256"], digest(b"121393\n"))
        self.assertEqual(programs["go2bf-binary_tree"]["stdout_sha256"], digest(b"3264000\n"))
        self.assertNotEqual(programs["go2bf-mandelbrot"]["program_sha256"], programs["Mandelbrot"]["program_sha256"])

    def test_refuse_changed_file(self):
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "test.b"
            path.write_bytes(b"+")
            self.assertEqual(run.checked(path, digest(b"+")), b"+")
            with self.assertRaises(ValueError):
                run.checked(path, digest(b"-"))


class RosterTests(unittest.TestCase):
    def test_non_jit_commands(self):
        commands = run.commands_for(Path("."))
        self.assertEqual(list(commands), [
            "turbofuck", "bffsree", "bf-cpp", "bf2run", "bfi", "brainforked", "tritium",
            "bropt", "brust", "bfrs", "rbf", "bfit", "mdl",
        ])
        self.assertEqual(commands["tritium"], [Path("bin/tritium"), "-r", "-b", "-z"])
        self.assertEqual(commands["bf2run"][1:], ["-b"])
        self.assertEqual(commands["bfrs"][1:], ["-m", "65536"])
        self.assertEqual(prepare.SOURCES["rbf"][0], "slerpyyy/rbf")

    def test_jit_commands_use_their_own_binaries_and_sources(self):
        commands = run.commands_for(Path("."), mode="JIT")
        self.assertEqual(len(commands), 21)
        self.assertEqual(commands["turbofuck"], [Path("bin-jit/turbofuck")])
        self.assertEqual(commands["tritium"], [Path("bin-jit/tritium"), "-j", "-b", "-z"])
        self.assertEqual(commands["brainfly"], [Path("bin-jit/brainfly/Brainfly"), "run", "65536"])
        self.assertEqual(commands["bfzig"][1:], ["--jit"])
        self.assertEqual(commands["hpbf-O5"], [Path("bin-jit/hpbf"), "--llvm-jit", "-O5", "-f"])
        self.assertEqual(commands["cranefack-O3"], [Path("bin-jit/cranefack"), "run", "-j", "-O", "3"])
        self.assertEqual(prepare.SOURCES[run.source_key("lukad-rbf")][0], "lukad/rbf")
        self.assertEqual(run.source_key("hpbf-O1"), run.source_key("hpbf"))
        self.assertNotEqual(run.suite_digest("heavy"), run.suite_digest("heavy", "JIT"))
        for engine, command in commands.items():
            self.assertEqual(command[0].parts[0], "bin-jit")
            if engine != "turbofuck":
                self.assertRegex(prepare.SOURCES[run.source_key(engine)][1], r"^[0-9a-f]{40}$")
        with self.assertRaisesRegex(ValueError, "non-JIT|without a JIT"):
            run.commands_for(Path("."), baselines=True, mode="JIT")

    def test_swapped_build_or_changed_executable_is_rejected(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            for mode in run.ROSTERS:
                for path, *_ in run.commands_for(root, mode=mode).values():
                    path.parent.mkdir(exist_ok=True, parents=True)
                    path.write_bytes(mode.encode())
                if mode == "JIT":
                    (root / "bin-jit/brainfly/Brainfly.dll").touch()
                run.record_build(root, mode, "a" * 40)
                self.assertEqual(run.built_revision(root, mode), "a" * 40)
            (root / "bin/build.json").write_bytes((root / "bin-jit/build.json").read_bytes())
            with self.assertRaisesRegex(ValueError, "build changed"):
                run.built_revision(root, "non-JIT")
            for name in ["turbofuck", "tritium", "brainfly/Brainfly.dll"]:
                path = root / "bin-jit" / name
                original = path.read_bytes()
                path.write_bytes(b"other")
                with self.assertRaisesRegex(ValueError, "build changed"):
                    run.built_revision(root, "JIT")
                path.write_bytes(original)

    def test_optional_baselines_are_version_checked(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "releases").mkdir()
            (root / "releases/turbofuck-2.0.0").touch()
            with patch.object(subprocess, "check_output", return_value="turbofuck 2.0.0\n"):
                commands = run.commands_for(root, True)
                self.assertIn("turbofuck-2.0.0", commands)
                self.assertIn("naive-c", commands)
            with patch.object(subprocess, "check_output", return_value="turbofuck 1.0.0\n"):
                with self.assertRaisesRegex(ValueError, "turbofuck-2.0.0 reported"):
                    run.commands_for(root, True)


class OutputTests(unittest.TestCase):
    def test_launch_never_passes_extra_inheritable_descriptors(self):
        with patch.object(sys, "platform", "darwin"), patch.object(run.os, "listdir", return_value=["0", "1", "2", "3"]):
            with patch.object(run.os, "get_inheritable", return_value=True):
                self.assertTrue(run.need_close_fds())
            with patch.object(run.os, "get_inheritable", return_value=False):
                self.assertFalse(run.need_close_fds())
            with patch.object(run.os, "get_inheritable", side_effect=OSError(run.errno.EBADF, "closed")):
                self.assertFalse(run.need_close_fds())
            with patch.object(run.os, "get_inheritable", side_effect=PermissionError):
                self.assertTrue(run.need_close_fds())

    def test_timed_orders_balance_positions_and_predecessors(self):
        for size in (1, 2, 5, 10, len(run.NON_JIT), len(run.JIT)):
            names = list(range(size))
            repetitions = 2 if size % 2 else 1
            positions, pairs = Counter(), Counter()
            for turn in range(1, repetitions * size + 1):
                order = run.timed_order(names, turn)
                self.assertCountEqual(order, names)
                positions.update(enumerate(order))
                pairs.update(zip(order, order[1:]))
            for a in names:
                for b in names:
                    self.assertEqual(positions[a, b], repetitions)
                    self.assertEqual(pairs[a, b], 0 if a == b else repetitions)

    def measure(self, name="tritium", output=b"\xca", code=0, stderr=b""):
        result = subprocess.CompletedProcess([], code, output, stderr)
        with patch.object(subprocess, "run", return_value=result) as execute:
            status, _ = run.measure(name, [name], Path("Long.b"), b"123", digest(b"\xca"))
            if name == "naive-c":
                self.assertEqual(execute.call_args.args[0], [name, Path("Long.b"), "0", "10000000"])
                self.assertEqual(execute.call_args.kwargs["input"], b"123")
            return status

    def test_only_remove_mandatory_cli_output(self):
        self.assertEqual(self.measure("naive-c"), "match")
        self.assertEqual(self.measure("bropt", b"\xc3\x8a"), "different")
        self.assertEqual(self.measure("bfrs", b"\xca\nExecuted in 1.25ms\n"), "match")
        self.assertEqual(self.measure("bfrs", b"\xca\nExecuted in 1.25ms\nextra"), "different")
        self.assertEqual(self.measure("tritium", b"\xca\nExecuted in 1.25ms\n"), "different")
        self.assertEqual(self.measure("rbfj", b"\xca\n"), "match")
        self.assertEqual(self.measure("rbfj", b"\xca"), "different")
        self.assertEqual(self.measure("rbfj", b"\xca\n\n"), "different")
        self.assertEqual(self.measure("cranefack", b"\xca\n"), "different")
        self.assertEqual(self.measure("cranefack", stderr=b"diagnostic"), "stderr")

    def test_capped_measurements_preserve_every_byte(self):
        with patch.object(run, "read_prefix", return_value=("match", 2, b"\xca\n")):
            for name in ("bfrs", "rbfj", "turbofuck"):
                self.assertEqual(run.measure(name, [name], Path("test.b"), b"", digest(b"\xca\n"), 2),
                                 ("match", 2))
                with self.assertRaises(ValueError):
                    run.measure(name, [name], Path("test.b"), b"x", "", 2)

    def test_distinguish_failures(self):
        self.assertEqual(self.measure(code=-signal.SIGSEGV), "crash")
        self.assertEqual(self.measure(code=101, stderr=b"panicked"), "crash")
        self.assertEqual(self.measure(code=2), "error")
        self.assertEqual(self.measure(stderr=b"warning"), "stderr")
        with patch.object(subprocess, "run", side_effect=subprocess.TimeoutExpired("bf", 10)):
            self.assertEqual(run.measure("bfi", ["bf"], Path("test.b"), b"", ""), ("timeout", None))

    def test_output_limit(self):
        script = "import time; print('12345', flush=True); time.sleep(15)"
        status, _, data = run.read_prefix([sys.executable, "-c", script], 3)
        self.assertEqual((status, data), ("match", b"123"))
        status, _, _ = run.read_prefix([sys.executable, "-c", "print('x')"], 3)
        self.assertEqual(status, "different")

    def compare(self, measurements):
        with patch.object(run, "measure", side_effect=measurements) as measure, redirect_stderr(io.StringIO()):
            rows = list(run.compare(Path("test.b"), b"", "", {"turbofuck": [], "rbf": []}, 2))
            return rows, [call.args[0] for call in measure.call_args_list]

    def test_rotate_after_warmup_and_drop_failed_rival_samples(self):
        rows, order = self.compare([("match", 99), ("match", 99), ("match", 1), ("match", 2),
                                    ("match", 3), ("different", None)])
        self.assertEqual(order, ["turbofuck", "rbf", "rbf", "turbofuck", "turbofuck", "rbf"])
        self.assertEqual(rows, [["test", "turbofuck", "match", 2, 3], ["test", "rbf", "different", "", ""]])

    def test_candidate_must_succeed_even_if_rival_crashes(self):
        with self.assertRaisesRegex(RuntimeError, "turbofuck failed"):
            self.compare([("match", 1), ("crash", None), ("different", None)])

    def test_extend_short_runs_using_only_the_first_five_timed_samples(self):
        for slow in ("turbofuck", "rbf"):
            def measure(name, *args):
                return "match", next(values[name])

            for short in (True, False):
                values = {name: iter([0, 1, 1] + [run.SHORT_NS if name == slow else 2] * 5)
                          for name in ("turbofuck", "rbf")}
                with patch.object(run, "measure", side_effect=measure):
                    results = list(run.compare(Path("test.b"), b"", "", values, 7, short=short))
                for _, name, status, *samples in results:
                    self.assertEqual(status, "match")
                    self.assertEqual(len(samples), 7)
                    self.assertEqual(samples[:2], [1, 1])
                    self.assertEqual(samples.count(""), 2 if short and name == slow else 0)


class ReportTests(unittest.TestCase):
    def test_all_generated_outputs_are_current(self):
        for path, content in report.outputs().items():
            if path.suffix == ".svg":
                ET.fromstring(content)
            self.assertEqual(path.read_text(encoding="utf-8"), content, f"run report.py to refresh {path.name}")

    def test_choose_rival_per_row_and_ignore_failures(self):
        rows = report.best_rivals({
            "A": {"turbofuck": 2.0, "tritium": 1.0, "bropt": "crash"},
            "B": {"turbofuck": 1.0, "tritium": 3.0, "bropt": 2.0},
        })
        self.assertEqual(rows, [("A", 2.0, "tritium", 1.0), ("B", 1.0, "bropt", 2.0)])

    def test_reject_incomplete_or_mixed_runs(self):
        with (run.HERE / "results.csv").open(newline="", encoding="utf-8") as file:
            rows = list(csv.DictReader(file))
        changes = [{"mode": "JIT"}, {"suite_sha256": ""}, {"host": "other"}, {"revision": "a" * 40},
                   {"output": "different"}, {"ns1": "0"}, {"interpreter": "unknown"}]
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "invalid.csv"
            for variant in [rows[1:], rows + rows[:1], *[[{**rows[0], **change}, *rows[1:]] for change in changes]]:
                with path.open("w", newline="", encoding="utf-8") as file:
                    writer = csv.DictWriter(file, fieldnames=rows[0].keys())
                    writer.writeheader()
                    writer.writerows(variant)
                with self.assertRaises(ValueError):
                    report.read_results(path)


if __name__ == "__main__":
    unittest.main()
