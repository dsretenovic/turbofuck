//! Output in blocks.
//!
//! How large a block gets depends on how fast the program prints. One that prints
//! a lot fills whole blocks, and one that takes a while for each byte has every
//! byte written at once.
//!
//! A program may also stop printing and compute for hours, so even part of a block
//! has to reach the reader promptly. That's what the timer is for, which is a thread
//! on some systems. It only starts once a program has run for a moment, because many
//! end before that.

use std::cell::UnsafeCell;
use std::io::{self, Write};
use std::ptr;
use std::slice;
use std::time::{Duration, Instant};

use super::timer::{self, Lock};
use crate::machine::{Output, Room};

const SIZE: usize = 8192;

/// The bytes of a block, which the program fills by itself.
struct Bytes(UnsafeCell<[u8; SIZE]>);

// SAFETY: each byte is only read after it has been written, and only written
// again after `Block::clear`.
unsafe impl Sync for Bytes {}

static BYTES: Bytes = Bytes(UnsafeCell::new([0; SIZE]));
static ROOM: Room = Room::none();

/// What's known about the block. Whoever uses this locks it. A program adds bytes
/// without that, because the timer never changes where the next one goes.
struct Block {
    /// Where to write it.
    output: Option<Box<dyn Write + Send>>,
    /// Where the bytes that still have to be written start.
    start: usize,
    /// Whether the program has only just begun. What it prints can wait then,
    /// even without the timer.
    early: bool,
    /// Whether the timer is running.
    timed: bool,
    /// How many bytes to collect before they're written.
    size: usize,
    /// Nothing until the first block is full or the timer has gone off: many
    /// programs end before that.
    pace: Option<Pace>,
}

/// How fast the program prints.
struct Pace {
    /// When it was measured first, and last.
    began: Instant,
    last: Instant,
}

impl Pace {
    /// The least and the most time that a program should print into a block.
    const LEAST: Duration = Duration::from_micros(400);
    const MOST: Duration = Duration::from_millis(5);

    fn new() -> Self {
        let began = Instant::now();
        Self { began, last: began }
    }

    /// How long the program should print into a block: longer if it has run for
    /// longer, so its output is only late by a small part of the time it took. To
    /// write a block takes a microsecond, but the program is slower for a while
    /// after that, which makes it 7 microseconds all in all.
    fn goal(&self, now: Instant) -> Duration {
        ((now - self.began) / 64).clamp(Self::LEAST, Self::MOST)
    }

    /// Measures again, after this many bytes. Returns how many to collect next, if
    /// it was this many the last time, or nothing if they can still wait: many
    /// programs print all they have at once and end.
    fn measure(&mut self, count: usize, size: usize) -> Option<usize> {
        let now = Instant::now();
        if count < SIZE && now - self.began < Self::LEAST {
            return None;
        }
        let (goal, taken) = (self.goal(now), now - self.last);
        self.last = now;
        Some(if taken < goal {
            // Not much more at once, because it may take a break soon.
            (2 * size).min(SIZE)
        } else {
            let count = count as u128 * goal.as_nanos() / taken.as_nanos();
            (count as usize).max(1)
        })
    }
}

static BLOCK: Lock<Block> = Lock::new(Block {
    output: None,
    start: 0,
    early: true,
    timed: false,
    size: SIZE,
    pace: None,
});

impl Block {
    /// The bytes that still have to be written.
    fn waiting(&self) -> &'static [u8] {
        let start = BYTES.0.get().cast::<u8>();
        let end = ROOM.next().addr() - start.addr();
        // SAFETY: the program has added all bytes up to the end.
        unsafe { slice::from_raw_parts(start.add(self.start), end - self.start) }
    }

    /// Lets the program add as many bytes to the block as there are, or one if it's
    /// empty.
    fn collect(&mut self, count: usize) {
        self.size = count.max(1);
        let next = ROOM.next();
        // SAFETY: both ends are in the block, and only the program writes to the
        // bytes between them.
        unsafe { ROOM.open(next, next.add(self.size.min(SIZE - count) - 1)) };
    }

    /// Goes on with an empty block. The byte that fills it goes through
    /// [`Blocks`] again.
    fn clear(&mut self) {
        self.start = 0;
        self.timed = self.timed || self.size > 1 && !self.early && timer::start();
        // Later nothing can wait without the timer.
        let room = if self.timed || self.early {
            self.size - 1
        } else {
            0
        };
        let first = BYTES.0.get().cast::<u8>();
        // SAFETY: only the program writes to the bytes from now on.
        unsafe { ROOM.open(first, first.add(room)) };
    }

    #[cfg_attr(sections, unsafe(link_section = env!("START_SECTION")))]
    fn write_out(&mut self) -> io::Result<()> {
        let waiting = self.waiting();
        // Nothing can be added before this is done.
        self.clear();
        match &mut self.output {
            Some(output) => output.write_all(waiting),
            None => Ok(()),
        }
    }
}

