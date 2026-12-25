//! Beddie: host copies of title buffers made before the draw that needs them.
//!
//! A buffer's copy is made when a draw first asks for it, on the thread that
//! records the draw, which waits for the driver. The title writes the buffer's
//! view some time earlier. The range it names is handed here, and one thread
//! makes the copy ahead.
//!
//! Bounded, since some views are never drawn with: at most [`FRAME_BYTES`] and
//! [`FRAME_COUNT`] a frame, at most [`idle_most`] made and not used yet, and
//! nothing at all while the card is near its target or the PC is short of
//! memory. A copy not made ahead is made at the draw, as before.
//! `LARP_BUFFER_AHEAD=0` turns it off.
//!
//! The idea and the first three bounds are those of `LARP_BUFFER_AHEAD`
//! (cnf-extras; larp-more-better v0.5.3 and RicerBoy/DropItLikeItsHot,
//! GPL-3.0-or-later). larp-dilih measured 13.8 frames over 50 ms a minute
//! without and 6.0 with it on its own engine.

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Condvar, Mutex, OnceLock, Weak};
use std::time::{Duration, Instant};

use crate::shadow::Shadow;

const FRAME_BYTES: u64 = 32 << 20;
const FRAME_COUNT: u32 = 32;
/// A range written again within this time is not handed again.
const AGAIN: Duration = Duration::from_secs(2);
const MOST_NOTED: usize = 32_768;
const MOST_QUEUED: usize = 4_096;
/// A copy not used for this many frames no longer counts as waiting: the
/// layer's own sweep lets it go.
const AGE: u64 = 300;

fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = !std::env::var("LARP_BUFFER_AHEAD").is_ok_and(|v| matches!(v.trim(), "0" | "off" | "false"));
        tracing::info!(on, "buffer copies are made ahead of the draws (LARP_BUFFER_AHEAD)");
        on
    })
}

/// The most bytes of copies made and not used yet, for a card of `budget`
/// bytes with `room` left under its target; none without clear room.
fn idle_most(budget: u64, room: u64) -> u64 {
    let most = if budget < 10 << 30 { 32 << 20 } else { 128 << 20 };
    if room < budget / 16 + most { 0 } else { most }
}

/// Ranges written lately: the end and when.
#[derive(Default)]
struct Noted(HashMap<u64, (u64, Instant)>);

impl Noted {
    /// Whether `[at, end)` is to be handed over now.
    fn fresh(&mut self, at: u64, end: u64, now: Instant) -> bool {
        if self.0.get(&at).is_some_and(|&(e, when)| e == end && now.saturating_duration_since(when) < AGAIN) {
            return false;
        }
        if self.0.len() >= MOST_NOTED {
            self.0.retain(|_, (_, when)| now.saturating_duration_since(*when) < AGAIN);
            if self.0.len() >= MOST_NOTED {
                self.0.clear();
            }
        }
        self.0.insert(at, (end, now));
        true
    }
}

static NOTED: Mutex<Option<Noted>> = Mutex::new(None);
static QUEUE: Mutex<VecDeque<(u64, u64)>> = Mutex::new(VecDeque::new());
static WAKE: Condvar = Condvar::new();

/// Whether this thread noted `[at, end)` a moment ago: the recording threads
/// write the same views over and over, and need not meet at [`NOTED`] for it.
fn seen_here(at: u64, end: u64) -> bool {
    const SLOTS: usize = 256;
    thread_local! {
        static LAST: std::cell::RefCell<([(u64, u64); SLOTS], u64)> = const { std::cell::RefCell::new(([(0, 0); SLOTS], 0)) };
    }
    let turn = crate::host::now_ms() / AGAIN.as_millis() as u64;
    LAST.with_borrow_mut(|(slots, then)| {
        if *then != turn {
            (*slots, *then) = ([(0, 0); SLOTS], turn);
        }
        let slot = &mut slots[(at >> 8 ^ at >> 16) as usize % SLOTS];
        std::mem::replace(slot, (at, end)) == (at, end)
    })
}

