#!/bin/sh
# Build turbofuck and the JIT rivals for Linux on Intel and AMD processors.
# This roster can share a directory and the program inputs with build.sh.
set -eu
if [ "$(uname -sm)" != 'Linux x86_64' ]; then
    echo 'The x86-64 roster requires Linux on an Intel or AMD processor.' >&2
    exit 1
fi
if [ "$#" -lt 1 ] || [ "$#" -gt 2 ]; then
    echo 'Usage: build-x86-64.sh DIRECTORY [REVISION]' >&2
    exit 2
fi
here=$(CDPATH='' cd "$(dirname "$0")" && pwd)
repo=$(git -C "$here" rev-parse --show-toplevel)
revision=$(git -C "$repo" rev-parse --verify "${2:-HEAD}^{commit}")
python3 -B "$here/prepare.py" "$1" --x86-64
bench=$(cd "$1" && pwd)
bin="$bench/bin-x86-64"
build="$bench/build-x86-64"
tools="$build/tools"
# Refuse to mix two builds in the same directory.
mkdir "$bin" "$build" "$tools" "$tools/dotnet"
export CARGO_TARGET_DIR="$build/target"

mkdir "$build/turbofuck"
git -C "$repo" archive "$revision" | tar -x -C "$build/turbofuck"
(
    cd "$build/turbofuck"
    cargo build --release --locked --bin turbofuck --features=jit
    cp "$CARGO_TARGET_DIR/release/turbofuck" "$bin/"
)

# Zig for brainzag, GNU lightning for Tritium, asmjit for brainfuck_jit, which has
# it as a submodule, and .NET for Brainfly. LLVM 17 comes from the system.
mkdir -p "$bench/archives"
unpack() {
    archive="$bench/archives/$1"
    if [ ! -f "$archive" ]; then
        curl -fsSL --retry 3 --max-time 900 "$2" -o "$archive.part"
        mv "$archive.part" "$archive"
    fi
    echo "$3  $archive" | sha256sum -c -
    tar -xf "$archive" -C "${4:-$tools}"
}
unpack zig-0.11.0.tar.xz \
    https://ziglang.org/download/0.11.0/zig-linux-x86_64-0.11.0.tar.xz \
    2d00e789fec4f71790a6e7bf83ff91d564943c5ee843c5fd966efc474b423047
unpack zig-clap-0.7.0.tar.gz \
    https://codeload.github.com/Hejsil/zig-clap/tar.gz/refs/tags/0.7.0 \
    6e4a599792806b52c1f1cfeda7e1419fcd3865374f16864e09c28095c95f9472
unpack lightning-2.2.3.tar.gz \
    https://ftp.gnu.org/gnu/lightning/lightning-2.2.3.tar.gz \
    c045c7a33a00affbfeb11066fa502c03992e474a62ba95977aad06dbc14c6829
unpack asmjit.tar.gz \
    https://codeload.github.com/asmjit/asmjit/tar.gz/9cb2b298e1cdcc82cd014302cc19891bdbe4dd2b \
    eae76b80ff1a3f03f66bbf9d99c06fe0a56be57cf1e3c9cd0630f13a1e8f425a
unpack dotnet-sdk-10.0.405.tar.gz \
    https://builds.dotnet.microsoft.com/dotnet/Sdk/10.0.405/dotnet-sdk-10.0.405-linux-x64.tar.gz \
    503f51433c556f1e9c7dacfd2f30d0c77fa4a4d0d9fb0d80859255a15f7fd56f "$tools/dotnet"
(
    cd "$tools/lightning-2.2.3"
    ./configure "--prefix=$tools/lightning" --disable-shared --enable-static
    make -j4
    make install
)

# Work on copies, keeping the downloaded sources intact.
cp -R "$bench/sources" "$build/sources"
cd "$build/sources"
# Two projects ship no dependency lock.
for project in cranefack bf-jit-rs; do
    cp "$here/locks/$project.lock" "$project/Cargo.lock"
done
change() {
    sed -i "$1" "$2"
    # The source is pinned, so a change that no longer applies is a mistake here.
    if ! grep -qF "$3" "$2"; then
        echo "Could not change $2" >&2
        exit 1
    fi
}
# cranefack respects its verbose flag, as in build-jit.sh.
change 's/matches.contains_id("VERBOSE")/matches.get_flag("VERBOSE")/' \
    cranefack/cranefack-cli/src/main.rs 'matches.get_flag("VERBOSE")'
