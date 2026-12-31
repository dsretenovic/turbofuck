//! Memory for machine code, which can be written or run, but not both at the
//! same time.

use std::ffi::{c_int, c_void};
use std::sync::atomic::AtomicPtr;
use std::sync::atomic::Ordering::{Acquire, Release};
use std::{ptr, slice};

unsafe extern "C" {
    fn mmap(
        at: *mut c_void,
        size: usize,
        protection: c_int,
        flags: c_int,
        file: c_int,
        offset: i64,
    ) -> *mut c_void;
    fn munmap(at: *mut c_void, size: usize) -> c_int;
}

const READ: c_int = 1;
const WRITE: c_int = 2;
const RUN: c_int = 4;
const PRIVATE: c_int = 2;

/// The block of a program that has ended, for the next one. To give it back takes
/// the system longer than many programs run, and most often it's the last one.
#[cfg_attr(apple_silicon, unsafe(link_section = "__DATA,__common,zerofill"))]
static LEFT: AtomicPtr<u8> = AtomicPtr::new(ptr::null_mut());

/// One block that fills up from start to end.
pub struct Memory {
    start: *mut u8,
    used: usize,
}

impl Memory {
    /// The system only provides the part that's used.
    const SIZE: usize = 32 << 20;

    pub fn new() -> Option<Self> {
        let start = LEFT.swap(ptr::null_mut(), Acquire);
        if !start.is_null() {
            return Some(Self { start, used: 0 });
        }
        // SAFETY: this asks for new memory and changes no other.
        let start = unsafe {
            mmap(
                ptr::null_mut(),
                Self::SIZE,
                system::PROTECTION,
                PRIVATE | system::FLAGS,
                -1,
                0,
            )
        };
        // Construct the owner only after mmap succeeds. Dropping one for a
        // failed mapping would leave MAP_FAILED in LEFT for the next program.
        if start.addr() == usize::MAX {
            return None;
        }
        Some(Self {
            start: start.cast(),
            used: 0,
        })
    }

    /// Where the next code will be.
    pub fn next(&self) -> usize {
        self.start.addr() + self.used
    }

    /// Replaces an instruction after the draft has returned to the engine.
    /// If it can't be made executable again, the draft must be abandoned.
    pub fn replace(&mut self, address: usize, instruction: u32) -> bool {
        let place = self.start.with_addr(address);
        let size = system::alignment();
        let page = place.map_addr(|at| at & !(size - 1));
        // SAFETY: this instruction is in the draft and none of it is running.
        unsafe {
            if !system::allow(page, size, WRITE) {
                return false;
            }
            place.cast::<u32>().write(instruction);
            if !system::allow(page, size, RUN) {
                return false;
            }
            system::renew(place, size_of::<u32>());
        }
        true
    }

    /// Adds code and returns where it is. The function writes it into the room
    /// that's left, and returns how many instructions there are, or nothing if
    /// there's no code after all.
    pub fn add<T>(
        &mut self,
        write: impl FnOnce(&mut [u32]) -> Option<(usize, T)>,
    ) -> Option<(usize, T)> {
        let left = Self::SIZE - self.used;
        if left == 0 {
            return None;
        }
        let room = left / size_of::<u32>();
        // SAFETY: nobody else knows of this room. A call from machine code
        // can compile another loop here. Keep its return address executable
        // even if the system refuses permission for the new code.
        unsafe {
            let place = self.start.add(self.used);
            if !system::allow(place, left, WRITE) {
                return None;
            }
            let written = write(slice::from_raw_parts_mut(place.cast(), room));
            let size = written
                .as_ref()
                .map_or(0, |(count, _)| count * size_of::<u32>());
            // On macOS restore execution on this thread even if writing failed.
            if !system::allow(place, size, RUN) {
                return None;
            }
            let (_, result) = written?;
            system::renew(place, size);
            self.used = (self.used + size)
                .next_multiple_of(system::alignment())
                .min(Self::SIZE);
            Some((place.addr(), result))
        }
    }
}

