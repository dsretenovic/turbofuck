//! Searches that look at many bytes at once.

use std::marker::PhantomData;

use super::{far, near};
#[cfg(jit)]
use crate::machine::jit::native;
use arch::Bytes;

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
#[cfg_attr(sections, unsafe(link_section = env!("DRAFT_SECTION")))]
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
    let turns = room / Turn::<Bytes, STRIDE>::SIZE;
    // SAFETY: that's how many turns are on the tape.
    unsafe {
        match Turn::<Bytes, STRIDE>::find::<LEFTWARD, false>(cells.add(at), wanted, turns) {
            Ok(found) => found.offset_from_unsigned(cells),
            Err(next) => near(cells, len, next.offset_from_unsigned(cells), by, wanted),
        }
    }
}

/// The one of these functions for moves by this many bytes, if it's faster than to
/// look at one after the other.
#[cfg(jit)]
macro_rules! by_stride {
    ($next:ident, $by:ident) => {
        by_stride!($next, $by: 1 2 3 4 5 6 7)
    };
    ($next:ident, $by:ident: $($stride:literal)*) => {
        match ($by.unsigned_abs(), $by < 0) {
            $(($stride, false) => Some($next::<$stride, false> as Find0),)*
            $(($stride, true) => Some($next::<$stride, true> as Find0),)*
            _ => None,
        }
    };
}

/// The function that goes on to the next 0 by this many bytes at a time, if there's
/// one.
#[cfg(jit)]
pub(crate) fn find_0(by: i32) -> Option<Find0> {
    #[cfg(target_arch = "x86_64")]
    if is_x86_feature_detected!("avx2") {
        return by_stride!(next_0_with_avx2, by);
    }
    by_stride!(next_0, by)
}

/// Gets the address of the first byte to look at and returns the one of the 0. That
/// has to be there, with another 63 bytes after it.
#[cfg(jit)]
type Find0 = native!(unsafe fn(*const u8) -> *const u8);

#[cfg(jit)]
native! {
    unsafe fn next_0<const STRIDE: usize, const LEFTWARD: bool>(at: *const u8) -> *const u8 {
        // SAFETY: the search ends at the 0.
        unsafe { Turn::<Bytes, STRIDE>::find_0::<LEFTWARD>(at) }
    }
}

#[cfg(all(jit, target_arch = "x86_64"))]
native! {
    /// The same with twice as many bytes at a time.
    #[target_feature(enable = "avx2")]
    unsafe fn next_0_with_avx2<const STRIDE: usize, const LEFTWARD: bool>(
        at: *const u8,
    ) -> *const u8 {
        // SAFETY: the search ends at the 0.
        unsafe { Turn::<arch::WideBytes, STRIDE>::find_0::<LEFTWARD>(at) }
    }
}

/// How many bytes a search looks at before it takes bigger steps.
const LONG: usize = 256;

/// How many bytes these steps have.
const STEP: usize = 64;

/// A group of bytes in one register of the processor.
trait Group: Copy {
    const WIDTH: usize;
    /// How many bits each byte has in `places`.
    const BITS: usize;

    fn all(byte: u8) -> Self;

    /// Compares with the bytes from this address on. Those that are the same get all
    /// bits, and the others none.
    unsafe fn same(self, from: *const u8) -> Self;

    /// Which bytes have all bits, beginning with the lowest bits.
    fn places(self) -> u64;

    /// Compares with the next [`STEP`] bytes. If one of the same bytes is at one of
    /// these places of a group, it returns where they all are, with a single bit for
    /// each byte.
    unsafe fn same_in_step(self, from: *const u8, places: u64) -> Option<u64>;
}

/// How to look at every `STRIDE`-th byte with whole groups. After a few groups,
/// these bytes are at the same places in a group again. That's one turn.
struct Turn<G, const STRIDE: usize>(PhantomData<G>);

impl<G: Group, const STRIDE: usize> Turn<G, STRIDE> {
    const GROUPS: usize = {
        let mut groups = 1;
        while !(groups * G::WIDTH).is_multiple_of(STRIDE) {
            groups += 1;
        }
        groups
    };
    const SIZE: usize = Self::GROUPS * G::WIDTH;
    /// The places in each group to look at, going right and left.
    const PLACES: [[u64; 16]; 2] = {
        let mut places = [[0; 16]; 2];
        let mut byte = 0;
        while byte < Self::SIZE {
            let (group, place) = (byte / G::WIDTH, byte % G::WIDTH);
            let bits = (1 << G::BITS) - 1;
            places[0][group] |= bits << (place * G::BITS);
            places[1][group] |= bits << ((G::WIDTH - 1 - place) * G::BITS);
            byte += STRIDE;
        }
        places
    };
    /// The same for a bigger step, if a turn is one group, with one bit for every
    /// byte.
    const PLACES_IN_STEP: [u64; 2] = {
        let mut places = [0; 2];
        let mut byte = 0;
        while byte < STEP {
            places[0] |= 1 << byte;
            places[1] |= 1 << (STEP - 1 - byte);
            byte += STRIDE;
        }
        places
    };

