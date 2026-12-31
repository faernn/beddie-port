//! Beddie's own panels in the native engine: its F9, its F10 and its notices, as `crates/larp-overlay` draws them for the classic engine.
//!
//! Nothing of the look is written here: the views, their theme and where they stand (`fit`) are the very sources the classic engine uses. This fills
//! the views with what the native renderer knows, and hands their pixels on. What it does not know is left out, never guessed.
//!
//! `LARP_NATIVE_TEQUILA_PANELS=1` brings the panels back that were here before.
use std::sync::{Arc, OnceLock};
use std::sync::atomic::{AtomicU8, Ordering::Relaxed};

use larp_overlay::perf::{Cpu, FrameGeneration, FrameWarp, Full, Lows, Pipelines};
use larp_overlay::{KeyHint, Limiter, Notice, PerfView, Picture, Point, Pool, SettingsView, Theme, Vram, count};

use super::advisor::{self, Cause, Diagnosis, GpuFix, HIGHEST_CAP, VramFix};
use super::tequila_perf::{HudMode, PerfSnapshot};
use super::{CornerOutput, Image, PANEL_OPACITY, Prepared};
use crate::hostmem::{self, Place};
use crate::{Warp, WarpState};

#[path = "../../../../../crates/larp-gpu/src/overlay/fit.rs"]
mod fit;

/// The corners `fit` knows. The native engine has its figures in the first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PanelPosition {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

const UNREAD: u8 = 2;
static WORN: AtomicU8 = AtomicU8::new(UNREAD);

/// Whether the panels are Beddie's.
pub fn worn() -> bool {
    match WORN.load(Relaxed) {
        UNREAD => {
            let old = std::env::var("LARP_NATIVE_TEQUILA_PANELS").is_ok_and(|v| v.trim() == "1");
            let own = !old && !super::legacy_menu_forced();
            // (What a test chose meanwhile stands.)
            _ = WORN.compare_exchange(UNREAD, u8::from(own), Relaxed, Relaxed);
            WORN.load(Relaxed) == 1
        }
        is => is == 1,
    }
}

/// The panels are Beddie's from now on, or the ones before. (For tests; a player has the variable.)
pub fn wear(own: bool) {
    WORN.store(u8::from(own), Relaxed);
    advisor::anew();
}

/// Beddie's version, which is the launcher's.
pub fn version() -> &'static str {
    include_str!("../../../../../launcher/src-tauri/beddie-version").trim_ascii()
}

fn theme(opacity: u32) -> Theme {
    static THEME: OnceLock<Theme> = OnceLock::new();
    // (The classic engine's variable, and its look without one.)
    THEME.get_or_init(|| Theme::parse(std::env::var("LARP_OVERLAY_THEME").as_deref().unwrap_or("siyah"))).for_opacity(opacity)
}

fn prepared(picture: &Picture, at: fit::Fit) -> Prepared {
    let texels = picture.pixels.iter().zip(&picture.alpha).map(|(&[r, g, b], &a)| u32::from_le_bytes([b, g, r, a])).collect();
    Arc::new(Image { size: [picture.width, picture.height], texels, inset: 0, at: Some([at.x, at.y]) })
}

fn opacity() -> u32 {
    PANEL_OPACITY.load(Relaxed)
}

pub(super) fn settings(view: &SettingsView, output: (u32, u32)) -> Option<Prepared> {
    let at = fit::settings(output, 100)?;
    Some(prepared(&view.draw_with_opacity(&theme(opacity()), at.scale, opacity()), at))
}

/// Where `cursor` (parts of the window's width and height) is on the settings, in their own units.
pub fn settings_point(output: (u32, u32), cursor: [f32; 2]) -> Option<Point> {
    Some(fit::settings(output, 100)?.point(output, cursor))
}

/// The other way round.
pub fn settings_cursor(output: (u32, u32), at: Point) -> Option<[f32; 2]> {
    let fit = fit::settings(output, 100)?;
    Some([(fit.x as f32 + at.x * fit.scale) / output.0 as f32, (fit.y as f32 + at.y * fit.scale) / output.1 as f32])
}

pub(super) fn figures(view: &PerfView, output: CornerOutput) -> Option<Prepared> {
    let percent = output.panel_percent.unwrap_or(100);
    let at = fit::corner((output.width, output.height), view.size(), percent, PanelPosition::TopLeft)?;
    Some(prepared(&view.draw_with_opacity(&theme(opacity()), at.scale, opacity()), at))
}

