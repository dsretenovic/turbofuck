//! A faster start on Linux.
//!
//! Before `main`, the C library gets ready for whatever a program may want from it.
//! It asks the processor about 200 questions, and in a virtual machine the host has
//! to answer each of them. All of that takes longer than most short Brainfuck
//! programs run, and they need none of it. So if there's only the name of a file on
//! the command line, turbofuck runs that program first, and then the process ends.
//!
//! The C library gets its turn if something went wrong, because messages need it,
//! and for everything else that turbofuck can do.
//!
//! Until then, most of its functions don't work. What a program needs is here, in
//! `bytes` and in `memory`. The few others that the engine calls only pass something
//! on to the system.

use std::arch::asm;
use std::ffi::{CStr, OsStr, c_char, c_int, c_void};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::slice;
use std::sync::OnceLock;

use turbofuck::cli;
use turbofuck::machine::Settings;

use crate::Failure;

#[cfg(not(test))]
#[global_allocator]
static MEMORY: crate::memory::Memory = crate::memory::Memory::new();

/// Why the program stopped, if it has run already. Then that's all there's left to
/// say.
pub static FAILURE: OnceLock<Failure> = OnceLock::new();

unsafe extern "C" {
    /// The C library's own function, by the name that the linker gives it.
    fn __real___libc_start_main(
        main: *const c_void,
        count: c_int,
        arguments: *const *const c_char,
        begin: *const c_void,
        end: *const c_void,
        end_linker: *const c_void,
        stack: *const c_void,
    ) -> c_int;
}

/// The first call of every process. It's for the C library, but `build.rs` tells the
/// linker to send it here.
#[unsafe(no_mangle)]
#[cfg_attr(sections, unsafe(link_section = env!("START_SECTION")))]
unsafe extern "C" fn __wrap___libc_start_main(
    main: *const c_void,
    count: c_int,
    arguments: *const *const c_char,
    begin: *const c_void,
    end: *const c_void,
    end_linker: *const c_void,
    stack: *const c_void,
) -> c_int {
    // SAFETY: the system passes `count` pointers to text that ends in a 0 and stays
    // there until the process ends. The C library gets what was meant for it.
    unsafe {
        if count == 2 && !cfg!(test) {
            run(*arguments.add(1));
        }
        __real___libc_start_main(main, count, arguments, begin, end, end_linker, stack)
    }
}

/// Runs the program if that's all there is to do, and ends the process. Returns if
/// the C library has to go on.
///
/// # Safety
///
/// The argument has to be text that ends in a 0 and stays there.
#[cfg_attr(sections, unsafe(link_section = env!("START_SECTION")))]
unsafe fn run(argument: *const c_char) {
    let mut variables = Variables([0; _]);
    // SAFETY: nothing has used any of them yet.
    if !unsafe { variables.set_up() } {
        return;
    }
    // SAFETY: see above.
    let file = OsStr::from_bytes(unsafe { CStr::from_ptr(argument) }.to_bytes());
    if !cli::is_only_a_file(file) {
        return;
    }
    ignore_closed_pipes();
    match crate::run_file(Path::new(file), &Settings::default()) {
        Ok(()) => exit(),
        Err(failure) => {
            let _ = FAILURE.set(failure);
        }
    }
}

/// The variables that each thread has for itself. The standard library and the C
/// library both have some. The compiler finds them next to an address that's in a
/// register, and so does the C library with what it knows about a thread.
#[repr(C, align(64))]
struct Variables([usize; 512]);

/// Where that address is, in words. Intel and AMD processors have the variables
/// before it and the thread after it, and 64-bit ARM has them the other way round.
const MIDDLE: usize = if cfg!(target_arch = "x86_64") {
    128
} else {
    384
};

/// The start of the file, as the linker leaves it in memory.
#[repr(C)]
struct File {
    _identity: [u64; 4],
    segments: u64,
    _sections: u64,
    _flags: u32,
    _size: u16,
    _segment_size: u16,
    segment_count: u16,
}

/// A part of the file that belongs in memory.
#[repr(C)]
struct Segment {
    kind: u32,
    _flags: u32,
    _offset: u64,
    address: usize,
    _physical: usize,
    filled: usize,
    size: usize,
    alignment: usize,
}

