//! Searches that look at many bytes at once.

use super::{far, near};
#[cfg(jit)]
use crate::machine::jit::native;

/// Looks at many bytes at a time, if the stride isn't too long.
#[inline]
pub(crate) unsafe fn far_bytes(
    cells: *const u8,
    len: usize,
    at: usize,
    by: isize,
    wanted: u8,
) -> usize {
    macro_rules! strides {
        ($($stride:literal)*) => {
            match (by.unsigned_abs(), by < 0) {
                (1, false) => every::<false>(cells, len, at, wanted),
                (1, true) => every::<true>(cells, len, at, wanted),
                $(($stride, false) => some::<$stride, false>(cells, len, at, wanted),)*
                $(($stride, true) => some::<$stride, true>(cells, len, at, wanted),)*
                _ => far(cells, len, at, by, wanted),
            }
        };
    }
    unsafe { strides!(2 3 4 5 6 7 9) }
}

/// Looks at every byte. That's what most searches do, so it's next to the code
/// that writes drafts.
#[inline(never)]
#[cfg_attr(apple_silicon, unsafe(link_section = "__TEXT,__draft,regular,pure_instructions"))]
unsafe fn every<const LEFTWARD: bool>(
    cells: *const u8,
    len: usize,
    at: usize,
    wanted: u8,
) -> usize {
    unsafe { find::<1, LEFTWARD>(cells, len, at, wanted) }
}

/// Looks at every `STRIDE`-th byte.
#[inline(never)]
unsafe fn some<const STRIDE: usize, const LEFTWARD: bool>(
    cells: *const u8,
    len: usize,
    at: usize,
    wanted: u8,
) -> usize {
    unsafe { find::<STRIDE, LEFTWARD>(cells, len, at, wanted) }
}

#[inline(always)]
unsafe fn find<const STRIDE: usize, const LEFTWARD: bool>(
    cells: *const u8,
    len: usize,
    at: usize,
    wanted: u8,
) -> usize {
    // The cell after the last turn has to be on the tape as well.
    let (room, by) = if LEFTWARD {
        (at, -(STRIDE as isize))
    } else {
        (len - 1 - at, STRIDE as isize)
    };
    let turns = room / Turn::<STRIDE>::SIZE;
    // SAFETY: that's how many turns are on the tape.
    unsafe {
        match Turn::<STRIDE>::find::<LEFTWARD, false>(cells.add(at), wanted, turns) {
            Ok(found) => found.offset_from_unsigned(cells),
            Err(next) => near(cells, len, next.offset_from_unsigned(cells), by, wanted),
        }
    }
}

/// The function that goes on to the next 0 by this many bytes at a time, if that's
/// faster than to look at one after the other.
#[cfg(jit)]
pub(crate) fn find_0(by: i32) -> Option<Find0> {
    macro_rules! strides {
        ($($stride:literal)*) => {
            match (by.unsigned_abs(), by < 0) {
                $(($stride, false) => Some(next_0::<$stride, false>),)*
                $(($stride, true) => Some(next_0::<$stride, true>),)*
                _ => None,
            }
        };
    }
    strides!(1 2 3 4 5 6 7)
}

/// Gets the address of the first byte to look at and returns the one of the 0. That
/// has to be there, with another 63 bytes after it.
#[cfg(jit)]
type Find0 = native!(unsafe fn(*const u8) -> *const u8);

#[cfg(jit)]
native! {
    unsafe fn next_0<const STRIDE: usize, const LEFTWARD: bool>(at: *const u8) -> *const u8 {
        // SAFETY: the search ends at the 0.
        let (Ok(at) | Err(at)) = unsafe { Turn::<STRIDE>::find::<LEFTWARD, true>(at, 0, 0) };
        at
    }
}

/// How many bytes are compared at once.
const WIDTH: usize = 16;

/// How many bytes a search looks at before it takes bigger steps.
const LONG: usize = 256;

/// How to look at every `STRIDE`-th byte with whole groups of `WIDTH` bytes. After
/// a few groups, these bytes are at the same places in a group again. That's one
/// turn.
struct Turn<const STRIDE: usize>;

impl<const STRIDE: usize> Turn<STRIDE> {
    const GROUPS: usize = {
        let mut groups = 1;
        while !(groups * WIDTH).is_multiple_of(STRIDE) {
            groups += 1;
        }
        groups
    };
    const SIZE: usize = Self::GROUPS * WIDTH;
    /// The places in each group to look at, going right and left.
    const PLACES: [[u64; WIDTH]; 2] = {
        let mut places = [[0; WIDTH]; 2];
        let mut byte = 0;
        while byte < Self::SIZE {
            let (group, place) = (byte / WIDTH, byte % WIDTH);
            places[0][group] |= Group::place(place);
            places[1][group] |= Group::place(WIDTH - 1 - place);
            byte += STRIDE;
        }
        places
    };
    /// The same for four turns of one group each, with one bit for every byte.
    const PLACES_IN_4: [u64; 2] = {
        let mut places = [0; 2];
        let mut byte = 0;
        while byte < 4 * WIDTH {
            places[0] |= 1 << byte;
            places[1] |= 1 << (4 * WIDTH - 1 - byte);
            byte += STRIDE;
        }
        places
    };

