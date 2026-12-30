#!/bin/sh
# The JIT rivals measured on Apple silicon. Run through build.sh --jit.
set -eu
here=$(CDPATH='' cd "$(dirname "$0")" && pwd)
bench=$(cd "$1" && pwd)
bin="$bench/bin-jit"
tools="$bench/tools"
mkdir -p "$bin"
cd "$bench/sources"

# Three projects ship no dependency lock. Build the compatibility fixes
# in copies, keeping their downloaded sources intact.
for project in cranefack bf-jit-rs rustfuck; do
    mkdir -p "$bench/$project"
    cp -R "$project"/. "$bench/$project/"
    cp "$here/locks/$project.lock" "$bench/$project/Cargo.lock"
done
# clap always includes a value for a Boolean flag, even when it's false.
# Respect the value of --verbose so a normal run doesn't emit timings.
sed -i '' 's/matches.contains_id("VERBOSE")/matches.get_flag("VERBOSE")/' \
    "$bench/cranefack/cranefack-cli/src/main.rs"
# Accept the slice passed by the caller on ARM, as on x86.
sed -i '' 's|^// pub type BfSrc = Vec<u8>;|pub type BfSrc = [u8];|' "$bench/bf-jit-rs/src/bf_types.rs"
# let chains are stable in edition 2024, where gen is a keyword.
(
    cd "$bench/rustfuck"
    rm -f rust-toolchain
    sed -i '' 's/edition = "2021"/edition = "2024"/' Cargo.toml
    sed -i '' '/^#!\[feature(let_chains)\]/d' src/main.rs
    sed -i '' -E 's/([^#a-zA-Z_])gen\(/\1r#gen(/g' src/main.rs src/hir.rs
)

export CARGO_TARGET_DIR="$bench/target-jit"
build_rust_engine() (
    cd "$1"
    executable=$2
    name=$3
    shift 3
    cargo build --release --locked --bin "$executable" "$@"
    cp "$CARGO_TARGET_DIR/release/$executable" "$bin/$name"
)
build_rust_engine lukad rbf lukad-rbf
(
    export LLVM_SYS_170_PREFIX="$tools/clang+llvm-17.0.6-arm64-apple-darwin22.0"
    export LIBRARY_PATH="/opt/homebrew/opt/zstd/lib:/opt/homebrew/lib:${LIBRARY_PATH:-}"
    export RUSTFLAGS="-C link-arg=-Wl,-rpath,$LLVM_SYS_170_PREFIX/lib"
    build_rust_engine hpbf hpbf hpbf --features llvm
)
build_rust_engine brainmuck brainmuck brainmuck
build_rust_engine fucker fucker fucker
build_rust_engine "$bench/cranefack" cranefack cranefack
build_rust_engine rbfj rbfj rbfj
build_rust_engine rodrigodd bf-cranelift-jit rodrigodd
build_rust_engine "$bench/bf-jit-rs" brainfuck bf-jit-rs
build_rust_engine "$bench/rustfuck" rustfuck rustfuck

(
    cd rdebath/tritium
    cc -O3 -mcpu=native -fwrapv -fno-strict-aliasing -w -DCNF '-DVERSION="525d346"' \
        -DDISABLE_DYNASM -DDISABLE_TCCLIB -DDISABLE_GMP -DDISABLE_DLOPEN \
        -I"$tools/lightning/include" ./*.c "$tools/lightning/lib/liblightning.a" -o "$bin/tritium"
)
for project in t3tra bjit; do
    cmake -S "$project" -B "$bench/$project-build" -DCMAKE_BUILD_TYPE=Release
    cmake --build "$bench/$project-build" --parallel 4
done
cp "$bench/t3tra-build/bfjit" "$bin/t3tra"
cp "$bench/bjit-build/bjit" "$bin/bjit"
make -C easyaspi brainfuck-jit
cp easyaspi/brainfuck-jit "$bin/easyaspi"
make -C chenzhuoyu
cp chenzhuoyu/bfi "$bin/chenzhuoyu"

export ZIG_GLOBAL_CACHE_DIR="$bench/zig-cache"
(
    cd bfzig
    "$tools/zig-aarch64-macos-0.16.0/zig" build --release=fast --prefix "$bench/bfzig-build"
    cp "$bench/bfzig-build/bin/bf" "$bin/bfzig"
)
(
    cd brainzag
    "$tools/zig-macos-aarch64-0.11.0/zig" build-exe src/main.zig -O ReleaseFast \
        -target aarch64-macos.13.0 --name brainzag --deps clap \
        --mod "clap::$tools/zig-clap-0.7.0/clap.zig" -femit-bin="$bin/brainzag"
)
export DOTNET_CLI_HOME="$bench/dotnet" DOTNET_GENERATE_ASPNET_CERTIFICATE=false
dotnet build brainfly/Brainfly.csproj -c Release -o "$bin/brainfly" --disable-build-servers
