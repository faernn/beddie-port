//! Beddie 2.0: overlay DLLs kept out of the game's process.
//!
//! Steam, Discord, the NVIDIA App, AMD Software and other programs load a
//! DLL of theirs into games to draw an overlay or to capture the screen.
//! It hooks the swap chain and sits on the path of every frame, and some
//! are loaded even with their overlay switched off (NVIDIA's capture DLL,
//! for one). With `LARP_BLOCK_OVERLAYS=1` (the launcher's "Keep overlays out
//! of the game"), `ntdll!LdrLoadDll` refuses the DLLs named in [`BLOCKED`] in
//! this process only: the programs keep running (Discord's voice, Steam,
//! the NVIDIA App), only their in-game overlay, screenshots and recording
//! are gone. Nothing outside this process changes, and turning the setting
//! off restores it at the next start.
//!
//! An overlay that maps itself without the loader is not seen. Other DLLs
//! whose names say overlay, hook or capture are written to the log once, to
//! learn what else a PC puts into the game.
//!
//! The idea is the one ZeroHook (GS-ZeroHook, GPL-3.0) applies to the whole
//! PC with file permissions; none of its code is used.

use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering::Relaxed};

/// The DLLs refused, lower case, with the program each belongs to. A name
/// matches the file name of the path the loader is asked for.
pub(crate) const BLOCKED: &[(&str, &str)] = &[
    ("gameoverlayrenderer64.dll", "Steam overlay"),
    ("discordhook64.dll", "Discord overlay"),
    ("nvspcap64.dll", "NVIDIA App / GeForce Experience capture"),
    ("amddvr64.dll", "AMD Software capture"),
    ("amdihk64.dll", "AMD Software overlay"),
    ("eosoverlayrenderer-win64-shipping.dll", "Epic Online Services overlay"),
    ("igo64.dll", "EA app overlay"),
    ("ow-graphics-hook64.dll", "Overwolf overlay"),
];

/// Words in a DLL's name that make it worth a line in the log.
const NOTED: &[&str] = &["overlay", "hook", "capture"];

static ORIGINAL: AtomicUsize = AtomicUsize::new(0);
/// One bit per entry of [`BLOCKED`] once its refusal is logged.
static LOGGED: AtomicU32 = AtomicU32::new(0);
/// Names of other overlay-like DLLs already logged (hashes; a few).
static NOTED_SEEN: [AtomicU32; 16] = [const { AtomicU32::new(0) }; 16];
pub(crate) static REFUSED: AtomicU32 = AtomicU32::new(0);

/// The file name of a path in UTF-16, without its folders.
fn file_name(path: &[u16]) -> &[u16] {
    let start = path.iter().rposition(|&c| c == u16::from(b'\\') || c == u16::from(b'/')).map_or(0, |i| i + 1);
    &path[start..]
}

/// True where `name` (UTF-16) is `ascii` without regard to case.
fn same(name: &[u16], ascii: &str) -> bool {
    name.len() == ascii.len()
        && name.iter().zip(ascii.bytes()).all(|(&c, b)| c < 0x80 && (c as u8).to_ascii_lowercase() == b)
}

/// The index in [`BLOCKED`] of a path's file name, if it is refused. A name
/// without an extension is taken as a `.dll`, as the loader does.
pub(crate) fn blocked(path: &[u16]) -> Option<usize> {
    let name = file_name(path);
    BLOCKED.iter().position(|(dll, _)| {
        same(name, dll) || (!name.contains(&u16::from(b'.')) && same(name, &dll[..dll.len() - 4]))
    })
}

/// True where a DLL's file name says overlay, hook or capture.
pub(crate) fn overlay_like(path: &[u16]) -> bool {
    let name: String = char::decode_utf16(file_name(path).iter().copied())
        .map(|c| c.unwrap_or('?').to_ascii_lowercase())
        .collect();
    NOTED.iter().any(|w| name.contains(w))
}

#[repr(C)]
struct UnicodeString {
    length: u16,
    maximum: u16,
    buffer: *const u16,
}

type LdrLoadDll = unsafe extern "system" fn(*const u16, *const u32, *const UnicodeString, *mut *mut core::ffi::c_void) -> i32;

/// `STATUS_DLL_NOT_FOUND`: what a program sees for a DLL that is not there.
const NOT_FOUND: i32 = 0xC000_0135_u32 as i32;

