"""Regenerate the per-program results, goals, source catalog and charts together."""

import argparse
import csv
import datetime
import re
import statistics
from collections import Counter
from pathlib import Path
from typing import NamedTuple

import chart
from prepare import SOURCES, source_url
from run import FIRST_ROUNDS, HERE, ROSTERS, cases, needs_more, source_key, suite_digest

REPO = "https://github.com/dsretenovic/turbofuck"
SUITES = ("standard", "heavy", "short")
LABELS = {
    "go2bf-binary_tree": "go2bf binary tree",
    "go2bf-fib": "go2bf Fibonacci",
    "go2bf-mandelbrot": "go2bf Mandelbrot",
}
FAILURES = {"crash", "error", "stderr", "different", "timeout"}
BACKENDS = {
    "tritium": "GNU lightning",
    "hpbf": "LLVM",
    "lukad-rbf": "dynasm-rs",
    "brainzag": "ARM64",
    "bfzig": "ARM64",
    "easyaspi": "ARM64",
    "t3tra": "ARM64",
    "chenzhuoyu": "ARM64",
    "bjit": "ARM64",
    "brainmuck": "ARM64",
    "fucker": "ARM64",
    "cranefack": "Cranelift",
    "rbfj": "Cranelift",
    "rodrigodd": "Cranelift",
    "bf-jit-rs": "dynasm-rs",
    "rustfuck": "ARM64",
    "brainfly": ".NET",
}


class Results(NamedTuple):
    grid: dict  # Program -> engine -> median nanoseconds or failure status.
    revision: str
    host: str
    date: str
    rounds: int
    clear: int
    shorter: frozenset = frozenset()


def suffix(mode, suite):
    return ("-jit" if mode == "JIT" else "") + ("" if suite == "standard" else f"-{suite}")


def read_times(samples, suite):
    """Blank trailing fields are valid only for runs that stopped after the initial passes."""
    times = []
    for value in samples:
        if value == "":
            break
        if not re.fullmatch("[1-9][0-9]*", value):
            raise ValueError("Times must be positive integers")
        times.append(int(value))
    required = len(samples)
    if suite == "short" and required > FIRST_ROUNDS and len(times) >= FIRST_ROUNDS and not needs_more(times):
        required = FIRST_ROUNDS
    if len(times) != required or any(samples[required:]):
        raise ValueError("Unexpected number of timed samples")
    return times


def read_results(path, suite="standard", mode="non-JIT"):
    """A publishable run must account for every cell in one complete matrix."""
    grid = {case["program"]: {} for case in cases(suite)}
    ranges = {program: {} for program in grid}
    digest = suite_digest(suite, mode)
    metadata = set()
    shorter = set()
    roster = ROSTERS[mode]
    with path.open(newline="", encoding="utf-8") as file:
        reader = csv.DictReader(file)
        fields = ["program", "interpreter", "output", "mode", "revision", "host", "date", "suite_sha256"]
        columns = (reader.fieldnames or [])[len(fields):]
        if (len(columns) < 3 or reader.fieldnames != fields + [f"ns{i+1}" for i in range(len(columns))]):
            raise ValueError("Expected the benchmark metadata and at least three consecutive sample columns")
        for row in reader:
            if None in row or None in row.values():
                raise ValueError("Unexpected number of fields")
            program, engine, status = row["program"], row["interpreter"], row["output"]
            if row["mode"] != mode or engine not in roster or program not in grid:
                raise ValueError(f"Outside the {mode} {suite} suite: {program}, {engine}")
            if engine in grid[program]:
                raise ValueError(f"Duplicate result for {program}, {engine}")
            if row["suite_sha256"] != digest:
                raise ValueError("Workloads or competitors have changed since this run")
            metadata.add((row["revision"], row["host"], row["date"]))
            samples = [row[col] for col in columns]
            if status == "match":
                times = read_times(samples, suite)
                if len(times) < len(columns):
                    shorter.add((program, engine))
                grid[program][engine] = statistics.median(times)
                ranges[program][engine] = (min(times), max(times))
            elif status in FAILURES and engine != "turbofuck" and not any(samples):
                grid[program][engine] = status
            else:
                raise ValueError(f"Invalid result for {program}, {engine}")
    if len(metadata) != 1:
        raise ValueError("Mixed or missing commits, machines or dates")
    revision, host, date = metadata.pop()
    if (not re.fullmatch("[0-9a-f]{40}", revision) or not host.strip()
            or datetime.date.fromisoformat(date).isoformat() != date):
        raise ValueError("Missing or invalid benchmark metadata")
    clear = 0
    for program, row in grid.items():
        if row.keys() != roster.keys():
            raise ValueError(f"Incomplete roster for {program}")
        by_engine = ranges[program]
        rivals = [low for name, (low, _) in by_engine.items() if name != "turbofuck"]
        if rivals and by_engine["turbofuck"][1] < min(rivals):
            clear += 1
    return Results(grid, revision, host, date, len(columns), clear, frozenset(shorter))


