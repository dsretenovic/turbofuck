//! The registers and instructions of Intel and AMD processors with 64 bits.

use std::ops::Range;

use self::Operand::{At, In, Sum};
use self::Size::{Byte, Long, Quad, Word};
use super::{Assembler, Bits, Instructions, Jump, Register};

/// Instructions have up to 15 bytes, and a jump to any place has 5.
pub type Unit = u8;
pub const JUMP: usize = 5;
/// The processor reads or remembers this many at once.
pub const BLOCK: usize = 16;
/// How many bytes away a jump can lead.
pub const REACH: usize = 1 << 30;

// rax is for short-lived values, rdx is the spare register, rbx has the pointer
// and rsp the stack. The rest can hold cells: rcx, rsi, rdi and r8 to r11, and
// then rbp and r12 to r15, which functions don't change.
pub const COUNT: usize = 12;
pub const KEPT: usize = 7;
pub const DRAFT: usize = 9;
pub const SPARE: u8 = D;
pub const PASSED: u8 = D;

/// The numbers of the registers for cells, in hexadecimal and from right to left.
const NUMBERS: u64 = 0xfedc_5ba9_8761;
/// The other way round: which of them each number is.
const INDICES: u64 = 0xba98_6543_2170_0000;

pub const fn number(index: usize) -> u8 {
    (NUMBERS >> (4 * index)) as u8 & 15
}

pub const fn index(number: u8) -> usize {
    (INDICES >> (4 * number)) as usize & 15
}

/// What a function returns. Also for values that are only needed for an
/// instruction or two.
const A: u8 = 0;
/// The third argument of a function, and the second part of what it returns.
const D: u8 = 2;
/// The other arguments.
const ARGUMENTS: [u8; 6] = [DI, SI, D, 1, 8, 9];
const SI: u8 = 6;
const DI: u8 = 7;
/// The address of the current cell.
const POINTER: u8 = 3;
const STACK: u8 = 4;
/// Only in drafts: where a part returns to, where the counters are, and the
/// counter of the innermost loop.
const RETURN: u8 = 13;
const COUNTERS: u8 = 14;
const COUNTER: u8 = 15;
/// The registers that belong to the caller, in the order they're saved.
const SAVED: [u8; 6] = [5, POINTER, 12, 13, 14, 15];
/// Those with cells that functions can change.
const LOST: [u8; KEPT] = [1, SI, DI, 8, 9, 10, 11];

/// How much of the stack the code needs besides the saved registers, and what's
/// where: the beginning of the tape and its end, what the code shares with the
/// rest of the engine, the room for output, and a value that has to make way.
const FRAME: i32 = 40;
const FIRST: i32 = 0;
const END: i32 = 8;
const SHARED: i32 = 16;
const ROOM: i32 = 24;
const ASIDE: i32 = 32;
/// The last arguments, which the caller leaves on the stack.
const PLACE: i32 = FRAME + 8 * (SAVED.len() as i32 + 1);
const CURRENT: i32 = PLACE + 8;

/// The conditions of jumps and conditional moves. They come in pairs that mean
/// the opposite of each other.
const LESS: u8 = 2;
const AT_LEAST: u8 = 3;
const EQUAL: u8 = 4;
const DIFFERENT: u8 = 5;
const MORE: u8 = 7;
/// For numbers with a sign.
const NOT_POSITIVE: u8 = 14;

/// What `calculate` can do. The one that clears a register is an exclusive or.
const ADD: u8 = 0;
const OR: u8 = 1;
const AND: u8 = 4;
const SUBTRACT: u8 = 5;
const CLEAR: u8 = 6;
const COMPARE: u8 = 7;

/// Opcodes. Those from 0x100 on follow another byte, 0x0f.
const STORE: u32 = 0x89;
const STORE_BYTE: u32 = 0x88;
const LOAD: u32 = 0x8b;
const LOAD_BYTE: u32 = 0x1b6;
const LOAD_WORD: u32 = 0x1b7;
const ADDRESS: u32 = 0x8d;
const TEST: u32 = 0x84;
const MULTIPLY: u32 = 0x1af;
const ANSWER: u32 = 0x190;
const CHOOSE: u32 = 0x140;
/// Calculates with a byte and a number.
const WITH_BYTE: u32 = 0x80;
/// Shifts by a number, and what else there is for a single operand.
const SHIFT: u32 = 0xc1;
const LEFT: u8 = 4;
const RIGHT: u8 = 5;
const SINGLE: u32 = 0xf7;
const NEGATE: u8 = 3;
const MULTIPLY_A: u8 = 4;
const DIVIDE_A: u8 = 6;
const CALL: u8 = 2;
const GO: u8 = 4;
/// The same for a place in the code.
const CALL_PLACE: u8 = 0xe8;
const JUMP_TO: u8 = 0xe9;
/// Instructions that do nothing, by length from 1 byte on. The rest is 0.
const NOTHING: [u32; 9] = [
    0x90,
    0x9066,
    0x1f0f,
    0x0040_1f0f,
    0x0044_1f0f,
    0x441f_0f66,
    0x0080_1f0f,
    0x0084_1f0f,
    0x841f_0f66,
];