pub(super) fn notice(view: &Notice, output: (u32, u32), room: super::Room) -> Option<Prepared> {
    let room = fit::Room { corner_right: room.corner_right, corner_left: None, corner_bottom: room.corner_bottom, top_bottom: room.top_bottom };
    let at = fit::notice(output, room, view)?;
    Some(prepared(&view.draw_with_opacity(&theme(opacity()), at.scale, at.most, opacity()), at))
}

/// The start makes its pipelines.
pub fn progress(made: u64, of: u64) -> Notice {
    Notice::Progress { headline: "Preparing shaders".into(), detail: None, done: Some((made, of)), warning: None }
}

/// The settings' own strip: the frame rate, and the card's memory.
pub fn stats() -> (Option<f32>, Option<Vram>) {
    (advisor::latest_sample().and_then(|s| s.fps), vram())
}

/// What limits the frames, for the settings.
pub fn limiter() -> Option<Limiter> {
    advisor::latest().as_ref().and_then(limiter_of)
}

fn vram() -> Option<Vram> {
    let [[budget, used], _] = crate::of(|n| n.memory)?;
    Some(Vram { used, target: crate::cardmem::figures().map(|f| f.target()), budget, pools: pools(used) })
}

/// What the memory is for, the largest first; what nobody has named is one share.
fn pools(used: u64) -> Vec<Pool> {
    const LEAST: u64 = (1u64 << 30).div_ceil(10);
    let mut all = Vec::new();
    let mut other = used;
    for (pool, bytes) in hostmem::now().largest(Place::Card) {
        let name = match pool {
            hostmem::Pool::Streamed => "Streamed",
            hostmem::Pool::Textures => "Textures",
            hostmem::Pool::Geometry => "Geometry",
            hostmem::Pool::RayTracing => "Ray tracing",
            _ => continue,
        };
        if bytes >= LEAST {
            all.push(Pool { name: name.into(), bytes });
            other = other.saturating_sub(bytes);
        }
    }
    if all.is_empty() {
        // (Nobody counts: the bar is one.)
        return all;
    }
    if other > 0 {
        all.push(Pool { name: "Other".into(), bytes: other });
    }
    all.sort_by_key(|pool| std::cmp::Reverse(pool.bytes));
    all
}

fn gb(bytes: u64) -> f64 {
    bytes as f64 / f64::from(1u32 << 30)
}

fn used_of(usage: advisor::Usage) -> String {
    format!("{:.1} of {:.1} GB", gb(usage.used), gb(usage.budget))
}

fn helps(fix: VramFix) -> &'static str {
    match fix {
        VramFix::NeuralRendering => "Turn off Neural Rendering or lower the texture quality",
        VramFix::RayReconstruction => "Lower the texture quality or turn off Ray Reconstruction",
        VramFix::TextureDetail => "Lower the texture quality or the upscaling mode",
    }
}

fn limiter_of(diagnosis: &Diagnosis) -> Option<Limiter> {
    let busy_card = |busy: f32| Some(format!("GPU {busy:.0}% busy"));
    let (headline, figure, tip) = match *diagnosis {
        Diagnosis::Measuring => return None,
        Diagnosis::VramFull { usage, fix } => ("VRAM is full".into(), Some(used_of(usage)), Some(helps(fix))),
        Diagnosis::LowMemory { left, shared } => {
            let what = if shared { "Shared GPU memory is low" } else { "System memory is low" };
            (what.into(), Some(format!("{:.1} GB left", gb(left))), Some("Close background apps"))
        }
        Diagnosis::CompilingShaders { left } => {
            ("Preparing shaders".into(), Some(format!("{} left", count(left))), Some("Stutters should ease when this finishes"))
        }
        Diagnosis::FrameCap { cap } => {
            let tip = if cap < HIGHEST_CAP { "Raise the frame rate limit in Settings" } else { "Settings has no higher frame rate limit" };
            (format!("Capped at {cap} FPS"), None, Some(tip))
        }
        Diagnosis::GpuBound { busy, fix } => {
            let tip = match fix {
                GpuFix::NeuralRendering => "Turn off Neural Rendering or lower the upscaling mode",
                GpuFix::FrameGeneration => "Turn on frame generation or lower the upscaling mode",
                GpuFix::Resolution => "Lower the upscaling mode",
            };
            ("GPU is the limit".into(), Some(format!("{busy:.0}% busy")), Some(tip))
        }
        Diagnosis::CpuBound { busy, frame_generation } => {
            let tip = if frame_generation {
                "Close background apps. Lower graphics won't help"
            } else {
                "Turn on frame generation. Lower graphics won't help"
            };
            ("CPU is the limit".into(), busy_card(busy), Some(tip))
        }
        Diagnosis::Fine { busy } => ("No problem found".into(), busy_card(busy), None),
    };
    Some(Limiter { headline, figure, tip: tip.map(str::to_owned), urgent: diagnosis.is_memory() })
}

