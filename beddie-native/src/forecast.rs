//! Whether the card will be full soon.
//!
//! The engine thins far textures once the card's use is over its target. On a
//! small card that is late: what is on its way lands in the same second, and
//! Windows starts to move memory out. Here the last second's growth is carried
//! forward; when it would pass the target within [`AHEAD_MS`], that is said
//! early, and the engine takes one level off the farthest textures only.

/// How far ahead is looked.
pub const AHEAD_MS: u64 = 1500;
/// The growth is measured over this long, and not before half of it is known.
const OVER_MS: u64 = 1000;
/// Said once, it holds this long, so that it does not go on and off.
pub const HOLD_MS: u64 = 2000;
/// Growth slower than this, in bytes a second, says nothing.
const LEAST_RATE: i128 = 32 << 20;
/// With more room than an eighth of the target nothing is said, however fast
/// the growth: a load fills an empty card quickly and stops by itself.
const NEAR: u64 = 8;
/// Looks kept: one in [`EVERY_MS`].
const LOOKS: usize = 24;
const EVERY_MS: u64 = 50;

/// The card's use over the last second.
#[derive(Clone, Copy, Debug)]
pub struct Trend {
    looks: [(u64, u64); LOOKS],
    len: usize,
    until: u64,
}

impl Default for Trend {
    fn default() -> Self {
        Self::NEW
    }
}

impl Trend {
    pub const NEW: Trend = Trend { looks: [(0, 0); LOOKS], len: 0, until: 0 };

    /// A look at `now` (milliseconds): `used` bytes with `target` as the most
    /// there should be. True while the card is about to be full.
    pub fn look(&mut self, now: u64, used: u64, target: u64) -> bool {
        if target != 0 && used >= target {
            // It has happened: the engine's own rule for it goes on from
            // here. Neither what was said nor the growth that led here may
            // delay its recovery.
            (self.len, self.until) = (0, 0);
            return false;
        }
        match self.len.checked_sub(1).map(|last| self.looks[last].0) {
            // The clock went back, or nothing was seen for a while (a pause):
            // what was before says nothing about now.
            Some(last) if now < last || now - last > OVER_MS => *self = Self::NEW,
            Some(last) if now - last < EVERY_MS => return now < self.until,
            _ => {}
        }
        if self.len == LOOKS {
            self.looks.copy_within(1.., 0);
            self.len -= 1;
        }
        self.looks[self.len] = (now, used);
        self.len += 1;
        if self.passes(now, used, target) {
            self.until = now.saturating_add(HOLD_MS);
        }
        now < self.until
    }

    /// What the last [`Self::look`] said, still at `now`.
    pub fn says(&self, now: u64) -> bool {
        now < self.until
    }

    fn passes(&self, now: u64, used: u64, target: u64) -> bool {
        if used >= target || target - used > target / NEAR {
            return false;
        }
        self.rate(now).is_some_and(|rate| {
            rate >= LEAST_RATE
                && i128::from(used) + rate * i128::from(AHEAD_MS) / 1000 > i128::from(target)
        })
    }

    /// Bytes a second: between the middle of the older and of the newer half
    /// of the looks, so that one odd look does not decide.
    fn rate(&self, now: u64) -> Option<i128> {
        let looks = &self.looks[..self.len];
        let from = looks.iter().position(|&(at, _)| now - at <= OVER_MS)?;
        let looks = &looks[from..];
        if looks.len() < 4 || now - looks[0].0 < OVER_MS / 2 {
            return None;
        }
        let middle = |part: &[(u64, u64)]| {
            let n = part.len() as u128;
            let sum = part.iter().fold((0u128, 0u128), |s, l| (s.0 + u128::from(l.0), s.1 + u128::from(l.1)));
            ((sum.0 / n) as i64, (sum.1 / n) as i128)
        };
        let (old, new) = looks.split_at(looks.len() / 2);
        let ((t0, b0), (t1, b1)) = (middle(old), middle(new));
        (t1 > t0).then(|| (b1 - b0) * 1000 / i128::from(t1 - t0))
    }
}

/// What became of the card, to tell in play whether [`Trend`] helps: the same
/// figures come with it on and off.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    /// Times the card went over its target, and those said before.
    pub times: u64,
    pub foreseen: u64,
    /// Milliseconds over it, and the most it was over, in bytes.
    pub over_ms: u64,
    pub most: u64,
    over: bool,
    said: bool,
    last: Option<u64>,
}

impl Tally {
    pub const NEW: Tally = Tally { times: 0, foreseen: 0, over_ms: 0, most: 0, over: false, said: false, last: None };

