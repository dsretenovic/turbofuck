//! One round for several paths of a loop.
//!
//! Which path a round takes can depend on digits that look random. Then the
//! processor often guesses wrong where the code goes on, and that takes longer
//! than the round itself. In a [`Blend`], the answers of the tests are numbers, 0
//! or 1, and what the paths do to a cell is a sum with them. So there's just one
//! way through the round. Only for the paths that are rare does it still leave.
//!
//! The rounds may move the pointer if that's always equally far. Each cell then
//! comes up at one distance after the other, and what the paths do to it at one
//! of them tells which values it can have at the next. Most digits have two, and
//! then a register holds 0 or 1 for them. Many tests always have the same answer.

use std::cmp::Reverse;

use super::assembler::Register;
use super::path::Test;
use crate::program::nest::{Cells, Value};

/// How many cells to each side of the pointer a round can need.
const AROUND: i32 = 32;
/// How many rounds to look at, and the fewest that say enough.
const ROUNDS: usize = 256;
const FEWEST: usize = 48;
/// It's not worth it if fewer than one in this many rounds take another path than
/// most do. Twice as many are enough to tell.
const ALIKE: usize = 8;
/// At most one in this many rounds can take a path that isn't in the blend.
const MOSTLY: usize = 4;
/// A path is worth it if at least one in this many rounds takes it.
const RARE: usize = 24;
/// A test can come before all others if at most one in this many rounds has the
/// wrong answer.
const UNLIKELY: usize = 64;
/// A cell that had more values than this can have any.
const WIDEST: u32 = 16;
/// How many registers a round can need.
const HELD: usize = Register::COUNT - 2;

/// What a path does to a cell.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Change {
    Add(u32),
    Set(u32),
}

/// The values that a cell can have.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Range {
    pub least: u32,
    pub most: u32,
}

/// A number that's 0 or 1 in each round. It can be made of others, by position.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Number {
    /// What the register of a cell with two values holds.
    Bit(i32),
    /// Whether the answer to this isn't 0.
    Sum(Test),
    /// Whether both are 1.
    Both(usize, usize),
    /// The first one without the second one, which is only 1 if the first one is.
    Without(usize, usize),
    Not(usize),
}

/// What a round has to leave for: a number that's 1, or one that's 0, while
/// another one is 1.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Limit {
    pub number: usize,
    pub wrong: bool,
    pub reached: usize,
}

/// What a round does to a cell on all paths.
#[derive(Clone, Debug)]
pub enum Effect {
    /// It becomes a sum of numbers, by position.
    Set(Value),
    /// Adds such a sum.
    Add(Value),
    /// The cell has two values. It changes to the other one if this is 1, or
    /// always.
    Flip(Option<usize>),
    /// It has the larger of two values if this is 1, and otherwise stays the same.
    Raise(usize),
    /// The same for the smaller one.
    Lower(usize),
}

/// A cell that a round needs when it begins.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Head {
    pub at: i32,
    /// Nothing if it can have any value.
    pub range: Option<Range>,
    /// Whether it comes from the tape in each round. All others come from the
    /// round before.
    pub new: bool,
    /// Whether the tape may have an older value.
    pub changed: bool,
    pub tested: bool,
}

/// What a round does if it takes one of some paths.
#[derive(Debug, Default)]
pub struct Blend {
    /// How far it moves the pointer.
    pub shift: i32,
    /// The distances to the first and last cell the pointer gets to.
    pub bounds: (i32, i32),
    pub heads: Vec<Head>,
    /// The round leaves if the answer to one of these is 0, or if it isn't.
    pub tests: Vec<(Test, bool)>,
    /// How often each number is needed comes with it.
    pub numbers: Vec<(Number, usize)>,
    pub limits: Vec<Limit>,
    pub effects: Vec<(i32, Effect)>,
}

/// A path, and how many rounds took it.
#[derive(Debug)]
struct Route {
    tests: Vec<(Test, bool)>,
    /// Nothing if some cells get more than a number.
    changes: Option<Vec<(i32, Change)>>,
    bounds: (i32, i32),
    shift: i32,
    count: usize,
}

/// What some rounds of a loop did.
#[derive(Debug)]
pub struct Samples {
    /// All bits of a cell.
    mask: u32,
    routes: Vec<Route>,
    /// The route of each round, and for all of them in a row the cells around the
    /// pointer before it.
    rounds: Vec<usize>,
    cells: Vec<u32>,
    /// How many rounds had no path.
    lost: usize,
}

