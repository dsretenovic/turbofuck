#!/bin/sh
# Build one roster. The two modes can share a directory and the program inputs.
set -eu
mode=non-JIT
suffix=
fetch=--interpreters
features=--no-default-features
if [ "${1:-}" = --jit ]; then
    shift
    if [ "$(uname -sm)" != 'Darwin arm64' ]; then
        echo 'The full JIT roster requires Apple silicon.' >&2
        exit 1
    fi
    mode=JIT
    suffix=-jit
    fetch=--jit
    features='--features=jit'
fi
if [ "$#" -lt 1 ] || [ "$#" -gt 2 ]; then
    echo 'Usage: build.sh [--jit] DIRECTORY [REVISION]' >&2
    exit 2
fi
here=$(CDPATH='' cd "$(dirname "$0")" && pwd)
repo=$(git -C "$here" rev-parse --show-toplevel)
revision=$(git -C "$repo" rev-parse --verify "${2:-HEAD}^{commit}")
python3 -B "$here/prepare.py" "$1" "$fetch"
bench=$(cd "$1" && pwd)
bin="$bench/bin$suffix"
candidate="$bench/candidate$suffix"
# Refuse to mix two builds in the same directory.
mkdir "$candidate" "$bin"
git -C "$repo" archive -o "$candidate.tar" "$revision"
tar -xf "$candidate.tar" -C "$candidate"
export CARGO_TARGET_DIR="$bench/target"
(
    cd "$candidate"
    cargo build --release --locked --bin turbofuck "$features"
    cp "$CARGO_TARGET_DIR/release/turbofuck" "$bin/"
)
record_build() (
    cd "$here"
    python3 -B -c 'from pathlib import Path
from run import record_build
import sys
record_build(Path(sys.argv[1]), sys.argv[2], sys.argv[3])' "$bench" "$mode" "$revision"
)

if [ "$mode" = JIT ]; then
    python3 -B "$here/jit_tools.py" "$bench"
    sh "$here/build-jit.sh" "$bench"
    record_build
    exit 0
fi

cd "$bench/sources"
for name in bropt brust bfrs rbf bfit mdl; do
    (
        cd "$name"
        if [ "$name" = bropt ] && [ "$(uname -s)" = Darwin ]; then
            export PYO3_PYTHON=/usr/bin/python3
            export RUSTFLAGS="-C link-arg=-undefined -C link-arg=dynamic_lookup"
        fi
        cargo build --release --locked
        executable=$name
        if [ "$name" = mdl ]; then executable=brainfuck-interpreter; fi
        cp "$CARGO_TARGET_DIR/release/$executable" "$bin/$name"
    )
done

cc -O3 -DNDEBUG -DBF_FAST -march=native bffsree/main.c -o "$bin/bffsree"
cc -O3 -DNDEBUG -std=gnu99 -march=native bfi/src/*.c -o "$bin/bfi"
c++ -O3 -std=c++17 brainforked/*.cpp -o "$bin/brainforked"
c++ -O3 -DNDEBUG -std=c++23 -march=native bf-cpp/src/standalone/main.cpp \
    bf-cpp/src/brainfuck/*.cpp -o "$bin/bf-cpp"
(
    cd rdebath/bf2any
    cc -O3 -fwrapv bf2run.c bf2any.c bf2loop.c bf2const.c -o "$bin/bf2run"
)
(
    cd rdebath/tritium
    cc -O3 -fwrapv -w -DCNF -DPD_GMP -DDISABLE_DYNASM -DDISABLE_TCCLIB -DDISABLE_GNULIGHTNING \
        -DDISABLE_DLOPEN '-DVERSION="525d346"' ./*.c -o "$bin/tritium"
)
cc -O3 -std=c11 "$here/naive.c" -o "$bin/naive-c"
record_build
