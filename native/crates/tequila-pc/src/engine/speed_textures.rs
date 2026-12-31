//! Beddie: textures while one drives fast (`LARP_SPEED_TEXTURES`; `on` with `LARP_SMALL_CARD=1`, else the game's own).
//!
//! The engine keeps a texture in one of four levels, 0 the coarsest. Above a speed it answers a wish for a finer one with less: nothing for what is small,
//! level 2 at most for what is large, level 1 for what is large while its other mark is set. It does not look at what is there already, so something small
//! that has level 2 and is to get 3 goes back to 0, and is read from the disk once more when one slows down.
//!
//! * `on`: what is there stays. While the card has room, small things get up to level 2 as well and large ones what they ask for.
//! * `full`: everything gets what it asks for while the card has room.
//! * `0`, `game`: the game's own rule.
//!
//! What asks for a coarser level, stands or drives slowly is answered as ever. The speed itself is left alone: other parts of the engine go by it.
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

use larp_game::hooks::Hooks;

use crate::render::small_card;

/// `(wanted, there, thing) -> level`, compared with its first bytes.
const LEVEL: usize = 0x4FC_AB50;
const LEVEL_CODE: [u8; 14] = [0x38, 0xD1, 0x77, 0x03, 0x89, 0xC8, 0xC3, 0x80, 0x3D, 0xBF, 0xCC, 0x90, 0x04, 0x01];
/// In the engine's record of how the player moves (`MipCounts::motion`): the speed, whether they drive, the other mark, and the speed that counts as fast.
const SPEED: usize = 0x10;
const DRIVES: usize = 0x1D;
const MARK: usize = 0x20;
const FAST: usize = 0x30;
/// The size of a thing, and what is large.
const SIZE: usize = 0xC8;
const LARGE: f32 = 7.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Rule {
    On,
    Full,
}

static KEPT: OnceLock<(usize, Rule)> = OnceLock::new();
/// Answers that differ from the game's: finer than what was there, and what stayed because the card had no room.
static FINER: AtomicU64 = AtomicU64::new(0);
static STAYED: AtomicU64 = AtomicU64::new(0);

fn rule(own: Option<&str>, small_card: bool) -> Option<Rule> {
    match own.map(|word| word.trim().to_ascii_lowercase()).as_deref() {
        Some("1" | "on" | "true" | "yes") => Some(Rule::On),
        Some("full" | "2") => Some(Rule::Full),
        Some("0" | "off" | "false" | "no" | "game") => None,
        _ => small_card.then_some(Rule::On),
    }
}

#[derive(Clone, Copy)]
struct Thing {
    large: bool,
    marked: bool,
}

/// What the game answers to a wish for a finer level at speed.
fn games(wanted: u8, thing: Thing) -> u8 {
    match thing {
        Thing { large: false, .. } => 0,
        Thing { marked: true, .. } => 1,
        _ => wanted.min(2),
    }
}

/// What we answer: never less than what is there or than the game gives, never more than was asked for.
fn ours(rule: Rule, wanted: u8, there: u8, thing: Thing, room: bool) -> u8 {
    let least = games(wanted, thing).max(there);
    let most = match rule {
        _ if !room => least,
        Rule::On if !thing.large => 2,
        _ => 3,
    };
    wanted.min(most.max(least))
}

/// Whether the player drives, and fast. (A number that is none is not fast, as for the game.)
///
/// # Safety
/// `motion` is the engine's record.
unsafe fn drives_fast(motion: usize) -> bool {
    // SAFETY: by contract; the engine writes these once a frame, each in one go.
    unsafe {
        let speed = |at: usize| ((motion + at) as *const f32).read_volatile();
        ((motion + DRIVES) as *const u8).read_volatile() == 1 && speed(SPEED) >= speed(FAST)
    }
}

extern "system" fn level(wanted: u8, there: u8, thing: usize) -> u32 {
    let Some(&(motion, rule)) = KEPT.get() else { return wanted.into() };
    // SAFETY: the engine's record, set with the rule.
    if wanted <= there || !unsafe { drives_fast(motion) } {
        return wanted.into();
    }
    // SAFETY: the engine hands over one of its things, or none; its size is a number in it.
    let size = if thing == 0 { 0.0 } else { unsafe { ((thing + SIZE) as *const f32).read_unaligned() } };
    // SAFETY: the engine's record.
    let marked = unsafe { ((motion + MARK) as *const u8).read_volatile() } != 0;
    let thing = Thing { large: size >= LARGE || size.is_nan(), marked };
    let answer = ours(rule, wanted, there, thing, !crate::render::card_memory_short());
    if answer > there {
        FINER.fetch_add(u64::from(answer > games(wanted, thing)), Relaxed);
    } else {
        STAYED.fetch_add(u64::from(answer > games(wanted, thing)), Relaxed);
    }
    answer.into()
}

