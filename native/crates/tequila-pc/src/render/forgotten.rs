//! Beddie: pictures the game forgot lie in the PC's memory while a small card is full (`LARP_SMALL_FORGOTTEN`).
//!
//! The title keeps most of what it ever drew into: the map, a scope, the lamps of a room one left long ago. Nobody writes those any more and as a rule
//! nobody reads them, but they have their place on the card, and on one of 6 GB the textures of the street lack it. So one nobody wrote for
//! [`OLD`] frames, and nobody was seen to read lately, is copied into the PC's memory, and its place on the card becomes free.
//!
//! Lists of several queues and threads are on their way at any time, so neither way may need an order between them:
//!
//! * **Away.** A thread of its own makes the other texture and has a queue of ours copy into it ([`Ways`]); the frame goes on. Once the card is through
//!   with that and still nobody wrote the texture ([`Use`]), objects and views show the other one. Both hold the same then, so it does not matter
//!   which one a list on its way reads. The old one waits as every texture given up does.
//! * **Back.** Whoever is about to write a texture asks for it first ([`super::textures::Textures::to_be_written`]). One that lies in the PC's memory is
//!   copied onto the card then, before anything is recorded that writes it; that one thread waits for the copy. It stays twice as long
//!   from then on. Nothing is ever drawn into memory of the PC's.
//!
//! Who reads what is looked at in one of [`SAMPLED`] frames: one that is read, as a lamp's shadows are that stand still, stays where it is.
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::Relaxed, Ordering::SeqCst};
use std::sync::{Arc, Mutex, MutexGuard};

use windows::Win32::Foundation::HANDLE;
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::{DXGI_FORMAT, DXGI_SAMPLE_DESC};
use windows::core::Interface;

use super::textures::Tex;
use crate::d3d::err;

const MIB: u64 = 1 << 20;
/// Nobody wrote it for so many frames: a minute at forty a second.
pub(super) const OLD: u32 = 2400;
/// One that came back stays longer each time, up to so many times [`OLD`].
const LONGEST: u32 = 16;
/// Whether there is something to do is looked at after so many frames.
pub(super) const LOOKS: u32 = 30;
/// Of so many frames one is looked at for who reads what; one that was read within so many frames stays.
const SAMPLED: u32 = 8;
const READ: u32 = 300;
/// So much goes at once, in so many textures; a larger one goes alone.
const AT_ONCE: u64 = 32 * MIB;
const FEW: usize = 12;
/// Smaller ones are not worth it.
const LEAST: u64 = MIB / 2;
/// So much of them lies in the PC's memory at the most.
const MOST: u64 = 1024 * MIB;
/// So much of the PC's memory stays free. While there is less than [`PLENTY`], no more than [`FEWER`] of them lie there.
const SPARE: u64 = 1024 * MIB;
const PLENTY: u64 = 2560 * MIB;
const FEWER: u64 = 512 * MIB;

