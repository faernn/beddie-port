//! The launcher's two modes, for cards of 6 and 8 GB and for those of 12 GB
//! and more, as the classic engine takes them: what they change is off
//! without them, and each part keeps a variable of its own that goes first.

const MIB: u64 = 1 << 20;
const GIB: u64 = 1 << 30;

pub const SMALL: &str = "LARP_SMALL_CARD";
pub const LARGE: &str = "LARP_LARGE_CARD";
/// The larger pool of streamed memory on a large card; `0` keeps the title's.
pub const POOL: &str = "LARP_BEDDIE_POOL";
/// Unpacked reads kept in memory of the PC's nobody uses; `0` turns it off.
pub const WARM: &str = "LARP_BEDDIE_WARM";

fn asked(name: &str) -> bool {
    std::env::var(name).is_ok_and(|v| v.trim() == "1")
}

pub fn small() -> bool {
    asked(SMALL)
}

pub fn large() -> bool {
    asked(LARGE)
}

/// Whether a part that serves both modes runs.
pub fn either(own: &str) -> bool {
    super::on(std::env::var(own).ok().as_deref(), (small() || large()).then_some("1"))
}

/// Whether a part that serves large cards alone runs.
pub fn on_large(own: &str) -> bool {
    super::on(std::env::var(own).ok().as_deref(), large().then_some("1"))
}

/// The pool of streamed memory to begin with in the place of the title's
/// `own`, or nothing. `card`: the card's memory; `ram`: the PC's, for the
/// pool lies there and only what is shown is on the card too; `addresses`:
/// what the title reserved for it.
pub fn pool(own: u64, card: u64, ram: u64, addresses: u64) -> Option<u64> {
    // (A card of 16 GB says 15.6 GiB, one of 20 GB 19.9; a PC of 32 GB 31.7.)
    if own == 0 || card < 14 * GIB || ram < 28 * GIB {
        return None;
    }
    let wanted = if card >= 39 * GIB / 2 { 14 * GIB } else { 9 * GIB };
    let size = wanted.min(card / 5 * 3).min(addresses / 4 * 3).min(own + ram / 8) & !0xFFFF;
    (size > own).then_some(size)
}

/// The most of free memory [`warm`] may take, on a PC with `ram` GiB.
pub fn warm_most(ram: u64, large: bool) -> u64 {
    if large && ram >= 28 { 2 * GIB } else { GIB }
}

/// How much unpacked data may stay beyond the usual, from `now` with `free`
/// bytes of the PC's memory unused: half of what is free above 3 GiB, in
/// steps, so that it does not go up and down with every look.
pub fn warm(now: u64, free: u64, most: u64) -> u64 {
    const LEAVE: u64 = 3 * GIB;
    const STEP: u64 = 128 * MIB;
    if free < LEAVE {
        // What is missing goes back at once.
        return now.saturating_sub((LEAVE - free).next_multiple_of(STEP));
    }
    let room = now + (free - LEAVE) / 2;
    (room / STEP * STEP).min(most).max(now.min(most))
}

/// Streaming aims for less than `first` only while the card holds more than
/// it may, and never for less than three quarters of that; then back up.
/// Nothing: this has no say, the target is at `first` or above.
pub fn give_way(stands: u64, first: u64, used: u64, budget: u64) -> Option<u64> {
    const STEP: u64 = 64 * MIB;
    const ROOM: u64 = 192 * MIB;
    let least = (first / 4 * 3) & !0xFFFF;
    if used > budget && stands <= first {
        return Some(stands.saturating_sub(STEP).max(least));
    }
    if stands >= first {
        return None;
    }
    Some(if budget.saturating_sub(used) >= ROOM { (stands + STEP).min(first) } else { stands })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_large_card_gets_a_larger_pool_if_the_pc_has_the_memory() {
        let own = 6236 * MIB;
        let at = |card: u64, ram: u64| pool(own, card, ram, 24 * GIB).map(|size| size / MIB);
        // 12 GB, and 16 GB of card beside 16 GB of RAM: the title's own.
        assert_eq!([at(12 * GIB, 64 * GIB), at(16 * GIB, 16 * GIB)], [None, None]);
        assert_eq!(at(16_048 * MIB, 32_000 * MIB), Some(9 * 1024));
        // 24 GB: as much more as an eighth of the PC's memory.
        assert_eq!(at(24 * GIB, 32 * GIB), Some(6236 + 4096));
        assert_eq!(at(24 * GIB, 64 * GIB), Some(14 * 1024));
        assert_eq!(pool(own, 24 * GIB, 64 * GIB, 8 * GIB), None);
        assert_eq!(pool(0, 24 * GIB, 64 * GIB, 24 * GIB), None);
    }

    #[test]
    fn unpacked_data_takes_free_memory_and_gives_it_back() {
        assert_eq!([warm_most(16, true), warm_most(31, false), warm_most(31, true)], [GIB, GIB, 2 * GIB]);
        assert_eq!(warm(0, 2 * GIB, GIB), 0);
        assert_eq!(warm(0, 4 * GIB, GIB), 512 * MIB);
        assert_eq!(warm(0, 12 * GIB, GIB), GIB);
        // A little less free is no reason to let go, too little is.
        assert_eq!(warm(512 * MIB, 3 * GIB + MIB, GIB), 512 * MIB);
        assert_eq!(warm(GIB, 3 * GIB - 200 * MIB, GIB), 768 * MIB);
        assert_eq!(warm(128 * MIB, 0, GIB), 0);
        // Settles instead of growing for ever: what it takes is no longer free.
        let (mut now, all) = (0, 5 * GIB);
        for _ in 0..50 {
            now = warm(now, all - now, 2 * GIB);
        }
        assert!(all - now >= 3 * GIB, "{now}");
    }

    #[test]
    fn the_target_gives_way_on_a_full_card_alone_and_comes_back() {
        let (first, budget) = (2560 * MIB, 5116 * MIB);
        assert_eq!(give_way(first, first, budget - MIB, budget), None);
        let mut stands = first;
        for _ in 0..100 {
            stands = give_way(stands, first, budget + MIB, budget).unwrap();
        }
        assert_eq!(stands, 1920 * MIB);
        assert_eq!(give_way(stands, first, budget - MIB, budget), Some(stands));
        for _ in 0..10 {
            stands = give_way(stands, first, budget - 300 * MIB, budget).unwrap();
        }
        assert_eq!((stands, give_way(stands, first, 0, budget)), (first, None));
        // Above the first, the older rule brings it down.
        assert_eq!(give_way(first + MIB, first, budget + MIB, budget), None);
    }
}
