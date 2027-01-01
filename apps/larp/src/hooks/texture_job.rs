//! Lets the pool of streamed memory begin larger than the title's own on a
//! card with room (`larp_gpu::beddie::modes::pool`). The title tells its job
//! for textures how much of the pool is free, and the job keeps that as a
//! number of pages in 16 bits with a sign: more than 2 GiB free would turn
//! negative there and no texture would come. So it is told no more than that.

use std::sync::atomic::{AtomicUsize, Ordering::Acquire};

const AT: usize = 0x20C_F700;
const ENTRY: [u8; 9] = [0x56, 0x57, 0x48, 0x83, 0xEC, 0x28, 0x48, 0x89, 0xCF];
static TITLES: AtomicUsize = AtomicUsize::new(0);

extern "system" fn begin(free: u64, b: u64, c: u64, d: u64) -> usize {
    // SAFETY: the title's function this stands before, with its caller's arguments.
    let title: extern "system" fn(u64, u64, u64, u64) -> usize = unsafe { std::mem::transmute(TITLES.load(Acquire)) };
    title(larp_hle::pager::countable(free), b, c, d)
}

/// Only in the mode for large cards; call before the title runs.
pub(super) fn install(base: usize) {
    use larp_gpu::beddie::modes;
    if !modes::on_large(modes::POOL) {
        return;
    }
    // SAFETY: the image of the build checked by the caller, mapped at `base`, with no title
    // thread yet; the entry is compared and holds nothing relative to its place.
    match unsafe { larp_loader::detour(base + AT, &ENTRY, &[], begin as *const () as usize, &TITLES) } {
        Ok(()) => larp_hle::pager::allow_raise(),
        Err(e) => tracing::warn!("hook: the pool of streamed memory keeps the title's size: {e}"),
    }
}
