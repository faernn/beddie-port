//! Frame pacing: the title sets a frame interval and waits for each frame
//! to begin. Ours is a clock started by the first interval set, ticking
//! once per interval; the token is the frame number. Each event kind
//! (origin, vblank, flip) happens once per tick, so two waits for the same
//! kind never end on the same tick: the title polls the origin
//! with "token on time-out" (starting its next frame at once) and is paced
//! by a blocking wait for the flip before each present.
//!
//! shortcut: event offsets are ignored (every event is at the tick); tie
//! the clock to presentation if a title paces by them.
#![allow(clippy::not_unsafe_ptr_arg_deref)]

use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use crate::object::{HRESULT, S_FALSE, S_OK, This};

pub mod mip_limits;

/// What a wait returns when its time is up first.
const TIMEOUT: HRESULT = S_FALSE;
/// The frame-origin event: the one that starts frames and makes tokens.
const ORIGIN: u32 = 0;
/// Make the frame's token even if the wait times out (the title starts the
/// frame early).
const TOKEN_ON_TIMEOUT: u32 = 2;
const SIXTIETH: Duration = Duration::from_micros(16_667);
/// Final spin-wait margin before a frame-wait deadline (`1.5 ms`), absorbing
/// Windows `sleep()` timer overshoot (~0.5–1.5 ms) for smooth 30/40/60 FPS cap
/// frame pacing.
const SPIN_MARGIN: Duration = Duration::from_micros(1500);

/// Splits a wait duration into `(coarse_sleep, spin_tail)`: sleeps up to
/// [`SPIN_MARGIN`] before the deadline and spins the remaining tail.
fn sleep_spin_split(wait: Duration) -> (Duration, Duration) {
    if wait.is_zero() {
        return (Duration::ZERO, Duration::ZERO);
    }
    if wait > SPIN_MARGIN {
        (wait - SPIN_MARGIN, SPIN_MARGIN)
    } else {
        (Duration::ZERO, wait)
    }
}

/// Hybrid sleep + `SPIN_MARGIN` spin tail wait; returns immediately when
/// `wait` is zero.
fn sleep_then_spin(wait: Duration) {
    if wait.is_zero() {
        return;
    }
    let Some(deadline) = Instant::now().checked_add(wait) else {
        return;
    };
    let (coarse, _) = sleep_spin_split(wait);
    if !coarse.is_zero() {
        std::thread::sleep(coarse);
    }
    while Instant::now() < deadline {
        std::hint::spin_loop();
    }
}

struct Clock {
    start: Instant,
    interval: Duration,
    /// The tick number at `start` (ticks go on across interval changes).
    first: u64,
}

// Change the cap and restart the clock under the same lock. A concurrent
// SetFrameIntervalX must not restore an interval chosen before an F10 edit.
#[derive(Default)]
struct FrameClock {
    timer: Option<Clock>,
    configured_fps: Option<u32>,
    live: Option<(Duration, u64)>,
    mip_sample: Option<mip_limits::Sample>,
}

static CLOCK: Mutex<FrameClock> = Mutex::new(FrameClock {
    timer: None,
    configured_fps: None,
    live: None,
    mip_sample: None,
});
static FRAME: AtomicU64 = AtomicU64::new(0);
/// When the last frame began, for [`paced_start`].
static LAST_BEGIN: Mutex<Option<Instant>> = Mutex::new(None);

/// Beddie: after a late frame the next one begins a whole interval after it.
/// The title's clock starts it at once instead, to catch up: a 45 ms frame
/// at a 33 ms cap is followed by one of 21 ms, and frame generation shows
/// that as judder. `LARP_EVEN_PACING=0` catches up as before. From Zelbrad's
/// VIda-LARP by way of vodka-rdna 1.4.0 (GPL-3.0-or-later), where it is on.
fn even_pacing() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| {
        let on = !std::env::var("LARP_EVEN_PACING").is_ok_and(|v| matches!(v.trim(), "0" | "off" | "false"));
        tracing::info!(on, "frame pacing: a late frame is followed by a whole one (LARP_EVEN_PACING)");
        on
    })
}

