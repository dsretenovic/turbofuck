//! Writes machine code.
//!
//! The rest of the JIT works with the names below and doesn't know which
//! processor it's for. What's the same for all of them is an [`Assembler`]. Each
//! one has a file with its registers and [`Instructions`], and that's `arch`.
//!
//! A register holds a cell's value in its low bits. The bits above the size of a
//! cell can be anything, unless it's trimmed.

#[cfg_attr(target_arch = "aarch64", path = "arm64.rs")]
#[cfg_attr(target_arch = "x86_64", path = "x86_64.rs")]
mod arch;

use std::ops::Range;

#[cfg(target_os = "linux")]
pub use arch::renew;
pub use arch::{REACH, Unit};

/// As much code as a jump to any place takes.
pub type Patch = [Unit; arch::JUMP];

/// A register for the value of a cell, or for a place on the tape.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Register(
    /// The processor's number for it.
    u8,
);

impl Register {
    /// How many there are.
    pub const COUNT: usize = arch::COUNT;
    /// Those from here on keep what they hold when a function is called.
    pub const KEPT: usize = arch::KEPT;
    /// A draft can only use those before this one. Its counters are in others.
    pub const DRAFT: usize = arch::DRAFT;
    /// One more, for exchanging two of the others. Only [`Instructions::set`],
    /// [`Instructions::copy`] and [`Instructions::add`] leave it alone.
    pub const SPARE: Self = Self(arch::SPARE);
    /// Takes a value to a function or back, and to the engine at the end of a
    /// draft. May be the same as `SPARE`.
    pub const PASSED: Self = Self(arch::PASSED);

    pub const fn new(index: usize) -> Self {
        Self(arch::number(index))
    }

    pub const fn index(self) -> usize {
        arch::index(self.0)
    }
}

/// A jump to a place that isn't known yet.
#[derive(Clone, Copy, Debug)]
pub struct Jump(usize);

/// Where each round of a loop begins and with which code, and where the code
/// goes on after the loop.
pub struct Round {
    pub start: usize,
    pub first: Patch,
    pub after: usize,
}

/// Code and how much of it there is. All sizes and positions count in units.
pub struct Assembler<'a> {
    /// Room for the code.
    code: &'a mut [Unit],
    /// How much there is.
    count: usize,
    /// The position where it begins, if there's other code before it.
    start: usize,
    /// The size of a cell in bytes, as a power of 2.
    scale: u32,
    /// Whether there was no room left, or something was too far or too large for
    /// an instruction.
    pub failed: bool,
    /// Jumps and where they lead. Only noted for [`Assembler::shorten`], if the
    /// processor has use for that.
    jumps: Option<Vec<(Jump, usize)>>,
}

/// How to make one value of two, bit by bit.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Bits {
    And,
    Or,
    Xor,
}

/// What only the processor's own file can write.
pub trait Instructions {
    /// Loads a trimmed value from the cell at this distance from the pointer.
    fn load(&mut self, to: Register, at: i32);
    fn store(&mut self, from: Register, at: i32);
    /// Stores the sum of a register and a number.
    fn store_sum(&mut self, from: Register, plus: u32, at: i32);
    fn store_number(&mut self, number: u32, at: i32);

    fn set(&mut self, to: Register, number: u32);
    fn copy(&mut self, to: Register, from: Register);
    /// `to = from + plus`
    fn add(&mut self, to: Register, from: Register, plus: u32);
    /// `to = sum + from * times`
    fn add_times(&mut self, to: Register, sum: Register, from: Register, times: u32);
    /// `to = from * times`
    fn times(&mut self, to: Register, from: Register, times: u32);
    /// `to = -(from + plus)`
    fn minus(&mut self, to: Register, from: Register, plus: u32);
    /// Clears the bits above the size of a cell.
    fn trim(&mut self, to: Register, from: Register);
    fn combine(&mut self, bits: Bits, to: Register, a: Register, b: Register);
    /// `to` is 0 if the sum of a register and a number is 0 for a cell, and
    /// otherwise 1.
    fn answer(&mut self, to: Register, value: Register, plus: u32, trimmed: bool);

