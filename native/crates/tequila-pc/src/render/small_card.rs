//! What is done otherwise on a card of less than 10 GB (`LARP_SMALL_CARD=1`; off by itself until it is measured in play).
//!
//! Of a card of 6 GB Windows gives the game about 5 GiB, and the game wants all of that. Margins made for larger cards then say "short" in every frame,
//! and what is kept for the next frame goes back at once, only to be made again. So here:
//!
//! * the margin fits the card ([`margin`], [`reserve`]; `LARP_SMALL_MARGIN`);
//! * the heaps buffers lie in are smaller, so one granule in use keeps less ([`heap`]; `LARP_SMALL_HEAPS`);
//! * the engine's streaming follows what is left (`crate::system::follow`; `LARP_STREAM_FOLLOW`, `LARP_STREAM_AHEAD`);
//! * a file's texture the card has no room for at this moment is asked for again ([`again`]; `LARP_SMALL_AGAIN`);
//! * what lies scattered in the textures' heaps moves together sooner, and not only once the card is short ([`tight`]; `LARP_SMALL_TIDY`).
//! * while one drives fast, textures become finer as long as there is room, and none is let go (`crate::engine::speed_textures`; `LARP_SPEED_TEXTURES`).
//! * draws of the scene do not hold a frame up for long while their pipeline is made ([`super::programs`]; `LARP_SMALL_WAIT`);
//! * what Windows moved off the card counts, and on 6 GB more is counted on while it moves nothing ([`super::overflow`]; `LARP_SMALL_AWAY`,
//!   `LARP_SMALL_ROOM`).
//! * more threads read and unpack while many reads wait, and what was unpacked is kept in the PC's memory while much of that is free
//!   (`crate::system::reads`, `LARP_SMALL_READS`; `crate::system::warm`, `LARP_SMALL_RAM`).
//! * what shaders write in place of a depth texture is made when they do, and goes when they no longer do ([`super::written_depth`];
//!   `LARP_SMALL_DEPTH`);
//! * fewer heaps with nothing in them stay while the card is short of memory ([`spare_heaps`]; `LARP_SMALL_SPARE`);
//! * what the player wants the engine to aim for is the most, and less while the card holds more than it has (`crate::system::follow`;
//!   `LARP_SMALL_GIVE_WAY`), and a card of 6 GB begins at 2600 MiB if the player named nothing ([`target`]; `LARP_SMALL_TARGET`).
//! * what each draw reads and small pictures are the last that go when the card is full ([`ranks`]; `LARP_SMALL_RANK`);
//! * on an RTX 40 DLSS takes model K by itself where it draws more than half of the picture's width, as it does on an RTX 20 and 30 ([`lighter_model`];
//!   `LARP_SMALL_MODEL`);
//! * what the engine writes into its buffers again though it is the same does not go over the bus again ([`same_stays`]; `LARP_SMALL_SAME`);
//! * pictures nobody writes or reads any more lie in the PC's memory while the card is short ([`super::forgotten`]; `LARP_SMALL_FORGOTTEN`).
//!
//! Each of them can be switched by its own variable, whatever the first one says.
//!
//! `LARP_LARGE_CARD=1` is the other way round: a card of 10 GiB or more, which has what a small one lacks, gets those of these parts that are about
//! smooth play and not about thrift ([`serves`]): textures at speed, the short wait for pipelines, more reading, the PC's free memory, nothing sent
//! twice, and what Windows moved away, what goes last, what was refused and what was forgotten for when such a card is full after all. Beside them the
//! pool of what is streamed is larger from 14 GiB on (`crate::system::pool_size`) and what the engine aims for gives way on a full card
//! (`crate::system::follow`). Off by itself: no such card was played with.
use std::sync::OnceLock;
use std::time::Duration;

const MIB: u64 = 1 << 20;
const GIB: u64 = 1 << 30;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Class {
    /// Cards of up to 6 GB.
    Six,
    /// Those of 8 GB, and what lies between.
    Eight,
}

pub(crate) fn class_of(bytes: u64) -> Option<Class> {
    match bytes {
        0 => None,
        _ if bytes < 7 * GIB => Some(Class::Six),
        _ if bytes < 10 * GIB => Some(Class::Eight),
        _ => None,
    }
}

