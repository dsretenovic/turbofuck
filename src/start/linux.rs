//! A faster start on Linux.
//!
//! Before `main`, the C library gets ready for whatever a program may want from it.
//! It asks the processor about 200 questions, and in a virtual machine the host has
//! to answer each of them. All of that takes longer than most short Brainfuck
//! programs run, and they need none of it. So if there's only the name of a file on
//! the command line, turbofuck runs that program first, and then the process ends.
//!
//! The C library gets its turn for everything else, and also if something went
//! wrong, because messages need it.
//!
//! Until then, most of its functions don't work. What every program needs is here,
//! in `bytes` and in `memory`, and `build.rs` tells the linker to use that. The few
//! others that the engine calls only pass something on to the system.

use std::arch::{asm, global_asm};
use std::ffi::{CStr, OsStr, c_char, c_int, c_void};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::ptr;
use std::slice;
use std::sync::OnceLock;

use turbofuck::cli;
use turbofuck::machine::Settings;

use crate::Failure;
use crate::bytes::section;

#[cfg(not(test))]
#[global_allocator]
static MEMORY: crate::memory::Memory = crate::memory::Memory::new();

/// Why the program stopped, if it has run already. Then that's all there's left to
/// say.
pub static FAILURE: OnceLock<Failure> = OnceLock::new();

// Here the system starts turbofuck, with what it passes on the stack. Then the C
// library's own entry finds everything as if nothing had come before it.
//
// Linux provides up to 64 KB of a file at once, from one multiple of that to the
// next. What every program needs fits in there.
#[cfg(target_arch = "x86_64")]
global_asm!(
    section!(),
    ".p2align 16",
    ".globl start_turbofuck",
    "start_turbofuck:",
    "mov rbx, rdx",
    "mov rdi, rsp",
    "call {start}",
    "mov rdx, rbx",
    "jmp _start",
    start = sym start,
);
#[cfg(target_arch = "aarch64")]
global_asm!(
    section!(),
    ".p2align 16",
    ".globl start_turbofuck",
    "start_turbofuck:",
    "mov x19, x0",
    "mov x0, sp",
    "bl {start}",
    "mov x0, x19",
    "b _start",
    start = sym start,
);

/// Runs the program if that's all there is to do, and ends the process. Returns if
/// it's up to the C library.
///
/// # Safety
///
/// Only for the start of a process, whose arguments come after their number. Each
/// is a pointer to text that ends in a 0 and stays there.
#[cfg_attr(sections, unsafe(link_section = env!("START_SECTION")))]
unsafe extern "C" fn start(count: *const usize) {
    // SAFETY: see above. The first argument is turbofuck itself.
    let argument = unsafe {
        if cfg!(test) || *count != 2 {
            return;
        }
        *count.add(2).cast::<*const c_char>()
    };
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

/// The start of turbofuck's own file, as the linker leaves it in memory.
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
                let values = ptr::with_exposed_provenance::<u8>(segment.address);
                start
                    .cast::<u8>()
                    .copy_from_nonoverlapping(values, segment.filled);
            }
            use_variables(middle)
        }
    }
}

/// Lets the processor find the variables. Returns whether that worked.
#[cfg(target_arch = "x86_64")]
unsafe fn use_variables(middle: *mut usize) -> bool {
    /// ARCH_SET_FS.
    const SET: usize = 0x1002;
    // SAFETY: only these variables depend on that register. The first and the third
    // word have to be the address itself.
    unsafe {
        middle.write(middle.expose_provenance());
        middle.add(2).write(middle.addr());
        system(Call::SetUpThread, [SET, middle.addr(), 0, 0, 0, 0]) == 0
    }
}

#[cfg(target_arch = "aarch64")]
unsafe fn use_variables(middle: *mut usize) -> bool {
    // SAFETY: only these variables depend on that register.
    unsafe { asm!("msr tpidr_el0, {}", in(reg) middle, options(nostack)) };
    true
}

/// What turbofuck asks the system for by itself.
#[cfg(target_arch = "x86_64")]
#[repr(usize)]
enum Call {
    Read = 0,
    Write = 1,
    Map = 9,
    Unmap = 11,
    ActOnSignal = 13,
    Advise = 28,
    SetUpThread = 158,
    End = 231,
    Open = 257,
}

#[cfg(target_arch = "aarch64")]
#[repr(usize)]
enum Call {
    Open = 56,
    Read = 63,
    Write = 64,
    End = 94,
    ActOnSignal = 134,
    Unmap = 215,
    Map = 222,
    Advise = 233,
}