    /// `to = a + b`, also if that's more than fits in a cell. Both are trimmed.
    fn sum_up(&mut self, to: Register, a: Register, b: Register);
    /// `to = a - b`. All three are trimmed, so `b` can't be more than `a`.
    fn subtract(&mut self, to: Register, a: Register, b: Register);
    /// First takes `minus` away from `by`, and then divides `a + b - minus` by
    /// that. All of them are trimmed, and so is what's left.
    fn divide(
        &mut self,
        result_and_left: [Register; 2],
        a_and_b: [Register; 2],
        minus: u32,
        by: Register,
    );
    /// `to = from / by`, for a trimmed value.
    fn share(&mut self, to: Register, from: Register, by: u32);
    /// `to` is the smaller of two trimmed values.
    fn least(&mut self, to: Register, a: Register, b: Register);
    /// `to` is the smaller of a trimmed value and a number.
    fn smaller(&mut self, to: Register, from: Register, number: u32);
    /// `to = from - number`, or 0 if that's less. `from` is trimmed, and so is
    /// the result.
    fn reduce(&mut self, to: Register, from: Register, number: u32);

    /// Jumps if the sum of a register and a number is 0 for a cell, or if it
    /// isn't.
    fn test(&mut self, value: Register, plus: u32, trimmed: bool, zero: bool) -> Jump;
    /// Jumps if a sum is more than fits in a cell.
    fn exceeds(&mut self, sum: Register) -> Jump;
    /// Jumps if a trimmed value is less than a small number.
    fn is_below(&mut self, value: Register, number: u32) -> Jump;
    /// Jumps if the 32 bits of a register are more than a number.
    fn is_above(&mut self, value: Register, number: u32) -> Jump;
    /// Jumps if one trimmed value is less than another one.
    fn is_less(&mut self, a: Register, b: Register) -> Jump;
    /// Jumps if some bit is 1 in both registers.
    fn meet(&mut self, a: Register, b: Register) -> Jump;
    fn jump(&mut self) -> Jump;
    fn land_at(&mut self, jump: Jump, position: usize);
    /// Lets a jump that has to go further than [`REACH`] lead to another one
    /// here, if it can't.
    fn extend(&mut self, jump: Jump) -> Jump {
        jump
    }
    /// Writes this much code that does nothing.
    fn fill(&mut self, size: usize);

    /// Moves the pointer.
    fn travel(&mut self, by: i32);
    /// Moves the pointer and looks at the cell there. The jump is taken if it's 0.
    fn step(&mut self, by: i32) -> Jump {
        self.travel(by);
        self.look_for(0, 0)
    }
    /// Looks at a cell. The jump is taken if it has this value.
    fn look_for(&mut self, value: u32, at: i32) -> Jump;
    /// Adds to the cell that [`Self::look_for`] has just looked at.
    fn change(&mut self, plus: u32, at: i32);
    /// Jumps if a cell at one of these distances isn't on the tape, or the other
    /// way round only if both are. Nothing instead of a distance means that it
    /// surely is.
    fn check(&mut self, left: Option<i32>, right: Option<i32>, outside: bool) -> Option<Jump>;
    /// Remembers the place that's this far from the pointer.
    fn mark(&mut self, to: Register, at: i32);
    /// Adds a register times a number to the cell at a place.
    fn change_place(&mut self, place: Register, value: Register, times: u32);
    /// Moves the pointer to a place where it was before.
    fn go_to(&mut self, place: Register);
    /// Moves the pointer to `ended` if it's at `began`, and notes there where it
    /// was.
    fn go_on(&mut self, began: Register, ended: Register);
    /// Notes a place that's some cells before the pointer, but not before
    /// `began`. The way there leads to the left or right.
    fn go_back(&mut self, to: Register, began: Register, cells: i32, left: bool);
    /// The jump is taken if the pointer is at this place.
    fn is_at(&mut self, place: Register) -> Jump;
    /// Moves the pointer to a place, if that's further to the left or right.
    fn go_beyond(&mut self, place: Register, left: bool);

    /// The first instructions of [`super::Code`].
    fn enter(&mut self);
    /// The same for [`super::DraftCode`]. Goes on where that has to, with the
    /// value of the current cell in all of these registers.
    fn enter_somewhere(&mut self, registers: Range<usize>);
    /// Returns where the pointer is.
    fn finish(&mut self);
    /// Returns what the last function returned.
    fn exit(&mut self);

    /// Lets a loop's counter stay in a register from here on.
    fn hold_counter(&mut self, counter: usize);
    /// Puts it back.
    fn drop_counter(&mut self, counter: usize);
    /// Takes 1 from a counter, or from the one in the register.
    fn count_down(&mut self, counter: Option<usize>);
    /// Goes on with the next round of a loop, unless the value of its cell is 0 or
    /// the counter that [`Self::count_down`] has just changed is. The value is
    /// trimmed.
    fn next_round(&mut self, value: Register, round: usize);