/// Puts a blend together from some routes, by number.
struct Mixer<'a> {
    samples: &'a Samples,
    routes: &'a [usize],
    /// The cells that the routes need, and their values when a round begins.
    ranges: Cells<Range>,
    blend: Blend,
    /// For each route the sum that's 1 if a round takes it, and otherwise 0.
    ends: Vec<(usize, Value)>,
}

impl Range {
    fn only(number: u32) -> Self {
        Self {
            least: number,
            most: number,
        }
    }

    /// The value, if it's always the same.
    pub fn number(self) -> Option<u32> {
        (self.least == self.most).then_some(self.least)
    }

    fn has_two(self) -> bool {
        self.most - self.least == 1
    }

    /// How much less than the value the cell's register holds.
    pub fn base(self) -> u32 {
        if self.has_two() { self.least } else { 0 }
    }

    fn covers(self, other: Self) -> bool {
        self.least <= other.least && other.most <= self.most
    }

    fn with(self, other: Self) -> Self {
        Self {
            least: self.least.min(other.least),
            most: self.most.max(other.most),
        }
    }

    /// What's left if the value is this number, or if it isn't.
    fn after(self, number: u32, equal: bool) -> Option<Self> {
        let only = Self::only(number);
        if equal {
            return self.covers(only).then_some(only);
        }
        if self == only {
            return None;
        }
        Some(Self {
            least: self.least + u32::from(self.least == number),
            most: self.most - u32::from(self.most == number),
        })
    }
}

impl Blend {
    /// The loop's own cell, if the round needs it.
    pub fn own(&self) -> Option<&Head> {
        self.heads.iter().find(|head| head.at == 0)
    }

    /// Whether a round that doesn't leave never ends the loop.
    pub fn goes_on(&self) -> bool {
        match self.own() {
            Some(own) => own.range.is_some_and(|range| range.least > 0),
            None => self.shift == 0 && self.effects.iter().all(|&(at, _)| at != 0),
        }
    }

    /// About how much code it is.
    pub fn size(&self) -> usize {
        self.heads.len() + self.numbers.len() + self.effects.len()
    }

    /// About how many registers it needs.
    pub fn registers(&self) -> usize {
        let held = |head: &&Head| head.range.is_none_or(|range| range.number().is_none());
        let made = |number: &&(Number, usize)| !matches!(number, (Number::Bit(_), _) | (_, 0));
        self.heads.iter().filter(held).count() + self.numbers.iter().filter(made).count()
    }
}

impl Route {
    fn change(&self, at: i32) -> Option<Change> {
        let mut changes = self.changes.iter().flatten();
        changes.find(|&&(cell, _)| cell == at).map(|&(_, to)| to)
    }

    fn tests(&self, at: i32) -> bool {
        self.tests.iter().any(|(test, _)| test.cell == at)
    }
}

impl Samples {
    pub fn new(mask: u32) -> Self {
        Self {
            mask,
            routes: Vec::new(),
            rounds: Vec::new(),
            cells: Vec::new(),
            lost: 0,
        }
    }

    /// Whether more rounds could make a difference.
    pub fn is_open(&self) -> bool {
        let all = self.rounds.len();
        let most = self.routes.iter().map(|route| route.count).max();
        let alike = all >= 2 * ALIKE && ALIKE * (all - most.unwrap_or(0)) < all;
        self.count() < ROUNDS && MOSTLY * self.lost <= self.count() && !alike
    }

    /// Whether these say anything about the rest.
    pub fn are_enough(&self) -> bool {
        self.count() >= FEWEST
    }

    pub fn count(&self) -> usize {
        self.rounds.len() + self.lost
    }

    /// Notes a round that has no path.
    pub fn lose(&mut self) {
        self.lost += 1;
    }

    /// Adds a round that moved the pointer this far. The last function tells what
    /// the cells were when it began.
    pub fn add(
        &mut self,
        tests: &[(Test, bool)],
        changes: impl FnOnce() -> Option<Vec<(i32, Change)>>,
        bounds: (i32, i32),
        shift: i32,
        cell: impl Fn(i32) -> u32,
    ) {
        let known = self.routes.iter().position(|route| route.tests == tests);
        let route = known.unwrap_or(self.routes.len());
        if known.is_none() {
            self.routes.push(Route {
                tests: tests.to_vec(),
                changes: changes(),
                bounds,
                shift,
                count: 0,
            });
        }
        self.routes[route].count += 1;
        self.rounds.push(route);
        self.cells.extend((-AROUND..=AROUND).map(cell));
    }

