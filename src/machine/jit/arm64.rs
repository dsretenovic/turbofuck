//! The registers and instructions of 64-bit ARM processors.

use std::ops::Range;

use super::{Assembler, Bits, Instructions, Jump, Register};

/// All instructions are this long, and a jump is one of them.
pub type Unit = u32;
pub const JUMP: usize = 1;
/// The processor reads this many at once.
pub const BLOCK: usize = 4;
/// How many instructions away a jump with a condition can lead.
pub const REACH: usize = 1 << 18;

// x0 and x1 are for calls, x16 and x17 for short-lived values. x18 belongs to
// the system and x19 to x23 are taken, see below. The rest can hold cells: x2 to
// x15, and x24 to x28, which functions don't change.
pub const COUNT: usize = 19;
pub const KEPT: usize = 14;
pub const DRAFT: usize = KEPT;
pub const SPARE: u8 = 17;
pub const PASSED: u8 = VALUE as u8;

pub const fn number(index: usize) -> u8 {
    if index < KEPT {
        index as u8 + 2
    } else {
        (index - KEPT) as u8 + 24
    }
}

pub const fn index(number: u8) -> usize {
    if number < 16 {
        number as usize - 2
    } else {
        number as usize - 24 + KEPT
    }
}

/// The address of the current cell.
const POINTER: u32 = 19;
/// Where the tape begins, and where it has ended.
const FIRST: u32 = 20;
const END: u32 = 21;
/// What the compiled code shares with the rest of the engine.
const SHARED: u32 = 22;
/// The room for output.
const ROOM: u32 = 23;
/// Only in drafts: where the counters are, where a part returns to, and the
/// counter of the innermost loop.
const COUNTERS: u32 = 24;
const RETURN: u32 = 25;
const COUNTER: u32 = 26;
/// What a function returns.
const RESULT: u32 = 0;
/// Takes a value to a function, or back.
const VALUE: u32 = 1;
/// For values that are only needed for an instruction or two. The second one is
/// [`Register::SPARE`].
const A: u32 = 16;
const B: u32 = SPARE as u32;
/// Where a call returns to.
const LINK: u32 = 30;
/// Holds 0 when read. As the first number of an addition it's the stack instead.
const ZERO: u32 = 31;

/// The conditions of conditional jumps. They come in pairs that mean the opposite
/// of each other.
const EQUAL: u32 = 0;
const DIFFERENT: u32 = 1;
const AT_LEAST: u32 = 2;
const LESS: u32 = 3;
const MORE: u32 = 8;
const POSITIVE: u32 = 12;

/// How much of the stack the code needs, for the registers that belong to its
/// caller.
const FRAME: i32 = 96;

/// The parts of a number that one instruction can add: 12 bits, and the 12
/// bits above.
const PART: u32 = 0xfff;

/// A load and a store of a cell. Each has an instruction for distances to the
/// right and one for short ones to the left.
const LOAD: [u32; 2] = [0x3940_0000, 0x3840_0000];
const STORE: [u32; 2] = [0x3900_0000, 0x3800_0000];

impl Register {
    fn number(self) -> u32 {
        self.0.into()
    }
}

