//! How much of the world the engine aims for on a card of less than 10 GB, while the game runs (`LARP_STREAM_FOLLOW=1`, or
//! `LARP_SMALL_CARD=1` with all that is for small cards; off by itself).
//!
//! [`super::small_card`] makes a guess at the start, before anybody knows what the rest of a scene takes. This starts from that guess and looks once a
//! second at what the card has left. With too little left the engine is to aim for less, before Windows puts away what a frame needs; with enough left,
//! and only while the engine uses what it has, it may aim for more. There is a gap between both lines, so it does not swing.
//!
//! What the rest of a scene takes grows for seconds before the card is full (a ride into the city, a car at speed). So this also reckons what will be
//! left two seconds on if that goes on ([`Trend`]), and gives way by as much as is missing instead of one small step a second ([`down`]).
//! `LARP_STREAM_AHEAD=0` leaves both out.
//!
//! Each budget is always worked out from the engine's own first figure, never from one of ours: else each step would shrink the one before. The pool
//! itself is not touched ([`super::streamed`] says why).
//!
//! A player who names a budget keeps it, for that one is a matter of taste and more than the card's figures would allow. On a small card
//! (`LARP_SMALL_GIVE_WAY`) it is the most and gives way by up to a quarter, but only when the game has to hold more than there really is of the card
//! ([`really`], and not what Windows gives, which it is above all the time): from there on Windows moves things into the PC's memory, in the middle of
//! frames. When there is room again it goes back to what was asked for.
//!
//! With `LARP_LARGE_CARD=1` the same is done on a card of 10 GB and more for all the engine has by itself: there is room as a rule, and when there is
//! none after all (a picture of 3840x2160, others that hold much of the card) it gives way like a budget the player named.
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
/// The most it gives way by at once when it looks ahead: more would be seen, for whole textures get coarser in one moment.
const DOWN_MOST: u64 = 256 * MIB;
/// What the card holds two looks on counts, but no more than so much of growth: loading a place grows by far more, and stops by itself.
const AHEAD: u64 = 2;
const GROWTH_MOST: u64 = 192 * MIB;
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

/// Whether it looks ahead while it follows: yes, unless told otherwise.
pub(super) fn ahead() -> bool {
    small_card::unless("LARP_STREAM_AHEAD")
}

/// The least and the most to aim for, on a card of `card` bytes of which `budget` are ours, when `first` was the guess and the pool has `pool`. A card
/// of 6 GB has little beside what is drawn into: half of what is given at the most. One of 8 GB: two thirds.
fn bounds(card: u64, budget: u64, first: u64, pool: u64) -> [u64; 2] {
    let most = if small_card::class_of(card) == Some(Class::Six) { budget / 2 } else { budget / 3 * 2 };
    [(first / 3 * 2).max(GIB).min(first), most.min(pool).max(first)]
}

/// The same two lines for a budget the player named, below what there really is of the card.
const NAMED_LINES: [u64; 2] = [64 * MIB, 320 * MIB];

/// What there really is for the game on a card of `card` bytes of which Windows gives it `given`: Windows keeps an eighth back whether anybody wants it or
/// not. `others`: what other programs hold, if that is known.
fn really(card: u64, given: u64, others: Option<u64>) -> u64 {
    let there = card.min(given + card / 8);
    others.map_or(there, |others| there.min(card.saturating_sub(others + 64 * MIB))).max(given)
}

/// Whether a budget the player named, or the engine's own on a large card, may give way on a card of so many bytes.
pub(super) fn gives_way(card: u64) -> bool {
    small_card::serves_on(card, "LARP_SMALL_GIVE_WAY")
}

/// How what the card has to hold grows from look to look.
#[derive(Default)]
struct Trend {
    needs: Option<u64>,
    grew: u64,
}

impl Trend {
    /// What it grows by in [`AHEAD`] looks, if it goes on as in the last two: the less of both, so one jump alone is no growth. `whole`: the look
    /// before was one look ago, and not one of long ago.
    fn look(&mut self, needs: u64, whole: bool) -> u64 {
        let grew = self.needs.filter(|_| whole).map_or(0, |before| needs.saturating_sub(before));
        let both = grew.min(self.grew);
        (self.needs, self.grew) = (Some(needs), grew);
        (both * AHEAD).min(GROWTH_MOST)
    }
}