fn says(value: Option<&str>) -> Option<bool> {
    match value?.trim().to_ascii_lowercase().as_str() {
        "1" | "on" | "true" | "yes" => Some(true),
        "0" | "off" | "false" | "no" => Some(false),
        _ => None,
    }
}

/// Whether a part is wanted: its own variable comes before the one for all.
fn wanted(own: Option<&str>, all: Option<&str>) -> bool {
    says(own).or_else(|| says(all)).unwrap_or(false)
}

pub(crate) fn asks(own: &str) -> bool {
    let of = |name: &str| std::env::var(name).ok();
    wanted(of(own).as_deref(), of("LARP_SMALL_CARD").as_deref())
}

/// Whether a part of a part is wanted, which belongs to it: only its own variable takes it away.
pub(crate) fn unless(own: &str) -> bool {
    says(std::env::var(own).ok().as_deref()).unwrap_or(true)
}

/// The class of the card we draw with, if this part is wanted. (Nothing before there is a card, and then it is not remembered.)
fn here(kept: &OnceLock<Option<Class>>, own: &str) -> Option<Class> {
    if let Some(known) = kept.get() {
        return *known;
    }
    let bytes = super::card::get()?.memory;
    *kept.get_or_init(|| {
        let class = class_of(bytes).filter(|_| asks(own));
        tracing::info!("PC renderer: {own}: {}", class.map_or("as on every card".into(), |class| format!("as for a small card ({class:?})")));
        class
    })
}

/// A card with room, for which [`class_of`] has no class.
fn is_large(bytes: u64) -> bool {
    bytes >= 10 * GIB
}

fn serves_of(bytes: u64, own: Option<&str>, small: Option<&str>, large: Option<&str>) -> bool {
    match class_of(bytes) {
        Some(_) => wanted(own, small),
        None => is_large(bytes) && wanted(own, large),
    }
}

/// Whether a part that is of use on both kinds of cards is wanted on a card of so many bytes, by the mode for its kind.
pub(crate) fn serves_on(bytes: u64, own: &str) -> bool {
    let of = |name: &str| std::env::var(name).ok();
    serves_of(bytes, of(own).as_deref(), of("LARP_SMALL_CARD").as_deref(), of("LARP_LARGE_CARD").as_deref())
}

/// The same for the card we draw with. (Nothing before there is a card, and then it is not remembered.)
fn serves(kept: &OnceLock<bool>, own: &str) -> bool {
    if let Some(known) = kept.get() {
        return *known;
    }
    let Some(card) = super::card::get() else { return false };
    *kept.get_or_init(|| {
        let on = serves_on(card.memory, own);
        let how = match class_of(card.memory) {
            _ if !on => "as on every card".into(),
            Some(class) => format!("as for a small card ({class:?})"),
            None => "as for a large card".into(),
        };
        tracing::info!("PC renderer: {own}: {how}");
        on
    })
}

/// Whether a card of so many bytes is one with room and the mode for those is on.
pub(crate) fn large(bytes: u64) -> bool {
    is_large(bytes) && asks_for("LARP_LARGE_CARD")
}

fn asks_for(all: &str) -> bool {
    says(std::env::var(all).ok().as_deref()).unwrap_or(false)
}

fn margins() -> Option<Class> {
    static KEPT: OnceLock<Option<Class>> = OnceLock::new();
    here(&KEPT, "LARP_SMALL_MARGIN")
}

fn margin_of(class: Option<Class>, usual: u64) -> u64 {
    match class {
        Some(Class::Six) => 320 * MIB,
        Some(Class::Eight) => 512 * MIB,
        None => usual,
    }
}

/// With less than this left the card's memory is short.
pub(super) fn margin(usual: u64) -> u64 {
    margin_of(margins(), usual)
}

/// So much textures nobody shows leave to everybody else: they go before the card's memory is short.
pub(super) fn reserve(usual: u64) -> u64 {
    margins().map_or(usual, |class| margin_of(Some(class), usual) + 192 * MIB)
}

/// The size of the heaps buffers lie in.
pub(super) fn heap(usual: u64) -> u64 {
    static KEPT: OnceLock<Option<Class>> = OnceLock::new();
    if here(&KEPT, "LARP_SMALL_HEAPS").is_some() { MIB } else { usual }
}

