//! Streams that were unpacked a short time ago, once more: turning the camera often asks for the same ones again (docs/PC_SYSTEM.md, "Files"). The
//! rules are those of Tequila's `crates/larp-hle/src/modules/dstorage/inflate_cache.rs`, which has them from VODKA v0.7.7 (GPL-3.0-or-later):
//! sixteen parts, each with its own lock; what was asked for a second time is let go one round later than what was not; and all of it goes when the PC
//! has no memory for a read. `LARP_INFLATE_CACHE_MB`: how much there is of it (0: none; not said: by the PC's memory).
//!
//! Beddie: with `LARP_SMALL_CARD=1` (`LARP_SMALL_RAM`) it grows by up to 1 GiB into memory of the PC's nobody uses, and gives that back as soon as
//! others want it ([`more`]). By up to 2 GiB with `LARP_LARGE_CARD=1` on a PC with 28 GiB or more: a larger pool of textures asks for more of them.
use std::collections::hash_map::Entry;
use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};

use super::store::Key as Asked;

const PARTS: usize = 16;
const ENTRIES: usize = 4096;
/// Larger ones are not kept, and smaller ones are quicker unpacked than looked for.
const MOST: usize = 4 << 20;
const LEAST: usize = 4096;

/// Which one it is: the place in a file, or the packed bytes themselves by their sum, for others may lie there the next time; and its size.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) enum Key {
    File(Asked),
    Memory([u8; 32], u32),
}

impl Key {
    pub(super) fn of_memory(packed: &[u8], bytes: u32) -> Key {
        Key::Memory(*blake3::hash(packed).as_bytes(), bytes)
    }
}

#[derive(Default)]
struct Part {
    bytes: usize,
    order: VecDeque<Key>,
    /// What there is, and whether it was asked for since it was looked at last.
    kept: HashMap<Key, (Arc<Vec<u8>>, bool)>,
}

impl Part {
    fn get(&mut self, key: &Key) -> Option<Arc<Vec<u8>>> {
        let (bytes, again) = self.kept.get_mut(key)?;
        *again = true;
        Some(bytes.clone())
    }

    /// Those that have to go for it, for the caller to free without the lock.
    fn put(&mut self, key: Key, bytes: Arc<Vec<u8>>, most: usize) -> Vec<Arc<Vec<u8>>> {
        let (mut gone, n) = (Vec::new(), bytes.len());
        let Entry::Vacant(place) = self.kept.entry(key) else { return gone };
        place.insert((bytes, false));
        self.make_room(n, most, &mut gone);
        self.order.push_back(key);
        self.bytes += n;
        gone
    }

    /// Until there is room for `n` more bytes of `most`.
    fn make_room(&mut self, n: usize, most: usize, gone: &mut Vec<Arc<Vec<u8>>>) {
        while self.bytes + n > most || self.order.len() >= ENTRIES {
            let Some(old) = self.order.pop_front() else { break };
            let Entry::Occupied(mut entry) = self.kept.entry(old) else { continue };
            if std::mem::take(&mut entry.get_mut().1) {
                self.order.push_back(old);
                continue;
            }
            let (old, _) = entry.remove();
            self.bytes -= old.len();
            gone.push(old);
        }
    }
}

pub(super) struct Warm {
    parts: [Mutex<Part>; PARTS],
    /// Bytes a part may have in any case.
    least: usize,
    /// Bytes a part may have now.
    most: AtomicUsize,
    /// It may have more than the least, and when that was looked at last (seconds since `began`).
    grows: bool,
    /// By so much at the most.
    beyond: u64,
    began: Instant,
    looked: AtomicU64,
    hits: AtomicU64,
}

fn lock(part: &Mutex<Part>) -> std::sync::MutexGuard<'_, Part> {
    part.lock().unwrap_or_else(|e| e.into_inner())
}

/// MiB by how many GiB of memory the PC has.
fn mib(gib: Option<u64>) -> usize {
    match gib {
        Some(48..) => 768,
        Some(24..) => 256,
        Some(15..) => 192,
        _ => 0,
    }
}

/// Bytes beyond the least for a PC with so many free bytes, of which `now` are in use already. (What Windows calls free holds what it keeps of files,
/// which is of use too: so half of what is there beyond [`ALONE`], and nothing new for less than a step.)
fn more(free: u64, now: usize, most: u64) -> usize {
    let there = (free + now as u64).saturating_sub(ALONE) / 2;
    (there.min(most) / STEP * STEP) as usize
}

