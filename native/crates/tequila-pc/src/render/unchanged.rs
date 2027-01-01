//! What the engine writes again though nothing of it is new does not go over the bus again (`LARP_SMALL_SAME`, [`super::small_card`]).
//!
//! The engine unlocks some buffers each frame whose bytes are those of the frame before. Each unlock copies all of them into the card's memory. Reading
//! them in the processor's own memory costs less than sending them, so of every piece (what one write puts into one 64 KiB of the space) a mark of 128 bits
//! is kept, and a piece with the same mark stays at home.
//!
//! A piece is left out only if nobody else was there since: the space counts the writes into each 64 KiB ([`super::space::Space::stamp`] goes by the same
//! count), and where the card itself writes ([`Unchanged::by_card`]) nothing is ever left out. A piece that is new each time is soon looked at only now and then.
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Mutex, MutexGuard};

use super::space::GRANULE;

/// Smaller pieces are simply written.
const LEAST: u64 = 4096;
const SHARDS: usize = 16;
/// As many pieces each shard knows; then it begins anew.
const MOST: usize = 4096;
/// A piece that was new again and again is not looked at for up to two to the power of this many writes, less one.
const RESTS: u8 = 4;

type Mark = [u64; 2];

struct Piece {
    at: u64,
    len: u64,
    /// `None`: nobody looked when it was written last.
    mark: Option<Mark>,
    /// The count of writes into its 64 KiB right after it was written.
    written: u32,
    /// How often in a row it was new, and for how many writes it is not looked at now.
    new: u8,
    rest: u8,
}

#[derive(Default)]
struct Shard {
    pieces: HashMap<u64, Piece>,
    /// The 64 KiB the card writes into.
    by_card: HashSet<u64>,
}

/// What is to be done with a piece.
pub(super) enum Do {
    /// The card has it.
    Nothing,
    /// It is to be written, and [`Unchanged::wrote`] is to hear of it.
    Write(Written),
    /// It is to be written.
    Just,
}

pub(super) struct Written {
    at: u64,
    len: u64,
    mark: Option<Mark>,
    /// It had a mark, and is new.
    new: bool,
}

#[derive(Default)]
pub(crate) struct Unchanged {
    shards: [Mutex<Shard>; SHARDS],
    /// Bytes that stayed at home, and those that were looked at.
    saved: AtomicU64,
    looked: AtomicU64,
}

impl Unchanged {
    fn shard(&self, granule: u64) -> MutexGuard<'_, Shard> {
        self.shards[granule as usize % SHARDS].lock().unwrap_or_else(|e| e.into_inner())
    }

    /// What to do with `len` bytes for the title's address `at`, all in one 64 KiB, into which `written` writes went until now.
    ///
    /// # Safety
    /// `from` is readable for `len` bytes, which nobody changes meanwhile.
    pub(super) unsafe fn look(&self, at: u64, len: u64, from: *const u8, written: u32) -> Do {
        if len < LEAST {
            return Do::Just;
        }
        let granule = at / GRANULE;
        let before = {
            let mut shard = self.shard(granule);
            if shard.by_card.contains(&granule) {
                return Do::Just;
            }
            match shard.pieces.get_mut(&granule).filter(|p| (p.at, p.len) == (at, len)) {
                // (Seen for the first time: whether it comes again is to be seen.)
                None => return Do::Write(Written { at, len, mark: None, new: false }),
                Some(p) if p.rest != 0 => {
                    p.rest -= 1;
                    return Do::Write(Written { at, len, mark: None, new: false });
                }
                Some(p) => p.mark.map(|mark| (mark, p.written)),
            }
        };
        // SAFETY: the caller's.
        let mark = mark_of(unsafe { std::slice::from_raw_parts(from, len as usize) });
        self.looked.fetch_add(len, Relaxed);
        if before == Some((mark, written)) {
            let mut shard = self.shard(granule);
            // (The card may have been given it in between.)
            if shard.by_card.contains(&granule) {
                return Do::Just;
            }
            if let Some(p) = shard.pieces.get_mut(&granule) {
                p.new = 0;
            }
            self.saved.fetch_add(len, Relaxed);
            return Do::Nothing;
        }
        Do::Write(Written { at, len, mark: Some(mark), new: before.is_some() })
    }

    /// A piece was written, by the write into its 64 KiB that has this number.
    pub(super) fn wrote(&self, w: Written, written: u32) {
        let granule = w.at / GRANULE;
        let mut shard = self.shard(granule);
        if shard.by_card.contains(&granule) {
            return;
        }
        if shard.pieces.len() >= MOST && !shard.pieces.contains_key(&granule) {
            shard.pieces.clear();
        }
        let same = shard.pieces.get(&granule).filter(|p| (p.at, p.len) == (w.at, w.len)).map(|p| (p.new, p.rest));
        let (mut new, mut rest) = same.unwrap_or((0, 0));
        if w.new {
            new = (new + 1).min(RESTS);
            rest = (1 << new) - 1;
        }
        shard.pieces.insert(granule, Piece { at: w.at, len: w.len, mark: w.mark, written, new, rest });
    }

    /// The card writes into these bytes, now or at any time: what it finds there need not be what the processor wrote last.
    pub(crate) fn by_card(&self, address: u64, len: u64) {
        if len == 0 {
            return;
        }
        for granule in address / GRANULE..=(address + len - 1) / GRANULE {
            let mut shard = self.shard(granule);
            if shard.by_card.insert(granule) {
                shard.pieces.remove(&granule);
            }
        }
    }

    pub(crate) fn line(&self) -> String {
        format!("; {} MiB of them stayed at home because nothing was new ({} MiB looked at)", self.saved.load(Relaxed) >> 20, self.looked.load(Relaxed) >> 20)
    }
}

