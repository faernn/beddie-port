//! How much of the world the engine aims for on a card of less than 10 GB, while the game runs (`LARP_STREAM_FOLLOW=1`, or
//! `LARP_SMALL_CARD=1` with all that is for small cards; off by itself).
//!
//! [`super::small_card`] makes a guess at the start, before anybody knows what the rest of a scene takes. This starts from that guess and looks once a
//! second at what the card has left. With too little left the engine is to aim for less, before Windows puts away what a frame needs; with enough left,
//! and only while the engine uses what it has, it may aim for more. There is a gap between both lines, so it does not swing.
//!
//! Each budget is always worked out from the engine's own first figure, never from one of ours: else each step would shrink the one before. The pool
//! itself is not touched ([`super::streamed`] says why). A player who names a budget keeps it.
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::{Duration, Instant};

use crate::render::small_card::{self, Class};

const MIB: u64 = 1 << 20;
const GIB: u64 = 1 << 30;
/// Budgets of the engine's.
pub(super) const KINDS: usize = 10;
/// It looks so often, and aims for more only so long after the last change.
const EVERY: Duration = Duration::from_secs(1);
const CALM: Duration = Duration::from_secs(5);
/// With less than the first left on the card the engine is to aim for less, with more than the second it may aim for more. The first is more than the
/// margin of [`small_card`], so that this comes before the card's memory counts as short.
fn lines(card: u64) -> [u64; 2] {
    match small_card::class_of(card) {
        Some(Class::Six) => [448 * MIB, 832 * MIB],
        _ => [640 * MIB, 1152 * MIB],
    }
}
const DOWN: u64 = 64 * MIB;
const UP: u64 = 32 * MIB;
/// It uses what it has if no more than this is unused.
const NEAR: u64 = 128 * MIB;
/// No kind of thing gets less than this because of us, unless it had less to begin with.
const LEAST_KIND: u64 = 16 * MIB;

/// What has to be on the card, and what Windows (or the player) lets us have of it; nought: not known yet.
static CARD: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];

pub(crate) fn card(needs: u64, budget: u64) {
    CARD[0].store(needs, Relaxed);
    CARD[1].store(budget, Relaxed);
}

pub(super) fn wanted() -> bool {
    small_card::asks("LARP_STREAM_FOLLOW")
}

/// The least and the most to aim for, on a card of `card` bytes of which `budget` are ours, when `first` was the guess and the pool has `pool`. A card
/// of 6 GB has little beside what is drawn into: half of what is given at the most. One of 8 GB: two thirds.
fn bounds(card: u64, budget: u64, first: u64, pool: u64) -> [u64; 2] {
    let most = if small_card::class_of(card) == Some(Class::Six) { budget / 2 } else { budget / 3 * 2 };
    [(first / 3 * 2).max(GIB).min(first), most.min(pool).max(first)]
}

/// What to aim for next. `used`: what of the pool is in use; `calm`: nothing changed for a while.
fn next(now: u64, used: u64, [needs, budget]: [u64; 2], [least, most]: [u64; 2], [little, enough]: [u64; 2], calm: bool) -> u64 {
    let left = budget.saturating_sub(needs);
    if left < little {
        // (Twice as fast when nothing is left: Windows puts things away already.)
        let step = if left == 0 { 2 * DOWN } else { DOWN };
        return now.saturating_sub(step).max(least).min(now);
    }
    if calm && left > enough && used + NEAR > now {
        return (now + UP).min(most).max(now);
    }
    now
}

pub(super) struct Follow {
    card: u64,
    pool: u64,
    first: u64,
    now: u64,
    /// The engine's own budgets for its pool, and what stands there by us.
    own: [u64; KINDS],
    stands: [u64; KINDS],
    looked: Instant,
    changed: Instant,
    /// The least and the most it aimed for, for the log.
    seen: [u64; 2],
    over: bool,
}