/// So much stays free for everybody else. ([`super::trim`] begins at 3 GiB.)
const ALONE: u64 = 4 << 30;
const MORE: u64 = 1 << 30;
const MORE_BESIDE_A_LARGE_CARD: u64 = 2 << 30;
/// (Windows says some less than the 32 GB there are.)
const MUCH: u64 = 28;

fn most_more(gib: Option<u64>, large: bool) -> u64 {
    if large && gib >= Some(MUCH) { MORE_BESIDE_A_LARGE_CARD } else { MORE }
}

const STEP: u64 = 64 << 20;

fn free() -> Option<u64> {
    let mut all = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    // SAFETY: a place of the right size.
    (unsafe { GlobalMemoryStatusEx(&mut all) } != 0).then_some(all.ullAvailPhys)
}

fn gib() -> Option<u64> {
    let mut all = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    // SAFETY: a place of the right size.
    (unsafe { GlobalMemoryStatusEx(&mut all) } != 0).then_some(all.ullTotalPhys >> 30)
}

impl Warm {
    /// As the player says, else by the PC's memory.
    pub(super) fn asked() -> Warm {
        let said = std::env::var("LARP_INFLATE_CACHE_MB").ok().and_then(|v| v.trim().parse::<usize>().ok());
        let mib = said.unwrap_or_else(|| mib(gib())).min(2048);
        let grows = said.is_none() && mib != 0 && crate::render::small_card::uses_free_memory();
        let beyond = most_more(gib(), crate::render::small_card::large(crate::render::card_memory()));
        let more = if grows { format!(", up to {} more while the PC has memory to spare", beyond >> 20) } else { String::new() };
        tracing::info!("files: {mib} MiB for streams unpacked a short time ago{more}");
        Warm { grows, beyond, ..Warm::new(mib << 20) }
    }

    fn new(bytes: usize) -> Warm {
        let (least, most) = (bytes / PARTS, AtomicUsize::new(bytes / PARTS));
        Warm { parts: Default::default(), least, most, grows: false, beyond: MORE, began: Instant::now(), looked: AtomicU64::new(0), hits: AtomicU64::new(0) }
    }

    /// Once a second: as much as the PC can spare. What is too much then goes at once.
    fn look(&self) {
        let now = self.began.elapsed().as_secs();
        let before = self.looked.load(Relaxed);
        if !self.grows || now <= before || self.looked.compare_exchange(before, now, Relaxed, Relaxed).is_err() {
            return;
        }
        let bytes: usize = self.parts.iter().map(|part| lock(part).bytes).sum();
        let beyond = free().map_or(0, |free| more(free, bytes.saturating_sub(self.least * PARTS), self.beyond));
        self.may_have(self.least + beyond / PARTS);
    }

    fn may_have(&self, most: usize) {
        if self.most.swap(most, Relaxed) <= most {
            return;
        }
        for part in &self.parts {
            let mut gone = Vec::new();
            lock(part).make_room(0, most, &mut gone);
            drop(gone);
        }
    }

    /// Whether one so large is kept.
    pub(super) fn takes(&self, bytes: usize) -> bool {
        (LEAST..=MOST.min(self.least)).contains(&bytes)
    }

    fn part(&self, key: &Key) -> &Mutex<Part> {
        let mut hasher = std::hash::DefaultHasher::new();
        std::hash::Hash::hash(key, &mut hasher);
        &self.parts[(std::hash::Hasher::finish(&hasher) >> 60) as usize]
    }

    /// Puts it into `out`, and says how many bytes it has.
    pub(super) fn get(&self, key: &Key, out: &mut [u8]) -> Option<usize> {
        self.look();
        let bytes = lock(self.part(key)).get(key)?;
        out.get_mut(..bytes.len())?.copy_from_slice(&bytes);
        self.hits.fetch_add(1, Relaxed);
        Some(bytes.len())
    }

    /// Whether it is there.
    pub(super) fn has(&self, key: &Key) -> bool {
        lock(self.part(key)).kept.contains_key(key)
    }

    /// Room for one that is to be [`put`][Self::put] there; none: there is no memory for it.
    pub(super) fn room(bytes: usize) -> Option<Vec<u8>> {
        let mut room = Vec::new();
        room.try_reserve_exact(bytes).ok()?;
        room.resize(bytes, 0);
        Some(room)
    }

    pub(super) fn put(&self, key: Key, bytes: Vec<u8>) {
        self.look();
        if self.takes(bytes.len()) {
            let gone = lock(self.part(&key)).put(key, Arc::new(bytes), self.most.load(Relaxed));
            drop(gone);
        }
    }

