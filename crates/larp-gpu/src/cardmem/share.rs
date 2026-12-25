//! Beddie: the layer tells Windows how much of the card's memory it needs to
//! run (`IDXGIAdapter3::SetVideoMemoryReservation`). Windows counts that when
//! programs share the card, so the budget falls less while a browser or a
//! recorder takes memory too. LarpCity Neo saw it fall by 350 to 800 MB in
//! every run without one. On a 6 GB card that is a sixth of what there is,
//! and what no longer fits is read over the bus.
//!
//! Asked for: the layer's own target, at most what Windows offers. It changes
//! nothing the layer decides. Set again when the budget moves by 256 MB, and
//! never again after a refusal. `LARP_CARD_RESERVE=0` reserves nothing.
//!
//! After `cardmem/reserve.rs` of funkyraptorzz/funk-larp, from
//! larpcity/larpcity-neo (GPL-3.0).

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

/// Windows' budget when the reservation was last set; 0: never.
static SET_AT: AtomicU64 = AtomicU64::new(0);
/// Refusals in a row; the reservation is not asked again after five
/// (LarpCity's `LARP_VRAM_RESERVE` gives up on the fifth refusal; a single
/// transient refusal — a budget that moved while we asked — should not end
/// the reservation for the run).
static REFUSED: AtomicU64 = AtomicU64::new(0);
/// The most refusals in a row before the reservation is left alone.
const REFUSALS_MOST: u64 = 5;

fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| !std::env::var("LARP_CARD_RESERVE").is_ok_and(|v| matches!(v.trim(), "0" | "off" | "false")))
}

fn refused_out() -> bool {
    REFUSED.load(Relaxed) >= REFUSALS_MOST
}

fn moved(at_last: u64, budget: u64) -> bool {
    at_last == 0 || at_last.abs_diff(budget) >= 256 << 20
}

/// `free`: what may still be reserved. `ours`: what is reserved already. A
/// system that counts ours in `free` and one that does not are both served.
fn amount(target: u64, free: u64, ours: u64, budget: u64) -> u64 {
    target.min(free.max(ours)).min(budget)
}

/// The frame's look at the card's memory: Windows' budget and our target.
pub(super) fn looked(system: u64, target: u64) {
    if system == 0 || !moved(SET_AT.load(Relaxed), system) || refused_out() || !on() {
        return;
    }
    SET_AT.store(system, Relaxed);
    let Some(host) = crate::host::host() else { return };
    let Some([[budget, _, free, ours], _]) = host.video_memory_groups() else { return };
    let bytes = amount(target, free, ours, budget);
    if bytes == ours {
        return;
    }
    match host.reserve_video_memory(bytes) {
        Some(Ok(())) => {
            REFUSED.store(0, Relaxed);
            tracing::info!(
                mb = bytes >> 20,
                budget_mb = budget >> 20,
                "card memory: reserved with the system (LARP_CARD_RESERVE)"
            );
        }
        Some(Err(error)) => {
            let refused = REFUSED.fetch_add(1, Relaxed) + 1;
            if refused >= REFUSALS_MOST {
                tracing::warn!(%error, mb = bytes >> 20, refused, "card memory: the system refused the reservation five times; not asked again this run");
            } else {
                tracing::info!(%error, mb = bytes >> 20, refused, "card memory: the system refused the reservation; asked again when the budget moves");
            }
        }
        None => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MB: u64 = 1 << 20;

    #[test]
    fn no_more_is_reserved_than_the_system_offers() {
        assert_eq!(amount(4992 * MB, 2600 * MB, 0, 5152 * MB), 2600 * MB);
        assert_eq!(amount(2000 * MB, 2600 * MB, 0, 5152 * MB), 2000 * MB);
        // Ours already, counted in what is free or not: it is kept.
        assert_eq!(amount(4992 * MB, 0, 2600 * MB, 5152 * MB), 2600 * MB);
        assert_eq!(amount(4992 * MB, 9000 * MB, 0, 4800 * MB), 4800 * MB);
        assert_eq!(amount(4992 * MB, 0, 0, 5152 * MB), 0);
    }

    #[test]
    fn it_is_set_once_and_again_when_the_budget_moved() {
        assert!(moved(0, 5152 * MB));
        assert!(!moved(5152 * MB, 5000 * MB));
        assert!(moved(5152 * MB, 4800 * MB));
        assert!(moved(4800 * MB, 5152 * MB));
    }
}
