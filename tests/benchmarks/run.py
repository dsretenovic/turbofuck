"""Measure one suite in one execution mode, one fresh process at a time."""

import argparse
import csv
import datetime
import errno
import hashlib
import json
import os
import re
import selectors
import statistics
import subprocess
import sys
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
# Explicit interpreter-only builds. Do not add JIT commands to this roster.
NON_JIT = {
    "turbofuck": [],
    "bffsree": [],
    "bf-cpp": [],
    "bf2run": ["-b"],
    "bfi": [],
    "brainforked": [],
    "tritium": ["-r", "-b", "-z"],
    "bropt": [],
    "brust": [],
    "bfrs": ["-m", "65536"],
    "rbf": [],
    "bfit": [],
    "mdl": [],
}
# Include the alternate optimization levels from the development survey.
# These share executables, but get separate results on every program.
JIT = {
    "turbofuck": [],
    "tritium": ["-j", "-b", "-z"],
    "hpbf": ["--llvm-jit", "--static", "-f"],
    "lukad-rbf": [],
    "brainzag": ["-jo"],
    "bfzig": ["--jit"],
    "easyaspi": ["-O2"],
    "t3tra": [],
    "chenzhuoyu": ["-j"],
    "bjit": [],
    "brainmuck": [],
    "fucker": [],
    "cranefack": ["run", "-j"],
    "rbfj": [],
    "rodrigodd": [],
    "bf-jit-rs": ["-m", "jit", "-i"],
    "rustfuck": ["--jit"],
    "brainfly": ["run", "65536"],
    "hpbf-O1": ["--llvm-jit", "-O1", "-f"],
    "hpbf-O5": ["--llvm-jit", "-O5", "-f"],
    "cranefack-O3": ["run", "-j", "-O", "3"],
}
# The JIT rivals with code for Intel and AMD processors, on Linux. There, Tritium
# and hpbf also have code generators of their own.
X86_64 = {
    "turbofuck": [],
    "tritium": ["-q", "-b", "-z"],
    "tritium-j": ["-j", "-b", "-z"],
    "hpbf": ["--llvm-jit", "--static", "-f"],
    "hpbf-base": ["--base-jit", "--static", "-f"],
    "lukad-rbf": [],
    "brainzag": ["-jo"],
    "easyaspi": ["-O2"],
    "t3tra": [],
    "chenzhuoyu": ["-j"],
    "fucker": [],
    "cranefack": ["run", "-j"],
    "rbfj": [],
    "rodrigodd": [],
    "bf-jit-rs": ["-m", "jit", "-i"],
    "brainfly": ["run", "65536"],
    "beefit": [],
    "nomi-san": [],
    "nugine": ["-o"],
    "hpbf-O1": ["--llvm-jit", "-O1", "-f"],
    "hpbf-O5": ["--llvm-jit", "-O5", "-f"],
    "cranefack-O3": ["run", "-j", "-O", "3"],
}
ROSTERS = {"non-JIT": NON_JIT, "JIT": JIT, "x86-64 JIT": X86_64}
DIRECTORIES = {"non-JIT": "bin", "JIT": "bin-jit", "x86-64 JIT": "bin-x86-64"}
BINARIES = {"brainfly": "brainfly/Brainfly", "hpbf-base": "hpbf", "hpbf-O1": "hpbf", "hpbf-O5": "hpbf",
            "cranefack-O3": "cranefack", "tritium-j": "tritium"}
SOURCE_KEYS = {"tritium": "rdebath", "tritium-j": "rdebath", "bf2run": "rdebath", "lukad-rbf": "lukad"}
TIMEOUT = 10
# Short programs take milliseconds in some engines and seconds in others.
# Use more samples where process startup noise can decide the result.
FIRST_ROUNDS = 5
SHORT_NS = 10_000_000


def cases(suite):
    manifest = "standard.csv" if suite == "standard" else "extended.csv"
    with (HERE / manifest).open(newline="") as file:
        return [row for row in csv.DictReader(file) if row.get("suite", "standard") == suite]


