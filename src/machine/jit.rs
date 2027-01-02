//! Machine code for loops that go around often.
//!
//! Such a loop is compiled together with the loops in it, except for those that
//! have never run. When the code gets to one of these or near an end of the
//! tape, it leaves, and the original steps go on from there. If it often leaves
//! for a loop that's new, it's compiled again with that one.

mod assembler;
mod blend;
mod compiler;
mod draft;
mod memory;
mod path;

use std::mem::offset_of;
use std::ops::Range;

use assembler::{Assembler, Round, Unit};
use blend::Samples;
use compiler::{Compiler, Exit, Functions};
use draft::{Inside, Loop};
use memory::Memory;
use path::{Explorer, Paths};

use super::nest::{LEFT, Routines, Seen, Shared};
use super::{Cell, Chosen, Io, Place, Ran, Room, Stop, Tape, WARMUP};
use crate::program::nest::Nest;
use crate::program::{Division, Program};
pub use compiler::Way;

/// A function that machine code calls, or machine code itself. On Intel and AMD
/// processors, these get their arguments in the same way on all systems. Windows has
/// a different one for all other functions.
#[cfg(target_arch = "x86_64")]
macro_rules! native {
    ($(#[$attribute:meta])* unsafe fn $($rest:tt)*) => {
        $(#[$attribute])* unsafe extern "sysv64" fn $($rest)*
    };
}
#[cfg(not(target_arch = "x86_64"))]
macro_rules! native {
    ($(#[$attribute:meta])* unsafe fn $($rest:tt)*) => {
        $(#[$attribute])* unsafe extern "C" fn $($rest)*
    };
}
pub(super) use native;

/// Whether loops can be compiled for this computer.
pub const SUPPORTED: bool = true;

/// How many cells have to be there before the first one of the tape and after
/// the last. All of them are 0, so a search always ends, and only looks whether
/// it's still on the tape after that.
pub const MARGIN: usize = 4096;

/// All machine code of a program.
#[derive(Default)]
pub struct Jit {
    memory: Option<Memory>,
    /// Where the steps go on, by number, and which loop's code that belongs to.
    exits: Vec<(Exit, usize)>,
    /// The paths of each nest, and how many more times to look whether a
    /// [`blend::Blend`] is better. That's only worth it if it goes around often
    /// enough each time.
    paths: Vec<Paths>,
    tries: Vec<u8>,
    /// Whether a loop has been compiled.
    begun: bool,
}

/// What compiled code gets: the addresses of the current cell, the first one and
/// the one after the last, what's shared, and the room for output. It returns the
/// address of the cell where it ended, or nothing if the steps have to take over.
type Code<C> = native!(unsafe fn(*mut C, *mut C, *mut C, *mut Shared<C>, &'static Room) -> *mut C);

/// The code of a [`Draft`] also gets the loops' counters, the address to go on
/// from, and the counter of the loop that begins there.
type DraftCode<C> = native!(
    unsafe fn(
        *mut C,
        *mut C,
        *mut C,
        *mut Shared<C>,
        &'static Room,
        *mut i32,
        usize,
        *mut i32,
    ) -> End<C>
);

/// Where a draft ended.
#[repr(C)]
struct End<C> {
    pointer: *mut C,
    step: usize,
}

impl Jit {
    /// Takes over what a loop has done in a draft.
    pub fn after_draft(&mut self, seen: &Seen, program: &Program, nest: usize) {
        let long = u64::from(program.patience.long) * seen.counted.max(1);
        if seen.rounds >= long {
            self.paths(program)[nest].go_on();
        }
        if seen.rounds >= long / OFTEN {
            self.paths(program);
            self.tries[nest] = TRIES;
        }
    }

    /// What's known about the paths of each nest.
    fn paths(&mut self, program: &Program) -> &mut Vec<Paths> {
        let new = &program.nests[self.paths.len()..];
        self.paths.extend(new.iter().map(Paths::of));
        self.tries.resize(self.paths.len(), 0);
        &mut self.paths
    }
}

/// The memory for code, which isn't there before it's needed.
fn memory(place: &mut Option<Memory>) -> Option<&mut Memory> {
    if place.is_none() {
        *place = Some(Memory::new()?);
    }
    place.as_mut()
}

/// How many cells to the left and right of the pointer to look at for the paths of
/// loops, and for how many steps, plus some for each step of the loop. It's worth
/// more if one of them goes around for long.
const AROUND: usize = 512;
const EXPLORE: usize = 2048;
const EXPLORE_EACH: usize = 4;
const EXPLORE_LONG: usize = 1 << 16;
/// How many times fewer rounds than such a loop one needs for a blend, and how many
/// times to look for them.
const OFTEN: u64 = 32;
const TRIES: u8 = 3;

/// Looks at which paths a loop takes, and those in it if it takes too many. It's
/// at the beginning of a round, and its cell is at `pointer` and isn't 0.
pub fn explore<C: Cell>(shared: &mut Shared<C>, nest: usize, pointer: usize) {
    let program = shared.program;
    shared.learned.jit.paths(program);
    let Jit { paths, tries, .. } = &mut shared.learned.jit;
    let Nest { start, end, .. } = program.nests[nest];
    let is_inside = |inner: &Nest| inner.start >= start && inner.end <= end;
    let inside = || (0..paths.len()).filter(|&inner| is_inside(&program.nests[inner]));
    let mask = u32::MAX >> (32 - (8 << scale::<C>()));
    let may_blend =
        |&inner: &usize| tries[inner] > 0 && paths[inner].may_blend(&program.nests[inner]);
    let samples: Vec<_> = inside()
        .filter(may_blend)
        .map(|inner| (inner, Samples::new(mask)))
        .collect();
    let (cells, len) = shared.tape;
    let is_new = |inner| matches!(paths[inner], Paths::New { .. });
    if pointer >= len
        || !matches!(paths[nest], Paths::Few(_)) && samples.is_empty() && !inside().any(is_new)
    {
        return;
    }
    let mut most = EXPLORE + EXPLORE_EACH * (end - start);
    if inside().any(|inner| paths[inner].is_long()) {
        most = most.max(EXPLORE_LONG);
    }
    let is_sampled = |inner| samples.iter().any(|&(sampled, _)| sampled == inner);
    let open = inside().filter(|&inner| paths[inner].is_open() || is_sampled(inner));
    let open = open.count();
    let (first, end) = (pointer.saturating_sub(AROUND), len.min(pointer + AROUND));
    // SAFETY: these are cells of the tape.
    let cells = unsafe { std::slice::from_raw_parts(cells.add(first), end - first) };
    let mut explorer = Explorer {
        program,
        paths,
        samples,
        open,
        cells: cells.iter().map(|cell| cell.times(1)).collect(),
        at: pointer - first,
        mask,
        taken: 0,
        most,
    };
    explorer.explore(nest);
    for (nest, samples) in explorer.samples {
        tries[nest] -= 1;
        if samples.are_enough() {
            tries[nest] = 0;
            if paths[nest].may_blend(&program.nests[nest])
                && let Some(blend) = samples.blend()
            {
                paths[nest] = Paths::Blend(Box::new(blend));
            }
        }
    }
}

fn functions<C: Cell>() -> Functions {
    Functions {
        far: far::<C> as *const () as usize,
        find: find::<C>,
        leave: leave::<C> as *const () as usize,
        run: run::<C> as *const () as usize,
        divide: divide::<C> as *const () as usize,
        print: print::<C> as *const () as usize,
        read: read::<C> as *const () as usize,
        round: round::<C> as *const () as usize,
        input: [offset_of!(Shared<C>, io), offset_of!(Io, input.waiting)],
    }
}

/// The function that finds the next 0 by this many cells at a time.
fn find<C>(by: i32) -> Option<usize> {
    let find = super::nest::find_0(by).filter(|_| scale::<C>() == 0)?;
    Some(find as usize)
}

/// A cell's size in bytes, as a power of 2.
fn scale<C>() -> u32 {
    size_of::<C>().trailing_zeros()
}

/// Compiles a loop and returns the address of its code.
pub fn compile<C: Cell>(shared: &mut Shared<C>, all: &[Routines<C>], nest: usize) -> Option<usize> {
    let way = |nest: usize, outer: Option<usize>| match outer {
        Some(outer) => all[nest].way(&all[outer]),
        None => Way::Compile,
    };
    let program = shared.program;
    let jit = &mut shared.learned.jit;
    jit.begun = true;
    jit.paths(program);
    let (known, paths) = (jit.exits.len(), &jit.paths);
    let (address, exits) = memory(&mut jit.memory)?.add(|room| {
        let functions = functions::<C>();
        Compiler::new(program, paths, &way, functions, scale::<C>(), room).compile(nest, known)
    })?;
    jit.exits.extend(exits.into_iter().map(|exit| (exit, nest)));
    Some(address)
}

/// Machine code that does one step after the other. Loops that turn out to be
/// worth more run with their routines.
pub struct Draft {
    code: usize,
    /// The steps it's for.
    steps: Range<usize>,
    /// How many of the last cells of the tape it isn't for.
    last: usize,
    /// Where it can be entered, by step from the first one on.
    places: Vec<draft::Entry>,
    /// The part that calls such a routine.
    round: usize,
    loops: Vec<draft::Loop>,
    counts: Vec<Count>,
    /// How many more rounds each loop goes before somebody looks at it again.
    counters: Vec<i32>,
}

/// How often a loop has gone around.
#[derive(Clone, Copy, Default)]
struct Count {
    /// Until its counter was set for the last time.
    before: u64,
    /// And to what.
    set: i32,
    /// How often the loop around it had gone around when it got its routine. Its
    /// own rounds aren't counted any more then.
    linked: Option<u64>,
    /// Where the pointer was when its counter was over for the last time.
    pointer: Option<usize>,
}

impl Draft {
    /// Writes the code for these steps, which begin with a loop.
    pub fn new<C: Cell>(
        shared: &mut Shared<C>,
        tape: &Tape<C>,
        steps: Range<usize>,
    ) -> Option<Self> {
        let (program, wrap) = (shared.program, tape.wrap);
        // Most programs never get there.
        let last = match tape.cells.len() {
            _ if wrap => 0,
            len => (len / 16).min(64),
        };
        let (code, draft) = memory(&mut shared.learned.jit.memory)?.add(|room| {
            let functions = functions::<C>();
            let ends = (last, wrap);
            draft::Draft::new(program, steps.clone(), &functions, scale::<C>(), ends, room)
        })?;
        let mut new = Self {
            code,
            steps,
            last,
            places: draft.places,
            round: draft.round,
            counts: Vec::with_capacity(draft.loops.len()),
            counters: Vec::with_capacity(draft.loops.len() + 1),
            loops: draft.loops,
        };
        // How many steps a round takes if each loop goes around a few times.
        let mut steps: Vec<u64> = new.loops.iter().map(|l| l.steps.into()).collect();
        for index in (0..steps.len()).rev() {
            if let Some(outer) = new.loops[index].outer {
                // There can be hundreds of loops around each other.
                steps[outer] = steps[outer].saturating_add(steps[index].saturating_mul(4));
            }
        }
        for (index, steps) in steps.into_iter().enumerate() {
            new.counts.push(Count::default());
            new.counters.push(0);
            new.set_counter(index, new.worth(index, shared.program) / steps + 1);
        }
        // Nothing counts with this one.
        new.counters.push(0);
        Some(new)
    }

    /// Whether the code is for this step.
    pub fn has(&self, step: usize) -> bool {
        self.steps.contains(&step)
    }

    /// The loop that starts at this step.
    fn at(&self, start: usize) -> Option<usize> {
        self.loops.binary_search_by_key(&start, |l| l.start).ok()
    }

    /// How many steps a loop has to run before it's worth more than a draft.
    fn worth(&self, index: usize, program: &Program) -> u64 {
        let Loop { start, end, .. } = self.loops[index];
        let worth = worth(start, end, program);
        if !self.is_plain(index) {
            // About as long as it takes to compile it.
            5 * worth
        } else if self.loops[index].inside == Inside::Searches {
            // The draft counts the search as a single step, however many
            // cells it visits. Give these loops an earlier chance.
            worth / 4
        } else {
            worth
        }
    }

    /// How often the loop around this one has gone around.
    fn runs(&self, index: usize) -> u64 {
        self.loops[index]
            .outer
            .map_or(1, |outer| self.rounds(outer))
    }

    /// How many rounds a loop has run without its routine.
    fn rounds(&self, index: usize) -> u64 {
        let Count { before, set, .. } = self.counts[index];
        before + set.wrapping_sub(self.counters[index]) as u32 as u64
    }

    /// How many steps ran in these loops. Those with a routine only count as much
    /// as it takes to call that.
    #[cfg_attr(sections, unsafe(link_section = env!("DRAFT_SECTION")))]
    fn steps(&self, mut loops: Range<usize>) -> u64 {
        let mut steps = 0;
        while let Some(index) = loops.next() {
            if let Some(linked) = self.counts[index].linked {
                loops.start = self.loops[index].next;
                steps += (self.runs(index) - linked) * CALL;
            } else {
                steps += self.rounds(index) * u64::from(self.loops[index].steps);
            }
        }
        steps
    }

    /// The loop that's worth more than a draft now that the counter of the one
    /// that starts here is over: that one, or one around it.
    #[cfg_attr(sections, unsafe(link_section = env!("DRAFT_SECTION")))]
    pub fn choose(
        &mut self,
        start: usize,
        pointer: usize,
        program: &Program,
        jit: &Jit,
    ) -> Option<Chosen> {
        let first = self.at(start)?;
        if self.counts[first].linked.is_some() {
            // It has been, but nothing else can run it.
            self.set_counter(first, u64::MAX);
            return None;
        }
        let mut inside = first..self.loops[first].next;
        let mut steps = self.steps(inside.clone());
        let (rounds, worth) = (self.rounds(first), self.worth(first, program));
        // Look again after as many more rounds as it takes at this speed.
        let more =
            |now: u64, wanted: u64| rounds.saturating_mul(wanted.saturating_sub(now)) / now.max(1);
        self.set_counter(first, rounds.max(more(steps, worth)).saturating_add(1));
        if steps < worth {
            return None;
        }
        let all = if jit.begun {
            u64::MAX
        } else {
            self.steps(0..self.loops.len())
        };
        let mut repeats = false;
        if self.may_repeat(first, steps) {
            let before = self.counts[first].pointer.replace(pointer);
            repeats = before == Some(pointer);
            if before.is_none() {
                self.set_counter(first, 1);
                return None;
            }
            if repeats && rounds < WARMUP {
                self.set_counter(first, WARMUP - rounds);
                return None;
            }
        }
        let wanted = self.first(first, program);
        let mut chosen = (all >= wanted).then(|| (first, inside.clone()));
        let mut next = self.loops[first].outer;
        while let Some(outer) = next
            && self.counts[outer].linked.is_none()
        {
            let Loop {
                next: end, once, ..
            } = self.loops[outer];
            next = self.loops[outer].outer;
            steps += self.steps(outer..inside.start) + self.steps(inside.end..end);
            inside = outer..end;
            if once {
                // Its code can't be left for a routine.
                continue;
            }
            if steps < self.worth(outer, program)
                || self.rounds(outer) < program.patience.rounds.into()
                || self.may_repeat(outer, steps)
            {
                break;
            }
            if all >= self.first(outer, program) {
                chosen = Some((outer, inside.clone()));
            }
        }
        let Some((chosen, loops)) = chosen else {
            // One around it may be ready sooner.
            self.set_counter(first, more(all, wanted).min(rounds).saturating_add(1));
            return None;
        };
        self.counts[chosen].linked = Some(self.runs(chosen));
        let Loop { start, end, .. } = self.loops[chosen];
        Some(Chosen {
            start,
            end,
            loops,
            repeats,
        })
    }

    /// Whether compiling a loop most often makes it faster: one without loops in
    /// it, or one that always ends where it began. What's left of that can often
    /// be calculated at once.
    fn is_plain(&self, index: usize) -> bool {
        let Loop {
            inside, io, moves, ..
        } = self.loops[index];
        !io && (inside != Inside::Loops || !moves)
    }

    /// How many steps all loops have to run together before this one can be the
    /// first to be compiled.
    fn first(&self, index: usize, program: &Program) -> u64 {
        let first = u64::from(program.patience.first);
        let current = &self.loops[index];
        match current.inside {
            _ if !self.is_plain(index) => first,
            // Combining nested loops can eliminate most of an inner loop's work.
            Inside::Loops if current.outer.is_some() => 0,
            // A moving loop that goes around only once or twice per entry
            // spends much of its time getting into and out of its routine.
            Inside::Steps
                if current.moves && self.rounds(index) < self.runs(index).saturating_mul(3) =>
            {
                first
            }
            // A quick search can exhaust its own counter long before the
            // program has done enough work to pay for loading the compiler.
            _ => first / 3,
        }
    }

    /// Whether a loop that ran this many steps may do the same again and again.
    /// One inside another starts often and rarely runs for long, and to find out
    /// takes too much time if the rounds are long.
    fn may_repeat(&self, index: usize, steps: u64) -> bool {
        let Loop { outer, io, .. } = self.loops[index];
        outer.is_none() && !io && steps < SHORT * self.rounds(index)
    }

    #[cfg_attr(sections, unsafe(link_section = env!("DRAFT_SECTION")))]
    fn set_counter(&mut self, index: usize, rounds: u64) {
        let set = rounds.min(i32::MAX as u64) as i32;
        self.counts[index].before = self.rounds(index);
        self.counts[index].set = set;
        self.counters[index] = set;
    }

    /// What these loops have done. The first one is around all others.
    pub fn seen(&self, loops: Range<usize>) -> Vec<Seen> {
        let first = loops.start;
        let mut seen: Vec<_> = loops
            .map(|index| {
                let outer = self.loops[index].outer;
                Seen {
                    start: self.loops[index].start,
                    outer: outer.and_then(|outer| outer.checked_sub(first)),
                    rounds: self.rounds(index),
                    steps: self.rounds(index) * u64::from(self.loops[index].steps),
                    counted: self.counts[index].linked.unwrap_or(self.runs(index)),
                    runs: self.runs(index),
                }
            })
            .collect();
        for index in (1..seen.len()).rev() {
            if let Some(outer) = seen[index].outer {
                seen[outer].steps += seen[index].steps;
            }
        }
        seen
    }

    /// Lets a loop run with its routine from its next round on. On failure
    /// the engine must not enter this draft again.
    pub fn link<C: Cell>(&mut self, nest: &Nest, jit: &mut Jit) -> bool {
        let Some(memory) = &mut jit.memory else {
            return false;
        };
        let place = |step: usize| self.places[step - self.steps.start].at as usize;
        let start = place(nest.start + 1);
        let address = self.address(start);
        let round = Round {
            start,
            first: memory.read(address),
            after: place(nest.end + 1),
        };
        let call = (memory.next() - self.code) / size_of::<Unit>();
        let added = memory.add(|room| {
            let mut code = Assembler::after(scale::<C>(), call, room);
            code.call_at_round(nest.id as u32, self.round, round);
            Some((code.count()?, ()))
        });
        if added.is_some() {
            memory.replace(address, Assembler::jump_between(start, call));
        }
        added.is_some()
    }

    /// Where the code at this position is.
    fn address(&self, position: usize) -> usize {
        self.code + position * size_of::<Unit>()
    }

    /// Goes on from a place until that's not possible any more.
    pub fn run<C: Cell>(
        &mut self,
        all: &[Routines<C>],
        cells: &mut [C],
        place: Place,
        shared: &mut Shared<C>,
    ) -> Result<Ran, Stop> {
        let entry = self.places[place.step - self.steps.start];
        let len = cells.len();
        if entry.at == draft::NOWHERE.at {
            return Ok(Ran::Steps(Place { left: 1, ..place }));
        }
        if place.pointer as i64 + i64::from(entry.room) >= len as i64 {
            return Ok(Ran::Steps(Place {
                left: AT_THE_END,
                ..place
            }));
        }
        let cells = cells.as_mut_ptr();
        shared.tape = (cells, len);
        shared.last = self.last;
        shared.all = all;
        // SAFETY: the pointer is on the tape, and the code keeps to that and
        // its margins.
        let end = unsafe {
            let code = std::mem::transmute::<usize, DraftCode<C>>(self.code);
            let (first, end) = (cells, cells.add(len - self.last));
            let entry = self.address(entry.at as usize);
            let room = shared.io.room;
            let counters = self.counters.as_mut_ptr();
            let index = self
                .at(place.step.wrapping_sub(1))
                .unwrap_or(self.loops.len());
            code(
                cells.add(place.pointer),
                first,
                end,
                shared,
                room,
                counters,
                entry,
                counters.add(index),
            )
        };
        #[cfg(test)]
        tests::RAN_DRAFT.set(true);
        if let Some(stop) = shared.io.stop.take() {
            return Err(stop);
        }
        let (pointer, step) = if end.step == draft::ELSEWHERE as usize {
            (shared.pointer, shared.step)
        } else {
            (self::place(end.pointer, cells) as usize, end.step)
        };
        let over = draft::OVER as usize;
        Ok(if step & over != 0 {
            Ran::Over(Place {
                pointer,
                step: step - over,
                ..place
            })
        } else {
            Ran::Steps(Place {
                pointer,
                step,
                left: 1,
                ..place
            })
        })
    }
}

/// How many steps make it worth it to compile a loop.
fn worth(start: usize, end: usize, program: &Program) -> u64 {
    (end - start + SMALLEST) as u64 * u64::from(program.patience.worth)
}

/// How often the code of a loop can leave for one that's new before it's worth
/// it to compile it again.
pub fn exits(nest: &Nest, program: &Program) -> u32 {
    (worth(nest.start, nest.end, program) / EXIT + 1).min(u32::MAX.into()) as u32
}

/// How many steps to charge for an exit to a new loop. It can take a search
/// for new paths and a stretch in the interpreter before the code runs again.
/// Recompile small loops on the first such exit. The limit doubles each time.
const EXIT: u64 = 16_384;
/// How many steps to run at the end of the tape before the draft may go on.
const AT_THE_END: u32 = 256;
/// How many steps of a draft take as long as to call the routine of a loop.
const CALL: u64 = 50;
/// How many steps even the smallest loop counts as if it's compiled.
const SMALLEST: usize = 32;
/// How many steps the rounds of a loop can have on average to look whether they
/// repeat.
const SHORT: u64 = 64;

/// Runs a compiled loop, which begins with a cell that isn't 0.
///
/// # Safety
///
/// The code has to be from [`compile`], and `pointer` less than `len`.
pub unsafe fn enter<C: Cell>(
    code: usize,
    all: &[Routines<C>],
    cells: *mut C,
    len: usize,
    pointer: usize,
    shared: &mut Shared<C>,
) -> usize {
    shared.tape = (cells, len);
    shared.all = all;
    // SAFETY: the code keeps to the tape and its margins.
    unsafe {
        let code = std::mem::transmute::<usize, Code<C>>(code);
        let room = shared.io.room;
        let end = code(cells.add(pointer), cells, cells.add(len), shared, room);
        #[cfg(test)]
        tests::RAN_OPTIMIZED.set(true);
        if end.is_null() {
            LEFT
        } else {
            place(end, cells) as usize
        }
    }
}

/// How many cells from the first one this is.
fn place<C>(cell: *mut C, cells: *mut C) -> isize {
    cell.addr().wrapping_sub(cells.addr()) as isize / size_of::<C>() as isize
}

native! {
    /// Goes on with a search from the last cell it has looked at, and returns where
    /// it ends: at a cell with this value, or at the first one beyond the tape.
    #[cfg_attr(sections, unsafe(link_section = env!("DRAFT_SECTION")))]
    unsafe fn far<C: Cell>(at: *mut C, by: i32, first: *mut C, end: *mut C, wanted: u32) -> *mut C {
        let (by, wanted) = (by as isize, C::default().plus(wanted));
        let len = place(end, first) as usize;
        let mut at = place(at, first);
        let beyond = |at: isize| first.wrapping_offset(at);
        // Some of the last cells can have been beyond the tape.
        while at as usize >= len {
            at -= by;
        }
        let next = at.wrapping_add(by);
        if next as usize >= len {
            return beyond(next);
        }
        // SAFETY: the next cell is on the tape.
        unsafe {
            let found = C::far(first, len, next as usize, by, wanted);
            if *first.add(found) == wanted {
                first.add(found)
            } else {
                beyond(found as isize + by)
            }
        }
    }
}

native! {
    /// Runs a loop that isn't part of the code.
    unsafe fn run<C: Cell>(shared: *mut Shared<C>, pointer: *mut C, nest: u32) -> *mut C {
        // SAFETY: `enter` has set all of this, and it's still there.
        unsafe {
            let shared = &mut *shared;
            let (all, (cells, len)) = (&*shared.all, shared.tape);
            let at =
                all[nest as usize].enter(all, cells, len, place(pointer, cells) as usize, shared);
            if at == LEFT {
                std::ptr::null_mut()
            } else {
                cells.add(at)
            }
        }
    }
}

native! {
    /// Runs a loop that divides all at once. Every cell that it gets to is on the
    /// tape, and the first one isn't 0. Returns 0 if that's not possible.
    #[cfg_attr(sections, unsafe(link_section = env!("DRAFT_SECTION")))]
    unsafe fn divide<C: Cell>(cell: *mut C, copies: u32, rest: u32, least: u32) -> u64 {
        let division = Division {
            copies: copies != 0,
            rest: rest as u8,
            least: least as u8,
        };
        // SAFETY: the draft has checked that.
        let cells = unsafe { std::slice::from_raw_parts_mut(cell, division.reach() + 1) };
        super::divide(cells, division).into()
    }
}

native! {
    /// Runs what's left of a loop whose cell isn't 0. Returns 1 if the draft has to
    /// run the next round, and nothing if the steps have to take over.
    unsafe fn round<C: Cell>(shared: *mut Shared<C>, pointer: *mut C, nest: u32) -> *mut C {
        // SAFETY: as for `run`, this time thanks to `Draft::run`.
        unsafe {
            let shared = &mut *shared;
            let (all, (cells, len)) = (&*shared.all, shared.tape);
            let at = place(pointer, cells) as usize;
            let tape = std::slice::from_raw_parts_mut(cells, len);
            match all[nest as usize].round(all, tape, at, shared) {
                None => std::ptr::without_provenance_mut(1),
                Some(LEFT) => std::ptr::null_mut(),
                Some(at) if at + shared.last >= len => {
                    shared.pointer = at;
                    shared.step = shared.program.nests[nest as usize].end + 1;
                    std::ptr::null_mut()
                }
                Some(at) => cells.add(at),
            }
        }
    }
}

native! {
    /// Prints a byte that there's no room for. Returns nothing if the program has to
    /// stop, and otherwise anything.
    #[cfg_attr(sections, unsafe(link_section = env!("DRAFT_SECTION")))]
    unsafe fn print<C: Cell>(shared: *mut Shared<C>, value: u32) -> u64 {
        // SAFETY: as for `run`.
        let io = unsafe { &mut *(*shared).io };
        match io.print(value as u8) {
            Ok(()) => 1,
            Err(stop) => {
                *io.stop = Some(stop);
                0
            }
        }
    }
}

native! {
    /// Reads a byte into a cell that has this value. Returns one more than its next
    /// value, or nothing if the program has to stop.
    #[cfg_attr(sections, unsafe(link_section = env!("DRAFT_SECTION")))]
    unsafe fn read<C: Cell>(shared: *mut Shared<C>, value: u32) -> u64 {
        // SAFETY: as for `run`.
        let io = unsafe { &mut *(*shared).io };
        let mut cell = C::default().plus(value);
        match io.read(&mut cell) {
            Ok(()) => u64::from(cell.times(1)) + 1,
            Err(stop) => {
                *io.stop = Some(stop);
                0
            }
        }
    }
}

native! {
    /// Notes where the steps go on.
    unsafe fn leave<C: Cell>(shared: *mut Shared<C>, pointer: *mut C, exit: u32) -> *mut C {
        // SAFETY: as for `run`.
        unsafe {
            #[cfg(test)]
            tests::EXITS.set(tests::EXITS.get() + 1);
            let shared = &mut *shared;
            let (all, (cells, len)) = (&*shared.all, shared.tape);
            let (exit, nest) = shared.learned.jit.exits[exit as usize];
            let mut at = place(pointer, cells) - exit.back as isize;
            let mut step = exit.step;
            if let Some(search) = exit.search
                && at as usize >= len
            {
                // The steps have to see for themselves that it ends here.
                at -= search.by as isize;
                let last = cells.offset(at);
                *last = (*last).plus(search.plus.wrapping_neg());
                at -= search.back as isize;
                step = search.step;
            }
            shared.pointer = at as usize;
            shared.step = step as usize;
            if let Some(new) = exit.new {
                let start = shared.program.nests[new as usize].start;
                let ahead = shared.program.steps[start].by as isize;
                let ahead = if shared.step == start { ahead } else { 0 };
                let pointer = shared.pointer.wrapping_add_signed(ahead);
                explore(shared, new as usize, pointer);
                all[nest].found_new(&all[new as usize], all, shared);
            }
        }
        std::ptr::null_mut()
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

    use crate::machine::{CellSize, Settings, run};
    use crate::program::{Patience, Program};

    thread_local! {
        pub(super) static RAN_DRAFT: Cell<bool> = const { Cell::new(false) };
        pub(super) static RAN_OPTIMIZED: Cell<bool> = const { Cell::new(false) };
        pub(super) static WROTE_BLEND: Cell<bool> = const { Cell::new(false) };
        pub(super) static EXITS: Cell<u32> = const { Cell::new(0) };
    }

    #[test]
    fn brief_searches_can_finish_in_the_draft() {
        for first in [0, Patience::default().first] {
            // A short scan inside a countdown. The enclosing loop reads
            // and prints, so the countdown itself can be optimized separately.
            let mut program = Program::parse(b"+[>,>+<[>[>]<<-].>.<<-]").unwrap();
            program.patience = Patience {
                draft: 0,
                worth: 0,
                first,
                ..Patience::default()
            };
            RAN_DRAFT.set(false);
            let mut output = Vec::new();
            run(
                &mut program,
                &Settings::default(),
                &mut &[100][..],
                &mut output,
            )
            .unwrap();
            assert_eq!(output, [0, 1]);
            assert!(RAN_DRAFT.get());
            assert_eq!(program.nests.is_empty(), first != 0);
        }
    }

    // Comparing output alone would also pass if every draft fell back to the
    // interpreter. Check that both kinds of machine code actually returned.
    #[test]
    fn hot_loops_run_both_kinds_of_machine_code() {
        let mut program = Program::parse(b",[.>+++[->+<]<-]>>.").unwrap();
        program.patience = Patience {
            draft: 0,
            worth: 0,
            first: 0,
            rounds: 0,
            ..Patience::default()
        };
        for jit in [false, true] {
            RAN_DRAFT.set(false);
            RAN_OPTIMIZED.set(false);
            let mut output = Vec::new();
            let settings = Settings {
                jit,
                ..Settings::default()
            };
            run(&mut program, &settings, &mut &[100][..], &mut output).unwrap();
            assert_eq!(output, (1..=100).rev().chain([44]).collect::<Vec<_>>());
            assert_eq!(RAN_DRAFT.get(), jit);
            assert_eq!(RAN_OPTIMIZED.get(), jit);
        }
    }

    // The output would be the same without a blend.
    #[test]
    fn digits_that_look_random_get_a_blend() {
        // Reads a row of digits, turns each 1 into a 2 and the other way round, and
        // prints them.
        let source = b">>>,[>>,]<<[-[>]++[<]>>[-]<<<]>>[.>>]";
        let digits: Vec<u8> = (1..100).map(|i| 1 + u8::from(i * i % 7 < 3)).collect();
        for cell_size in [CellSize::Bits8, CellSize::Bits16, CellSize::Bits32] {
            let mut program = Program::parse(source).unwrap();
            program.patience = Patience {
                draft: 0,
                worth: 0,
                first: 0,
                rounds: 0,
                long: 0,
                ..Patience::default()
            };
            WROTE_BLEND.set(false);
            RAN_OPTIMIZED.set(false);
            let mut output = Vec::new();
            let settings = Settings {
                cell_size,
                ..Settings::default()
            };
            let input = [&digits[..], &[0]].concat();
            run(&mut program, &settings, &mut &input[..], &mut output).unwrap();
            let turned: Vec<u8> = digits.iter().map(|digit| 3 - digit).collect();
            assert_eq!(output, turned);
            assert!(WROTE_BLEND.get() && RAN_OPTIMIZED.get());
        }
    }

    // The steps could run these rounds too, but that takes much longer.
    #[test]
    fn loops_near_the_first_cell_stay_in_machine_code() {
        // Every fourth cell from the fifth one on says that there's a round. Each round
        // empties the cell after it into one that's 11 further to the left.
        let rows = ">>>>+".repeat(8);
        let empty = format!("[-{}+{}]", "<".repeat(11), ">".repeat(11));
        for (around, round) in [
            // To the right from the first of them, and back.
            (">>>>{}<<<<[<<<<]", format!("[>{empty}>>>]")),
            // To the left from the last one.
            (">>>>[>>>>]<<<<{}", format!("[>{empty}<<<<<]")),
        ] {
            let around = around.replace("{}", &round);
            for print in ["", "."] {
                // Before each of 100 runs, the sixth of these cells gets 2.
                let fill = format!("{}++{}", ">".repeat(25), "<".repeat(25));
                let source = format!(
                    "{rows}[<<<<]>{}[-<{fill}{around}>{print}]{}.",
                    "+".repeat(100),
                    ">".repeat(13)
                );
                let mut program = Program::parse(source.as_bytes()).unwrap();
                program.patience = Patience {
                    draft: 0,
                    worth: 0,
                    first: 0,
                    rounds: 0,
                    ..Patience::default()
                };
                RAN_OPTIMIZED.set(false);
                EXITS.set(0);
                let mut output = Vec::new();
                let settings = Settings::default();
                run(&mut program, &settings, &mut &[][..], &mut output).unwrap();
                assert_eq!(output.last(), Some(&200), "{source}");
                assert!(RAN_OPTIMIZED.get());
                assert!(EXITS.get() < 5, "{} exits from {source}", EXITS.get());
            }
        }
    }
}
