//! A timer that sees to blocks that don't fill up.
//!
//! The system interrupts the program when it goes off. To start a thread for that
//! takes longer than many programs run.

use std::cell::UnsafeCell;
use std::ffi::{c_int, c_void};
use std::ptr;
use std::sync::atomic::{AtomicBool, Ordering};

use super::blocks;

unsafe extern "C" {
    fn setitimer(which: c_int, value: &[i64; 4], old: *mut [i64; 4]) -> c_int;
    fn signal(signal: c_int, handler: extern "C" fn(c_int)) -> usize;
    fn write(descriptor: c_int, bytes: *const c_void, count: usize) -> isize;
}

/// Counts only the time the program computes. Waiting for input isn't part of
/// it, but by then there's nothing left to write.
const ITIMER_VIRTUAL: c_int = 1;
const SIGVTALRM: c_int = 26;

/// How long a block waits: no time between repetitions, because there are none,
/// and then 0 seconds and this many microseconds. A Mac only looks at the timer
/// every 10 milliseconds, so it can take twice as long.
const WAIT: [i64; 4] = [0, 0, 0, 5000];

/// The timer can interrupt the program at any point, also while it changes what's
/// in here. So whoever uses that locks it, and the timer comes back later if it's
/// locked.
pub struct Lock<T> {
    locked: AtomicBool,
    value: UnsafeCell<T>,
}

// SAFETY: whoever uses the value has locked it.
unsafe impl<T: Send> Sync for Lock<T> {}

impl<T> Lock<T> {
    pub const fn new(value: T) -> Self {
        Self {
            locked: AtomicBool::new(false),
            value: UnsafeCell::new(value),
        }
    }

    pub fn with<R>(&self, work: impl FnOnce(&mut T) -> R) -> R {
        self.try_with(work)
            .expect("the timer is done before the program goes on")
    }

    pub fn try_with<R>(&self, work: impl FnOnce(&mut T) -> R) -> Option<R> {
        if self.locked.swap(true, Ordering::Acquire) {
            return None;
        }
        // SAFETY: it's locked now.
        let result = work(unsafe { &mut *self.value.get() });
        self.locked.store(false, Ordering::Release);
        Some(result)
    }
}

/// Has to come before the first [`start`]. On a Mac with Apple silicon, a function
/// is looked up when it's first called, as `start/mac.rs` says, and `go_off` isn't
/// allowed to do that.
pub fn prepare() {
    if cfg!(apple_silicon) {
        // SAFETY: it's 0 bytes, and there's no file -1.
        unsafe { write(-1, ptr::null(), 0) };
    }
}

/// Starts the timer, or says that it can't.
pub fn start() -> bool {
    // SAFETY: `go_off` does only what's allowed at any point of a program.
    unsafe {
        signal(SIGVTALRM, go_off);
        setitimer(ITIMER_VIRTUAL, &WAIT, ptr::null_mut()) == 0
    }
}

/// The system calls this in the middle of anything the program does, so it can't
/// use much of the standard library.
extern "C" fn go_off(_: c_int) {
    if blocks::late() {
        start();
    }
}
