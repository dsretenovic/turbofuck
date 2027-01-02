//! Which computers get the JIT, and what's special where turbofuck starts in its
//! own way: on Macs with Apple silicon, and on Linux if it carries the C library.
//!
//! Before a program starts, the system maps its file and adjusts the addresses in
//! it. It loads the rest when it's first used, 4 KB or more at a time. For a short
//! program, all of that takes longer than to run it.

use std::env;

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rustc-check-cfg=cfg(apple_silicon, jit, sections, static_linux)");
    let target = |name| env::var(format!("CARGO_CFG_TARGET_{name}")).unwrap_or_default();
    let (os, arch) = (target("OS"), target("ARCH"));
    // The assembler writes little-endian numbers and keeps pointers in 64-bit
    // registers.
    let known = matches!(arch.as_str(), "aarch64" | "x86_64")
        && target("ENDIAN") == "little"
        && target("POINTER_WIDTH") == "64";
    let supported = match os.as_str() {
        "macos" | "linux" => known,
        // Another thread looks at what a program prints there. ARM's machine code
        // would have to store where the next byte goes with `stlr`.
        "windows" => known && arch == "x86_64",
        _ => false,
    };
    if supported && env::var_os("CARGO_FEATURE_JIT").is_some() {
        println!("cargo::rustc-cfg=jit");
    }
    let apple_silicon = os == "macos" && arch == "aarch64";
    if apple_silicon {
        println!("cargo::rustc-cfg=apple_silicon");
        // Constants with addresses would get a part of the memory that nothing can
        // change once macOS has adjusted them. To set that up takes 25
        // microseconds.
        println!("cargo::rustc-link-arg-bins=-Wl,-no_data_const");
        // Turbofuck links to a single function, and always needs it. So macOS can
        // look it up right away instead of getting ready to do so later.
        println!("cargo::rustc-link-arg-bins=-Wl,-bind_at_load");
    }
    if os == "linux" && known && target("ENV") == "gnu" && is_complete() {
        println!("cargo::rustc-cfg=static_linux");
        // Then `start` comes before the C library, and has its own version of each
        // function that every program needs.
        println!("cargo::rustc-link-arg-bins=-Wl,--entry=start_turbofuck");
        for name in [
            "bcmp", "madvise", "memcmp", "memcpy", "memmove", "memset", "mmap", "munmap", "open",
            "read", "strlen", "write",
        ] {
            println!("cargo::rustc-link-arg-bins=-Wl,--wrap={name}");
        }
    }
    // Functions that nearly every program needs go in a section of their own, so
    // they share a few pages. The draft compiler and the interpreter's loop routines
    // each have their own section too.
    if apple_silicon || os == "linux" {
        println!("cargo::rustc-cfg=sections");
        for name in ["start", "draft", "nests"] {
            let section = if apple_silicon {
                println!("cargo::rustc-link-arg-bins=-Wl,-sectalign,__TEXT,__{name},0x4000");
                format!("__TEXT,__{name},regular,pure_instructions")
            } else {
                name.into()
            };
            println!("cargo::rustc-env={}_SECTION={section}", name.to_uppercase());
        }
    }
}

/// Whether turbofuck's file is all there is to it, and every address in it is the
/// final one. That's what `.cargo/config.toml` asks for, but a build can have other
/// flags.
fn is_complete() -> bool {
    let features = env::var("CARGO_CFG_TARGET_FEATURE").unwrap_or_default();
    let flags = env::var("CARGO_ENCODED_RUSTFLAGS").unwrap_or_default();
    features.split(',').any(|feature| feature == "crt-static")
        && flags.contains("relocation-model=static")
}
