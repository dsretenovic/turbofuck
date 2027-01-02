//! Memory for machine code. Nothing in it can be written and run at the same time.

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
    /// Where the code runs. To write it, see [`system::write`].
    start: *mut u8,
    used: usize,
}

impl Memory {
    /// The system only provides the part that's used.
    const SIZE: usize = 32 << 20;
    /// Each piece of code starts on a new cache line.
    const ALIGNMENT: usize = 64;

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

    /// Replaces some code that isn't running.
    pub fn replace(&mut self, address: usize, patch: Patch) {
        let place = self.place(address);
        // SAFETY: there's code at this place, so there's memory.
        unsafe {
            system::write(place, |place| {
                place.cast::<Patch>().write_unaligned(patch);
            });
            renew(place, size_of::<Patch>());
        }
    }

    /// Adds code and returns where it is. The function writes it into the room
    /// that's left, and returns how much it is, or nothing if there's no code
    /// after all.
    pub fn add<T>(
        &mut self,
        write: impl FnOnce(&mut [Unit]) -> Option<(usize, T)>,
    ) -> Option<(usize, T)> {
        #[cfg(test)]
        if tests::is_full() {
            return None;
        }
        let left = (Self::SIZE - self.used) / size_of::<Unit>();
        // SAFETY: all of this is in the block, and nobody else knows of it yet.
        unsafe {
            let place = self.start.add(self.used);
            let (count, result) = system::write(place, |place| {
                write(slice::from_raw_parts_mut(place.cast(), left))
            })?;
            let size = count * size_of::<Unit>();
            renew(place, size);
            self.used = (self.used + size)
                .next_multiple_of(Self::ALIGNMENT)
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

/// On a Mac, memory for a JIT can be both written and run. With Apple silicon each
/// thread has to choose one of them for all of it.
#[cfg(target_os = "macos")]
mod system {
    use std::ffi::{c_int, c_void};
    use std::ptr;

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
    }

    /// Asks for a new block.
    pub fn reserve(size: usize) -> Option<*mut u8> {
        // PROT_READ, PROT_WRITE and PROT_EXEC.
        let protection = 1 | 2 | 4;
        // MAP_PRIVATE, MAP_ANON and MAP_JIT.
        let flags = 0x2 | 0x1000 | 0x800;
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

    /// Lets a function write code that runs at this place. It may not run any.
    ///
    /// # Safety
    ///
    /// The place has to be in a block.
    pub unsafe fn write<T>(place: *mut u8, write: impl FnOnce(*mut u8) -> T) -> T {
        // SAFETY: this thread only runs code again after that.
        #[cfg(apple_silicon)]
        unsafe {
            pthread_jit_write_protect_np(0);
        }
        let result = write(place);
        // SAFETY: nobody writes any more.
        #[cfg(apple_silicon)]
        unsafe {
            pthread_jit_write_protect_np(1);
        }
        result
    }
}

/// On Linux, a block has the same memory twice: code is written in the first half
/// and runs in the second one. So nothing has to change while a program runs, and
/// that takes far less time than to change what can be done with a page.
#[cfg(target_os = "linux")]
mod system {
    use std::ffi::{c_int, c_long, c_uint, c_void};
    use std::ptr;

    use super::Memory;

    unsafe extern "C" {
        fn syscall(number: c_long, ...) -> c_long;
        fn ftruncate(file: c_int, size: i64) -> c_int;
        fn close(file: c_int) -> c_int;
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

    /// `memfd_create`, which makes a file that's only in memory. Older versions of
    /// the C library don't have a function for it.
    const CREATE: c_long = if cfg!(target_arch = "x86_64") {
        319
    } else {
        279
    };
    const READ: c_int = 1;
    const WRITE: c_int = 2;
    const RUN: c_int = 4;
    const SHARED: c_int = 1;
    const FIXED: c_int = 0x10;

    /// Asks for a new block, and returns its second half.
    pub fn reserve(size: usize) -> Option<*mut u8> {
        // SAFETY: this changes no other memory. The second call of mmap replaces
        // what the first one has just provided, and that isn't used before.
        unsafe {
            // MFD_CLOEXEC
            let file = syscall(CREATE, c"turbofuck".as_ptr(), 1 as c_uint) as c_int;
            if file < 0 {
                return None;
            }
            let map = |at, size, protection, flags| {
                let start = mmap(at, size, protection, SHARED | flags, file, 0);
                // MAP_FAILED is the last address.
                (start.addr() != usize::MAX).then_some(start)
            };
            let code = (ftruncate(file, size as i64) == 0)
                .then(|| map(ptr::null_mut(), 2 * size, READ | WRITE, 0))
                .flatten()
                .and_then(|start| {
                    let code = map(start.byte_add(size), size, READ | RUN, FIXED);
                    if code.is_none() {
                        munmap(start, 2 * size);
                    }
                    code
                });
            // Its memory stays for as long as it's mapped.
            close(file);
            code.map(|code| code.cast())
        }
    }

    /// Gives a block back.
    ///
    /// # Safety
    ///
    /// It has to be from [`reserve`], and nobody may use it any more.
    pub unsafe fn release(code: *mut u8, size: usize) {
        // SAFETY: see above.
        unsafe { munmap(code.sub(size).cast(), 2 * size) };
    }

    /// Lets a function write code that runs at this place.
    ///
    /// # Safety
    ///
    /// The place has to be in a block.
    pub unsafe fn write<T>(place: *mut u8, write: impl FnOnce(*mut u8) -> T) -> T {
        // SAFETY: that's the same place in the first half.
        write(unsafe { place.sub(Memory::SIZE) })
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use crate::machine::{Settings, run};
    use crate::program::Program;

    thread_local! {
        static UNTIL_FULL: Cell<usize> = const { Cell::new(0) };
    }

    /// Whether the memory should seem to be full.
    pub fn is_full() -> bool {
        let n = UNTIL_FULL.get();
        UNTIL_FULL.set(n.saturating_sub(1));
        n == 1
    }

    #[test]
    fn full_memory_preserves_the_tape_and_pending_io() {
        let mut program = Program::parse(b",[.>+++[->+<]<,]>>.").unwrap();
        let input = vec![b'A'; 160_001];
        // There's no room for the draft, for the optimized loop, or for the jump
        // that leads to it.
        for n in 1..=3 {
            UNTIL_FULL.set(n);
            let mut output = Vec::new();
            run(
                &mut program,
                &Settings::default(),
                &mut &input[..],
                &mut output,
            )
            .unwrap();
            assert_eq!(UNTIL_FULL.get(), 0);
            assert_eq!(output.pop(), Some(3));
            assert_eq!(output, input);
        }
    }
}
