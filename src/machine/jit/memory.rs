//! Memory for machine code.

use std::sync::atomic::AtomicPtr;
use std::sync::atomic::Ordering::{Acquire, Release};
use std::{ptr, slice};

use super::assembler::{Patch, Unit};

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
    /// Each piece of code starts on a new cache line.
    pub const ALIGNMENT: usize = 64;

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
            system::write(|| place.cast::<Patch>().write_unaligned(patch));
            system::renew(place, size_of::<Patch>());
        }
    }

    /// Adds code and returns where it is. The function writes it into the room
    /// that's left, at least a cache line, and returns how much it is, or nothing
    /// if there's no code after all.
    pub fn add<T>(
        &mut self,
        write: impl FnOnce(&mut [Unit]) -> Option<(usize, T)>,
    ) -> Option<(usize, T)> {
        #[cfg(test)]
        if tests::is_full() {
            return None;
        }
        let left = (Self::SIZE - self.used) / size_of::<Unit>();
        if left == 0 {
            return None;
        }
        // SAFETY: all of this is in the block, and nobody else knows of it yet.
        unsafe {
            let place = self.start.add(self.used);
            let room = slice::from_raw_parts_mut(place.cast(), left);
            let (count, result) = system::write(|| write(room))?;
            let size = count * size_of::<Unit>();
            system::renew(place, size);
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

/// On macOS and Linux, memory can be both written and run if it's asked for like
/// that. With Apple silicon each thread has to choose one of them for all of it.
#[cfg(unix)]
mod system {
    use std::ffi::{c_int, c_void};
    use std::ptr;

    #[cfg(target_os = "linux")]
    pub(super) use super::super::assembler::renew;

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
        #[cfg(target_os = "linux")]
        fn madvise(at: *mut c_void, size: usize, advice: c_int) -> c_int;
        #[cfg(target_os = "macos")]
        fn sys_icache_invalidate(start: *mut c_void, size: usize);
        #[cfg(apple_silicon)]
        fn pthread_jit_write_protect_np(protected: c_int);
    }

    /// Asks for a new block.
    pub fn reserve(size: usize) -> Option<*mut u8> {
        // PROT_READ, PROT_WRITE and PROT_EXEC.
        let protection = 1 | 2 | 4;
        // MAP_PRIVATE, MAP_ANON and MAP_JIT, or MAP_PRIVATE and MAP_ANONYMOUS.
        let flags = if cfg!(target_os = "macos") {
            0x2 | 0x1000 | 0x800
        } else {
            0x2 | 0x20
        };
        // SAFETY: that changes no other memory.
        let start = unsafe { mmap(ptr::null_mut(), size, protection, flags, -1, 0) };
        // MAP_FAILED is the last address.
        if start.addr() == usize::MAX {
            return None;
        }
        // MADV_NOHUGEPAGE: otherwise Linux can provide 2 MB for the first piece of
        // code, and clearing them takes longer than many programs run.
        // SAFETY: that's the block.
        #[cfg(target_os = "linux")]
        unsafe {
            madvise(start, size, 15);
        }
        Some(start.cast())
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

    /// Lets a function write to a block. It may not run any code there.
    pub fn write<T>(write: impl FnOnce() -> T) -> T {
        // SAFETY: this thread only runs code again after that.
        #[cfg(apple_silicon)]
        unsafe {
            pthread_jit_write_protect_np(0);
        }
        let result = write();
        // SAFETY: nobody writes any more.
        #[cfg(apple_silicon)]
        unsafe {
            pthread_jit_write_protect_np(1);
        }
        result
    }

    /// Makes the processor read this code again.
    ///
    /// # Safety
    ///
    /// It has to be in a block.
    #[cfg(target_os = "macos")]
    pub unsafe fn renew(start: *mut u8, size: usize) {
        // SAFETY: that only makes the processor forget what's in its caches.
        unsafe { sys_icache_invalidate(start.cast(), size) }
    }
}

#[cfg(windows)]
mod system {
    use std::ffi::c_void;
    use std::ptr;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn VirtualAlloc(at: *mut c_void, size: usize, kind: u32, protection: u32) -> *mut c_void;
        fn VirtualFree(start: *mut c_void, size: usize, kind: u32) -> i32;
        fn FlushInstructionCache(process: *mut c_void, start: *const c_void, size: usize) -> i32;
    }

    /// Asks for a new block.
    pub fn reserve(size: usize) -> Option<*mut u8> {
        // MEM_COMMIT and MEM_RESERVE, then PAGE_EXECUTE_READWRITE.
        // SAFETY: that changes no other memory.
        let start = unsafe { VirtualAlloc(ptr::null_mut(), size, 0x1000 | 0x2000, 0x40) };
        (!start.is_null()).then_some(start.cast())
    }

    /// Gives a block back.
    ///
    /// # Safety
    ///
    /// It has to be from [`reserve`], and nobody may use it any more.
    pub unsafe fn release(start: *mut u8, _: usize) {
        // MEM_RELEASE, which is for the whole block.
        // SAFETY: see above.
        unsafe { VirtualFree(start.cast(), 0, 0x8000) };
    }

    /// Lets a function write to a block.
    pub fn write<T>(write: impl FnOnce() -> T) -> T {
        write()
    }

    /// Makes the processor read this code again.
    ///
    /// # Safety
    ///
    /// It has to be in a block.
    pub unsafe fn renew(start: *mut u8, size: usize) {
        // The last address stands for this process.
        let process = ptr::without_provenance_mut(usize::MAX);
        // SAFETY: that only makes the processor forget what it has read.
        unsafe { FlushInstructionCache(process, start.cast(), size) };
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use super::Memory;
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
    fn nobody_writes_into_full_memory() {
        let mut memory = Memory::new().unwrap();
        // That leaves less than a line.
        assert!(memory.add(|room| Some((room.len() - 1, ()))).is_some());
        assert!(memory.add(|_| Some((0, ()))).is_none());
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
