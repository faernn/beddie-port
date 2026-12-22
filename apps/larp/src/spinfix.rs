//! Two waits of the title that hold a processor (`LARP_TTAS_SPINFIX=1`, off
//! as delivered), from larp-more-better af6892c (GPL-3.0-or-later).
//!
//! The title's recursive lock tries `lock cmpxchg` again and again, up to a
//! thousand times, before it sleeps: every try takes the lock's cache line
//! from its holder, and without `PAUSE` the other thread of the core gets
//! nothing. Its job queue's pop retries without `PAUSE` too. Both do here
//! what they did there, but read before they try and pause between reads.
//!
//! Of the original's three sites the frame heap's allocator is left as the
//! title has it: that one saves divisions and waits for nothing.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

use larp_game::hooks::SpinFixes;

const OPTION: &str = "LARP_TTAS_SPINFIX";
/// A lock's owner word: the thread in the high dword (all ones: nobody).
const FREE: u64 = 0xFFFF_FFFF_0000_0000;
/// The most reads before the title's own sleep.
const MOST_READS: u32 = 1024;
const SLOTS: u32 = 0x800;

struct State {
    fixes: SpinFixes,
    base: usize,
    tls: Option<u32>,
}

static STATE: OnceLock<State> = OnceLock::new();

fn asked(value: Option<&str>) -> bool {
    value.is_some_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "on" | "true" | "yes"))
}

/// The thread's id as the title takes it: from its TLS block, or asked for and kept there.
fn thread_id(state: &State) -> u32 {
    // SAFETY: the image's own `GetCurrentThreadId` thunk, which takes nothing.
    let ask: extern "system" fn() -> u32 = unsafe { std::mem::transmute(state.base + state.fixes.thread_id) };
    let Some(index) = state.tls else { return ask() };
    let blocks: *const usize;
    // SAFETY: `ThreadLocalStoragePointer` in this thread's TEB.
    unsafe { std::arch::asm!("mov {}, gs:[0x58]", out(reg) blocks, options(nostack, readonly, preserves_flags)) };
    if blocks.is_null() {
        return ask();
    }
    // SAFETY: the array holds a block for each index the loader gave out, the title's among them.
    let block = unsafe { *blocks.add(index as usize) };
    if block == 0 {
        return ask();
    }
    let kept = (block + state.fixes.tls_thread_id_at) as *mut u32;
    // SAFETY: the title's own field in this thread's block.
    unsafe {
        if *kept == u32::MAX {
            *kept = ask();
        }
        *kept
    }
}

/// Takes the lock at `lock` for `thread`.
///
/// # Safety
/// `lock` is a live lock of the title's (20h bytes, its owner word first).
unsafe fn take(lock: usize, thread: u32, slow_wait: impl Fn(usize, u32, u64) -> u64) {
    // SAFETY: the lock's fields, by contract; the count is written by its owner alone.
    let (owner, count, tries) =
        unsafe { (&*(lock as *const AtomicU64), (lock + 0x10) as *mut u32, *((lock + 0x1C) as *const u32)) };
    let mine = u64::from(thread) << 32 | 1;
    let mut seen = owner.load(Ordering::Relaxed);
    if (seen >> 32) as u32 == thread {
        // SAFETY: held by this thread.
        unsafe { *count = (*count).wrapping_add(1) };
        return;
    }
    let mut reads = tries.min(MOST_READS);
    let mut pauses = 1;
    loop {
        if seen == FREE {
            match owner.compare_exchange(FREE, mine, Ordering::Acquire, Ordering::Relaxed) {
                Ok(_) => {
                    // SAFETY: held by this thread from here on.
                    unsafe { *count = 1 };
                    return;
                }
                Err(now) => seen = now,
            }
        } else if reads != 0 {
            reads -= 1;
            for _ in 0..pauses {
                std::hint::spin_loop();
            }
            pauses = (pauses * 2).min(4);
            seen = owner.load(Ordering::Relaxed);
        } else {
            // The low byte alone is the answer.
            if slow_wait(lock, thread, seen) as u8 != 0 {
                return;
            }
            seen = owner.load(Ordering::Relaxed);
        }
    }
}