/// How much an instruction works on. One with 32 bits clears those above in a
/// register.
#[derive(Clone, Copy, Eq, PartialEq)]
enum Size {
    Byte,
    Word,
    Long,
    Quad,
}

/// What an instruction works on besides a register.
#[derive(Clone, Copy)]
enum Operand {
    In(u8),
    /// What's in memory this far from the address in a register.
    At(u8, i32),
    /// The same with a second register, times a power of 2.
    Sum(u8, u8, u8, i32),
}

/// An instruction that isn't complete yet.
#[derive(Clone, Copy)]
struct Bytes {
    bytes: u128,
    count: usize,
}

impl Bytes {
    #[inline(always)]
    fn add(&mut self, number: u64, count: usize) {
        self.bytes |= u128::from(number) << (8 * self.count);
        self.count += count;
    }
}

impl Register {
    fn number(self) -> u8 {
        self.0
    }
}

/// Single instructions.
impl Assembler<'_> {
    #[inline(always)]
    fn put(&mut self, Bytes { bytes, count }: Bytes) {
        let bytes = bytes.to_le_bytes();
        if let Some(room) = self.code[self.count..].first_chunk_mut() {
            *room = bytes;
            self.count += count;
        } else {
            for &byte in &bytes[..count] {
                self.emit(byte);
            }
        }
    }

    /// One byte and a number that follows.
    fn short(&mut self, first: u8, number: u64, count: usize) {
        let mut code = Bytes { bytes: 0, count: 0 };
        code.add(first.into(), 1);
        code.add(number, count);
        self.put(code);
    }

    /// The beginning of an instruction with a register and something else. What's
    /// called a register can also be a part of the opcode.
    #[inline(always)]
    fn start(size: Size, opcode: u32, register: u8, other: Operand) -> Bytes {
        let mut code = Bytes { bytes: 0, count: 0 };
        if size == Word {
            code.add(0x66, 1);
        }
        let (base, index) = match other {
            In(other) | At(other, _) => (other, 0),
            Sum(base, index, ..) => (base, index),
        };
        let wide = u8::from(size == Quad);
        let prefix = wide << 3 | (register >> 3) << 2 | (index >> 3) << 1 | base >> 3;
        // Without a prefix, the low bytes of four registers are other ones.
        let odd = |register: u8| (4..8).contains(&register);
        let single = size == Byte
            && (odd(register) && opcode != WITH_BYTE || matches!(other, In(other) if odd(other)));
        if prefix != 0 || single {
            code.add((0x40 | prefix).into(), 1);
        }
        if opcode >= 0x100 {
            code.add(0x0f, 1);
        }
        code.add((opcode & 0xff).into(), 1);
        let register = (register & 7) << 3;
        let (base, distance) = match other {
            In(other) => {
                code.add((0xc0 | register | other & 7).into(), 1);
                return code;
            }
            At(base, distance) | Sum(base, _, _, distance) => (base & 7, distance),
        };
        let (kind, count) = match distance {
            // These registers always need a distance.
            0 if base != 5 => (0, 0),
            -128..128 => (1, 1),
            _ => (2, 4),
        };
        let indexed = match other {
            Sum(_, index, shift, _) => Some(shift << 6 | (index & 7) << 3 | base),
            // So does the stack need a second register, which can be none.
            _ if base == 4 => Some(0x24),
            _ => None,
        };
        let form = kind << 6 | register | if indexed.is_some() { 4 } else { base };
        code.add(form.into(), 1);
        if let Some(indexed) = indexed {
            code.add(indexed.into(), 1);
        }
        let mask = (1_u64 << (8 * count)) - 1;
        code.add(distance as u64 & mask, count);
        code
    }

    #[cfg_attr(sections, unsafe(link_section = env!("DRAFT_SECTION")))]
    fn with(&mut self, size: Size, opcode: u32, register: u8, other: Operand) {
        self.put(Self::start(size, opcode, register, other));
    }

    /// Calculates with a register and something else, which gets the result.
    fn calculate(&mut self, what: u8, size: Size, to: Operand, with: u8) {
        let opcode = u32::from(what) << 3 | u32::from(size != Byte);
        self.with(size, opcode, with, to);
    }

    /// The same, but the register gets the result.
    fn calculate_from(&mut self, what: u8, size: Size, to: u8, with: Operand) {
        let opcode = u32::from(what) << 3 | 2 | u32::from(size != Byte);
        self.with(size, opcode, to, with);
    }

    /// The same with a number.
    #[cfg_attr(sections, unsafe(link_section = env!("DRAFT_SECTION")))]
    fn calculate_number(&mut self, what: u8, size: Size, to: Operand, number: i32) {
        let small = i8::try_from(number).is_ok();
        // To read a number of 16 bits takes the processor far longer.
        debug_assert!(size != Word || small);
        let (opcode, count) = match size {
            Byte => (WITH_BYTE, 1),
            _ if small => (0x83, 1),
            _ => (0x81, 4),
        };
        let mut code = Self::start(size, opcode, what, to);
        let mask = (1_u64 << (8 * count)) - 1;
        code.add(number as u64 & mask, count);
        self.put(code);
    }

    /// The size of a cell.
    fn size(&self) -> Size {
        [Byte, Word, Long][self.scale as usize]
    }

    /// The cell at this distance.
    fn cell(&mut self, at: i32) -> Operand {
        At(POINTER, self.distance(at))
    }

    fn distance(&mut self, cells: i32) -> i32 {
        let bytes = self.bytes(cells);
        // The compiler doesn't go that far.
        self.failed |= bytes.unsigned_abs() >= 1 << 30;
        bytes as i32
    }

    /// `to = from`, for all 64 bits.
    fn pass(&mut self, to: u8, from: u8) {
        self.with(Quad, LOAD, to, In(from));
    }

    /// The same for cells.
    fn pass_cell(&mut self, to: u8, from: u8) {
        self.with(Long, LOAD, to, In(from));
    }

    fn load_from_stack(&mut self, to: u8, at: i32) {
        self.with(Quad, LOAD, to, At(STACK, at));
    }

    fn store_on_stack(&mut self, from: u8, at: i32) {
        self.with(Quad, STORE, from, At(STACK, at));
    }

    #[cfg_attr(sections, unsafe(link_section = env!("DRAFT_SECTION")))]
    fn number(&mut self, to: u8, number: u32) {
        if number == 0 {
            self.calculate(CLEAR, Long, In(to), to);
        } else {
            if to >= 8 {
                self.emit(0x41);
            }
            self.short(0xb8 | to & 7, number.into(), 4);
        }
    }

    /// `to = from + plus`, for cells.
    fn sum(&mut self, to: u8, from: u8, plus: u32) {
        let plus = self.signed(plus);
        if to != from {
            if plus == 0 {
                self.pass_cell(to, from);
            } else {
                self.with(Long, ADDRESS, to, At(from, plus));
            }
        } else if plus != 0 {
            self.calculate_number(ADD, Long, In(to), plus);
        }
    }

    /// `to = from * times`, for cells.
    #[cfg_attr(sections, unsafe(link_section = env!("DRAFT_SECTION")))]
    fn product(&mut self, to: u8, from: u8, times: i32) {
        let size = times.unsigned_abs();
        match size {
            1 => {
                if to != from {
                    self.pass_cell(to, from);
                }
            }
            2 => self.with(Long, ADDRESS, to, Sum(from, from, 0, 0)),
            3 | 5 | 9 => {
                let shift = (size - 1).trailing_zeros() as u8;
                self.with(Long, ADDRESS, to, Sum(from, from, shift, 0));
            }
            _ if size.is_power_of_two() => {
                if to != from {
                    self.pass_cell(to, from);
                }
                self.shift(LEFT, Long, to, size.trailing_zeros());
            }
            _ => {
                let small = i8::try_from(times);
                let (opcode, count) = if small.is_ok() { (0x6b, 1) } else { (0x69, 4) };
                let mut code = Self::start(Long, opcode, to, In(from));
                code.add(times as u32 as u64 & ((1 << (8 * count)) - 1), count);
                return self.put(code);
            }
        }
        if times < 0 {
            self.with(Long, SINGLE, NEGATE, In(to));
        }
    }

    fn shift(&mut self, way: u8, size: Size, to: u8, by: u32) {
        let mut code = Self::start(size, SHIFT, way, In(to));
        code.add(by.into(), 1);
        self.put(code);
    }

    /// Compares the sum of a register and a number with 0, as a cell.
    fn compare_sum(&mut self, value: u8, plus: u32, trimmed: bool) {
        let size = if trimmed { Long } else { self.size() };
        let wanted = self.signed(plus.wrapping_neg());
        if wanted == 0 {
            self.with(size, TEST | u32::from(size != Byte), value, In(value));
        } else if self.scale != 1 {
            self.calculate_number(COMPARE, self.size(), In(value), wanted);
        } else if trimmed {
            self.calculate_number(COMPARE, Long, In(value), self.trimmed(wanted as u32) as i32);
        } else {
            self.sum(A, value, plus);
            self.with(Word, TEST | 1, A, In(A));
        }
    }

    #[cfg_attr(sections, unsafe(link_section = env!("DRAFT_SECTION")))]
    fn jump_if(&mut self, condition: u8) -> Jump {
        let mut code = Bytes { bytes: 0, count: 0 };
        code.add(0x800f | u64::from(condition) << 8, 6);
        self.put(code);
        Jump(self.position() - 4)
    }

    /// Compares two places on the tape.
    fn compare(&mut self, a: u8, b: Operand) {
        self.calculate_from(COMPARE, Quad, a, b);
    }

    /// `to = from` if that's true after a comparison.
    fn choose(&mut self, condition: u8, size: Size, to: u8, from: u8) {
        self.with(size, CHOOSE | u32::from(condition), to, In(from));
    }

    fn push(&mut self, register: u8) {
        if register >= 8 {
            self.emit(0x41);
        }
        self.emit(0x50 | register & 7);
    }

    fn pop(&mut self, register: u8) {
        if register >= 8 {
            self.emit(0x41);
        }
        self.emit(0x58 | register & 7);
    }

    fn return_now(&mut self) {
        self.emit(0xc3);
    }

    fn address(&mut self, to: u8, address: usize) {
        debug_assert!(to < 8);
        self.emit(0x48);
        self.short(0xb8 | to, address as u64, 8);
    }

    fn call(&mut self, function: usize) {
        self.address(A, function);
        self.with(Long, 0xff, CALL, In(A));
    }

    fn call_place(&mut self) -> Jump {
        self.short(CALL_PLACE, 0, 4);
        Jump(self.position() - 4)
    }

    fn counter(counter: usize) -> Operand {
        At(COUNTERS, 4 * counter as i32)
    }

    /// Takes the next byte if the stack is this much deeper than usual.
    #[cfg_attr(sections, unsafe(link_section = env!("DRAFT_SECTION")))]
    fn take_below(&mut self, deeper: i32, to: Register, [io, next]: [usize; 2]) -> Jump {
        let (io, next) = (io as i32, next as i32);
        let (shared, aside) = (deeper + SHARED, deeper + ASIDE);
        // The value in D has to stay if there's no byte.
        self.store_on_stack(D, aside);
        self.load_from_stack(D, shared);
        self.with(Quad, LOAD, D, At(D, io));
        self.with(Quad, LOAD, A, At(D, next));
        self.compare(A, At(D, next + 8));
        self.load_from_stack(D, aside);
        let empty = self.jump_if(EQUAL);
        self.load_from_stack(D, shared);
        self.with(Quad, LOAD, D, At(D, io));
        self.calculate_number(ADD, Quad, At(D, next), 1);
        self.with(Long, LOAD_BYTE, to.number(), At(A, 0));
        empty
    }
}

