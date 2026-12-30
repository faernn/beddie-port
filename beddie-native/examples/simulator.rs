//! A made-up drive past made-up textures: how much is read from the disk with
//! and without the parts of this crate. No game, no card and no measurement:
//! it compares rules with each other, and its numbers are not those of play.
//!
//! `cargo run --release --example simulator`
use std::collections::{BTreeMap, HashMap};

use beddie_native::{finer, forecast};

/// A small generator of its own (xorshift), so that every run is the same.
struct Dice(u64);
impl Dice {
    fn roll(&mut self, most: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % most
    }
}

const LEVELS: u32 = 6;
/// Bytes of a texture from level `first` on, of `size` at level 0.
fn bytes(size: u64, first: u32) -> u64 {
    (first..LEVELS).map(|l| size >> (2 * l)).sum()
}

#[derive(Default)]
struct Card {
    /// By texture and first level: how many show it, and when it was kept.
    there: HashMap<(usize, u32), (u32, u64)>,
    kept: BTreeMap<u64, (usize, u32)>,
    kept_bytes: u64,
    tick: u64,
    read: u64,
    reads: u64,
    copies: u64,
}

impl Card {
    fn release(&mut self, sizes: &[u64], name: (usize, u32), cap: u64) {
        let Some(e) = self.there.get_mut(&name) else { return };
        e.0 -= 1;
        if e.0 > 0 {
            return;
        }
        self.tick += 1;
        e.1 = self.tick;
        self.kept.insert(self.tick, name);
        self.kept_bytes += bytes(sizes[name.0], name.1);
        while self.kept_bytes > cap {
            let (_, gone) = self.kept.pop_first().unwrap();
            self.there.remove(&gone);
            self.kept_bytes -= bytes(sizes[gone.0], gone.1);
        }
    }

    /// Texture `t` is shown from level `first` on, where it showed `before`.
    fn show(&mut self, sizes: &[u64], t: usize, before: Option<u32>, first: u32, finer_on: bool) {
        if let Some(e) = self.there.get_mut(&(t, first)) {
            if e.0 == 0 {
                self.kept.remove(&e.1);
                self.kept_bytes -= bytes(sizes[t], first);
            }
            e.0 += 1;
            return;
        }
        // (Fewer levels than it shows: the engine copies those on the card already.)
        let has = before.is_some_and(|b| b < first);
        if has || finer_on && finer::nearest(first, |g| self.there.contains_key(&(t, g))).is_some() {
            self.copies += 1;
        } else {
            self.reads += 1;
            self.read += bytes(sizes[t], first) - before.map_or(0, |b| bytes(sizes[t], b));
        }
        self.there.insert((t, first), (1, 0));
    }
}

fn drive(seed: u64, more: usize, cap: u64, finer_on: bool) -> Card {
    let mut dice = Dice(seed);
    let street = 8000i64;
    let sizes: Vec<u64> = (0..3000).map(|_| (1u64 << 20) << dice.roll(5)).collect();
    // Things that wear a texture: every one has one thing, and `more` things
    // wear one that something else wears too, as walls and signs do.
    let wears: Vec<usize> = (0..sizes.len()).chain((0..more).map(|_| dice.roll(sizes.len() as u64) as usize)).collect();
    let places: Vec<i64> = wears.iter().map(|_| dice.roll(street as u64) as i64).collect();
    let mut shown: Vec<Option<u32>> = vec![None; wears.len()];
    let mut card = Card::default();
    let (mut at, mut speed) = (street / 2, 3i64);
    for step in 0..6000 {
        // Mostly on, now and then back: corners, chases, a stop.
        if dice.roll(90) == 0 {
            speed = [-3, -1, 0, 1, 3, 6][dice.roll(6) as usize];
        }
        at = (at + speed).rem_euclid(street);
        for t in (step % 4..wears.len()).step_by(4) {
            let far = (places[t] - at).abs();
            let far = far.min(street - far);
            let want = match far {
                0..60 => Some(0),
                60..140 => Some(1),
                140..260 => Some(2),
                260..420 => Some(3),
                420..600 => Some(4),
                _ => None,
            };
            // A level comes or goes only a little past its edge.
            let same = shown[t].zip(want).is_some_and(|(a, b)| a == b);
            if same || want == shown[t] || dice.roll(3) != 0 {
                continue;
            }
            if let Some(first) = want {
                card.show(&sizes, wears[t], shown[t], first, finer_on);
            }
            if let Some(before) = shown[t] {
                card.release(&sizes, (wears[t], before), cap);
            }
            shown[t] = want;
        }
    }
    card
}