/// Writes what has waited for too long, and says whether to come back later. The
/// program can be anywhere, even in the middle of adding a byte.
pub(super) fn late() -> bool {
    let timed = BLOCK.try_with(|block| {
        // If there was room until now, more may be on its way.
        let open = ROOM.is_open();
        // The next byte goes straight out, and shows how fast the program is.
        ROOM.close();
        let waiting = block.waiting();
        block.timed = open || !waiting.is_empty();
        if block.pace.is_none() {
            block.size = 1;
        }
        if !waiting.is_empty()
            && let Some(output) = &mut block.output
        {
            // After an error they stay here. The next byte meets the same error,
            // and the program can deal with it then.
            block.start += output.write(waiting).unwrap_or(0);
        }
        block.timed
    });
    // The program is using the block if it's locked.
    timed.unwrap_or(true)
}

/// Standard output in blocks.
pub(super) struct Blocks(());

impl Blocks {
    pub fn new(output: Box<dyn Write + Send>) -> Self {
        BLOCK.with(|block| {
            block.output = Some(output);
            block.clear();
        });
        Self(())
    }
}

impl Write for Blocks {
    /// The program only calls this when there's no room: for the byte that fills a
    /// block, and for the next one after the timer has gone off.
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let Some(&byte) = bytes.first() else {
            return Ok(0);
        };
        BLOCK.with(|block| {
            let next = ROOM.next();
            // SAFETY: the room always ends before the last byte of a block.
            unsafe {
                next.write(byte);
                ROOM.open(next.add(1), ptr::null_mut());
            }
            let count = next.addr() + 1 - BYTES.0.get().addr();
            let pace = block.pace.get_or_insert_with(Pace::new);
            let size = pace.measure(count, block.size);
            block.timed = block.timed || size.is_none() && timer::start();
            if size.is_none() && block.timed {
                block.collect(count);
                return Ok(());
            }
            block.size = size.unwrap_or(1);
            block.write_out()
        })?;
        Ok(1)
    }

    #[cfg_attr(sections, unsafe(link_section = env!("START_SECTION")))]
    fn flush(&mut self) -> io::Result<()> {
        BLOCK.with(Block::write_out)
    }
}

impl Output for Blocks {
    #[cfg_attr(sections, unsafe(link_section = env!("START_SECTION")))]
    fn room(&self) -> &'static Room {
        &ROOM
    }

    #[cfg_attr(sections, unsafe(link_section = env!("START_SECTION")))]
    fn be_prompt(&mut self) -> io::Result<()> {
        BLOCK.with(|block| {
            if !block.early {
                return Ok(());
            }
            timer::prepare();
            block.early = false;
            block.timed = timer::start();
            if !block.timed {
                return block.write_out();
            }
            if block.pace.is_none() {
                // So much has taken as long as a block may take at first. The
                // timer would only notice much later that no more is coming.
                block.collect(block.waiting().len());
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use std::hint::spin_loop;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;

    /// What the byte at each place has to be.
    fn value(at: usize) -> u8 {
        (at ^ at >> 8 ^ at >> 16) as u8
    }

    static ARRIVED: AtomicUsize = AtomicUsize::new(0);

    struct Reader;

    impl Write for Reader {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            let arrived = ARRIVED.load(Ordering::Relaxed);
            for (at, &byte) in (arrived..).zip(bytes) {
                assert_eq!(byte, value(at), "byte {at}");
            }
            ARRIVED.store(arrived + bytes.len(), Ordering::Release);
            Ok(bytes.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn all_bytes_arrive_once_while_the_program_goes_on() {
        let mut output = Blocks::new(Box::new(Reader));
        // The timer goes off when the program has just found room for a byte.
        let next = ROOM.next();
        assert!(late());
        // SAFETY: there was room, and there's no thread yet.
        unsafe {
            next.write(value(0));
            ROOM.open(next.add(1), ptr::null_mut());
        }
        assert!(late());
        assert_eq!(ARRIVED.load(Ordering::Acquire), 1);
        assert!(!late());

        output.be_prompt().unwrap();
        let room = output.room();
        let (mut printed, mut random) = (1, 1_u32);
        for round in 0..20_000 {
            random ^= random << 13;
            random ^= random >> 17;
            random ^= random << 5;
            // The thread finds the empty block at any moment: before a few bytes,
            // or between them.
            if random >> 31 == 0 {
                output.flush().unwrap();
            }
            for _ in 0..(random >> 8) % 300 {
                spin_loop();
            }
            let count = if random >> 30 & 1 == 0 {
                1
            } else {
                random % 300
            };
            for _ in 0..count {
                let byte = value(printed);
                if !room.put(byte) {
                    output.write_all(&[byte]).unwrap();
                }
                printed += 1;
            }
            // Now the program computes, and prints nothing for a while.
            let since = Instant::now();
            while ARRIVED.load(Ordering::Acquire) < printed {
                assert!(since.elapsed() < Duration::from_secs(20), "round {round}");
                spin_loop();
            }
        }
        assert_eq!(ARRIVED.load(Ordering::Acquire), printed);
    }
}
