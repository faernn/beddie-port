//! The streamed textures' prepared images, kept on disk across runs.
//!
//! Detiling a texture the title streams (Xbox's tiled layouts) costs the
//! processor every time the bytes arrive. This keeps what the detile produced:
//! the first run pays for the work, the later ones load the picture ready
//! made, as plain linear bytes copied straight into the upload memory.
//!
//! The key is the content of what came in (BLAKE3 of the tiled bytes, with the
//! layout's shape and the detiler's version in it), so a changed game, a
//! changed format or a changed detiler simply misses and repays — no list of
//! invalidations. Darner's offline conversion cache (`darner-pipeline`,
//! GPL-3.0) is the idea; this one is written anew, at the layer's own detile.
//!
//! `LARP_PREPARED_TEXTURES=1` turns it on (off by default: the content's hash
//! is paid on every read — see `on`). `LARP_PREPARED_TEXTURES_GB` (12)
//! caps what one run writes; `0` writes without a cap.

use std::io::Write;
use std::path::PathBuf;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};

const VERSION: u32 = 1;

static ON: OnceLock<bool> = OnceLock::new();
static DIR: OnceLock<Option<PathBuf>> = OnceLock::new();
static WRITER: OnceLock<std::sync::mpsc::Sender<(PathBuf, Vec<u8>)>> = OnceLock::new();
static WRITTEN: AtomicU64 = AtomicU64::new(0);

/// Beddie: whether the prepared-texture cache is on. **Default off**: on this
/// design the content's BLAKE3 is hashed on every read, and hashing the
/// megabytes costs about as much as the detile itself (a 2048 BC7 read detiles
/// in ~0.4 ms; its hash alone ~1.5 ms) — the cache pays only where the key can
/// come cheap (a 2.3 candidate: key by the stream's coordinates, not content).
/// `LARP_PREPARED_TEXTURES=1` turns it on for trials.
pub(crate) fn on() -> bool {
    #[cfg(test)]
    if TEST_ON.load(Ordering::Relaxed) {
        return true;
    }
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = std::env::var_os("LARP_PREPARED_TEXTURES").is_some_and(|v| {
            let v = v.to_string_lossy();
            !(v.trim() == "0" || v.eq_ignore_ascii_case("off") || v.eq_ignore_ascii_case("false") || v.eq_ignore_ascii_case("no"))
        });
        tracing::info!(on, "perf: the streamed textures' detiled images kept on disk (LARP_PREPARED_TEXTURES)");
        on
    })
}

fn cap() -> u64 {
    static CAP: OnceLock<u64> = OnceLock::new();
    *CAP.get_or_init(|| {
        std::env::var("LARP_PREPARED_TEXTURES_GB")
            .ok()
            .and_then(|v| v.trim().parse::<u64>().ok())
            .unwrap_or(12)
            .saturating_mul(1 << 30)
    })
}

fn dir() -> Option<&'static PathBuf> {
    DIR.get_or_init(|| {
        let dir = crate::pipeline::cache_dir()?.with_file_name("prepared-textures");
        std::fs::create_dir_all(&dir).ok()?;
        Some(dir)
    })
    .as_ref()
}

/// The picture `key` names, into `into`. `false`: not kept (or not for this
/// length). Unknown figures read as a miss: nothing is known to be wrong.
pub(crate) fn get(key: &[u8; 32], into: &mut [u8]) -> bool {
    if !on() {
        return false;
    }
    let Some(dir) = dir() else { return false };
    let Ok(got) = std::fs::read(dir.join(hex(key))) else { return false };
    if got.len() != into.len() {
        return false;
    }
    into.copy_from_slice(&got);
    true
}

