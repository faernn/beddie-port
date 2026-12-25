//! Slow calls to the driver, for the hitch line (`LARP_HITCH_MS` on): what
//! the frame's time went to inside a named call of ours, how many times
//! and for how long, the longest first. Adapted from clancy-larp 2.1.0
//! `hitch.rs` (`DriverCall`, GPL-3.0-or-later).
//!
//! Only the calls that can hold a frame are timed ([`DriverCall::of`]
//! where they happen): the relay's submissions, a memory priority told the
//! system, a placed texture made. A call of these under a millisecond is
//! not noted: it takes no lock and no text.

use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering::Relaxed;
use std::time::Instant;

/// Calls to the driver since the last present that took [`SLOW_US`] or
/// more, of those timed: what, how many, us. Each is counted whole in the
/// frame it ends in.
static SLOW: std::sync::Mutex<Vec<(&'static str, u32, u64)>> = std::sync::Mutex::new(Vec::new());
/// A quicker call is not noted: it takes no lock and no text.
const SLOW_US: u64 = 1_000;
/// Set once the hitch threshold is known not to be 0 (`LARP_HITCH_MS`).
static ON: AtomicU64 = AtomicU64::new(0);

thread_local! {
    /// This thread is in a [`DriverCall`].
    static IN_CALL: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// The hitch line's driver part, taken at the present: the slow calls the
/// threads made, the longest first, and their sum.
pub(crate) fn take_since_present() -> Vec<(&'static str, u32, u64)> {
    std::mem::take(&mut *SLOW.lock().unwrap_or_else(|e| e.into_inner()))
}

/// The part's text: `no slow call to the driver among those timed`, or the
/// five longest with their time and count.
pub(crate) fn part(slow: &[(&'static str, u32, u64)]) -> String {
    let mut slow = slow.to_vec();
    slow.sort_by_key(|s| std::cmp::Reverse(s.2));
    if slow.is_empty() {
        return "no slow call to the driver among those timed".to_owned();
    }
    let all: u64 = slow.iter().map(|s| s.2).sum();
    let each: Vec<String> = slow
        .iter()
        .take(5)
        .map(|(what, n, us)| format!("{what} {:.0} ms in {n}", *us as f64 / 1e3))
        .collect();
    format!("slow calls to the driver {:.0} ms over the threads ({})", all as f64 / 1e3, each.join(", "))
}

/// The layer's hitch threshold, told once by [`host::frame`](crate::host):
/// no call is timed while `LARP_HITCH_MS` is off (0), so a quiet run pays
/// nothing.
pub(crate) fn set_on(threshold_us: u64) {
    ON.store(threshold_us, Relaxed);
}

fn add_slow(what: &'static str, us: u64) {
    let mut slow = SLOW.lock().unwrap_or_else(|e| e.into_inner());
    match slow.iter_mut().find(|s| s.0 == what) {
        Some(s) => (s.1, s.2) = (s.1 + 1, s.2 + us),
        None => slow.push((what, 1, us)),
    }
}

/// Times one call to the driver (`what`), from here to its drop. One made
/// inside another on the same thread (a creation and its try again) is the
/// outer one's time, counted once.
pub(crate) struct DriverCall {
    what: &'static str,
    /// `None` inside another.
    began: Option<Instant>,
}

impl DriverCall {
    pub(crate) fn of(what: &'static str) -> Self {
        let began = if ON.load(Relaxed) != 0 {
            (!IN_CALL.with(|c| c.replace(true))).then(Instant::now)
        } else {
            IN_CALL.with(|c| c.set(false));
            None
        };
        Self { what, began }
    }
}

impl Drop for DriverCall {
    fn drop(&mut self) {
        let Some(began) = self.began else { return };
        IN_CALL.with(|c| c.set(false));
        let us = began.elapsed().as_micros() as u64;
        if us >= SLOW_US {
            add_slow(self.what, us);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{add_slow, part, DriverCall};

    #[test]
    fn slow_calls_sum_by_name_and_name_the_longest_first() {
        let mut slow: Vec<(&'static str, u32, u64)> = Vec::new();
        add_slow_into(&mut slow, "a submission", 1_500);
        add_slow_into(&mut slow, "a submission", 500);
        add_slow_into(&mut slow, "a memory priority", 2_000);
        assert_eq!(slow, [("a submission", 2, 2_000), ("a memory priority", 1, 2_000)]);
        let text = part(&slow);
        assert!(text.contains("slow calls to the driver 4 ms over the threads"));
        assert!(text.starts_with("slow calls to the driver 4 ms over the threads (a submission 2 ms in 2"));
    }

    fn add_slow_into(slow: &mut Vec<(&'static str, u32, u64)>, what: &'static str, us: u64) {
        match slow.iter_mut().find(|s| s.0 == what) {
            Some(s) => (s.1, s.2) = (s.1 + 1, s.2 + us),
            None => slow.push((what, 1, us)),
        }
    }

    #[test]
    fn a_call_inside_another_is_the_outer_ones_time() {
        // ON is 0 in tests (nothing timed): the guard still balances.
        let outer = DriverCall::of("outer");
        {
            let inner = DriverCall::of("inner");
            drop(inner);
        }
        drop(outer);
        let alone = DriverCall::of("alone");
        drop(alone);
    }

    #[test]
    fn the_part_of_nothing_is_a_saying() {
        assert_eq!(part(&[]), "no slow call to the driver among those timed");
    }
}