/// Single instructions, or the few that it takes for a large number.
impl Assembler<'_> {
    /// An instruction with up to three registers.
    fn with(&mut self, instruction: u32, to: u32, a: u32, b: u32) {
        self.emit(instruction | b << 16 | a << 5 | to);
    }

    /// An instruction that jumps.
    fn jump_with(&mut self, instruction: u32) -> Jump {
        self.emit(instruction);
        Jump(self.position() - 1)
    }

    fn jump_if(&mut self, condition: u32) -> Jump {
        self.jump_with(0x5400_0000 | condition)
    }

    /// Whether a jump can go further than [`REACH`].
    fn goes_far(&self, jump: Jump) -> bool {
        // Only those without a condition do.
        matches!(self.code[jump.0 - self.start] >> 26, 0x5 | 0x25)
    }

    fn number(&mut self, to: u32, number: u32) {
        let (low, high) = (number & 0xffff, number >> 16);
        if high == 0xffff {
            self.emit(0x1280_0000 | (!low & 0xffff) << 5 | to);
        } else if low == 0 && high != 0 {
            self.emit(0x52a0_0000 | high << 5 | to);
        } else {
            self.emit(0x5280_0000 | low << 5 | to);
            if high != 0 {
                self.emit(0x72a0_0000 | high << 5 | to);
            }
        }
    }

    fn address(&mut self, to: u32, address: usize) {
        self.emit(0xd280_0000 | (address as u32 & 0xffff) << 5 | to);
        for part in 1..4 {
            let bits = (address as u64 >> (16 * part)) as u32 & 0xffff;
            if bits != 0 {
                self.emit(0xf280_0000 | part << 21 | bits << 5 | to);
            }
        }
    }

    /// `to = from`, for all 64 bits.
    fn pass(&mut self, to: u32, from: u32) {
        self.with(0xaa00_03e0, to, 0, from);
    }

    /// Compares two places on the tape, or all 64 bits of something else.
    fn compare(&mut self, a: u32, b: u32) {
        self.with(0xeb00_0000, ZERO, a, b);
    }

    /// Compares two trimmed values.
    fn compare_cells(&mut self, a: u32, b: u32) {
        self.with(0x6b00_0000, ZERO, a, b);
    }

    /// `to = a` if that's true after a comparison, and otherwise `b`.
    fn choose(&mut self, condition: u32, to: u32, a: u32, b: u32) {
        self.with(0x9a80_0000 | condition << 12, to, a, b);
    }

    fn choose_cell(&mut self, condition: u32, to: u32, a: u32, b: u32) {
        self.with(0x1a80_0000 | condition << 12, to, a, b);
    }

    /// `to = from + plus`, for places on the tape.
    fn move_by(&mut self, to: u32, from: u32, plus: i64) {
        let (instruction, size) = if plus < 0 {
            (0xd100_0000, plus.unsigned_abs())
        } else {
            (0x9100_0000, plus as u64)
        };
        if size >= 1 << 24 {
            // The compiler doesn't go that far.
            self.failed = true;
            return;
        }
        self.add_parts(instruction, to, from, size as u32);
    }

    /// `to = from + plus`, for cells.
    #[cfg_attr(apple_silicon, unsafe(link_section = "__TEXT,__draft,regular,pure_instructions"))]
    fn sum(&mut self, to: u32, from: u32, plus: u32) {
        let plus = self.signed(plus);
        let (instruction, size) = if plus < 0 {
            (0x5100_0000, plus.unsigned_abs())
        } else {
            (0x1100_0000, plus as u32)
        };
        if size >= 1 << 24 {
            let number = if to == A || from == A { B } else { A };
            self.number(number, plus as u32);
            self.with(0x0b00_0000, to, from, number);
            return;
        }
        self.add_parts(instruction, to, from, size);
    }

    /// Adds or subtracts a number of up to 24 bits.
    #[inline(always)]
    fn add_parts(&mut self, instruction: u32, to: u32, mut from: u32, size: u32) {
        let (low, high) = (size & PART, size >> 12);
        if high != 0 {
            self.emit(instruction | 1 << 22 | high << 10 | from << 5 | to);
            from = to;
        }
        if low != 0 || from != to {
            self.emit(instruction | low << 10 | from << 5 | to);
        }
    }

    /// `to = sum + from * times`
    #[cfg_attr(apple_silicon, unsafe(link_section = "__TEXT,__draft,regular,pure_instructions"))]
    fn product(&mut self, to: Register, sum: u32, from: Register, times: u32) {
        let times = self.signed(times);
        let (to, from, size) = (to.number(), from.number(), times.unsigned_abs());
        let instruction = if times < 0 { 0x4b00_0000 } else { 0x0b00_0000 };
        if size.is_power_of_two() {
            let shift = size.trailing_zeros();
            self.with(instruction | shift << 10, to, sum, from);
        } else if size > 1 && (size - 1).is_power_of_two() {
            // Such as 9 times: 8 times and once more.
            let shift = (size - 1).trailing_zeros();
            self.with(0x0b00_0000 | shift << 10, A, from, from);
            self.with(instruction, to, sum, A);
        } else {
            self.number(A, times as u32);
            self.emit(0x1b00_0000 | A << 16 | sum << 10 | from << 5 | to);
        }
    }

    /// A load or store of the cell at this distance.
    #[cfg_attr(apple_silicon, unsafe(link_section = "__TEXT,__draft,regular,pure_instructions"))]
    fn access(&mut self, [right, left]: [u32; 2], value: u32, at: i32) {
        let size = self.scale << 30;
        let bytes = self.bytes(at);
        if (0..=i64::from(PART)).contains(&i64::from(at)) {
            self.emit(right | size | (at as u32) << 10 | POINTER << 5 | value);
        } else if (-256..256).contains(&bytes) {
            self.emit(left | size | (bytes as u32 & 0x1ff) << 12 | POINTER << 5 | value);
        } else {
            // Stores can have their value in A.
            self.move_by(B, POINTER, bytes);
            self.emit(right | size | B << 5 | value);
        }
    }

    /// A load or store of a counter. Both numbers say which: they're the
    /// instructions for its number and for a register with that.
    fn access_counter(&mut self, number: u32, register: u32, value: u32, counter: usize) {
        let counter = counter as u32;
        if counter <= PART {
            self.emit(number | counter << 10 | COUNTERS << 5 | value);
        } else {
            self.number(B, counter);
            self.emit(register | B << 16 | COUNTERS << 5 | value);
        }
    }

    fn load_counter(&mut self, to: u32, counter: usize) {
        self.access_counter(0xb940_0000, 0xb860_7800, to, counter);
    }

    fn store_counter(&mut self, from: u32, counter: usize) {
        self.access_counter(0xb900_0000, 0xb820_7800, from, counter);
    }

    fn call(&mut self, function: usize) {
        self.address(A, function);
        // blr
        self.emit(0xd63f_0000 | A << 5);
    }
}

