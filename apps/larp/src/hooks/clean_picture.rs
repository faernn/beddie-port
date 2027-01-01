//! What the title lays over the whole picture, left out where the title works
//! out how much of it a frame has (`LARP_BEDDIE_CLEAN_PICTURE=1`): darker
//! corners and edges, the texture over the picture, flares in the lens, the
//! blur of what is out of focus.
//!
//! No shader changes, so none has to be made again. And every program of a
//! frame gets the same numbers: with the darker edges taken out of the last
//! program alone, the one that adapts the brightness of parts of the picture
//! still reckoned with them, and square blocks showed. So the edges go this
//! way too when the player turned off that row by itself.
//!
//! A row of the player's own (the file or its variable) goes before the mode.
//! The places are those of game build 1.0.2.1, each compared before it is used.

use larp_game::settings::ScreenEffect;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering::*};

pub(super) fn asked() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("LARP_BEDDIE_CLEAN_PICTURE").is_ok_and(|v| v.trim() == "1"))
}

fn keeps(said: Option<bool>, mode: bool) -> bool {
    said.unwrap_or(!mode)
}

/// Whether this run keeps an effect: the player's own row, else the mode.
pub(super) fn kept(effect: ScreenEffect) -> bool {
    keeps(larp_hle::settings::screen_effect_said(effect), asked())
}

static BASE: AtomicUsize = AtomicUsize::new(0);
static EDGES: AtomicUsize = AtomicUsize::new(0);
static CORNERS: AtomicUsize = AtomicUsize::new(0);
static OVERLAY: AtomicUsize = AtomicUsize::new(0);
static FRAME: AtomicUsize = AtomicUsize::new(0);

/// Forty numbers: the colours the picture is multiplied with from top to bottom
/// and from left to right, three each, and what is added to them by what the
/// picture shows. The rest says where one runs into the next.
type Shade = [f32; 40];

fn unshaded(shade: &mut Shade) {
    for colour in [0, 4, 8, 17, 21, 25] {
        shade[colour..colour + 3].fill(1.0);
    }
    for added in [14, 31] {
        shade[added..added + 3].fill(0.0);
    }
}

extern "system" fn edges(settings: usize, out: *mut Shade) {
    // SAFETY: the title's function with its caller's arguments, which fills all of `out`.
    unsafe {
        let title: extern "system" fn(usize, *mut Shade) = std::mem::transmute(EDGES.load(Acquire));
        title(settings, out);
        unshaded(&mut *out);
    }
}

/// The corners' sixteen numbers; at no amount the title's programs skip them.
const AMOUNT_OF_CORNERS: usize = 7;
/// The title asks for two kinds. This one is always there; the other is a tool's.
const USUAL_CORNERS: usize = 0x765_9A80;

extern "system" fn corners(which: usize, out: *mut [f32; 16], settings: usize) {
    // SAFETY: as in [`edges`].
    unsafe {
        let title: extern "system" fn(usize, *mut [f32; 16], usize) = std::mem::transmute(CORNERS.load(Acquire));
        title(which, out, settings);
        if which == BASE.load(Relaxed) + USUAL_CORNERS {
            (*out)[AMOUNT_OF_CORNERS] = 0.0;
        }
    }
}

/// The texture's eight numbers; again nothing is drawn at no amount.
const AMOUNT_OF_OVERLAY: usize = 3;

extern "system" fn overlay(this: usize, out: *mut [f32; 8], settings: usize) {
    // SAFETY: as in [`edges`].
    unsafe {
        let title: extern "system" fn(usize, *mut [f32; 8], usize) = std::mem::transmute(OVERLAY.load(Acquire));
        title(this, out, settings);
        (*out)[AMOUNT_OF_OVERLAY] = 0.0;
    }
}

/// The title's object for what is out of focus, and the word in it that says how it
/// works. 0: not at all, as where it could not be set up.
const FOCUS: usize = 0x9E2_4E70;
const FOCUS_WAY: usize = 0x1B8;

/// The title asks this (whether the air shimmers) before it draws anything of a frame.
extern "system" fn frame(settings: usize) -> u8 {
    // SAFETY: the title's own object or null, looked at where the title is not at it yet;
    // then the title's function with its caller's argument.
    unsafe {
        let object = ((BASE.load(Relaxed) + FOCUS) as *const usize).read();
        if object != 0 {
            let way = (object + FOCUS_WAY) as *mut u32;
            if way.read() != 0 {
                way.write(0);
            }
        }
        let title: extern "system" fn(usize) -> u8 = std::mem::transmute(FRAME.load(Acquire));
        title(settings)
    }
}

/// The title changes a frame by named sets of numbers. The one of its photo camera has no
/// flares in the lens. (Found by ZiZc3: VI-Patch, GPL-3.0-or-later.)
mod flares {
    pub(super) const SETS: usize = 0xAB4_68C0;
    pub(super) const WITHOUT: u32 = 0x17E9_AD94;
    pub(super) const FIND: (usize, [u8; 9]) = (0x49_4D20, [0x56, 0x85, 0xD2, 0x0F, 0x84, 0x81, 0, 0, 0]);
    pub(super) const APPLY: (usize, [u8; 6]) = (0x52A_9890, [0x56, 0x57, 0x48, 0x83, 0xEC, 0x38]);
    /// A call the title makes each frame as it goes through those sets, and where it goes.
    pub(super) const CALL: (usize, [u8; 5]) = (0x49_4DCB, [0xE8, 0xE0, 0, 0, 0]);
    pub(super) const CALLED: usize = 0x49_4EB0;
}

