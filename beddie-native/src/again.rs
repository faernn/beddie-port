//! A texture the card has no room for is asked for again.
//!
//! The engine asks once. If the card is full in that very moment, the texture
//! is never made: what has just been read is lost, and the wall stays coarse
//! until the game streams it anew. On a full card something goes every few
//! frames, so a short wait mostly finds room. It is one of the storage threads
//! that waits, never one a frame depends on, and one at a time.

/// Between two asks, in milliseconds: a third of a second in all.
const NAPS_MS: [u64; 6] = [5, 10, 20, 40, 80, 160];
/// After asking in vain nobody waits for this long: the card is full for good.
const REST_MS: u64 = 1000;

/// Until when nobody waits.
#[derive(Clone, Copy, Debug, Default)]
pub struct Rest(u64);

impl Rest {
    pub const NEW: Rest = Rest(0);

    /// Asks with `make` until it is there or there is no more sense in it.
    /// `wanted`: whether anybody would still take it. `nap` sleeps for so many
    /// milliseconds and says the time after it.
    pub fn ask(
        &mut self, mut now: u64, wanted: impl Fn() -> bool, mut nap: impl FnMut(u64) -> u64, mut make: impl FnMut() -> bool,
    ) -> bool {
        for ms in NAPS_MS {
            if now < self.0 || !wanted() {
                return false;
            }
            now = nap(ms);
            if make() {
                return true;
            }
        }
        self.0 = now.saturating_add(REST_MS);
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    /// Asks at `from`, with room from `room` on: what came of it and when.
    fn ask(rest: &mut Rest, from: u64, room: u64) -> (bool, u64) {
        let clock = Cell::new(from);
        let nap = |ms| {
            clock.set(clock.get() + ms);
            clock.get()
        };
        let made = rest.ask(from, || true, nap, || clock.get() >= room);
        (made, clock.get() - from)
    }

    #[test]
    fn room_that_comes_soon_is_taken_soon() {
        assert_eq!(ask(&mut Rest::default(), 1000, 1003), (true, 5));
        assert_eq!(ask(&mut Rest::default(), 1000, 1070), (true, 75));
    }

    #[test]
    fn a_card_full_for_good_costs_a_third_of_a_second_once_a_second() {
        let mut rest = Rest::NEW;
        assert_eq!(ask(&mut rest, 1000, u64::MAX), (false, 315));
        assert_eq!(ask(&mut rest, 1400, 0), (false, 0));
        assert_eq!(ask(&mut rest, 2315, 0), (true, 5));
    }

    #[test]
    fn nobody_waits_for_what_nobody_wants() {
        assert!(!Rest::default().ask(0, || false, |_| panic!("slept"), || panic!("asked")));
    }
}
