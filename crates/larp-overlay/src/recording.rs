//! Beddie: how far a PortWatch recording is. The launcher works it out and writes one short line into the file
//! `LARP_RECORDING_NOTE` names; the figures' panel, which such a recording shows anyway, says it beside its name.
//! Read once a second on the thread that makes the panel, never on the game's. Without the variable nothing is read.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

const EVERY: Duration = Duration::from_secs(1);
const LONGEST: u64 = 32;

/// The line as it is now; empty while no recording runs.
pub fn note() -> String {
    static FILE: OnceLock<Option<PathBuf>> = OnceLock::new();
    static LAST: Mutex<Option<(Instant, String)>> = Mutex::new(None);
    let file = FILE.get_or_init(|| std::env::var_os("LARP_RECORDING_NOTE").filter(|v| !v.is_empty()).map(PathBuf::from));
    let Some(file) = file else { return String::new() };
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    match &*last {
        Some((at, text)) if at.elapsed() < EVERY => text.clone(),
        _ => {
            let text = read(file);
            *last = Some((Instant::now(), text.clone()));
            text
        }
    }
}

fn read(file: &Path) -> String {
    let mut text = String::new();
    let whole = std::fs::File::open(file).and_then(|f| f.take(LONGEST).read_to_string(&mut text));
    if whole.is_err() || !text.chars().all(|c| c == ' ' || c.is_ascii_graphic()) {
        return String::new();
    }
    text.trim().to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_short_plain_line_is_said() {
        let file = std::env::temp_dir().join(format!("beddie-note-{}", std::process::id()));
        assert_eq!(read(&file), "");
        for (written, said) in [("PortWatch 1/2  ~4:40", "PortWatch 1/2  ~4:40"), ("", ""), ("a\nb", ""), ("\u{202e}x", "")] {
            std::fs::write(&file, written).unwrap();
            assert_eq!(read(&file), said, "{written:?}");
        }
        std::fs::write(&file, "x".repeat(500)).unwrap();
        assert_eq!(read(&file).len(), 32);
        std::fs::remove_file(&file).unwrap();
        // (Nobody asked for one here.)
        assert_eq!(note(), "");
    }
}
