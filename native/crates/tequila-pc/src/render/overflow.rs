//! Beddie: what Windows really holds on a small card, and how much of it the game may count on (`LARP_SMALL_AWAY`, `LARP_SMALL_ROOM`).
//!
//! When programs want more of a card than it has, Windows moves some of it into ordinary memory, which the card reads far slower. The figures of DXGI
//! still count that as lying on the card. The kernel's own statistics (`D3DKMTQueryStatistics`, `d3dkmthk.h`) say how much was moved and what all
//! programs hold together. They are read once a second, on a thread of its own.
//!
//! * `LARP_SMALL_AWAY`: while some of ours was moved and there is little room to bring it back, the card's memory counts as short.
//! * `LARP_SMALL_ROOM`: Windows gives a game about 770 MiB less than a card of 6 GB has, even if nobody else wants it. While nothing of ours was moved,
//!   the game counts on what the others really leave, up to [`COUNTS_ON`]. The first byte moved takes that back, for longer each time.
//!
//! Where Windows does not answer (older ones, Wine) everything stays as it was.
use std::sync::Once;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering::Relaxed};
use std::time::Duration;

use windows_sys::Wdk::Graphics::Direct3D::*;
use windows_sys::Win32::Foundation::LUID;
use windows_sys::Win32::System::Threading::GetCurrentProcess;

use super::small_card;

const MIB: u64 = 1 << 20;
const EVERY: Duration = Duration::from_secs(1);
/// Less than this is no reason for anything: the two answers are not of the same moment.
const SOME: u64 = 32 * MIB;
/// With so much room left Windows can bring back what it moved: then nothing has to go for it.
const ENOUGH: u64 = 1024 * MIB;

/// Cards of 6 GB, by what they say they have, and what the game counts on there at the most.
const SIX: std::ops::Range<u64> = 5760 * MIB..7168 * MIB;
const COUNTS_ON: u64 = 5632 * MIB;
/// So much stays for Windows itself, beside what other programs hold.
const SPARE: u64 = 256 * MIB;
/// Looks without anything moved before more is counted on, at first and at the most.
const CALM: u32 = 30;
const CALM_MOST: u32 = 600;

/// What was moved, what may be counted on (0: what Windows gives), and how often memory began to be moved.
static AWAY: AtomicU64 = AtomicU64::new(0);
static ROOM: AtomicU64 = AtomicU64::new(0);
static TIMES: AtomicU32 = AtomicU32::new(0);
static MOST_AWAY: AtomicU64 = AtomicU64::new(0);
/// What other programs hold of the card and one more; nought: Windows did not say.
static OTHERS: AtomicU64 = AtomicU64::new(0);
static ANSWERS: AtomicU32 = AtomicU32::new(0);

/// One answer of the kernel's.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Look {
    /// Ours that was moved away, and what other programs hold of the card.
    away: u64,
    others: u64,
}

impl Look {
    /// `asked`: what we asked for, moved or not; `used`: what we use; `all`: what all programs hold. None: they do not fit together.
    fn of(asked: u64, used: u64, moved: [u64; 5], all: u64) -> Option<Look> {
        let away = moved.into_iter().try_fold(0u64, u64::checked_add)?;
        // (Which of the two leaves out what was moved is not written down: with the less of both the others hold rather too much than too little.)
        let ours = asked.checked_sub(away)?.min(used);
        (asked != 0 && all != 0).then_some(Look { away, others: all.saturating_sub(ours) })
    }
}

/// Decides what may be counted on, look by look.
struct Trust {
    quiet: u32,
    needs: u32,
    moved: bool,
}

impl Trust {
    fn new() -> Self {
        Trust { quiet: 0, needs: CALM, moved: false }
    }

    /// The bytes to count on (0: what Windows gives), and whether memory began to be moved just now.
    fn look(&mut self, card: u64, look: Option<Look>) -> (u64, bool) {
        let Some(look) = look else {
            self.quiet = 0;
            return (0, false);
        };
        if look.away >= SOME {
            let began = !std::mem::replace(&mut self.moved, true);
            // (Each time it takes twice as long until more is tried again.)
            if began && self.quiet >= self.needs {
                self.needs = (self.needs * 2).min(CALM_MOST);
            }
            self.quiet = 0;
            return (0, began);
        }
        self.moved = false;
        self.quiet = self.quiet.saturating_add(1);
        let there = card.saturating_sub(look.others + SPARE).min(COUNTS_ON);
        (if self.quiet >= self.needs && SIX.contains(&card) { there } else { 0 }, false)
    }
}

