//! Beddie: what shaders write in the place of a depth texture, made only when it comes to that (`LARP_SMALL_DEPTH`).
//!
//! The card has no depth texture that shaders write. One the title says they may write has a second one beside it, a [`Pair`], which they write
//! instead; `layouts.rs` carries the texels there and back. The title says that of many textures and does it with few of them, and each second one is
//! as large as the first. On a small card it is therefore made when the engine says that shaders write the texture next, and not with the texture.
//!
//! While the card is short of memory, one nothing wrote for [`IDLE`] frames goes back. Between lists the texels lie in the depth texture itself, so
//! nothing is lost with it. If it is wanted again after that it stays for as long as its texture: who comes back once comes back again.
use std::sync::atomic::{AtomicBool, Ordering::*};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use windows::Win32::Graphics::Direct3D12::ID3D12Resource;
use windows::core::Interface;

/// Frames without a list that writes it (some 20 seconds at 30 a second).
pub(super) const IDLE: u64 = 600;
/// So long nobody asks again for one that could not be made.
const REFUSED: u64 = 30;

/// One texture for each plane of the depth texture.
pub(crate) struct Pair {
    planes: [Option<ID3D12Resource>; 2],
    pub(super) bytes: u64,
}

// SAFETY: D3D12 resources are free-threaded.
unsafe impl Send for Pair {}
// SAFETY: as above.
unsafe impl Sync for Pair {}

impl Pair {
    pub(super) fn new(planes: [Option<ID3D12Resource>; 2], bytes: u64) -> Pair {
        Pair { planes, bytes }
    }

    pub(crate) fn plane(&self, plane: u32) -> Option<&ID3D12Resource> {
        self.planes.get(plane as usize)?.as_ref()
    }

    /// Their pointers, 0 for a plane there is not. (They count for nobody: the pair has to outlive them.)
    pub(super) fn raw(&self) -> [usize; 2] {
        self.planes.each_ref().map(|p| p.as_ref().map_or(0, |p| p.as_raw() as usize))
    }
}

struct Held {
    pair: Option<Arc<Pair>>,
    /// The last frame somebody was about to write it, and the one in which it could not be made.
    used: u64,
    refused: Option<u64>,
    /// It is not given back.
    stays: bool,
    /// It was given back before.
    went: bool,
}

/// Where a depth texture keeps its [`Pair`], if there is one now.
pub(crate) struct Place {
    held: Mutex<Held>,
    /// Every view knows of the one that is there.
    told: AtomicBool,
}

/// What came of asking for one.
pub(super) enum Asked {
    Here(Arc<Pair>),
    /// It is there, but views may not show it yet: whoever got this has to tell them ([`Place::told`]).
    New { pair: Arc<Pair>, made: bool },
    Refused(Option<String>),
}

impl Place {
    /// One that comes with its texture and stays.
    pub(super) fn with(pair: Pair) -> Place {
        let held = Held { pair: Some(Arc::new(pair)), used: 0, refused: None, stays: true, went: false };
        Place { held: Mutex::new(held), told: AtomicBool::new(true) }
    }

    pub(super) fn empty() -> Place {
        Place { held: Mutex::new(Held { pair: None, used: 0, refused: None, stays: false, went: false }), told: AtomicBool::new(false) }
    }

    fn held(&self) -> MutexGuard<'_, Held> {
        self.held.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn get(&self) -> Option<Arc<Pair>> {
        self.held().pair.clone()
    }

    pub(super) fn bytes(&self) -> u64 {
        self.held().pair.as_ref().map_or(0, |p| p.bytes)
    }

    /// A list of frame `now` writes it. (Under the lock: two lists want the same one, and it does not go while one of them asks.)
    pub(super) fn wanted(&self, now: u64, make: impl FnOnce() -> Result<Pair, String>) -> Asked {
        let mut held = self.held();
        held.used = held.used.max(now);
        if let Some(pair) = held.pair.clone() {
            return if self.told.load(Acquire) { Asked::Here(pair) } else { Asked::New { pair, made: false } };
        }
        if held.refused.is_some_and(|at| now < at + REFUSED) {
            return Asked::Refused(None);
        }
        match make() {
            Ok(pair) => {
                let pair = Arc::new(pair);
                self.told.store(false, Release);
                (held.stays, held.refused, held.pair) = (held.went, None, Some(pair.clone()));
                Asked::New { pair, made: true }
            }
            Err(why) => {
                held.refused = Some(now);
                Asked::Refused(Some(why))
            }
        }
    }

    pub(super) fn told(&self) {
        self.told.store(true, Release);
    }

    /// Takes it out if nothing wrote it for long enough. It has to stay alive until the last list that was sent is through.
    pub(super) fn idle(&self, now: u64) -> Option<Arc<Pair>> {
        let mut held = self.held();
        if held.stays || held.used + IDLE > now {
            return None;
        }
        let pair = held.pair.take()?;
        held.went = true;
        Some(pair)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn some() -> Result<Pair, String> {
        Ok(Pair::new([None, None], 7))
    }

    #[test]
    fn it_is_made_once_and_everybody_waits_until_the_views_know() {
        let place = Place::empty();
        assert!(place.get().is_none() && place.bytes() == 0);
        assert!(matches!(place.wanted(1, some), Asked::New { made: true, .. }));
        assert!(matches!(place.wanted(1, || panic!("there is one")), Asked::New { made: false, .. }), "the views do not know yet");
        place.told();
        assert!(matches!(place.wanted(2, || panic!("there is one")), Asked::Here(_)));
        assert_eq!(place.bytes(), 7);
    }

    #[test]
    fn it_goes_once_when_nothing_writes_it_and_then_stays() {
        let place = Place::empty();
        assert!(place.idle(10_000).is_none(), "there is none");
        let _ = place.wanted(100, some);
        assert!(place.idle(100 + IDLE - 1).is_none());
        let _ = place.wanted(150, some);
        assert!(place.idle(100 + IDLE).is_none(), "it was written since");
        assert!(place.idle(150 + IDLE).is_some() && place.get().is_none());
        assert!(matches!(place.wanted(5000, some), Asked::New { made: true, .. }));
        assert!(place.idle(1_000_000).is_none());
        assert!(Place::with(some().unwrap()).idle(1_000_000).is_none(), "one that came with its texture");
    }

    #[test]
    fn one_that_was_refused_is_asked_for_again_later() {
        let place = Place::empty();
        assert!(matches!(place.wanted(5, || Err("no".into())), Asked::Refused(Some(_))));
        assert!(matches!(place.wanted(5 + REFUSED - 1, || panic!("too soon")), Asked::Refused(None)));
        assert!(matches!(place.wanted(5 + REFUSED, some), Asked::New { made: true, .. }));
    }
}