impl Follow {
    /// `own`: the engine's budgets for a pool of `pool` bytes; `stands`: those there now, for `first`.
    pub(super) fn new(card: u64, pool: u64, first: u64, own: [u64; KINDS], stands: [u64; KINDS]) -> Self {
        let at = Instant::now();
        Follow { card, pool, first, now: first, own, stands, looked: at, changed: at, seen: [first; 2], over: false }
    }

    fn kind(&self, i: usize, target: u64) -> u64 {
        super::streamed::part_of(self.own[i], target, self.pool).max(self.own[i].min(LEAST_KIND))
    }

    /// A frame is over; `used` bytes of the pool are in use. `budgets` are the engine's, which it reads word by word.
    pub(super) fn frame(&mut self, at: Instant, used: u64, budgets: &[&AtomicU64; KINDS]) {
        self.step(at, used, [CARD[0].load(Relaxed), CARD[1].load(Relaxed)], budgets);
    }

    fn step(&mut self, at: Instant, used: u64, card: [u64; 2], budgets: &[&AtomicU64; KINDS]) {
        if self.over || card[1] == 0 || at.saturating_duration_since(self.looked) < EVERY {
            return;
        }
        self.looked = at;
        let calm = at.saturating_duration_since(self.changed) >= CALM;
        let next = next(self.now, used, card, bounds(self.card, card[1], self.first, self.pool), lines(self.card), calm);
        if next == self.now {
            return;
        }
        if (0..KINDS).any(|i| budgets[i].load(Relaxed) != self.stands[i]) {
            // Somebody else sets them: two would fight over them.
            self.over = true;
            tracing::warn!("streamed memory: the engine's budgets are not what they were set to; they are left alone from now on");
            return;
        }
        for (i, budget) in budgets.iter().enumerate() {
            self.stands[i] = self.kind(i, next);
            budget.store(self.stands[i], Relaxed);
        }
        tracing::debug!(from = self.now >> 20, to = next >> 20, needs = card[0] >> 20, budget = card[1] >> 20, "streamed memory: the engine aims for another size (MiB)");
        self.seen = [self.seen[0].min(next), self.seen[1].max(next)];
        (self.now, self.changed) = (next, at);
    }