/// Whether the textures' heaps are kept as tight as on a card that is short of memory. (They move as slowly as ever while it is not.)
pub(super) fn tight() -> bool {
    static KEPT: OnceLock<Option<Class>> = OnceLock::new();
    here(&KEPT, "LARP_SMALL_TIDY").is_some()
}

/// Whether what the card refuses is asked for again.
pub(super) fn patient() -> bool {
    static KEPT: OnceLock<bool> = OnceLock::new();
    serves(&KEPT, "LARP_SMALL_AGAIN")
}

/// Whether it matters what Windows moved off the card ([`super::overflow`]).
pub(super) fn minds_what_is_away() -> bool {
    static KEPT: OnceLock<bool> = OnceLock::new();
    serves(&KEPT, "LARP_SMALL_AWAY")
}

/// Whether the game counts on more of a card of 6 GB than Windows gives, while that does no harm ([`super::overflow`]).
pub(super) fn counts_on_more() -> bool {
    static KEPT: OnceLock<Option<Class>> = OnceLock::new();
    here(&KEPT, "LARP_SMALL_ROOM") == Some(Class::Six)
}

/// So long the draws of one frame wait for their pipelines altogether, if they are of those that come again with the next one
/// ([`super::programs`]).
pub(super) fn draws_wait() -> Option<Duration> {
    static KEPT: OnceLock<bool> = OnceLock::new();
    serves(&KEPT, "LARP_SMALL_WAIT").then_some(Duration::from_millis(8))
}

/// Whether others help the threads that read the game's files while much waits for them.
pub(crate) fn helps_reading() -> bool {
    static KEPT: OnceLock<bool> = OnceLock::new();
    serves(&KEPT, "LARP_SMALL_READS")
}

/// Whether what was unpacked may take more of the PC's memory while that is free.
pub(crate) fn uses_free_memory() -> bool {
    static KEPT: OnceLock<bool> = OnceLock::new();
    serves(&KEPT, "LARP_SMALL_RAM")
}

/// Whether what shaders write in place of a depth texture is made only when they write it ([`super::written_depth`]).
pub(super) fn writes_depth_late() -> bool {
    static KEPT: OnceLock<Option<Class>> = OnceLock::new();
    here(&KEPT, "LARP_SMALL_DEPTH").is_some()
}

/// Whether what is small and read by everybody counts more than the rest when Windows has to put something away ([`super::card::stays`]).
pub(super) fn ranks() -> bool {
    static KEPT: OnceLock<bool> = OnceLock::new();
    serves(&KEPT, "LARP_SMALL_RANK")
}

/// Whether DLSS takes the model that costs less, if the player chose none ([`super::dlss`]).
pub(super) fn lighter_model() -> bool {
    static KEPT: OnceLock<Option<Class>> = OnceLock::new();
    here(&KEPT, "LARP_SMALL_MODEL").is_some()
}

/// Whether a buffer's bytes that are the same as before are not copied to the card again ([`super::unchanged`]).
pub(super) fn same_stays() -> bool {
    static KEPT: OnceLock<bool> = OnceLock::new();
    serves(&KEPT, "LARP_SMALL_SAME")
}

/// Whether pictures the game forgot go into the PC's memory while the card is short ([`super::forgotten`]).
pub(super) fn forgets() -> bool {
    static KEPT: OnceLock<bool> = OnceLock::new();
    serves(&KEPT, "LARP_SMALL_FORGOTTEN")
}

/// What the engine aims to have of textures on a card of 6 GB, if the player named nothing: half of what Windows gives, as the classic engine does, and
/// what a game of an hour on an RTX 4050 was played with. It gives way like a number of the player's. `LARP_SMALL_TARGET`.
pub(crate) fn target(card: u64, given: u64) -> Option<u64> {
    (asks("LARP_SMALL_TARGET") && asks("LARP_SMALL_GIVE_WAY")).then(|| target_of(card, given)).flatten()
}

fn target_of(card: u64, given: u64) -> Option<u64> {
    // (With less than that others hold much of the card: then a third, as ever.)
    (class_of(card) == Some(Class::Six) && given >= 4608 * MIB).then_some(2600 * MIB)
}