    /// The PC is short of memory: all of it goes. (What is being copied just now stays until that is done.)
    pub(super) fn let_go(&self) {
        for part in &self.parts {
            let gone = std::mem::take(&mut *lock(part));
            drop(gone);
        }
    }

    /// How often one was there, and how many bytes there are.
    pub(super) fn line(&self) -> String {
        let bytes: usize = self.parts.iter().map(|part| lock(part).bytes).sum();
        format!("{} streams unpacked before ({} MiB of them, {} at the most)", self.hits.load(Relaxed), bytes >> 20, (self.most.load(Relaxed) * PARTS) >> 20)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(i: u32) -> Key {
        Key::of_memory(&i.to_le_bytes(), 5000)
    }

    #[test]
    fn as_much_as_the_pc_has_room_for() {
        assert_eq!([None, Some(8), Some(15), Some(23), Some(31), Some(47), Some(63)].map(mib), [0, 0, 192, 192, 256, 256, 768]);
        assert!(!Warm::new(0).takes(LEAST), "switched off");
        let warm = Warm::new(PARTS << 20);
        assert!(warm.takes(1 << 20) && !warm.takes((1 << 20) + 1) && !warm.takes(LEAST - 1));
        assert!(!Warm::new(2 << 30).takes(MOST + 1));
    }

    #[test]
    fn what_was_put_there_comes_back_until_it_goes() {
        let warm = Warm::new(PARTS << 20);
        let (bytes, mut out) = (vec![7u8; 5000], vec![0u8; 6000]);
        assert_eq!(warm.get(&key(1), &mut out), None);
        warm.put(key(1), bytes.clone());
        assert_eq!(warm.get(&key(1), &mut out), Some(5000));
        assert!(out[..5000] == bytes[..] && out[5000..] == [0; 1000] && warm.has(&key(1)));
        assert_eq!(warm.get(&key(1), &mut out[..100]), None, "no room for it");
        assert_ne!(Key::of_memory(&[1], 5000), Key::of_memory(&[1], 5001), "another size is another one");
        warm.let_go();
        assert!(!warm.has(&key(1)));
    }

    #[test]
    fn it_grows_into_memory_nobody_uses() {
        const GIB: u64 = 1 << 30;
        let mib = |free: u64, now: usize| more(free, now << 20, MORE) >> 20;
        assert_eq!([most_more(Some(31), true), most_more(Some(15), true), most_more(Some(31), false), most_more(None, true)], [2 << 30, MORE, MORE, MORE]);
        assert_eq!([0, 2 * GIB, 4 * GIB, 4 * GIB + (100 << 20)].map(|free| mib(free, 0)), [0; 4]);
        assert_eq!([5 * GIB, 6 * GIB, 30 * GIB].map(|free| mib(free, 0)), [512, 1024, 1024]);
        // What it took itself does not count against it, and others' use does.
        assert_eq!([mib(5 * GIB - (512 << 20), 512), mib(3 * GIB, 1024)], [512, 0]);
    }

    #[test]
    fn what_is_too_much_goes_at_once() {
        let warm = Warm::new(PARTS << 20);
        warm.may_have(4 << 20);
        (0..64).for_each(|i| warm.put(key(i), vec![0; 1 << 20]));
        let has = || warm.parts.iter().map(|part| lock(part).bytes).max().unwrap();
        assert!(has() > 1 << 20 && has() <= 4 << 20);
        warm.may_have(1 << 20);
        assert!(has() <= 1 << 20);
    }

    /// What is asked for again and again outlasts what comes by once.
    #[test]
    fn those_asked_for_twice_stay_longer() {
        let mut part = Part::default();
        let of = |n: usize| -> Arc<Vec<u8>> { Arc::new(vec![0u8; n]) };
        for i in 0..4 {
            assert!(part.put(key(i), of(100), 400).is_empty());
        }
        assert!(part.put(key(3), of(100), 400).is_empty(), "it is there already");
        part.get(&key(0));
        assert_eq!(part.put(key(4), of(100), 400).len(), 1);
        assert!(part.kept.contains_key(&key(0)) && !part.kept.contains_key(&key(1)) && part.bytes == 400);
        // One that takes the room of three.
        assert_eq!(part.put(key(5), of(300), 400).len(), 3);
        assert_eq!((part.bytes, part.order.len(), part.kept.len()), (400, 2, 2));
        // Many small ones: no more than so many.
        let mut part = Part::default();
        (0..ENTRIES as u32 + 10).for_each(|i| drop(part.put(key(i), of(1), 1 << 20)));
        assert_eq!((part.order.len(), part.kept.len(), part.bytes), (ENTRIES, ENTRIES, ENTRIES));
    }
}
