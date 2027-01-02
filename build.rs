//! Which computers get the JIT, and what's special about Macs with Apple silicon,
//! where turbofuck starts in its own way.
//!
//! Before a program starts, macOS maps its file and adjusts the addresses in it.
//! It loads the rest in pages of 16 KB when they're first used. For a short
//! program, all of that takes longer than to run it.

use std::env;

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rustc-check-cfg=cfg(apple_silicon, jit)");
    let target = |name| env::var(format!("CARGO_CFG_TARGET_{name}")).unwrap_or_default();
    let (os, arch) = (target("OS"), target("ARCH"));
    // The assembler writes little-endian numbers and keeps pointers in 64-bit
    // registers.
    let supported = match arch.as_str() {
        "aarch64" => os == "macos" || os == "linux",
        "x86_64" => os == "macos" || os == "linux" || os == "windows",
        _ => false,
    } && target("ENDIAN") == "little"
        && target("POINTER_WIDTH") == "64";
    if supported && env::var_os("CARGO_FEATURE_JIT").is_some() {
        println!("cargo::rustc-cfg=jit");
    }
    if os != "macos" || arch != "aarch64" {
        return;
    }
    // Functions that nearly every program needs go in a section of their own
    // there, `__start`, so they share a few pages. The draft compiler and the
    // interpreter's loop routines each have their own section too.
    println!("cargo::rustc-cfg=apple_silicon");
    for section in ["__start", "__draft", "__nests"] {
        println!("cargo::rustc-link-arg-bins=-Wl,-sectalign,__TEXT,{section},0x4000");
    }
    // Constants with addresses would get a part of the memory that nothing can
    // change once macOS has adjusted them. To set that up takes 25 microseconds.
    println!("cargo::rustc-link-arg-bins=-Wl,-no_data_const");
    // Turbofuck links to a single function, and always needs it. So macOS can
    // look it up right away instead of getting ready to do so later.
    println!("cargo::rustc-link-arg-bins=-Wl,-bind_at_load");
}