def best_rivals(grid):
    rows = []
    for program, row in grid.items():
        valid = ((t, k) for k, t in row.items() if k != "turbofuck" and not isinstance(t, str))
        time, rival = min(valid, default=(None, None))
        rows.append((LABELS.get(program, program), row["turbofuck"], rival, time))
    return rows


def verdict(ours, rival, suite):
    if rival is None:
        return "No rival"
    if ours == rival:
        return "Tie"
    if suite == "short" and abs(ours - rival) * 100 <= 2 * rival:
        return "Close"
    return "Ahead" if ours < rival else "Behind"


def score(rows, suite):
    counts = Counter(verdict(ours, other, suite) for _, ours, _, other in rows)
    counts["Lowest"] = sum(other is not None and ours < other for _, ours, _, other in rows)
    return counts


def contenders(row):
    """Repeat close or slower short results, allowing the nearest rival to change."""
    rivals = {name: ns for name, ns in row.items() if name != "turbofuck" and not isinstance(ns, str)}
    if not rivals:
        return []
    best = min(rivals.values())
    ours = row["turbofuck"]
    if verdict(ours, best, "short") == "Ahead":
        return []
    return ["turbofuck"] + [name for name, ns in rivals.items() if ns <= ours or ns * 100 <= best * 103]


def read_recheck(path, mode, full):
    """Check all the selected comparisons without adding their times to the full run."""
    selected = {key: names for key, row in full.grid.items() if (names := contenders(row))}
    grid = {key: {} for key in selected}
    with path.open(newline="", encoding="utf-8") as file:
        reader = csv.reader(file)
        fields = ["program", "interpreter", "mode", "revision", "host", "date", "median_ns"]
        header = next(reader, [])
        count = len(header) - len(fields)
        if count < 3 or header != fields + [f"ns{i + 1}" for i in range(count)]:
            raise ValueError("Unexpected repeat header")
        dates = set()
        for row in reader:
            if len(row) != len(header):
                raise ValueError("Incomplete repeat samples")
            program, engine, actual, revision, host, date, median, *samples = row
            if (actual, revision, host) != (mode, full.revision, full.host):
                raise ValueError("Repeat mode, commit and machine must match the full run")
            dates.add(datetime.date.fromisoformat(date).isoformat())
            if engine not in selected.get(program, []) or engine in grid[program]:
                raise ValueError(f"Unexpected repeat for {program}, {engine}")
            value = statistics.median(read_times(samples, "repeat"))
            if median != str(value):
                raise ValueError(f"Wrong repeat median for {program}, {engine}")
            grid[program][engine] = value
    if len(dates) != 1 or any(grid[key].keys() != set(names) for key, names in selected.items()):
        raise ValueError("Incomplete or mixed repeats")
    return best_rivals(grid), count, dates.pop()