    /// A look at `now`, the figures as [`Trend::look`] had them, and what it said.
    pub fn look(&mut self, now: u64, used: u64, target: u64, said: bool) {
        let over = target != 0 && used >= target;
        if over {
            if !self.over {
                self.times += 1;
                self.foreseen += u64::from(self.said);
            } else if let Some(last) = self.last {
                // (A pause is not time over the target.)
                self.over_ms += now.saturating_sub(last).min(OVER_MS);
            }
            self.most = self.most.max(used - target);
        }
        (self.over, self.said, self.last) = (over, said, Some(now));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const M: u64 = 1 << 20;
    const TARGET: u64 = 5000 * M;

    fn run(from: u64, a_second: i64, ms: u64) -> Option<u64> {
        let mut t = Trend::NEW;
        (0..ms).step_by(16).find(|&at| {
            let used = (from * M) as i64 + a_second * M as i64 * at as i64 / 1000;
            t.look(at, used as u64, TARGET)
        })
    }

    #[test]
    fn fast_growth_near_the_target_is_said_before_the_target_is_reached() {
        // 4500 MB and 300 MB/s: the target comes after 1667 ms.
        let said = run(4500, 300, 1600).expect("said early");
        assert!(said < 1000, "{said}");
    }

    #[test]
    fn a_still_card_a_slow_one_and_one_with_room_say_nothing() {
        assert_eq!(run(4900, 0, 5000), None);
        assert_eq!(run(4900, 10, 5000), None);
        assert_eq!(run(4900, -200, 5000), None);
        assert_eq!(run(1000, 800, 3000), None);
    }

    #[test]
    fn one_odd_look_does_not_decide() {
        let mut t = Trend::NEW;
        for at in (0..3000).step_by(50) {
            let odd = if at == 1500 { 60 * M } else { 0 };
            assert!(!t.look(at, 4700 * M + odd, TARGET), "{at}");
        }
    }

    /// A trend that said so at the returned time, 4500 MB and 300 MB/s on.
    fn said() -> (Trend, u64) {
        let mut t = Trend::NEW;
        let at = (0..1600).step_by(50).find(|at| t.look(*at, 4500 * M + at * 3 * M / 10, TARGET));
        (t, at.expect("said"))
    }

    #[test]
    fn once_said_it_holds_and_then_ends() {
        let (mut t, from) = said();
        let still: Vec<bool> = (1..60).map(|n| t.look(from + n * 50, 4000 * M, TARGET)).collect();
        assert!(still[..38].iter().all(|&s| s));
        assert!(still[40..].iter().all(|&s| !s));
    }

    #[test]
    fn a_card_that_is_full_is_the_engines_own_matter() {
        let (mut t, from) = said();
        assert!(!t.look(from + 50, TARGET, TARGET) && !t.says(from + 50));
        // Room again, and shrinking: nothing left of it holds.
        assert!((2..60).all(|n| !t.look(from + n * 50, TARGET - n * 5 * M, TARGET)));
    }

    #[test]
    fn the_tally_tells_what_was_foreseen() {
        let (mut t, mut tally) = (Trend::NEW, Tally::NEW);
        let mut look = |at: u64, used: u64| {
            let said = t.look(at, used, TARGET);
            tally.look(at, used, TARGET, said);
            tally
        };
        // Slowly filling, said before; then 500 ms over; then room again.
        for at in (0..2000).step_by(50) {
            look(at, 4500 * M + at * M / 4);
        }
        for at in (2000..2550).step_by(50) {
            look(at, 5010 * M);
        }
        let t1 = look(2550, 4000 * M);
        assert_eq!((t1.times, t1.foreseen, t1.over_ms, t1.most), (1, 1, 500, 10 * M));
        // Out of nowhere, long after.
        look(60_000, 4000 * M);
        let t2 = look(60_050, 5100 * M);
        assert_eq!((t2.times, t2.foreseen, t2.most), (2, 1, 100 * M));
        assert_eq!(look(600_000, 5100 * M).over_ms, 500 + OVER_MS);
    }

    /// A made-up walk, the same each time: no sum may overflow, whatever a driver says.
    #[test]
    fn figures_that_make_no_sense_break_nothing() {
        let (mut t, mut x, mut at) = (Trend::NEW, 1u64, 0u64);
        for _ in 0..20_000 {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            at += x % 90;
            let used = [x, x % (6000 * M), u64::MAX, 0, 4900 * M][(x >> 20) as usize % 5];
            t.look(at, used, [TARGET, u64::MAX, 1, 0][(x >> 30) as usize % 4]);
            assert!(t.len <= LOOKS);
        }
    }

    #[test]
    fn a_pause_a_clock_that_goes_back_and_no_budget_are_harmless() {
        let mut t = Trend::NEW;
        for at in (0..800).step_by(50) {
            t.look(at, 4500 * M + at * M / 4, TARGET);
        }
        assert!(!t.look(60_000, 4900 * M, TARGET));
        assert!(!t.look(10, 4900 * M, TARGET));
        assert!(!t.look(70, u64::MAX, 0));
    }
}
