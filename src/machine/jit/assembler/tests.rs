//! Runs single instructions and compares what they do with what they should do. Most
//! programs only need a few registers and small numbers, so they'd miss a lot.

use super::super::memory::Memory;
use super::super::native;
use super::{Assembler, Bits, Instructions, Jump, REACH, Register};

/// How often to try each instruction with each size of a cell.
const TIMES: usize = 200;
/// How many numbers of 32 bits the tape has. The pointer begins in the middle.
const SIZE: usize = 1 << 15;
const HERE: usize = SIZE / 2;
/// Numbers and distances at the edges of what cells and instructions can hold.
const NUMBERS: [u32; 25] = [
    0, 1, 2, 3, 5, 100, 127, 128, 129, 254, 255, 256, 0xfff, 0x1000, 0x7fff, 0x8000, 0xfffe,
    0xffff, 0x10000, 0xffffff, 0x1000000, 0x7fffffff, 0x80000000, 0xffffff80, 0xffffffff,
];
const DISTANCES: [i32; 13] = [
    -9000, -4096, -257, -256, -33, -1, 0, 1, 32, 255, 4095, 4096, 9000,
];

/// The same as the type of compiled code, which doesn't need what's shared here.
type Code = native!(unsafe fn(*mut u8, *mut u8, *mut u8, usize, usize) -> *mut u8);

/// Writes the code for a case, and what should come out of it.
type Write<T = ()> = fn(&mut Assembler, &Case) -> T;
type Wanted<T> = fn(&Case) -> T;

/// One way to use an instruction.
#[derive(Debug)]
struct Case {
    scale: u32,
    /// All bits of a cell.
    mask: u32,
    /// What all registers hold.
    values: [u32; Register::COUNT],
    to: Register,
    a: Register,
    b: Register,
    number: u32,
    /// Two distances from the pointer, which are often the same or nearly.
    at: i32,
    other: i32,
}

impl Case {
    fn a(&self) -> u32 {
        self.values[self.a.index()]
    }

    fn b(&self) -> u32 {
        self.values[self.b.index()]
    }

    /// Whether a number is 0 for a cell.
    fn is_zero(&self, number: u32) -> bool {
        number & self.mask == 0
    }
}

/// Makes up cases and runs them.
struct Trial {
    seed: u64,
    tape: Vec<u32>,
}

impl Trial {
    fn new() -> Self {
        Self {
            seed: 0x9e37_79b9_7f4a_7c15,
            tape: vec![0; SIZE],
        }
    }

    fn below(&mut self, limit: usize) -> usize {
        self.seed ^= self.seed << 13;
        self.seed ^= self.seed >> 7;
        self.seed ^= self.seed << 17;
        (self.seed >> 32) as usize % limit
    }

    fn number(&mut self) -> u32 {
        match self.below(4) {
            0 => self.below(1 << 32) as u32,
            _ => NUMBERS[self.below(NUMBERS.len())],
        }
    }

    /// The registers can be the same, unless they have to be different ones. Their
    /// values may have to be trimmed.
    fn case(&mut self, scale: u32, trimmed: bool, different: bool) -> Case {
        let mask = u32::MAX >> (32 - (8 << scale));
        let mut registers = [(); 3].map(|()| self.below(Register::COUNT));
        for i in 1..3 {
            if !different && self.below(3) == 0 {
                registers[i] = registers[self.below(i)];
            }
            while different && registers[..i].contains(&registers[i]) {
                registers[i] = self.below(Register::COUNT);
            }
        }
        let [to, a, b] = registers.map(Register::new);
        let mut values = [0; Register::COUNT];
        for value in &mut values {
            *value = self.number() & if trimmed { mask } else { u32::MAX };
        }
        if self.below(4) == 0 {
            values[b.index()] = values[a.index()];
        }
        let value = values[a.index()];
        let number = match self.below(6) {
            0 => value,
            1 => value.wrapping_neg(),
            _ => self.number(),
        };
        let at = DISTANCES[self.below(DISTANCES.len())];
        let other = match self.below(3) {
            0 => DISTANCES[self.below(DISTANCES.len())],
            1 => at,
            _ => at + self.below(3) as i32 - 1,
        };
        Case {
            scale,
            mask,
            values,
            to,
            a,
            b,
            number,
            at,
            other,
        }
    }