impl Instructions for Assembler<'_> {
    fn load(&mut self, to: Register, at: i32) {
        let from = self.cell(at);
        let opcode = [LOAD_BYTE, LOAD_WORD, LOAD][self.scale as usize];
        self.with(Long, opcode, to.number(), from);
    }

    fn store(&mut self, from: Register, at: i32) {
        let to = self.cell(at);
        let opcode = if self.scale == 0 { STORE_BYTE } else { STORE };
        self.with(self.size(), opcode, from.number(), to);
    }

    fn store_sum(&mut self, from: Register, plus: u32, at: i32) {
        self.sum(A, from.number(), plus);
        self.store(Register(A), at);
    }

    #[cfg_attr(sections, unsafe(link_section = env!("DRAFT_SECTION")))]
    fn store_number(&mut self, number: u32, at: i32) {
        if self.scale == 1 {
            // To read a number of 16 bits takes the processor far longer.
            self.number(A, self.trimmed(number));
            return self.store(Register(A), at);
        }
        let to = self.cell(at);
        let (opcode, count) = if self.scale == 0 {
            (0xc6, 1)
        } else {
            (0xc7, 4)
        };
        let mut code = Self::start(self.size(), opcode, 0, to);
        code.add(self.trimmed(number).into(), count);
        self.put(code);
    }

    fn set(&mut self, to: Register, number: u32) {
        self.number(to.number(), number);
    }

    fn copy(&mut self, to: Register, from: Register) {
        self.pass_cell(to.number(), from.number());
    }

    fn add(&mut self, to: Register, from: Register, plus: u32) {
        self.sum(to.number(), from.number(), plus);
    }

    #[cfg_attr(sections, unsafe(link_section = env!("DRAFT_SECTION")))]
    fn add_times(&mut self, to: Register, sum: Register, from: Register, times: u32) {
        let [to, sum, from] = [to, sum, from].map(Register::number);
        let times = self.signed(times);
        match times {
            1 if to == sum => self.calculate(ADD, Long, In(to), from),
            -1 if to == sum || to != from => {
                if to != sum {
                    self.pass_cell(to, sum);
                }
                self.calculate(SUBTRACT, Long, In(to), from);
            }
            1 | 2 | 4 | 8 => {
                let shift = times.trailing_zeros() as u8;
                self.with(Long, ADDRESS, to, Sum(sum, from, shift, 0));
            }
            _ => {
                self.product(A, from, times);
                if to == sum {
                    self.calculate(ADD, Long, In(to), A);
                } else {
                    self.with(Long, ADDRESS, to, Sum(sum, A, 0, 0));
                }
            }
        }
    }

    fn times(&mut self, to: Register, from: Register, times: u32) {
        self.product(to.number(), from.number(), self.signed(times));
    }

    fn minus(&mut self, to: Register, from: Register, plus: u32) {
        let (to, from) = (to.number(), from.number());
        self.product(to, from, -1);
        self.sum(to, to, plus.wrapping_neg());
    }

    fn trim(&mut self, to: Register, from: Register) {
        let (to, from) = (to.number(), from.number());
        match self.scale {
            0 => self.with(Byte, LOAD_BYTE, to, In(from)),
            1 => self.with(Long, LOAD_WORD, to, In(from)),
            _ if to != from => self.pass_cell(to, from),
            _ => {}
        }
    }

    fn combine(&mut self, bits: Bits, to: Register, a: Register, b: Register) {
        let [to, mut a, mut b] = [to, a, b].map(Register::number);
        if to == b {
            (a, b) = (b, a);
        }
        if to != a {
            self.pass_cell(to, a);
        }
        let what = match bits {
            Bits::And => AND,
            Bits::Or => OR,
            Bits::Xor => CLEAR,
        };
        self.calculate(what, Long, In(to), b);
    }

    fn answer(&mut self, to: Register, value: Register, plus: u32, trimmed: bool) {
        self.compare_sum(value.number(), plus, trimmed);
        self.with(Byte, ANSWER | u32::from(DIFFERENT), 0, In(A));
        self.with(Byte, LOAD_BYTE, to.number(), In(A));
    }

    fn sum_up(&mut self, to: Register, a: Register, b: Register) {
        let [to, a, b] = [to, a, b].map(Register::number);
        self.with(Quad, ADDRESS, to, Sum(a, b, 0, 0));
    }

    fn subtract(&mut self, to: Register, a: Register, b: Register) {
        let [to, a, b] = [to, a, b].map(Register::number);
        self.pass_cell(A, a);
        self.calculate(SUBTRACT, Long, In(A), b);
        self.pass_cell(to, A);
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
        // The sum can have one bit more than a cell.
        let size = if self.scale == 2 { Quad } else { Long };
        self.with(Quad, ADDRESS, A, Sum(a, b, 0, -(minus as i32)));
        if minus != 0 {
            self.calculate_number(SUBTRACT, Long, In(by), minus as i32);
        }
        self.number(D, 0);
        self.with(size, SINGLE, DIVIDE_A, In(by));
        self.pass_cell(result, A);
        self.pass_cell(left, D);
    }

    fn share(&mut self, to: Register, from: Register, by: u32) {
        let (to, from) = (to.number(), from.number());
        if by.is_power_of_two() {
            if to != from {
                self.pass_cell(to, from);
            }
            return self.shift(RIGHT, Long, to, by.trailing_zeros());
        }
        // Multiplies by a fraction that's just large enough, which is faster.
        if self.scale == 2 {
            self.address(A, (u64::MAX / u64::from(by) + 1) as usize);
            self.with(Quad, SINGLE, MULTIPLY_A, In(from));
            self.pass_cell(to, D);
        } else {
            let bits = 16 << self.scale;
            let times = (1_u64 << bits) / u64::from(by) + 1;
            self.number(A, times as u32);
            self.with(Quad, MULTIPLY, A, In(from));
            self.shift(RIGHT, Quad, A, bits);
            self.pass_cell(to, A);
        }
    }

    fn least(&mut self, to: Register, a: Register, b: Register) {
        let [to, mut a, mut b] = [to, a, b].map(Register::number);
        if to == b {
            (a, b) = (b, a);
        }
        if to != a {
            self.pass_cell(to, a);
        }
        self.calculate_from(COMPARE, Long, to, In(b));
        self.choose(AT_LEAST, Long, to, b);
    }

    fn smaller(&mut self, to: Register, from: Register, number: u32) {
        let (to, from) = (to.number(), from.number());
        self.number(A, number);
        self.calculate_from(COMPARE, Long, from, In(A));
        self.choose(LESS, Long, A, from);
        self.pass_cell(to, A);
    }

    fn reduce(&mut self, to: Register, from: Register, number: u32) {
        let (to, from) = (to.number(), from.number());
        if to != from {
            self.pass_cell(to, from);
        }
        self.number(A, 0);
        self.calculate_number(SUBTRACT, Long, In(to), number as i32);
        self.choose(LESS, Long, to, A);
    }

    fn test(&mut self, value: Register, plus: u32, trimmed: bool, zero: bool) -> Jump {
        self.compare_sum(value.number(), plus, trimmed);
        self.jump_if(if zero { EQUAL } else { DIFFERENT })
    }

    fn exceeds(&mut self, sum: Register) -> Jump {
        let sum = sum.number();
        if self.scale == 2 {
            self.pass(A, sum);
            self.shift(RIGHT, Quad, A, 32);
            return self.jump_if(DIFFERENT);
        }
        self.calculate_number(COMPARE, Long, In(sum), self.trimmed(u32::MAX) as i32);
        self.jump_if(MORE)
    }

    fn is_below(&mut self, value: Register, number: u32) -> Jump {
        self.calculate_number(COMPARE, Long, In(value.number()), number as i32);
        self.jump_if(LESS)
    }

    fn is_above(&mut self, value: Register, number: u32) -> Jump {
        self.calculate_number(COMPARE, Long, In(value.number()), number as i32);
        self.jump_if(MORE)
    }

    fn is_less(&mut self, a: Register, b: Register) -> Jump {
        self.calculate_from(COMPARE, Long, a.number(), In(b.number()));
        self.jump_if(LESS)
    }

    fn meet(&mut self, a: Register, b: Register) -> Jump {
        self.with(Long, TEST | 1, a.number(), In(b.number()));
        self.jump_if(DIFFERENT)
    }

    fn jump(&mut self) -> Jump {
        self.short(JUMP_TO, 0, 4);
        Jump(self.position() - 4)
    }

    fn land_at(&mut self, jump: Jump, position: usize) {
        // The distance counts from the end of the jump.
        let distance = position as i64 - (jump.0 + 4) as i64;
        self.failed |= distance.unsigned_abs() >= 1 << 31;
        if let Some(jumps) = &mut self.jumps {
            jumps.push((jump, position));
        }
        let Some(room) = self.code[jump.0 - self.start..].first_chunk_mut() else {
            return;
        };
        *room = (distance as i32).to_le_bytes();
    }

    fn fill(&mut self, mut size: usize) {
        while size > 0 {
            let count = size.min(NOTHING.len());
            let bytes = NOTHING[count - 1].into();
            self.put(Bytes { bytes, count });
            size -= count;
        }
    }

    #[cfg_attr(sections, unsafe(link_section = env!("DRAFT_SECTION")))]
    fn travel(&mut self, by: i32) {
        let bytes = self.distance(by);
        if bytes != 0 {
            self.calculate_number(ADD, Quad, In(POINTER), bytes);
        }
    }

    #[cfg_attr(sections, unsafe(link_section = env!("DRAFT_SECTION")))]
    fn look_for(&mut self, value: u32, at: i32) -> Jump {
        let cell = self.cell(at);
        let wanted = self.signed(value);
        if self.scale == 1 && i8::try_from(wanted).is_err() {
            self.with(Long, LOAD_WORD, A, cell);
            self.calculate_number(COMPARE, Long, In(A), self.trimmed(value) as i32);
        } else {
            self.calculate_number(COMPARE, self.size(), cell, wanted);
        }
        self.jump_if(EQUAL)
    }

    fn change(&mut self, plus: u32, at: i32) {
        let cell = self.cell(at);
        let plus = self.signed(plus);
        if self.scale == 1 && i8::try_from(plus).is_err() {
            self.number(A, plus as u32);
            self.calculate(ADD, Word, cell, A);
        } else {
            self.calculate_number(ADD, self.size(), cell, plus);
        }
    }

    #[cfg_attr(sections, unsafe(link_section = env!("DRAFT_SECTION")))]
    fn check(&mut self, left: Option<i32>, right: Option<i32>, outside: bool) -> Option<Jump> {
        let mut early = None;
        if let Some(left) = left {
            let place = self.place(left);
            self.compare(place, At(STACK, FIRST));
            if right.is_some() {
                early = Some(self.jump_if(LESS));
            }
        }
        let condition = match (left, right) {
            (None, None) => return None,
            (_, None) => LESS,
            (None, Some(right)) => {
                let place = self.place(right);
                self.compare(place, At(STACK, END));
                AT_LEAST
            }
            (Some(_), Some(right)) => {
                // The same condition as above, so that the first jump can lead to
                // the second one: the end comes before the next cell.
                let place = self.place(right.saturating_add(1));
                self.calculate(COMPARE, Quad, At(STACK, END), place);
                LESS
            }
        };
        if let Some(early) = early {
            self.land(early);
        }
        Some(self.jump_if(if outside { condition } else { condition ^ 1 }))
    }

    fn mark(&mut self, to: Register, at: i32) {
        let at = self.distance(at);
        self.with(Quad, ADDRESS, to.number(), At(POINTER, at));
    }

    fn change_place(&mut self, place: Register, value: Register, times: u32) {
        let (place, value) = (At(place.number(), 0), value.number());
        match self.signed(times) {
            1 => self.calculate(ADD, self.size(), place, value),
            -1 => self.calculate(SUBTRACT, self.size(), place, value),
            times => {
                self.product(A, value, times);
                self.calculate(ADD, self.size(), place, A);
            }
        }
    }

    fn go_to(&mut self, place: Register) {
        self.pass(POINTER, place.number());
    }

    fn go_on(&mut self, began: Register, ended: Register) {
        self.compare(POINTER, In(began.number()));
        self.pass(began.number(), POINTER);
        self.choose(EQUAL, Quad, POINTER, ended.number());
    }

    fn go_back(&mut self, to: Register, began: Register, cells: i32, left: bool) {
        let (to, began) = (to.number(), began.number());
        let bytes = self.distance(cells);
        self.with(Quad, ADDRESS, to, At(POINTER, -bytes));
        if cells != 0 {
            self.compare(to, In(began));
            self.choose(if left { AT_LEAST } else { LESS }, Quad, to, began);
        }
    }

    fn is_at(&mut self, place: Register) -> Jump {
        self.compare(POINTER, In(place.number()));
        self.jump_if(EQUAL)
    }

    fn go_beyond(&mut self, place: Register, left: bool) {
        let place = place.number();
        self.compare(place, In(POINTER));
        self.choose(if left { LESS } else { AT_LEAST }, Quad, POINTER, place);
    }

    #[cfg_attr(sections, unsafe(link_section = env!("DRAFT_SECTION")))]
    fn enter(&mut self) {
        for register in SAVED {
            self.push(register);
        }
        self.calculate_number(SUBTRACT, Quad, In(STACK), FRAME);
        self.pass(POINTER, ARGUMENTS[0]);
        for (at, argument) in [FIRST, END, SHARED, ROOM].into_iter().zip(&ARGUMENTS[1..]) {
            self.store_on_stack(*argument, at);
        }
    }

    #[cfg_attr(sections, unsafe(link_section = env!("DRAFT_SECTION")))]
    fn enter_somewhere(&mut self, registers: Range<usize>) {
        self.enter();
        self.pass(COUNTERS, ARGUMENTS[5]);
        self.load_from_stack(A, CURRENT);
        self.with(Long, LOAD, COUNTER, At(A, 0));
        self.load_all(registers);
        self.with(Long, 0xff, GO, At(STACK, PLACE));
    }

    fn finish(&mut self) {
        self.pass(A, POINTER);
        self.exit();
    }

    #[cfg_attr(sections, unsafe(link_section = env!("DRAFT_SECTION")))]
    fn exit(&mut self) {
        self.calculate_number(ADD, Quad, In(STACK), FRAME);
        for register in SAVED.into_iter().rev() {
            self.pop(register);
        }
        self.return_now();
    }

    fn hold_counter(&mut self, counter: usize) {
        self.with(Long, LOAD, COUNTER, Self::counter(counter));
    }

    fn drop_counter(&mut self, counter: usize) {
        self.with(Long, STORE, COUNTER, Self::counter(counter));
    }

    fn count_down(&mut self, counter: Option<usize>) {
        let counter = counter.map_or(In(COUNTER), Self::counter);
        self.calculate_number(SUBTRACT, Long, counter, 1);
    }

    #[cfg_attr(sections, unsafe(link_section = env!("DRAFT_SECTION")))]
    fn next_round(&mut self, value: Register, round: usize) {
        let value = value.number();
        let done = self.jump_if(NOT_POSITIVE);
        self.with(Long, TEST | 1, value, In(value));
        let again = self.jump_if(DIFFERENT);
        self.land_at(again, round);
        self.land(done);
    }

    #[cfg_attr(sections, unsafe(link_section = env!("DRAFT_SECTION")))]
    fn call_part(&mut self, place: usize) {
        let call = self.call_place();
        self.land_at(call, place);
    }

    fn begin_part(&mut self) {
        // So the stack is as deep as elsewhere.
        self.pop(RETURN);
    }

    fn end_part(&mut self, after: usize) {
        if after != 0 {
            self.calculate_number(ADD, Quad, In(RETURN), after as i32);
        }
        self.push(RETURN);
        self.return_now();
    }

    fn pass_number(&mut self, number: u32) {
        self.number(ARGUMENTS[2], number);
    }

    #[cfg_attr(sections, unsafe(link_section = env!("DRAFT_SECTION")))]
    fn call_with_number(&mut self, function: usize) {
        self.load_from_stack(ARGUMENTS[0], SHARED);
        self.pass(ARGUMENTS[1], POINTER);
        self.call(function);
    }

    #[cfg_attr(sections, unsafe(link_section = env!("DRAFT_SECTION")))]
    fn call_with_numbers(&mut self, function: usize, numbers: [u32; 3]) {
        self.pass(ARGUMENTS[0], POINTER);
        for (&register, number) in ARGUMENTS[1..].iter().zip(numbers) {
            self.number(register, number);
        }
        self.call(function);
    }

    #[cfg_attr(sections, unsafe(link_section = env!("DRAFT_SECTION")))]
    fn call_to_travel(&mut self, function: usize, by: i32, wanted: u32, last: i32) {
        self.pass(ARGUMENTS[0], POINTER);
        self.number(ARGUMENTS[1], by as u32);
        self.load_from_stack(ARGUMENTS[2], FIRST);
        self.load_from_stack(ARGUMENTS[3], END);
        let last = self.distance(last);
        if last != 0 {
            self.calculate_number(ADD, Quad, In(ARGUMENTS[3]), last);
        }
        self.number(ARGUMENTS[4], wanted);
        self.call(function);
        self.arrive();
    }

    fn call_to_find(&mut self, function: usize) {
        self.pass(ARGUMENTS[0], POINTER);
        self.call(function);
        self.arrive();
    }

    fn returned(&mut self, number: u32) -> Jump {
        if number == 0 {
            self.with(Quad, TEST | 1, A, In(A));
        } else {
            self.calculate_number(COMPARE, Quad, In(A), number as i32);
        }
        self.jump_if(EQUAL)
    }

    fn arrive(&mut self) {
        self.pass(POINTER, A);
    }

    #[cfg_attr(sections, unsafe(link_section = env!("DRAFT_SECTION")))]
    fn print(&mut self) -> Jump {
        // D has the value, but the room's address needs a register too.
        self.store_on_stack(D, ASIDE);
        self.load_from_stack(D, ROOM);
        self.with(Quad, LOAD, A, At(D, 0));
        self.compare(A, At(D, 8));
        self.load_from_stack(D, ASIDE);
        let full = self.jump_if(AT_LEAST);
        self.with(Byte, STORE_BYTE, D, At(A, 0));
        self.calculate_number(ADD, Quad, In(A), 1);
        self.load_from_stack(D, ROOM);
        self.with(Quad, STORE, A, At(D, 0));
        full
    }

    fn take(&mut self, to: Register, input: [usize; 2]) -> Jump {
        self.take_below(0, to, input)
    }

    fn take_and_return(&mut self, to: Register, input: [usize; 2]) -> Jump {
        let empty = self.take_below(8, to, input);
        self.return_now();
        empty
    }

    #[cfg_attr(sections, unsafe(link_section = env!("DRAFT_SECTION")))]
    fn call_with_value(&mut self, function: usize) -> Jump {
        self.address(A, function);
        self.call_place()
    }

    fn receive(&mut self, to: Register) {
        self.with(Long, ADDRESS, to.number(), At(A, -1));
    }

    #[cfg_attr(sections, unsafe(link_section = env!("DRAFT_SECTION")))]
    fn keep_registers(&mut self) {
        for register in LOST {
            self.push(register);
        }
        // The stack also has the address where this returns to.
        let deeper = 8 * (LOST.len() as i32 + 1);
        self.load_from_stack(ARGUMENTS[0], deeper + SHARED);
        self.pass_cell(ARGUMENTS[1], D);
        self.with(Long, 0xff, CALL, In(A));
        for register in LOST.into_iter().rev() {
            self.pop(register);
        }
        self.return_now();
    }
}

