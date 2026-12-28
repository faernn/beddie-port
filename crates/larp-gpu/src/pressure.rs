//! One card-memory pressure state for the whole layer, in four steps:
//! **Open** (use under the target, growth as asked), **OnDemand** (near the
//! target, or just off a hard state: growth one step at a time), **Tight**
//! (over the target, or the PC's RAM short: no growth) and **Drain** (over
//! the system's budget, or over the target with short RAM: everything
//! pauses and releases hurry).
//!
//! Adapted from PengVIn 0.3.2 `pager_vram.rs` (`Pressure`, `Growth`;
//! GPL-3.0-or-later), written anew for this layer's cardmem figures: the
//! layer's answers to pressure stood apart (the elastic budget's own RAM
//! gate, the buffer-ahead's, the upload spares'), each with its own
//! threshold. Here one state, decided once a frame from the card's figures
//! and the RAM flag, is what they read. `LARP_PRESSURE=0` leaves every
//! consumer its own judgement, as before.

use std::sync::atomic::{AtomicU8, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use crate::cardmem::Figures;

/// One growth step of interest: how close to the target "near" means, and
/// the most a single admission may ask while OnDemand.
const STEP: u64 = 256 << 20;
/// After a hard state (Tight, Drain) ends, growth stays one-step at a time
/// this long: the figures' own use takes a few frames to settle.
const RECOVER_LIMIT: Duration = Duration::from_secs(3);
/// After Drain ends, nothing grows at all this long: the bytes that went
/// past the budget come back slowly, and growing into them evicts again
/// (PengVIn's `Growth::paused` window).
const DRAIN_PAUSE: Duration = Duration::from_secs(1);

/// The card's memory pressure, hardest last.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Pressure {
    /// Growth as asked.
    #[default]
    Open,
    /// Near the target, or recovering: growth one step at a time.
    OnDemand,
    /// Over the target, or the PC's RAM short: no growth.
    Tight,
    /// Over the system's budget, or over the target with short RAM:
    /// nothing grows, placements go to the PC's memory, releases hurry.
    Drain,
}

impl Pressure {
    fn from(n: u8) -> Self {
        match n {
            1 => Self::OnDemand,
            2 => Self::Tight,
            3 => Self::Drain,
            _ => Self::Open,
        }
    }

    fn number(self) -> u8 {
        match self {
            Self::Open => 0,
            Self::OnDemand => 1,
            Self::Tight => 2,
            Self::Drain => 3,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Open => "Open",
            Self::OnDemand => "OnDemand",
            Self::Tight => "Tight",
            Self::Drain => "Drain",
        }
    }
}

/// The state from the frame's figures and the RAM flag, before recovery:
/// pure, for the tests.
/// Whether the RAM's and the card's own pressure are judged apart
/// (`LARP_PRESSURE_SPLIT`, default on; `0` couples them as upstream had).
fn split() -> bool {
    static SPLIT: OnceLock<bool> = OnceLock::new();
    *SPLIT.get_or_init(|| {
        std::env::var_os("LARP_PRESSURE_SPLIT").is_none_or(|v| {
            let v = v.to_string_lossy();
            !(v.trim() == "0" || v.eq_ignore_ascii_case("off") || v.eq_ignore_ascii_case("false") || v.eq_ignore_ascii_case("no"))
        })
    })
}

fn decide(f: Option<Figures>, low_ram: bool) -> Pressure {
    decide_with(f, low_ram, split())
}

fn decide_with(f: Option<Figures>, low_ram: bool, split: bool) -> Pressure {
    let Some(f) = f else { return Pressure::Open };
    let over_budget = f.budget != 0 && f.used > f.budget;
    let over_target = f.used > f.target();
    let near_target = f.used + STEP > f.target();
    if over_budget || (over_target && low_ram) {
        return Pressure::Drain;
    }
    if over_target {
        return Pressure::Tight;
    }
    // Beddie: the RAM's and the card's own pressure are judged apart (the
    // review's word; K-10). Short RAM alone no longer freezes the card's
    // growth when the card is under its target: one step at a time still
    // goes, and K-1's bounded heaps keep the churn small. Over the target
    // with short RAM stays a Drain; `0` couples them as upstream had.
    if split && low_ram {
        return Pressure::OnDemand;
    }
    if low_ram {
        return Pressure::Tight;
    }
    if near_target {
        Pressure::OnDemand
    } else {
        Pressure::Open
    }
}