    /// The values of a cell before each round, and the route it took.
    fn values(&self, at: i32) -> impl Iterator<Item = (usize, u32)> {
        let rounds = self.cells.chunks(2 * AROUND as usize + 1);
        let values = rounds.map(move |cells| cells[(at + AROUND) as usize]);
        self.rounds.iter().copied().zip(values)
    }

    /// A round for the paths that most rounds take, if it isn't the same one all
    /// the time.
    pub fn blend(&self) -> Option<Blend> {
        let all = self.count();
        let mut routes: Vec<usize> = (0..self.routes.len()).collect();
        routes.sort_by_key(|&route| Reverse(self.routes[route].count));
        let shift = self.routes.get(*routes.first()?)?.shift;
        routes.retain(|&route| {
            let route = &self.routes[route];
            route.count * RARE >= all && route.shift == shift && route.changes.is_some()
        });
        let (mut chosen, mut best) = (Vec::new(), None);
        for route in routes {
            chosen.push(route);
            let blend = Mixer::new(self, &chosen).and_then(Mixer::mix);
            let blend = blend.filter(|blend| blend.registers() <= HELD);
            if blend.is_some() {
                best = blend;
            } else {
                chosen.pop();
            }
        }
        let count: usize = chosen.iter().map(|&route| self.routes[route].count).sum();
        best.filter(|_| chosen.len() > 1 && MOSTLY * (all - count) <= all)
    }

    fn any(&self) -> Range {
        Range {
            least: 0,
            most: self.mask,
        }
    }

    /// The number as a cell sees it, between minus and plus half its range.
    fn signed(&self, number: u32) -> i64 {
        let number = i64::from(number);
        if number > i64::from(self.mask / 2) {
            number - i64::from(self.mask) - 1
        } else {
            number
        }
    }

    /// The values that a cell had before rounds on these routes, unless they're too
    /// different.
    fn seen(&self, routes: &[usize], at: i32) -> Range {
        let values = self.values(at);
        let values = values.filter(|(route, _)| routes.contains(route));
        let seen = values.map(|(_, value)| Range::only(value));
        let seen = seen.reduce(Range::with);
        let seen = seen.filter(|seen| seen.most - seen.least < WIDEST);
        seen.map_or(self.any(), |seen| self.exact(seen))
    }

    /// Only keeps a range if sums in registers can't be off by what a cell can't
    /// hold.
    fn exact(&self, range: Range) -> Range {
        if range.number().is_some() || range.most <= self.mask / 2 {
            range
        } else {
            self.any()
        }
    }

    /// The values that a cell with one of these has before a round on this route
    /// and after it.
    fn outcome(&self, route: usize, at: i32, mut range: Range) -> Option<(Range, Range)> {
        let route = &self.routes[route];
        for &(test, zero) in route.tests.iter().filter(|(test, _)| test.cell == at) {
            range = range.after(test.plus.wrapping_neg() & self.mask, zero)?;
        }
        let after = match route.change(at) {
            None => range,
            Some(Change::Set(number)) => Range::only(number),
            Some(Change::Add(plus)) => {
                let plus = self.signed(plus);
                let least = u32::try_from(i64::from(range.least) + plus);
                let most = u32::try_from(i64::from(range.most) + plus);
                match (least, most) {
                    (Ok(least), Ok(most)) if most <= self.mask => Range { least, most },
                    _ => self.any(),
                }
            }
        };
        Some((range, after))
    }

    /// The values after a round on any of these routes.
    fn outcomes(&self, routes: &[usize], at: i32, range: Range) -> Option<Range> {
        let mut all = None;
        for &route in routes {
            let (_, after) = self.outcome(route, at, range)?;
            all = Some(all.map_or(after, |all: Range| all.with(after)));
        }
        Some(self.exact(all?))
    }

    /// Whether it's unlikely that a test has this answer.
    fn is_unlikely(&self, test: Test, zero: bool) -> bool {
        let number = test.plus.wrapping_neg() & self.mask;
        let values = self.values(test.cell);
        let count = values.filter(|&(_, value)| (value == number) == zero);
        count.count() * UNLIKELY <= self.rounds.len()
    }
}