    /// Calls a part of the code.
    fn call_part(&mut self, place: usize);
    /// Begins such a part. Functions may be called in it.
    fn begin_part(&mut self);
    /// Returns from it, to this far after the call.
    fn end_part(&mut self, after: usize);

    fn pass_number(&mut self, number: u32);
    /// Calls a function with what's shared, the pointer and the number that has
    /// just been passed.
    fn call_with_number(&mut self, function: usize);
    /// Calls a function with the pointer and some numbers.
    fn call_with_numbers(&mut self, function: usize, numbers: [u32; 3]);
    /// Lets a function move the pointer. It gets the place, how far to go at
    /// once, in cells, both ends of the tape and the value to look for. The code
    /// itself may leave out that many of the last cells.
    fn call_to_travel(&mut self, function: usize, by: i32, wanted: u32, last: i32);
    /// Lets a function move the pointer that only gets the place where it is.
    fn call_to_find(&mut self, function: usize);
    /// The jump is taken if the last function returned this, which is 0 or 1.
    fn returned(&mut self, number: u32) -> Jump;
    /// Moves the pointer to the place that the last function returned.
    fn arrive(&mut self);

    /// Prints the value that has just been passed. If there's no room for it, the
    /// jump is taken instead, and the value stays where it is.
    fn print(&mut self) -> Jump;
    /// Takes the next byte that's waiting to be read. If there's none, the jump is
    /// taken instead. The first number is where what's shared has an address, and
    /// the second one where the next byte's address is from there. The end comes
    /// right after that.
    fn take(&mut self, to: Register, input: [usize; 2]) -> Jump;
    /// The same where a part has been called but hasn't begun. Returns from it if
    /// there was a byte.
    fn take_and_return(&mut self, to: Register, input: [usize; 2]) -> Jump;
    /// Calls a function with what's shared and the value that has just been
    /// passed. The jump has to lead to [`Self::keep_registers`].
    fn call_with_value(&mut self, function: usize) -> Jump;
    /// The last function returned one more than this value.
    fn receive(&mut self, to: Register);
    /// Runs a function and then restores the registers that it can change.
    fn keep_registers(&mut self);
}

impl<'a> Assembler<'a> {
    pub fn new(scale: u32, room: &'a mut [Unit]) -> Self {
        Self::after(scale, 0, room)
    }

    /// For code that comes this far after the start of some other code. All
    /// positions count from there.
    pub fn after(scale: u32, start: usize, room: &'a mut [Unit]) -> Self {
        Self {
            code: room,
            count: 0,
            start,
            scale,
            failed: false,
            jumps: None,
        }
    }

    /// Notes all jumps from here on. The code has to be all there is.
    pub fn note_jumps(&mut self) {
        debug_assert!(self.position() == 0);
        self.jumps = Some(Vec::new());
    }

    /// Makes the finished code shorter if that's possible. All jumps have to be
    /// noted, and no position is right any more after that.
    pub fn shorten(&mut self) {
        if let Some(jumps) = self.jumps.take()
            && !self.failed
        {
            self.count = arch::shorten(&mut self.code[..self.count], jumps);
        }
    }

    /// How much code there is, unless something went wrong.
    pub fn count(&self) -> Option<usize> {
        (!self.failed).then_some(self.count)
    }

    /// Where the next instruction goes.
    pub fn position(&self) -> usize {
        self.start + self.count
    }

    /// Lets the next instruction begin a block. The processor reads code in
    /// blocks, so a loop is faster if each round begins with one.
    pub fn align(&mut self) {
        let position = self.position();
        self.fill(position.next_multiple_of(arch::BLOCK) - position);
    }

    /// Leaves room for a [`Patch`], unless every instruction is as long as that.
    pub fn leave_room(&mut self) {
        if arch::JUMP > 1 {
            self.fill(arch::JUMP);
        }
    }

    /// Forgets the code from here on. No jump may lead there.
    pub fn go_back_to(&mut self, position: usize) {
        self.count = position - self.start;
        if let Some(jumps) = &mut self.jumps {
            jumps.retain(|(jump, _)| jump.0 < position);
        }
    }