/// Of `usual` heaps with nothing in them, those that stay when the card is `short` and `free` bytes are left in all of them together. (They are kept so
/// that nobody waits for one: where much is free in others nobody does.)
pub(super) fn spare_heaps(usual: usize, short: bool, free: u64) -> usize {
    static KEPT: OnceLock<Option<Class>> = OnceLock::new();
    if short && here(&KEPT, "LARP_SMALL_SPARE").is_some() { spare_of(usual, free) } else { usual }
}

fn spare_of(usual: usize, free: u64) -> usize {
    if free >= 96 * MIB { usual / 4 } else { usual }
}

/// Of so many bytes nobody shows, those that stay when the card has just refused a texture somebody waits for. (Not all go at once: to let go of
/// hundreds of textures in one turn takes time of its own.)
pub(super) fn may_stay(kept: u64) -> u64 {
    kept.saturating_sub(64 * MIB)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Ask {
    /// It was asked for a moment ago.
    Later,
    Again,
    /// Again, and then no more.
    Last,
}

/// What is to be done about something refused so long ago for the first time and for the last.
pub(super) fn again(first: Duration, last: Duration) -> Ask {
    const BETWEEN: Duration = Duration::from_millis(50);
    const MOST: Duration = Duration::from_secs(1);
    match () {
        () if last < BETWEEN => Ask::Later,
        () if first < MOST => Ask::Again,
        () => Ask::Last,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_small_cards_have_a_class() {
        // (An RTX 4050 for laptops says 5,920 MiB, one of 8 GB some 8,000.)
        assert_eq!([0, 5920 * MIB, 6 * GIB, 7 * GIB, 8000 * MIB].map(class_of), [None, Some(Class::Six), Some(Class::Six), Some(Class::Eight), Some(Class::Eight)]);
        assert_eq!([10 * GIB, 12 * GIB].map(class_of), [None; 2]);
    }

    #[test]
    fn only_six_gigabytes_get_a_target_of_their_own() {
        assert_eq!([(5920, 5100), (6144, 4608), (5920, 4000), (5920, 0), (4096, 4000), (8000, 7100), (12288, 11000)].map(|(card, given)| target_of(card * MIB, given * MIB)), [Some(2600 * MIB), Some(2600 * MIB), None, None, None, None, None]);
    }

    #[test]
    fn a_parts_own_word_comes_before_the_one_for_all() {
        assert!(!wanted(None, None) && wanted(None, Some("1")) && wanted(Some("on"), Some("0")) && !wanted(Some("0"), Some("1")));
        assert!(wanted(Some("what"), Some("1")), "a word nobody knows says nothing");
    }

    #[test]
    fn each_mode_is_for_its_own_cards() {
        let on = Some("1");
        for (gib, [small, large]) in [(0, [false; 2]), (6, [true, false]), (8, [true, false]), (10, [false, true]), (12, [false, true]), (24, [false, true])] {
            let of = |own, a, b| serves_of(gib * GIB, own, a, b);
            assert_eq!([of(None, on, None), of(None, None, on)], [small, large], "{gib}");
            assert!(!of(Some("0"), on, on) && !of(None, None, None), "{gib}");
            assert_eq!(of(on, None, None), gib != 0);
        }
    }

    #[test]
    fn a_refusal_takes_some_of_what_nobody_shows() {
        assert_eq!([may_stay(200 * MIB), may_stay(64 * MIB), may_stay(MIB)], [136 * MIB, 0, 0]);
    }

    #[test]
    fn few_empty_heaps_stay_where_much_is_free_in_others() {
        assert_eq!([spare_of(48, 95 * MIB), spare_of(48, 96 * MIB)], [48, 12]);
        assert_eq!(spare_heaps(48, false, GIB), 48);
    }

    #[test]
    fn what_was_refused_is_asked_for_twenty_times_and_no_more() {
        let of = |first, last| again(Duration::from_millis(first), Duration::from_millis(last));
        assert_eq!([of(0, 0), of(49, 49), of(50, 50), of(999, 60), of(1000, 60), of(1000, 10)], [Ask::Later, Ask::Later, Ask::Again, Ask::Again, Ask::Last, Ask::Later]);
    }

    #[test]
    fn without_a_class_everything_is_as_usual() {
        assert_eq!(margin_of(None, 768 * MIB), 768 * MIB);
        assert!(margin_of(Some(Class::Six), 768 * MIB) < margin_of(Some(Class::Eight), 768 * MIB));
    }
}