def comparison(rows, suite):
    unit = chart.unit(suite)
    lines = [
        f"| Program | turbofuck ({unit}) | Fastest rival | Rival ({unit}) | Result |",
        "| --- | ---: | --- | ---: | --- |",
    ]
    for program, own, rival, other in rows:
        theirs = chart.duration(other, suite) if other is not None else "—"
        ours = chart.duration(own, suite)
        lines.append(f"| {program} | {ours} | {rival or '—'} | {theirs} | {verdict(own, other, suite)} |")
    return "\n".join(lines)


def matrix(grid, engines, suite, shorter=frozenset()):
    def cell(value, fastest):
        if isinstance(value, str):
            return value
        time = chart.duration(value, suite)
        return f"**{time}**" if value == fastest else time

    lines = ["| Program | " + " | ".join(engines) + " |", "| --- |" + " ---: |" * len(engines)]
    for program, row in grid.items():
        valid = [v for v in row.values() if not isinstance(v, str)]
        fastest = min(valid) if len(valid) > 1 else None
        cells = [cell(row[k], fastest) + ("†" if (program, k) in shorter else "") for k in engines]
        lines.append(f"| {LABELS.get(program, program)} | " + " | ".join(cells) + " |")
    return "\n".join(lines)


def catalog():
    lines = [
        "# Benchmark programs", "",
        "The links open the upstream files. Empty input means immediate EOF. "
        "For programs that run indefinitely, the last column gives the number of output bytes to compare.", "",
        "[Standard](#standard) · [Heavy](#heavy) · [Short](#short) · [How to run](README.md#run-the-benchmarks)",
    ]
    for suite in ("standard", "heavy", "short"):
        rows = cases(suite)
        lines.extend(["", f"## {suite.title()}", "", f"{len(rows)} programs.", "",
                      "| Program | Source | Input | Output limit |", "| --- | --- | --- | ---: |"])
        for row in rows:
            name, src, stdin = row["program"], row["source"], row["stdin"]
            if not stdin:
                label = "Empty"
            elif stdin.startswith("generated:"):
                label = f"[{stdin.split(':')[1]}](prepare.py)"
            elif stdin.startswith("code:"):
                label = f"[Commands + !]({source_url(stdin[5:])})"
            else:
                label = f"[{Path(stdin).name}]({source_url(stdin)})"
            lines.append(f"| {name} | [{Path(src).name}]({source_url(src)}) | {label} | {row.get('cap') or '—'} |")
        lines.extend(["", "[↑ Back to programs](#benchmark-programs)"])
    return "\n".join(lines) + "\n"


def roster(mode):
    lines = [f"### {mode} rivals", "", "| Interpreter | Source | Backend | Arguments before the file |",
             "| --- | --- | --- | --- |"]
    for engine, flags in ROSTERS[mode].items():
        if engine == "turbofuck":
            continue
        key = source_key(engine)
        project, commit = SOURCES[key]
        backend = BACKENDS[engine if engine in BACKENDS else key] if mode == "JIT" else "Interpreter"
        args = "`" + " ".join(flags) + "`" if flags else "None"
        lines.append(f"| {engine} | [{project}](https://github.com/{project}/tree/{commit}) | {backend} | {args} |")
    return "\n".join(lines)


def replace(content, section, replacement, pad="\n\n"):
    start = f"<!-- {section}:begin -->"
    end = f"<!-- {section}:end -->"
    if content.count(start) != 1 or content.count(end) != 1:
        raise ValueError(f"Expected one {section} section")
    before, after = content.split(start)
    return before + start + pad + replacement + pad + end + after.split(end)[1]


def picture(result, mode, suite, prefix=""):
    stem = prefix + "chart" + suffix(mode, suite)
    return (
        '<picture>\n'
        f'  <source media="(prefers-color-scheme: dark)" srcset="{stem}-dark.svg">\n'
        f'  <img alt="{mode} medians for {result.revision[:7]} and the fastest matching rival on each '
        f'{suite} program, in {chart.unit(suite)}." src="{stem}-light.svg">\n</picture>'
    )


