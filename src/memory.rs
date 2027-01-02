//! Turbofuck's memory where it starts in its own way, see `start`.
//!
//! It comes from a block that's part of turbofuck. Most programs need no more
//! than that, so the system's functions for memory aren't even looked up. The
//! first use of every page of the block takes about a microsecond. So memory that's
//! free again goes first, and what's small stays together: on a Mac a large part,
//! such as the tape, comes from the end of the block.
//!
//! Linux may provide 2 MB at once where a program first uses a page, and to clear
//! them takes as long as a short program. That needs 2 MB in one piece, so the block
//! is smaller there, and each large part is a piece of its own. The start of a tape
//! then mostly gets a page at a time.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::UnsafeCell;
use std::ptr;
use std::sync::atomic::{AtomicPtr, AtomicU64, AtomicUsize, Ordering};

/// On a Mac the default tape fits, and so does everything else most programs need.
/// With twice as much, turbofuck starts later.
const SIZE: usize = if LINUX { 1 << 20 } else { 12 << 20 };
/// Every part of the block is at least this large, and aligned to it.
const SMALLEST: usize = 16;
/// Larger parts aren't used again. They begin where a page does.
const LARGEST: usize = if LINUX { 1 << 17 } else { 1 << 20 };
const PAGE: usize = if LINUX { 1 << 12 } else { 1 << 14 };
const LINUX: bool = cfg!(target_os = "linux");
/// One for each power of two.
const LISTS: usize = LARGEST.ilog2() as usize + 1;

/// Hands out parts of one block of memory. What doesn't fit any more comes from
/// the system.
#[repr(C)]
pub struct Memory {
    /// The part in the middle of the block that nobody has: how much of the block
    /// comes before it, and in the upper half how much comes after it.
    used: AtomicU64,
    /// How much came before it at most. From there on, it's still full of zeros.
    touched: AtomicUsize,
    /// The parts that are free again, by size. Each begins with the address of
    /// the next one.
    free: [AtomicPtr<u8>; LISTS],
    block: Block,
}

#[repr(align(16))]
struct Block(UnsafeCell<[u8; SIZE]>);

// SAFETY: a thread only gets a part of the block that it has taken off `used` or
// a list, and only one at a time can do that.
unsafe impl Sync for Memory {}

/// How much of the block something gets. That's a power of two, so whatever
/// needs about as much can have it next.
fn size(layout: Layout) -> usize {
    let size = layout.size().max(SMALLEST);
    if size > LARGEST {
        size.next_multiple_of(SMALLEST)
    } else {
        size.next_power_of_two()
    }
}

/// Whether something is a piece of its own instead of a part of the block.
fn is_apart(layout: Layout) -> bool {
    LINUX && layout.size() > LARGEST && layout.align() <= PAGE
}

/// Pieces that come from the system, full of zeros.
#[cfg(target_os = "linux")]
mod piece {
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
        fn mremap(at: *mut c_void, size: usize, new: usize, flags: c_int, ...) -> *mut c_void;
        fn munmap(at: *mut c_void, size: usize) -> c_int;
    }

    /// A pointer as `GlobalAlloc` has it: MAP_FAILED is the last address.
    fn checked(piece: *mut c_void) -> *mut u8 {
        if piece.addr() == usize::MAX {
            ptr::null_mut()
        } else {
            piece.cast()
        }
    }

    pub fn new(size: usize) -> *mut u8 {
        // PROT_READ and PROT_WRITE, then MAP_PRIVATE and MAP_ANONYMOUS.
        // SAFETY: that changes no other memory.
        checked(unsafe { mmap(ptr::null_mut(), size, 1 | 2, 0x2 | 0x20, -1, 0) })
    }

    /// # Safety
    ///
    /// The piece has to be from here and has to have this size.
    pub unsafe fn resize(piece: *mut u8, size: usize, new: usize) -> *mut u8 {
        // MREMAP_MAYMOVE.
        // SAFETY: see above.
        checked(unsafe { mremap(piece.cast(), size, new, 1) })
    }

    /// # Safety
    ///
    /// The piece has to be from here and has to have this size, and nobody may use it
    /// any more.
    pub unsafe fn give_back(piece: *mut u8, size: usize) {
        // SAFETY: see above.
        unsafe { munmap(piece.cast(), size) };
    }
}

/// A Mac needs none.
#[cfg(not(target_os = "linux"))]
mod piece {
    pub fn new(_: usize) -> *mut u8 {
        unreachable!()
    }

    pub unsafe fn resize(_: *mut u8, _: usize, _: usize) -> *mut u8 {
        unreachable!()
    }

    pub unsafe fn give_back(_: *mut u8, _: usize) {
        unreachable!()
    }
}