/// A mark of some bytes. Each step keeps different values apart, so that one word that is another always gives another mark in its lane.
fn mark_of(bytes: &[u8]) -> Mark {
    const BY: u64 = 0x9e37_79b9_7f4a_7c15;
    const AND: u64 = 0xd6e8_feb8_6659_fd93;
    let step = |lane: u64, word: u64| (lane ^ word).wrapping_mul(BY).rotate_left(29);
    let mut lanes: [u64; 8] = std::array::from_fn(|i| (i as u64 + 1).wrapping_mul(AND));
    let mut blocks = bytes.chunks_exact(64);
    for block in &mut blocks {
        for (lane, word) in lanes.iter_mut().zip(block.chunks_exact(8)) {
            *lane = step(*lane, u64::from_le_bytes(word.try_into().unwrap_or_default()));
        }
    }
    let mut last = [0u8; 64];
    last[..blocks.remainder().len()].copy_from_slice(blocks.remainder());
    for (lane, word) in lanes.iter_mut().zip(last.chunks_exact(8)) {
        *lane = step(*lane, u64::from_le_bytes(word.try_into().unwrap_or_default()));
    }
    let end = |by: u64| {
        lanes.iter().fold(bytes.len() as u64, |all, lane| {
            let all = (all ^ lane ^ (lane >> 32)).wrapping_mul(by);
            all ^ (all >> 31)
        })
    };
    [end(BY), end(AND)]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A write as the space does it. Whether the bytes went to the card.
    fn write(u: &Unchanged, count: &mut u32, at: u64, bytes: &[u8]) -> bool {
        // SAFETY: the test's own bytes.
        match unsafe { u.look(at, bytes.len() as u64, bytes.as_ptr(), *count) } {
            Do::Nothing => return false,
            Do::Just => *count += 1,
            Do::Write(w) => {
                *count += 1;
                u.wrote(w, *count);
            }
        }
        true
    }

    #[test]
    fn only_what_is_the_same_stays_at_home() {
        let (u, mut n) = (Unchanged::default(), 0);
        let at = 5 * GRANULE + 256;
        let mut bytes: Vec<u8> = (0..10_000u32).map(|i| (i * 7 % 251) as u8).collect();
        // Seen, marked, and then it stays.
        assert_eq!([0; 4].map(|_| write(&u, &mut n, at, &bytes)), [true, true, false, false]);
        // One bit at any place is seen, in the last bytes too.
        for place in [0, 4097, 9_999] {
            bytes[place] ^= 1;
            assert!(write(&u, &mut n, at, &bytes), "{place}");
            while write(&u, &mut n, at, &bytes) {}
        }
        // Somebody else wrote there.
        n += 1;
        assert!(write(&u, &mut n, at, &bytes));
        // Another piece in the same 64 KiB takes the place; a small one is simply written.
        while write(&u, &mut n, at, &bytes) {}
        assert!(write(&u, &mut n, at, &bytes[..8192]) && write(&u, &mut n, at, &bytes));
        assert!([0; 5].map(|_| write(&u, &mut n, at + GRANULE, &bytes[..100])).into_iter().all(|went| went));
        // The card writes there.
        while write(&u, &mut n, at, &bytes) {}
        u.by_card(at + 9_000, 4);
        assert!([0; 5].map(|_| write(&u, &mut n, at, &bytes)).into_iter().all(|went| went));
    }

    #[test]
    fn what_is_always_new_is_seldom_looked_at() {
        let (u, mut n) = (Unchanged::default(), 0);
        let mut bytes = vec![0u8; 8192];
        for i in 0..1000u32 {
            bytes[..4].copy_from_slice(&i.to_le_bytes());
            assert!(write(&u, &mut n, GRANULE, &bytes), "{i}");
        }
        assert!(u.looked.load(Relaxed) / 8192 < 150, "{}", u.looked.load(Relaxed) / 8192);
        // And when it is the same from now on, it stays soon.
        assert!((0..20).any(|_| !write(&u, &mut n, GRANULE, &bytes)));
    }

    #[test]
    fn marks_tell_lengths_and_places_apart() {
        let all = [vec![0u8; 64], vec![0u8; 65], vec![0u8; 128], (0..128).map(|i| u8::from(i == 0)).collect(), (0..128).map(|i| u8::from(i == 64)).collect(), (0..128).map(|i| u8::from(i == 8)).collect()];
        let marks: HashSet<Mark> = all.iter().map(|b| mark_of(b)).collect();
        assert_eq!(marks.len(), all.len());
    }
}