impl<'a> Mixer<'a> {
    fn new(samples: &'a Samples, routes: &'a [usize]) -> Option<Self> {
        let all = || routes.iter().map(|&route| &samples.routes[route]);
        let first = all().next()?;
        let mut blend = Blend {
            shift: first.shift,
            bounds: first.bounds,
            ..Blend::default()
        };
        let mut cells = Vec::new();
        for route in all() {
            blend.bounds.0 = blend.bounds.0.min(route.bounds.0);
            blend.bounds.1 = blend.bounds.1.max(route.bounds.1);
            cells.extend(route.tests.iter().map(|(test, _)| test.cell));
            cells.extend(route.changes.iter().flatten().map(|&(at, _)| at));
        }
        let shift = blend.shift;
        if cells.contains(&shift) {
            cells.push(0);
        }
        // Each cell comes after the one that it was in the round before.
        cells.sort_unstable_by_key(|&at| if shift > 0 { -at } else { at });
        cells.dedup();
        if cells.iter().any(|&at| at.abs() > AROUND) {
            return None;
        }
        let mut ranges: Cells<Range> = Cells::default();
        for &at in &cells {
            let before = at + shift;
            let range = if let Some(&range) = ranges.get(before).filter(|_| shift != 0) {
                samples.outcomes(routes, before, range)?
            } else {
                // It's only worth a look if that answers a test sooner or later.
                let mut places = (0..).map(|round| at - round * shift);
                let places = places
                    .by_ref()
                    .take(if shift == 0 { 1 } else { cells.len() });
                let mut places = places.take_while(|at| cells.contains(at));
                if places.any(|at| all().any(|route| route.tests(at))) {
                    samples.seen(routes, at)
                } else {
                    samples.any()
                }
            };
            ranges.insert(at, range);
        }
        if shift == 0 {
            for (at, range) in &mut ranges.0 {
                if !range.covers(samples.outcomes(routes, *at, *range)?) {
                    *range = samples.any();
                }
            }
        }
        Some(Self {
            samples,
            routes,
            ranges,
            blend,
            ends: Vec::new(),
        })
    }

    fn mix(mut self) -> Option<Blend> {
        let ranges = self.ranges.clone();
        self.part(self.routes, 0, ranges, None, Value::constant(1))?;
        self.count();
        for i in 0..self.ranges.0.len() {
            let (at, range) = self.ranges.0[i];
            if let Some(effect) = self.effect(at, range)? {
                self.blend.effects.push((at, effect));
            }
        }
        self.count();
        self.begin();
        Some(self.blend)
    }

    /// Goes on with the routes that had the same answers so far. The number says
    /// whether a round does as well, and so does the sum. Nothing instead of a
    /// number means that all do.
    fn part(
        &mut self,
        routes: &[usize],
        asked: usize,
        ranges: Cells<Range>,
        reached: Option<usize>,
        sum: Value,
    ) -> Option<()> {
        let samples = self.samples;
        let answer = |route: usize| samples.routes[route].tests.get(asked).copied();
        let Some((test, first)) = answer(routes[0]) else {
            self.ends.push((routes[0], sum));
            return (routes.len() == 1).then_some(());
        };
        let number = test.plus.wrapping_neg() & samples.mask;
        let range = *ranges.get(test.cell)?;
        let known = |zero: bool| {
            let mut ranges = ranges.clone();
            ranges.insert(test.cell, range.after(number, zero)?);
            Some(ranges)
        };
        // If the cell's register holds 0 or 1, that's the answer, or the opposite
        // of it.
        let (answers, one) = match self.ranges.get(test.cell) {
            Some(range) if range.has_two() => (Number::Bit(test.cell), number == range.most),
            _ => (Number::Sum(test), false),
        };
        let (zero, other): (Vec<usize>, Vec<usize>) = routes
            .iter()
            .partition(|&&route| answer(route).is_some_and(|(_, zero)| zero));
        if zero.is_empty() || other.is_empty() {
            if range.after(number, !first).is_some() {
                if let Some(reached) = reached.filter(|_| !samples.is_unlikely(test, !first)) {
                    let limit = Limit {
                        number: self.number(answers),
                        wrong: first != one,
                        reached,
                    };
                    self.blend.limits.push(limit);
                } else if !self.blend.tests.contains(&(test, !first)) {
                    self.blend.tests.push((test, !first));
                }
            }
            return self.part(routes, asked + 1, known(first)?, reached, sum);
        }
        let answers = self.number(answers);
        let (with, without) = if let Some(reached) = reached {
            let with = self.number(Number::Both(reached, answers));
            (with, self.number(Number::Without(reached, with)))
        } else {
            (answers, self.number(Number::Not(answers)))
        };
        let part = Value::cell(with as i32);
        let mut rest = sum;
        rest.add(&part, 1_u32.wrapping_neg());
        let [first, second] = if one {
            [&zero, &other]
        } else {
            [&other, &zero]
        };
        self.part(first, asked + 1, known(one)?, Some(with), part)?;
        self.part(second, asked + 1, known(!one)?, Some(without), rest)
    }