# Only for these processors, bf-jit-rs takes correct brackets for unmatched ones.
change 's/if loop_stack.is_empty() {/if !loop_stack.is_empty() {/' \
    bf-jit-rs/src/jit/x64_jit.rs 'if !loop_stack.is_empty() {'
# fucker passes the number of a loop in 16 bits of a register, but Rust expects the
# next 16 to be 0. `mov esi` clears them.
change '/mov    si,loop_id_u16/,/loop_id_bytes\[1\]/{/0x66/d;s/push(loop_id_bytes\[1\])/extend([loop_id_bytes[1], 0, 0])/}' \
    fucker/src/runnable/jit/code_gen/x86_64.rs 'extend([loop_id_bytes[1], 0, 0])'
# nomi-san has a tape of 1,024 cells. bfrs and Brainfly get as many as this.
change 's/^#define MAX_STACK .*/#define MAX_STACK 65536/' \
    nomi-san/brainfuck_jit.cpp '#define MAX_STACK 65536'

build_rust_engine() (
    cd "$1"
    executable=$2
    name=$3
    shift 3
    cargo build --release --locked --bin "$executable" "$@"
    cp "$CARGO_TARGET_DIR/release/$executable" "$bin/$name"
)
build_rust_engine lukad rbf lukad-rbf
LLVM_SYS_170_PREFIX=$(llvm-config-17 --prefix) build_rust_engine hpbf hpbf hpbf --features llvm
build_rust_engine fucker fucker fucker
build_rust_engine cranefack cranefack cranefack
build_rust_engine rbfj rbfj rbfj
build_rust_engine rodrigodd bf-cranelift-jit rodrigodd
build_rust_engine bf-jit-rs brainfuck bf-jit-rs
build_rust_engine nugine bfjit nugine

(
    cd rdebath/tritium
    make DO_TCC= "CPPFLAGS=-I$tools/lightning/include" "LDFLAGS=-L$tools/lightning/lib"
    cp bfi.out "$bin/tritium"
)
cmake -S t3tra -B "$build/t3tra" -DCMAKE_BUILD_TYPE=Release
cmake --build "$build/t3tra" --parallel 4
cp "$build/t3tra/bfjit" "$bin/t3tra"
make -C easyaspi brainfuck-jit
cp easyaspi/brainfuck-jit "$bin/easyaspi"
make -C chenzhuoyu
cp chenzhuoyu/bfi "$bin/chenzhuoyu"
# The machine code of beefit has room for 32 bits of an address, so its functions
# have to be in the lowest 2 GB. Its Makefile would call lua, and LuaJIT does too.
(
    cd beefit
    luajit dynasm/dynasm.lua emit_x64.dasc > emit_x64.gen.h
    make CFLAGS='-O2 -std=gnu99 -fshort-enums -fcommon -fno-pie -w' LDFLAGS=-no-pie
)
cp beefit/beefit "$bin/beefit"
(
    asmjit="$tools/asmjit-9cb2b298e1cdcc82cd014302cc19891bdbe4dd2b/src"
    find "$asmjit" -name '*.cpp' > "$build/asmjit.txt"
    c++ -O3 -std=c++17 -DASMJIT_STATIC "-I$asmjit" nomi-san/brainfuck_jit.cpp \
        "@$build/asmjit.txt" -lrt -lpthread -o "$bin/nomi-san"
)
(
    cd brainzag
    ZIG_GLOBAL_CACHE_DIR="$build/zig-cache" "$tools/zig-linux-x86_64-0.11.0/zig" build-exe \
        src/main.zig -O ReleaseFast --name brainzag --deps clap \
        --mod "clap::$tools/zig-clap-0.7.0/clap.zig" "-femit-bin=$bin/brainzag"
)
# Brainfly finds its runtime next to the other tools, which takes `publish`.
DOTNET_CLI_HOME="$build/dotnet" DOTNET_CLI_TELEMETRY_OPTOUT=1 \
    DOTNET_GENERATE_ASPNET_CERTIFICATE=false "$tools/dotnet/dotnet" publish brainfly/Brainfly.csproj \
    -c Release -o "$bin/brainfly" --disable-build-servers \
    -p:AppHostDotNetSearch=AppRelative -p:AppHostRelativeDotNet=../../build-x86-64/tools/dotnet

cd "$here"
python3 -B -c 'from pathlib import Path
from run import record_build
import sys
record_build(Path(sys.argv[1]), "x86-64 JIT", sys.argv[2])' "$bench" "$revision"