/// Of `given` by Windows, what counts: `more`, unless Windows gives less than is usual, for then somebody else wants the card.
fn counted(given: u64, more: u64) -> u64 {
    if given >= COUNTS_ON / 10 * 9 { given.max(more) } else { given }
}

pub(super) fn room(given: u64) -> u64 {
    counted(given, ROOM.load(Relaxed))
}

fn pressed(away: u64, used: u64, room: u64) -> bool {
    away >= SOME && used + ENOUGH > room
}

/// The bytes other programs hold of the card, if Windows said so within the last second.
pub(crate) fn others() -> Option<u64> {
    OTHERS.load(Relaxed).checked_sub(1)
}

/// Whether what was moved away needs room that is not there.
pub(super) fn presses(used: u64, room: u64) -> bool {
    pressed(AWAY.load(Relaxed), used, room)
}

fn ask(luid: LUID) -> Option<Look> {
    let ask = |kind, set: fn(&mut D3DKMT_QUERYSTATISTICS)| {
        // SAFETY: numbers alone, for which nought is a value.
        let mut said: D3DKMT_QUERYSTATISTICS = unsafe { std::mem::zeroed() };
        said.Type = kind;
        said.AdapterLuid = luid;
        // SAFETY: the process's own handle, which needs no closing.
        said.hProcess = unsafe { GetCurrentProcess() };
        set(&mut said);
        // SAFETY: a question in a structure of ours, into which the answer is written (`in/out`, whatever the binding says of it).
        (unsafe { D3DKMTQueryStatistics(std::ptr::from_mut(&mut said).cast_const()) } == 0).then_some(said)
    };
    let ours = ask(D3DKMT_QUERYSTATISTICS_PROCESS_SEGMENT_GROUP2, |q| {
        q.Anonymous.QueryProcessSegmentGroup2 = D3DKMT_QUERYSTATISTICS_QUERY_PROCESS_SEGMENT_GROUP2 { PhysicalAdapterIndex: 0, SegmentGroup: D3DKMT_MEMORY_SEGMENT_GROUP_LOCAL as u16 };
    })?;
    let all = ask(D3DKMT_QUERYSTATISTICS_SEGMENT_GROUP_USAGE, |q| {
        q.Anonymous.QuerySegmentGroupUsage = D3DKMT_QUERYSTATISTICS_QUERY_SEGMENT_GROUP_USAGE { PhysicalAdapterIndex: 0, SegmentGroup: D3DKMT_MEMORY_SEGMENT_GROUP_LOCAL as u16 };
    })?;
    // SAFETY: the answers to these two questions; both are numbers alone.
    let (ours, all) = unsafe { (ours.QueryResult.ProcessSegmentGroupInformation, all.QueryResult.SegmentGroupUsageInformation) };
    Look::of(ours.Requested, ours.Usage, ours.Demoted, all.AllocatedBytes)
}

/// Begins to look, once, if it is wanted for this card.
pub(super) fn begin() {
    static BEGUN: Once = Once::new();
    let Some(card) = super::card::get() else { return };
    BEGUN.call_once(|| {
        let (away, more) = (small_card::minds_what_is_away(), small_card::counts_on_more());
        if !(away || more) || crate::panels::f1::base::rig::on_wine() {
            return;
        }
        // SAFETY: a plain question.
        let id = unsafe { card.device.GetAdapterLuid() };
        let (luid, bytes) = (LUID { LowPart: id.LowPart, HighPart: id.HighPart }, card.memory);
        let _ = std::thread::Builder::new().name("beddie-card".into()).spawn(move || watch(luid, bytes, away, more));
    });
}

fn watch(luid: LUID, card: u64, minds: bool, more: bool) {
    let (mut trust, mut silent) = (Trust::new(), 0u32);
    loop {
        let look = ask(luid);
        silent = if look.is_some() { 0 } else { silent + 1 };
        if silent == 5 {
            tracing::info!("PC renderer: Windows does not say what it moves off the card; its own figure counts");
        }
        ANSWERS.fetch_add(u32::from(look.is_some()), Relaxed);
        let (room, began) = trust.look(card, look);
        let away = look.map_or(0, |look| look.away);
        AWAY.store(if minds { away } else { 0 }, Relaxed);
        MOST_AWAY.fetch_max(away, Relaxed);
        OTHERS.store(look.map_or(0, |look| look.others + 1), Relaxed);
        let room = if more { room } else { 0 };
        let before = ROOM.swap(room, Relaxed);
        if (before == 0) != (room == 0) {
            let what = if room == 0 { "what Windows gives".into() } else { format!("up to {} MiB, for nothing was moved off it", room >> 20) };
            tracing::info!("PC renderer: the game counts on this of the card: {what}");
        }
        if began && TIMES.fetch_add(1, Relaxed) < 20 {
            tracing::info!("PC renderer: Windows moved {} MiB of ours off the card; other programs hold {} MiB", away >> 20, look.map_or(0, |l| l.others) >> 20);
        }
        std::thread::sleep(if silent >= 5 { EVERY * 10 } else { EVERY });
    }
}