unsafe extern "system" fn load(
    path: *const u16,
    flags: *const u32,
    name: *const UnicodeString,
    handle: *mut *mut core::ffi::c_void,
) -> i32 {
    // SAFETY: the loader's own argument, a counted UTF-16 string.
    let text: &[u16] = unsafe {
        match name.as_ref() {
            Some(s) if !s.buffer.is_null() => std::slice::from_raw_parts(s.buffer, usize::from(s.length) / 2),
            _ => &[],
        }
    };
    if let Some(i) = blocked(text) {
        REFUSED.fetch_add(1, Relaxed);
        if LOGGED.fetch_or(1 << i, Relaxed) & (1 << i) == 0 {
            tracing::info!(dll = BLOCKED[i].0, what = BLOCKED[i].1, "overlays: kept out of the game (LARP_BLOCK_OVERLAYS)");
        }
        return NOT_FOUND;
    }
    if overlay_like(text) {
        let hash = text.iter().fold(0x811c_9dc5u32, |h, &c| (h ^ u32::from(c)).wrapping_mul(0x0100_0193)) | 1;
        let new = NOTED_SEEN.iter().all(|s| s.load(Relaxed) != hash);
        if new && NOTED_SEEN.iter().any(|s| s.compare_exchange(0, hash, Relaxed, Relaxed).is_ok()) {
            tracing::info!(dll = %String::from_utf16_lossy(file_name(text)), "overlays: loaded into the game, not on the list");
        }
    }
    let original = ORIGINAL.load(Relaxed);
    // SAFETY: the function as it was, set before the detour went in.
    unsafe { std::mem::transmute::<usize, LdrLoadDll>(original)(path, flags, name, handle) }
}

/// The first whole instructions of `code`, five bytes or more, with the
/// offsets of their RIP-relative displacements; None where one of them is
/// a branch, a call or a return (they cannot be moved).
pub(crate) fn displaced(code: &[u8], ip: u64) -> Option<(usize, Vec<usize>)> {
    use iced_x86::{Decoder, DecoderOptions, FlowControl};
    let mut d = Decoder::with_ip(64, code, ip, DecoderOptions::NONE);
    let (mut len, mut rel) = (0usize, Vec::new());
    while len < 5 {
        if !d.can_decode() {
            return None;
        }
        let i = d.decode();
        if i.is_invalid() || i.flow_control() != FlowControl::Next {
            return None;
        }
        if i.is_ip_rel_memory_operand() {
            let offsets = d.get_constant_offsets(&i);
            if !offsets.has_displacement() || offsets.displacement_size() != 4 {
                return None;
            }
            rel.push(len + offsets.displacement_offset());
        }
        len += i.len();
    }
    (len <= 19).then_some((len, rel))
}

