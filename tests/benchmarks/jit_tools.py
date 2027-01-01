"""Build prerequisites for the Apple silicon JIT comparison under the benchmark directory."""

import hashlib
import subprocess
import sys
from pathlib import Path

from prepare import download

# Each tool stays in the benchmark directory. brainzag and brainfuck.zig
# require different Zig releases. hpbf's LLVM backend requires LLVM 17.
ARCHIVES = {
    "https://ftp.gnu.org/gnu/lightning/lightning-2.2.3.tar.gz":
        "c045c7a33a00affbfeb11066fa502c03992e474a62ba95977aad06dbc14c6829",
    "https://ziglang.org/download/0.11.0/zig-macos-aarch64-0.11.0.tar.xz":
        "c6ebf927bb13a707d74267474a9f553274e64906fd21bf1c75a20bde8cadf7b2",
    "https://codeload.github.com/Hejsil/zig-clap/tar.gz/refs/tags/0.7.0":
        "6e4a599792806b52c1f1cfeda7e1419fcd3865374f16864e09c28095c95f9472",
    "https://ziglang.org/download/0.16.0/zig-aarch64-macos-0.16.0.tar.xz":
        "b23d70deaa879b5c2d486ed3316f7eaa53e84acf6fc9cc747de152450d401489",
    "https://github.com/llvm/llvm-project/releases/download/llvmorg-17.0.6/"
    "clang+llvm-17.0.6-arm64-apple-darwin22.0.tar.xz":
        "1264eb3c2a4a6d5e9354c3e5dc5cb6c6481e678f6456f36d2e0e566e9400fcad",
}


def install(bench):
    tools = bench / "tools"
    tools.mkdir()
    archives = bench / "archives"
    archives.mkdir(exist_ok=True)
    for url, expected in ARCHIVES.items():
        archive = archives / url.rsplit("/", 1)[1]
        if not archive.exists():
            download(url, archive, timeout=900)
        digest = hashlib.sha256()
        with archive.open("rb") as file:
            for chunk in iter(lambda: file.read(1 << 20), b""):
                digest.update(chunk)
        if digest.hexdigest() != expected:
            raise ValueError(f"Unexpected archive from {url}")
        subprocess.run(["tar", "-xf", archive, "-C", tools], check=True)

    # In lightning 2.2.3 the call to make emitted code executable on macOS
    # is inside an assertion guard. Build the unmodified library with it on.
    source = tools / "lightning-2.2.3"
    subprocess.run(["./configure", f"--prefix={tools / 'lightning'}", "--enable-assertions",
                    "--disable-shared", "--enable-static"], cwd=source, check=True)
    subprocess.run(["make", "-j4"], cwd=source, check=True)
    subprocess.run(["make", "install"], cwd=source, check=True)


if __name__ == "__main__":
    install(Path(sys.argv[1]).resolve())