/// For the log; nothing where nobody looks or nobody answers.
pub(crate) fn line() -> Option<String> {
    let mib = |of: &AtomicU64| of.load(Relaxed) >> 20;
    (ANSWERS.load(Relaxed) != 0).then(|| {
        let room = match mib(&ROOM) {
            0 => "what Windows gives counts".into(),
            room => format!("{room} MiB count"),
        };
        format!("moved off the card: {} times, {} MiB at the most; {room}", TIMES.load(Relaxed), mib(&MOST_AWAY))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const LAPTOP: u64 = 5920 * MIB;
    const GIVEN: u64 = 5152 * MIB;

    fn look(away: u64, others: u64) -> Option<Look> {
        Some(Look { away: away * MIB, others: others * MIB })
    }

    #[test]
    fn answers_that_do_not_fit_together_are_none() {
        assert_eq!(Look::of(100, 100, [0; 5], 150), Some(Look { away: 0, others: 50 }));
        assert_eq!(Look::of(100, 100, [10, 0, 5, 0, 0], 150), Some(Look { away: 15, others: 65 }));
        assert_eq!(Look::of(100, 85, [15, 0, 0, 0, 0], 150), Some(Look { away: 15, others: 65 }));
        assert_eq!([Look::of(10, 10, [20, 0, 0, 0, 0], 50), Look::of(10, 10, [u64::MAX, 1, 0, 0, 0], 50), Look::of(0, 0, [0; 5], 50), Look::of(10, 10, [0; 5], 0)], [None; 4]);
    }

    #[test]
    fn a_calm_card_of_six_counts_for_more_than_windows_gives() {
        let mut trust = Trust::new();
        assert!((1..CALM).all(|_| trust.look(LAPTOP, look(0, 20)).0 == 0), "not at once");
        assert_eq!(counted(GIVEN, trust.look(LAPTOP, look(0, 20)).0), COUNTS_ON);
        assert_eq!(counted(GIVEN, trust.look(LAPTOP, look(0, 300)).0), 5364 * MIB, "what others hold is theirs");
        assert_eq!(counted(GIVEN, trust.look(LAPTOP, look(0, 2000)).0), GIVEN, "never less than Windows gives");
        assert_eq!(counted(3000 * MIB, COUNTS_ON), 3000 * MIB, "somebody else wants the card");
    }

    #[test]
    fn what_was_moved_takes_it_back_for_longer_each_time() {
        let mut trust = Trust::new();
        let mut waits = Vec::new();
        for _ in 0..7 {
            let looks = (1..2000).find(|_| trust.look(LAPTOP, look(0, 0)).0 != 0).unwrap();
            waits.push(looks);
            assert_eq!(trust.look(LAPTOP, look(100, 0)), (0, true));
            assert_eq!(trust.look(LAPTOP, look(100, 0)), (0, false), "told once");
        }
        assert_eq!(waits, [30, 60, 120, 240, 480, 600, 600]);
    }

    #[test]
    fn no_answer_and_other_cards_leave_windows_figure() {
        let mut trust = Trust::new();
        for _ in 0..100 {
            trust.look(LAPTOP, look(0, 0));
        }
        assert_eq!(trust.look(LAPTOP, None), (0, false));
        assert_eq!(trust.look(LAPTOP, look(0, 0)).0, 0, "it waits anew");
        for card in [4096 * MIB, 8000 * MIB] {
            let mut trust = Trust::new();
            assert!((0..100).all(|_| trust.look(card, look(0, 0)).0 == 0));
        }
    }

    #[test]
    fn what_was_moved_presses_only_while_there_is_no_room_for_it() {
        assert!(pressed(100 * MIB, 4900 * MIB, GIVEN) && !pressed(100 * MIB, 4000 * MIB, GIVEN));
        assert!(!pressed(0, GIVEN, GIVEN) && !pressed(MIB, GIVEN, GIVEN));
    }

    /// (Wine and older Windows answer nothing: either way it comes back.)
    #[test]
    fn a_card_nobody_has_gets_no_answer() {
        assert_eq!(ask(LUID { LowPart: 0xdead_beef, HighPart: 7 }), None);
    }
}