    /// The position of a number.
    fn number(&mut self, number: Number) -> usize {
        let numbers = &mut self.blend.numbers;
        let known = numbers.iter().position(|&(known, _)| known == number);
        known.unwrap_or_else(|| {
            numbers.push((number, 0));
            numbers.len() - 1
        })
    }

    /// Counts how often each number is needed.
    fn count(&mut self) {
        let Blend {
            numbers,
            limits,
            effects,
            ..
        } = &mut self.blend;
        for (_, uses) in &mut *numbers {
            *uses = 0;
        }
        for limit in limits {
            numbers[limit.number].1 += 1;
            numbers[limit.reached].1 += 1;
        }
        for (_, effect) in effects {
            match effect {
                Effect::Set(sum) | Effect::Add(sum) => {
                    for &(i, _) in &sum.terms.0 {
                        numbers[i as usize].1 += 1;
                    }
                }
                Effect::Flip(Some(i)) | Effect::Raise(i) | Effect::Lower(i) => {
                    numbers[*i].1 += 1;
                }
                Effect::Flip(None) => {}
            }
        }
        // Those that it's made of come before it.
        for i in (0..numbers.len()).rev() {
            let parts = match numbers[i] {
                (_, 0) | (Number::Bit(_) | Number::Sum(_), _) => [None, None],
                (Number::Both(a, b) | Number::Without(a, b), _) => [Some(a), Some(b)],
                (Number::Not(a), _) => [Some(a), None],
            };
            for part in parts.into_iter().flatten() {
                numbers[part].1 += 1;
            }
        }
    }

    /// What the paths do to a cell. Nothing if that's more than one round can do,
    /// and nothing inside if they don't do anything.
    fn effect(&self, at: i32, range: Range) -> Option<Option<Effect>> {
        let samples = self.samples;
        // Otherwise a sum could be off by what a cell can't hold.
        let small = |number: u32| (number as i32).unsigned_abs() <= samples.mask / 2;
        let is_small = |sum: &Value| {
            let mut terms = sum.terms.0.iter();
            small(sum.plus) && terms.all(|&(_, times)| small(times))
        };
        if self.is_set(at) {
            let mut sum = Value::constant(0);
            for &(route, ref taken) in &self.ends {
                let Some(Change::Set(number)) = samples.routes[route].change(at) else {
                    return None;
                };
                sum.add(taken, samples.signed(number) as u32);
            }
            self.shorten(&mut sum);
            return is_small(&sum).then_some(Some(Effect::Set(sum)));
        }
        let mut all = None;
        // What's added, and whether the cell changes, gets its larger value or its
        // smaller one.
        let [mut sum, mut flips, mut ups, mut downs] = [0; 4].map(Value::constant);
        let mut is_sum = true;
        for &(route, ref taken) in &self.ends {
            let (before, after) = samples.outcome(route, at, range)?;
            all = Some(all.map_or(after, |all: Range| all.with(after)));
            let change = samples.routes[route].change(at);
            let plus = match change {
                None => 0,
                Some(Change::Add(plus)) => samples.signed(plus),
                Some(Change::Set(number)) => {
                    is_sum &= before.number().is_some();
                    i64::from(number) - i64::from(before.least)
                }
            };
            sum.add(taken, plus as u32);
            flips.add(taken, u32::from(plus != 0));
            if change.is_some() {
                let to = if after.least == range.most {
                    &mut ups
                } else {
                    &mut downs
                };
                to.add(taken, 1);
            }
        }
        let all = all?;
        if let Some(number) = all.number() {
            let set = Effect::Set(Value::constant(number));
            return Some((range.number() != Some(number)).then_some(set));
        }
        for sum in [&mut sum, &mut flips, &mut ups, &mut downs] {
            self.shorten(sum);
        }
        if is_sum && sum == Value::constant(0) {
            return Some(None);
        }
        if range.has_two() && range.covers(all) {
            let one = |sum: &Value| match (sum.plus, &sum.terms.0[..]) {
                (0, &[(i, 1)]) => Some(i as usize),
                _ => None,
            };
            let nothing = Value::constant(0);
            let effect = match (one(&flips), one(&ups), one(&downs)) {
                _ if is_sum && flips == Value::constant(1) => Some(Effect::Flip(None)),
                (Some(i), ..) if is_sum => Some(Effect::Flip(Some(i))),
                (_, Some(i), _) if downs == nothing => Some(Effect::Raise(i)),
                (.., Some(i)) if ups == nothing => Some(Effect::Lower(i)),
                _ => None,
            };
            if effect.is_some() {
                return Some(effect);
            }
        }
        (is_sum && is_small(&sum)).then_some(Some(Effect::Add(sum)))
    }