def suite_digest(suite, mode="non-JIT"):
    """Changing a workload, command or upstream revision invalidates old rankings."""
    rows = cases(suite)
    keys = {row["source"].split("/", 1)[0] for row in rows}
    roster = ROSTERS[mode]
    keys.update(source_key(k) for k in roster if k != "turbofuck")
    for row in rows:
        stdin = row["stdin"].removeprefix("code:")
        if "/" in stdin:
            keys.add(stdin.split("/", 1)[0])
    with (HERE / "sources.csv").open(newline="") as file:
        pins = [row for row in csv.DictReader(file) if row["key"] in keys]
    spec = [mode, rows, list(roster.items()), pins, TIMEOUT, build_digest(mode), "balanced-order-v1"]
    if suite == "short":
        spec.extend([FIRST_ROUNDS, SHORT_NS])
    return hashlib.sha256(json.dumps(spec, sort_keys=True).encode()).hexdigest()


def source_key(engine):
    return SOURCE_KEYS.get(engine, BINARIES.get(engine, engine).split("/")[0])


def build_digest(mode):
    files = [HERE / "build-x86-64.sh" if mode == "x86-64 JIT" else HERE / "build.sh"]
    if mode == "JIT":
        files.extend([HERE / "build-jit.sh", HERE / "jit_tools.py"])
    if mode != "non-JIT":
        files.extend(sorted((HERE / "locks").glob("*.lock")))
    keys = {source_key(k) for k in ROSTERS[mode] if k != "turbofuck"}
    with (HERE / "sources.csv").open(newline="") as file:
        pins = [row for row in csv.DictReader(file) if row["key"] in keys]
    spec = json.dumps([mode, pins, list(ROSTERS[mode].items())], sort_keys=True).encode()
    return hashlib.sha256(spec + b"\0".join(path.read_bytes() for path in files)).hexdigest()


def checked(path, digest):
    data = path.read_bytes() if path else b""
    if hashlib.sha256(data).hexdigest() != digest:
        raise ValueError(f"Unexpected content in {path}")
    return data


def is_ranked(name):
    """Whether it's turbofuck or a rival, and not one of the historical baselines."""
    return any(name in roster for roster in ROSTERS.values())


def need_close_fds():
    """Let Python use posix_spawn on macOS when no extra descriptor could leak."""
    if sys.platform != "darwin":
        return True
    try:
        for name in os.listdir("/dev/fd"):
            fd = int(name)
            try:
                if fd > 2 and os.get_inheritable(fd):
                    return True
            except OSError as error:
                # listdir already closed its own directory descriptor.
                if error.errno != errno.EBADF:
                    raise
    except (OSError, ValueError):
        return True
    return False


def read_prefix(args, cap):
    """Time an endless program up to a fixed number of bytes. All use empty input."""
    close_fds = need_close_fds()
    start = time.perf_counter_ns()
    deadline = time.monotonic() + TIMEOUT
    with subprocess.Popen(args, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE,
                          stderr=subprocess.PIPE, bufsize=0, close_fds=close_fds) as process:
        try:
            with selectors.DefaultSelector() as selector:
                selector.register(process.stdout, selectors.EVENT_READ)
                selector.register(process.stderr, selectors.EVENT_READ)
                data = bytearray()
                while len(data) < cap:
                    remaining = deadline - time.monotonic()
                    if remaining <= 0 or not (events := selector.select(remaining)):
                        raise subprocess.TimeoutExpired(args, TIMEOUT)
                    for key, _ in events:
                        if key.fileobj is process.stderr:
                            if process.stderr.read(1):
                                return "stderr", None, None
                            selector.unregister(process.stderr)
                            continue
                        chunk = process.stdout.read(cap - len(data))
                        if not chunk:
                            return "different", None, None
                        data.extend(chunk)
                return "match", time.perf_counter_ns() - start, data
        finally:
            process.kill()


