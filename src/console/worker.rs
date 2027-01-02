//! A thread that sees to blocks that don't fill up, for systems without `timer.rs`.
//!
//! The program goes on meanwhile, and only waits while the thread writes.

use std::sync::{Mutex, OnceLock};
use std::thread::{self, Thread};
use std::time::Duration;

use super::blocks;

/// How long a block waits.
const WAIT: Duration = Duration::from_millis(5);

/// The program and the thread can't both use what's in here at once.
pub struct Lock<T>(Mutex<T>);

impl<T> Lock<T> {
    pub const fn new(value: T) -> Self {
        Self(Mutex::new(value))
    }

    pub fn with<R>(&self, work: impl FnOnce(&mut T) -> R) -> R {
        work(&mut self.0.lock().unwrap())
    }

    pub fn try_with<R>(&self, work: impl FnOnce(&mut T) -> R) -> Option<R> {
        Some(self.with(work))
    }
}

/// A thread needs nothing before its first [`start`].
pub fn prepare() {}

/// Tells the thread that there's something to see to, or says that there's no
/// thread.
pub fn start() -> bool {
    static WORKER: OnceLock<Option<Thread>> = OnceLock::new();
    let worker = WORKER.get_or_init(|| {
        let worker = thread::Builder::new().spawn(work).ok()?;
        Some(worker.thread().clone())
    });
    if let Some(worker) = worker {
        worker.unpark();
    }
    worker.is_some()
}

fn work() {
    let mut pause = WAIT;
    loop {
        // Without this, the thread meets the program everywhere in a test.
        if !cfg!(test) {
            thread::sleep(WAIT);
        }
        if blocks::late() {
            pause = WAIT;
        } else {
            // `start` ends the pause. But the system may have stopped the program for
            // a while just when it added a byte, so the thread also looks again by
            // itself, less and less often.
            thread::park_timeout(pause);
            pause *= 2;
        }
    }
}