/// The title wrote a view of the buffer `[at, at + len)`.
pub(crate) fn written(at: u64, len: u64) {
    let Some(end) = at.checked_add(len) else { return };
    if at == 0 || len == 0 || len > FRAME_BYTES || !on() || seen_here(at, end) {
        return;
    }
    // The write-combined heap and the pieces have their copies already.
    if crate::regions::in_wc_heap(at as usize, len as usize) || crate::pieces::holds(at, len) {
        return;
    }
    if !NOTED.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_default().fresh(at, end, Instant::now()) {
        return;
    }
    static STARTED: OnceLock<bool> = OnceLock::new();
    if !*STARTED.get_or_init(|| std::thread::Builder::new().name("larp-bufahead".into()).spawn(worker).is_ok()) {
        return;
    }
    let mut queue = QUEUE.lock().unwrap_or_else(|e| e.into_inner());
    if queue.len() < MOST_QUEUED {
        queue.push_back((at, len));
        drop(queue);
        WAKE.notify_one();
    }
}

/// A copy made here: its bytes, its users right after, and the frame.
struct Waiting {
    copy: Weak<Shadow>,
    bytes: u64,
    users: usize,
    frame: u64,
}

fn worker() {
    // At the usual priority, where larp-dilih runs it below: the copy is stored
    // under the table's write lock, and a thread set aside while it holds that
    // would stop every recording thread on a processor that is full.
    let mut waiting: Vec<Waiting> = Vec::new();
    let (mut frame, mut bytes, mut count) = (0, 0, 0);
    loop {
        let (at, len) = {
            let mut queue = QUEUE.lock().unwrap_or_else(|e| e.into_inner());
            loop {
                match queue.pop_front() {
                    Some(next) => break next,
                    None => queue = WAKE.wait(queue).unwrap_or_else(|e| e.into_inner()),
                }
            }
        };
        let now = crate::frame::current();
        if now != frame {
            (frame, bytes, count) = (now, 0, 0);
            waiting.retain(|w| {
                let users = w.copy.strong_count();
                users != 0 && users <= w.users && now.saturating_sub(w.frame) < AGE
            });
        }
        if count >= FRAME_COUNT || crate::heaps::low_ram() {
            continue;
        }
        // The copy is of the whole buffer, whatever part the view names.
        // Beddie: skip ranges that already have a copy covering them.
        if crate::shadow::find(at, len).is_some() {
            continue;
        }
        let whole = len;
        if bytes + whole > FRAME_BYTES {
            continue;
        }
        let Some(card) = crate::cardmem::figures() else { continue };
        let idle: u64 = waiting.iter().map(|w| w.bytes).sum();
        if idle + whole > idle_most(card.budget, card.target().saturating_sub(card.used)) {
            continue;
        }
        let Some(copy) = crate::shadow::find(at, len) else { continue };
        bytes += whole;
        count += 1;
        let users = Arc::strong_count(&copy) - 1;
        waiting.push(Waiting { copy: Arc::downgrade(&copy), bytes: whole, users, frame: now });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_range_is_handed_once_until_it_changes_or_time_passes() {
        let mut noted = Noted::default();
        let start = Instant::now();
        assert!(noted.fresh(0x1000, 0x2000, start));
        assert!(!noted.fresh(0x1000, 0x2000, start + Duration::from_secs(1)));
        assert!(noted.fresh(0x1000, 0x3000, start + Duration::from_secs(1)));
        assert!(noted.fresh(0x1000, 0x3000, start + Duration::from_secs(4)));
    }

    #[test]
    fn a_full_card_gets_no_copies_ahead() {
        let gb = 1u64 << 30;
        let mb = 1u64 << 20;
        assert_eq!(idle_most(5 * gb, 2 * gb), 32 * mb);
        assert_eq!(idle_most(5 * gb, 200 * mb), 0);
        assert_eq!(idle_most(12 * gb, 2 * gb), 128 * mb);
        assert_eq!(idle_most(0, 0), 0);
    }
}