impl Assembler<'_> {
    /// The register with the address of the cell at this distance.
    fn place(&mut self, at: i32) -> u8 {
        if at == 0 {
            return POINTER;
        }
        let at = self.distance(at);
        self.with(Quad, ADDRESS, A, At(POINTER, at));
        A
    }
}

/// Uses the short form of all jumps that don't lead far. They come with the
/// positions where they lead. Returns how much code is left.
pub fn shorten(code: &mut [Unit], mut jumps: Vec<(Jump, usize)>) -> usize {
    jumps.sort_unstable_by_key(|(jump, _)| jump.0);
    let (mut next, mut gains) = (Vec::new(), Vec::new());
    for &(jump, to) in &jumps {
        // The first jump after the place where this one leads.
        next.push(jumps.partition_point(|(other, _)| other.0 < to));
        gains.push(match code[jump.0 - 1] {
            CALL_PLACE => 0,
            JUMP_TO => JUMP - 2,
            // If that depends on a condition, it's two bytes.
            _ => JUMP - 1,
        });
    }
    // How much shorter the code before each jump gets.
    let mut before = vec![0; jumps.len() + 1];
    let distance = |i: usize, before: &[usize]| {
        let (jump, to) = jumps[i];
        (to - before[next[i]]) as i32 - (jump.0 + 4 - before[i + 1]) as i32
    };
    loop {
        for (i, gain) in gains.iter().enumerate() {
            before[i + 1] = before[i] + gain;
        }
        let mut all = true;
        for (i, gain) in gains.iter_mut().enumerate() {
            if *gain > 0 && i8::try_from(distance(i, &before)).is_err() {
                // That takes some others further apart as well.
                (*gain, all) = (0, false);
            }
        }
        if all {
            break;
        }
    }
    let (mut from, mut to) = (0, 0);
    for (i, &(jump, _)) in jumps.iter().enumerate() {
        let distance = distance(i, &before);
        let (end, short) = (jump.0 + 4, gains[i] > 0);
        let start = if short { end - gains[i] - 2 } else { jump.0 };
        code.copy_within(from..start, to);
        to += start - from;
        if short {
            code[to] = match code[jump.0 - 1] {
                JUMP_TO => 0xeb,
                condition => condition - 0x10,
            };
            code[to + 1] = distance as u8;
            to += 2;
        } else {
            code[to..to + 4].copy_from_slice(&distance.to_le_bytes());
            to += 4;
        }
        from = end;
    }
    code.copy_within(from.., to);
    to + code.len() - from
}

/// The processor notices by itself that code has changed.
///
/// # Safety
///
/// There's nothing to keep to.
#[cfg(target_os = "linux")]
pub unsafe fn renew(_: *mut u8, _: usize) {}