/// Whether `more` bytes may go into the PC's memory, of which `left` are free, where `there` of them lie.
fn fits(there: u64, more: u64, left: u64) -> bool {
    left >= more + if there + more <= FEWER { SPARE } else { PLENTY }
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

/// When a texture was last written, as far as anybody was about to.
pub(super) struct Use {
    last: AtomicU32,
    /// It is being copied into the PC's memory, or was: who wants to write it looks what became of it. (Written in this order on one side, the frame
    /// first on the other, so one of the two sees the other.)
    leaves: AtomicBool,
    /// It stays so many times [`OLD`].
    stays: u32,
}

impl Use {
    pub(super) fn new(now: u32, stays: u32) -> Use {
        Use { last: AtomicU32::new(now), leaves: AtomicBool::new(false), stays: stays.clamp(1, LONGEST) }
    }

    /// Somebody is about to write it. `true`: it is on its way, or was.
    #[inline]
    pub(super) fn writes(&self, now: u32) -> bool {
        self.last.store(now, SeqCst);
        self.leaves.load(SeqCst)
    }

    #[cfg(test)]
    pub(super) fn writes_soon(&self) -> bool {
        self.leaves.load(SeqCst)
    }

    fn old(&self, now: u32) -> bool {
        now.saturating_sub(self.last.load(SeqCst)) >= OLD * self.stays
    }

    /// It is to go: its last frame, by which is known whether somebody wrote it since.
    fn goes(&self, now: u32) -> Option<u32> {
        self.leaves.store(true, SeqCst);
        let last = self.last.load(SeqCst);
        if now.saturating_sub(last) >= OLD * self.stays {
            return Some(last);
        }
        self.leaves.store(false, SeqCst);
        None
    }

    /// Whether nobody wrote it since. If somebody did, it stays.
    pub(super) fn went(&self, last: u32) -> bool {
        let same = self.last.load(SeqCst) == last;
        if !same {
            self.leaves.store(false, SeqCst);
        }
        same
    }

    pub(super) fn stays(&self) {
        self.leaves.store(false, SeqCst);
    }

    /// The same for the one on the card that takes the place of this one in the PC's memory. (Until every view shows that one, whoever wants to write
    /// it too waits for that: [`Self::stays`].)
    pub(super) fn back(&self, now: u32) -> Use {
        let all = Use::new(now, self.stays * 2);
        all.leaves.store(true, SeqCst);
        all
    }

    /// The same for the one in the PC's memory.
    fn away(&self) -> Use {
        Use { last: AtomicU32::new(self.last.load(SeqCst)), leaves: AtomicBool::new(false), stays: self.stays }
    }
}

/// A queue of our own with one list, for copies of whole textures.
struct Way {
    queue: ID3D12CommandQueue,
    allocator: ID3D12CommandAllocator,
    list: ID3D12GraphicsCommandList,
    fence: ID3D12Fence,
    sent: u64,
}

impl Way {
    fn new(device: &ID3D12Device, kind: D3D12_COMMAND_LIST_TYPE) -> Result<Way, String> {
        // SAFETY: plain creations.
        unsafe {
            let queue = device.CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC { Type: kind, ..Default::default() }).map_err(err("a queue for forgotten pictures"))?;
            let allocator: ID3D12CommandAllocator = device.CreateCommandAllocator(kind).map_err(err("memory for its list"))?;
            let list: ID3D12GraphicsCommandList = device.CreateCommandList(0, kind, &allocator, None).map_err(err("its list"))?;
            list.Close().map_err(err("its list, empty"))?;
            let fence = device.CreateFence(0, D3D12_FENCE_FLAG_NONE).map_err(err("its fence"))?;
            Ok(Way { queue, allocator, list, fence, sent: 0 })
        }
    }

    /// Copies each second one into the first, and comes back when that is done. (All lie at home, where every queue may read and copy.)
    fn copy(&mut self, all: &[(&ID3D12Resource, &ID3D12Resource)]) -> Result<(), String> {
        // SAFETY: objects of our own, and the card is through with what they were used for; textures of one shape each, which the caller has until then.
        unsafe {
            self.allocator.Reset().map_err(err("memory for a list of forgotten pictures"))?;
            self.list.Reset(&self.allocator, None).map_err(err("a list of forgotten pictures"))?;
            all.iter().for_each(|(to, from)| self.list.CopyResource(*to, *from));
            self.list.Close().map_err(err("the end of a list of forgotten pictures"))?;
            self.queue.ExecuteCommandLists(&[Some(self.list.cast().map_err(err("a list"))?)]);
            self.sent += 1;
            self.queue.Signal(&self.fence, self.sent).map_err(err("the word behind a list of forgotten pictures"))?;
            // (Without an event the call returns when it has come so far.)
            self.fence.SetEventOnCompletion(self.sent, HANDLE::default()).map_err(err("the wait for forgotten pictures"))
        }
    }
}

/// The queues of one direction. What is drawn into goes by one for copies, which runs beside the picture; depth is only copied by one for graphics.
#[derive(Default)]
struct Ways([Mutex<Option<Way>>; 2]);