    /// Whether the value of a cell after a round doesn't depend on the one before.
    fn is_set(&self, at: i32) -> bool {
        let mut routes = self.routes.iter().map(|&route| &self.samples.routes[route]);
        routes.all(|route| matches!(route.change(at), Some(Change::Set(_))))
    }

    /// Uses numbers that are there anyway instead of two others.
    fn shorten(&self, sum: &mut Value) {
        for (i, &(number, uses)) in self.blend.numbers.iter().enumerate() {
            if let Number::Without(a, b) = number
                && uses > 0
                && let Some(&times) = sum.terms.get(a as i32)
                && sum.terms.get(b as i32) == Some(&times.wrapping_neg())
            {
                let minus = times.wrapping_neg();
                sum.add(&Value::cell(a as i32), minus);
                sum.add(&Value::cell(b as i32), times);
                sum.add(&Value::cell(i as i32), times);
            }
        }
    }

    /// Finds out which cells a round needs when it begins.
    fn begin(&mut self) {
        let (samples, shift) = (self.samples, self.blend.shift);
        let routes = || self.routes.iter().map(|&route| &samples.routes[route]);
        let tested = |at: i32| routes().any(|route| route.tests(at));
        let changes = |at: i32| routes().any(|route| route.change(at).is_some());
        let effect = |at: i32| {
            let mut effects = self.blend.effects.iter();
            effects
                .find(|&&(cell, _)| cell == at)
                .map(|(_, effect)| effect)
        };
        // From the last round that a cell is there for to the first one.
        let mut cells = self.ranges.0.clone();
        cells.sort_unstable_by_key(|&(at, _)| if shift > 0 { at } else { -at });
        let mut heads: Vec<Head> = Vec::new();
        for &(at, range) in &cells {
            let later = heads.iter().any(|head| shift != 0 && head.at == at - shift);
            // Even if a round has no effect on a cell, that may only be because of its
            // range. So that has to be right.
            let needed = tested(at) || if changes(at) { !self.is_set(at) } else { later };
            if needed {
                heads.push(Head {
                    at,
                    range: Some(range).filter(|&range| range != samples.any()),
                    new: shift != 0 && self.ranges.get(at + shift).is_none(),
                    changed: false,
                    tested: tested(at),
                });
            }
        }
        heads.reverse();
        for i in 0..heads.len() {
            let before = heads[i].at + shift;
            let was = heads[..i]
                .iter()
                .any(|head| head.at == before && head.changed);
            heads[i].changed = was || effect(before).is_some();
        }
        self.blend.heads = heads;
    }
}

#[cfg(test)]
mod tests {
    use super::super::path::{Explorer, Paths};
    use super::*;
    use crate::program::Program;

    /// Follows the first loop of a program on these cells, from the one with this
    /// number. Returns a round for most of its paths.
    fn blend(source: &str, cells: Vec<u32>, at: usize) -> Option<Blend> {
        let mut program = Program::parse(source.as_bytes()).unwrap();
        let end = program.last(0);
        program.work_out_loop(0, end, false);
        let mut paths: Vec<_> = program.nests.iter().map(Paths::of).collect();
        let nest = program.nests.iter().position(|nest| nest.start == 0);
        let nest = nest.unwrap();
        let mut explorer = Explorer {
            program: &program,
            open: 1,
            samples: vec![(nest, Samples::new(0xff))],
            paths: &mut paths,
            cells,
            at,
            mask: 0xff,
            taken: 0,
            most: 100_000,
        };
        explorer.explore(nest);
        explorer.samples[0].1.blend()
    }

