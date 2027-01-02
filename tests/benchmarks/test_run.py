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
import recheck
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

    def test_x86_64_has_its_own_builds_and_generators(self):
        commands = run.commands_for(Path("."), mode="x86-64 JIT")
        self.assertEqual(len(commands), 22)
        self.assertEqual(commands["turbofuck"], [Path("bin-x86-64/turbofuck")])
        self.assertEqual(commands["tritium"], [Path("bin-x86-64/tritium"), "-q", "-b", "-z"])
        self.assertEqual(commands["tritium-j"], [Path("bin-x86-64/tritium"), "-j", "-b", "-z"])
        self.assertEqual(commands["hpbf-base"], [Path("bin-x86-64/hpbf"), "--base-jit", "--static", "-f"])
        # These only have code for ARM64.
        self.assertFalse({"bfzig", "bjit", "brainmuck", "rustfuck"} & commands.keys())
        digests = {run.build_digest(mode) for mode in run.ROSTERS}
        self.assertEqual(len(digests), len(run.ROSTERS))
        for engine, command in commands.items():
            self.assertEqual(command[0].parts[0], "bin-x86-64")
            if engine != "turbofuck":
                self.assertRegex(prepare.SOURCES[run.source_key(engine)][1], r"^[0-9a-f]{40}$")
                self.assertTrue({engine, run.source_key(engine)} & report.X86_64_BACKENDS.keys())

    def test_swapped_build_or_changed_executable_is_rejected(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            for mode in run.ROSTERS:
                for path, *_ in run.commands_for(root, mode=mode).values():
                    path.parent.mkdir(exist_ok=True, parents=True)
                    path.write_bytes(mode.encode())
                if mode != "non-JIT":
                    (run.binary_dir(root, mode) / "brainfly/Brainfly.dll").touch()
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
        for size in (1, 2, 5, 10, *map(len, run.ROSTERS.values())):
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


class RecheckTests(unittest.TestCase):
    def test_published_repeats_cover_the_selection_and_keep_the_full_results(self):
        row = {"turbofuck": 101, "one": 100, "two": 104}
        full = report.Results({"case": row}, "a" * 40, "Arm", "2027-01-01", 251, 0)
        header = "program,interpreter,mode,revision,host,date,median_ns,ns1,ns2,ns3\n"
        ours = f"case,turbofuck,JIT,{full.revision},Arm,2027-01-02,95,94,95,96\n"
        rival = f"case,one,JIT,{full.revision},Arm,2027-01-02,100,99,101,100\n"
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "recheck-jit.csv"
            path.write_text(header + ours + rival)
            self.assertEqual(report.read_recheck(path, "JIT", full), ([("case", 95, "one", 100)], 3, "2027-01-02"))
            self.assertEqual(report.best_rivals(full.grid), [("case", 101, "one", 100)])
            for change in ["", rival * 2, rival.replace("one", "two"), rival.replace("99,101", "99,98"),
                           rival.replace(",JIT,", ",non-JIT,"), rival.replace("Arm", "Intel"),
                           rival.replace(full.revision, "b" * 40), rival.replace("01-02", "01-03"),
                           rival.replace("99,101,", "99,"), rival.replace("99,101,", "99,,")]:
                path.write_text(header + ours + change)
                with self.assertRaises(ValueError):
                    report.read_recheck(path, "JIT", full)

    def test_repeat_both_sides_of_the_close_band_and_all_faster_rivals(self):
        row = {"turbofuck": 979, "one": 1000, "two": 1030, "three": 1031, "four": "crash"}
        self.assertEqual(report.contenders(row), [])
        for ours in (980, 1000, 1020, 1021):
            self.assertEqual(report.contenders({**row, "turbofuck": ours}), ["turbofuck", "one", "two"])
        self.assertEqual(report.contenders({**row, "turbofuck": 1100}), ["turbofuck", "one", "two", "three"])
        self.assertEqual(report.contenders({"turbofuck": 1, "one": "timeout"}), [])

    def test_repeat_rejects_another_revision_or_a_new_output_failure(self):
        results = report.Results({"case": {"turbofuck": 101, "bfi": 100}}, "a" * 40, "Arm", "2026-12-25", 251, 0)
        with patch.object(run, "built_revision", return_value="b" * 40):
            with self.assertRaisesRegex(ValueError, "measured"):
                list(recheck.repeat(Path("."), "non-JIT", results, 3))
        case = {"program": "case", "program_sha256": digest(b"+."), "stdin": "", "stdin_sha256": digest(b""),
                "stdout_sha256": digest(b"\x01")}
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / "short").mkdir()
            (root / "short/case.b").write_bytes(b"+.")
            with patch.object(run, "built_revision", return_value=results.revision), \
                    patch.object(run, "cases", return_value=[case]), \
                    patch.object(run, "measure", return_value=("match", 42)) as measure:
                self.assertEqual(list(recheck.repeat(root, "non-JIT", results, 7)),
                                 [("case", {"turbofuck": [42] * 7, "bfi": [42] * 7})])
                self.assertEqual(measure.call_count, 16)
                measure.side_effect = lambda name, *args: ("different", None) if name == "bfi" else ("match", 42)
                with redirect_stderr(io.StringIO()), self.assertRaisesRegex(RuntimeError, "bfi failed"):
                    list(recheck.repeat(root, "non-JIT", results, 7))


