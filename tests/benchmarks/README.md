# Brainfuck benchmarks

Our goal is to run each program faster than every other correct interpreter in the same mode, whatever language it uses. A fast total can hide a loss on an individual program.

[Goals](#goals) · [Program catalog](PROGRAMS.md) · [Results](#standard-results) · [Method](#method) · [Reproduce](#run-the-benchmarks) · [History](#history)

## Goals

<!-- score:begin -->

Measured at [`0abcb1a`](https://github.com/dsretenovic/turbofuck/commit/0abcb1ae76022be7e286fd7a68a8002aa3973179) on Apple M5 Pro · macOS 27.3.1 · arm64. Each link opens the individual programs.

| Mode | Suite | Lowest median | Ahead | Close | Tied | Behind | No rival |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: |
| non-JIT | [Standard](NON-JIT.md#standard) | 15/15 | 15 | 0 | 0 | 0 | 0 |
| non-JIT | [Heavy](NON-JIT.md#heavy) | 36/36 | 36 | 0 | 0 | 0 | 0 |
| non-JIT | [Short](NON-JIT.md#short) | 129/132 | 100 | 32 | 0 | 0 | 0 |
| JIT | [Standard](JIT.md#standard) | 15/15 | 15 | 0 | 0 | 0 | 0 |
| JIT | [Heavy](JIT.md#heavy) | 36/36 | 36 | 0 | 0 | 0 | 0 |
| JIT | [Short](JIT.md#short) | 130/132 | 110 | 22 | 0 | 0 | 0 |

<!-- score:end -->

**Lowest median** counts strict wins on the measured inputs. The next five columns partition all programs. For standard and heavy programs, a lower median counts as ahead. For short programs, differences within 2% of the fastest rival's median are **close**, whichever median was lower. An exact tie has its own column. A program with **no rival** passed all turbofuck checks but had no valid competing time. It earns no win.

The two goals are to lead on every program with the JIT enabled and on every program with it disabled. The standard and heavy programs matter most. A short program spends nearly all of its time starting up, so a close result is good enough there. The JIT runs on 64-bit ARM, Intel and AMD processors. The timings cover both modes on one Apple silicon machine, and the JIT on Linux with one AMD and one Intel processor. Other processors and operating systems still need independent measurements.

## Standard results

<!-- benchmark:begin -->

**Benchmarks** · [`0abcb1a`](https://github.com/dsretenovic/turbofuck/commit/0abcb1ae76022be7e286fd7a68a8002aa3973179) · Apple M5 Pro · macOS 27.3.1 · arm64

Each chart compares the standard programs with the fastest rival that produced the expected output on each one. Lower is faster. The two modes compete separately.

**non-JIT** · Against 12 rival configurations, turbofuck had the lowest median on **15/15** standard, **36/36** heavy and **129/132** short programs. On 32 short programs the gap was within 2%, too close to call. [All non-JIT results](NON-JIT.md)

Standard programs · 2027-01-01 · 5 timed runs per program after one warm-up

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="chart-dark.svg">
  <img alt="non-JIT medians for 0abcb1a and the fastest matching rival on each standard program, in ms." src="chart-light.svg">
</picture>

**JIT** · Against 20 rival configurations, turbofuck had the lowest median on **15/15** standard, **36/36** heavy and **130/132** short programs. On 22 short programs the gap was within 2%, too close to call. [All JIT results](JIT.md)

Standard programs · 2027-01-01 · 5 timed runs per program after one warm-up

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="chart-jit-dark.svg">
  <img alt="JIT medians for 0abcb1a and the fastest matching rival on each standard program, in ms." src="chart-jit-light.svg">
</picture>

<!-- benchmark:end -->

The full [non-JIT tables](NON-JIT.md) and [JIT tables](JIT.md) cover all three suites, and so do those for the JIT on [AMD](AMD.md) and [Intel](INTEL.md) processors. Each includes the nearest rival, individual results for every configuration, failures, charts and raw samples.

## Programs and inputs

[PROGRAMS.md](PROGRAMS.md) links every upstream program and input. The runner reads these two manifests directly.

- [standard.csv](standard.csv) has the 12 [bropt programs](https://github.com/void-hoge/bropt/tree/5dd8ba8d0b34b7e3bff1a0aced1964c5b7cafcd9/benches) and three [go2bf programs from bffsree](https://github.com/sreekotay/bffsree/tree/38f0eef78978193da9fa985965379e8dbf4a2d9b/comparison). The additions run recursive Fibonacci at 26, traverse a depth-seven binary tree 100 times and draw a 65 × 41 fixed-point Mandelbrot image. The last is distinct from the original Mandelbrot.
- [extended.csv](extended.csv) lists 36 additional heavy and 132 short programs. These are fixed groups from the development surveys. Their names describe the original workloads, so a speedup never moves a program between groups. Both Impeccable variants are excluded because their 17-byte cutoff mainly measures output buffering. For endless programs, `cap` sets the number of bytes to read before stopping the process. Buffering can dominate those times.

[prepare.py](prepare.py) downloads the files into your benchmark directory. [sources.csv](sources.csv) pins Git revisions and records the two web archives. The manifests pin SHA-256 hashes of the source, input and expected output, including files on sites without versioned URLs. Blank stdin means EOF. `generated:` identifies deterministic input recipes in the script. `code:` keeps only the eight Brainfuck commands from the named source and appends `!`.

The programs keep their upstream licenses. The manifests and download instructions let you run the benchmarks without bundling third-party code in this repository or crate. Check the original files and terms before redistributing them. For example, [Factor](https://github.com/void-hoge/bropt/blob/5dd8ba8d0b34b7e3bff1a0aced1964c5b7cafcd9/benches/Factor.b) carries Brian Raiter's GPL notice.

## Method

In **non-JIT** runs, turbofuck is built with `--no-default-features`. All entries interpret the program. Tritium has its compiler backends disabled and runs with `-r`. Its `-b -z` select byte cells and zero at EOF. `bf2run` is a separate interpreter in the same project. The Rust `rbf` in this group is slerpyyy's interpreter.

In **JIT** runs, turbofuck is built with `--features=jit`. Both turbofuck builds take just a file name. This keeps startup comparable, since passing any option, including `--no-jit`, loads the full command-line parser. JIT compilation is part of the measured time. Some programs finish before the compiler starts. The roster includes 17 rival projects and three additional settings for hpbf and cranefack. The `lukad-rbf` JIT and slerpyyy's interpreter are different projects. Ahead-of-time compilation is outside both groups.

The **x86-64 JIT** runs do the same on Linux with an AMD and an Intel processor, against 16 projects and five additional settings. bfzig, bjit, brainmuck and rustfuck only have machine code for ARM64, while beefit, nomi-san and nugine only have it for x86-64. Besides GNU lightning and LLVM, Tritium and hpbf have code generators of their own for x86-64. Both take part with each.

[build.sh](build.sh), [build-jit.sh](build-jit.sh) and [build-x86-64.sh](build-x86-64.sh) record the build commands. The Rust builds use locked release profiles. bffsree uses its fast configuration, bf-cpp and bfi use native CPU settings, and bropt's optional safety checks are off. Tape sizes and bounds checks vary. bfrs, Brainfly and nomi-san get 65,536 cells. hpbf's `--static` omits bounds checks. turbofuck uses its defaults.

The JIT builds use [local lockfiles](locks) for three projects that lack them, and patch copies of some sources. Both make cranefack respect its verbose flag, which keeps unsolicited compiler timings out of its output. On Apple silicon, bf-jit-rs also has to accept its caller's slice, and rustfuck has to build with stable Rust. GNU lightning 2.2.3 needs assertions enabled there to mark its code executable.

Three rivals needed a fix to run most programs on x86-64. bf-jit-rs took correct brackets for unmatched ones. fucker left part of a register unset before a call, which crashed with Rust 1.100.0. nomi-san had a tape of 1,024 cells. beefit needs an executable with fixed addresses, so its build asks for one.

<!-- roster:begin -->

### non-JIT rivals

| Interpreter | Source | Backend | Arguments before the file |
| --- | --- | --- | --- |
| bffsree | [sreekotay/bffsree](https://github.com/sreekotay/bffsree/tree/38f0eef78978193da9fa985965379e8dbf4a2d9b) | Interpreter | None |
| bf-cpp | [Jumbub/bf-cpp](https://github.com/Jumbub/bf-cpp/tree/a7c99b1c98d56534c77edb7c1fe47aae9975d00e) | Interpreter | None |
| bf2run | [rdebath/Brainfuck](https://github.com/rdebath/Brainfuck/tree/525d346c006ea30dfc847ae3b32ed44d44fa9925) | Interpreter | `-b` |
| bfi | [thehxdev/bfi](https://github.com/thehxdev/bfi/tree/3be6fc5243b963424b0cf908ed433de950163817) | Interpreter | None |
| brainforked | [JohnCGriffin/BrainForked](https://github.com/JohnCGriffin/BrainForked/tree/ab96b84a7c3371b6b168dcaac79166488f3712ae) | Interpreter | None |
| tritium | [rdebath/Brainfuck](https://github.com/rdebath/Brainfuck/tree/525d346c006ea30dfc847ae3b32ed44d44fa9925) | Interpreter | `-r -b -z` |
| bropt | [void-hoge/bropt](https://github.com/void-hoge/bropt/tree/5dd8ba8d0b34b7e3bff1a0aced1964c5b7cafcd9) | Interpreter | None |
| brust | [void-hoge/brust](https://github.com/void-hoge/brust/tree/c82ecfebcdc8c7015375adc9e06966c405752830) | Interpreter | None |
| bfrs | [Maneren/brainfuck-rs](https://github.com/Maneren/brainfuck-rs/tree/64ac87cab79391b1e7298f74a57f2b726d20a535) | Interpreter | `-m 65536` |
| rbf | [slerpyyy/rbf](https://github.com/slerpyyy/rbf/tree/d1ef28398e3d5275ef2de0d0bfbf4cd0f3838fcb) | Interpreter | None |
| bfit | [64/bfit](https://github.com/64/bfit/tree/a953f5999dac3ee173226262c836cecfef81d5db) | Interpreter | None |
| mdl | [MDLC01/brainfuck-interpreter](https://github.com/MDLC01/brainfuck-interpreter/tree/3ee2f5f3540362b47db28490bede4940a29f09b9) | Interpreter | None |

### JIT rivals

| Interpreter | Source | Backend | Arguments before the file |
| --- | --- | --- | --- |
| tritium | [rdebath/Brainfuck](https://github.com/rdebath/Brainfuck/tree/525d346c006ea30dfc847ae3b32ed44d44fa9925) | GNU lightning | `-j -b -z` |
| hpbf | [rolandbernard/hpbf](https://github.com/rolandbernard/hpbf/tree/516bd1596016c5f82636501695300d6d6f25186b) | LLVM | `--llvm-jit --static -f` |
| lukad-rbf | [lukad/rbf](https://github.com/lukad/rbf/tree/f07149675c6e59e82cd2b8276b3c57e8f0c92a9f) | dynasm-rs | None |
| brainzag | [vtan/brainzag](https://github.com/vtan/brainzag/tree/576a2b7442c0ef2827065696709133d41fbc4280) | ARM64 | `-jo` |
| bfzig | [iyadzargar/brainfuck.zig](https://github.com/iyadzargar/brainfuck.zig/tree/44944f77f27ece47576c5970916d3c9131ceea20) | ARM64 | `--jit` |
| easyaspi | [easyaspi314/brainfuck-jit](https://github.com/easyaspi314/brainfuck-jit/tree/3fb0cae6f3310b79583248580d2ad5b875b0932d) | ARM64 | `-O2` |
| t3tra | [t3tra-dev/bfjit](https://github.com/t3tra-dev/bfjit/tree/f165178864ec8add5561492afc2546aee7779b4a) | ARM64 | None |
| chenzhuoyu | [chenzhuoyu/bf_jit](https://github.com/chenzhuoyu/bf_jit/tree/dcfeda8f43d6fed252644aa7b3109bc66a64404d) | ARM64 | `-j` |
| bjit | [mateocabanal/bjit](https://github.com/mateocabanal/bjit/tree/ffac7b811e068942b0498f808b86cf821803f997) | ARM64 | None |
| brainmuck | [eddieantonio/brainmuck.rs](https://github.com/eddieantonio/brainmuck.rs/tree/fc50be35a31f0a6a2861c7e4bfd538c27482012f) | ARM64 | None |
| fucker | [danthedaniel/BF-JIT](https://github.com/danthedaniel/BF-JIT/tree/c5f3b99942eebb6745a5afa7e0d6f2ff51f4f10c) | ARM64 | None |
| cranefack | [vstroebel/cranefack](https://github.com/vstroebel/cranefack/tree/8fb94f9d857c7946fbb9aafc8797d234f97685bb) | Cranelift | `run -j` |
| rbfj | [beanifier/rbfj](https://github.com/beanifier/rbfj/tree/2fd0a9d35bfdfc79bb0d3f01809733f508ebfc14) | Cranelift | None |
| rodrigodd | [rodrigodd/bf-compiler](https://github.com/rodrigodd/bf-compiler/tree/38467e4f6954b294d3aae70fd69514b53a7cce0a) | Cranelift | None |
| bf-jit-rs | [soirihiroka/bf-jit-rs](https://github.com/soirihiroka/bf-jit-rs/tree/ab2dd832b4417fada795f2d190ae63e75e1d4c6c) | dynasm-rs | `-m jit -i` |
| rustfuck | [john-h-k/rustfuck](https://github.com/john-h-k/rustfuck/tree/562a25371c187f2f39d11479504a64100e0a8c06) | ARM64 | `--jit` |
| brainfly | [hez2010/Brainfly](https://github.com/hez2010/Brainfly/tree/2e1d1b56725dd69b2278ee4566ee2dacfca5d348) | .NET | `run 65536` |
| hpbf-O1 | [rolandbernard/hpbf](https://github.com/rolandbernard/hpbf/tree/516bd1596016c5f82636501695300d6d6f25186b) | LLVM | `--llvm-jit -O1 -f` |
| hpbf-O5 | [rolandbernard/hpbf](https://github.com/rolandbernard/hpbf/tree/516bd1596016c5f82636501695300d6d6f25186b) | LLVM | `--llvm-jit -O5 -f` |
| cranefack-O3 | [vstroebel/cranefack](https://github.com/vstroebel/cranefack/tree/8fb94f9d857c7946fbb9aafc8797d234f97685bb) | Cranelift | `run -j -O 3` |

<!-- roster:end -->

### Timing

[run.py](run.py) launches fresh processes one at a time. On macOS, Python can use `posix_spawn` when there are no extra inheritable file descriptors. Wall time includes process startup, loading the program, parsing, optimization, compilation, execution and collecting output through pipes. Downloads, builds, the descriptor check and hashing the output happen outside the timer.

Each program gets one warm-up per configuration. The timed passes use a Williams design to vary both the starting interpreter and which one runs immediately before each other interpreter. A full cycle balances those positions. Shorter runs or failures partway through can leave the cycle incomplete. Rankings use unrounded medians for each program separately. Small differences can be noise. Each report also counts programs on which the slowest turbofuck sample beat the fastest sample of every matching rival.

Every successful configuration gets five timed runs. In the short suite, any configuration with a median below 10 ms over its first five runs gets 246 more, for 251 in total. The first five still count. This gives more precision where startup noise matters most. A dagger (†) in the expanded short tables marks times based on five samples. Blank trailing columns in the raw data correspond to those skipped runs.

The recorded runs on the Mac used Rust 1.100.0, Apple Clang 21.0.0, Python 3.15.2, CMake 4.5.0, .NET SDK 11.0.100 and .NET runtime 10.0.15. The runner and its children shared the same macOS sandbox with network access disabled and writes limited to the temporary benchmark area and system devices. The Mac ran on battery until near the end of the heavy JIT suite, then on AC power for the heavy non-JIT suite. Compare engines within each run.

The runs on AMD and Intel processors used virtual machines in Azure with nothing else to do, a `Standard_F4as_v7` and a `Standard_D4s_v7` with four virtual processors each. Both had Debian 13 with Linux 6.12.123, Rust 1.100.0, GCC 14.2.0, Clang 19.1.7, LLVM 17.0.6, Python 3.15.3, CMake 3.31.6 and .NET SDK 10.0.405.

### Output checks

Every warm-up and timed run must match the expected output hash within 10 seconds. A complete run must also exit successfully with empty stderr. For terminating programs the runner removes two mandatory CLI trailers, the timing line from bfrs and one final newline from rbfj. For endless programs it compares exactly the specified prefix, stops the timer when that many bytes have arrived and terminates the process. Every byte of the prefix counts.

A turbofuck failure stops the run. A rival failure discards all its samples for that program. `different` means the bytes differed or the prefix was incomplete, `crash` a signal or panic, `error` another nonzero exit, `stderr` an unexpected diagnostic and `timeout` a run over the time limit. For example, Long writes the single byte `CA`. Encoding it as UTF-8 `C3 8A` fails the check.

The original 12 expected outputs came from version 1.0.1. The go2bf checks use `121393` and `3264000` followed by a newline and an independently calculated image from the [fixed-point algorithm](https://github.com/sreekotay/bffsree/blob/38f0eef78978193da9fa985965379e8dbf4a2d9b/comparison/programs/mandelbrot.go). Extended hashes record the output of `ea5a853` as regression checks. Matching one input alone cannot establish general correctness.

### What the engines optimize

[The parser](../../src/program/parser.rs) turns the source into steps. [The interpreter](../../src/machine.rs) waits until a group of loops runs long enough to justify analysis. It can then select [precompiled routines](../../src/machine/nest.rs) for whole nests of loops. For example, if a countdown empties a cell in its first round and never refills it, the engine can add that cell’s contribution once and multiply the remaining constant additions by the number of rounds. Counter reuses the results of complete rounds when the starting cells match. SelfInt repeatedly searches for zero and can skip cells already known to be nonzero.

[The JIT](../../src/machine/jit.rs) first makes a quick translation of a busy group of steps. It counts loop rounds and spends more time optimizing frequently used loops, including keeping cells in registers and combining rounds that follow the same path. On programs such as Collatz, the path of a round depends on digits that look random, and the processor often guesses wrong where the code goes on. The JIT then makes one round without jumps that does what each of the frequent paths does. On programs such as Long, an inner loop can keep crossing the same cells. The engine can reuse a complete traversal when the whole input window matches. The original steps remain available for unusual paths, wrapping and exact error locations. [Randomized tests](../random_programs.rs) compare both engines with single-command execution.

## Run the benchmarks

From the repository root on macOS or Linux, use Python 3.9+, Git, curl, tar, a C compiler, a C++23 compiler, Cargo and the Python development files for bropt. Start with an empty directory. To fetch just the programs, run the first block. Omit `--extended` for just the standard set.

```sh
bench=$(mktemp -d)
python3 -B tests/benchmarks/prepare.py "$bench" --extended
```

You can check your own build against all expected outputs without building any rivals.

```sh
cargo build --release --locked
for suite in standard heavy short; do
    python3 -B tests/benchmarks/run.py "$bench" --suite "$suite" --verify target/release/turbofuck
done
```

### Compare all interpreters

The full comparison took **3 hours 4 minutes** on the measured Mac after the builds finished. Running 183 programs across 34 configurations produced 776,538 timed samples, plus warm-ups and failed attempts. The 225 timeouts alone took about 38 minutes. The `--verify` check above needs only 183 launches.

Use this commit to reproduce the chart, or set `revision=HEAD` to test a newer commit.

<!-- revision:begin -->

```sh
revision=0abcb1ae76022be7e286fd7a68a8002aa3973179
```

<!-- revision:end -->

If the measured commit is missing from a fresh clone after a squash merge, fetch it with `git fetch origin "$revision"`. The candidate comes from a Git archive of that commit. The scripts, workloads and rival versions come from your checkout.

The full JIT roster requires Apple silicon, CMake, Make, a .NET SDK that can target .NET 10, the .NET 10 runtime and zstd under `/opt/homebrew`. Use a temporary path without spaces and allow several gigabytes for dependencies. [jit_tools.py](jit_tools.py) downloads and checks GNU lightning 2.2.3, LLVM 17.0.6, Zig 0.11.0 and 0.16.0, and zig-clap 0.7.0 under the temporary directory. The individual builds compile and run third-party code. Use an isolated environment you trust.

Both modes can share the same directory. Each build uses a separate set of executables and records their hashes in `build.json`. Use a fresh directory to rebuild. On a system that only supports the non-JIT comparison, omit the second build and the second runner command.

```sh
sh tests/benchmarks/build.sh "$bench" "$revision"
sh tests/benchmarks/build.sh --jit "$bench" "$revision"
host="$(uname -srm)"
for suite in standard heavy short; do
    rounds=5
    suffix="-$suite"
    if [ "$suite" = standard ]; then suffix=; fi
    if [ "$suite" = short ]; then rounds=251; fi
    python3 -B tests/benchmarks/run.py "$bench" --host "$host" --suite "$suite" \
        --rounds "$rounds" > "$bench/results$suffix.csv"
    python3 -B tests/benchmarks/run.py "$bench" --jit --host "$host" --suite "$suite" \
        --rounds "$rounds" > "$bench/results-jit$suffix.csv"
done
```

Include the CPU model in `host` when publishing. `--verify` by itself checks the corresponding turbofuck binary in the benchmark directory. For a separate non-JIT historical comparison, `--baselines` adds [naive C](naive.c) and executables named `releases/turbofuck-X.Y.Z` under the benchmark directory. These get a 120-second limit on terminating programs and stay outside the rankings.

### Compare the JIT on Intel and AMD processors

[build-x86-64.sh](build-x86-64.sh) builds turbofuck and its JIT rivals on Linux. Besides Cargo it needs these packages of Debian 13. It downloads and checks Zig 0.11.0, GNU lightning 2.2.3, asmjit and .NET SDK 10.0.405, which stay under the temporary directory.

```sh
sudo apt-get install build-essential clang cmake curl git libclang-17-dev libgmp-dev libpolly-17-dev \
    libxml2-dev libzstd-dev llvm-17-dev luajit m4 pkg-config python3 zlib1g-dev
```

The runner takes `--x86-64` instead of `--jit`. Everything else is as above. The names of the files say which processor the results are from, `results-amd` or `results-intel`.

```sh
sh tests/benchmarks/build-x86-64.sh "$bench" "$revision"
python3 -B tests/benchmarks/prepare.py "$bench" --extended
for suite in standard heavy short; do
    rounds=5
    suffix="-$suite"
    if [ "$suite" = standard ]; then suffix=; fi
    if [ "$suite" = short ]; then rounds=251; fi
    python3 -B tests/benchmarks/run.py "$bench" --x86-64 --host "$host" --suite "$suite" \
        --rounds "$rounds" > "$bench/results-amd$suffix.csv"
done
```

### Repeat close comparisons

After building the measured revision, you can check the closest short programs in a few minutes. [recheck.py](recheck.py) selects every short program that was close, tied or behind in the published run. It repeats turbofuck, all rivals that matched or beat its median and every rival within 3% of the fastest rival. Use `--results` to select cases from your own full short CSV. With `--x86-64` that's required, because two processors have published runs.

```sh
python3 -B tests/benchmarks/recheck.py "$bench" --host "$host" > "$bench/recheck.csv"
python3 -B tests/benchmarks/recheck.py "$bench" --host "$host" --jit > "$bench/recheck-jit.csv"
```

Each selected configuration gets a warm-up and 1,001 timed runs with the same output checks. The terminal shows the medians and the percentage by which turbofuck's time differs from the fastest rival's. A negative value means turbofuck was faster. The CSVs keep every sample separately. The smaller group changes which processes run back to back, so the full comparison keeps its original results.

The [JIT repeat](JIT.md#repeat-of-close-or-slower-programs) and [non-JIT repeat](NON-JIT.md#repeat-of-close-or-slower-programs) used the same binaries on the same Mac, on AC power. Small margins can change sign between runs.

### Update the published results

Archive the old samples with distinct names and link them in [History](#history). Replace all current results CSVs of a machine with complete runs for one candidate. That's six files for Apple silicon, and three each for AMD and Intel. Replace the optional repeats of those runs, such as `recheck.csv` and `recheck-jit.csv`, or remove them and their links. Update the timing, power and toolchain details and note any change in method. From the repository root, run the following commands.

```sh
python3 -B tests/benchmarks/report.py
python3 -B tests/benchmarks/report.py --check
python3 -B tests/benchmarks/test_run.py
```

The report regenerates the README summaries, goals, per-program tables, light and dark charts and program catalog. The check rejects stale outputs, results of one machine with different revisions, misplaced modes and incomplete rosters. The `suite_sha256` column ties each set of samples to the mode, workload, rival versions, arguments, build scripts and time limit.

## History

[25 December 2026 samples](results-ea5a853.csv) · [Original method and tables](https://github.com/dsretenovic/turbofuck/tree/6d146f2f83d370624701632bcb5df9eff950d635/tests/benchmarks). At `ea5a853` turbofuck led on the 15 standard programs without a JIT. After finding an optional C compiler backend in the cached Tritium build, we repeated its measurements with the backend removed. Both versions ran with `-r`. The archive keeps the three replacement Tritium samples per program and original samples for the other interpreters.

The non-JIT engine learned to run whole nests of loops in [PR #42](https://github.com/dsretenovic/turbofuck/pull/42). The original 12 and the additional 36 then led in the development survey. The short-program survey tracked startup work separately. It compared turbofuck with bffsree, bf-cpp, bf2run and bfi using a 2% band for close results.

| Short-program survey | Ahead | Within 2% | Behind |
| --- | ---: | ---: | ---: |
| Before [startup and loading changes](https://github.com/dsretenovic/turbofuck/pull/44) | 19 | 2 | 111 |
| After those changes | 46 | 19 | 67 |
| After [faster file arguments](https://github.com/dsretenovic/turbofuck/pull/46) | 50 | 33 | 49 |
| After [closing the largest gaps](https://github.com/dsretenovic/turbofuck/pull/50) | 87 | 45 | 0 |

### Release comparisons

- [2.0.0 samples](results-2.0.0.csv) · [original method and tables](https://github.com/dsretenovic/turbofuck/tree/ea5a8533dca0a02129aea20b63417ac0fd7a4b64/tests/benchmarks). On the original 12 programs, turbofuck led on 10. Tritium **without a JIT** led on Prime8 and Sudoku. That run allowed two encodings of Long and used five measured runs. The suite, roster and output rule have since changed.
- [1.1.0 samples](results-1.1.0.csv) · [original comparison](https://github.com/dsretenovic/turbofuck/tree/6dd7aa6d220774c0c132cc6ffaadfdef9d9a69c5/tests/benchmarks).