    /// Digits at each second cell but the first, which are 1 or 2.
    fn row() -> Vec<u32> {
        let digit = |place: u32| 1 + u32::from(place * place % 7 < 3);
        let cells = (0..100).flat_map(|place| [if place > 0 { digit(place) } else { 0 }, 0]);
        cells.collect()
    }

    fn head(at: i32, least: u32, most: u32, new: bool, changed: bool) -> Head {
        Head {
            at,
            range: Some(Range { least, most }),
            new,
            changed,
            tested: true,
        }
    }

    #[test]
    fn digits_turn_without_a_test() {
        // Each round turns a 1 into a 2 or the other way round, and goes on with the
        // next place to the left.
        let blend = blend("[-[>]++[<]>>[-]<<<]", row(), 198).unwrap();
        assert_eq!((blend.shift, blend.bounds), (-2, (-2, 1)));
        let heads = [
            head(-1, 0, 0, true, false),
            head(0, 1, 2, true, false),
            head(1, 0, 0, false, false),
        ];
        assert_eq!(blend.heads, heads);
        assert!(blend.tests.is_empty() && blend.limits.is_empty());
        assert!(matches!(blend.effects[..], [(0, Effect::Flip(None))]));
    }

    #[test]
    fn what_a_round_adds_is_a_sum_of_answers() {
        // For each 2, this adds 3 to the cell two places to the right, and otherwise 1.
        let source = "[>>>>+<<<<-[>>>>++<<<<>]+[<]>>[[-]<+>]<<<]";
        let blend = blend(source, row(), 190).unwrap();
        // The register of that digit holds 1 for a 2.
        assert_eq!(blend.numbers[0], (Number::Bit(0), 1));
        let sum = Value {
            plus: 1,
            terms: Cells(vec![(0, 2)]),
        };
        let [(4, Effect::Add(added))] = &blend.effects[..] else {
            panic!("{:?}", blend.effects)
        };
        assert_eq!(added, &sum);
    }

    #[test]
    fn cells_have_to_begin_with_what_a_round_makes_of_them() {
        // The digit at the next place becomes a 2, and so does the one after that if
        // this one is. But a round before has done that already, unless there was none.
        let source = "[-[>>>>[-]++<<<<>]+[<]>>[[-]<+>]<>>[-]++<<<<]";
        let blend = blend(source, row(), 190).unwrap();
        assert!(
            matches!(&blend.effects[..], [(2, Effect::Set(two))] if *two == Value::constant(2))
        );
        let known = Head {
            tested: false,
            ..head(4, 2, 2, false, true)
        };
        assert!(blend.heads.contains(&known), "{:?}", blend.heads);
    }

    #[test]
    fn rounds_leave_if_too_many_digits_are_full() {
        // This counts in binary. The cell at the beginning never changes.
        let cells = (0..40).map(|cell| u32::from(cell >= 2 && cell % 2 == 0));
        let blend = blend("[>>-[>>-]++[<<]>>]", cells.collect(), 2).unwrap();
        assert!(blend.shift == 0 && blend.goes_on());
        let changes = blend.effects.iter().map(|&(at, ref effect)| match effect {
            Effect::Flip(number) => (at, number.map(|i| blend.numbers[i].0)),
            _ => panic!("{effect:?}"),
        });
        let changes: Vec<_> = changes.collect();
        // Each digit turns if all before it are 2.
        assert_eq!(changes[..2], [(2, None), (4, Some(Number::Bit(2)))]);
        let digits: Vec<_> = changes.iter().map(|&(at, _)| at).collect();
        assert_eq!(digits, [2, 4, 6, 8]);
        assert!(matches!(blend.limits[..], [Limit { wrong: true, .. }]));
    }

    #[test]
    fn there_is_no_blend_for_just_one_path_or_different_distances() {
        // All digits are the same.
        let same = row().into_iter().map(|digit| digit.min(1)).collect();
        assert!(blend("[-[>]++[<]>>[-]<<<]", same, 198).is_none());
        // A 2 leads two places to the left, and a 1 only to the next one.
        assert!(blend("[-[+<<]+<<]", row(), 198).is_none());
    }
}