    /// Looks for a byte, beginning with this one. Returns where it is, or where to
    /// go on if it isn't within this many turns. If the search is `SURE` to find
    /// it, the number doesn't matter.
    #[inline(always)]
    unsafe fn find<const LEFTWARD: bool, const SURE: bool>(
        mut at: *const u8,
        wanted: u8,
        mut turns: usize,
    ) -> Result<*const u8, *const u8> {
        let wanted = Group::all(wanted);
        loop {
            for _ in 0..LONG / Self::SIZE {
                if !SURE && turns == 0 {
                    return Err(at);
                }
                // SAFETY: the caller says that all of the turns are in memory.
                if let Some(found) = unsafe { Self::look::<LEFTWARD>(at, wanted) } {
                    return Ok(found);
                }
                (at, turns) = (Self::on::<LEFTWARD>(at, 1), turns.wrapping_sub(1));
            }
            while Self::GROUPS == 1 && (SURE || turns >= 4) {
                // SAFETY: the same.
                if let Some(found) = unsafe { Self::look_in_4::<LEFTWARD>(at, wanted) } {
                    return Ok(found);
                }
                (at, turns) = (Self::on::<LEFTWARD>(at, 4), turns.wrapping_sub(4));
            }
        }
    }

    /// Looks for it in one turn.
    #[inline(always)]
    unsafe fn look<const LEFTWARD: bool>(at: *const u8, wanted: Group) -> Option<*const u8> {
        for (group, places) in Self::PLACES[LEFTWARD as usize][..Self::GROUPS]
            .iter()
            .enumerate()
        {
            // SAFETY: the caller says that all of its groups are in memory.
            unsafe {
                let from = if LEFTWARD {
                    at.sub(group * WIDTH + WIDTH - 1)
                } else {
                    at.add(group * WIDTH)
                };
                let places = wanted.same(from).places() & places;
                if places != 0 {
                    return Some(from.add(nearest::<LEFTWARD>(places) / Group::BITS as usize));
                }
            }
        }
        None
    }

    /// Looks for it in the next four turns, which are one group each.
    #[inline(always)]
    unsafe fn look_in_4<const LEFTWARD: bool>(at: *const u8, wanted: Group) -> Option<*const u8> {
        // SAFETY: the caller says that all of them are in memory.
        unsafe {
            let from = if LEFTWARD { at.sub(4 * WIDTH - 1) } else { at };
            let same = [0, 1, 2, 3].map(|group| wanted.same(from.add(group * WIDTH)));
            let any = same[0].or(same[1]).or(same[2].or(same[3]));
            if any.places() & Self::PLACES[LEFTWARD as usize][0] == 0 {
                return None;
            }
            let places = Group::places_in_4(same) & Self::PLACES_IN_4[LEFTWARD as usize];
            Some(from.add(nearest::<LEFTWARD>(places)))
        }
    }

    /// Where to go on after this many turns.
    #[inline(always)]
    fn on<const LEFTWARD: bool>(at: *const u8, turns: usize) -> *const u8 {
        if LEFTWARD {
            at.wrapping_sub(turns * Self::SIZE)
        } else {
            at.wrapping_add(turns * Self::SIZE)
        }
    }
}

/// The first of these bits, or the last one when going left.
#[inline(always)]
fn nearest<const LEFTWARD: bool>(places: u64) -> usize {
    let bit = if LEFTWARD {
        places.ilog2()
    } else {
        places.trailing_zeros()
    };
    bit as usize
}

/// A group of bytes in one register of the processor.
#[derive(Clone, Copy)]
struct Group(arch::Bytes);

impl Group {
    /// The bits of [`Group::places`] for this byte.
    const fn place(byte: usize) -> u64 {
        ((1 << Self::BITS) - 1) << (byte as u32 * Self::BITS)
    }
}

#[cfg(target_arch = "aarch64")]
mod arch {
    use std::arch::aarch64::*;

    pub type Bytes = uint8x16_t;

    // SAFETY: every 64-bit ARM processor has these instructions, and `same` passes
    // its own condition on.
    impl super::Group {
        /// How many bits each byte has in `places`.
        pub const BITS: u32 = 4;

        #[inline(always)]
        pub fn all(byte: u8) -> Self {
            Self(unsafe { vdupq_n_u8(byte) })
        }

        /// Compares with the bytes from this address on. Those that are the same
        /// get all bits, and the others none.
        #[inline(always)]
        pub unsafe fn same(self, from: *const u8) -> Self {
            Self(unsafe { vceqq_u8(vld1q_u8(from), self.0) })
        }

        #[inline(always)]
        pub fn or(self, other: Self) -> Self {
            Self(unsafe { vorrq_u8(self.0, other.0) })
        }

