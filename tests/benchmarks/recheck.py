"""Repeat close or slower short programs against their nearest rivals."""

import argparse
import csv
import datetime
import statistics
import sys
from pathlib import Path

import report
import run


def repeat(root, mode, results, rounds):
    if run.built_revision(root, mode) != results.revision:
        raise ValueError("Rebuild the measured turbofuck commit before repeating its comparisons")
    commands = run.commands_for(root, mode=mode)
    for case in run.cases("short"):
        name = case["program"]
        engines = report.contenders(results.grid[name])
        if not engines:
            continue
        path = root / "short" / f"{name}.b"
        run.checked(path, case["program_sha256"])
        data = run.checked(path.with_suffix(".in") if case["stdin"] else None, case["stdin_sha256"])
        selected = {engine: commands[engine] for engine in engines}
        samples = {}
        for _, engine, status, *times in run.compare(path, data, case["stdout_sha256"], selected, rounds):
            if status != "match":
                raise RuntimeError(f"{engine} failed the repeat on {name} ({status})")
            samples[engine] = times
        yield name, samples


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path, help="directory prepared by build.sh or build-x86-64.sh")
    run.add_modes(parser)
    parser.add_argument("--results", type=Path, help="full short CSV to check, defaulting to the published run")
    parser.add_argument("--host", required=True, help="processor and operating system of this repeat")
    parser.add_argument("--rounds", type=int, default=1001, help="timed runs per selected engine")
    args = parser.parse_args()
    if args.rounds < 1:
        parser.error("--rounds must be positive")
    mode = args.mode
    if mode == "x86-64 JIT" and not args.results:
        parser.error("--x86-64 requires --results, because there's a run for each processor")
    path = args.results or run.HERE / f"results{report.suffix(mode.upper(), 'short')}.csv"
    results = report.read_results(path, "short", mode)
    date = datetime.date.today().isoformat()
    writer = csv.writer(sys.stdout, lineterminator="\n")
    writer.writerow(["program", "interpreter", "mode", "revision", "host", "date", "median_ns",
                     *(f"ns{i+1}" for i in range(args.rounds))])
    for program, samples in repeat(args.directory.resolve(), mode, results, args.rounds):
        medians = {engine: statistics.median(times) for engine, times in samples.items()}
        for engine, times in samples.items():
            writer.writerow([program, engine, mode, results.revision, args.host, date, medians[engine], *times])
        sys.stdout.flush()
        ours = medians.pop("turbofuck")
        other, rival = min((ns, name) for name, ns in medians.items())
        print(f"{program}  turbofuck {ours} ns  {rival} {other} ns  {ours / other - 1:+.2%}", file=sys.stderr)


if __name__ == "__main__":
    main()