    /// Runs some code on a tape that has only the cells from `first` up to `end`,
    /// counted from the pointer. Returns how far it has moved that, or nothing if
    /// there's no code for it.
    fn run(
        &mut self,
        scale: u32,
        ends: [i32; 2],
        write: impl FnOnce(&mut Assembler),
    ) -> Option<i32> {
        let mut memory = Memory::new().unwrap();
        let (address, ()) = memory.add(|room| {
            let mut code = Assembler::new(scale, room);
            code.enter();
            write(&mut code);
            code.finish();
            Some((code.count()?, ()))
        })?;
        let start = self.tape.as_mut_ptr().wrapping_add(HERE).cast::<u8>();
        let [first, end] = ends.map(|at| start.wrapping_offset((at as isize) << scale));
        // SAFETY: the code only works with cells of the tape.
        let now = unsafe {
            let code = std::mem::transmute::<usize, Code>(address);
            code(start, first, end, 0, 0)
        };
        let bytes = now.addr().wrapping_sub(start.addr()) as isize;
        Some(i32::try_from(bytes >> scale).unwrap())
    }

    /// Runs an instruction with the values of a case in the registers, and returns
    /// what they hold after that. One that holds more than 32 bits doesn't count.
    fn calculate(
        &mut self,
        case: &Case,
        write: impl FnOnce(&mut Assembler),
    ) -> [u32; Register::COUNT] {
        // The values come from the beginning of the tape and go back there.
        self.tape[..Register::COUNT].copy_from_slice(&case.values);
        let all = || (0..Register::COUNT).map(|i| (Register::new(i), i as i32 - HERE as i32));
        let end = self.run(2, [0, 0], |code| {
            all().for_each(|(register, at)| code.load(register, at));
            code.scale = case.scale;
            write(code);
            code.scale = 2;
            all().for_each(|(register, at)| {
                let more = code.exceeds(register);
                code.store(register, at);
                code.land(more);
            });
        });
        assert_eq!(end, Some(0));
        let mut values = [0; Register::COUNT];
        values.copy_from_slice(&self.tape[..Register::COUNT]);
        self.tape[..Register::COUNT].fill(0);
        values
    }

    /// Fills the cells around a place, and returns what they hold together.
    fn fill(&mut self, scale: u32, at: i32) -> Vec<u32> {
        let place = HERE.wrapping_add_signed(((at as isize) << scale) >> 2);
        for near in place - 2..place + 3 {
            self.tape[near] = self.number();
        }
        self.tape.clone()
    }
}

/// The value of a cell this far from the pointer.
fn cell(tape: &[u32], scale: u32, at: i32) -> u32 {
    let bytes = (at as isize) << scale;
    let number = tape[HERE.wrapping_add_signed(bytes >> 2)];
    number >> (8 * (bytes & 3)) & (u32::MAX >> (32 - (8 << scale)))
}

fn set_cell(tape: &mut [u32], scale: u32, at: i32, value: u32) {
    let bytes = (at as isize) << scale;
    let (number, shift) = (HERE.wrapping_add_signed(bytes >> 2), 8 * (bytes & 3));
    let mask = (u32::MAX >> (32 - (8 << scale))) << shift;
    tape[number] = tape[number] & !mask | value << shift & mask;
}