impl Ways {
    fn copy(&self, device: &ID3D12Device, to: &Tex, from: &Tex) -> Result<(), String> {
        let depth = from.depth();
        let mut way = lock(&self.0[usize::from(depth)]);
        if way.is_none() {
            *way = Some(Way::new(device, if depth { D3D12_COMMAND_LIST_TYPE_DIRECT } else { D3D12_COMMAND_LIST_TYPE_COPY })?);
        }
        let done = way.as_mut().expect("just made").copy(&[(&to.resource, &from.resource)]);
        if done.is_err() {
            // (Nobody knows how far it is: the next one begins with a new one.)
            *way = None;
        }
        done
    }
}

/// A texture of the title's object that was copied into another.
pub(super) struct Moved {
    pub(super) object: usize,
    pub(super) old: Arc<Tex>,
    /// None: it did not come to that.
    pub(super) new: Result<Tex, String>,
    pub(super) last: u32,
}

#[derive(Default)]
struct Counts {
    went: [AtomicU64; 2],
    came: [AtomicU64; 2],
    /// Microseconds somebody waited for one to come back, in all and at the most.
    waited: [AtomicU64; 2],
    written: AtomicU64,
    failed: AtomicU64,
}

/// What goes on with them, beside the textures themselves.
pub(super) struct Forgotten {
    now: AtomicU32,
    /// By the numbers of textures (their low bits): the frame they were last seen to be read in, and one.
    read: Box<[AtomicU32]>,
    samples: AtomicBool,
    away: Arc<Ways>,
    back: Ways,
    /// A thread is at it; what it brought.
    busy: Arc<AtomicBool>,
    done: Arc<Mutex<Vec<Moved>>>,
    /// The bytes that lie in the PC's memory, and whether any do.
    bytes: AtomicU64,
    /// Whoever changes which texture an object has here.
    pub(super) one: Mutex<()>,
    /// Frames without another try after something failed.
    rests: AtomicU32,
    counts: Counts,
    #[cfg(test)]
    pub(super) asked: AtomicBool,
}

impl Forgotten {
    pub(super) fn new() -> Forgotten {
        Forgotten {
            now: AtomicU32::new(0),
            read: (0..1 << 16).map(|_| AtomicU32::new(0)).collect(),
            samples: AtomicBool::new(false),
            away: Arc::default(),
            back: Ways::default(),
            busy: Arc::default(),
            done: Arc::default(),
            bytes: AtomicU64::new(0),
            one: Mutex::default(),
            rests: AtomicU32::new(0),
            counts: Counts::default(),
            #[cfg(test)]
            asked: AtomicBool::new(false),
        }
    }

    pub(super) fn on(&self) -> bool {
        #[cfg(test)]
        if self.asked.load(Relaxed) {
            return true;
        }
        super::small_card::forgets()
    }

    pub(super) fn now(&self) -> u32 {
        self.now.load(Relaxed)
    }

    /// A frame ended; its number.
    pub(super) fn frame(&self) -> u32 {
        let now = self.now.fetch_add(1, Relaxed) + 1;
        self.samples.store(now.is_multiple_of(SAMPLED) && self.on(), Relaxed);
        now
    }

    /// Whether who reads what is looked at in this frame.
    #[inline]
    pub(super) fn samples(&self) -> bool {
        self.samples.load(Relaxed)
    }

    /// Texture `id` is read.
    #[inline]
    pub(super) fn reads(&self, id: u32) {
        self.read[id as usize % self.read.len()].store(self.now() + 1, Relaxed);
    }

    fn is_read(&self, id: u32, now: u32) -> bool {
        let last = self.read[id as usize % self.read.len()].load(Relaxed);
        last != 0 && now.saturating_sub(last - 1) < READ
    }

