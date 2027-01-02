//! The paths that the rounds of a loop take.
//!
//! In `[>+<<<<[->]>[<]>>-]` it depends on a cell where the pointer goes. Still,
//! each round ends where it began, and most rounds do the same as the one before.
//! For each path a round can take, this finds out which cells it looks at and what
//! it changes. Then the compiler can keep the cells in registers, and do many
//! rounds at once as long as they all take the same path.
//!
//! Which paths there are only shows when the loop runs. So an [`Explorer`] follows
//! it for a few rounds, on a copy of the cells.

use super::assembler::Register;
use super::blend::{Blend, Change, Samples};
use super::compiler::SPARE;
use crate::program::nest::{Cells, Item, Kind, Nest, Value, ordered};
use crate::program::{Action, Program, Step};

/// The most steps a round can take, and the most paths. With more, it's better to
/// compile the loop itself.
const STEPS: usize = 64;
const PATHS: usize = 12;
/// How many cells can be in registers, and up to how many it doesn't matter if
/// only one path has a look at some of them.
const HELD: usize = Register::COUNT - SPARE;
const FEW: usize = HELD - 4;
/// How long the loop itself can be. In longer ones, no two rounds are the same.
const LONGEST: usize = 32;
/// How often each path has to come up, and how many rounds there have to be each
/// time the loop runs, for it to be worth it if there are other paths, too.
const OFTEN: usize = 4;
const ROUNDS: usize = 8;
/// How many rounds to look at if none of them could repeat. Nearly always, the
/// first one can or none.
const TRIES: usize = 3;

/// Where two paths part: at the question whether a cell and this number add up
/// to 0. The cell has the value it had when the round began.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Test {
    pub cell: i32,
    pub plus: u32,
}

/// Paths by the answers to their tests, in the order in which they come up.
#[derive(Debug, Default)]
pub enum Tree {
    /// No round has come here yet.
    #[default]
    Unknown,
    /// How it goes on if the sum is 0, and if it isn't.
    Test(Test, Box<[Tree; 2]>),
    Path(Path),
}

/// What a round does.
#[derive(Debug)]
pub struct Path {
    pub items: Vec<(Kind, Item)>,
    /// The same for as many rounds as can follow each other on this path.
    pub many: Option<Many>,
}

#[derive(Debug, Default)]
pub struct Many {
    /// What each round adds to some cells, and what others are after it.
    pub adds: Vec<(i32, u32)>,
    pub sets: Vec<(i32, u32)>,
    /// What the path ends with. There's at least one.
    pub limits: Vec<Limit>,
}

/// A sum that each round brings closer to 0. The path ends before it gets below.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Limit {
    pub sum: Test,
    /// Whether that's by taking something away, and how much it is.
    pub down: bool,
    pub by: u32,
}

/// What's known about the paths of a loop.
#[derive(Debug)]
pub enum Paths {
    /// Nothing but whether it goes around for long.
    New {
        long: bool,
    },
    Few(Box<Few>),
    /// One round can do what most of them do.
    Blend(Box<Blend>),
    /// There are too many, they are too long, or they lead somewhere else.
    Many,
}

#[derive(Debug, Default)]
pub struct Few {
    pub tree: Tree,
    /// The cells they need, in order.
    pub cells: Vec<Used>,
    /// The distances to the first and last cell the pointer gets to.
    pub bounds: (i32, i32),
    count: usize,
    /// Whether one of them can be the path of several rounds in a row.
    repeats: bool,
    /// Whether there are others, which have no place here.
    others: bool,
    /// Whether the loop goes around for long each time.
    long: bool,
    /// How many rounds have been followed, how many of them took another path,
    /// and how often the loop has ended.
    rounds: usize,
    missed: usize,
    ends: usize,
}

/// A cell that some paths need.
#[derive(Clone, Copy, Debug)]
pub struct Used {
    pub at: i32,
    pub changes: bool,
    /// How many paths that are.
    paths: usize,
}

/// Which code is best for a loop.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Best {
    /// Only its paths. There's no other one yet.
    Paths,
    /// Its paths, and all of the loop for other rounds.
    Both,
    /// A round for most of its paths, and all of the loop for others.
    Blend,
    /// All of the loop.
    Loop,
}

impl Paths {
    pub fn of(nest: &Nest) -> Self {
        if nest.end - nest.start <= LONGEST && nest.may_have_paths() {
            Self::New { long: false }
        } else {
            Self::Many
        }
    }