#[test]
fn calculations_change_nothing_but_their_result() {
    // Each instruction and its result. Most of them work with any values, and then
    // all bits of the result count or only those that a cell has.
    let [any, exact, trimmed] = [(false, false), (false, true), (true, true)];
    let all: &[((bool, bool), Write, Wanted<u32>)] = &[
        (exact, |code, c| code.set(c.to, c.number), |c| c.number),
        (exact, |code, c| code.copy(c.to, c.a), |c| c.a()),
        (
            any,
            |code, c| code.add(c.to, c.a, c.number),
            |c| c.a().wrapping_add(c.number),
        ),
        (
            any,
            |code, c| code.add_times(c.to, c.a, c.b, c.number),
            |c| c.a().wrapping_add(c.b().wrapping_mul(c.number)),
        ),
        (
            any,
            |code, c| code.times(c.to, c.a, c.number),
            |c| c.a().wrapping_mul(c.number),
        ),
        (
            any,
            |code, c| code.minus(c.to, c.a, c.number),
            |c| c.a().wrapping_add(c.number).wrapping_neg(),
        ),
        (exact, |code, c| code.trim(c.to, c.a), |c| c.a() & c.mask),
        (
            exact,
            |code, c| code.combine(Bits::And, c.to, c.a, c.b),
            |c| c.a() & c.b(),
        ),
        (
            exact,
            |code, c| code.combine(Bits::Or, c.to, c.a, c.b),
            |c| c.a() | c.b(),
        ),
        (
            exact,
            |code, c| code.combine(Bits::Xor, c.to, c.a, c.b),
            |c| c.a() ^ c.b(),
        ),
        (
            exact,
            |code, c| code.answer(c.to, c.a, c.number, false),
            |c| u32::from(!c.is_zero(c.a().wrapping_add(c.number))),
        ),
        (
            trimmed,
            |code, c| code.answer(c.to, c.a, c.number, true),
            |c| u32::from(!c.is_zero(c.a().wrapping_add(c.number))),
        ),
        (
            trimmed,
            |code, c| code.share(c.to, c.a, (c.number & c.mask).max(1)),
            |c| c.a() / (c.number & c.mask).max(1),
        ),
        (
            trimmed,
            |code, c| code.least(c.to, c.a, c.b),
            |c| c.a().min(c.b()),
        ),
        (
            trimmed,
            |code, c| code.smaller(c.to, c.a, c.number),
            |c| c.a().min(c.number),
        ),
        (
            trimmed,
            |code, c| code.reduce(c.to, c.a, c.number),
            |c| c.a().saturating_sub(c.number),
        ),
    ];
    let mut trial = Trial::new();
    for (i, &((before, after), write, result)) in all.iter().enumerate() {
        for scale in (0..3).flat_map(|scale| [scale; TIMES]) {
            let case = trial.case(scale, before, false);
            let mut values = trial.calculate(&case, |code| write(code, &case));
            let mut wanted = case.values;
            wanted[case.to.index()] = result(&case);
            if !after {
                values[case.to.index()] &= case.mask;
                wanted[case.to.index()] &= case.mask;
            }
            assert_eq!(values, wanted, "{i} with {case:?}");
        }
    }
}

/// The compiler counts on a few more things.
#[test]
fn small_numbers_stay_trimmed() {
    let mut trial = Trial::new();
    for scale in (0..3).flat_map(|scale| [scale; TIMES]) {
        // Counting down anything but 0.
        let mut case = trial.case(scale, true, false);
        case.values[case.a.index()] = case.a().max(1);
        let values = trial.calculate(&case, |code| code.add(case.to, case.a, case.mask));
        assert_eq!(values[case.to.index()], case.a() - 1, "{case:?}");
        // The opposite of 0 or 1.
        case.values[case.a.index()] = trial.below(2) as u32;
        let values = trial.calculate(&case, |code| code.minus(case.to, case.a, case.mask));
        assert_eq!(values[case.to.index()], 1 - case.a(), "{case:?}");
        // What's left of a value.
        let mut case = trial.case(scale, true, false);
        if case.b() > case.a() {
            (case.a, case.b) = (case.b, case.a);
        }
        let values = trial.calculate(&case, |code| code.subtract(case.to, case.a, case.b));
        assert_eq!(values[case.to.index()], case.a() - case.b(), "{case:?}");
    }
}

#[test]
fn some_instructions_leave_the_spare_register_alone() {
    let all: &[Write] = &[
        |code, c| code.set(c.b, c.number),
        |code, c| code.copy(c.b, c.a),
        |code, c| code.add(c.b, c.a, c.number),
    ];
    let mut trial = Trial::new();
    for write in all {
        for scale in (0..3).flat_map(|scale| [scale; TIMES]) {
            let case = trial.case(scale, false, true);
            let values = trial.calculate(&case, |code| {
                code.copy(Register::SPARE, case.a);
                write(code, &case);
                code.add(case.to, Register::SPARE, 1);
            });
            let value = values[case.to.index()].wrapping_sub(case.a());
            assert_eq!(value & case.mask, 1, "{case:?}");
        }
    }
}

#[test]
fn sums_can_be_more_than_fits_in_a_cell() {
    let mut trial = Trial::new();
    for scale in (0..3).flat_map(|scale| [scale; TIMES]) {
        let mut case = trial.case(scale, true, true);
        let Case { to, a, b, mask, .. } = case;
        case.values[a.index()] = case.a().max(1);
        let values = trial.calculate(&case, |code| {
            code.sum_up(to, a, b);
            let jump = code.exceeds(to);
            code.set(a, 0);
            code.land(jump);
        });
        let wanted = match case.a().checked_add(case.b()) {
            Some(sum) if sum <= mask => 0,
            _ => case.a(),
        };
        assert_eq!(values[a.index()], wanted, "{case:?}");
    }
}