fn paced_start(previous: Option<Instant>, interval: Duration, now: Instant) -> Instant {
    let target = previous.map_or(now, |began| began + interval);
    // Keep small wake-up errors off the next frame, but start over after a late one.
    if now.saturating_duration_since(target) < Duration::from_millis(2) { target } else { now }
}

/// Beddie: while the PC cannot hold the cap, a frame that comes out quicker
/// than the usual one waits for it, so 34, 45, 34, 45 ms no longer alternate.
/// It comes on by itself once over a third of the recent frames are late, and
/// goes off once the cap is held again.
///
/// A frame is held to [`Smooth::TO`] of the median of the game's own last
/// frames, never to more. Other waits answer ours (frame generation paces its
/// pictures by the last frame, Reflex sleeps by it), so a hold above the median
/// would come back as a longer frame and climb. larp-dilih found its game held
/// at 20 fps that way. Below the median each echo is shorter than the last.
///
/// The idea is `PacingMode::Smooth` of larp-more-better v0.5.3, the median and
/// the bound follow `framecap.rs` of RicerBoy/DropItLikeItsHot 1.4.2 (both
/// GPL-3.0-or-later).
struct Smooth {
    /// The share of late frames, over some two seconds.
    late: f64,
    on: bool,
    /// The game's own time of its last frames, in microseconds, as a ring.
    recent: [u32; Smooth::FRAMES],
    next: usize,
    seen: usize,
}

static SMOOTH: Mutex<Smooth> = Mutex::new(Smooth::new());

impl Smooth {
    const FRAMES: usize = 31;
    const TO: f64 = 0.97;

    const fn new() -> Self {
        Smooth { late: 0.0, on: false, recent: [0; Smooth::FRAMES], next: 0, seen: 0 }
    }

    fn median(&self) -> Option<f64> {
        if self.seen < 8 {
            return None;
        }
        let mut sorted = self.recent;
        let sorted = &mut sorted[..self.seen];
        sorted.sort_unstable();
        Some(f64::from(sorted[sorted.len() / 2]))
    }

    /// The interval for the next frame, `work` after the last one began. The
    /// second value says that smoothing just went on or off.
    fn step(&mut self, work: Duration, interval: Duration) -> (Duration, bool) {
        // A load or a pause says nothing of the pace.
        if work > Duration::from_millis(250) {
            return (interval, false);
        }
        let median = self.median();
        self.recent[self.next] = work.as_micros() as u32;
        self.next = (self.next + 1) % Self::FRAMES;
        self.seen = (self.seen + 1).min(Self::FRAMES);
        let late = work > interval + Duration::from_millis(1);
        self.late += (f64::from(u8::from(late)) - self.late) / 60.0;
        let was = self.on;
        self.on = if was { self.late > 0.1 } else { self.late > 0.35 };
        let held = match median {
            Some(median) if self.on => interval.max(Duration::from_micros((median * Self::TO) as u64)),
            _ => interval,
        };
        (held, was != self.on)
    }
}

/// `LARP_SMOOTH_PACING=0` never smooths. It needs [`even_pacing`].
fn smooth_pacing() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| !std::env::var("LARP_SMOOTH_PACING").is_ok_and(|v| matches!(v.trim(), "0" | "off" | "false")))
}

/// The interval the next frame is held to.
fn held_interval(began: Option<Instant>, interval: Duration, now: Instant) -> Duration {
    let Some(began) = began.filter(|_| smooth_pacing()) else { return interval };
    let (held, changed) = SMOOTH.lock().unwrap_or_else(|e| e.into_inner()).step(now.saturating_duration_since(began), interval);
    if changed {
        tracing::info!(held_us = held.as_micros() as u64, "frame pacing: quick frames wait for the usual one while the cap is out of reach; changed (LARP_SMOOTH_PACING)");
    }
    held
}

/// Remember the effective setting at boot without starting the title's clock.
pub fn configure_fps(fps: Option<u32>) {
    clock().configured_fps = fps;
}

/// The cap asked for, the title's own 30 where none is; 0: uncapped.
pub(crate) fn asked_fps() -> u32 {
    clock().configured_fps.unwrap_or(30)
}