class ReportTests(unittest.TestCase):
    def test_partial_samples_require_a_slow_initial_median_in_the_short_suite(self):
        slow = ["1", "2"] + [str(run.SHORT_NS)] * 3
        self.assertEqual(report.read_times(slow + ["", ""], "short"), list(map(int, slow)))
        for suite, samples in [("standard", slow + ["", ""]), ("short", slow + ["3", "4"]),
                               ("short", slow + ["", "1"]), ("short", ["1"] * 5 + ["", ""])]:
            with self.assertRaises(ValueError):
                report.read_times(samples, suite)
        grid = {"a": {"turbofuck": 1, "rbf": 2}}
        self.assertEqual(report.matrix(grid, ["turbofuck", "rbf"], "short", {("a", "rbf")}).count("†"), 1)

    def test_all_generated_outputs_are_current(self):
        files = report.outputs()
        for path, content in files.items():
            if path.suffix == ".svg":
                ET.fromstring(content)
            self.assertEqual(path.read_text(encoding="utf-8"), content, f"run report.py to refresh {path.name}")
        for page in report.PAGES:
            for suite in report.SUITES:
                suffix = report.suffix(page, suite)
                self.assertIn(f"(results{suffix}.csv)", files[run.HERE / f"{page}.md"])
                names = [report.LABELS.get(c["program"], c["program"]) for c in run.cases(suite)]
                for theme in report.chart.THEMES:
                    path = run.HERE / f"chart{suffix}-{theme}.svg"
                    labels = [element.text for element in ET.fromstring(files[path])
                              if element.tag.endswith("}text") and element.get("font-weight") == "500"]
                    self.assertEqual(labels, names)

    def test_host_and_revision_must_match_across_suites(self):
        first = report.Results({}, "a" * 40, "Arm", "2026-12-25", 5, 0)
        count = len(report.PAGES) * len(report.SUITES)
        for other in [first._replace(host="Intel"), first._replace(revision="c" * 40)]:
            for i in range(count):
                results = [first] * i + [other] + [first] * (count - i - 1)
                with patch.object(report, "read_results", side_effect=results):
                    with self.assertRaisesRegex(ValueError, "same turbofuck revision and machine"):
                        report.outputs()

    def test_choose_rival_per_row_and_ignore_failures(self):
        rows = report.best_rivals({
            "A": {"turbofuck": 2.0, "tritium": 1.0, "bropt": "crash"},
            "B": {"turbofuck": 1.0, "tritium": 3.0, "bropt": 2.0},
            "C": {"turbofuck": 1.0, "tritium": "error", "bropt": "different"},
        })
        self.assertEqual(rows, [("A", 2.0, "tritium", 1.0), ("B", 1.0, "bropt", 2.0),
                                ("C", 1.0, None, None)])
        self.assertEqual(report.score(rows, "standard"), {"Lowest": 1, "Ahead": 1, "Behind": 1, "No rival": 1})
        svg = report.chart.draw(rows, "0" * 40, "Arm & Linux", "dark", "JIT", "standard")
        ET.fromstring(svg)
        self.assertIn("No rival matched", svg)

    def test_short_program_band_includes_its_edges_and_excludes_exact_ties(self):
        rows = [("A", ours, "rival", 100) for ours in (97, 98, 99, 100, 101, 102, 103)]
        self.assertEqual(report.score(rows, "short"), {"Lowest": 3, "Ahead": 1, "Close": 4, "Behind": 1, "Tie": 1})
        self.assertEqual(report.score(rows, "heavy"), {"Lowest": 3, "Ahead": 3, "Behind": 3, "Tie": 1})

    def test_faster_rivals_are_listed_even_for_close_results(self):
        rows = [("A", 90, "one", 100), ("B", 100, "two", 100), ("C", 12, None, None)]
        self.assertEqual(report.lower_rivals(rows, "short"), [])
        rows.extend([("D", 101, "one", 100), ("E", 50, "two", 40), ("F", 30001, "one", 30000)])
        table, = report.lower_rivals(rows, "short")
        self.assertEqual(table.splitlines()[4:], [
            "| E | two | 25.00% | Behind |", "| D | one | 1.00% | Close |",
            "| F | one | less than 0.01% | Close |",
        ])

    def test_jit_results_cannot_be_used_in_other_suites_or_modes(self):
        path = run.HERE / "results-jit.csv"
        report.read_results(path, "standard", "JIT")
        for mode, suite in [("non-JIT", "standard"), ("JIT", "heavy"), ("JIT", "short")]:
            with self.assertRaises(ValueError):
                report.read_results(path, suite, mode)

    def test_reject_incomplete_or_mixed_runs(self):
        with (run.HERE / "results.csv").open(newline="", encoding="utf-8") as file:
            rows = list(csv.DictReader(file))
        changes = [{"mode": "JIT"}, {"suite_sha256": ""}, {"host": "other"}, {"revision": "a" * 40},
                   {"output": "different"}, {"ns1": "0"}, {"ns1": ""}, {"interpreter": "unknown"},
                   {"date": "2026-13-01"}, {"ns2": "0.2"}, {"ns3": "123_456"}]
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "invalid.csv"
            for variant in [rows[1:], rows + rows[:1], *[[{**rows[0], **change}, *rows[1:]] for change in changes]]:
                with path.open("w", newline="", encoding="utf-8") as file:
                    writer = csv.DictWriter(file, fieldnames=rows[0].keys())
                    writer.writeheader()
                    writer.writerows(variant)
                with self.assertRaises(ValueError):
                    report.read_results(path)

    def test_missing_rival_times_are_visible_and_do_not_win(self):
        with (run.HERE / "results.csv").open(newline="", encoding="utf-8") as file:
            rows = list(csv.DictReader(file))
        for row in rows:
            if row["interpreter"] != "turbofuck":
                row["output"] = "different"
                for key in row:
                    if key.startswith("ns"):
                        row[key] = ""
        with tempfile.TemporaryDirectory() as directory:
            path = Path(directory) / "unopposed.csv"
            with path.open("w", newline="", encoding="utf-8") as file:
                writer = csv.DictWriter(file, fieldnames=rows[0].keys())
                writer.writeheader()
                writer.writerows(rows)
            result = report.read_results(path)
            self.assertEqual(result.clear, 0)
            self.assertEqual(report.score(report.best_rivals(result.grid), "standard")["No rival"], 15)
            self.assertNotIn("**", report.matrix(result.grid, run.NON_JIT, "standard"))


if __name__ == "__main__":
    unittest.main()
