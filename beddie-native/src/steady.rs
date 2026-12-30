//! The engine counts its patience in frames: so many over the target before
//! textures are thinned, so many calm ones before they come back. A loading
//! screen draws many hundred frames a second. There the whole of it passes in
//! a moment, textures go and come back at once, and the engine takes that for
//! a card that cannot make up its mind: it waits up to eight times as long
//! afterwards, in play. Here a step is never shorter than [`EVERY_MS`]. In
//! play up to 125 frames a second nothing changes.

pub const EVERY_MS: u64 = 8;

/// The time `frames` take at the least.
pub const fn least_ms(frames: u64) -> u64 {
    frames.saturating_mul(EVERY_MS)
}

/// What came up between two steps.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Beat {
    due: u64,
    refused: u64,
    /// A refusal the PC's memory was not the only reason for.
    card_too: bool,
}

impl Beat {
    pub const NEW: Beat = Beat { due: 0, refused: 0, card_too: false };

    /// A frame at `now` (milliseconds) with so many refusals, `held` if only the
    /// PC's own memory stood in the way. When it is time for a step: the
    /// refusals since the last one, and whether all of them were held so.
    pub fn frame(&mut self, now: u64, refused: u64, held: bool) -> Option<(u64, bool)> {
        self.refused = self.refused.saturating_add(refused);
        self.card_too |= refused > 0 && !held;
        if now < self.due {
            return None;
        }
        // By the time it was due, not by now: at 144 frames a second every
        // other frame would do else, and that is 72 steps, not 125.
        let late = now - self.due;
        self.due = if late < EVERY_MS { self.due + EVERY_MS } else { now + EVERY_MS };
        // With no refusal there is only this frame's word.
        let said = (self.refused, if self.refused > 0 { !self.card_too } else { held });
        (self.refused, self.card_too) = (0, false);
        Some(said)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Steps in ten seconds of play at `fps`.
    fn steps(fps: u64) -> usize {
        let mut beat = Beat::NEW;
        (0..fps * 10).filter(|n| beat.frame(1000 + n * 1000 / fps, 0, false).is_some()).count()
    }

    #[test]
    fn play_steps_every_frame_and_a_loading_screen_no_faster_than_125() {
        for fps in [20, 30, 60, 100, 120] {
            assert_eq!(steps(fps), fps as usize * 10, "{fps}");
        }
        for fps in [144, 240, 1700] {
            assert!((1200..=1260).contains(&steps(fps)), "{fps}: {}", steps(fps));
        }
    }

    #[test]
    fn no_refusal_between_two_steps_is_lost() {
        let mut beat = Beat::NEW;
        assert_eq!(beat.frame(100, 0, false), Some((0, false)));
        assert_eq!(beat.frame(101, 3, true), None);
        assert_eq!(beat.frame(102, 0, false), None);
        assert_eq!(beat.frame(108, 2, true), Some((5, true)));
        assert_eq!(beat.frame(109, 1, false), None);
        assert_eq!(beat.frame(117, 1, true), Some((2, false)));
        assert_eq!(beat.frame(126, 0, true), Some((0, true)));
    }

    #[test]
    fn after_a_pause_the_steps_are_not_made_up_for() {
        let mut beat = Beat::NEW;
        beat.frame(0, 0, false);
        assert!(beat.frame(60_000, 0, false).is_some());
        assert!(beat.frame(60_001, 0, false).is_none());
    }
}