#[test]
fn divisions_have_the_right_result_and_rest() {
    let mut trial = Trial::new();
    for scale in (0..3).flat_map(|scale| [scale; 3 * TIMES]) {
        let mut case = trial.case(scale, true, true);
        let Case { to, a, b, .. } = case;
        let mut free = (0..Register::COUNT).map(Register::new);
        let [by, left] = [(); 2].map(|()| free.find(|other| ![to, a, b].contains(other)).unwrap());
        // One number isn't 0, the other one is what another division has left, and
        // the divisor is more than what's taken away from it.
        let (divisor, minus) = (case.values[by.index()].max(2), trial.below(2) as u32);
        case.values[by.index()] = divisor;
        case.values[a.index()] = case.a().max(1);
        case.values[b.index()] = case.b() % divisor;
        let values = trial.calculate(&case, |code| code.divide([to, left], [a, b], minus, by));
        let sum = u64::from(case.a()) + u64::from(case.b()) - u64::from(minus);
        let divisor = divisor - minus;
        let mut wanted = case.values;
        wanted[by.index()] = divisor;
        wanted[left.index()] = (sum % u64::from(divisor)) as u32;
        wanted[to.index()] = (sum / u64::from(divisor)) as u32;
        assert_eq!(values, wanted, "{case:?} and {minus}");
    }
}

#[test]
fn jumps_are_only_taken_if_they_should_be() {
    // Each instruction, whether it needs trimmed values, and when it jumps.
    let all: &[(bool, Write<Jump>, Wanted<bool>)] = &[
        (
            false,
            |code, c| code.test(c.a, c.number, false, true),
            |c| c.is_zero(c.a().wrapping_add(c.number)),
        ),
        (
            false,
            |code, c| code.test(c.a, c.number, false, false),
            |c| !c.is_zero(c.a().wrapping_add(c.number)),
        ),
        (
            true,
            |code, c| code.test(c.a, c.number, true, true),
            |c| c.is_zero(c.a().wrapping_add(c.number)),
        ),
        (
            true,
            |code, c| code.test(c.a, c.number, true, false),
            |c| !c.is_zero(c.a().wrapping_add(c.number)),
        ),
        (
            true,
            |code, c| code.is_below(c.a, c.number & 0xfff),
            |c| c.a() < c.number & 0xfff,
        ),
        (
            false,
            |code, c| code.is_above(c.a, c.number),
            |c| c.a() > c.number,
        ),
        (true, |code, c| code.is_less(c.a, c.b), |c| c.a() < c.b()),
        (false, |code, c| code.meet(c.a, c.b), |c| c.a() & c.b() != 0),
    ];
    let mut trial = Trial::new();
    for (i, &(trimmed, write, is_taken)) in all.iter().enumerate() {
        let mut taken = 0;
        for scale in (0..3).flat_map(|scale| [scale; TIMES]) {
            let case = trial.case(scale, trimmed, true);
            let values = trial.calculate(&case, |code| {
                code.set(case.to, 1);
                let jump = write(code, &case);
                code.set(case.to, 0);
                code.land(jump);
            });
            let mut wanted = case.values;
            wanted[case.to.index()] = is_taken(&case).into();
            assert_eq!(values, wanted, "{i} with {case:?}");
            taken += values[case.to.index()];
        }
        assert!((20..580).contains(&taken), "{i} was taken {taken} times");
    }
}

#[test]
fn jumps_can_lead_back_to_a_round() {
    let mut trial = Trial::new();
    for scale in (0..3).flat_map(|scale| [scale; TIMES]) {
        let mut case = trial.case(scale, true, true);
        let Case { to, a, b, mask, .. } = case;
        let (rounds, before) = (1 + trial.below(9) as u32, trial.below(5));
        (case.values[to.index()], case.values[a.index()]) = (0, rounds);
        let values = trial.calculate(&case, |code| {
            (0..before).for_each(|_| code.add(b, b, case.number));
            code.align();
            let round = code.position();
            code.add_times(to, to, a, 1);
            code.add(a, a, mask);
            let again = match before {
                0 | 1 => code.test(a, 0, true, false),
                _ => code.is_above(a, 0),
            };
            code.land_at(again, round);
        });
        let sum = rounds * (rounds + 1) / 2;
        assert_eq!(
            (values[to.index()], values[a.index()]),
            (sum, 0),
            "{case:?}"
        );
    }
}