    /// Whether a [`Blend`] may be better for this loop than what's known so far. To
    /// do many rounds at once is even better.
    pub fn may_blend(&self, nest: &Nest) -> bool {
        match self {
            Self::New { .. } => true,
            Self::Few(few) => !few.repeats,
            Self::Blend(_) => false,
            Self::Many => matches!(Self::of(nest), Self::New { .. }),
        }
    }

    pub fn best(&self) -> Best {
        match self {
            Self::Few(few) if few.repeats && !few.others => Best::Paths,
            // It takes a while to get all cells into registers.
            Self::Few(few) if few.repeats || few.long => Best::Both,
            Self::Blend(_) => Best::Blend,
            _ => Best::Loop,
        }
    }

    /// Notes that the loop goes around for long each time.
    pub fn go_on(&mut self) {
        match self {
            Self::New { long } => *long = true,
            Self::Few(few) => few.long = true,
            Self::Blend(_) | Self::Many => {}
        }
    }

    pub fn is_long(&self) -> bool {
        match self {
            Self::New { long } => *long,
            Self::Few(few) => few.long,
            Self::Blend(_) | Self::Many => false,
        }
    }

    /// Whether more rounds could make a difference.
    pub fn is_open(&self) -> bool {
        match self {
            Self::New { .. } => true,
            Self::Few(few) => few.repeats || few.long || few.rounds < TRIES,
            Self::Blend(_) | Self::Many => false,
        }
    }

    /// Adds the path of a round, unless it's known.
    fn add(&mut self, round: &Round, path: Path) {
        if let Self::New { long } = *self {
            *self = Self::Few(Box::new(Few {
                long,
                ..Few::default()
            }));
        }
        let Self::Few(few) = self else { return };
        few.rounds += 1;
        if !few.add(round, path) {
            self.miss();
        }
    }

    /// Notes that a round has no place among these paths.
    fn miss(&mut self) {
        let Self::Few(few) = self else {
            *self = Self::Many;
            return;
        };
        few.others = true;
        few.missed += 1;
        let known = few.rounds.saturating_sub(OFTEN * (few.count + few.missed));
        if known == 0 || few.rounds < ROUNDS * few.ends {
            *self = Self::Many;
        }
    }
}

impl Few {
    /// Returns whether the path of this round has a place here.
    fn add(&mut self, round: &Round, path: Path) -> bool {
        let (place, tests) = self.tree.place(&round.tests);
        if let Tree::Path(_) = place {
            return true;
        }
        let mut cells = self.cells.clone();
        for (at, changes) in round.uses() {
            let i = match cells.binary_search_by_key(&at, |cell| cell.at) {
                Ok(i) => i,
                Err(i) => {
                    let new = Used {
                        at,
                        changes: false,
                        paths: 0,
                    };
                    cells.insert(i, new);
                    i
                }
            };
            cells[i].changes |= changes;
            cells[i].paths += 1;
        }
        if self.others || self.count == PATHS || held(&cells).count() > HELD {
            return false;
        }
        self.cells = cells;
        self.repeats |= path.many.is_some();
        let mut new = Tree::Path(path);
        for &(test, zero) in tests.iter().rev() {
            let mut sides = Box::<[Tree; 2]>::default();
            sides[usize::from(!zero)] = new;
            new = Tree::Test(test, sides);
        }
        *place = new;
        self.count += 1;
        self.bounds.0 = self.bounds.0.min(round.bounds.0);
        self.bounds.1 = self.bounds.1.max(round.bounds.1);
        true
    }

    /// The cells that should be in registers all the time.
    pub fn held(&self) -> impl Iterator<Item = &Used> {
        held(&self.cells)
    }

    /// About how much code it is.
    pub fn size(&self) -> usize {
        self.count * self.cells.len()
    }
}

fn held(cells: &[Used]) -> impl Iterator<Item = &Used> {
    let all = cells.len() <= FEW;
    cells
        .iter()
        .filter(move |cell| all || cell.changes || cell.paths > 1)
}

impl Tree {
    /// Collects the cells that limit how many rounds can take the same path.
    pub fn limits(&self, cells: &mut Vec<i32>) {
        match self {
            Self::Unknown | Self::Path(Path { many: None, .. }) => {}
            Self::Test(_, sides) => sides.iter().for_each(|side| side.limits(cells)),
            Self::Path(Path {
                many: Some(many), ..
            }) => cells.extend(many.limits.iter().map(|limit| limit.sum.cell)),
        }
    }