/// Puts the refusal in place when `LARP_BLOCK_OVERLAYS` asks for it. Call
/// first thing in `main`, before the process starts threads of its own.
#[cfg(windows)]
pub fn install() {
    let on = std::env::var("LARP_BLOCK_OVERLAYS")
        .is_ok_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "on" | "true" | "yes"));
    if !on {
        return;
    }
    use windows_sys::Win32::System::LibraryLoader::{GetModuleHandleW, GetProcAddress};
    let ntdll: Vec<u16> = "ntdll.dll\0".encode_utf16().collect();
    // SAFETY: a module every process has, and a name it exports.
    let target = unsafe {
        let module = GetModuleHandleW(ntdll.as_ptr());
        if module.is_null() {
            return;
        }
        GetProcAddress(module, c"LdrLoadDll".as_ptr().cast())
    };
    let Some(target) = target.map(|f| f as usize) else {
        tracing::warn!("overlays: LdrLoadDll not found, overlays are not kept out");
        return;
    };
    // SAFETY: the start of an exported function, at least 32 bytes of code.
    let code = unsafe { std::slice::from_raw_parts(target as *const u8, 32) };
    let Some((len, rel)) = displaced(code, target as u64) else {
        tracing::warn!(start = ?&code[..8], "overlays: LdrLoadDll starts with code that cannot be moved; overlays are not kept out");
        return;
    };
    let bytes = code[..len].to_vec();
    // SAFETY: whole instructions, no branches (checked above); the hook has
    // LdrLoadDll's signature and lives as long as the process; no other
    // thread of ours runs yet.
    match unsafe { crate::detour::detour(target, &bytes, &rel, load as *const () as usize, &ORIGINAL) } {
        Ok(()) => tracing::info!(dlls = BLOCKED.len(), "overlays: Steam, Discord, NVIDIA, AMD and other overlay DLLs are kept out of the game (LARP_BLOCK_OVERLAYS=1)"),
        Err(e) => tracing::warn!(error = %e, "overlays: not kept out"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w(s: &str) -> Vec<u16> {
        s.encode_utf16().collect()
    }

    #[test]
    fn listed_dlls_are_found_by_file_name_in_any_case_and_path() {
        assert_eq!(blocked(&w("GameOverlayRenderer64.dll")), Some(0));
        assert_eq!(blocked(&w(r"C:\Program Files (x86)\Steam\GameOverlayRenderer64.dll")), Some(0));
        assert_eq!(blocked(&w(r"C:\Users\a\AppData\Local\Discord\app-1.0\modules\discord_hook\DiscordHook64.DLL")), Some(1));
        assert_eq!(blocked(&w("C:/Windows/System32/nvspcap64.dll")), Some(2));
        assert_eq!(blocked(&w("NVSPCAP64")), Some(2), "a name without an extension is a .dll");
        assert_eq!(blocked(&w("nvspcap.dll")), None, "the 32-bit one is not this process's");
        assert_eq!(blocked(&w("nvngx_dlss.dll")), None);
        assert_eq!(blocked(&w("d3d12.dll")), None);
        assert_eq!(blocked(&w("")), None);
        assert_eq!(blocked(&w(r"x\gameoverlayrenderer64.dll.bak")), None);
    }

    #[test]
    fn overlay_like_names_are_noted() {
        assert!(overlay_like(&w(r"C:\x\RTSSHooks64.dll")));
        assert!(overlay_like(&w("graphics-hook64.dll")));
        assert!(overlay_like(&w("SomeOverlay.dll")));
        assert!(!overlay_like(&w("dxgi.dll")));
    }

    /// Changes this process's loader: run alone (`--ignored`, one thread).
    #[cfg(windows)]
    #[test]
    #[ignore]
    fn the_loader_refuses_listed_dlls_and_loads_the_rest() {
        use windows_sys::Win32::Foundation::{FreeLibrary, GetLastError};
        use windows_sys::Win32::System::LibraryLoader::LoadLibraryW;
        // SAFETY: a test of the process's own environment, run alone.
        unsafe { std::env::set_var("LARP_BLOCK_OVERLAYS", "1") };
        install();
        assert_ne!(ORIGINAL.load(Relaxed), 0, "the detour went in");
        let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
        let before = REFUSED.load(Relaxed);
        // SAFETY: plain loader calls with NUL-terminated names.
        unsafe {
            assert!(LoadLibraryW(wide("C:\\nowhere\\DiscordHook64.dll").as_ptr()).is_null());
            assert_eq!(GetLastError(), 126, "ERROR_MOD_NOT_FOUND");
            let ok = LoadLibraryW(wide("version.dll").as_ptr());
            assert!(!ok.is_null(), "other DLLs still load");
            FreeLibrary(ok);
        }
        assert_eq!(REFUSED.load(Relaxed), before + 1);
    }

    #[test]
    fn prologues_are_moved_whole_and_branches_are_refused() {
        // mov r11, rsp; mov [r11+10h], rbx; push rsi
        let code = [0x4c, 0x8b, 0xdc, 0x49, 0x89, 0x5b, 0x10, 0x56, 0xcc, 0xcc];
        assert_eq!(displaced(&code, 0x1000), Some((7, vec![])));
        // mov rax, [rip+0x100]; ...
        let code = [0x48, 0x8b, 0x05, 0x00, 0x01, 0x00, 0x00, 0x90];
        assert_eq!(displaced(&code, 0x1000), Some((7, vec![3])));
        // jmp rel32 first: refused.
        assert_eq!(displaced(&[0xe9, 0, 0, 0, 0, 0x90], 0x1000), None);
        // sub rsp, 28h; call ...: the call is reached before five bytes.
        assert_eq!(displaced(&[0x48, 0x83, 0xec, 0x28, 0xe8, 0, 0, 0, 0], 0x1000), None);
    }
}