impl Memory {
    pub const fn new() -> Self {
        Self {
            used: AtomicU64::new(0),
            touched: AtomicUsize::new(0),
            free: [const { AtomicPtr::new(ptr::null_mut()) }; LISTS],
            block: Block(UnsafeCell::new([0; SIZE])),
        }
    }

    fn start(&self) -> *mut u8 {
        self.block.0.get().cast()
    }

    /// Takes a part that nobody has. Returns nothing if there's no room for it.
    fn take(&self, layout: Layout) -> Option<*mut u8> {
        let (size, start) = (size(layout), self.start().addr());
        let mut used = self.used.load(Ordering::Relaxed);
        loop {
            let (before, after) = (used as u32 as usize, (used >> 32) as usize);
            let (part, now) = if size > LARGEST {
                let last = (start + SIZE - after).checked_sub(size)?;
                let part = (last & !(layout.align().max(PAGE) - 1)).checked_sub(start)?;
                (part, (before, SIZE - part))
            } else {
                let part = (start + before).next_multiple_of(layout.align()) - start;
                (part, (part + size, after))
            };
            if now.0 + now.1 > SIZE {
                return None;
            }
            let now = now.0 as u64 | (now.1 as u64) << 32;
            // Another thread may have been faster.
            let taken =
                self.used
                    .compare_exchange_weak(used, now, Ordering::Acquire, Ordering::Relaxed);
            match taken {
                // SAFETY: the part ends inside of the block.
                Ok(_) => return Some(unsafe { self.start().add(part) }),
                Err(now) => used = now,
            }
        }
    }

    /// Makes a part larger or smaller where it is, if nobody has what comes after
    /// it.
    fn resize(&self, part: *mut u8, from: usize, to: usize) -> bool {
        let part = part.addr() - self.start().addr();
        let used = self.used.load(Ordering::Relaxed);
        let (before, after) = (used as u32 as usize, (used >> 32) as usize);
        if before != part + from || to > LARGEST || part + to + after > SIZE {
            return false;
        }
        self.touched.fetch_max(before, Ordering::Relaxed);
        let now = used & !u64::from(u32::MAX) | (part + to) as u64;
        self.used
            .compare_exchange(used, now, Ordering::Release, Ordering::Relaxed)
            .is_ok()
    }

    fn list(&self, size: usize) -> Option<&AtomicPtr<u8>> {
        (size <= LARGEST).then(|| &self.free[size.ilog2() as usize])
    }

    /// A part that's free again. Its whole list is away for a moment, so another
    /// thread can't take the same part.
    fn reuse(&self, layout: Layout) -> Option<*mut u8> {
        if layout.align() > SMALLEST {
            return None;
        }
        let list = self.list(size(layout))?;
        // To look at it first would make Linux provide the same page twice: only
        // writing to one takes a page that nobody else has.
        let part = list.swap(ptr::null_mut(), Ordering::Acquire);
        if part.is_null() {
            return None;
        }
        // SAFETY: that's what `put_back` has written there, and now this thread
        // is the only one that knows of the part.
        let next = unsafe { part.cast::<*mut u8>().read() };
        // If another thread has begun a new list, nobody uses this one's rest.
        let _ = list.compare_exchange(ptr::null_mut(), next, Ordering::Release, Ordering::Relaxed);
        Some(part)
    }

    /// # Safety
    ///
    /// The part has to be one of the block, and nobody may use it any more.
    unsafe fn put_back(&self, part: *mut u8, layout: Layout) {
        let Some(list) = self.list(size(layout)) else {
            return;
        };
        let mut next = list.load(Ordering::Relaxed);
        loop {
            // SAFETY: every part has room for an address and is aligned for it.
            unsafe { part.cast::<*mut u8>().write(next) };
            match list.compare_exchange_weak(next, part, Ordering::Release, Ordering::Relaxed) {
                Ok(_) => return,
                Err(now) => next = now,
            }
        }
    }

    fn holds(&self, part: *mut u8) -> bool {
        let start = self.start().addr();
        (start..start + SIZE).contains(&part.addr())
    }
}