/// Since it was asked last: levels that became finer at speed and would not have, and levels that stayed and would have gone. Nothing: the game's own rule.
pub(crate) fn counts() -> Option<[u64; 2]> {
    KEPT.get().map(|_| [FINER.swap(0, Relaxed), STAYED.swap(0, Relaxed)])
}

/// # Safety
/// `base` is the program of the build `hooks` is of, and nothing of it runs yet.
pub(super) unsafe fn install(base: usize, hooks: &Hooks) {
    let own = std::env::var("LARP_SPEED_TEXTURES").ok();
    let small_card = small_card::asks("LARP_SMALL_CARD") && small_card::class_of(crate::render::card_memory()).is_some();
    let Some(rule) = rule(own.as_deref(), small_card) else { return };
    let Some(motion) = hooks.mip_counts.as_ref().map(|counts| base + counts.motion) else { return };
    // SAFETY: by contract; the whole function is ours from here on, with its arguments and its answer in the whole register.
    match unsafe { larp_loader::replace(base + LEVEL, &LEVEL_CODE, level as *const () as usize) } {
        Ok(()) => {
            let _ = KEPT.set((motion, rule));
            tracing::info!("the engine: textures at speed: {rule:?} (LARP_SPEED_TEXTURES=0: the game's own rule)");
        }
        // (A mod may have been there first.)
        Err(why) => tracing::warn!("the engine: textures at speed stay the game's: {why}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const THINGS: [Thing; 4] =
        [Thing { large: false, marked: false }, Thing { large: false, marked: true }, Thing { large: true, marked: false }, Thing { large: true, marked: true }];

    #[test]
    fn a_players_word_comes_before_the_small_card_mode() {
        assert_eq!([rule(None, false), rule(None, true), rule(Some("what"), true)], [None, Some(Rule::On), Some(Rule::On)]);
        assert_eq!([rule(Some("0"), true), rule(Some(" Game "), true), rule(Some("on"), false), rule(Some("FULL"), false)], [None, None, Some(Rule::On), Some(Rule::Full)]);
    }

    #[test]
    fn with_room_things_become_finer_at_speed() {
        assert_eq!(THINGS.map(|thing| games(3, thing)), [0, 0, 2, 1]);
        assert_eq!(THINGS.map(|thing| ours(Rule::On, 3, 0, thing, true)), [2, 2, 3, 3]);
        assert_eq!(THINGS.map(|thing| ours(Rule::Full, 3, 0, thing, true)), [3; 4]);
    }

    #[test]
    fn no_answer_takes_a_level_away_or_gives_more_than_was_asked_for() {
        for (rule, room) in [(Rule::On, true), (Rule::On, false), (Rule::Full, true), (Rule::Full, false)] {
            for thing in THINGS {
                for wanted in 1..=3 {
                    for there in 0..wanted {
                        let answer = ours(rule, wanted, there, thing, room);
                        assert!((there..=wanted).contains(&answer) && answer >= games(wanted, thing).min(wanted));
                        assert!(room || answer == games(wanted, thing).min(wanted).max(there), "without room no more than the game gives");
                    }
                }
            }
        }
    }

    #[test]
    fn only_who_drives_and_drives_fast_is_fast() {
        let of = |drives: u8, speed: f32, fast: f32| {
            let mut record = [0u32; 13];
            record[SPEED / 4] = speed.to_bits();
            record[DRIVES / 4] = u32::from(drives) << (8 * (DRIVES % 4));
            record[FAST / 4] = fast.to_bits();
            // SAFETY: a record of our own.
            unsafe { drives_fast(record.as_ptr() as usize) }
        };
        assert!(of(1, 28.0, 28.0) && of(1, 50.0, 28.0));
        assert!(!of(0, 50.0, 28.0) && !of(2, 50.0, 28.0) && !of(1, 27.9, 28.0) && !of(1, f32::NAN, 28.0));
    }
}
