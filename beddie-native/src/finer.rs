//! A coarser copy of a texture, out of a finer one that is on the card.
//!
//! A streamed texture holds the levels from its first one down to the
//! smallest. One that begins at level 1 therefore holds all of what one that
//! begins at level 3 needs. Asking the disk for those bytes again costs a
//! read, their unpacking and an upload; the card copies them by itself.

/// The coarsest texture that still holds every level from `wanted` on, among
/// those that begin at a finer level and that `holds` says are there. The
/// texture that begins at `wanted` itself is not asked for: it needs no copy.
pub fn nearest(wanted: u32, mut holds: impl FnMut(u32) -> bool) -> Option<u32> {
    (0..wanted).rev().find(|&first| holds(first))
}

#[cfg(test)]
mod tests {
    use super::nearest;

    #[test]
    fn the_nearest_finer_one_is_taken_and_never_a_coarser_one() {
        assert_eq!(nearest(3, |f| [0, 2, 3, 5].contains(&f)), Some(2));
        assert_eq!(nearest(3, |f| f == 0), Some(0));
        assert_eq!(nearest(3, |f| f >= 3), None);
        assert_eq!(nearest(0, |_| true), None);
    }
}