/// Keeps the picture `key` names, written off this thread. A full cap stops
/// the writing, never the reading.
pub(crate) fn put(key: &[u8; 32], bytes: &[u8]) {
    if !on() || bytes.is_empty() {
        return;
    }
    let cap = cap();
    if cap != 0 && WRITTEN.fetch_add(bytes.len() as u64, Ordering::Relaxed) + bytes.len() as u64 > cap {
        return;
    }
    let Some(dir) = dir() else { return };
    let to = dir.join(hex(key));
    let tx = WRITER.get_or_init(|| {
        let (tx, rx) = std::sync::mpsc::channel::<(PathBuf, Vec<u8>)>();
        // One writer, detached: the process's end leaves a half file, whose
        // length or content the next get refuses.
        std::thread::Builder::new()
            .name("larp-prepared-textures".into())
            .spawn(move || {
                for (to, bytes) in rx {
                    let tmp = to.with_extension("part");
                    if std::fs::File::create(&tmp)
                        .and_then(|mut f| f.write_all(&bytes))
                        .and_then(|_| std::fs::rename(&tmp, &to))
                        .is_err()
                    {
                        let _ = std::fs::remove_file(&tmp);
                    }
                }
            })
            .ok();
        tx
    });
    let _ = tx.send((to, bytes.to_vec()));
}

/// The key of a whole texture's tiled bytes and the layout they read by.
pub(crate) fn key(fingerprint: &[u8], bytes: &[u8]) -> [u8; 32] {
    let mut h = blake3::Hasher::new();
    h.update(b"beddie-prepared-textures");
    h.update(&VERSION.to_le_bytes());
    h.update(&(fingerprint.len() as u32).to_le_bytes());
    h.update(fingerprint);
    h.update(&(bytes.len() as u64).to_le_bytes());
    h.update(bytes);
    *h.finalize().as_bytes()
}

fn hex(key: &[u8; 32]) -> String {
    let mut s = String::with_capacity(64);
    for b in key {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// The stored files this run wrote, for the log line.
pub(crate) fn written_mb() -> u64 {
    WRITTEN.load(Ordering::Relaxed) >> 20
}

/// One texture's fingerprint: the layout's shape, compact. Two reads of one
/// texture agree; two textures of one content in two layouts do not.
pub(crate) fn fingerprint_of(
    width: u32,
    height: u32,
    mips: u32,
    slices: u32,
    element_bytes: u32,
    samples: u32,
    thick: bool,
) -> [u8; 24] {
    let mut out = [0u8; 24];
    out[0..4].copy_from_slice(&width.to_le_bytes());
    out[4..8].copy_from_slice(&height.to_le_bytes());
    out[8..12].copy_from_slice(&mips.to_le_bytes());
    out[12..16].copy_from_slice(&slices.to_le_bytes());
    out[16..20].copy_from_slice(&element_bytes.to_le_bytes());
    out[20..22].copy_from_slice(&(samples as u16).to_le_bytes());
    out[22] = u8::from(thick);
    out
}

#[cfg(test)]
static TEST_ON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

#[cfg(test)]
mod tests {
    use super::*;

    /// One shared folder for the process's tests: DIR is claimed once, so the
    /// tests use distinct keys. The feature itself is forced on, whatever the
    /// run's environment says.
    fn temp_dir() -> PathBuf {
        TEST_ON.store(true, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!("beddie-prepared-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        DIR.set(Some(dir.clone())).ok();
        dir
    }

    #[test]
    fn a_stored_picture_comes_back_and_another_length_misses() {
        temp_dir();
        let key = key(b"layout", b"tiled bytes of one texture");
        let picture = vec![7u8; 4096];
        put(&key, &picture);
        // The writing is off-thread: a little patience before the miss.
        let mut into = vec![0u8; 4096];
        let came = (0..100)
            .find(|_| {
                let hit = get(&key, &mut into);
                if !hit {
                    std::thread::sleep(std::time::Duration::from_millis(20));
                }
                hit
            })
            .is_some();
        assert!(came);
        assert_eq!(into, picture);
        let mut wrong = vec![0u8; 128];
        assert!(!get(&key, &mut wrong));
    }

    #[test]
    fn an_unknown_key_misses() {
        temp_dir();
        let key = key(b"layout", b"never stored");
        let mut into = vec![0u8; 64];
        assert!(!get(&key, &mut into));
    }

    #[test]
    fn the_key_follows_the_content_and_the_layout() {
        let a = key(&fingerprint_of(64, 64, 2, 1, 4, 1, false), b"x");
        let b = key(&fingerprint_of(64, 64, 2, 1, 4, 1, false), b"x");
        let c = key(&fingerprint_of(64, 64, 3, 1, 4, 1, false), b"x");
        let d = key(&fingerprint_of(64, 64, 2, 1, 4, 1, false), b"y");
        assert_eq!(a, b);
        assert_ne!(a, c);
        assert_ne!(a, d);
    }
}