    /// Finds the path with these answers, or where it belongs and which tests lead
    /// to it from there.
    fn place<'a>(&mut self, tests: &'a [(Test, bool)]) -> (&mut Self, &'a [(Test, bool)]) {
        match (self, tests) {
            // What a round does only depends on the answers so far, and so does its
            // next question.
            (Self::Test(test, sides), [(asked, zero), rest @ ..]) => {
                debug_assert_eq!(test, asked);
                sides[usize::from(!zero)].place(rest)
            }
            (tree, tests) => (tree, tests),
        }
    }
}

impl Many {
    /// How many rounds take this path if the cells have these values.
    fn rounds(&self, mask: u32, value: impl Fn(i32) -> u32) -> u32 {
        let left = self.limits.iter().map(|&Limit { sum, down, by }| {
            let left = value(sum.cell).wrapping_add(sum.plus);
            (mask & if down { left } else { left.wrapping_neg() }) / by
        });
        left.min().unwrap_or(1)
    }
}

/// The last step of a search that begins with this one, and what it adds to each
/// cell on its way.
fn search(action: Action) -> Option<(usize, u32)> {
    match action {
        Action::Scan { end, change } => Some((end as usize, change)),
        Action::ReturnScan { turn, .. } => Some((turn as usize, 0)),
        _ => None,
    }
}

/// The last step of a loop that begins with this one.
fn end_of_loop(program: &Program, action: Action) -> Option<usize> {
    match action {
        Action::Open { end, .. } | Action::Divide { end, .. } | Action::Hunt { end, .. } => {
            Some(end as usize)
        }
        Action::Nest(index) => Some(program.nests[index as usize].end),
        _ => None,
    }
}

/// One round, with the value of each cell in terms of those at its beginning.
struct Round<'a> {
    cells: &'a [u32],
    mask: u32,
    /// Where the loop's cell is among these, and how far away the pointer is.
    own: usize,
    at: i32,
    values: Cells<Value>,
    /// What the round has found out: whether these sums are 0.
    tests: Vec<(Test, bool)>,
    /// The cells that are different in the end.
    changed: Vec<(i32, Value)>,
    bounds: (i32, i32),
    /// Whether it needs a cell that isn't there.
    outside: bool,
}

impl<'a> Round<'a> {
    /// A round that begins with these cells.
    fn new(cells: &'a [u32], own: usize, mask: u32) -> Self {
        Self {
            cells,
            mask,
            own,
            at: 0,
            values: Cells::default(),
            tests: Vec::new(),
            changed: Vec::new(),
            bounds: (0, 0),
            outside: false,
        }
    }

    /// Follows the round to its end, unless it takes too long or needs a cell that
    /// isn't there. Also returns how many steps it takes. The path is only of use
    /// by itself if the round ends where it began.
    fn follow(&mut self, program: &Program, nest: &Nest) -> Option<(Path, usize)> {
        let mut i = nest.start + 1;
        let mut left = STEPS;
        loop {
            left = left.checked_sub(1)?;
            let Step { by, action } = *program.steps.get(i)?;
            self.go(by)?;
            if i == nest.end {
                break;
            }
            if let Some((end, change)) = search(action) {
                while !self.is_zero()? {
                    if change != 0 {
                        self.add(change);
                    }
                    self.go(program.steps[end].by)?;
                    left = left.checked_sub(1)?;
                }
                i = end + 1;
                continue;
            }
            if let Some(end) = end_of_loop(program, action) {
                i = if self.is_zero()? { end } else { i } + 1;
                continue;
            }
            match action {
                Action::Stay => {}
                Action::Add(plus) | Action::AddClose { amount: plus, .. } => self.add(plus),
                Action::Set(plus) => self.set(self.at, plus),
                Action::Move { .. } | Action::Split { .. } | Action::Transfer(_) => {
                    let transfer = program.transfer(i)?;
                    if transfer.sets.is_empty() || !self.is_zero()? {
                        self.reach(transfer.left)?;
                        self.reach(transfer.right)?;
                        let source = self.value(self.at);
                        for &(to, times) in &transfer.adds {
                            let mut value = self.value(self.at + to);
                            value.add(&source, times);
                            self.values.insert(self.at + to, value);
                        }
                        for &(to, plus) in &transfer.sets {
                            self.set(self.at + to, plus);
                        }
                        self.set(self.at, 0);
                    }
                    i = transfer.end;
                }
                Action::Close(start) | Action::Repeat { start, .. } => {
                    if !self.is_zero()? {
                        i = start as usize;
                    }
                }
                _ => return None,
            }
            i += 1;
        }
        self.changed = self.changes();
        let path = Path {
            items: ordered(&self.changed)?,
            many: self.many().filter(|_| self.at == 0),
        };
        Some((path, STEPS - left))
    }