impl Drop for Memory {
    fn drop(&mut self) {
        // Nothing runs in it any more.
        let other = LEFT.swap(self.start, Release);
        if !other.is_null() {
            // SAFETY: that was the only pointer to it.
            unsafe { munmap(other.cast(), Self::SIZE) };
        }
    }
}

#[cfg(target_os = "macos")]
mod system {
    use super::{READ, RUN, WRITE, c_int, c_void};

    unsafe extern "C" {
        fn pthread_jit_write_protect_np(protected: c_int);
        fn sys_icache_invalidate(start: *mut c_void, size: usize);
    }

    pub const PROTECTION: c_int = READ | WRITE | RUN;
    /// `MAP_ANON` and `MAP_JIT`.
    pub const FLAGS: c_int = 0x1000 | 0x800;

    /// Each piece starts on a new cache line.
    pub const fn alignment() -> usize {
        64
    }

    /// Lets this thread either write the code or run it.
    pub unsafe fn allow(_: *mut u8, _: usize, what: c_int) -> bool {
        unsafe { pthread_jit_write_protect_np(c_int::from(what == RUN)) }
        true
    }

    /// Makes the processor read this code again.
    pub unsafe fn renew(start: *mut u8, size: usize) {
        unsafe { sys_icache_invalidate(start.cast(), size) }
    }
}

#[cfg(target_os = "linux")]
mod system {
    use std::arch::asm;

    use super::{READ, WRITE, c_int, c_void};

    unsafe extern "C" {
        fn getpagesize() -> c_int;
        fn mprotect(at: *mut c_void, size: usize, protection: c_int) -> c_int;
    }

    pub const PROTECTION: c_int = READ | WRITE;
    /// `MAP_ANONYMOUS`
    pub const FLAGS: c_int = 0x20;

    /// Linux changes permissions for whole pages. Start every addition on
    /// its own page so previously emitted code remains executable.
    pub fn alignment() -> usize {
        // SAFETY: getpagesize takes no arguments and always succeeds.
        unsafe { getpagesize() as usize }
    }

    #[cfg(test)]
    thread_local! {
        static UNTIL_DENIED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    }

    pub unsafe fn allow(start: *mut u8, size: usize, what: c_int) -> bool {
        #[cfg(test)]
        if let n @ 1.. = UNTIL_DENIED.get() {
            UNTIL_DENIED.set(n - 1);
            if n == 1 {
                return false;
            }
        }
        unsafe { mprotect(start.cast(), size, READ | what) == 0 }
    }

    #[test]
    fn denied_permissions_preserve_the_tape_and_pending_io() {
        use crate::machine::{Settings, run};
        use crate::program::Program;

        let mut program = Program::parse(b",[.>+++[->+<]<,]>>.").unwrap();
        let input = vec![b'A'; 160_001];
        // Deny writing or running the draft, its link, the patched
        // instruction, then the optimized loop called from the draft.
        for n in 1..=8 {
            UNTIL_DENIED.set(n);
            let mut output = Vec::new();
            run(
                &mut program,
                &Settings::default(),
                &mut &input[..],
                &mut output,
            )
            .unwrap();
            assert_eq!(UNTIL_DENIED.get(), 0);
            assert_eq!(output.pop(), Some(3));
            assert_eq!(output, input);
        }
    }

    /// Makes the processor read this code again.
    pub unsafe fn renew(start: *mut u8, size: usize) {
        // SAFETY: these instructions only write what's in the caches back to
        // memory and forget it.
        unsafe {
            let sizes: usize;
            asm!("mrs {}, ctr_el0", out(reg) sizes);
            let end = start.addr() + size;
            let line = 4 << (sizes >> 16 & 15);
            for at in (start.addr() & !(line - 1)..end).step_by(line) {
                asm!("dc cvau, {}", in(reg) at);
            }
            asm!("dsb ish");
            let line = 4 << (sizes & 15);
            for at in (start.addr() & !(line - 1)..end).step_by(line) {
                asm!("ic ivau, {}", in(reg) at);
            }
            asm!("dsb ish", "isb");
        }
    }
}
