//! Beddie: threads that help those that read the game's files while much waits for them (`LARP_SMALL_READS`; on with `LARP_SMALL_CARD=1`).
//!
//! A quarter of the processor's threads read and unpack ([`super::reads`]), on a processor with two kinds of cores on the slower ones. That is enough
//! nearly always. Who drives fast asks for so much at a time that a read waits its turn for most of a second. Then one or two more take from the same
//! queue. They sleep until enough waits that the others would be at it for longer than a frame, and again when that is nearly done. They run on
//! whichever processor has time for them, below everybody else for what nobody waits for.
use windows_sys::Win32::System::Threading::{GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_BELOW_NORMAL, THREAD_PRIORITY_NORMAL};

const MIB: u64 = 1 << 20;
/// What waits when they begin, and when they stop, as the queue counts it: unpacked bytes, and a little for each read.
const BEGIN: u64 = 12 * MIB;
const STOP: u64 = 3 * MIB;

pub(super) fn begins(waits: u64) -> bool {
    waits >= BEGIN
}

pub(super) fn goes_on(waits: u64) -> bool {
    waits >= STOP
}

/// How many there are on a processor of so many threads: none where the frame's own have no room beside them.
fn of(threads: usize) -> usize {
    match threads {
        ..8 => 0,
        8..12 => 1,
        _ => 2,
    }
}

pub(super) fn threads(on: bool) -> usize {
    if on { std::thread::available_parallelism().map_or(0, |n| of(n.get())) } else { 0 }
}

/// This thread is below the others until this goes.
pub(super) struct Below(std::marker::PhantomData<*mut ()>);

pub(super) fn rank(can_wait: bool) -> Option<Below> {
    // SAFETY: this thread's own.
    let below = can_wait && unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL) } != 0;
    below.then_some(Below(std::marker::PhantomData))
}

impl Drop for Below {
    fn drop(&mut self) {
        // SAFETY: as above.
        unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_NORMAL) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_processors_have_none() {
        assert_eq!([4, 6, 8, 11, 12, 32].map(of), [0, 0, 1, 1, 2, 2]);
        assert_eq!(threads(false), 0);
    }

    #[test]
    fn they_stop_later_than_they_would_begin() {
        assert!(!begins(BEGIN - 1) && begins(BEGIN));
        assert!(goes_on(BEGIN - 1) && goes_on(STOP) && !goes_on(STOP - 1));
    }
}