    /// Of these the ones that go next: the largest first.
    pub(super) fn choose(&self, all: Vec<(usize, Arc<Tex>)>, now: u32) -> Vec<(usize, Arc<Tex>)> {
        let may = |t: &Tex| {
            t.title.drawn() && t.title.samples == 1 && !t.beside && t.in_place.is_none() && t.pair().is_none() && t.bytes >= LEAST && t.used.old(now) && !self.is_read(t.id, now)
        };
        let mut these: Vec<_> = all.into_iter().filter(|(_, t)| may(t)).collect();
        these.sort_by_key(|(_, t)| (std::cmp::Reverse(t.bytes), t.id));
        let (mut bytes, room) = (0, MOST.saturating_sub(self.bytes.load(Relaxed)));
        these.retain(|(_, t)| {
            let fits = (bytes == 0 || bytes + t.bytes <= AT_ONCE) && bytes + t.bytes <= room;
            bytes += if fits { t.bytes } else { 0 };
            fits
        });
        these.truncate(FEW);
        these
    }

    /// Whether another lot may go now.
    pub(super) fn is_ready(&self, now: u32) -> bool {
        now.is_multiple_of(LOOKS) && now >= self.rests.load(Relaxed) && !self.busy.load(SeqCst) && self.bytes.load(Relaxed) < MOST
    }

    /// These are copied on a thread of its own. `next`: numbers for the new ones.
    pub(super) fn go(&self, device: &ID3D12Device10, these: Vec<(usize, Arc<Tex>)>, now: u32, next: &AtomicU32) {
        let bytes: u64 = these.iter().map(|(_, t)| t.bytes).sum();
        if bytes == 0 || !super::limit::ordinary_left().is_some_and(|left| fits(self.bytes.load(Relaxed), bytes, left)) {
            return;
        }
        let these: Vec<_> = these.into_iter().filter_map(|(object, t)| Some((object, t.used.goes(now)?, next.fetch_add(1, Relaxed), t))).collect();
        if these.is_empty() || self.busy.swap(true, SeqCst) {
            these.iter().for_each(|t| t.3.used.stays());
            return;
        }
        let (device, ways, done, busy) = (device.clone(), self.away.clone(), self.done.clone(), self.busy.clone());
        let olds: Vec<Arc<Tex>> = these.iter().map(|t| t.3.clone()).collect();
        let began = std::thread::Builder::new().name("forgotten pictures".into()).spawn(move || {
            for (object, last, id, old) in these {
                let new = beside(&device, &old, id).and_then(|new| ways.copy(&device, &new, &old).map(|()| new));
                lock(&done).push(Moved { object, old, new, last });
            }
            busy.store(false, SeqCst);
        });
        if let Err(e) = began {
            olds.iter().for_each(|t| t.used.stays());
            self.busy.store(false, SeqCst);
            self.failed(now, &format!("a thread for them: {e}"));
        }
    }

    /// Those that were copied since.
    pub(super) fn moved(&self) -> Vec<Moved> {
        std::mem::take(&mut *lock(&self.done))
    }

    pub(super) fn failed(&self, now: u32, why: &str) {
        self.rests.store(now.saturating_add(OLD), Relaxed);
        if self.counts.failed.fetch_add(1, Relaxed) < 8 {
            tracing::warn!(why, "PC renderer: a forgotten picture stays where it is");
        }
    }

    pub(super) fn was_written(&self) {
        self.counts.written.fetch_add(1, Relaxed);
    }

    /// One lies in the PC's memory from now on.
    pub(super) fn went(&self, bytes: u64) {
        self.bytes.fetch_add(bytes, Relaxed);
        self.counts.went[0].fetch_add(1, Relaxed);
        self.counts.went[1].fetch_add(bytes, Relaxed);
    }

    /// One of those is given up.
    pub(super) fn is_gone(&self, bytes: u64) {
        self.bytes.fetch_sub(bytes, Relaxed);
    }

    /// Copies one in the PC's memory into its new one on the card, and waits for that.
    pub(super) fn comes(&self, device: &ID3D12Device, to: &Tex, from: &Tex) -> Result<(), String> {
        self.back.copy(device, to, from)
    }

    pub(super) fn came(&self, bytes: u64, waited: std::time::Duration) {
        let c = &self.counts;
        c.came[0].fetch_add(1, Relaxed);
        c.came[1].fetch_add(bytes, Relaxed);
        let us = waited.as_micros() as u64;
        c.waited[0].fetch_add(us, Relaxed);
        c.waited[1].fetch_max(us, Relaxed);
    }