    /// For the log.
    pub(super) fn line(&self) -> String {
        let [least, most] = self.seen;
        let over = if self.over { ", left alone" } else { "" };
        format!("; the engine aims for {} MiB (first {}, so far {} to {}{over})", self.now >> 20, self.first >> 20, least >> 20, most >> 20)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What Windows gives of a card of 6 GB, and of one of 8.
    const SIX: [u64; 2] = [6 * GIB, 5200 * MIB];
    const EIGHT: [u64; 2] = [8 * GIB, 7100 * MIB];
    const POOL: u64 = 6236 * MIB;

    #[test]
    fn each_card_has_its_bounds_around_the_first_guess() {
        for [card, budget] in [SIX, EIGHT] {
            let first = super::super::small_card(card, budget, false).unwrap();
            let [least, most] = bounds(card, budget, first, POOL);
            assert!(least >= GIB && least < first && first < most && most <= budget / 3 * 2, "{card:#x}: {least:#x} {first:#x} {most:#x}");
        }
        assert_eq!(bounds(SIX[0], SIX[1], 1700 * MIB, POOL)[1], 2600 * MIB);
        // A guess that is small already is no reason to go under it, nor a budget that shrank to raise the least.
        assert_eq!(bounds(4 * GIB, GIB, 900 * MIB, POOL), [900 * MIB; 2]);
    }

    #[test]
    fn it_gives_way_when_the_card_is_full_and_comes_back_when_it_is_not() {
        let lines @ [little, enough] = lines(SIX[0]);
        let (bounds, now, budget) = ([1200 * MIB, 2600 * MIB], 1700 * MIB, 5200 * MIB);
        let of = |left: u64, used: u64, calm: bool| next(now, used, [budget - left, budget], bounds, lines, calm);
        assert_eq!((of(little - 1, now, false), of(0, now, false)), (now - DOWN, now - 2 * DOWN));
        assert_eq!((of(little, now, true), of(enough, now, true)), (now, now), "between the lines nothing changes");
        assert_eq!((of(enough + 1, now, true), of(enough + 1, now, false)), (now + UP, now));
        assert_eq!(of(enough + 1, now - NEAR, true), now, "what it does not use it needs no more of");
        assert_eq!(next(1210 * MIB, now, [budget + GIB, budget], bounds, lines, true), 1200 * MIB);
        assert_eq!(next(2590 * MIB, 2590 * MIB, [GIB, budget], bounds, lines, true), 2600 * MIB);
    }

    #[test]
    fn there_and_back_again_the_budgets_are_the_same() {
        let own: [u64; KINDS] = std::array::from_fn(|i| if i == 0 { 8 * MIB } else { 100 * MIB * i as u64 });
        let first = 1728 * MIB;
        let stands = own.map(|o| super::super::streamed::part_of(o, first, POOL));
        let words = stands.map(AtomicU64::new);
        let budgets: [&AtomicU64; KINDS] = std::array::from_fn(|i| &words[i]);
        let mut f = Follow::new(6 * GIB, POOL, first, own, stands);
        let mut at = f.looked;
        let mut run = |f: &mut Follow, seconds: u64, card: [u64; 2]| {
            for _ in 0..seconds {
                at += EVERY;
                f.step(at, f.now, card, &budgets);
            }
        };
        run(&mut f, 60, [5200 * MIB, 5200 * MIB]);
        assert_eq!(f.now, first / 3 * 2);
        assert_eq!(words[0].load(Relaxed), 8 * MIB, "a small one is left whole");
        assert!(words[9].load(Relaxed) < stands[9]);
        while f.now < first {
            run(&mut f, 1, [3000 * MIB, 5200 * MIB]);
        }
        assert_eq!(f.now, first);
        assert!((1..KINDS).all(|i| words[i].load(Relaxed) == stands[i].max(LEAST_KIND)));
        // Somebody else's figure ends it.
        words[5].store(1, Relaxed);
        run(&mut f, 60, [5200 * MIB, 5200 * MIB]);
        assert!(f.over && words[5].load(Relaxed) == 1 && f.now == first);
    }

    /// A made-up card and engine, the same each time: whatever they do, every budget stays between what we may give and the engine's own.
    #[test]
    fn whatever_the_card_does_the_budgets_stay_in_their_bounds() {
        for [card, budget] in [SIX, EIGHT] {
            let own: [u64; KINDS] = std::array::from_fn(|i| if i == 0 { 8 * MIB } else { 120 * MIB * i as u64 });
            let first = super::super::small_card(card, budget, false).unwrap();
            let stands = own.map(|o| super::super::streamed::part_of(o, first, POOL));
            let words = stands.map(AtomicU64::new);
            let budgets: [&AtomicU64; KINDS] = std::array::from_fn(|i| &words[i]);
            let mut f = Follow::new(card, POOL, first, own, stands);
            let (mut at, mut x) = (f.looked, 88172645463325252u64);
            for _ in 0..50_000 {
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                at += Duration::from_millis(x % 3000);
                // Windows takes some of its budget back now and then, or says nothing for a while.
                let given = [budget, budget, budget / 2, 0][(x >> 40) as usize % 4];
                let needs = x % (budget * 5 / 4);
                f.step(at, (x >> 20) % POOL, [needs, given], &budgets);
                assert!(!f.over && f.now >= (first / 3 * 2).max(GIB).min(first) && f.now <= (budget / 3 * 2).max(first), "{}", f.now >> 20);
                for i in 0..KINDS {
                    let word = words[i].load(Relaxed);
                    assert!(word <= own[i] && word >= stands[i].min(LEAST_KIND.min(own[i])), "{i}: {word}");
                }
            }
            assert!(f.seen[0] < first);
            // However low that left it: with room, and an engine that uses what it has, it comes back to the most there is.
            for _ in 0..2_000 {
                at += EVERY;
                f.step(at, f.now, [GIB, budget], &budgets);
            }
            assert_eq!(f.now, bounds(card, budget, first, POOL)[1]);
        }
    }
}