    fn go(&mut self, by: i32) -> Option<()> {
        self.at += by;
        self.reach(0)
    }

    /// Notes that the pointer gets to a cell this far from here.
    fn reach(&mut self, by: i32) -> Option<()> {
        let at = self.at + by;
        self.bounds = (self.bounds.0.min(at), self.bounds.1.max(at));
        let place = self.own.checked_add_signed(at as isize);
        self.outside |= place.is_none_or(|place| place >= self.cells.len());
        (!self.outside).then_some(())
    }

    fn value(&self, at: i32) -> Value {
        self.values
            .get(at)
            .cloned()
            .unwrap_or_else(|| Value::cell(at))
    }

    fn add(&mut self, plus: u32) {
        let mut value = self.value(self.at);
        value.plus = value.plus.wrapping_add(plus);
        self.values.insert(self.at, value);
    }

    fn set(&mut self, at: i32, plus: u32) {
        self.values.insert(at, Value::constant(plus));
    }

    /// The cells it needs, in order, and whether it changes them.
    fn uses(&self) -> Vec<(i32, bool)> {
        let tested = self.tests.iter().map(|&(test, _)| (test.cell, false));
        let changed = self.changed.iter().map(|&(cell, _)| (cell, true));
        // What a sum is made of should be in registers as well.
        let read = self.changed.iter().flat_map(|(_, value)| &value.terms.0);
        let read = read.map(|&(cell, _)| (cell, false));
        let mut uses: Vec<(i32, bool)> = Vec::with_capacity(16);
        for (at, changes) in tested.chain(changed).chain(read).chain([(0, true)]) {
            match uses.binary_search_by_key(&at, |&(at, _)| at) {
                Ok(i) => uses[i].1 |= changes,
                Err(i) => uses.insert(i, (at, changes)),
            }
        }
        uses
    }

    /// What a cell had when the round began.
    fn before(&self, at: i32) -> u32 {
        self.cells[self.own.wrapping_add_signed(at as isize)]
    }

    fn number(&self, value: &Value) -> u32 {
        let terms = value.terms.0.iter();
        let numbers = terms.map(|&(cell, times)| self.before(cell).wrapping_mul(times));
        numbers.fold(value.plus, u32::wrapping_add) & self.mask
    }

    /// Whether the current cell is 0, or nothing if that takes a sum of several
    /// cells to say.
    fn is_zero(&mut self) -> Option<bool> {
        let value = self.value(self.at);
        let zero = self.number(&value) == 0;
        let (cell, plus) = match *value.terms.0 {
            [] => return Some(zero),
            [(cell, 1)] => (cell, value.plus),
            [(cell, times)] if times & self.mask == self.mask => (cell, value.plus.wrapping_neg()),
            _ => return None,
        };
        let plus = plus & self.mask;
        let test = Test { cell, plus };
        // A round only begins if the loop's own cell isn't 0.
        if test != Test::default() && self.tests.iter().all(|&(asked, _)| asked != test) {
            self.tests.push((test, zero));
            if zero {
                self.learn(cell, plus.wrapping_neg() & self.mask);
            }
        }
        Some(zero)
    }

    /// Makes use of the value that a cell had when the round began.
    fn learn(&mut self, cell: i32, number: u32) {
        for (_, value) in &mut self.values.0 {
            if let Some(&times) = value.terms.get(cell) {
                value.plus = value.plus.wrapping_add(number.wrapping_mul(times));
                value.terms.remove(cell);
            }
        }
        if self.values.get(cell).is_none() {
            self.values.insert(cell, Value::constant(number));
        }
    }

    /// The value that a cell must have had at the beginning for this path.
    fn known(&self, at: i32) -> Option<u32> {
        let mut tests = self.tests.iter();
        let test = tests.find(|&&(test, zero)| zero && test.cell == at);
        test.map(|(test, _)| test.plus.wrapping_neg() & self.mask)
    }