def measure(name, command, program, data, expected, cap=None):
    args = [*command, program]
    if name == "naive-c":
        args.extend(["0", "10000000"])
    try:
        if cap:
            if data:
                raise ValueError("Prefix measurements require empty stdin")
            status, elapsed, output = read_prefix(args, cap)
            if status != "match":
                return status, None
        else:
            timeout = TIMEOUT if is_ranked(name) else 120
            close_fds = need_close_fds()
            start = time.perf_counter_ns()
            result = subprocess.run(args, input=data, capture_output=True, timeout=timeout, close_fds=close_fds)
            elapsed = time.perf_counter_ns() - start
            if result.returncode:
                crash = result.returncode < 0 or b"panicked" in result.stderr
                return ("crash" if crash else "error"), None
            if result.stderr:
                return "stderr", None
            output = result.stdout
    except subprocess.TimeoutExpired:
        return "timeout", None
    if name == "bfrs" and not cap:
        # Maneren's CLI always appends its own elapsed time.
        output, count = re.subn(rb"\nExecuted in [0-9.]+(?:s|ms|\xc2\xb5s|ns)\n\Z", b"", output)
        if count != 1:
            return "different", None
    if name == "rbfj" and not cap:
        # main prints one extra newline after the compiled program returns.
        if not output.endswith(b"\n"):
            return "different", None
        output = output[:-1]
    if hashlib.sha256(output).hexdigest() != expected:
        return "different", None
    return "match", elapsed


def timed_order(names, turn):
    """A Williams design rotates both positions and immediate predecessors."""
    size = len(names)
    # Visit offsets 0, +1, -1, +2, -2, ... from a different start each time.
    order = []
    for i in range(size):
        offset = (i + 1) // 2 if i % 2 else -(i // 2)
        order.append(names[(turn + offset) % size])
    # An odd number of engines needs the reverse orders too.
    if size % 2 and (turn - 1) // size % 2:
        order.reverse()
    return order


def needs_more(times):
    return statistics.median(times[:FIRST_ROUNDS]) < SHORT_NS


def compare(program, data, expected, commands, rounds, cap=None, *, short=False):
    samples = {name: [] for name in commands}
    failures = {}
    names = list(commands)
    for turn in range(rounds + 1):
        if turn == 1:
            names = [name for name in names if name not in failures]
        if short and turn == FIRST_ROUNDS + 1:
            names = [name for name in names if name not in failures and needs_more(samples[name])]
            if not names:
                break
        order = timed_order(names, turn) if turn else names
        for name in order:
            if name in failures:
                continue
            status, elapsed = measure(name, commands[name], program, data, expected, cap)
            if status != "match":
                if name == "turbofuck" or not is_ranked(name):
                    raise RuntimeError(f"{name} failed on {program.name} ({status})")
                print(f"  {name} on {program.name} ({status})", file=sys.stderr)
                failures[name] = status
            elif turn:
                samples[name].append(elapsed)
    for name in commands:
        if name in failures:
            yield [program.stem, name, failures[name], *([""] * rounds)]
        else:
            times = samples[name]
            yield [program.stem, name, "match", *times, *([""] * (rounds - len(times)))]


def binary_dir(root, mode):
    return root / DIRECTORIES[mode]


def commands_for(root, baselines=False, mode="non-JIT"):
    directory = binary_dir(root, mode)
    commands = {name: [directory / BINARIES.get(name, name), *flags] for name, flags in ROSTERS[mode].items()}
    if baselines:
        if mode != "non-JIT":
            raise ValueError("Historical baselines are only available without a JIT")
        commands["naive-c"] = [root / "bin/naive-c"]
        for path in sorted((root / "releases").glob("turbofuck-*")):
            if not re.fullmatch(r"turbofuck-\d+\.\d+\.\d+", path.name):
                continue
            reported = subprocess.check_output([path, "--version"], text=True).strip()
            if reported.split()[-1:] != [path.name.split("-")[1]]:
                raise ValueError(f"{path} reported {reported!r}")
            commands[path.name] = [path]
    return commands