/// When a hard state ended, and when Drain ended (a harder recovery).
#[derive(Default)]
struct Recovery {
    /// The hard state was left at this instant: growth stays one-step
    /// until [`RECOVER_LIMIT`] passes.
    left: Option<Instant>,
    /// Drain was left at this instant: nothing grows until
    /// [`DRAIN_PAUSE`] passes.
    drained: Option<Instant>,
}

impl Recovery {
    fn enter(&mut self, _now: Instant, hard: bool, drain: bool) {
        if hard {
            self.left = None;
        }
        if drain {
            self.drained = None;
        }
    }

    fn leave(&mut self, now: Instant, was: Pressure, p: Pressure) {
        if was >= Pressure::Tight && p < Pressure::Tight && self.left.is_none() {
            self.left = Some(now);
        }
        if was == Pressure::Drain && p != Pressure::Drain && self.drained.is_none() {
            self.drained = Some(now);
        }
    }

    /// The state after the recovery gates, and whether growth is admitted.
    fn gate(&mut self, now: Instant, p: Pressure, bytes: u64) -> (Pressure, bool) {
        let mut p = p;
        if let Some(drained) = self.drained
            && now.duration_since(drained) < DRAIN_PAUSE
        {
            return (Pressure::Drain, false);
        }
        if p < Pressure::Tight
            && let Some(left) = self.left
        {
            if now.duration_since(left) < RECOVER_LIMIT {
                p = Pressure::OnDemand;
            } else {
                self.left = None;
            }
        }
        let admits = match p {
            Pressure::Open => true,
            Pressure::OnDemand => bytes <= STEP,
            _ => false,
        };
        (p, admits)
    }
}

static STATE: AtomicU8 = AtomicU8::new(0);
static RECOVERY: Mutex<Recovery> = Mutex::new(Recovery { left: None, drained: None });

/// `LARP_PRESSURE=0` leaves every consumer its own judgement.
fn enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = !std::env::var("LARP_PRESSURE").is_ok_and(|v| matches!(v.trim(), "0" | "off"));
        tracing::info!(on, "card memory: one pressure state for the whole layer (LARP_PRESSURE)");
        on
    })
}

/// One frame's look at the figures: decides the state, gates the recovery,
/// says it when the state changes. Called from the card memory's look,
/// after the repromote.
pub(crate) fn tick(f: Option<Figures>, low_ram: bool) {
    if !enabled() {
        return;
    }
    let now = Instant::now();
    let p = decide(f, low_ram);
    let mut recovery = RECOVERY.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let was = Pressure::from(STATE.load(Relaxed));
    recovery.leave(now, was, p);
    recovery.enter(now, p >= Pressure::Tight, p == Pressure::Drain);
    let (p, _) = recovery.gate(now, p, 0);
    STATE.store(p.number(), Relaxed);
    if p != was {
        let (used, target, budget) = f.map_or((0, 0, 0), |f| (f.used, f.target(), f.budget));
        tracing::info!(
            state = p.name(),
            was = was.name(),
            card_mb = used >> 20,
            target_mb = target >> 20,
            budget_mb = budget >> 20,
            low_ram,
            "card memory: pressure {} (LARP_PRESSURE=0 leaves every consumer its own judgement)",
            p.name()
        );
    }
}

/// The state now, for a log line of another module's.
pub(crate) fn state() -> Pressure {
    if !enabled() {
        return Pressure::Open;
    }
    Pressure::from(STATE.load(Relaxed))
}

/// Whether a growth of `bytes` is admitted: the state's own gate, with the
/// recovery's pause and one-step limit in it. `false` sends the caller to
/// what it does without the growth.
pub(crate) fn admits_growth(bytes: u64) -> bool {
    if !enabled() {
        return true;
    }
    let now = Instant::now();
    let p = decide(current_figures(), crate::heaps::low_ram());
    let mut recovery = RECOVERY.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let (_, admits) = recovery.gate(now, p, bytes);
    admits
}