def commit_link(revision):
    return f"[`{revision[:7]}`]({REPO}/commit/{revision})"


def summary(runs, prefix):
    first = runs["non-JIT", "standard"]
    lines = [
        f"**Benchmarks** · {commit_link(first.revision)} · {first.host}",
        "Each chart compares the standard programs with the fastest rival that produced the expected output "
        "on each one. Lower is faster. The two modes compete separately.",
    ]
    for mode in ROSTERS:
        result = runs[mode, "standard"]
        scores = {suite: score(best_rivals(runs[mode, suite].grid), suite) for suite in SUITES}

        def wins(suite):
            return f"**{scores[suite]['Lowest']}/{len(runs[mode, suite].grid)}** {suite}"

        close = scores["short"]["Close"]
        lines.extend([
            f"**{mode}** · Against {len(ROSTERS[mode]) - 1} rival configurations, turbofuck had the lowest "
            f"median on {wins('standard')}, {wins('heavy')} and {wins('short')} programs. "
            f"On {close} short programs the gap was within 2%, too close to call. "
            f"[All {mode} results]({prefix}{mode.upper()}.md)",
            f"Standard programs · {result.date} · {result.rounds} timed runs per program after one warm-up",
            picture(result, mode, "standard", prefix),
        ])
    return "\n\n".join(lines)


def goals(runs):
    first = runs["non-JIT", "standard"]
    lines = [
        f"Measured at {commit_link(first.revision)} on {first.host}. Each link opens the individual programs.",
        "",
        "| Mode | Suite | Lowest median | Ahead | Close | Tied | Behind | No rival |",
        "| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |",
    ]
    for (mode, suite), result in runs.items():
        rows = best_rivals(result.grid)
        counts = score(rows, suite)
        lines.append(
            f"| {mode} | [{suite.title()}]({mode.upper()}.md#{suite}) | {counts['Lowest']}/{len(rows)} "
            f"| {counts['Ahead']} | {counts['Close']} | {counts['Tie']} | {counts['Behind']} "
            f"| {counts['No rival']} |"
        )
    return "\n".join(lines)


def details(label, body):
    return f"<details>\n<summary>{label}</summary>\n\n{body}\n\n</details>"


def lower_rivals(rows, suite):
    slower = sorted(
        ((ours / other - 1, program, rival, verdict(ours, other, suite))
         for program, ours, rival, other in rows if other is not None and ours > other),
        reverse=True,
    )
    if not slower:
        return []
    lines = ["**Programs where a rival had a lower median**", "",
             "| Program | Rival | How much longer turbofuck took | Result |",
             "| --- | --- | ---: | --- |"]
    for excess, program, rival, result in slower:
        gap = f"{excess:.2%}" if excess >= 0.0001 else "less than 0.01%"
        lines.append(f"| {program} | {rival} | {gap} | {result} |")
    return ["\n".join(lines)]