        /// Which bytes have all bits, beginning with the lowest bits.
        #[inline(always)]
        pub fn places(self) -> u64 {
            unsafe {
                let halves = vshrn_n_u16::<4>(vreinterpretq_u16_u8(self.0));
                vget_lane_u64::<0>(vreinterpret_u64_u8(halves))
            }
        }

        /// The same for four groups, with a single bit for each byte.
        #[inline(always)]
        pub fn places_in_4(groups: [Self; 4]) -> u64 {
            unsafe {
                let bits = vreinterpretq_u8_u64(vdupq_n_u64(0x8040_2010_0804_0201));
                let [a, b, c, d] = groups.map(|group| vandq_u8(group.0, bits));
                let pairs = vpaddq_u8(vpaddq_u8(a, b), vpaddq_u8(c, d));
                vgetq_lane_u64::<0>(vreinterpretq_u64_u8(vpaddq_u8(pairs, pairs)))
            }
        }
    }
}

#[cfg(target_arch = "x86_64")]
mod arch {
    use std::arch::x86_64::*;

    pub type Bytes = __m128i;

    // SAFETY: every 64-bit x86 processor has these instructions, and `same` passes
    // its own condition on.
    impl super::Group {
        pub const BITS: u32 = 1;

        #[inline(always)]
        pub fn all(byte: u8) -> Self {
            Self(unsafe { _mm_set1_epi8(byte as i8) })
        }

        #[inline(always)]
        pub unsafe fn same(self, from: *const u8) -> Self {
            Self(unsafe { _mm_cmpeq_epi8(_mm_loadu_si128(from.cast()), self.0) })
        }

        #[inline(always)]
        pub fn or(self, other: Self) -> Self {
            Self(unsafe { _mm_or_si128(self.0, other.0) })
        }

        #[inline(always)]
        pub fn places(self) -> u64 {
            unsafe { _mm_movemask_epi8(self.0) as u32 as u64 }
        }

        #[inline(always)]
        pub fn places_in_4(groups: [Self; 4]) -> u64 {
            let [a, b, c, d] = groups.map(Self::places);
            (a | b << 16) | (c << 32 | d << 48)
        }
    }
}

/// Plain bytes for other processors.
#[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
mod arch {
    use super::WIDTH;

    pub type Bytes = [u8; WIDTH];

    impl super::Group {
        pub const BITS: u32 = 1;

        pub fn all(byte: u8) -> Self {
            Self([byte; WIDTH])
        }

        pub unsafe fn same(self, from: *const u8) -> Self {
            // SAFETY: the caller says that the bytes are there.
            let bytes = unsafe { *from.cast::<Bytes>() };
            Self(std::array::from_fn(|i| {
                if bytes[i] == self.0[i] { 0xff } else { 0 }
            }))
        }

        pub fn or(self, other: Self) -> Self {
            Self(std::array::from_fn(|i| self.0[i] | other.0[i]))
        }

        pub fn places(self) -> u64 {
            let bits = self.0.iter().enumerate();
            bits.fold(0, |places, (i, byte)| places | u64::from(byte & 1) << i)
        }

        pub fn places_in_4(groups: [Self; 4]) -> u64 {
            let [a, b, c, d] = groups.map(Self::places);
            (a | b << 16) | (c << 32 | d << 48)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WANTED: u8 = 7;

    /// Where the search ends if it looks at one byte after the other.
    fn end(cells: &[u8], mut at: usize, by: isize) -> usize {
        while cells[at] != WANTED {
            match at.checked_add_signed(by) {
                Some(next) if next < cells.len() => at = next,
                _ => break,
            }
        }
        at
    }

    #[test]
    fn searches_end_at_the_nearest_byte() {
        let len = 1500;
        for by in (-10..=10).filter(|by| *by != 0) {
            for start in [0, 1, 17, 700, len - 18, len - 1] {
                for steps in (0..70).chain([100, 127, 128, 200, 1000]) {
                    // All bytes that the search passes are different, and all
                    // others are the wanted one.
                    let mut cells = vec![WANTED; len];
                    for step in 0..steps {
                        let passed = start.checked_add_signed(by * step);
                        if let Some(cell) = passed.and_then(|at| cells.get_mut(at)) {
                            *cell = step as u8 % WANTED;
                        }
                    }
                    let found = unsafe { far_bytes(cells.as_ptr(), len, start, by, WANTED) };
                    assert_eq!(found, end(&cells, start, by), "{start} {by} {steps}");
                }
            }
        }
    }

    #[cfg(jit)]
    #[test]
    fn compiled_searches_end_at_the_nearest_0() {
        let (len, start) = (4000, 2000);
        for by in (-10..=10).filter(|by| *by != 0) {
            let Some(find) = find_0(by) else { continue };
            for steps in (0..70).chain([100, 127, 128, 200]) {
                let mut cells = vec![0; len];
                for step in 0..steps {
                    cells[(start + by * step) as usize] = 1 + step as u8 % 9;
                }
                let first = cells.as_ptr();
                let found = unsafe { find(first.add(start as usize)).offset_from(first) };
                assert_eq!(found, (start + by * steps) as isize, "{by} {steps}");
            }
        }
    }
}