/// Apply a live F10 cap immediately, including the title's commit window.
pub fn apply_live_fps(fps: Option<u32>) {
    clock().apply(fps, None, current());
}

/// Returning to the title's own value still needs the brief commit
/// protection, but must not leave a configured cap behind.
pub fn restore_title_fps(fps: Option<u32>) {
    clock().apply(None, fps, current());
}

impl FrameClock {
    fn apply(&mut self, configured: Option<u32>, title: Option<u32>, frame: u64) {
        self.configured_fps = configured;
        let Some(fps) = configured.or(title).filter(|&f| f > 0) else {
            self.live = None;
            return;
        };
        let us = (1_000_000u64 + u64::from(fps) / 2) / u64::from(fps);
        let interval = Duration::from_micros(us);
        // The title reads the previous value just before committing the
        // changed settings block. Absorb stale requests for four frames (#219).
        self.live = Some((interval, frame.saturating_add(4)));
        self.restart(interval);
        tracing::info!(fps, ?interval, "frame interval: applied live frame_rate setting");
    }

    fn restart(&mut self, interval: Duration) {
        // A new interval starts from now, after the last tick handed out.
        let first = LAST.iter().map(|t| t.load(Ordering::Relaxed)).max().unwrap_or(0);
        self.timer = Some(Clock { start: Instant::now(), interval, first });
    }

    fn effective_interval_us(&self, asked_us: u32, frame: u64) -> Duration {
        if let Some((interval, until)) = self.live && frame <= until {
            return interval;
        }
        // Adapted from @Anon0ne's #1073. Series S can request 60 Hz for a
        // configured 40 FPS at boot and on later display commits (#1023).
        match asked_us {
            16_667 if self.configured_fps == Some(40) => Duration::from_micros(25_000),
            0 => SIXTIETH,
            us => Duration::from_micros(u64::from(us)),
        }
    }
}

fn clock() -> std::sync::MutexGuard<'static, FrameClock> {
    CLOCK.lock().unwrap_or_else(|e| e.into_inner())
}

/// Device method: a frame every `length` microseconds. The period is how
/// many intervals a frame may take to reach the display (pipeline depth),
/// not part of the rate.
pub(crate) extern "system" fn set_interval(
    _: This,
    _output: This,
    length: u32,
    _period: u32,
    _flags: u32,
) -> HRESULT {
    let interval = {
        let mut clock = clock();
        let interval = clock.effective_interval_us(length, current());
        clock.restart(interval);
        interval
    };
    tracing::info!(?interval, asked_us = length, "frame interval: asked by the title");
    S_OK
}

/// The clock's interval now (a sixtieth before the title set one).
fn clock_interval() -> Duration {
    clock().timer.as_ref().map_or(SIXTIETH, |c| c.interval)
}

// The title can request 16,667 us even with a higher frame_rate override.
// Measure host headroom without changing its settings or simulation step.
// Only full waits are synthetic. Polls keep their original timeout and
// TOKEN_ON_TIMEOUT behavior, and a successful wait still consumes one tick.
#[cfg(feature = "replay")]
fn diagnostic_wait(unpaced: bool, blocking: bool, wait: Duration) -> Duration {
    if unpaced && blocking { Duration::ZERO } else { wait }
}

#[cfg(feature = "replay")]
fn unpaced() -> bool {
    static ACTIVE: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ACTIVE.get_or_init(|| {
        let active = std::env::var("LARP_REPLAY_UNPACED").as_deref() == Ok("1");
        if active {
            tracing::warn!("CPU diagnostic: bypassing blocking frame-event waits, title simulation unchanged");
        }
        active
    })
}

/// Device method: events are scheduled at every tick.
pub(crate) extern "system" fn schedule(
    _: This,
    _kind: u32,
    _offset: u32,
    _list: *const u8,
    _flags: u32,
) -> HRESULT {
    S_OK
}

/// Frames begun so far (frame waits that ended).
pub fn current() -> u64 {
    FRAME.load(Ordering::Relaxed)
}