def build_info(root, mode):
    """Catch stale builds and accidental swaps between the two sets of binaries."""
    paths = {command[0] for command in commands_for(root, mode=mode).values()}
    if "brainfly" in ROSTERS[mode]:
        paths.add(binary_dir(root, mode) / "brainfly/Brainfly.dll")
    return {"mode": mode, "build": build_digest(mode),
            "binaries": {str(path.relative_to(root)): hashlib.sha256(path.read_bytes()).hexdigest()
                         for path in sorted(paths)}}


def record_build(root, mode, revision):
    info = build_info(root, mode)
    info["revision"] = revision
    (binary_dir(root, mode) / "build.json").write_text(json.dumps(info, indent=2) + "\n")


def built_revision(root, mode):
    info = json.loads((binary_dir(root, mode) / "build.json").read_text())
    revision = info.pop("revision")
    if not re.fullmatch("[0-9a-f]{40}", revision) or info != build_info(root, mode):
        raise ValueError(f"The {mode} build changed. Run build.sh in a fresh directory.")
    return revision


def add_modes(parser):
    """Adds an option for each mode but the one without a JIT."""
    parser.set_defaults(mode="non-JIT")
    modes = parser.add_mutually_exclusive_group()
    modes.add_argument("--jit", dest="mode", action="store_const", const="JIT",
                       help="use the JIT builds and rivals for Apple silicon")
    modes.add_argument("--x86-64", dest="mode", action="store_const", const="x86-64 JIT",
                       help="use the JIT builds and rivals for Intel and AMD processors")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path, help="directory prepared by build.sh or build-x86-64.sh")
    parser.add_argument("--rounds", type=int, default=FIRST_ROUNDS,
                        help="timed passes after warm-up. In the short suite, only medians below "
                             "10 ms continue past five passes")
    parser.add_argument("--suite", choices=["standard", "heavy", "short"], default="standard")
    add_modes(parser)
    parser.add_argument("--verify", nargs="?", const="", metavar="BINARY",
                        help="check a turbofuck binary once per program without timing rivals")
    parser.add_argument("--host", help="processor and operating system")
    parser.add_argument("--baselines", action="store_true", help="also time naive-c and older releases")
    args = parser.parse_args()
    if args.rounds < 1:
        parser.error("--rounds must be positive")
    root = args.directory.resolve()
    mode = args.mode
    verify = args.verify is not None
    if args.baselines and (verify or mode != "non-JIT"):
        parser.error("--baselines requires a non-JIT comparison")
    if not verify and not args.host:
        parser.error("supply --host with the processor and operating system")
    if verify:
        binary = Path(args.verify).resolve() if args.verify else binary_dir(root, mode) / "turbofuck"
        commands = {"turbofuck": [binary]}
    else:
        commands = commands_for(root, args.baselines, mode)
    for command in commands.values():
        if not command[0].is_file():
            parser.error(f"missing benchmark binary: {command[0]}")
    if not verify:
        revision = built_revision(root, mode)
        digest = suite_digest(args.suite, mode)
        date = datetime.date.today().isoformat()
        writer = csv.writer(sys.stdout, lineterminator="\n")
        writer.writerow(["program", "interpreter", "output", "mode", "revision", "host", "date", "suite_sha256",
                         *(f"ns{i + 1}" for i in range(args.rounds))])
    for row in cases(args.suite):
        program = root / args.suite / (row["program"] + ".b")
        checked(program, row["program_sha256"])
        data = checked(program.with_suffix(".in") if row["stdin"] else None, row["stdin_sha256"])
        print(f"Running {program.stem}", file=sys.stderr)
        rounds = 0 if verify else args.rounds
        cap = int(row.get("cap") or 0)
        comparisons = compare(program, data, row["stdout_sha256"], commands, rounds, cap, short=args.suite == "short")
        for name, engine, status, *samples in comparisons:
            if verify:
                continue
            writer.writerow([name, engine, status, mode, revision, args.host, date, digest, *samples])
            if status == "match":
                times = [value for value in samples if value != ""]
                print(f"  {engine} {statistics.median(times)/1e6:.2f} ms ({len(times)} runs)", file=sys.stderr)
        sys.stdout.flush()


if __name__ == "__main__":
    main()
