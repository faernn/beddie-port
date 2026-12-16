//! Beddie: the shading rates the game asks for.
//!
//! The title's lists have the console's shading rate call (slot 0x3e0, 0x3f0
//! on newer lists) and the layer drops it, so a pass the console shades once
//! per 2 x 2 pixels runs at full rate here. Whether the title uses it for
//! anything but 1 x 1 is not known: this counts what is asked and says it once
//! a minute, in every run.
//!
//! `LARP_GAME_VRS=1` hands the rates on to the card. Off unless asked: never
//! tried in the game, and the layer's own draws on a list run at the rate the
//! title left. Draws under a quad sample mask (fades between levels of detail)
//! stay at full rate, as the mask names single pixels.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};

use windows::Win32::Graphics::Direct3D12::*;

/// 1 x 1, 1 x 2, 2 x 1, 2 x 2 and everything else.
static ASKED: [AtomicU64; 5] = [const { AtomicU64::new(0) }; 5];

fn place(rate: u32) -> usize {
    match rate {
        0 => 0,
        1 => 1,
        4 => 2,
        5 => 3,
        _ => 4,
    }
}

/// The rate to draw at for the one asked: 4 x 2 and the like need a
/// capability not every card has, so they go in as 2 x 2, and a value that is
/// no rate as 1 x 1.
fn drawable(rate: u32) -> u32 {
    match rate {
        0 | 1 | 4 | 5 => rate,
        6 | 9 | 10 => 5,
        _ => 0,
    }
}

/// The title asked for `rate`; what its draws are to run at.
pub(crate) fn asked(rate: u32) -> u32 {
    ASKED[place(rate)].fetch_add(1, Ordering::Relaxed);
    drawable(rate)
}

/// Once a minute while the title asks.
pub(crate) fn say(now: u64) {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    if now < NEXT.load(Ordering::Relaxed) {
        return;
    }
    let [full, tall, wide, quarter, other] = [0, 1, 2, 3, 4].map(|i: usize| ASKED[i].load(Ordering::Relaxed));
    if full + tall + wide + quarter + other == 0 {
        return;
    }
    NEXT.store(now + 60_000, Ordering::Relaxed);
    tracing::info!(full, tall, wide, quarter, other, used = on(), "shading rates the game asked for (LARP_GAME_VRS)");
}

/// Whether the rates go to the card.
pub(crate) fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        if !std::env::var("LARP_GAME_VRS").is_ok_and(|v| matches!(v.trim(), "1" | "on" | "true")) {
            return false;
        }
        let Some(host) = crate::host::host() else { return false };
        let mut options = D3D12_FEATURE_DATA_D3D12_OPTIONS6::default();
        // SAFETY: writes `options` of the given size.
        let ok = unsafe {
            host.device
                .CheckFeatureSupport(
                    D3D12_FEATURE_D3D12_OPTIONS6,
                    (&raw mut options).cast(),
                    size_of_val(&options) as u32,
                )
                .is_ok()
        };
        let tier = options.VariableShadingRateTier.0;
        tracing::info!(tier, "shading rates of the game's go to the card (LARP_GAME_VRS)");
        ok && tier >= D3D12_VARIABLE_SHADING_RATE_TIER_1.0
    })
}

/// `rate` ([`drawable`]) for the draws that follow on an open list.
pub(crate) fn set(list: &ID3D12GraphicsCommandList7, rate: u32) {
    // SAFETY: an open list on a device with shading rates ([`on`]); without
    // combiners the rate stands alone, which the first tier allows too.
    unsafe { list.RSSetShadingRate(D3D12_SHADING_RATE(rate as i32), None) };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_rates_every_card_has_are_drawn_at() {
        for rate in 0..32 {
            assert!([0, 1, 4, 5].contains(&drawable(rate)));
            assert_eq!(drawable(drawable(rate)), drawable(rate));
        }
        assert_eq!([0, 1, 4, 5, 10].map(drawable), [0, 1, 4, 5, 5]);
        assert_eq!([2, 3, 7, u32::MAX].map(drawable), [0; 4]);
    }

    #[test]
    fn what_the_game_asks_is_counted_by_rate() {
        let before = ASKED[3].load(Ordering::Relaxed);
        assert_eq!(asked(5), 5);
        assert_eq!(ASKED[3].load(Ordering::Relaxed), before + 1);
        assert_eq!([0, 1, 4, 5, 6, 10].map(place), [0, 1, 2, 3, 4, 4]);
    }
}