/// Per event kind (origin, vblank, flip and later kinds): the last tick a
/// wait for it ended on.
static LAST: [AtomicU64; 3] = [const { AtomicU64::new(0) }; 3];

fn last(kind: u32) -> &'static AtomicU64 {
    &LAST[(kind as usize).min(LAST.len() - 1)]
}

/// The next tick after now and after the last one a wait for `kind` ended
/// on (an event happens once per tick: a wait woken a little early must not
/// let the next one end on the same tick), and how long until it.
fn next_tick(kind: u32) -> (u64, Duration) {
    let mut clock = clock();
    let c = clock.timer.get_or_insert_with(|| Clock {
        start: Instant::now(),
        interval: SIXTIETH,
        first: 0,
    });
    let elapsed = c.start.elapsed().as_nanos();
    let interval = c.interval.as_nanos().max(1);
    let tick =
        (c.first + (elapsed / interval + 1) as u64).max(last(kind).load(Ordering::Relaxed) + 1);
    let at = u128::from(tick - c.first) * interval;
    (
        tick,
        Duration::from_nanos(at.saturating_sub(elapsed) as u64),
    )
}

/// Device method: blocks until the next tick (or the time-out); an origin
/// wait then hands out the new frame's token. Other events keep the token
/// the title passes. Ticks are absolute (start plus whole intervals), so
/// lateness never accumulates.
pub(crate) extern "system" fn wait(
    _: This,
    kind: u32,
    timeout_ms: u32,
    _list: *const u8,
    flags: u32,
    token: *mut u64,
) -> HRESULT {
    larp_tracy::title_thread_name("title: waits for frame events");
    let _zones = crate::submitzones::enter(crate::submitzones::Place::FrameWait);
    let origin = kind == ORIGIN;
    let (mut tick, mut wait) = next_tick(kind);
    let limit = Duration::from_millis(u64::from(timeout_ms));
    // A poll: its time is up before the clock's next tick can come.
    let interval = clock_interval();
    let poll = limit < interval;
    let _timed = crate::framewaits::call(if poll {
        crate::framewaits::Call::EventPoll
    } else {
        crate::framewaits::Call::EventWait
    });
    // A blocking wait for an event that has happened since the last wait
    // for it ended (a frame took longer than a tick) ends at once, on the
    // tick that passed: sleeping on to the next one cost 17 ms of every
    // 730 ms frame (one run: "2.0 frame waits sleeping 16.8 ms"). Polls (a
    // time-out shorter than a tick) answer as before.
    let even = origin && !poll && even_pacing();
    let mut held = interval;
    if even {
        let began = *LAST_BEGIN.lock().unwrap_or_else(|e| e.into_inner());
        let now = Instant::now();
        held = held_interval(began, interval, now);
        wait = paced_start(began, held, now).saturating_duration_since(now);
    } else if limit >= wait
        && tick > last(kind).load(Ordering::Relaxed) + 1
    {
        tick -= 1;
        wait = Duration::ZERO;
    }
    #[cfg(feature = "replay")]
    let wait = diagnostic_wait(unpaced(), !poll, wait);
    let wait_us = wait.min(limit).as_micros() as u64;
    crate::framewaits::slept(wait_us);
    crate::host::note_hitch_us(crate::host::HITCH_FRAME_WAIT, wait_us);
    let hr = if wait > limit {
        sleep_then_spin(limit);
        TIMEOUT
    } else {
        sleep_then_spin(wait);
        last(kind).fetch_max(tick, Ordering::Relaxed);
        if even {
            let mut began = LAST_BEGIN.lock().unwrap_or_else(|e| e.into_inner());
            *began = Some(paced_start(*began, held, Instant::now()));
        }
        S_OK
    };
    #[cfg(feature = "diagnostics")]
    {
        use crate::copystat::{C, add};
        add(C::PaceWaits, 1);
        add(C::PaceUs, wait.min(limit).as_micros() as u64);
    }
    // A frame begun on a time-out takes no tick: its flip still does.
    if origin && (hr == S_OK || flags & TOKEN_ON_TIMEOUT != 0) {
        // Tokens count frames (consecutive), not ticks.
        let frame = FRAME.fetch_add(1, Ordering::Relaxed) + 1;
        // The title's frame as it begins one: the origin event's new token.
        larp_tracy::frame_mark_named!("title frame (origin event)");
        crate::host::tick();
        crate::cardmem::pressure_tick(frame);
        mip_limits::frame();
        crate::stall::start();
        crate::reflex::submit_begin();
        if !token.is_null() {
            // SAFETY: checked non-null; the title passes its token.
            unsafe { token.write(frame) };
        }
    }
    #[cfg(feature = "diagnostics")]
    tracing::trace!(
        kind,
        timeout_ms,
        flags,
        hr,
        tick,
        wait_us = wait.as_micros() as u64,
        frame = current(),
        "frame wait: returned"
    );
    hr
}

