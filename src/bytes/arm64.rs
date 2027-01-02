//! The functions for 64-bit ARM.

use std::arch::global_asm;

use super::{name, section};

/// A line that only a Mac needs. It leaves many bytes to the system, and to have
/// two names for a function takes a word of its own there.
#[cfg(apple_silicon)]
macro_rules! on_mac {
    ($($line:tt)*) => {
        concat!($($line)*)
    };
}
#[cfg(static_linux)]
macro_rules! on_mac {
    ($($line:tt)*) => {
        ""
    };
}

/// Moves bytes to the right by less than there are.
#[cfg(apple_silicon)]
macro_rules! from_the_end {
    () => {
        "b _system_memmove"
    };
}
#[cfg(static_linux)]
macro_rules! from_the_end {
    () => {
        concat!(
            "add x4, x1, x2\n",
            "add x5, x0, x2\n",
            "cmp x2, #32\n",
            "b.lo 2b\n",
            "ldp q2, q3, [x1]\n",
            "9:\n",
            "ldp q0, q1, [x4, #-32]!\n",
            "stp q0, q1, [x5, #-32]!\n",
            "sub x2, x2, #32\n",
            "cmp x2, #32\n",
            "b.hi 9b\n",
            "stp q2, q3, [x0]\n",
            "ret",
        )
    };
}

// The last bytes may overlap with the others, which saves counting them. They're
// read before anything is written, so all of this also works for `memmove`,
// unless it moves bytes to the right by less than there are.
global_asm!(
    section!(),
    ".p2align 2",
    concat!(".globl ", name!("memcpy")),
    concat!(".globl ", name!("memmove")),
    on_mac!(".alt_entry ", name!("memmove")),
    concat!(name!("memcpy"), ":"),
    concat!(name!("memmove"), ":"),
    "sub x3, x0, x1",
    "cmp x3, x2",
    "b.lo 8f",
    on_mac!("cmp x2, #32768"),
    on_mac!("b.hi 8f"),
    "add x4, x1, x2",
    "add x5, x0, x2",
    "cmp x2, #32",
    "b.lo 2f",
    "mov x3, x0",
    "ldp q2, q3, [x4, #-32]",
    "1:",
    "ldp q0, q1, [x1], #32",
    "stp q0, q1, [x3], #32",
    "sub x2, x2, #32",
    "cmp x2, #32",
    "b.hi 1b",
    "stp q2, q3, [x5, #-32]",
    "ret",
    "2:",
    "tbz x2, #4, 3f",
    "ldr q0, [x1]",
    "ldr q1, [x4, #-16]",
    "str q0, [x0]",
    "str q1, [x5, #-16]",
    "ret",
    "3:",
    "tbz x2, #3, 4f",
    "ldr d0, [x1]",
    "ldr d1, [x4, #-8]",
    "str d0, [x0]",
    "str d1, [x5, #-8]",
    "ret",
    "4:",
    "tbz x2, #2, 5f",
    "ldr s0, [x1]",
    "ldr s1, [x4, #-4]",
    "str s0, [x0]",
    "str s1, [x5, #-4]",
    "ret",
    "5:",
    "cbz x2, 7f",
    "ldr b0, [x1]",
    "tbz x2, #1, 6f",
    "ldr h1, [x4, #-2]",
    "str h1, [x5, #-2]",
    "6:",
    "str b0, [x0]",
    "7:",
    "ret",
    "8:",
    from_the_end!(),
);

// The linker takes each name for the start of something that it can move or leave
// out on its own, except for another entry of what's before it.
global_asm!(
    section!(),
    ".p2align 2",
    concat!(".globl ", name!("bzero")),
    concat!(".globl ", name!("memset")),
    on_mac!(".alt_entry ", name!("memset")),
    concat!(name!("bzero"), ":"),
    "mov x2, x1",
    "mov w1, #0",
    concat!(name!("memset"), ":"),
    on_mac!("cmp x2, #32768"),
    on_mac!("b.hi 8f"),
    "dup v0.16b, w1",
    "add x5, x0, x2",
    "cmp x2, #32",
    "b.lo 2f",
    "mov x3, x0",
    "1:",
    "stp q0, q0, [x3], #32",
    "sub x2, x2, #32",
    "cmp x2, #32",
    "b.hi 1b",
    "stp q0, q0, [x5, #-32]",
    "ret",
    "2:",
    "tbz x2, #4, 3f",
    "str q0, [x0]",
    "str q0, [x5, #-16]",
    "ret",
    "3:",
    "tbz x2, #3, 4f",
    "str d0, [x0]",
    "str d0, [x5, #-8]",
    "ret",
    "4:",
    "tbz x2, #2, 5f",
    "str s0, [x0]",
    "str s0, [x5, #-4]",
    "ret",
    "5:",
    "cbz x2, 7f",
    "tbz x2, #1, 6f",
    "str h0, [x5, #-2]",
    "6:",
    "str b0, [x0]",
    "7:",
    "ret",
    on_mac!("8:"),
    on_mac!("b _system_memset"),
);

// The bytes after the last 16 that are the same decide.
#[cfg(static_linux)]
global_asm!(
    section!(),
    ".p2align 2",
    concat!(".globl ", name!("memcmp")),
    concat!(".globl ", name!("bcmp")),
    concat!(name!("memcmp"), ":"),
    concat!(name!("bcmp"), ":"),
    "mov x3, #0",
    "subs x4, x2, #16",
    "b.lo 2f",
    "1:",
    "ldr q0, [x0, x3]",
    "ldr q1, [x1, x3]",
    "cmeq v0.16b, v0.16b, v1.16b",
    "uminv b0, v0.16b",
    "fmov w5, s0",
    "cbz w5, 2f",
    "add x3, x3, #16",
    "cmp x3, x4",
    "b.ls 1b",
    "2:",
    "cmp x3, x2",
    "b.eq 3f",
    "ldrb w5, [x0, x3]",
    "ldrb w6, [x1, x3]",
    "add x3, x3, #1",
    "subs w5, w5, w6",
    "b.eq 2b",
    "mov w0, w5",
    "ret",
    "3:",
    "mov w0, #0",
    "ret",
);

#[cfg(static_linux)]
global_asm!(
    section!(),
    ".p2align 2",
    concat!(".globl ", name!("strlen")),
    concat!(name!("strlen"), ":"),
    "mov x1, #-1",
    "1:",
    "add x1, x1, #1",
    "ldrb w2, [x0, x1]",
    "cbnz w2, 1b",
    "mov x0, x1",
    "ret",
);
