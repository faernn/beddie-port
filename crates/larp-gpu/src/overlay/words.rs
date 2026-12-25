//! Beddie: the panels' words live in the `larp-overlay` crate now
//! (`larp_overlay::words`); this re-export keeps the old paths working.

pub use larp_overlay::words::{known, number, percent, say, t, title, turkish_of, value};