    fn changes(&self) -> Vec<(i32, Value)> {
        let same = |at: i32, value: &Value| match *value.terms.0 {
            [] => self.known(at) == Some(value.plus & self.mask),
            [(cell, 1)] => cell == at && value.plus & self.mask == 0,
            _ => false,
        };
        let values = self.values.0.iter();
        values
            .filter(|(at, value)| !same(*at, value))
            .cloned()
            .collect()
    }

    /// The same as numbers, unless there's more to it.
    fn simple_changes(&self) -> Option<Vec<(i32, Change)>> {
        let changed = self.changed.iter();
        let changes = changed.map(|&(at, ref value)| match *value.terms.0 {
            [] => Some((at, Change::Set(value.plus & self.mask))),
            [(cell, 1)] if cell == at => Some((at, Change::Add(value.plus & self.mask))),
            _ => None,
        });
        changes.collect()
    }

    /// What rounds on this path do together, if there can be more than one.
    fn many(&self) -> Option<Many> {
        let mut many = Many::default();
        for &(at, ref value) in &self.changed {
            match *value.terms.0 {
                // The tests of the next round would have another answer.
                [] if at == 0 || self.tests.iter().any(|(test, _)| test.cell == at) => return None,
                [] => many.sets.push((at, value.plus & self.mask)),
                [(cell, 1)] if cell == at => many.adds.push((at, value.plus & self.mask)),
                _ => return None,
            }
        }
        for &(cell, plus) in &many.adds {
            // None of these sums was 0. After one that was, the cell would be known.
            let tested = self.tests.iter().filter(|(test, _)| test.cell == cell);
            let mut asked: Vec<_> = tested.map(|(test, _)| test.plus).collect();
            if cell == 0 {
                // The loop's own cell isn't 0 either.
                asked.push(0);
            }
            let down = plus > self.mask / 2;
            let by = if down { self.mask - plus + 1 } else { plus };
            // In steps of 2, a sum that was neither 0 nor 1 can't skip both.
            let next = |plus: u32, more: u32| {
                let more = if down { more.wrapping_neg() } else { more };
                plus.wrapping_add(more) & self.mask
            };
            let ends = |plus: u32| (0..by).all(|more| asked.contains(&next(plus, more)));
            let is_safe = |&plus: &u32| (0..by).any(|less| ends(next(plus, less.wrapping_neg())));
            if !asked.is_empty() && by as usize > asked.len() || !asked.iter().all(is_safe) {
                return None;
            }
            let first = asked.iter().filter(|&&plus| ends(plus));
            many.limits.extend(first.map(|&plus| Limit {
                sum: Test { cell, plus },
                down,
                by,
            }));
        }
        (!many.limits.is_empty()).then_some(many)
    }
}

/// Those of a loop.
fn samples(all: &mut [(usize, Samples)], nest: usize) -> Option<&mut Samples> {
    let mut samples = all.iter_mut().filter(|&&mut (sampled, _)| sampled == nest);
    samples.next().map(|(_, samples)| samples)
}

/// Follows a program for a while to see which paths its loops take.
pub struct Explorer<'a> {
    pub program: &'a Program<'a>,
    /// By nest.
    pub paths: &'a mut [Paths],
    /// The loops that may get a [`Blend`], and what their rounds did.
    pub samples: Vec<(usize, Samples)>,
    /// For how many loops more rounds could make a difference.
    pub open: usize,
    /// A copy of some cells, and where the pointer is among them.
    pub cells: Vec<u32>,
    pub at: usize,
    pub mask: u32,
    /// How many steps it has taken, and how many it can take.
    pub taken: usize,
    pub most: usize,
}

/// How many steps take about as long as it takes to look closely at one.
const CLOSELY: usize = 8;
/// How many steps samples are worth until there are some, how many more each of
/// them is, and the most for all.
const SAMPLES: usize = 1 << 13;
const SAMPLE: usize = 512;
const MOST: usize = 1 << 16;