extern "system" fn without_flares(of: usize) {
    let base = BASE.load(Relaxed);
    // SAFETY: the title's functions, compared in [`install`], on the thread and at the point
    // where it calls such ones itself.
    unsafe {
        let called: extern "system" fn(usize) = std::mem::transmute(base + flares::CALLED);
        called(of);
        let find: extern "system" fn(usize, u32) -> usize = std::mem::transmute(base + flares::FIND.0);
        let set = find(base + flares::SETS, flares::WITHOUT);
        if set != 0 {
            let apply: extern "system" fn(usize, f32, i32) = std::mem::transmute(base + flares::APPLY.0);
            apply(set, 1.0, -1);
        }
    }
}

/// Call before the title runs.
pub fn install(hash: &str, base: usize) {
    let wanted = |effect| !kept(effect);
    let edge = wanted(ScreenEffect::DarkEdges);
    if !asked() && !edge {
        return;
    }
    if larp_game::identify(hash).is_none() {
        tracing::warn!("hook: the clean picture is not for this build");
        return;
    }
    BASE.store(base, Relaxed);
    let mut done = Vec::new();
    let mut say = |what: &'static str, result: Result<(), larp_loader::DetourError>| match result {
        Ok(()) => done.push(what),
        Err(e) => tracing::warn!("hook: clean picture: {what} stay as they are: {e}"),
    };
    // SAFETY: the image of the known build, mapped at `base`, with no title thread yet; every
    // entry is compared first and holds nothing relative to its place.
    unsafe {
        let before = |rva: usize, entry: &[u8], ours: *const (), title: &AtomicUsize| {
            larp_loader::detour(base + rva, entry, &[], ours as usize, title)
        };
        if edge {
            say("dark edges", before(0x25F_2A60, &[0x48, 0x81, 0xEC, 0xD8, 0, 0, 0], edges as *const (), &EDGES));
        }
        if asked() {
            if wanted(ScreenEffect::Vignette) {
                let entry = [0x56, 0x57, 0x53, 0x48, 0x81, 0xEC, 0xA0, 0, 0, 0];
                say("dark corners", before(0x67_E110, &entry, corners as *const (), &CORNERS));
            }
            if wanted(ScreenEffect::DepthOfField) {
                say("focus blur", before(0xAA_1290, &[0x56, 0x48, 0x83, 0xEC, 0x20], frame as *const (), &FRAME));
            }
            say("the overlay", before(0x1FB_4190, &[0x56, 0x57, 0x48, 0x83, 0xEC, 0x38], overlay as *const (), &OVERLAY));
            let is = |rva: usize, entry: &[u8]| std::slice::from_raw_parts((base + rva) as *const u8, entry.len()) == entry;
            if is(flares::FIND.0, &flares::FIND.1) && is(flares::APPLY.0, &flares::APPLY.1) {
                let (rva, call) = flares::CALL;
                say("lens flares", larp_loader::call_site(base + rva, &call, without_flares as *const () as usize));
            } else {
                tracing::warn!("hook: clean picture: lens flares stay as they are: other code");
            }
        }
    }
    tracing::info!("hook: clean picture, left out: {}", done.join(", "));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_players_own_row_goes_before_the_mode() {
        assert_eq!([keeps(None, false), keeps(None, true)], [true, false]);
        assert_eq!([keeps(Some(true), true), keeps(Some(false), false)], [true, false]);
    }

    #[test]
    fn without_shade_the_picture_is_multiplied_with_one() {
        let mut shade: Shade = std::array::from_fn(|i| i as f32 + 2.0);
        unshaded(&mut shade);
        let ones = (0..40).filter(|&i| shade[i] == 1.0).count();
        let noughts = (0..40).filter(|&i| shade[i] == 0.0).count();
        assert_eq!((ones, noughts), (18, 6));
        // Where the colours run into each other stays the title's.
        assert_eq!([shade[3], shade[12], shade[20], shade[39]], [5.0, 14.0, 22.0, 41.0]);
    }

    #[test]
    fn corners_and_overlay_end_at_no_amount() {
        extern "system" fn sixteen(_: usize, out: *mut [f32; 16], _: usize) {
            // SAFETY: this test's.
            unsafe { *out = [0.5; 16] };
        }
        extern "system" fn eight(_: usize, out: *mut [f32; 8], _: usize) {
            // SAFETY: this test's.
            unsafe { *out = [0.5; 8] };
        }
        CORNERS.store(sixteen as *const () as usize, Release);
        OVERLAY.store(eight as *const () as usize, Release);
        let (mut usual, mut other, mut laid) = ([1.0; 16], [1.0; 16], [1.0; 8]);
        corners(USUAL_CORNERS, &mut usual, 0);
        corners(1, &mut other, 0);
        overlay(0, &mut laid, 0);
        assert_eq!((usual[7], other[7], laid[3], usual[6], laid[2]), (0.0, 0.5, 0.0, 0.5, 0.5));
    }
}