/// Asks the system for something. It returns a negative number for an error.
///
/// # Safety
///
/// That depends on what it is.
#[inline(always)]
unsafe fn system(call: Call, arguments: [usize; 6]) -> isize {
    let result;
    // SAFETY: the system changes no other registers, and for the rest see above.
    #[cfg(target_arch = "x86_64")]
    unsafe {
        asm!(
            "syscall",
            inlateout("rax") call as usize => result,
            in("rdi") arguments[0],
            in("rsi") arguments[1],
            in("rdx") arguments[2],
            in("r10") arguments[3],
            in("r8") arguments[4],
            in("r9") arguments[5],
            lateout("rcx") _,
            lateout("r11") _,
            options(nostack),
        );
    }
    // SAFETY: the same.
    #[cfg(target_arch = "aarch64")]
    unsafe {
        asm!(
            "svc #0",
            in("x8") call as usize,
            inlateout("x0") arguments[0] => result,
            in("x1") arguments[1],
            in("x2") arguments[2],
            in("x3") arguments[3],
            in("x4") arguments[4],
            in("x5") arguments[5],
            options(nostack),
        );
    }
    result
}

/// Writing to a pipe that nobody reads any more has to be an error instead of the
/// end of the process, as it is in every Rust program.
fn ignore_closed_pipes() {
    const SIGPIPE: usize = 13;
    /// SIG_IGN, no flags, nothing to call afterwards and no other signals.
    const IGNORE: [usize; 4] = [1, 0, 0, 0];
    // SAFETY: the system only reads the four words, the last one of which is a set of
    // signals with 8 bytes.
    unsafe {
        system(
            Call::ActOnSignal,
            [SIGPIPE, IGNORE.as_ptr().expose_provenance(), 0, 8, 0, 0],
        )
    };
}

/// Ends the process.
fn exit() -> ! {
    loop {
        // SAFETY: nothing comes after this.
        unsafe { system(Call::End, [0; 6]) };
    }
}

// The rest stands in for functions of the C library that every program needs. They
// do the same, but next to everything else that it needs.

/// What a function returns for this result: -1 for an error, and its number goes
/// into a variable.
#[inline(always)]
fn checked(result: isize) -> isize {
    unsafe extern "C" {
        safe fn __errno_location() -> *mut c_int;
    }
    if result >= 0 {
        return result;
    }
    // SAFETY: it's a variable of this thread.
    unsafe { __errno_location().write(-result as c_int) };
    -1
}

#[unsafe(no_mangle)]
#[cfg_attr(sections, unsafe(link_section = env!("START_SECTION")))]
unsafe extern "C" fn __wrap_open(path: *const c_char, flags: c_int, mode: c_int) -> c_int {
    /// AT_FDCWD: the path is relative to the current folder.
    const HERE: isize = -100;
    let arguments = [
        HERE as usize,
        path.expose_provenance(),
        flags as usize,
        mode as usize,
        0,
        0,
    ];
    // SAFETY: that's up to the caller, here and in the other functions.
    checked(unsafe { system(Call::Open, arguments) }) as c_int
}

#[unsafe(no_mangle)]
#[cfg_attr(sections, unsafe(link_section = env!("START_SECTION")))]
unsafe extern "C" fn __wrap_read(file: c_int, bytes: *mut c_void, count: usize) -> isize {
    // SAFETY: see above.
    checked(unsafe {
        system(
            Call::Read,
            [file as usize, bytes.expose_provenance(), count, 0, 0, 0],
        )
    })
}

#[unsafe(no_mangle)]
#[cfg_attr(sections, unsafe(link_section = env!("START_SECTION")))]
unsafe extern "C" fn __wrap_write(file: c_int, bytes: *const c_void, count: usize) -> isize {
    // SAFETY: see above.
    checked(unsafe {
        system(
            Call::Write,
            [file as usize, bytes.expose_provenance(), count, 0, 0, 0],
        )
    })
}

#[unsafe(no_mangle)]
#[cfg_attr(sections, unsafe(link_section = env!("START_SECTION")))]
unsafe extern "C" fn __wrap_mmap(
    at: *mut c_void,
    size: usize,
    protection: c_int,
    flags: c_int,
    file: c_int,
    offset: isize,
) -> *mut c_void {
    let at = at.expose_provenance();
    let (protection, flags) = (protection as usize, flags as usize);
    let arguments = [at, size, protection, flags, file as usize, offset as usize];
    // SAFETY: see above.
    let result = checked(unsafe { system(Call::Map, arguments) });
    ptr::with_exposed_provenance_mut(result as usize)
}

#[unsafe(no_mangle)]
#[cfg_attr(sections, unsafe(link_section = env!("START_SECTION")))]
unsafe extern "C" fn __wrap_munmap(at: *mut c_void, size: usize) -> c_int {
    // SAFETY: see above.
    checked(unsafe { system(Call::Unmap, [at.expose_provenance(), size, 0, 0, 0, 0]) }) as c_int
}

/// For the JIT's memory.
#[unsafe(no_mangle)]
#[cfg_attr(sections, unsafe(link_section = env!("START_SECTION")))]
unsafe extern "C" fn __wrap_madvise(at: *mut c_void, size: usize, advice: c_int) -> c_int {
    let arguments = [at.expose_provenance(), size, advice as usize, 0, 0, 0];
    // SAFETY: see above.
    checked(unsafe { system(Call::Advise, arguments) }) as c_int
}
