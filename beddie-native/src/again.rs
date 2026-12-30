//! A texture the card has no room for is asked for again.
//!
//! The engine asks once. If the card is full in that very moment, the texture
//! is never made: what has just been read is lost, and the wall stays coarse
//! until the game streams it anew. On a full card something goes every few
//! frames, so a short wait mostly finds room. It is a thread that
//! makes textures that waits, never one a frame or a read depends on, and one at a time. Meanwhile what
//! is only kept for later goes ([`makes_room`]): it lies in the same heaps.

/// Between two asks, in milliseconds: a third of a second in all.
const NAPS_MS: [u64; 6] = [5, 10, 20, 40, 80, 160];
/// After asking in vain nobody waits for this long: the card is full for good.
const REST_MS: u64 = 1000;

/// So long after a refusal nothing is kept for later.
const ROOM_MS: u64 = 1000;

/// Whether what nobody shows is to go: a texture was refused at `refused`
/// (0: none was yet).
pub fn makes_room(now: u64, refused: u64) -> bool {
    refused != 0 && now.saturating_sub(refused) < ROOM_MS
}

/// Of `kept` bytes that nobody shows, those that may stay this frame while
/// there is to be room. Not all go at once: letting go of hundreds of
/// textures in one frame is a hitch of its own.
pub fn may_stay(kept: u64) -> u64 {
    const A_FRAME: u64 = 64 << 20;
    kept.saturating_sub(A_FRAME)
}

/// Whether the bytes for a texture that is not made yet stay in the queue: the
/// frame that sends them would ask for the texture, and its word is the last.
/// `since`: when they were first held (0: not yet), which this notes.
pub fn holds(now: u64, refused: u64, since: &mut u64) -> bool {
    if !makes_room(now, refused) {
        return false;
    }
    if *since == 0 {
        *since = now.max(1);
    }
    now.saturating_sub(*since) < ROOM_MS
}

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
    fn what_is_kept_goes_for_a_second_after_a_refusal() {
        assert!(!makes_room(500, 0));
        assert!(makes_room(5000, 5000) && makes_room(5999, 5000));
        assert!(!makes_room(6000, 5000));
        // (Another thread's clock may be a little ahead.)
        assert!(makes_room(4999, 5000));
    }

    #[test]
    fn what_is_kept_goes_within_a_few_frames_and_not_in_one() {
        let (mut kept, mut frames) = (210u64 << 20, 0);
        while kept > 0 {
            assert!(kept - may_stay(kept) <= 64 << 20);
            (kept, frames) = (may_stay(kept), frames + 1);
        }
        assert_eq!(frames, 4);
    }

    #[test]
    fn bytes_are_held_for_a_second_at_the_most_however_long_the_card_refuses() {
        let mut since = 0;
        assert!(!holds(3000, 0, &mut since) && since == 0);
        assert!(holds(3000, 3000, &mut since) && holds(3999, 3990, &mut since));
        assert!(!holds(4000, 4000, &mut since) && !holds(9000, 9000, &mut since));
    }

    #[test]
    fn nobody_waits_for_what_nobody_wants() {
        assert!(!Rest::default().ask(0, || false, |_| panic!("slept"), || panic!("asked")));
    }
}