    fn emit(&mut self, unit: Unit) {
        if let Some(place) = self.code.get_mut(self.count) {
            *place = unit;
            self.count += 1;
        } else {
            self.failed = true;
        }
    }

    /// The number as a cell sees it, between minus and plus half its range.
    fn signed(&self, number: u32) -> i32 {
        let unused = 32 - (8 << self.scale);
        ((number << unused) as i32) >> unused
    }

    /// The number without the bits that a cell doesn't have.
    pub fn trimmed(&self, number: u32) -> u32 {
        number & (u32::MAX >> (32 - (8 << self.scale)))
    }

    fn bytes(&self, cells: i32) -> i64 {
        i64::from(cells) << self.scale
    }

    /// Lets a jump lead to the next instruction.
    pub fn land(&mut self, jump: Jump) {
        self.land_at(jump, self.position());
    }

    #[cfg_attr(sections, unsafe(link_section = env!("DRAFT_SECTION")))]
    pub fn jump_to(&mut self, position: usize) {
        let jump = self.jump();
        self.land_at(jump, position);
    }

    /// A jump for the place of some other code.
    pub fn jump_between(from: usize, to: usize) -> Patch {
        let mut patch = Patch::default();
        Assembler::after(0, from, &mut patch).jump_to(to);
        patch
    }
}

/// Parts of the code that others call, and what a draft does to call them.
impl Assembler<'_> {
    /// Loads the value of the current cell into some registers.
    fn load_all(&mut self, registers: Range<usize>) {
        let first = Register::new(registers.start);
        self.load(first, 0);
        for register in registers.skip(1) {
            self.copy(Register::new(register), first);
        }
    }

    /// Goes to a place that ends with [`Instructions::finish`], so the engine also
    /// gets this number.
    #[cfg_attr(sections, unsafe(link_section = env!("DRAFT_SECTION")))]
    pub fn leave_with(&mut self, number: u32, place: usize) {
        self.set(Register::PASSED, number);
        self.jump_to(place);
    }

    /// A part that lets a function run what's left of a loop, whose number has
    /// been passed. If the function returns 1, the loop has to go on by itself.
    /// Then the part skips the jump after the call, and the value of the current
    /// cell is in all of these registers. The jump is taken if it returns 0.
    pub fn call_for_round(&mut self, function: usize, registers: Range<usize>) -> Jump {
        self.begin_part();
        self.call_with_number(function);
        let stop = self.returned(0);
        let by_itself = self.returned(1);
        self.arrive();
        self.end_part(0);
        self.land(by_itself);
        self.load_all(registers);
        self.end_part(arch::JUMP);
        stop
    }

    /// Writes what each round of a loop has to begin with from now on: a call of
    /// the part with [`Assembler::call_for_round`]. A jump here has to take the
    /// place of the round's first code.
    pub fn call_at_round(&mut self, nest: u32, call: usize, round: Round) {
        self.pass_number(nest);
        self.call_part(call);
        let by_itself = self.position() + arch::JUMP;
        self.jump_to(round.after);
        self.fill(by_itself - self.position());
        for unit in round.first {
            self.emit(unit);
        }
        self.jump_to(round.start + arch::JUMP);
    }

    /// Prints the value that has just been passed. This part of the code does it if
    /// there's no room.
    pub fn print_or_call(&mut self, part: usize) {
        let full = self.print();
        let printed = self.jump();
        self.land(full);
        self.call_part(part);
        self.land(printed);
    }

    /// A part that calls a function with what's shared and the value that has been
    /// passed. Another one, `keep`, is [`Instructions::keep_registers`]. The jump
    /// is taken if the function returns 0.
    pub fn call_to_print(&mut self, function: usize, keep: usize) -> Jump {
        self.begin_part();
        let call = self.call_with_value(function);
        self.land_at(call, keep);
        let stop = self.returned(0);
        self.end_part(0);
        stop
    }

    /// A part that takes the next byte that's waiting to be read. If there's none,
    /// it's like [`Assembler::call_to_print`], and the function returns the new
    /// value.
    pub fn call_to_read(&mut self, function: usize, input: [usize; 2], keep: usize) -> Jump {
        let empty = self.take_and_return(Register::PASSED, input);
        self.land(empty);
        self.begin_part();
        let call = self.call_with_value(function);
        self.land_at(call, keep);
        let stop = self.returned(0);
        self.receive(Register::PASSED);
        self.end_part(0);
        stop
    }
}

#[cfg(test)]
mod tests;
