//! Beddie: the screen's refresh rate fitted to the pictures shown
//! (`match_refresh`, `LARP_MATCH_REFRESH=1`; off unless asked).
//!
//! A steady 60 pictures a second do not divide a 144 Hz screen: each stays up
//! for two refreshes or three, and motion judders though every frame was on
//! time. Before the window shows its first picture, the screen goes to the
//! highest refresh it offers at its size that the pictures divide, 120 or 60
//! Hz here. The change is a temporary one (`CDS_FULLSCREEN`): nothing is
//! written to the registry, and Windows takes it back when the program ends.
//!
//! Not for a screen that follows the game by itself (G-SYNC, FreeSync).
//! MorizBrasco/amer's launcher offers "Temporary 60 Hz" for the same judder on
//! 144 Hz laptops (GPL-3.0-or-later).

use std::sync::atomic::{AtomicBool, Ordering};

use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Gdi::{
    CDS_FULLSCREEN, ChangeDisplaySettingsExW, DEVMODEW, DISP_CHANGE_SUCCESSFUL, DM_DISPLAYFREQUENCY, ENUM_CURRENT_SETTINGS,
    ENUM_DISPLAY_SETTINGS_MODE, EnumDisplaySettingsW, GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MONITORINFOEXW,
    MonitorFromWindow,
};
use windows::core::PCWSTR;

static ASKED: AtomicBool = AtomicBool::new(false);

pub fn ask(on: bool) {
    ASKED.store(on, Ordering::Relaxed);
}

/// Whether `shown` pictures a second divide `hz`. Screens name 59.94, 119.88
/// and the like by the number below.
fn divides(shown: u32, hz: u32) -> bool {
    let times = (hz + 1) / shown.max(1);
    times > 0 && (times * shown).abs_diff(hz) <= 1
}

/// The refresh to change to; `None` where the one now fits or none does.
fn pick(now: u32, offered: impl Iterator<Item = u32>, shown: u32) -> Option<u32> {
    if shown == 0 || now < 2 || divides(shown, now) {
        return None;
    }
    offered.filter(|&hz| hz < now && divides(shown, hz)).max()
}

/// Before the swap chain of `hwnd` is made, on the whole screen only.
pub(crate) fn fit(hwnd: HWND) {
    if !ASKED.load(Ordering::Relaxed) {
        return;
    }
    let shown = crate::frame::asked_fps() * (crate::dlssfg::asked() + 1);
    let mut info = MONITORINFOEXW::default();
    info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
    let mut mode = DEVMODEW { dmSize: size_of::<DEVMODEW>() as u16, ..Default::default() };
    // SAFETY: a window's monitor and its modes, asked for with structures of
    // the sizes they name; the device's name ends in a zero.
    let offered = unsafe {
        if !GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST), (&raw mut info).cast::<MONITORINFO>()).as_bool()
            || !EnumDisplaySettingsW(PCWSTR(info.szDevice.as_ptr()), ENUM_CURRENT_SETTINGS, &mut mode).as_bool()
        {
            return;
        }
        let mut offered = Vec::new();
        for n in 0.. {
            let mut m = DEVMODEW { dmSize: size_of::<DEVMODEW>() as u16, ..Default::default() };
            if !EnumDisplaySettingsW(PCWSTR(info.szDevice.as_ptr()), ENUM_DISPLAY_SETTINGS_MODE(n), &mut m).as_bool() {
                break;
            }
            if (m.dmPelsWidth, m.dmPelsHeight, m.dmBitsPerPel) == (mode.dmPelsWidth, mode.dmPelsHeight, mode.dmBitsPerPel) {
                offered.push(m.dmDisplayFrequency);
            }
        }
        offered
    };
    let now = mode.dmDisplayFrequency;
    let Some(hz) = pick(now, offered.into_iter(), shown) else {
        tracing::info!(now, shown, "screen refresh: left as it is (match_refresh)");
        return;
    };
    mode.dmDisplayFrequency = hz;
    mode.dmFields |= DM_DISPLAYFREQUENCY;
    // SAFETY: the screen's own mode with another refresh it offers.
    let changed = unsafe { ChangeDisplaySettingsExW(PCWSTR(info.szDevice.as_ptr()), Some(&mode), None, CDS_FULLSCREEN, None) };
    if changed == DISP_CHANGE_SUCCESSFUL {
        tracing::info!(from = now, to = hz, shown, "screen refresh: fitted to the pictures shown until the game ends (match_refresh)");
    } else {
        tracing::warn!(from = now, to = hz, result = changed.0, "screen refresh: not changed");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_highest_refresh_the_pictures_divide() {
        let laptop = [60, 144];
        assert_eq!(pick(144, laptop.into_iter(), 60), Some(60));
        assert_eq!(pick(144, [60, 120, 144].into_iter(), 60), Some(120));
        assert_eq!(pick(165, [60, 120, 144, 165].into_iter(), 60), Some(120));
        assert_eq!(pick(144, [60, 120, 144].into_iter(), 40), Some(120));
        // These fit already.
        for (hz, shown) in [(60, 60), (120, 40), (144, 72), (240, 80), (59, 60), (119, 60), (143, 72)] {
            assert_eq!(pick(hz, [60, 120].into_iter(), shown), None, "{shown} on {hz}");
        }
        // None fits: nothing changes.
        assert_eq!(pick(144, laptop.into_iter(), 40), None);
        assert_eq!(pick(60, laptop.into_iter(), 40), None);
        assert_eq!(pick(144, laptop.into_iter(), 0), None);
        assert_eq!(pick(0, laptop.into_iter(), 60), None);
    }
}