def report(runs, mode, directory=HERE):
    first = runs[mode, "standard"]
    engines = list(ROSTERS[mode])
    repeat_path = directory / ("recheck-jit.csv" if mode == "JIT" else "recheck.csv")
    repeat_link = " · [Repeat](#repeat-of-close-or-slower-programs)" if repeat_path.exists() else ""
    lines = [
        f"# {mode} results",
        f"turbofuck {commit_link(first.revision)} · {first.host}",
        f"[Standard](#standard) · [Heavy](#heavy) · [Short](#short){repeat_link} · [Program catalog](PROGRAMS.md) "
        "· [Goals](README.md#goals) · [Builds and method](README.md#method)",
        "Each row compares unrounded medians for one program. Lower is faster. "
        "A rival must pass every output check for its time to count. "
        "When none do, the program has no winner. "
        "On short programs a difference within 2% of the rival’s time is close. Exact ties are separate.",
        "Expand the tables for every rival’s time or [failure status](README.md#output-checks). "
        "**Bold** marks the lowest median across all tables for that program.",
    ]
    for suite in SUITES:
        result = runs[mode, suite]
        rows = best_rivals(result.grid)
        counts = score(rows, suite)
        matches = sum(not isinstance(v, str) for row in result.grid.values() for v in row.values()) - len(rows)
        rounds = f"{result.rounds} timed runs"
        if result.shorter:
            rounds += f", {FIRST_ROUNDS} for entries marked † in the expanded tables"
        lines.extend([
            f"## {suite.title()}",
            f"{result.date} · one warm-up and {rounds} · "
            f"[Raw nanoseconds](results{suffix(mode, suite)}.csv)",
            f"turbofuck had the lowest median on **{counts['Lowest']} of {len(rows)}** programs. "
            f"On {result.clear}, its slowest timed run beat every matching rival’s fastest timed run. "
            f"Rivals passed {matches} of {len(rows) * (len(engines) - 1)} program and configuration pairs.",
            *lower_rivals(rows, suite),
            details(f"Chart of {suite} programs ({chart.unit(suite)})", picture(result, mode, suite)),
            comparison(rows, suite),
        ])
        for i in range(1, len(engines), 6):
            group = engines[i:i+6]
            label = f"{group[0]} through {group[-1]} ({chart.unit(suite)})"
            lines.append(details(label, matrix(result.grid, ["turbofuck", *group], suite, result.shorter)))
        if suite == "short" and repeat_path.exists():
            repeated, count, date = read_recheck(repeat_path, mode, result)
            scores = score(repeated, suite)
            programs = "program" if scores["Close"] == 1 else "programs"
            lines.extend([
                "### Repeat of close or slower programs",
                f"{date} · one warm-up and {count:,} timed runs · [Raw nanoseconds]({repeat_path.name}) "
                "· [How to repeat](README.md#repeat-close-comparisons)",
                "This separate check used only the nearest competitors from the full run. "
                f"turbofuck had the lowest median on **{scores['Lowest']} of {len(repeated)}** programs. "
                f"The gap was within 2% on {scores['Close']} {programs}. "
                "The full results above keep their original samples.",
                comparison(repeated, suite),
            ])
        lines.append(f"[↑ Back to {mode} results](#{mode.lower()}-results)")
    return "\n\n".join(lines) + "\n"


def outputs(directory=HERE):
    runs = {(mode, suite): read_results(directory / f"results{suffix(mode, suite)}.csv", suite, mode)
            for mode in ROSTERS for suite in SUITES}
    if len({(result.revision, result.host) for result in runs.values()}) != 1:
        raise ValueError("Use the same turbofuck revision and machine for every suite and mode")
    revision = runs["non-JIT", "standard"].revision
    files = {HERE / "PROGRAMS.md": catalog()}
    for mode in ROSTERS:
        files[HERE / f"{mode.upper()}.md"] = report(runs, mode, directory)
        for suite in SUITES:
            result = runs[mode, suite]
            rows = best_rivals(result.grid)
            for theme in chart.THEMES:
                name = f"chart{suffix(mode, suite)}-{theme}.svg"
                files[HERE / name] = chart.draw(rows, revision, result.host, theme, mode, suite)
    for path, prefix in [(HERE.parent.parent / "README.md", "tests/benchmarks/"), (HERE / "README.md", "")]:
        content = replace(path.read_text(encoding="utf-8"), "benchmark", summary(runs, prefix))
        if not prefix:
            content = replace(content, "score", goals(runs))
            content = replace(content, "roster", "\n\n".join(roster(mode) for mode in ROSTERS))
            content = replace(content, "revision", f"```sh\nrevision={revision}\n```")
        files[path] = content
    return files


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="fail if any generated file is stale")
    args = parser.parse_args()
    for path, content in outputs().items():
        if args.check:
            if path.read_text(encoding="utf-8") != content:
                parser.error(f"{path.name} is stale. Run report.py.")
        else:
            path.write_text(content, encoding="utf-8")
