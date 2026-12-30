//! Which processors the game's unhurried threads may use.
//!
//! On a processor with fast and slow cores the engine holds all of the game's
//! threads to the fast ones. A laptop has four of those: the threads that draw
//! the frame then share eight processors with the ones that read films and
//! plan ways, while the slow cores idle. A thread the game itself has put
//! below normal priority may use both kinds; Windows chooses.

/// From this many fast processors on there is room for all of them.
const ROOMY: u32 = 10;
/// Fewer slow ones are not worth it.
const LEAST_SLOW: u32 = 4;

/// The processors for a thread of low priority, where the others are held to
/// `fast`. `None`: the same as theirs.
pub fn unhurried(fast: u64, slow: u64) -> Option<u64> {
    let slow = slow & !fast;
    (fast != 0 && fast.count_ones() < ROOMY && slow.count_ones() >= LEAST_SLOW).then_some(fast | slow)
}

#[cfg(test)]
mod tests {
    use super::unhurried;

    #[test]
    fn only_where_fast_cores_are_few_and_slow_ones_are_there() {
        // 4 fast cores with two threads each and 4 slow ones (i5-13420H).
        assert_eq!(unhurried(0x0ff, 0xf00), Some(0xfff));
        // 6 and 8 (i5-13600K): enough for all.
        assert_eq!(unhurried(0xfff, 0xff000), None);
        // One kind of core, or two slow ones.
        assert_eq!(unhurried(0xff, 0), None);
        assert_eq!(unhurried(0x0f, 0x30), None);
        assert_eq!(unhurried(0, 0xf0), None);
    }
}