impl Instructions for Assembler<'_> {
    fn load(&mut self, to: Register, at: i32) {
        self.access(LOAD, to.number(), at);
    }

    fn store(&mut self, from: Register, at: i32) {
        self.access(STORE, from.number(), at);
    }

    fn store_sum(&mut self, from: Register, plus: u32, at: i32) {
        self.sum(A, from.number(), plus);
        self.access(STORE, A, at);
    }

    #[cfg_attr(apple_silicon, unsafe(link_section = "__TEXT,__draft,regular,pure_instructions"))]
    fn store_number(&mut self, number: u32, at: i32) {
        let value = if number == 0 { ZERO } else { A };
        if number != 0 {
            self.number(A, number);
        }
        self.access(STORE, value, at);
    }

    fn set(&mut self, to: Register, number: u32) {
        self.number(to.number(), number);
    }

    fn copy(&mut self, to: Register, from: Register) {
        self.with(0x2a00_03e0, to.number(), 0, from.number());
    }

    fn add(&mut self, to: Register, from: Register, plus: u32) {
        self.sum(to.number(), from.number(), plus);
    }

    fn add_times(&mut self, to: Register, sum: Register, from: Register, times: u32) {
        self.product(to, sum.number(), from, times);
    }

    fn times(&mut self, to: Register, from: Register, times: u32) {
        self.product(to, ZERO, from, times);
    }

    fn minus(&mut self, to: Register, from: Register, plus: u32) {
        let plus = self.trimmed(plus.wrapping_neg());
        let number = if plus == 0 { ZERO } else { A };
        if plus != 0 {
            self.number(A, plus);
        }
        self.with(0x4b00_0000, to.number(), number, from.number());
    }

    fn trim(&mut self, to: Register, from: Register) {
        match self.scale {
            0 => self.with(0x5300_1c00, to.number(), from.number(), 0),
            1 => self.with(0x5300_3c00, to.number(), from.number(), 0),
            _ if to != from => self.copy(to, from),
            _ => {}
        }
    }

    fn combine(&mut self, bits: Bits, to: Register, a: Register, b: Register) {
        let instruction = match bits {
            Bits::And => 0x0a00_0000,
            Bits::Or => 0x2a00_0000,
            Bits::Xor => 0x4a00_0000,
        };
        self.with(instruction, to.number(), a.number(), b.number());
    }

    fn answer(&mut self, to: Register, value: Register, plus: u32, trimmed: bool) {
        let mut value = value.number();
        let mut trimmed = trimmed || self.scale == 2;
        let mut wanted = self.trimmed(plus.wrapping_neg());
        if wanted > PART || wanted != 0 && !trimmed {
            self.sum(A, value, plus);
            (value, trimmed, wanted) = (A, self.scale == 2, 0);
        }
        // cmp or tst, and then cset
        let compare = match self.scale {
            _ if trimmed => 0x7100_001f | wanted << 10,
            0 => 0x7200_1c1f,
            _ => 0x7200_3c1f,
        };
        self.emit(compare | value << 5);
        self.emit(0x1a9f_07e0 | (DIFFERENT ^ 1) << 12 | to.number());
    }

    fn sum_up(&mut self, to: Register, a: Register, b: Register) {
        self.with(0x8b00_0000, to.number(), a.number(), b.number());
    }

    fn subtract(&mut self, to: Register, a: Register, b: Register) {
        self.with(0xcb00_0000, to.number(), a.number(), b.number());
    }

    fn divide(
        &mut self,
        result_and_left: [Register; 2],
        a_and_b: [Register; 2],
        minus: u32,
        by: Register,
    ) {
        let [result, left] = result_and_left.map(Register::number);
        let ([a, b], by) = (a_and_b.map(Register::number), by.number());
        self.with(0x8b00_0000, A, a, b);
        if minus != 0 {
            self.move_by(A, A, -i64::from(minus));
            self.move_by(by, by, -i64::from(minus));
        }
        // udiv and msub
        self.with(0x9ac0_0800, result, A, by);
        self.with(0x9b00_8000 | A << 10, left, result, by);
    }

    fn share(&mut self, to: Register, from: Register, by: u32) {
        let (to, from) = (to.number(), from.number());
        if by.is_power_of_two() {
            // lsr
            self.emit(0x5300_7c00 | by.trailing_zeros() << 16 | from << 5 | to);
        } else {
            self.number(A, by);
            // udiv
            self.with(0x1ac0_0800, to, from, A);
        }
    }

    fn least(&mut self, to: Register, a: Register, b: Register) {
        let [to, a, b] = [to, a, b].map(Register::number);
        self.compare_cells(a, b);
        self.choose_cell(LESS, to, a, b);
    }

    fn smaller(&mut self, to: Register, from: Register, number: u32) {
        self.number(A, number);
        self.compare_cells(from.number(), A);
        self.choose_cell(LESS, to.number(), from.number(), A);
    }

    fn reduce(&mut self, to: Register, from: Register, number: u32) {
        self.number(A, number);
        self.with(0x6b00_0000, A, from.number(), A);
        self.choose_cell(LESS, to.number(), ZERO, A);
    }

    fn test(&mut self, value: Register, plus: u32, trimmed: bool, zero: bool) -> Jump {
        let mut value = value.number();
        let mut trimmed = trimmed || self.scale == 2;
        let condition = if zero { EQUAL } else { DIFFERENT };
        let wanted = self.trimmed(plus.wrapping_neg());
        if wanted != 0 {
            if trimmed && wanted <= PART {
                // cmp
                self.emit(0x7100_001f | wanted << 10 | value << 5);
                return self.jump_if(condition);
            }
            self.sum(A, value, plus);
            value = A;
            trimmed = self.scale == 2;
        }
        if trimmed {
            // cbz or cbnz
            return self.jump_with(if zero { 0x3400_0000 } else { 0x3500_0000 } | value);
        }
        // tst
        let mask = if self.scale == 0 {
            0x7200_1c1f
        } else {
            0x7200_3c1f
        };
        self.emit(mask | value << 5);
        self.jump_if(condition)
    }

    fn exceeds(&mut self, sum: Register) -> Jump {
        // lsr and cbnz
        let bits = 8 << self.scale;
        self.with(0xd340_fc00 | bits << 16, A, sum.number(), 0);
        self.jump_with(0xb500_0000 | A)
    }

    fn is_below(&mut self, value: Register, number: u32) -> Jump {
        debug_assert!(number <= PART);
        self.emit(0x7100_001f | number << 10 | value.number() << 5);
        self.jump_if(LESS)
    }

    fn is_above(&mut self, value: Register, number: u32) -> Jump {
        if number <= PART {
            self.emit(0x7100_001f | number << 10 | value.number() << 5);
        } else {
            self.number(A, number);
            self.compare_cells(value.number(), A);
        }
        self.jump_if(MORE)
    }

    fn is_less(&mut self, a: Register, b: Register) -> Jump {
        self.compare_cells(a.number(), b.number());
        self.jump_if(LESS)
    }

    fn meet(&mut self, a: Register, b: Register) -> Jump {
        // tst
        self.with(0x6a00_0000, ZERO, a.number(), b.number());
        self.jump_if(DIFFERENT)
    }

    fn jump(&mut self) -> Jump {
        self.jump_with(0x1400_0000)
    }

    fn land_at(&mut self, jump: Jump, position: usize) {
        let distance = position as i64 - jump.0 as i64;
        let (bits, shift) = if self.goes_far(jump) {
            (26, 0)
        } else {
            (19, 5)
        };
        let instruction = &mut self.code[jump.0 - self.start];
        if distance.abs() >= 1 << (bits - 1) {
            self.failed = true;
        }
        *instruction |= (distance as u32 & ((1 << bits) - 1)) << shift;
    }

    fn extend(&mut self, jump: Jump) -> Jump {
        if self.goes_far(jump) {
            return jump;
        }
        self.land(jump);
        self.jump()
    }

    fn fill(&mut self, size: usize) {
        for _ in 0..size {
            // nop
            self.emit(0xd503_201f);
        }
    }

    fn travel(&mut self, by: i32) {
        self.move_by(POINTER, POINTER, self.bytes(by));
    }

    fn step(&mut self, by: i32) -> Jump {
        let bytes = self.bytes(by);
        if (-256..256).contains(&bytes) {
            let size = self.scale << 30;
            self.emit(0x3840_0c00 | size | (bytes as u32 & 0x1ff) << 12 | POINTER << 5 | A);
            // cbz
            return self.jump_with(0x3400_0000 | A);
        }
        self.travel(by);
        self.look_for(0, 0)
    }

    #[cfg_attr(apple_silicon, unsafe(link_section = "__TEXT,__draft,regular,pure_instructions"))]
    fn look_for(&mut self, value: u32, at: i32) -> Jump {
        self.access(LOAD, A, at);
        if value == 0 {
            // cbz
            return self.jump_with(0x3400_0000 | A);
        }
        if value <= PART {
            self.emit(0x7100_001f | value << 10 | A << 5);
        } else {
            self.number(B, value);
            self.compare_cells(A, B);
        }
        self.jump_if(EQUAL)
    }

    fn change(&mut self, plus: u32, at: i32) {
        self.sum(A, A, plus);
        self.access(STORE, A, at);
    }

    #[cfg_attr(apple_silicon, unsafe(link_section = "__TEXT,__draft,regular,pure_instructions"))]
    fn check(&mut self, left: Option<i32>, right: Option<i32>, outside: bool) -> Option<Jump> {
        let mut place = |distance: i32, spare: u32| {
            if distance == 0 {
                return POINTER;
            }
            self.move_by(spare, POINTER, self.bytes(distance));
            spare
        };
        let condition = match (left, right) {
            (None, None) => return None,
            (None, Some(right)) => {
                let right = place(right, A);
                self.compare(right, END);
                AT_LEAST
            }
            (Some(left), None) => {
                let left = place(left, A);
                self.compare(left, FIRST);
                LESS
            }
            (Some(left), Some(right)) => {
                let left = place(left, A);
                let right = place(right, B);
                self.compare(left, FIRST);
                // If that's fine, compare the other one. Otherwise act as if it
                // was at the end.
                self.with(0xfa40_0000 | AT_LEAST << 12 | 0x2, 0, right, END);
                AT_LEAST
            }
        };
        Some(self.jump_if(if outside { condition } else { condition ^ 1 }))
    }

    fn mark(&mut self, to: Register, at: i32) {
        self.move_by(to.number(), POINTER, self.bytes(at));
    }

    fn change_place(&mut self, place: Register, value: Register, times: u32) {
        let size = self.scale << 30;
        let place = place.number() << 5;
        self.emit(LOAD[0] | size | place | B);
        self.add_times(Register::SPARE, Register::SPARE, value, times);
        self.emit(STORE[0] | size | place | B);
    }

    fn go_to(&mut self, place: Register) {
        self.pass(POINTER, place.number());
    }

    fn go_on(&mut self, began: Register, ended: Register) {
        self.compare(POINTER, began.number());
        self.pass(began.number(), POINTER);
        self.choose(EQUAL, POINTER, ended.number(), POINTER);
    }

    fn go_back(&mut self, to: Register, began: Register, cells: i32, left: bool) {
        let (to, began) = (to.number(), began.number());
        self.move_by(to, POINTER, -self.bytes(cells));
        if cells != 0 {
            self.compare(to, began);
            self.choose(if left { LESS } else { AT_LEAST }, to, to, began);
        }
    }

    fn is_at(&mut self, place: Register) -> Jump {
        self.compare(POINTER, place.number());
        self.jump_if(EQUAL)
    }

    fn go_beyond(&mut self, place: Register, left: bool) {
        let place = place.number();
        self.compare(place, POINTER);
        let condition = if left { LESS } else { AT_LEAST };
        self.choose(condition, POINTER, place, POINTER);
    }

    #[cfg_attr(apple_silicon, unsafe(link_section = "__TEXT,__draft,regular,pure_instructions"))]
    fn enter(&mut self) {
        // stp x29, x30, [sp, #-FRAME]! and mov x29, sp
        self.emit(0xa980_7bfd | ((-FRAME / 8) as u32 % 128) << 15);
        self.emit(0x9100_03fd);
        for pair in 0..5 {
            let (a, b) = (19 + 2 * pair, 20 + 2 * pair);
            self.emit(0xa900_03e0 | (2 + 2 * pair) << 15 | b << 10 | a);
        }
        for (argument, to) in (0..).zip([POINTER, FIRST, END, SHARED, ROOM]) {
            self.pass(to, argument);
        }
    }

    #[cfg_attr(apple_silicon, unsafe(link_section = "__TEXT,__draft,regular,pure_instructions"))]
    fn enter_somewhere(&mut self, registers: Range<usize>) {
        self.enter();
        self.pass(COUNTERS, 5);
        // ldr COUNTER, [x7]
        self.emit(0xb940_0000 | 7 << 5 | COUNTER);
        // The arguments are in some of these registers.
        self.pass(A, 6);
        self.load_all(registers);
        // br A
        self.emit(0xd61f_0000 | A << 5);
    }

    fn finish(&mut self) {
        self.pass(RESULT, POINTER);
        self.exit();
    }

    fn exit(&mut self) {
        for pair in 0..5 {
            let (a, b) = (19 + 2 * pair, 20 + 2 * pair);
            self.emit(0xa940_03e0 | (2 + 2 * pair) << 15 | b << 10 | a);
        }
        // ldp x29, x30, [sp], #FRAME and ret
        self.emit(0xa8c0_7bfd | ((FRAME / 8) as u32 % 128) << 15);
        self.emit(0xd65f_03c0);
    }

    fn hold_counter(&mut self, counter: usize) {
        self.load_counter(COUNTER, counter);
    }

    fn drop_counter(&mut self, counter: usize) {
        self.store_counter(COUNTER, counter);
    }

    fn count_down(&mut self, counter: Option<usize>) {
        let register = if counter.is_some() { A } else { COUNTER };
        if let Some(counter) = counter {
            self.load_counter(register, counter);
        }
        // subs
        self.emit(0x7100_0400 | register << 5 | register);
        if let Some(counter) = counter {
            self.store_counter(register, counter);
        }
    }

    #[cfg_attr(apple_silicon, unsafe(link_section = "__TEXT,__draft,regular,pure_instructions"))]
    fn next_round(&mut self, value: Register, round: usize) {
        // Compare the value with 0 if there's something left. Otherwise act as if
        // it was 0.
        self.emit(0x7a40_0800 | POSITIVE << 12 | value.number() << 5 | 0x4);
        if self.position() - round < REACH / 2 {
            let again = self.jump_if(DIFFERENT);
            self.land_at(again, round);
        } else {
            let done = self.jump_if(EQUAL);
            self.jump_to(round);
            self.land(done);
        }
    }

    fn call_part(&mut self, place: usize) {
        // bl
        let call = self.jump_with(0x9400_0000);
        self.land_at(call, place);
    }

    fn begin_part(&mut self) {
        // Calling a function changes it.
        self.pass(RETURN, LINK);
    }

    fn end_part(&mut self, after: usize) {
        if after != 0 {
            self.move_by(RETURN, RETURN, 4 * after as i64);
        }
        // ret
        self.emit(0xd65f_0000 | RETURN << 5);
    }

    fn pass_number(&mut self, number: u32) {
        self.number(2, number);
    }

    #[cfg_attr(apple_silicon, unsafe(link_section = "__TEXT,__draft,regular,pure_instructions"))]
    fn call_with_number(&mut self, function: usize) {
        self.pass(0, SHARED);
        self.pass(1, POINTER);
        self.call(function);
    }

    #[cfg_attr(apple_silicon, unsafe(link_section = "__TEXT,__draft,regular,pure_instructions"))]
    fn call_with_numbers(&mut self, function: usize, numbers: [u32; 3]) {
        self.pass(0, POINTER);
        for (register, number) in (1..).zip(numbers) {
            self.number(register, number);
        }
        self.call(function);
    }

    #[cfg_attr(apple_silicon, unsafe(link_section = "__TEXT,__draft,regular,pure_instructions"))]
    fn call_to_travel(&mut self, function: usize, by: i32, wanted: u32, last: i32) {
        self.pass(0, POINTER);
        self.number(1, by as u32);
        self.pass(2, FIRST);
        self.move_by(3, END, self.bytes(last));
        self.number(4, wanted);
        self.call(function);
        self.arrive();
    }

    fn call_to_find(&mut self, function: usize) {
        self.pass(0, POINTER);
        self.call(function);
        self.arrive();
    }

    fn returned(&mut self, number: u32) -> Jump {
        if number == 0 {
            // cbz
            return self.jump_with(0xb400_0000 | RESULT);
        }
        // cmp
        self.emit(0xf100_001f | number << 10 | RESULT << 5);
        self.jump_if(EQUAL)
    }

    fn arrive(&mut self) {
        self.pass(POINTER, RESULT);
    }

    fn print(&mut self) -> Jump {
        let (next, end) = (A, B);
        // ldr next, [ROOM] and ldr end, [ROOM, #8]. One instruction for both would
        // wait until what the last byte has stored there is in the cache.
        self.emit(0xf940_0000 | ROOM << 5 | next);
        self.emit(0xf940_0400 | ROOM << 5 | end);
        self.compare(next, end);
        let full = self.jump_if(AT_LEAST);
        // strb VALUE, [next], #1 and str next, [ROOM]
        self.emit(0x3800_1400 | next << 5 | VALUE);
        self.emit(0xf900_0000 | ROOM << 5 | next);
        full
    }

    fn take(&mut self, to: Register, [io, next]: [usize; 2]) -> Jump {
        let (io, next) = (io as u32 / 8, next as u32 / 8);
        self.failed |= io > PART || next >= 64;
        // ldr x0, [SHARED, io] and ldp A, B, [x0, next]
        self.emit(0xf940_0000 | io << 10 | SHARED << 5);
        self.emit(0xa940_0000 | next << 15 | B << 10 | A);
        self.compare(A, B);
        let empty = self.jump_if(EQUAL);
        // ldrb to, [A], #1 and str A, [x0, next]
        self.emit(0x3840_1400 | A << 5 | to.number());
        self.emit(0xf900_0000 | next << 10 | A);
        empty
    }

    fn take_and_return(&mut self, to: Register, input: [usize; 2]) -> Jump {
        let empty = self.take(to, input);
        // ret
        self.emit(0xd65f_03c0);
        empty
    }

    fn call_with_value(&mut self, function: usize) -> Jump {
        self.address(A, function);
        // bl
        self.jump_with(0x9400_0000)
    }

    fn receive(&mut self, to: Register) {
        self.emit(0x5100_0400 | RESULT << 5 | to.number());
    }

    #[cfg_attr(apple_silicon, unsafe(link_section = "__TEXT,__draft,regular,pure_instructions"))]
    fn keep_registers(&mut self) {
        // stp x29, x30, [sp, #-128]!, and then x2 to x15.
        self.emit(0xa9b8_7bfd);
        for pair in 1..8 {
            let (a, b) = (2 * pair, 2 * pair + 1);
            self.emit(0xa900_03e0 | (2 * pair) << 15 | b << 10 | a);
        }
        self.pass(0, SHARED);
        // blr
        self.emit(0xd63f_0000 | A << 5);
        for pair in 1..8 {
            let (a, b) = (2 * pair, 2 * pair + 1);
            self.emit(0xa940_03e0 | (2 * pair) << 15 | b << 10 | a);
        }
        // ldp x29, x30, [sp], #128 and ret
        self.emit(0xa8c8_7bfd);
        self.emit(0xd65f_03c0);
    }
}

/// Returns how much code there is. All jumps are as short as they can be.
pub fn shorten(code: &mut [Unit], _: Vec<(Jump, usize)>) -> usize {
    code.len()
}

/// Makes the processor read this code again. Other systems have a function for that.
///
/// # Safety
///
/// The code has to be in memory that can be read.
#[cfg(target_os = "linux")]
pub unsafe fn renew(start: *mut u8, size: usize) {
    use std::arch::asm;

    // SAFETY: these instructions only write what's in the caches back to memory
    // and forget it.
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