/// The alert, or the bar that is always there.
pub(super) fn banner(alert: Option<Cause>, diagnosis: &Diagnosis) -> Option<Notice> {
    let Some(cause) = alert else { return limiter_of(diagnosis).map(Notice::Limiter) };
    let (headline, detail) = match cause {
        Cause::Vram { usage, fix } => {
            (format!("VRAM nearly full, {}", used_of(usage)), format!("FPS drops, stutters and blurry textures are likely. {}.", helps(fix)))
        }
        Cause::LowCommit { left } => (
            format!("System memory is low, {:.1} GB left", gb(left)),
            "The game may stutter or crash. Close background apps or free up disk space.".into(),
        ),
        Cause::SharedFull { usage } => {
            (format!("Shared GPU memory nearly full, {}", used_of(usage)), "The game may stutter or crash. Close background apps.".into())
        }
        Cause::Shaders { left } => {
            (format!("Preparing shaders, {} left", count(left)), "The game may stutter or show objects late until the shaders are ready.".into())
        }
    };
    let keys = vec![KeyHint { keys: vec![advisor::DISMISS_KEY.into()], action: "Dismiss".into() }];
    Some(Notice::Warning { headline, detail, keys })
}

fn frame_warp(warp: Warp) -> FrameWarp {
    let (text, problem) = match warp.state {
        // (How long the card takes for it is not measured here, so the view's own rows, which have that, cannot be used.)
        WarpState::Active => (format!("{:.1}°, input {:.1} ms old", warp.warp_deg, warp.age_ms), false),
        WarpState::Ready => ("Ready".into(), false),
        WarpState::MissingDll => ("Missing Frame Warp library".into(), true),
        WarpState::NgxFailed => ("NVIDIA feature failed".into(), true),
        WarpState::BlockedByFg if !warp.with_fg => ("Off with frame generation".into(), false),
        WarpState::BlockedByFg => ("Incompatible frame generation".into(), true),
        WarpState::FieldRefused => ("Warp rejected".into(), true),
        WarpState::Stretched => ("Off while stretched".into(), false),
        WarpState::CalibratingMouse => ("Calibrating mouse".into(), false),
    };
    FrameWarp::Note { text, problem }
}

/// `frames_ms`: the graph's frames, the oldest first.
pub(super) fn perf_view(is: &PerfSnapshot, frames_ms: Vec<f32>) -> PerfView {
    let full = is.mode == HudMode::Full;
    let lows = is.low_1pct_ms.zip(is.low_01pct_ms).zip(is.longest_ms);
    let generated = is.fg_shown_fps.zip(is.fg_multiplier).map(|(fps, ratio)| FrameGeneration {
        backend: is.fg_backend.clone().filter(|name| name != "FG").unwrap_or_default(),
        ratio,
        fps,
    });
    PerfView {
        version: version().into(),
        note: larp_overlay::recording::note(),
        fps: is.fps,
        frame_ms: is.frame_ms,
        frames_ms,
        frame_generation: generated,
        render: is.render_size.zip(is.output_size).map(|(r, o)| ([r.0, r.1], [o.0, o.1])),
        lows: lows.map(|((one_percent_ms, tenth_percent_ms), longest_ms)| Lows { one_percent_ms, tenth_percent_ms, longest_ms }),
        limiter: advisor::panel_diagnosis().filter(|d| full || d.is_memory()).as_ref().and_then(limiter_of),
        full: full.then(|| {
            Box::new(Full {
                gpu_percent: is.gpu_busy_pct,
                copied_mb: None,
                cpu: is.cpu_game_pct.zip(is.cpu_pc_pct).map(|(own, pc)| Cpu { own, pc, busiest_thread: is.cpu_busiest_pct }),
                ram: crate::host::private_resident(),
                ram_total: crate::host::physical_ram().unwrap_or(0),
                vram: vram(),
                shared: crate::of(|n| n.memory).and_then(|[_, [budget, used]]| (used >= 1 << 29).then_some((used, budget))),
                frame_warp: crate::framewarp::overlay_stats().map(frame_warp),
                pipelines: Pipelines { ready: is.pipelines_total, making: is.pipelines_making, queued: is.pipelines_queued },
            })
        }),
    }
}