/// Seconds over the target, and the most over it in MB, in a made-up fill.
fn fill(seed: u64, early: bool) -> (f64, u64) {
    const M: f64 = 1048576.0;
    let (target, mut dice, mut trend) = (5000.0, Dice(seed), forecast::Trend::NEW);
    let (mut used, mut level, mut hot, mut calm, mut over, mut most) = (4300.0f64, 0u32, 0, 0, 0.0, 0.0f64);
    let mut rate = 0.0;
    for frame in 0..60 * 120u64 {
        if frame % 180 == 0 {
            rate = dice.roll(420) as f64 - 160.0;
        }
        // What is thinned takes room back, a little of it every frame.
        let wanted = rate - 110.0 * f64::from(level);
        used = (used + wanted / 60.0).max(3500.0);
        let floor = if used > target { 2 } else if early && trend.look(frame * 1000 / 60, (used * M) as u64, (target * M) as u64) { 1 } else { 0 };
        if level < floor {
            (hot, calm) = (hot + 1, 0);
            if hot >= 8 { (hot, level) = (0, level + 1); }
        } else {
            hot = 0;
            calm = if level > floor { calm + 1 } else { 0 };
            if calm >= 150 { (calm, level) = (0, level - 1); }
        }
        if used > target {
            over += 1.0 / 60.0;
            most = most.max(used - target);
        }
    }
    (over, most as u64)
}

fn main() {
    let gb = |b: u64| b as f64 / (1u64 << 30) as f64;
    println!("Made up, not measured. Read from the disk in one drive, by how many things share a texture:");
    for (card, cap) in [("6 GB", 210u64 << 20), ("8 GB", 290 << 20)] {
        for more in [0, 1500, 6000] {
            let mut sums = [(0u64, 0u64, 0u64); 2];
            for seed in 1..=4u64 {
                for (sum, f) in sums.iter_mut().zip([false, true]) {
                    let c = drive(seed * 7919, more, cap, f);
                    *sum = (sum.0 + c.read, sum.1 + c.reads, sum.2 + c.copies);
                }
            }
            for (name, (read, reads, copies)) in ["as it is", "finer   "].iter().zip(sums) {
                let less = |now: u64, was: u64| 100.0 - 100.0 * now as f64 / was as f64;
                println!(
                    "  {card} {more:4} shared {name} {:7.1} GB, {reads:6} reads, {copies:6} copies: {:5.1} % less read, {:5.1} % fewer reads",
                    gb(read), less(read, sums[0].0), less(reads, sums[0].1)
                );
            }
        }
    }
    println!("Seconds over the target of 120, and the most over it:");
    for (name, early) in [("as it is", false), ("forecast", true)] {
        let runs: Vec<_> = (1..=40u64).map(|s| fill(s * 104729, early)).collect();
        let mean = runs.iter().map(|r| r.0).sum::<f64>() / runs.len() as f64;
        println!("  {name} {mean:5.1} s, {} MB", runs.iter().map(|r| r.1).max().unwrap());
    }
    println!("What it costs to let go of everything nobody shows, as a card does that is always a little over its target (`keep`):");
    for (card, cap) in [("6 GB", 210u64 << 20), ("8 GB", 290 << 20)] {
        let sum = |cap| {
            (1..=4u64).map(|seed| drive(seed * 7919, 1500, cap, false)).fold((0, 0), |s, c| (s.0 + c.read, s.1 + c.reads))
        };
        let (none, kept) = (sum(0), sum(cap));
        println!("  {card} nothing kept {:7.1} GB, {} reads; kept {:7.1} GB, {} reads", gb(none.0), none.1, gb(kept.0), kept.1);
    }
}