    /// Looks for a 0 that's there.
    #[cfg(jit)]
    #[inline(always)]
    unsafe fn find_0<const LEFTWARD: bool>(at: *const u8) -> *const u8 {
        // SAFETY: the caller says so.
        let (Ok(at) | Err(at)) = unsafe { Self::find::<LEFTWARD, true>(at, 0, 0) };
        at
    }

    /// Looks for a byte, beginning with this one. Returns where it is, or where to
    /// go on if it isn't within this many turns. If the search is `SURE` to find
    /// it, the number doesn't matter.
    #[inline(always)]
    unsafe fn find<const LEFTWARD: bool, const SURE: bool>(
        mut at: *const u8,
        wanted: u8,
        mut turns: usize,
    ) -> Result<*const u8, *const u8> {
        let wanted = G::all(wanted);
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
            let step = STEP / Self::SIZE;
            while Self::GROUPS == 1 && (SURE || turns >= step) {
                // SAFETY: the same.
                if let Some(found) = unsafe { Self::look_in_step::<LEFTWARD>(at, wanted) } {
                    return Ok(found);
                }
                (at, turns) = (Self::on::<LEFTWARD>(at, step), turns.wrapping_sub(step));
            }
        }
    }

    /// Looks for it in one turn.
    #[inline(always)]
    unsafe fn look<const LEFTWARD: bool>(at: *const u8, wanted: G) -> Option<*const u8> {
        for (group, places) in Self::PLACES[LEFTWARD as usize][..Self::GROUPS]
            .iter()
            .enumerate()
        {
            // SAFETY: the caller says that all of its groups are in memory.
            unsafe {
                let from = if LEFTWARD {
                    at.sub(group * G::WIDTH + G::WIDTH - 1)
                } else {
                    at.add(group * G::WIDTH)
                };
                let places = wanted.same(from).places() & places;
                if places != 0 {
                    return Some(from.add(nearest::<LEFTWARD>(places) / G::BITS));
                }
            }
        }
        None
    }

    /// Looks for it in a bigger step, if a turn is one group.
    #[inline(always)]
    unsafe fn look_in_step<const LEFTWARD: bool>(at: *const u8, wanted: G) -> Option<*const u8> {
        // SAFETY: the caller says that all of it is in memory.
        unsafe {
            let from = if LEFTWARD { at.sub(STEP - 1) } else { at };
            let same = wanted.same_in_step(from, Self::PLACES[LEFTWARD as usize][0])?;
            let places = same & Self::PLACES_IN_STEP[LEFTWARD as usize];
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

#[cfg(target_arch = "aarch64")]
mod arch {
    use std::arch::aarch64::*;

    pub type Bytes = uint8x16_t;

    // SAFETY: every 64-bit ARM processor has these instructions, and the functions
    // pass their own conditions on.
    impl super::Group for Bytes {
        const WIDTH: usize = 16;
        const BITS: usize = 4;

        #[inline(always)]
        fn all(byte: u8) -> Self {
            unsafe { vdupq_n_u8(byte) }
        }

        #[inline(always)]
        unsafe fn same(self, from: *const u8) -> Self {
            unsafe { vceqq_u8(vld1q_u8(from), self) }
        }

        #[inline(always)]
        fn places(self) -> u64 {
            unsafe {
                let halves = vshrn_n_u16::<4>(vreinterpretq_u16_u8(self));
                vget_lane_u64::<0>(vreinterpret_u64_u8(halves))
            }
        }

        #[inline(always)]
        unsafe fn same_in_step(self, from: *const u8, places: u64) -> Option<u64> {
            unsafe {
                let same = [0, 1, 2, 3].map(|group| self.same(from.add(group * 16)));
                let any = vorrq_u8(vorrq_u8(same[0], same[1]), vorrq_u8(same[2], same[3]));
                if any.places() & places == 0 {
                    return None;
                }
                let bits = vreinterpretq_u8_u64(vdupq_n_u64(0x8040_2010_0804_0201));
                let [a, b, c, d] = same.map(|group| vandq_u8(group, bits));
                let pairs = vpaddq_u8(vpaddq_u8(a, b), vpaddq_u8(c, d));
                let bits = vreinterpretq_u64_u8(vpaddq_u8(pairs, pairs));
                Some(vgetq_lane_u64::<0>(bits))
            }
        }
    }
}

#[cfg(target_arch = "x86_64")]
mod arch {
    use std::arch::x86_64::*;

    pub type Bytes = __m128i;

    // SAFETY: every 64-bit x86 processor has these instructions, and the functions
    // pass their own conditions on.
    impl super::Group for Bytes {
        const WIDTH: usize = 16;
        const BITS: usize = 1;

        #[inline(always)]
        fn all(byte: u8) -> Self {
            unsafe { _mm_set1_epi8(byte as i8) }
        }

        #[inline(always)]
        unsafe fn same(self, from: *const u8) -> Self {
            unsafe { _mm_cmpeq_epi8(_mm_loadu_si128(from.cast()), self) }
        }

        #[inline(always)]
        fn places(self) -> u64 {
            unsafe { _mm_movemask_epi8(self) as u32 as u64 }
        }

        #[inline(always)]
        unsafe fn same_in_step(self, from: *const u8, places: u64) -> Option<u64> {
            unsafe {
                let same = [0, 1, 2, 3].map(|group| self.same(from.add(group * 16)));
                let any = _mm_or_si128(
                    _mm_or_si128(same[0], same[1]),
                    _mm_or_si128(same[2], same[3]),
                );
                if any.places() & places == 0 {
                    return None;
                }
                let [a, b, c, d] = same.map(Self::places);
                Some((a | b << 16) | (c << 32 | d << 48))
            }
        }
    }

    pub type WideBytes = __m256i;

    // SAFETY: only functions that need a processor with AVX2 use this, and the
    // functions pass their own conditions on.
    impl super::Group for WideBytes {
        const WIDTH: usize = 32;
        const BITS: usize = 1;

        #[inline(always)]
        fn all(byte: u8) -> Self {
            unsafe { _mm256_set1_epi8(byte as i8) }
        }

        #[inline(always)]
        unsafe fn same(self, from: *const u8) -> Self {
            unsafe { _mm256_cmpeq_epi8(_mm256_loadu_si256(from.cast()), self) }
        }

        #[inline(always)]
        fn places(self) -> u64 {
            unsafe { _mm256_movemask_epi8(self) as u32 as u64 }
        }

        #[inline(always)]
        unsafe fn same_in_step(self, from: *const u8, places: u64) -> Option<u64> {
            unsafe {
                let (a, b) = (self.same(from), self.same(from.add(32)));
                if _mm256_or_si256(a, b).places() & places == 0 {
                    return None;
                }
                Some(a.places() | b.places() << 32)
            }
        }
    }
}

/// Plain bytes for other processors.
#[cfg(not(any(target_arch = "aarch64", target_arch = "x86_64")))]
mod arch {
    pub type Bytes = [u8; 16];

    impl super::Group for Bytes {
        const WIDTH: usize = 16;
        const BITS: usize = 1;

        fn all(byte: u8) -> Self {
            [byte; 16]
        }

        unsafe fn same(self, from: *const u8) -> Self {
            // SAFETY: the caller says that the bytes are there.
            let bytes = unsafe { *from.cast::<Bytes>() };
            std::array::from_fn(|i| if bytes[i] == self[i] { 0xff } else { 0 })
        }

        fn places(self) -> u64 {
            let bits = self.iter().enumerate();
            bits.fold(0, |places, (i, byte)| places | u64::from(byte & 1) << i)
        }

        unsafe fn same_in_step(self, from: *const u8, places: u64) -> Option<u64> {
            // SAFETY: the same.
            let same = |group| unsafe { self.same(from.add(group * 16)) }.places();
            let [a, b, c, d] = [0, 1, 2, 3].map(same);
            ((a | b | c | d) & places != 0).then_some((a | b << 16) | (c << 32 | d << 48))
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
            for steps in (0..70).chain([100, 127, 128, 200, 300]) {
                let mut cells = vec![0; len];
                for step in 0..steps {
                    if let Some(cell) = cells.get_mut((start + by * step) as usize) {
                        *cell = 1 + step as u8 % 9;
                    }
                }
                let wanted = start + by * steps;
                if !(64..len as i32 - 64).contains(&wanted) {
                    continue;
                }
                let first = cells.as_ptr();
                for find in [find_0(by), by_stride!(next_0, by)].into_iter().flatten() {
                    let found = unsafe { find(first.add(start as usize)).offset_from(first) };
                    assert_eq!(found, wanted as isize, "{by} {steps}");
                }
            }
        }
    }
}