impl Explorer<'_> {
    /// Looks at a loop from the beginning of a round until it ends, and at the
    /// loops in it if it has too many paths itself. Returns nothing if there's no
    /// way to see that far, or nothing left to find out.
    pub fn explore(&mut self, nest: usize) -> Option<()> {
        if self.rounds(nest)? {
            return Some(());
        }
        let Nest { start, end, .. } = self.program.nests[nest];
        self.walk(start + 1, end)
    }

    /// Follows the rounds of a loop until it ends, and returns whether it did.
    fn rounds(&mut self, nest: usize) -> Option<bool> {
        while self.cells[self.at] != 0 {
            if !self.is_open(nest) {
                return Some(false);
            }
            let (mask, own) = (self.mask, self.at);
            let mut round = Round::new(&self.cells, own, mask);
            let found = round.follow(self.program, &self.program.nests[nest]);
            let Some((path, steps)) = found else {
                if round.outside {
                    return None;
                }
                self.paths[nest].miss();
                if let Some(samples) = samples(&mut self.samples, nest) {
                    samples.lose();
                }
                self.close(nest)?;
                return Some(false);
            };
            if let Some(samples) = samples(&mut self.samples, nest)
                && samples.is_open()
            {
                let cell = |at: i32| {
                    let place = own.checked_add_signed(at as isize);
                    let cell = place.and_then(|place| round.cells.get(place));
                    cell.copied().unwrap_or(0)
                };
                let changes = || round.simple_changes();
                samples.add(&round.tests, changes, round.bounds, round.at, cell);
            }
            let mut changes: Vec<(i32, u32)> = Vec::new();
            if let Some(many) = &path.many {
                let rounds = many.rounds(mask, |cell| round.before(cell));
                let add = |&(at, plus): &(i32, u32)| {
                    (at, round.before(at).wrapping_add(plus.wrapping_mul(rounds)))
                };
                changes.extend(many.adds.iter().map(add));
                changes.extend(&many.sets);
            } else {
                let changed = round.changed.iter();
                changes.extend(changed.map(|&(at, ref value)| (at, round.number(value))));
            }
            let shift = round.at;
            if shift == 0 {
                self.paths[nest].add(&round, path);
            } else {
                self.paths[nest].miss();
            }
            for (at, number) in changes {
                self.cells[own.wrapping_add_signed(at as isize)] = number & mask;
            }
            self.at = own.wrapping_add_signed(shift as isize);
            self.close(nest)?;
            self.count(CLOSELY * steps)?;
        }
        if let Paths::Few(few) = &mut self.paths[nest] {
            few.ends += 1;
        }
        Some(true)
    }

    /// Whether more rounds of a loop could make a difference.
    fn is_open(&self, nest: usize) -> bool {
        let mut samples = self.samples.iter().filter(|&&(sampled, _)| sampled == nest);
        self.paths[nest].is_open() || samples.any(|(_, samples)| samples.is_open())
    }

    /// Notes if an open loop isn't any more. Returns nothing if it was the last.
    fn close(&mut self, nest: usize) -> Option<()> {
        self.open -= usize::from(!self.is_open(nest));
        (self.open > 0).then_some(())
    }

    /// Counts some steps. Returns nothing if it can't take any more.
    fn count(&mut self, steps: usize) -> Option<()> {
        self.taken += steps;
        if self.taken > self.most {
            let samples = || self.samples.iter().map(|(_, samples)| samples);
            if samples().any(Samples::is_open) {
                let found: usize = samples().map(Samples::count).sum();
                self.most = self.most.max((SAMPLES + SAMPLE * found).min(MOST));
            }
        }
        (self.taken <= self.most).then_some(())
    }

    /// Takes one step after the other until a loop ends, and looks at the loops on
    /// the way.
    fn walk(&mut self, mut i: usize, end: usize) -> Option<()> {
        let program = self.program;
        loop {
            self.count(1)?;
            let Step { by, action } = *program.steps.get(i)?;
            self.go(by)?;
            let cell = self.cells[self.at];
            if let Some((end, change)) = search(action) {
                while self.cells[self.at] != 0 {
                    self.add(0, change)?;
                    self.go(program.steps[end].by)?;
                    self.count(1)?;
                }
                i = end + 1;
                continue;
            }
            if let Some(end) = end_of_loop(program, action) {
                let done = match action {
                    _ if cell == 0 => true,
                    Action::Nest(index) => self.rounds(index as usize)?,
                    _ => false,
                };
                i = if done { end } else { i } + 1;
                continue;
            }
            match action {
                Action::Stay | Action::Output => {}
                Action::Add(plus) | Action::AddClose { amount: plus, .. } => self.add(0, plus)?,
                Action::Set(plus) => self.cells[self.at] = plus & self.mask,
                Action::Move { end, to } => {
                    self.add(to, cell)?;
                    self.cells[self.at] = 0;
                    i = end as usize;
                }
                Action::Split { end, first, second } => {
                    self.add(first.into(), cell)?;
                    self.add(second.into(), cell)?;
                    self.cells[self.at] = 0;
                    i = end as usize;
                }
                Action::Transfer(index) => {
                    let transfer = &program.transfers[index as usize];
                    if cell != 0 {
                        for &(to, times) in &transfer.adds {
                            self.add(to, cell.wrapping_mul(times))?;
                        }
                        for &(to, plus) in &transfer.sets {
                            *self.cell(to)? = plus & self.mask;
                        }
                        self.cells[self.at] = 0;
                    }
                    i = transfer.end;
                }
                Action::Close(start) | Action::Repeat { start, .. } => {
                    let start = start as usize;
                    let ended = match program.steps[start].action {
                        _ if cell == 0 => true,
                        Action::Nest(index) => self.rounds(index as usize)?,
                        _ => false,
                    };
                    if !ended {
                        i = start;
                    } else if i == end {
                        return Some(());
                    }
                }
                _ => return None,
            }
            i += 1;
        }
    }

    fn go(&mut self, by: i32) -> Option<()> {
        let at = self.at.checked_add_signed(by as isize)?;
        self.at = Some(at).filter(|&at| at < self.cells.len())?;
        Some(())
    }

    fn cell(&mut self, by: i32) -> Option<&mut u32> {
        let at = self.at.checked_add_signed(by as isize)?;
        self.cells.get_mut(at)
    }

    fn add(&mut self, by: i32, plus: u32) -> Option<()> {
        let mask = self.mask;
        let cell = self.cell(by)?;
        *cell = cell.wrapping_add(plus) & mask;
        Some(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Follows the first loop of a program on these cells, from the one with this
    /// number. Returns its paths, with those of the loops in it, and what the
    /// cells are after it.
    fn explore(source: &str, cells: &[u32], at: usize) -> (Vec<Paths>, Vec<u32>) {
        let mut program = Program::parse(source.as_bytes()).unwrap();
        let end = program.last(0);
        program.work_out_loop(0, end, false);
        let mut paths: Vec<_> = program.nests.iter().map(Paths::of).collect();
        let nest = program.nests.iter().position(|nest| nest.start == 0);
        let mut explorer = Explorer {
            program: &program,
            open: paths.iter().filter(|paths| paths.is_open()).count(),
            samples: Vec::new(),
            paths: &mut paths,
            cells: cells.to_vec(),
            at,
            mask: 0xff,
            taken: 0,
            most: 10_000,
        };
        explorer.explore(nest.unwrap());
        let cells = explorer.cells;
        (paths, cells)
    }

    /// The only loop with paths.
    fn few(paths: Vec<Paths>) -> Few {
        let mut few = paths.into_iter().filter_map(|paths| match paths {
            Paths::Few(few) => Some(*few),
            _ => None,
        });
        let first = few.next().unwrap();
        assert!(few.next().is_none());
        first
    }

    fn collect(tree: &Tree) -> Vec<&Path> {
        match tree {
            Tree::Unknown => Vec::new(),
            Tree::Path(path) => vec![path],
            Tree::Test(_, sides) => sides.iter().flat_map(collect).collect(),
        }
    }

    fn limit(cell: i32, plus: u32, down: bool, by: u32) -> Limit {
        let sum = Test { cell, plus };
        Limit { sum, down, by }
    }

    #[test]
    fn follows_a_comparison_until_the_smaller_number_is_gone() {
        // Subtracts from the number on the right for as long as there's something.
        let source = "[>[->>]<[>>]<<-]";
        let cells = [0, 0, 5, 3, 0, 0, 0];
        let (paths, after) = explore(source, &cells, 2);
        assert_eq!(after, [0, 0, 0, 0, 0, 0, 0]);
        let few = few(paths);
        assert_eq!(few.count, 2);
        assert!(few.repeats);
        let cells: Vec<_> = few
            .cells
            .iter()
            .map(|cell| (cell.at, cell.changes))
            .collect();
        assert_eq!(cells, [(0, true), (1, true), (2, false), (3, false)]);
        assert_eq!(few.bounds, (0, 3));
        let paths = collect(&few.tree);
        let many: Vec<_> = paths
            .iter()
            .map(|path| path.many.as_ref().unwrap())
            .collect();
        // Once the number is gone, only the loop's own cell is counted down.
        assert_eq!(many[0].adds, [(0, 255)]);
        assert_eq!(many[0].limits, [limit(0, 0, true, 1)]);
        assert_eq!(many[1].adds, [(0, 255), (1, 255)]);
        let limits = [limit(0, 0, true, 1), limit(1, 0, true, 1)];
        assert_eq!(many[1].limits, limits);
    }

    #[test]
    fn a_number_that_is_tested_twice_goes_down_by_two() {
        let source = "[<[-[-<]]>>[>]<-]";
        let (paths, after) = explore(source, &[0, 0, 7, 9, 0, 0], 3);
        assert_eq!(after, [0, 0, 0, 0, 0, 0]);
        let few = few(paths);
        let paths = collect(&few.tree);
        let twice = paths.iter().filter_map(|path| path.many.as_ref());
        let twice = twice.filter(|many| many.adds.contains(&(-1, 254)));
        let limits: Vec<_> = twice.map(|many| many.limits.clone()).collect();
        assert_eq!(limits, [[limit(-1, 0, true, 2), limit(0, 0, true, 1)]]);
    }

    #[test]
    fn steps_that_could_skip_the_end_run_one_by_one() {
        // Nothing asks whether the number is 1.
        let (paths, _) = explore("[<[--<]>>[>]<-]", &[0, 0, 7, 9, 0, 0], 3);
        let few = few(paths);
        let paths = collect(&few.tree);
        assert!(!paths.is_empty());
        for path in paths {
            let adds = |many: &Many| many.adds.iter().any(|&(_, plus)| plus == 254);
            assert!(!path.many.as_ref().is_some_and(adds));
        }
    }

    #[test]
    fn sums_that_grow_end_at_the_same_place() {
        let (paths, after) = explore("[>>[+<]<[>]<-]", &[0, 4, 0, 250, 0], 1);
        assert_eq!(after, [0, 0, 0, 254, 0]);
        let few = few(paths);
        let paths = collect(&few.tree);
        assert_eq!(paths.len(), 1);
        let limits = [limit(0, 0, true, 1), limit(2, 0, false, 1)];
        assert_eq!(paths[0].many.as_ref().unwrap().limits, limits);
    }

    #[test]
    fn a_cell_can_change_after_a_test_has_told_its_value() {
        // It's 1 before the test, and 255 after the round.
        let (paths, after) = explore("[->-[>-]-<]", &[0, 0, 1, 1, 0, 0], 2);
        assert_eq!(after, [0, 0, 0, 255, 0, 0]);
        let few = few(paths);
        let paths = collect(&few.tree);
        assert_eq!(paths.len(), 1);
        assert_eq!(paths[0].items.len(), 2);
    }

    #[test]
    fn numbers_that_a_cell_is_subtracted_from_tell_its_value() {
        // Counts on the left how often the cell on the right isn't 3, which takes a
        // copy of it.
        let source = "[->>>[-]<[-]+++<[->->+<<]>>[-<<+>>]<[<<<+>>>[-]]>[>]<<<]";
        for (number, count) in [(3, 0), (5, 4)] {
            let (paths, after) = explore(source, &[0, 0, 4, number, 0, 0, 0], 2);
            assert_eq!(after, [0, count, 0, number, 0, 0, 0]);
            let few = few(paths);
            let Tree::Test(test, _) = few.tree else {
                panic!("nothing is known about it at first")
            };
            // That's 0 if the cell is 3.
            assert_eq!(test, Test { cell: 1, plus: 253 });
        }
    }

    #[test]
    fn loops_that_lead_elsewhere_have_no_paths() {
        for source in ["[>[>]<-]", "[[>]+<,]", "[-[>]+[<]+>]"] {
            let (paths, _) = explore(source, &[0, 0, 3, 1, 1, 0, 0, 0], 2);
            assert!(paths.iter().all(|paths| !matches!(paths, Paths::Few(_))));
        }
    }

    #[test]
    fn loops_with_many_paths_look_at_those_in_them() {
        // The round is too long, but the comparison in it isn't.
        let source = format!("[-{}[>[->>]<[>>]<<-]]", "+>-<".repeat(70));
        let mut cells = vec![0; 40];
        (cells[10], cells[11]) = (1, 90);
        let (paths, _) = explore(&source, &cells, 10);
        assert!(few(paths).repeats);
    }
}