/// Device method: no statistics are kept, so none are returned.
pub(crate) extern "system" fn statistics(
    _: This,
    _token: u64,
    _kinds: u32,
    count: *mut u32,
    _out: *mut u8,
) -> HRESULT {
    if !count.is_null() {
        // SAFETY: checked non-null.
        unsafe { count.write(0) };
    }
    S_OK
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(feature = "replay")]
    #[test]
    fn unpaced_probe_leaves_poll_timeouts_and_normal_waits_alone() {
        for wait in [Duration::ZERO, Duration::from_nanos(100), SIXTIETH, Duration::from_secs(2)] {
            assert_eq!(diagnostic_wait(false, false, wait), wait);
            assert_eq!(diagnostic_wait(false, true, wait), wait);
            assert_eq!(diagnostic_wait(true, false, wait), wait);
            assert_eq!(diagnostic_wait(true, true, wait), Duration::ZERO);
        }
    }

    #[test]
    fn smoothing_comes_on_when_the_cap_is_out_of_reach_and_goes_again() {
        let cap = Duration::from_micros(33_333);
        let ms = |m: u64| Duration::from_millis(m);
        let mut s = Smooth::new();
        // Held, with a late frame now and then: never on.
        for n in 0..600 {
            assert_eq!(s.step(if n % 10 == 0 { ms(40) } else { ms(28) }, cap), (cap, false), "frame {n}");
        }
        // Out of reach: on, and held just under the usual frame.
        let mut held = cap;
        for n in 0..300 {
            held = s.step([ms(36), ms(40), ms(45)][n % 3], cap).0;
        }
        assert!(s.on);
        assert_eq!(held, Duration::from_micros(38_800));
        // A load changes nothing.
        let before = (s.late, s.seen, s.next);
        assert_eq!(s.step(ms(900), cap), (cap, false));
        assert_eq!((s.late, s.seen, s.next), before);
        // The cap is held again: off.
        for _ in 0..300 {
            held = s.step(ms(25), cap).0;
        }
        assert!(!s.on);
        assert_eq!(held, cap);
    }

    /// Frame generation and Reflex answer a hold with a wait of their own, which
    /// looks like the game's time. The pace must come back down all the same.
    #[test]
    fn a_hold_that_comes_back_as_frame_time_never_climbs() {
        let cap = Duration::from_micros(33_333);
        let own = Duration::from_millis(36);
        let mut s = Smooth::new();
        let mut held = cap;
        // A heavy scene, then the game would take 36 ms but each frame lasts
        // at least as long as the last one was held.
        for _ in 0..120 {
            held = s.step(Duration::from_millis(60), cap).0;
        }
        assert!(held > Duration::from_millis(55));
        for _ in 0..900 {
            let next = s.step(own.max(held), cap).0;
            assert!(next <= held.max(own), "{next:?} after {held:?}");
            held = next;
        }
        assert!(held <= own, "{held:?}");
    }

    #[test]
    fn a_late_frame_is_followed_by_a_whole_one_and_small_errors_do_not_add_up() {
        let ms = Duration::from_millis;
        let start = Instant::now();
        assert_eq!(paced_start(None, SIXTIETH, start), start);
        // Woken 1 ms late: the next frame is still due on the old beat.
        assert_eq!(paced_start(Some(start), ms(33), start + ms(34)), start + ms(33));
        // Early: not before its time.
        assert_eq!(paced_start(Some(start), ms(33), start + ms(20)), start + ms(33));
        // 12 ms late: the beat starts over there, with no short frame after.
        let late = start + ms(45);
        assert_eq!(paced_start(Some(start), ms(33), late), late);
        assert_eq!(paced_start(Some(late), ms(33), late + ms(5)), late + ms(33));
    }

    #[test]
    fn sleep_spin_split_keeps_zero_overhead_and_caps_spin_tail_at_1500us() {
        assert_eq!(sleep_spin_split(Duration::ZERO), (Duration::ZERO, Duration::ZERO));
        assert_eq!(
            sleep_spin_split(Duration::from_micros(500)),
            (Duration::ZERO, Duration::from_micros(500))
        );
        assert_eq!(
            sleep_spin_split(Duration::from_micros(1500)),
            (Duration::ZERO, Duration::from_micros(1500))
        );
        assert_eq!(
            sleep_spin_split(Duration::from_micros(1501)),
            (Duration::from_micros(1), Duration::from_micros(1500))
        );
        assert_eq!(
            sleep_spin_split(SIXTIETH),
            (Duration::from_micros(16_667 - 1500), Duration::from_micros(1500))
        );

        let t0 = Instant::now();
        sleep_then_spin(Duration::ZERO);
        assert!(t0.elapsed() < Duration::from_millis(5));

        sleep_then_spin(Duration::MAX);
    }

    #[test]
    fn live_fps_override_absorbs_stale_title_set_interval_during_commit() {
        let mut clock = FrameClock::default();
        clock.apply(Some(60), None, 100);
        assert_eq!(clock.effective_interval_us(33_333, 100), SIXTIETH);
        clock.apply(Some(30), None, 100);
        assert_eq!(clock.effective_interval_us(16_667, 104), Duration::from_micros(33_333));
        assert_eq!(clock.effective_interval_us(25_000, 105), Duration::from_millis(25));
    }

    #[test]
    fn configured_40_corrects_only_the_reported_interval_at_boot_and_later() {
        let clock = FrameClock { configured_fps: Some(40), ..Default::default() };
        assert!(clock.timer.is_none());
        assert_eq!(clock.effective_interval_us(16_667, 0), Duration::from_millis(25));
        assert_eq!(clock.effective_interval_us(0, 1), SIXTIETH);
        for us in [8_333, 16_666, 20_000, 25_000, 33_333, 50_000] {
            assert_eq!(clock.effective_interval_us(us, 100), Duration::from_micros(u64::from(us)));
        }
        assert_eq!(clock.effective_interval_us(16_667, 200), Duration::from_millis(25));
        for configured_fps in [None, Some(0), Some(20), Some(30), Some(45), Some(60)] {
            let clock = FrameClock { configured_fps, ..Default::default() };
            assert_eq!(clock.effective_interval_us(16_667, 0), SIXTIETH);
        }
    }

    #[test]
    fn live_40_survives_display_commits_until_changed_or_cleared() {
        let mut clock = FrameClock::default();
        clock.apply(Some(40), None, 100);
        assert_eq!(clock.timer.as_ref().unwrap().interval, Duration::from_millis(25));
        assert_eq!(clock.effective_interval_us(33_333, 104), Duration::from_millis(25));
        assert_eq!(clock.effective_interval_us(33_333, 105), Duration::from_micros(33_333));
        assert_eq!(clock.effective_interval_us(16_667, 200), Duration::from_millis(25));
        clock.apply(Some(60), None, 201);
        assert_eq!(clock.effective_interval_us(25_000, 201), SIXTIETH);
        assert_eq!(clock.effective_interval_us(16_667, 300), SIXTIETH);
        clock.apply(Some(40), None, 301);
        clock.apply(None, None, 302);
        assert_eq!(clock.effective_interval_us(16_667, 302), SIXTIETH);
        clock.apply(Some(40), None, 303);
        clock.apply(None, Some(40), 304);
        assert_eq!(clock.effective_interval_us(16_667, 304), Duration::from_millis(25));
        assert_eq!(clock.effective_interval_us(16_667, 309), SIXTIETH);
    }
}