#[test]
fn jumps_that_are_too_far_count_as_failed() {
    for (position, works) in [(REACH - 100, true), (4 * REACH, false)] {
        let mut room = [Default::default(); 100];
        let mut code = Assembler::new(0, &mut room);
        let jump = code.look_for(0, 0);
        code.land_at(jump, position);
        assert_eq!(code.count().is_some(), works);
    }
}

#[test]
fn cells_change_one_at_a_time() {
    // Each instruction and what the cell holds after that.
    type Changed = fn(&Case, u32) -> u32;
    let all: &[(Write, Changed)] = &[
        (|code, c| code.store(c.a, c.at), |c, _| c.a()),
        (
            |code, c| code.store_sum(c.a, c.number, c.at),
            |c, _| c.a().wrapping_add(c.number),
        ),
        (|code, c| code.store_number(c.number, c.at), |c, _| c.number),
        (
            |code, c| {
                let found = code.look_for(c.b() & c.mask, c.at);
                code.change(c.number, c.at);
                code.land(found);
            },
            |c, cell| {
                if c.is_zero(cell.wrapping_sub(c.b())) {
                    cell
                } else {
                    cell.wrapping_add(c.number)
                }
            },
        ),
        (
            |code, c| {
                code.mark(c.to, c.at);
                code.change_place(c.to, c.a, c.number);
            },
            |c, cell| cell.wrapping_add(c.a().wrapping_mul(c.number)),
        ),
    ];
    let mut trial = Trial::new();
    for (i, &(write, result)) in all.iter().enumerate() {
        for scale in (0..3).flat_map(|scale| [scale; TIMES]) {
            let case = trial.case(scale, false, true);
            let mut wanted = trial.fill(scale, case.at);
            if trial.below(3) == 0 {
                // One that the search finds.
                set_cell(&mut wanted, scale, case.at, case.b());
                trial.tape.copy_from_slice(&wanted);
            }
            let before = cell(&wanted, scale, case.at);
            set_cell(&mut wanted, scale, case.at, result(&case, before));
            let mut values = trial.calculate(&case, |code| write(code, &case));
            values[case.to.index()] = case.values[case.to.index()];
            assert_eq!(values, case.values, "{i} with {case:?}");
            assert!(trial.tape == wanted, "{i} with {before} and {case:?}");
            // The same cell, loaded.
            let values = trial.calculate(&case, |code| code.load(case.to, case.at));
            let mut loaded = case.values;
            loaded[case.to.index()] = cell(&wanted, scale, case.at);
            assert_eq!(values, loaded, "{case:?}");
            trial.tape.fill(0);
        }
    }
}

#[test]
fn the_pointer_goes_where_it_should() {
    // Each of these ends with a pointer that's this far away.
    let all: &[(Write, Wanted<i32>)] = &[
        (|code, c| code.travel(c.at), |c| c.at),
        (
            |code, c| {
                code.mark(c.a, c.at);
                code.travel(c.other);
                code.go_to(c.a);
            },
            |c| c.at,
        ),
        (
            |code, c| {
                code.mark(c.a, c.at);
                code.travel(c.other);
                let there = code.is_at(c.a);
                code.travel(7);
                code.land(there);
            },
            |c| c.other + if c.at == c.other { 0 } else { 7 },
        ),
        // Only if it's further.
        (
            |code, c| {
                code.mark(c.a, c.at);
                code.travel(c.other);
                code.go_beyond(c.a, true);
            },
            |c| c.at.min(c.other),
        ),
        (
            |code, c| {
                code.mark(c.a, c.at);
                code.travel(c.other);
                code.go_beyond(c.a, false);
            },
            |c| c.at.max(c.other),
        ),
        // To `ended`, which is 5 cells away, if it's at `began`.
        (
            |code, c| {
                code.mark(c.a, c.at);
                code.mark(c.b, 5);
                code.travel(c.other);
                code.go_on(c.a, c.b);
            },
            |c| if c.at == c.other { 5 } else { c.other },
        ),
        // That's where it was before.
        (
            |code, c| {
                code.mark(c.a, c.at);
                code.mark(c.b, 5);
                code.travel(c.other);
                code.go_on(c.a, c.b);
                code.go_to(c.a);
            },
            |c| c.other,
        ),
        // Three cells back, but not before `began`. Or none.
        (
            |code, c| {
                code.mark(c.a, c.at);
                code.travel(c.other);
                code.go_back(c.b, c.a, -3, true);
                code.go_to(c.b);
            },
            |c| c.at.min(c.other + 3),
        ),
        (
            |code, c| {
                code.mark(c.a, c.at);
                code.travel(c.other);
                code.go_back(c.b, c.a, 3, false);
                code.go_to(c.b);
            },
            |c| c.at.max(c.other - 3),
        ),
        (
            |code, c| {
                code.mark(c.a, c.at);
                code.travel(c.other);
                code.go_back(c.b, c.a, 0, true);
                code.go_to(c.b);
            },
            |c| c.other,
        ),
    ];
    let mut trial = Trial::new();
    for (i, &(write, result)) in all.iter().enumerate() {
        for scale in (0..3).flat_map(|scale| [scale; TIMES]) {
            let case = trial.case(scale, false, true);
            let end = trial.run(scale, [0, 0], |code| write(code, &case));
            assert_eq!(end, Some(result(&case)), "{i} with {case:?}");
        }
    }
    // A step also looks at the cell where it ends.
    for scale in (0..3).flat_map(|scale| [scale; TIMES]) {
        let case = trial.case(scale, false, true);
        let value = [0, case.number][trial.below(2)];
        set_cell(&mut trial.tape, scale, case.at, value);
        let end = trial.run(scale, [0, 0], |code| {
            let zero = code.step(case.at);
            code.travel(7);
            code.land(zero);
        });
        let more = if case.is_zero(value) { 0 } else { 7 };
        assert_eq!(end, Some(case.at + more), "{value} and {case:?}");
        set_cell(&mut trial.tape, scale, case.at, 0);
    }
}