extern "system" fn lock_hook(lock: usize) {
    // Set before the hook is placed.
    let Some(state) = STATE.get() else { return };
    // SAFETY: the title's own wait, as the lock calls it.
    let slow_wait: extern "system" fn(usize, u32, u64) -> u64 =
        unsafe { std::mem::transmute(state.base + state.fixes.slow_wait) };
    // SAFETY: the lock the title passed.
    unsafe { take(lock, thread_id(state), |l, t, o| slow_wait(l, t, o)) }
}

/// Takes a job from the queue at `queue`, 0 if it has none: the next place
/// at +4, a turn per slot from +8, the jobs from +2008h.
extern "system" fn pop_hook(queue: usize) -> u64 {
    // SAFETY: the queue the title passed.
    let next = unsafe { &*((queue + 4) as *const AtomicU32) };
    let mut at = next.load(Ordering::Relaxed);
    loop {
        let slot = (at & (SLOTS - 1)) as usize;
        // SAFETY: one of the queue's slots.
        let turn = unsafe { &*((queue + 8) as *const AtomicU32).add(slot) };
        let ahead = turn.load(Ordering::Acquire).wrapping_sub(at.wrapping_add(1)) as i32;
        if ahead < 0 {
            return 0;
        }
        if ahead == 0 {
            match next.compare_exchange_weak(at, at.wrapping_add(1), Ordering::AcqRel, Ordering::Relaxed) {
                Ok(_) => {
                    // SAFETY: the slot is this thread's until its turn is stored.
                    let job = unsafe { *((queue + 0x2008) as *const u64).add(slot) };
                    turn.store(at.wrapping_add(SLOTS), Ordering::Release);
                    return job;
                }
                Err(now) => at = now,
            }
        } else {
            at = next.load(Ordering::Relaxed);
        }
        std::hint::spin_loop();
    }
}