    pub(super) fn line(&self) -> String {
        if !self.on() {
            return String::new();
        }
        let n = |v: &AtomicU64| v.load(Relaxed);
        let c = &self.counts;
        format!(
            "; forgotten ones: {} MiB lie in the PC's memory ({} with {} MiB went there, {} with {} MiB came back, which took {:.1} ms in all and {:.1} at the most, {} were written on their way, {} failed)",
            n(&self.bytes) >> 20,
            n(&c.went[0]),
            n(&c.went[1]) >> 20,
            n(&c.came[0]),
            n(&c.came[1]) >> 20,
            n(&c.waited[0]) as f64 / 1e3,
            n(&c.waited[1]) as f64 / 1e3,
            n(&c.written),
            n(&c.failed)
        )
    }
}

/// One like `old` in the PC's memory, with nothing in it yet. Programs may read it and that is all: whoever writes it has it on the card first.
fn beside(device: &ID3D12Device10, old: &Tex, id: u32) -> Result<Tex, String> {
    let t = &old.title;
    let desc = D3D12_RESOURCE_DESC1 {
        Dimension: D3D12_RESOURCE_DIMENSION(t.dimension as i32),
        Width: t.width,
        Height: t.height,
        DepthOrArraySize: t.depth.max(1) as u16,
        MipLevels: t.mips as u16,
        Format: DXGI_FORMAT(old.format as i32),
        SampleDesc: DXGI_SAMPLE_DESC { Count: t.samples, Quality: 0 },
        Layout: D3D12_TEXTURE_LAYOUT_UNKNOWN,
        ..Default::default()
    };
    let casts: Vec<DXGI_FORMAT> = old.casts.iter().map(|&f| DXGI_FORMAT(f as i32)).collect();
    let mut made: Option<ID3D12Resource> = None;
    // SAFETY: a plain creation; the descriptions and the list live for the call.
    unsafe {
        device.CreateCommittedResource3(
            &super::limit::ordinary(),
            D3D12_HEAP_FLAG_CREATE_NOT_ZEROED,
            &desc,
            D3D12_BARRIER_LAYOUT_COMMON,
            None,
            None,
            if casts.is_empty() { None } else { Some(&casts) },
            &mut made,
        )
    }
    .map_err(|e| format!("{t:?} in the PC's memory: {e}"))?;
    Ok(Tex {
        resource: made.ok_or_else(|| format!("{t:?} in the PC's memory: nothing came back"))?,
        id,
        title: *t,
        format: old.format,
        casts: old.casts.clone(),
        flags: old.flags,
        planes: old.planes,
        place: old.place.as_ref().map(|_| super::written_depth::Place::empty()),
        bytes: old.bytes,
        in_place: None,
        laid: old.laid,
        used: old.used.away(),
        beside: true,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn who_writes_first_keeps_it_on_the_card() {
        let u = Use::new(10, 1);
        assert!(!u.old(OLD + 9) && u.goes(OLD + 9).is_none() && !u.writes(10), "it is not old yet, and nothing came of it");
        assert!(u.old(OLD + 10));
        let last = u.goes(OLD + 10).expect("it goes");
        assert!(u.went(last));
        assert!(u.writes(OLD + 11), "who writes it now has to look");
        assert!(!u.went(last) && !u.writes(OLD + 12), "so it stays, and is as any other");
    }

    #[test]
    fn the_pc_keeps_memory_for_itself() {
        let may = |[there, more, left]: [u64; 3]| fits(there * MIB, more * MIB, left * MIB);
        assert_eq!([[0, 32, 1055], [0, 32, 1056], [480, 32, 1056], [500, 32, 1500], [500, 32, 2592]].map(may), [false, true, true, false, true]);
    }

    #[test]
    fn what_came_back_stays_longer_each_time() {
        let mut u = Use::new(0, 1);
        let mut stays = Vec::new();
        for _ in 0..6 {
            stays.push(u.stays);
            u = u.away().back(0);
            assert!(u.writes(1), "the views come first");
        }
        assert_eq!(stays, [1, 2, 4, 8, 16, 16]);
    }
}
