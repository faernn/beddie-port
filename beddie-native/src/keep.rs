//! How many of the textures nobody shows go when the card is over its target.
//!
//! They lie in heaps with others, so letting them go makes holes for the next
//! ones and seldom gives the card anything back. The engine lets them go until
//! the holes are as large as all that is too much and the reserve on top. On a
//! card that is always a little over, that is all of them, all the time, and
//! what the player turns back to is read again. Holes as large as the reserve
//! are enough for the textures of the next frames.

/// How much free space to ask for. Over the system's own budget nothing is
/// kept back: there Windows moves memory out, and every heap that empties counts.
pub fn asked(asked: u64, reserve: u64, over_budget: bool) -> u64 {
    if over_budget { asked } else { asked.min(reserve) }
}

#[cfg(test)]
mod tests {
    use super::asked;

    #[test]
    fn no_more_than_the_reserve_until_the_budget_itself_is_passed() {
        assert_eq!(asked(900, 320, false), 320);
        assert_eq!(asked(100, 320, false), 100);
        assert_eq!(asked(900, 320, true), 900);
    }
}