/// By how much to aim for less when `missing` bytes are missing until `little` is left again. `owed`: what earlier steps are still to bring, for the
/// engine lets go of textures over some frames. Half of what remains, never less than without looking ahead.
fn down(missing: u64, owed: u64, least: u64) -> u64 {
    (missing.saturating_sub(owed) / 2).clamp(least, DOWN_MOST)
}

/// What is known when it looks: `used` of the pool is in use, the card has to hold `needs` of `budget`, and that will have grown by `grows`.
struct Look {
    used: u64,
    needs: u64,
    budget: u64,
    grows: u64,
    owed: u64,
    /// Nothing changed for a while.
    calm: bool,
    /// Whether it looks ahead.
    ahead: bool,
}

/// What to aim for next.
fn next(now: u64, look: &Look, [least, most]: [u64; 2], [little, enough]: [u64; 2]) -> u64 {
    let left = look.budget.saturating_sub(look.needs);
    let then = look.budget.saturating_sub(look.needs + look.grows);
    if then < little {
        // (Twice as fast when nothing is left: Windows puts things away already.)
        let step = if left == 0 { 2 * DOWN } else { DOWN };
        let missing = (look.needs + look.grows + little).saturating_sub(look.budget);
        let step = if look.ahead { down(missing, look.owed, step) } else { step };
        return now.saturating_sub(step).max(least).min(now);
    }
    if look.calm && then > enough && look.used + NEAR > now {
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
    /// Whether it looks ahead, what for, and what earlier steps are still to bring (half as much with every look).
    ahead: bool,
    /// The first guess is the most, and nobody's guess: the player's word, or all the engine has.
    named: bool,
    /// The latter.
    whole: bool,
    trend: Trend,
    owed: u64,
    /// How often it gave way before too little was left.
    foreseen: u32,
    /// The least and the most it aimed for, for the log.
    seen: [u64; 2],
    over: bool,
}

impl Follow {
    /// `own`: the engine's budgets for a pool of `pool` bytes; `stands`: those there now, for `first`.
    pub(super) fn new(card: u64, pool: u64, first: u64, own: [u64; KINDS], stands: [u64; KINDS]) -> Self {
        let at = Instant::now();
        Follow { card, pool, first, now: first, own, stands, looked: at, changed: at, ahead: false, named: false, whole: false, trend: Trend::default(), owed: 0, foreseen: 0, seen: [first; 2], over: false }
    }

    /// The same, looking ahead if `ahead`.
    pub(super) fn looking_ahead(self, ahead: bool) -> Self {
        Follow { ahead, ..self }
    }

    /// The same for a budget the player named.
    pub(super) fn named(self) -> Self {
        Follow { named: true, ..self }
    }

    /// The same for all the engine has by itself, on a large card.
    pub(super) fn whole(self) -> Self {
        Follow { named: true, whole: true, ..self }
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
        let whole = at.saturating_duration_since(self.looked) < 2 * EVERY;
        self.looked = at;
        let [needs, budget] = card;
        let (budget, bounds, lines) = if self.named {
            (really(self.card, budget, crate::render::overflow_others()), [self.first / 4 * 3, self.first], NAMED_LINES)
        } else {
            (budget, bounds(self.card, budget, self.first, self.pool), lines(self.card))
        };
        let grows = if self.ahead { self.trend.look(needs, whole) } else { 0 };
        let look = Look { used, needs, budget, grows, owed: self.owed, calm: at.saturating_duration_since(self.changed) >= CALM, ahead: self.ahead };
        let next = next(self.now, &look, bounds, lines);
        self.owed = self.owed / 2 + self.now.saturating_sub(next);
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
        tracing::debug!(from = self.now >> 20, to = next >> 20, needs = needs >> 20, budget = budget >> 20, grows = grows >> 20, "streamed memory: the engine aims for another size (MiB)");
        self.foreseen += u32::from(next < self.now && budget.saturating_sub(needs) >= lines[0]);
        self.seen = [self.seen[0].min(next), self.seen[1].max(next)];
        (self.now, self.changed) = (next, at);
    }

    /// For the log.
    pub(super) fn line(&self) -> String {
        let [least, most] = self.seen;
        let named = match (self.whole, self.named) {
            (true, _) => ", all there is",
            (_, true) => ", as the player said",
            _ => "",
        };
        let over = if self.over { ", left alone" } else { "" };
        let ahead = if self.ahead { format!(", {} times ahead of need", self.foreseen) } else { String::new() };
        format!("; the engine aims for {} MiB (first {}{named}, so far {} to {}{ahead}{over})", self.now >> 20, self.first >> 20, least >> 20, most >> 20)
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
        let look = |used, needs, calm| Look { used, needs, budget, grows: 0, owed: 0, calm, ahead: false };
        let of = |left: u64, used: u64, calm: bool| next(now, &look(used, budget - left, calm), bounds, lines);
        assert_eq!((of(little - 1, now, false), of(0, now, false)), (now - DOWN, now - 2 * DOWN));
        assert_eq!((of(little, now, true), of(enough, now, true)), (now, now), "between the lines nothing changes");
        assert_eq!((of(enough + 1, now, true), of(enough + 1, now, false)), (now + UP, now));
        assert_eq!(of(enough + 1, now - NEAR, true), now, "what it does not use it needs no more of");
        assert_eq!(next(1210 * MIB, &look(now, budget + GIB, true), bounds, lines), 1200 * MIB);
        assert_eq!(next(2590 * MIB, &look(2590 * MIB, GIB, true), bounds, lines), 2600 * MIB);
    }

    #[test]
    fn it_gives_way_by_what_is_missing_and_not_twice_for_the_same() {
        assert_eq!(down(100 * MIB, 0, DOWN), DOWN, "never less than without it");
        assert_eq!(down(300 * MIB, 0, DOWN), 150 * MIB);
        assert_eq!(down(300 * MIB, 150 * MIB, DOWN), 75 * MIB, "half has been asked for already");
        assert_eq!(down(GIB, 0, 2 * DOWN), DOWN_MOST);
        assert_eq!(down(100 * MIB, GIB, 2 * DOWN), 2 * DOWN);
    }

    #[test]
    fn what_there_really_is_of_the_card() {
        let laptop = 5920 * MIB;
        assert_eq!(really(laptop, 5152 * MIB, None), 5892 * MIB);
        assert_eq!(really(laptop, 5152 * MIB, Some(300 * MIB)), 5556 * MIB);
        assert_eq!(really(laptop, 5152 * MIB, Some(2000 * MIB)), 5152 * MIB, "never less than Windows gives");
        assert_eq!(really(laptop, 3000 * MIB, None), 3740 * MIB, "somebody else wants the card");
        assert_eq!(really(8000 * MIB, 7200 * MIB, None), 8000 * MIB);
    }

    #[test]
    fn what_the_player_named_gives_way_only_above_the_card_and_comes_back() {
        let own: [u64; KINDS] = [200 * MIB; KINDS];
        let first = 2600 * MIB;
        let stands = own.map(|o| super::super::streamed::part_of(o, first, POOL));
        let words = stands.map(AtomicU64::new);
        let budgets: [&AtomicU64; KINDS] = std::array::from_fn(|i| &words[i]);
        let mut f = Follow::new(5920 * MIB, POOL, first, own, stands).looking_ahead(true).named();
        let mut at = f.looked;
        let mut run = |f: &mut Follow, seconds: u64, needs: u64| {
            for _ in 0..seconds {
                at += EVERY;
                f.step(at, f.now, [needs * MIB, 5152 * MIB], &budgets);
            }
        };
        run(&mut f, 300, 5750);
        assert_eq!(f.now, first, "more than Windows gives is no reason yet");
        run(&mut f, 60, 6300);
        assert_eq!(f.now, first / 4 * 3);
        run(&mut f, 600, 5700);
        assert_eq!(f.now, first / 4 * 3, "between the lines nothing changes");
        run(&mut f, 600, 5400);
        assert_eq!(f.now, first);
        assert!((0..KINDS).all(|i| words[i].load(Relaxed) == stands[i]));
    }

    #[test]
    fn a_large_card_gives_way_when_it_is_full_and_has_all_again() {
        let own: [u64; KINDS] = [600 * MIB; KINDS];
        let words = own.map(AtomicU64::new);
        let budgets: [&AtomicU64; KINDS] = std::array::from_fn(|i| &words[i]);
        let (card, given) = (12 * GIB, 11_200 * MIB);
        let mut f = Follow::new(card, POOL, POOL, own, own).looking_ahead(true).whole();
        let mut at = f.looked;
        let mut run = |f: &mut Follow, needs: u64| {
            for _ in 0..600 {
                at += EVERY;
                f.step(at, f.now, [needs, given], &budgets);
            }
        };
        run(&mut f, 9 * GIB);
        assert_eq!((f.now, words[3].load(Relaxed)), (POOL, own[3]), "with room nothing changes");
        run(&mut f, 13 * GIB);
        assert_eq!(f.now, POOL / 4 * 3);
        assert!(words[3].load(Relaxed) < own[3] && !f.over);
        run(&mut f, 9 * GIB);
        assert_eq!((f.now, words[3].load(Relaxed)), (POOL, own[3]));
        assert!(f.line().contains("all there is"));
    }

    #[test]
    fn one_jump_is_no_growth_and_a_long_pause_neither() {
        let mut t = Trend::default();
        assert_eq!([1000, 1060, 1100, 1150].map(|n| t.look(n * MIB, true)), [0, 0, 80 * MIB, 80 * MIB]);
        assert_eq!((t.look(3000 * MIB, true), t.look(3000 * MIB, true)), (100 * MIB, 0), "a jump counts as what went before it");
        assert_eq!((t.look(3050 * MIB, false), t.look(3100 * MIB, true)), (0, 0), "nobody looked for a while");
        assert_eq!((t.look(4000 * MIB, true), t.look(5000 * MIB, true)), (100 * MIB, GROWTH_MOST));
    }

    /// A made-up ride into the city: what is beside the pool grows by `rate` MiB a second for ten seconds. The pool's part follows what is aimed for, by at
    /// most 150 MiB a second. Seconds with less left than the margin, and the most that was ever missing.
    fn ride(ahead: bool, rate: u64, cut: u64) -> (u32, u64) {
        let [card, budget] = SIX;
        let first = 1728 * MIB;
        let own = [400 * MIB; KINDS];
        let stands = own.map(|o| super::super::streamed::part_of(o, first, POOL));
        let words = stands.map(AtomicU64::new);
        let budgets: [&AtomicU64; KINDS] = std::array::from_fn(|i| &words[i]);
        let mut f = Follow::new(card, POOL, first, own, stands).looking_ahead(ahead);
        let (mut at, mut pool, mut rest) = (f.looked, first, 3300 * MIB - 10 * rate * MIB);
        let (mut short, mut worst) = (0, 0);
        for second in 0..40 {
            at += EVERY;
            rest += if (5..15).contains(&second) { rate * MIB } else { 0 };
            let budget = budget - if second >= 25 { cut } else { 0 };
            pool = if pool > f.now { pool.saturating_sub(150 * MIB).max(f.now) } else { f.now };
            f.step(at, pool, [pool + rest, budget], &budgets);
            let margin = 320 * MIB;
            short += u32::from(pool + rest + margin > budget);
            worst = worst.max((pool + rest + margin).saturating_sub(budget));
        }
        (short, worst)
    }

    #[test]
    fn looking_ahead_is_short_of_memory_less_often() {
        let mut all = [0, 0];
        for (rate, cut) in [(30, 0), (60, 0), (120, 0), (180, 0), (30, 300 * MIB), (60, 600 * MIB)] {
            let (without, with) = (ride(false, rate, cut), ride(true, rate, cut));
            println!("{rate} MiB/s, cut {} MiB: seconds short and the most missing (MiB): {:?} -> {:?}", cut >> 20, (without.0, without.1 >> 20), (with.0, with.1 >> 20));
            assert!(with.0 <= without.0 && with.1 <= without.1);
            all = [all[0] + without.0, all[1] + with.0];
        }
        assert!(all[1] < all[0], "{all:?}");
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
        for ([card, budget], ahead) in [(SIX, false), (EIGHT, false), (SIX, true), (EIGHT, true)] {
            let own: [u64; KINDS] = std::array::from_fn(|i| if i == 0 { 8 * MIB } else { 120 * MIB * i as u64 });
            let first = super::super::small_card(card, budget, false).unwrap();
            let stands = own.map(|o| super::super::streamed::part_of(o, first, POOL));
            let words = stands.map(AtomicU64::new);
            let budgets: [&AtomicU64; KINDS] = std::array::from_fn(|i| &words[i]);
            let mut f = Follow::new(card, POOL, first, own, stands).looking_ahead(ahead);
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