// Whoever needs memory calls a small function that the compiler adds, and that one
// calls these. It isn't in the section, so each start would need one more page for
// it. It can be inlined everywhere if it only makes a call, and if what it calls has
// a name that other crates can see.
//
// SAFETY: a part of the block is as large and as aligned as it has to be, and
// nobody else gets it until it's free. The system answers for the rest.
unsafe impl GlobalAlloc for Memory {
    #[inline(never)]
    #[cfg_attr(sections, unsafe(export_name = "turbofuck_alloc"))]
    #[cfg_attr(sections, unsafe(link_section = env!("START_SECTION")))]
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if is_apart(layout) {
            return piece::new(layout.size());
        }
        self.reuse(layout)
            .or_else(|| self.take(layout))
            .unwrap_or_else(|| unsafe { System.alloc(layout) })
    }

    #[inline(never)]
    #[cfg_attr(sections, unsafe(export_name = "turbofuck_alloc_zeroed"))]
    #[cfg_attr(sections, unsafe(link_section = env!("START_SECTION")))]
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        if is_apart(layout) {
            return piece::new(layout.size());
        }
        let Some(part) = self.take(layout) else {
            return unsafe { System.alloc_zeroed(layout) };
        };
        let before = part.addr() - self.start().addr();
        let touched = self.touched.load(Ordering::Relaxed);
        // SAFETY: that's the start of the part at most.
        unsafe { part.write_bytes(0, touched.saturating_sub(before).min(layout.size())) };
        part
    }

    #[inline(never)]
    #[cfg_attr(sections, unsafe(export_name = "turbofuck_dealloc"))]
    #[cfg_attr(sections, unsafe(link_section = env!("START_SECTION")))]
    unsafe fn dealloc(&self, part: *mut u8, layout: Layout) {
        unsafe {
            if is_apart(layout) {
                piece::give_back(part, layout.size());
            } else if self.holds(part) {
                self.put_back(part, layout);
            } else {
                System.dealloc(part, layout);
            }
        }
    }

    #[inline(never)]
    #[cfg_attr(sections, unsafe(export_name = "turbofuck_realloc"))]
    #[cfg_attr(sections, unsafe(link_section = env!("START_SECTION")))]
    unsafe fn realloc(&self, part: *mut u8, layout: Layout, new: usize) -> *mut u8 {
        unsafe {
            let after = Layout::from_size_align_unchecked(new, layout.align());
            match (is_apart(layout), is_apart(after)) {
                (true, true) => return piece::resize(part, layout.size(), new),
                (false, false) if !self.holds(part) => return System.realloc(part, layout, new),
                (false, false)
                    if size(after) == size(layout)
                        || self.resize(part, size(layout), size(after)) =>
                {
                    return part;
                }
                _ => {}
            }
            let other = self.alloc(after);
            if !other.is_null() {
                other.copy_from_nonoverlapping(part, new.min(layout.size()));
                self.dealloc(part, layout);
            }
            other
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layout(size: usize, align: usize) -> Layout {
        Layout::from_size_align(size, align).unwrap()
    }

    impl Memory {
        fn end(&self) -> *mut u8 {
            self.start().wrapping_add(SIZE)
        }
    }

    #[test]
    fn memory_that_is_free_again_goes_first() {
        static MEMORY: Memory = Memory::new();
        unsafe {
            let first = MEMORY.alloc(layout(100, 8));
            let second = MEMORY.alloc(layout(100, 8));
            assert_ne!(first, second);
            MEMORY.dealloc(first, layout(100, 8));
            MEMORY.dealloc(second, layout(100, 8));
            assert_eq!(MEMORY.alloc(layout(65, 1)), second);
            assert_eq!(MEMORY.alloc(layout(128, 16)), first);
            // It's no longer full of zeros, or not aligned enough.
            MEMORY.dealloc(first, layout(128, 16));
            assert_ne!(MEMORY.alloc_zeroed(layout(128, 8)), first);
            assert_eq!(MEMORY.alloc(layout(128, 4096)).align_offset(4096), 0);
            assert_eq!(MEMORY.alloc(layout(128, 8)), first);
        }
        let used = MEMORY.used.load(Ordering::Relaxed);
        for _ in 0..100 {
            unsafe {
                let part = MEMORY.alloc(layout(LARGEST, 8));
                assert!(MEMORY.holds(part));
                MEMORY.dealloc(part, layout(LARGEST, 8));
            }
        }
        assert_eq!(MEMORY.used.load(Ordering::Relaxed), used + LARGEST as u64);
    }

    #[test]
    fn small_parts_stay_together() {
        static MEMORY: Memory = Memory::new();
        unsafe {
            let first = MEMORY.alloc(layout(100, 1));
            let large = MEMORY.alloc_zeroed(layout(LARGEST + 1, 1));
            let second = MEMORY.alloc(layout(100, 1));
            assert_eq!(second, first.add(128));
            assert_eq!(large.align_offset(PAGE), 0);
            let other = MEMORY.alloc_zeroed(layout(LARGEST + 1, 1));
            if !LINUX {
                assert!(other.add(LARGEST + 1) <= large && large.add(LARGEST + 1) <= MEMORY.end());
            }
        }
    }

    #[test]
    fn the_last_part_can_grow_and_shrink_where_it_is() {
        static MEMORY: Memory = Memory::new();
        unsafe {
            let first = MEMORY.alloc_zeroed(layout(1 << 15, 1));
            first.write_bytes(1, 1 << 15);
            assert_eq!(MEMORY.realloc(first, layout(1 << 15, 1), 100), first);
            // What it gave back isn't full of zeros, but what comes next is.
            let second = MEMORY.alloc_zeroed(layout(1 << 16, 1));
            assert_eq!(second, first.add(128));
            assert!((0..1 << 16).all(|i| *second.add(i) == 0));
            assert_eq!(MEMORY.realloc(second, layout(1 << 16, 1), 1 << 17), second);
            // Now it isn't the last one any more.
            let third = MEMORY.alloc(layout(100, 1));
            assert_eq!(third, second.add(1 << 17));
            assert_ne!(MEMORY.realloc(second, layout(1 << 17, 1), 100), second);
            assert_eq!(MEMORY.realloc(first, layout(100, 1), 1000).read(), 1);
        }
    }

    #[test]
    fn what_does_not_fit_comes_from_the_system() {
        static MEMORY: Memory = Memory::new();
        unsafe {
            let most = layout(LARGEST, 8);
            for _ in 1..SIZE / LARGEST {
                assert!(MEMORY.holds(MEMORY.alloc(most)));
            }
            let small = MEMORY.alloc(layout(1, 1));
            assert!(MEMORY.holds(small) && MEMORY.holds(MEMORY.alloc(layout(1, 1))));
            let other = MEMORY.realloc(small, layout(1, 1), LARGEST);
            assert!(!MEMORY.holds(other));
            MEMORY.dealloc(other, layout(LARGEST, 1));
            let zeros = MEMORY.alloc_zeroed(most);
            assert!(!MEMORY.holds(zeros));
            MEMORY.dealloc(zeros, most);
        }
    }

    #[test]
    fn a_large_part_keeps_its_content_when_it_changes_its_size() {
        static MEMORY: Memory = Memory::new();
        let sizes = [LARGEST + 1, 3 * LARGEST, LARGEST + 1, 100, 2 * LARGEST];
        let value = |at: usize| (at * 7 + at / 251) as u8;
        unsafe {
            let mut size = 1000;
            let mut part = MEMORY.alloc(layout(size, 8));
            (0..size).for_each(|at| part.add(at).write(value(at)));
            for new in sizes {
                part = MEMORY.realloc(part, layout(size, 8), new);
                assert_eq!(part.align_offset(8), 0);
                assert!((0..size.min(new)).all(|at| *part.add(at) == value(at)));
                (0..new).for_each(|at| part.add(at).write(value(at)));
                size = new;
            }
            MEMORY.dealloc(part, layout(size, 8));
            let zeros = MEMORY.alloc_zeroed(layout(size, 8));
            assert!((0..size).all(|at| *zeros.add(at) == 0));
            MEMORY.dealloc(zeros, layout(size, 8));
        }
    }

    /// Several threads fill their parts with numbers of their own, and find them
    /// again later.
    #[test]
    fn no_two_have_the_same_memory() {
        static MEMORY: Memory = Memory::new();
        let work = |thread: u32| {
            let mut random = thread + 1;
            let mut next = |below: u32| {
                random = random.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                (random >> 8) % below
            };
            let mut parts: Vec<(*mut u8, Layout, u8)> = Vec::new();
            let holds = |(part, layout, value): (*mut u8, Layout, u8), size: usize| {
                assert_eq!(part.align_offset(layout.align()), 0);
                (0..size).all(|at| unsafe { *part.add(at) } == value)
            };
            for round in 0..200_000_u32 {
                let most = 2 << next(12);
                let size = 1 + next(most) as usize;
                let value = (round % 63 * 4 + thread) as u8;
                if parts.len() < 100 && next(2) == 0 {
                    let layout = layout(size, 1 << next(7));
                    let part = if next(4) == 0 {
                        let part = unsafe { MEMORY.alloc_zeroed(layout) };
                        assert!(holds((part, layout, 0), size));
                        part
                    } else {
                        unsafe { MEMORY.alloc(layout) }
                    };
                    unsafe { part.write_bytes(value, size) };
                    parts.push((part, layout, value));
                } else if !parts.is_empty() {
                    let at = next(parts.len() as u32) as usize;
                    let (part, old, before) = parts.swap_remove(at);
                    assert!(holds((part, old, before), old.size()));
                    if next(3) == 0 {
                        let new = layout(size, old.align());
                        let part = unsafe { MEMORY.realloc(part, old, size) };
                        assert!(holds((part, new, before), size.min(old.size())));
                        unsafe { part.write_bytes(value, size) };
                        parts.push((part, new, value));
                    } else {
                        unsafe { MEMORY.dealloc(part, old) };
                    }
                }
            }
        };
        std::thread::scope(|scope| {
            for thread in 0..4 {
                scope.spawn(move || work(thread));
            }
        });
    }
}
