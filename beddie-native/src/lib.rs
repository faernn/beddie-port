//! Beddie's own decisions for cards with 6 and 8 GB of memory.
//!
//! Everything here is plain arithmetic: no Direct3D, no game, no clock of its
//! own. The classic engine includes this file by its path
//! (`crates/larp-gpu/src/lib.rs`, `mod beddie`), so neither its `Cargo.toml`
//! nor the lock file changes, both of which name players' shader caches.
//!
//! Off unless asked for. `LARP_BEDDIE_NATIVE=1` turns all of it on; a part's
//! own variable goes before that, in either direction.

pub mod again;
pub mod cores;
pub mod cpu;
pub mod finer;
pub mod forecast;
pub mod keep;
pub mod modes;
pub mod rescale;
pub mod steady;

/// Turns every part on.
pub const ALL: &str = "LARP_BEDDIE_NATIVE";
/// [`finer`]: a coarser copy of a texture is made from a finer one on the card.
pub const FINER: &str = "LARP_BEDDIE_FINER";
/// [`forecast`]: far textures are thinned before the card is full.
pub const FORECAST: &str = "LARP_BEDDIE_FORECAST";
/// [`steady`]: the steps of the streaming pressure go by time where frames are very short.
pub const STEADY: &str = "LARP_BEDDIE_STEADY";
/// [`keep`]: textures nobody shows stay while the card is over its target and under its budget.
pub const KEEP: &str = "LARP_BEDDIE_KEEP";
/// [`again`]: a texture the card had no room for is asked for again.
pub const AGAIN: &str = "LARP_BEDDIE_AGAIN";
/// [`cores`]: the game's threads of low priority may use the slow cores too.
pub const CORES: &str = "LARP_BEDDIE_CORES";
/// All of them, for a line in the log and for tests.
pub const PARTS: [&str; 6] = [FINER, FORECAST, STEADY, KEEP, AGAIN, CORES];

/// Whether a part runs, from the values of its own variable and of [`ALL`].
/// Only `0` and `1` say something; anything else counts as not set.
pub fn on(own: Option<&str>, all: Option<&str>) -> bool {
    let said = |v: Option<&str>| match v.map(str::trim) {
        Some("1") => Some(true),
        Some("0") => Some(false),
        _ => None,
    };
    said(own).or_else(|| said(all)).unwrap_or(false)
}

/// [`on`], by this process's environment.
pub fn asked(own: &str) -> bool {
    let of = |name| std::env::var(name).ok();
    on(of(own).as_deref(), of(ALL).as_deref())
}

#[cfg(test)]
mod tests {
    use super::on;

    #[test]
    fn everything_is_off_until_asked_and_a_parts_own_word_comes_first() {
        assert!(!on(None, None));
        assert!(on(None, Some("1")));
        assert!(on(Some(" 1 "), None));
        assert!(!on(Some("0"), Some("1")));
        assert!(on(Some("1"), Some("0")));
        assert!(on(Some("maybe"), Some("1")));
        assert!(!on(Some("maybe"), None));
    }
}