#[test]
fn a_long_way_has_the_right_length_or_no_code() {
    let mut trial = Trial::new();
    for scale in 0..3 {
        for bits in 10..31 {
            for by in [-1, 1].map(|way| way * (1 << bits)) {
                for by in [by - 1, by, by + 1] {
                    let end = trial.run(scale, [0, 0], |code| code.travel(by));
                    assert!(end.is_none_or(|end| end == by), "{end:?} and not {by}");
                    assert!(end.is_some() || bits > 20, "no code for {by}");
                }
            }
        }
    }
}

#[test]
fn checks_know_where_the_tape_ends() {
    let mut trial = Trial::new();
    let mut counts = [0; 2];
    for scale in (0..3).flat_map(|scale| [scale; 5 * TIMES]) {
        // The pointer is on the tape, and some distances lead right to its ends.
        let case = trial.case(scale, false, false);
        let times = [1, 400][trial.below(2)];
        let (left, right) = (case.at.min(case.other), case.at.max(case.other));
        let (left, right) = (left * times, right * times);
        let first = (left + trial.below(3) as i32 - 1).min(0);
        let end = (right + trial.below(3) as i32).max(1);
        let sides = trial.below(3);
        let left = (sides != 1).then_some(left);
        let right = (sides != 2).then_some(right);
        let is_outside =
            left.is_some_and(|left| left < first) || right.is_some_and(|right| right >= end);
        for outside in [false, true] {
            let now = trial.run(scale, [first, end], |code| {
                let jump = code.check(left, right, outside).unwrap();
                code.travel(7);
                code.land(jump);
            });
            let taken = now.unwrap() == 0;
            assert_eq!(
                taken,
                is_outside == outside,
                "{left:?} and {right:?} from {first} to {end}"
            );
        }
        counts[usize::from(is_outside)] += 1;
    }
    assert!(counts.iter().all(|&count| count > 100), "{counts:?}");
}

#[test]
fn code_without_enough_room_counts_as_failed() {
    let write = |room: &mut [_]| {
        let mut code = Assembler::new(1, room);
        let [a, b] = [0, Register::COUNT - 1].map(Register::new);
        code.enter();
        let round = code.position();
        code.load(a, -1);
        let end = code.test(a, 0, true, true);
        code.add_times(b, a, b, 1000);
        code.store_number(0x1234, 300);
        let again = code.is_less(a, b);
        code.land_at(again, round);
        code.land(end);
        code.finish();
        code.count()
    };
    let mut all = [Default::default(); 1000];
    let count = write(&mut all).unwrap();
    for size in Memory::ALIGNMENT / size_of_val(&all[0])..count {
        assert_eq!(write(&mut vec![Default::default(); size]), None);
    }
    let mut same = vec![Default::default(); count];
    assert_eq!(write(&mut same), Some(count));
    assert!(same == all[..count]);
}