impl Variables {
    /// Gives each variable its first value. Returns whether there's enough room.
    ///
    /// # Safety
    ///
    /// From now on they have to stay where they are for as long as anything uses
    /// them, and the thread can't have any others yet.
    unsafe fn set_up(&mut self) -> bool {
        unsafe extern "C" {
            static __ehdr_start: File;
        }
        /// PT_TLS, the first values.
        const VARIABLES: u32 = 7;
        let middle = self.0[MIDDLE..].as_mut_ptr();
        // SAFETY: the linker describes the file it has made, and what's copied fits.
        unsafe {
            let file = &raw const __ehdr_start;
            let segments = file.byte_add((*file).segments as usize).cast::<Segment>();
            let segments = slice::from_raw_parts(segments, usize::from((*file).segment_count));
            if let Some(segment) = segments.iter().find(|segment| segment.kind == VARIABLES) {
                let size = segment.size.next_multiple_of(segment.alignment);
                let start = if cfg!(target_arch = "x86_64") {
                    middle.byte_sub(size)
                } else {
                    // After two words for the C library.
                    middle.byte_add(16_usize.next_multiple_of(segment.alignment))
                };
                let room = 8 * MIDDLE.min(self.0.len() - MIDDLE);
                if size + segment.alignment > room || segment.alignment > align_of::<Self>() {
                    return false;
                }
                let values = std::ptr::with_exposed_provenance::<u8>(segment.address);
                start
                    .cast::<u8>()
                    .copy_from_nonoverlapping(values, segment.filled);
            }
            use_variables(middle)
        }
    }
}

/// Passes something on to the system, which returns a negative number for an error.
#[cfg(target_arch = "x86_64")]
#[inline(always)]
unsafe fn system(number: usize, arguments: [usize; 4]) -> isize {
    let result;
    // SAFETY: that depends on what the system is asked for. These are all registers
    // that it changes.
    unsafe {
        asm!(
            "syscall",
            inlateout("rax") number => result,
            in("rdi") arguments[0],
            in("rsi") arguments[1],
            in("rdx") arguments[2],
            in("r10") arguments[3],
            lateout("rcx") _,
            lateout("r11") _,
            options(nostack),
        );
    }
    result
}

#[cfg(target_arch = "aarch64")]
#[inline(always)]
unsafe fn system(number: usize, arguments: [usize; 4]) -> isize {
    let result;
    // SAFETY: that depends on what the system is asked for.
    unsafe {
        asm!(
            "svc #0",
            in("x8") number,
            inlateout("x0") arguments[0] => result,
            in("x1") arguments[1],
            in("x2") arguments[2],
            in("x3") arguments[3],
            options(nostack),
        );
    }
    result
}

/// Lets the processor find the variables. Returns whether that worked.
#[cfg(target_arch = "x86_64")]
unsafe fn use_variables(middle: *mut usize) -> bool {
    /// arch_prctl and ARCH_SET_FS.
    const SET: (usize, usize) = (158, 0x1002);
    // SAFETY: only these variables depend on that register. The first and the third
    // word have to be the address itself.
    unsafe {
        middle.write(middle.expose_provenance());
        middle.add(2).write(middle.addr());
        system(SET.0, [SET.1, middle.addr(), 0, 0]) == 0
    }
}

#[cfg(target_arch = "aarch64")]
unsafe fn use_variables(middle: *mut usize) -> bool {
    // SAFETY: only these variables depend on that register.
    unsafe { asm!("msr tpidr_el0, {}", in(reg) middle, options(nostack)) };
    true
}

/// Writing to a pipe that nobody reads any more has to be an error instead of the
/// end of the process, as it is in every Rust program.
fn ignore_closed_pipes() {
    /// rt_sigaction.
    const ACT_ON: usize = if cfg!(target_arch = "x86_64") {
        13
    } else {
        134
    };
    const SIGPIPE: usize = 13;
    /// SIG_IGN, no flags, nothing to call afterwards and no other signals.
    const IGNORE: [usize; 4] = [1, 0, 0, 0];
    // SAFETY: the system only reads the four words, the last one of which is a set of
    // signals with 8 bytes.
    unsafe { system(ACT_ON, [SIGPIPE, IGNORE.as_ptr().addr(), 0, 8]) };
}

/// Ends the process.
fn exit() -> ! {
    /// exit_group.
    const END: usize = if cfg!(target_arch = "x86_64") {
        231
    } else {
        94
    };
    loop {
        // SAFETY: nothing comes after this.
        unsafe { system(END, [0; 4]) };
    }
}
