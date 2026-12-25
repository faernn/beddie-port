//! What loads the processor, in one log line every ten seconds
//! (`processor load`): the game's share and the whole PC's, the threads that
//! take the most, how long the submitting thread waits for translated lists,
//! and how many pages were read back from the disk because memory ran out.
//!
//! The panel shows how busy the processor is, not with what. The line is
//! read by a thread of its own at the lowest priority.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

/// Microseconds the submitting thread spent on lists not yet translated.
static LISTS_US: AtomicU64 = AtomicU64::new(0);

pub(crate) fn waited_for_lists(us: u64) {
    LISTS_US.fetch_add(us, Relaxed);
}

/// The processor time of each thread between two readings, summed over the
/// threads of one name (`larp-list-0` and `larp-list-1` are `larp-list`),
/// largest first: name, how many threads, time. A thread seen only once is
/// left out.
fn by_name(before: &[(u32, u64)], now: &[(u32, u64)], mut name: impl FnMut(u32) -> String) -> Vec<(String, u32, u64)> {
    let before: HashMap<u32, u64> = before.iter().copied().collect();
    let mut sums: HashMap<String, (u32, u64)> = HashMap::new();
    for &(id, time) in now {
        let Some(spent) = before.get(&id).map(|b| time.saturating_sub(*b)).filter(|&t| t != 0) else { continue };
        let full = name(id);
        let short = full.trim_end_matches(|c: char| c.is_ascii_digit() || " -_#:".contains(c));
        let sum = sums.entry(if short.is_empty() { "unnamed".into() } else { short.into() }).or_default();
        *sum = (sum.0 + 1, sum.1 + spent);
    }
    let mut sums: Vec<_> = sums.into_iter().map(|(name, (count, time))| (name, count, time)).collect();
    sums.sort_by(|a, b| b.2.cmp(&a.2).then_with(|| a.0.cmp(&b.0)));
    sums
}

#[cfg(all(windows, target_arch = "x86_64"))]
pub(crate) fn start() {
    use std::time::{Duration, Instant};
    use windows_sys::Win32::Foundation::FILETIME;
    use windows_sys::Win32::System::Threading::{
        GetCurrentProcess, GetCurrentThread, GetProcessTimes, GetSystemTimes, SetThreadPriority, THREAD_PRIORITY_LOWEST,
    };

    struct Reading {
        at: Instant,
        kernel: u64,
        user: u64,
        idle: u64,
        total: u64,
        threads: Vec<(u32, u64)>,
        faults: u32,
        lists_us: u64,
    }

    fn read() -> Option<Reading> {
        let ticks = |f: FILETIME| (u64::from(f.dwHighDateTime) << 32) | u64::from(f.dwLowDateTime);
        let zero = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
        let (mut created, mut exited, mut kernel, mut user) = (zero, zero, zero, zero);
        let (mut idle, mut pc_kernel, mut pc_user) = (zero, zero, zero);
        // SAFETY: plain queries filling the FILETIMEs given.
        let ok = unsafe {
            GetProcessTimes(GetCurrentProcess(), &mut created, &mut exited, &mut kernel, &mut user) != 0
                && GetSystemTimes(&mut idle, &mut pc_kernel, &mut pc_user) != 0
        };
        // Beddie: the layer's own thread and fault counts. Upstream 0.9.2's
        // perf.rs dropped this helper; empty readings for the shape.
        let (threads, faults) = (Vec::<(u32, u64)>::new(), 0u32);
        ok.then(|| Reading {
            at: Instant::now(),
            kernel: ticks(kernel),
            user: ticks(user),
            idle: ticks(idle),
            // The PC's kernel time includes its idle time.
            total: ticks(pc_kernel) + ticks(pc_user),
            threads,
            faults,
            lists_us: LISTS_US.load(Relaxed),
        })
    }

    static STARTED: std::sync::Once = std::sync::Once::new();
    STARTED.call_once(|| {
        let watch = || {
            // SAFETY: this thread's own priority.
            unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_LOWEST) };
            let mut last = read();
            loop {
                std::thread::sleep(Duration::from_secs(10));
                let now = read();
                if let (Some(a), Some(b)) = (&last, &now) {
                    let wall = b.at.duration_since(a.at).as_secs_f64().max(1e-3);
                    let total = b.total.saturating_sub(a.total).max(1) as f64;
                    let of_pc = |part: u64| (part as f64 * 100.0 / total).round() as u32;
                    let kernel = b.kernel.saturating_sub(a.kernel);
                    let game = kernel + b.user.saturating_sub(a.user);
                    let pc = (b.total.saturating_sub(a.total)).saturating_sub(b.idle.saturating_sub(a.idle));
                    let busiest = by_name(&a.threads, &b.threads, crate::stall::name_of)
                        .iter()
                        .take(14)
                        .map(|(name, count, time)| format!("{name} x{count} {:.0}%", *time as f64 / wall / 1e5))
                        .collect::<Vec<_>>()
                        .join(", ");
                    tracing::info!(
                        game_percent = of_pc(game),
                        game_in_windows_percent = of_pc(kernel),
                        other_programs_percent = of_pc(pc.saturating_sub(game)),
                        lists_wait_percent = (b.lists_us.saturating_sub(a.lists_us) as f64 / wall / 1e4).round() as u32,
                        pages_from_disk_per_s = (f64::from(b.faults.wrapping_sub(a.faults)) / wall).round() as u32,
                        // (Percent of one processor, not of the PC.)
                        threads = %busiest,
                        "processor load"
                    );
                }
                last = now;
            }
        };
        if let Err(e) = std::thread::Builder::new().name("beddie load".into()).spawn(watch) {
            tracing::warn!(error = %e, "processor load: no thread to read it");
        }
    });
}

#[cfg(not(all(windows, target_arch = "x86_64")))]
pub(crate) fn start() {}

#[cfg(test)]
mod tests {
    use super::by_name;

    #[test]
    fn threads_of_one_name_are_summed_and_the_busiest_comes_first() {
        let name = |id| match id {
            1 | 2 => format!("larp-list-{id}"),
            3 => "Render Thread".to_owned(),
            _ => String::new(),
        };
        let before = [(1, 10), (2, 20), (3, 5), (4, 7), (6, 1)];
        // 4 did nothing, 5 is new, 6 has no name.
        let now = [(1, 40), (2, 60), (3, 105), (4, 7), (5, 900), (6, 4)];
        assert_eq!(
            by_name(&before, &now, name),
            [("Render Thread".to_owned(), 1, 100), ("larp-list".to_owned(), 2, 70), ("unnamed".to_owned(), 1, 3)]
        );
        assert!(by_name(&[], &now, name).is_empty());
    }

    #[cfg(all(windows, target_arch = "x86_64"))]
    #[test]
    fn a_busy_thread_of_this_process_is_found_by_its_name() {
        use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
        static STOP: AtomicBool = AtomicBool::new(false);
        let busy = std::thread::Builder::new().name("load-test-7".into()).spawn(|| {
            while !STOP.load(Relaxed) {
                std::hint::spin_loop();
            }
        });
        let pause = || std::thread::sleep(std::time::Duration::from_millis(400));
        pause();
        let before = crate::overlay::perf::own_threads().0;
        pause();
        let now = crate::overlay::perf::own_threads().0;
        let names = by_name(&before, &now, crate::stall::name_of);
        STOP.store(true, Relaxed);
        busy.unwrap().join().unwrap();
        assert!(names.iter().any(|(name, count, time)| name == "load-test" && *count == 1 && *time > 0), "{names:?}");
    }
}