/// The figures of the current look, without taking the card memory's lock
/// twice: the caller holds it or the look is fresh enough for a gate.
fn current_figures() -> Option<Figures> {
    crate::cardmem::figures()
}

#[cfg(test)]
mod tests {
    use super::*;

    const G: u64 = 1 << 30;

    /// Figures of a 6 GB-class card, and the target its `target()` makes of
    /// the budget: the tests go by that, not by a target of their own.
    fn figures(used: u64) -> (Option<Figures>, u64) {
        let f = Figures { budget: 6 * G, system: 10 * G, used };
        let target = f.target();
        (Some(f), target)
    }

    #[test]
    fn the_states_follow_the_use_against_target_and_budget() {
        let budget = 6 * G;
        let (_, target) = figures(0);
        // Under target with room: Open. Near it: OnDemand. Over it: Tight.
        let (f, _) = figures(target - 2 * STEP);
        assert_eq!(decide(f, false), Pressure::Open);
        let (f, _) = figures(target - STEP / 2);
        assert_eq!(decide(f, false), Pressure::OnDemand);
        let (f, _) = figures(target + 1);
        assert_eq!(decide(f, false), Pressure::Tight);
        // Over the system's budget: Drain, whatever the target says.
        let (f, _) = figures(budget + 1);
        assert_eq!(decide(f, false), Pressure::Drain);
        // Over the target with short RAM: Drain too; short RAM alone: one
        // step still goes (Beddie's K-10 split) — coupled (`0`): Tight.
        let (f, _) = figures(target + 1);
        assert_eq!(decide(f, true), Pressure::Drain);
        let (f, _) = figures(target - 2 * STEP);
        assert_eq!(decide(f, true), Pressure::OnDemand);
        assert_eq!(decide_with(f, true, false), Pressure::Tight);
        // No figures: nothing is known, everything is Open.
        assert_eq!(decide(None, true), Pressure::Open);
    }
    #[test]
    fn growth_is_admitted_by_the_state() {
        let now = Instant::now();
        let mut recovery = Recovery::default();
        // Open: anything. OnDemand: one step. Tight and Drain: nothing.
        let (p, admits) = recovery.gate(now, Pressure::Open, 4 * G);
        assert_eq!((p, admits), (Pressure::Open, true));
        let (p, admits) = recovery.gate(now, Pressure::OnDemand, STEP);
        assert_eq!((p, admits), (Pressure::OnDemand, true));
        let (_, admits) = recovery.gate(now, Pressure::OnDemand, STEP + 1);
        assert!(!admits);
        for state in [Pressure::Tight, Pressure::Drain] {
            let (_, admits) = recovery.gate(now, state, 1);
            assert!(!admits, "{state:?}");
        }
    }

    #[test]
    fn after_a_hard_state_growth_returns_in_steps() {
        let start = Instant::now();
        let mut recovery = Recovery::default();
        let at = |s: u64| start + Duration::from_secs(s);
        // Tight ends: three seconds of one-step growth, then Open.
        recovery.leave(at(10), Pressure::Tight, Pressure::Open);
        let (p, admits) = recovery.gate(at(11), Pressure::Open, STEP);
        assert_eq!((p, admits), (Pressure::OnDemand, true));
        let (_, admits) = recovery.gate(at(11), Pressure::Open, STEP + 1);
        assert!(!admits);
        let (p, _) = recovery.gate(at(14), Pressure::Open, STEP + 1);
        assert_eq!(p, Pressure::Open);
        // Drain ends: one second of nothing, then the same one-step window.
        // The state the gate reads is the frame's own fresh decision.
        recovery.leave(at(20), Pressure::Drain, Pressure::Open);
        let (p, admits) = recovery.gate(at(20) + Duration::from_millis(500), Pressure::Open, 1);
        assert_eq!((p, admits), (Pressure::Drain, false));
        let (p, admits) = recovery.gate(at(21), Pressure::Open, STEP);
        assert_eq!((p, admits), (Pressure::OnDemand, true));
        // A return to a hard state clears the recovery: it starts over.
        recovery.enter(at(22), true, false);
        assert_eq!(recovery.left, None);
    }
}
