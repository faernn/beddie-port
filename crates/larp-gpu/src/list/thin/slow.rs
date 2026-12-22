//! Translating threads nobody waits for prefer a hybrid host's slowest
//! processors (`LARP_XLATE_PLACE=slow-first`, off as delivered), from bandaid
//! a0dd1ec (GPL-3.0-or-later); a thread somebody waits for may use every
//! processor again. The rest of the processors are left to the title.

use std::sync::OnceLock;

/// Reads `n` little-endian bytes at `at`.
fn le(bytes: &[u8], at: usize, n: usize) -> u64 {
    bytes[at..at + n].iter().rev().fold(0u64, |v, &b| v << 8 | u64::from(b))
}

/// The ids of the slowest class among `(id, class)`; none where there is one class.
fn slowest(sets: &[(u32, u8)]) -> Vec<u32> {
    let (low, high) = (sets.iter().map(|s| s.1).min(), sets.iter().map(|s| s.1).max());
    if low == high { Vec::new() } else { sets.iter().filter(|s| Some(s.1) == low).map(|s| s.0).collect() }
}

/// Reads `GetSystemCpuSetInformation`'s entries: the id and efficiency class
/// of each processor of group 0 in `allowed`.
fn parse_sets(bytes: &[u8], allowed: u64) -> Vec<(u32, u8)> {
    /// A `SYSTEM_CPU_SET_INFORMATION`: size, kind (0: a CPU set), id at 8,
    /// group at 12, logical processor at 14, efficiency class at 18.
    const ENTRY: usize = 20;
    let mut sets = Vec::new();
    let mut at = 0;
    while at + ENTRY <= bytes.len() {
        let size = le(bytes, at, 4) as usize;
        if size < ENTRY || at + size > bytes.len() {
            break;
        }
        let processor = bytes[at + 14];
        if le(bytes, at + 4, 4) == 0 && le(bytes, at + 12, 2) == 0 && processor < 64 && allowed >> processor & 1 == 1 {
            sets.push((le(bytes, at + 8, 4) as u32, bytes[at + 18]));
        }
        at += size;
    }
    sets
}

#[cfg(windows)]
fn slow_sets() -> Vec<u32> {
    use windows_sys::Win32::System::SystemInformation::GetSystemCpuSetInformation;
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetProcessAffinityMask};
    let mut len = 0u32;
    // SAFETY: a size query; nothing is written with a null buffer.
    unsafe { GetSystemCpuSetInformation(std::ptr::null_mut(), 0, &mut len, std::ptr::null_mut(), 0) };
    let mut words = vec![0u64; (len as usize).div_ceil(8)];
    let (mut allowed, mut system) = (0usize, 0usize);
    // SAFETY: `words` holds `len` bytes; this process's pseudo handle and places for the answers.
    let read = len != 0
        && unsafe {
            GetSystemCpuSetInformation(words.as_mut_ptr().cast(), len, &mut len, std::ptr::null_mut(), 0) != 0
                && GetProcessAffinityMask(GetCurrentProcess(), &mut allowed, &mut system) != 0
        };
    if !read {
        return Vec::new();
    }
    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).take(len as usize).collect();
    slowest(&parse_sets(&bytes, allowed as u64))
}

fn slow_first_asked(asked: Option<&str>) -> bool {
    asked.is_some_and(|v| v.trim().eq_ignore_ascii_case("slow-first"))
}

/// `LARP_XLATE_PLACE=slow-first` (off as delivered), from bandaid a0dd1ec
/// (GPL-3.0-or-later): a translating thread nobody waits for prefers a
/// hybrid host's slowest processors, which leaves the fast ones to the title.
#[cfg(windows)]
fn preferred() -> &'static [u32] {
    static SETS: OnceLock<Vec<u32>> = OnceLock::new();
    SETS.get_or_init(|| {
        if slow_first_asked(std::env::var("LARP_XLATE_PLACE").ok().as_deref()) { slow_sets() } else { Vec::new() }
    })
}

pub(crate) fn slow_first() -> bool {
    #[cfg(windows)]
    return !preferred().is_empty();
    #[cfg(not(windows))]
    false
}

/// `thread` (one of ours, its handle with the right to set its information)
/// prefers the slowest processors, or none in particular. A preference: the
/// system runs it elsewhere when those are taken. Nothing unless [`slow_first`].
#[cfg(windows)]
pub(crate) fn prefer_slow(thread: windows_sys::Win32::Foundation::HANDLE, slow: bool) {
    let sets = preferred();
    if sets.is_empty() {
        return;
    }
    let (at, n) = if slow { (sets.as_ptr(), sets.len() as u32) } else { (std::ptr::null(), 0) };
    // SAFETY: the caller's live handle, and ids the system listed (none: the selection cleared).
    unsafe { windows_sys::Win32::System::Threading::SetThreadSelectedCpuSets(thread, at, n) };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_slowest_class_is_found_among_the_processors_allowed() {
        let set = |id: u32, group: u16, processor: u8, class: u8| {
            let mut e = vec![0u8; 32];
            e[0..4].copy_from_slice(&32u32.to_le_bytes());
            e[8..12].copy_from_slice(&id.to_le_bytes());
            e[12..14].copy_from_slice(&group.to_le_bytes());
            e[14] = processor;
            e[18] = class;
            e
        };
        // An i5-13420H: four P-cores with two threads (0-7), four E-cores (8-11).
        let mut bytes: Vec<u8> = (0..12u8).flat_map(|p| set(0x100 + u32::from(p), 0, p, u8::from(p < 8))).collect();
        assert_eq!(slowest(&parse_sets(&bytes, u64::MAX)), [0x108, 0x109, 0x10a, 0x10b]);
        assert_eq!(slowest(&parse_sets(&bytes, 0x3ff)), [0x108, 0x109]);
        assert!(slowest(&parse_sets(&bytes, 0xff)).is_empty());
        bytes.extend(set(0x200, 1, 0, 0));
        assert_eq!(parse_sets(&bytes, u64::MAX).len(), 12);
        assert_eq!(parse_sets(&bytes[..40], u64::MAX).len(), 1);
        bytes[0] = 0;
        assert!(parse_sets(&bytes, u64::MAX).is_empty() && slowest(&[]).is_empty());
    }

    #[test]
    fn translators_stay_where_they_were_unless_asked() {
        assert!(!slow_first_asked(None) && !slow_first_asked(Some("")) && !slow_first_asked(Some("1")));
        assert!(slow_first_asked(Some(" slow-first ")));
        assert!(std::env::var_os("LARP_XLATE_PLACE").is_some() || !slow_first());
    }

}