/// Puts both in place in the image at `base`, where asked. Call before the
/// title runs, after every hook that compares the lock's first bytes.
pub fn install(blake3_hex: &str, base: usize) {
    if !asked(std::env::var(OPTION).ok().as_deref()) {
        return;
    }
    let Some(fixes) = larp_game::hooks::hooks(blake3_hex).and_then(|h| h.spin_fixes) else {
        tracing::warn!("hook: none for this build ({OPTION})");
        return;
    };
    if STATE.set(State { fixes, base, tls: larp_loader::title_tls_index() }).is_err() {
        return;
    }
    for (what, at, hook) in [
        ("lock", fixes.lock, lock_hook as *const () as usize),
        ("job queue", fixes.pop, pop_hook as *const () as usize),
    ] {
        // SAFETY: the table is for this exact image, mapped at `base`, and no
        // title code runs yet; each hook does what the function did.
        match unsafe { larp_loader::replace(base + at.rva, at.entry, hook) } {
            Ok(()) => tracing::info!("hook: the title's {what} pauses while it waits ({OPTION})"),
            Err(e) => tracing::warn!("hook: the title's {what} is as it was ({OPTION}): {e}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[repr(C, align(8))]
    struct Lock {
        owner: AtomicU64,
        other: u64,
        count: u32,
        pad: [u32; 2],
        tries: u32,
    }

    fn lock(owner: u64, tries: u32) -> Lock {
        Lock { owner: AtomicU64::new(owner), other: 0, count: 0, pad: [0; 2], tries }
    }

    #[test]
    fn off_unless_asked() {
        assert!(!asked(None) && !asked(Some("")) && !asked(Some("0")));
        assert!(asked(Some("1")) && asked(Some(" ON ")));
    }

    #[test]
    fn a_free_lock_is_taken_and_taken_again_by_its_holder() {
        let mut l = lock(FREE, 1000);
        let at = &raw mut l as usize;
        for n in 1..=3 {
            // SAFETY: a lock of the title's layout.
            unsafe { take(at, 42, |_, _, _| unreachable!()) };
            assert_eq!((l.owner.load(Ordering::Relaxed), l.count), (42 << 32 | 1, n));
        }
    }

    #[test]
    fn a_held_lock_goes_to_the_titles_wait_and_is_tried_again_after_it() {
        let mut l = lock(99 << 32 | 1, 3);
        let at = &raw mut l as usize;
        let calls = std::cell::Cell::new(0);
        let owner = &l.owner;
        // SAFETY: a lock of the title's layout.
        unsafe {
            take(at, 7, |_, thread, seen| {
                calls.set(calls.get() + 1);
                assert_eq!((thread, seen), (7, 99 << 32 | 1));
                // Woken without it the first two times, then it is free.
                if calls.get() == 3 {
                    owner.store(FREE, Ordering::Release);
                }
                0xFF00
            });
        }
        assert_eq!((calls.get(), l.owner.load(Ordering::Relaxed), l.count), (3, 7 << 32 | 1, 1));
        // The wait hands the lock over itself: nothing is written after it.
        let mut l = lock(99 << 32 | 1, 0);
        // SAFETY: as above.
        unsafe { take(&raw mut l as usize, 7, |_, _, _| 1) };
        assert_eq!(l.count, 0);
    }

    #[test]
    fn one_thread_at_a_time_holds_the_lock() {
        let l = lock(FREE, 1000);
        let at = &raw const l as usize;
        let total = std::cell::UnsafeCell::new(0u64);
        let total_at = total.get() as usize;
        std::thread::scope(|s| {
            for t in 1..=4u32 {
                s.spawn(move || {
                    for _ in 0..20_000 {
                        // SAFETY: a lock of the title's layout; the sum is the holder's alone.
                        unsafe {
                            take(at, t, |_, _, _| {
                                std::thread::yield_now();
                                0
                            });
                            *(total_at as *mut u64) += 1;
                            (*(at as *const AtomicU64)).store(FREE, Ordering::Release);
                        }
                    }
                });
            }
        });
        assert_eq!(total.into_inner(), 80_000);
    }

    #[test]
    fn every_job_is_taken_once_and_an_empty_queue_gives_none() {
        // A queue with all its slots filled: each slot's turn is its place and one.
        let mut words = vec![0u64; (0x2008 + SLOTS as usize * 8) / 8];
        let at = words.as_mut_ptr() as usize;
        for i in 0..SLOTS {
            // SAFETY: inside the buffer.
            unsafe {
                *((at + 8) as *mut u32).add(i as usize) = i + 1;
                *((at + 0x2008) as *mut u64).add(i as usize) = u64::from(i) + 1;
            }
        }
        let mut jobs: Vec<u64> = std::thread::scope(|s| {
            let threads: Vec<_> = (0..4)
                .map(|_| s.spawn(move || std::iter::from_fn(|| Some(pop_hook(at)).filter(|&j| j != 0)).collect::<Vec<_>>()))
                .collect();
            threads.into_iter().flat_map(|t| t.join().unwrap()).collect()
        });
        jobs.sort_unstable();
        assert!(jobs.into_iter().eq(1..=u64::from(SLOTS)));
        assert_eq!(pop_hook(at), 0);
        // A taken slot waits for the next round.
        // SAFETY: inside the buffer.
        assert_eq!(unsafe { *((at + 8) as *const u32) }, SLOTS);
    }

    #[test]
    fn the_lock_is_the_one_the_other_hooks_call() {
        let h = larp_game::hooks::hooks("b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93").unwrap();
        let (f, r) = (h.spin_fixes.unwrap(), h.range_allocator.unwrap());
        assert_eq!(f.lock.rva, r.lock.rva);
        assert!(f.lock.entry.starts_with(r.lock.entry));
        assert!([f.lock, f.pop].iter().all(|f| f.entry.len() >= 5));
    }
}
