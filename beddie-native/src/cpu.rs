//! The launcher's faster processor mode: what a frame costs the processor is
//! shared out better. Every part is off without it, and has a variable of its
//! own that goes first.

pub const MODE: &str = "LARP_BEDDIE_FAST_CPU";
/// The title's main thread looks for a moment before it sleeps ([`Places`]).
pub const LOOK: &str = "LARP_BEDDIE_WAIT_LOOK";
/// What a draw's tables lead to is asked for before it is read.
pub const AHEAD: &str = "LARP_BEDDIE_DRAW_AHEAD";

pub fn fast() -> bool {
    std::env::var(MODE).is_ok_and(|v| v.trim() == "1")
}

/// Whether the part with the variable `own` runs.
pub fn part(own: &str) -> bool {
    super::on(std::env::var(own).ok().as_deref(), fast().then_some("1"))
}

/// A place in the title's code that waits, and how much trust looking there
/// has earned.
#[derive(Clone, Copy, Default, Debug)]
struct Place {
    at: u64,
    trust: u8,
    left_out: u8,
}

const FULL: u8 = 8;
const BEGINS: u8 = 4;
/// Where looking did not pay, one wait in so many is looked at all the same.
const AGAIN: u8 = 32;

/// What the looks were good for since the last time somebody asked.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct Looks {
    pub waits: u32,
    pub looked: u32,
    pub paid: u32,
}

/// Judges each waiting place by itself: most of the title's waits are far
/// longer than a look, and looking there only takes a processor from those
/// who do the work.
#[derive(Debug)]
pub struct Places {
    known: [Place; 32],
    pub looks: Looks,
}

impl Places {
    pub const NEW: Places = Places { known: [Place { at: 0, trust: 0, left_out: 0 }; 32], looks: Looks { waits: 0, looked: 0, paid: 0 } };

    fn of(&mut self, at: u64) -> Option<&mut Place> {
        let k = self.known.iter().position(|p| p.at == at || p.at == 0)?;
        let p = &mut self.known[k];
        if p.at == 0 {
            *p = Place { at, trust: BEGINS, left_out: 0 };
        }
        Some(p)
    }

    /// Whether the wait at `at` is looked at (never nought). Where there is no
    /// room to remember a place, it is not.
    pub fn worth(&mut self, at: u64) -> bool {
        self.looks.waits += 1;
        let Some(p) = self.of(at) else { return false };
        if p.trust == 0 {
            p.left_out += 1;
            if p.left_out < AGAIN {
                return false;
            }
            p.left_out = 0;
        }
        self.looks.looked += 1;
        true
    }

    /// The look at `at` ended with the wait over, or it did not.
    pub fn told(&mut self, at: u64, over: bool) {
        self.looks.paid += u32::from(over);
        let Some(p) = self.of(at) else { return };
        p.trust = match (over, p.trust) {
            (true, 0) => BEGINS,
            (true, t) => (t + 2).min(FULL),
            (false, t) => t.saturating_sub(1),
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn looked(p: &mut Places, at: u64, over: bool, waits: u32) -> u32 {
        (0..waits)
            .filter(|_| {
                let worth = p.worth(at);
                if worth {
                    p.told(at, over);
                }
                worth
            })
            .count() as u32
    }

    #[test]
    fn a_long_wait_is_soon_left_alone_and_a_short_one_is_not() {
        let mut p = Places::NEW;
        assert_eq!(looked(&mut p, 1, false, 4), 4);
        assert_eq!(looked(&mut p, 1, false, 320), 10, "one in so many");
        assert_eq!(looked(&mut p, 2, true, 100), 100, "each place by itself");
        assert_eq!(p.looks, Looks { waits: 424, looked: 114, paid: 100 });
    }

    #[test]
    fn a_place_whose_waits_become_short_is_looked_at_again() {
        let mut p = Places::NEW;
        looked(&mut p, 1, false, 20);
        assert!(looked(&mut p, 1, true, 100) >= 68);
        // One long wait among short ones changes nothing.
        looked(&mut p, 1, false, 1);
        assert_eq!(looked(&mut p, 1, true, 10), 10);
    }

    #[test]
    fn more_places_than_there_is_room_for_are_not_looked_at() {
        let mut p = Places::NEW;
        for at in 1..=32 {
            assert!(p.worth(at));
        }
        assert!(!p.worth(33));
        p.told(33, true);
        assert!(p.worth(32));
    }
}
