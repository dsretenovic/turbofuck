//! Memory for machine code, which can be written or run, but not both at the
//! same time.

use std::sync::atomic::AtomicPtr;
use std::sync::atomic::Ordering::{Acquire, Release};
use std::{ptr, slice};

use super::assembler::{Patch, Unit, renew};

/// The block of a program that has ended, for the next one. To give it back takes
/// the system longer than many programs run, and most often it's the last one.
#[cfg_attr(apple_silicon, unsafe(link_section = "__DATA,__common,zerofill"))]
static LEFT: AtomicPtr<u8> = AtomicPtr::new(ptr::null_mut());

/// One block that fills up from start to end.
pub struct Memory {
    start: *mut u8,
    used: usize,
}

/// What can be done with a part of it, besides reading.
#[derive(Clone, Copy, Eq, PartialEq)]
enum Use {
    Write,
    Run,
}

impl Memory {
    /// The system only provides the part that's used.
    const SIZE: usize = 32 << 20;

    pub fn new() -> Option<Self> {
        let left = LEFT.swap(ptr::null_mut(), Acquire);
        // There's no owner before there's a block, because dropping one leaves its
        // block to the next program.
        let start = if left.is_null() {
            system::reserve(Self::SIZE)?
        } else {
            left
        };
        Some(Self { start, used: 0 })
    }

    /// Where the next code will be.
    pub fn next(&self) -> usize {
        self.start.addr() + self.used
    }

    /// A place in the code that's here already, with room for a patch.
    fn place(&self, address: usize) -> *mut u8 {
        assert!(address >= self.start.addr() && address + size_of::<Patch>() <= self.next());
        self.start.with_addr(address)
    }

    /// The code at this address, as much as a jump takes.
    pub fn read(&self, address: usize) -> Patch {
        // SAFETY: that's in the part with code, which can always be read.
        unsafe { self.place(address).cast::<Patch>().read_unaligned() }
    }

    /// Replaces some code after a draft has returned to the engine. If it can't be
    /// made executable again, the draft must be abandoned.
    pub fn replace(&mut self, address: usize, patch: Patch) -> bool {
        let place = self.place(address);
        let pages = system::alignment();
        let first = address & !(pages - 1);
        let size = (address + size_of::<Patch>()).next_multiple_of(pages) - first;
        // SAFETY: these pages are in the block, and none of their code is running.
        unsafe {
            if !system::allow(place.with_addr(first), size, Use::Write) {
                return false;
            }
            place.cast::<Patch>().write_unaligned(patch);
            if !system::allow(place.with_addr(first), size, Use::Run) {
                return false;
            }
            renew(place, size_of::<Patch>());
        }
        true
    }

    /// Adds code and returns where it is. The function writes it into the room
    /// that's left, and returns how much it is, or nothing if there's no code
    /// after all.
    pub fn add<T>(
        &mut self,
        write: impl FnOnce(&mut [Unit]) -> Option<(usize, T)>,
    ) -> Option<(usize, T)> {
        let left = Self::SIZE - self.used;
        if left == 0 {
            return None;
        }
        // SAFETY: nobody else knows of this room. A call from machine code
        // can compile another loop here. Keep its return address executable
        // even if the system refuses permission for the new code.
        unsafe {
            let place = self.start.add(self.used);
            if !system::allow(place, left, Use::Write) {
                return None;
            }
            let room = slice::from_raw_parts_mut(place.cast(), left / size_of::<Unit>());
            let written = write(room);
            let count = written.as_ref().map_or(0, |&(count, _)| count);
            let size = count * size_of::<Unit>();
            // On macOS restore execution on this thread even if writing failed.
            if !system::allow(place, size, Use::Run) {
                return None;
            }
            let (_, result) = written?;
            renew(place, size);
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
            unsafe { system::release(other, Self::SIZE) };
        }
    }
}

/// What the system has to do. On Apple silicon, each thread can either write all
/// of the code or run it. Elsewhere that's up to each page.
mod system {
    use std::ffi::{c_int, c_void};
    use std::ptr;

    use super::Use;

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
        #[cfg(apple_silicon)]
        fn pthread_jit_write_protect_np(protected: c_int);
        #[cfg(not(apple_silicon))]
        fn mprotect(at: *mut c_void, size: usize, protection: c_int) -> c_int;
        #[cfg(not(apple_silicon))]
        fn getpagesize() -> c_int;
    }

    const READ: c_int = 1;
    const WRITE: c_int = 2;
    const RUN: c_int = 4;

    /// Asks for a new block, which can be written.
    pub fn reserve(size: usize) -> Option<*mut u8> {
        // MAP_PRIVATE, MAP_ANON and MAP_JIT, or MAP_PRIVATE and MAP_ANONYMOUS.
        let (protection, flags) = if cfg!(apple_silicon) {
            (READ | WRITE | RUN, 0x2 | 0x1000 | 0x800)
        } else {
            (READ | WRITE, 0x2 | 0x20)
        };
        // SAFETY: that changes no other memory.
        let start = unsafe { mmap(ptr::null_mut(), size, protection, flags, -1, 0) };
        // MAP_FAILED is the last address.
        (start.addr() != usize::MAX).then_some(start.cast())
    }

    /// Gives a block back.
    ///
    /// # Safety
    ///
    /// It has to be from [`reserve`], and nobody may use it any more.
    pub unsafe fn release(start: *mut u8, size: usize) {
        // SAFETY: see above.
        unsafe { munmap(start.cast(), size) };
    }

    /// Each piece of code starts at a multiple of this: on a new cache line, or on
    /// a page of its own, so that the code before it can still run.
    pub fn alignment() -> usize {
        #[cfg(apple_silicon)]
        return 64;
        #[cfg(not(apple_silicon))]
        // SAFETY: it takes no arguments and always succeeds.
        return unsafe { getpagesize() as usize };
    }

    /// Lets a piece of a block be written or run. Returns whether the system
    /// agrees.
    ///
    /// # Safety
    ///
    /// Nobody may need it for anything else from now on.
    pub unsafe fn allow(start: *mut u8, size: usize, what: Use) -> bool {
        #[cfg(apple_silicon)]
        {
            let _ = (start, size);
            // SAFETY: there's nothing else that this could change.
            unsafe { pthread_jit_write_protect_np(c_int::from(what == Use::Run)) }
            true
        }
        #[cfg(not(apple_silicon))]
        {
            #[cfg(test)]
            if let n @ 1.. = tests::UNTIL_DENIED.get() {
                tests::UNTIL_DENIED.set(n - 1);
                if n == 1 {
                    return false;
                }
            }
            let what = if what == Use::Run { RUN } else { WRITE };
            // SAFETY: see above.
            unsafe { mprotect(start.cast(), size, READ | what) == 0 }
        }
    }

    #[cfg(all(test, not(apple_silicon)))]
    mod tests {
        use std::cell::Cell;

        use crate::machine::{Settings, run};
        use crate::program::Program;

        thread_local! {
            pub static UNTIL_DENIED: Cell<usize> = const { Cell::new(0) };
        }

        #[test]
        fn denied_permissions_preserve_the_tape_and_pending_io() {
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
    }
}
