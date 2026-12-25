//! Where every thread is: `LARP_STACKS=<seconds>[,<seconds>...]` prints
//! each thread's unwound stack as `module+rva` that many seconds after
//! [`dump_stacks_on_schedule`], to find what a title waits on. For a long
//! frame, [`sample_stacks`] keeps every thread's stack and prints the kept
//! ones at the frame's end, a thread that stands where the sample before
//! had it by its id alone (the sampler of the layer's hitch watcher;
//! adapted from clancy-larp 2.1.0 `stacks.rs`, GPL-3.0-or-later).

use std::ffi::c_void;

use windows_sys::Wdk::System::Threading::{
    NtQueryInformationThread, ThreadBasicInformation, ThreadQuerySetWin32StartAddress,
};
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE, LocalFree};
use windows_sys::Win32::System::Diagnostics::Debug::{
    CONTEXT, CONTEXT_FULL_AMD64, GetThreadContext,
};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, TH32CS_SNAPTHREAD, THREADENTRY32, Thread32First, Thread32Next,
};
use windows_sys::Win32::System::Threading::{
    GetCurrentProcessId, GetCurrentThreadId, GetThreadDescription, OpenThread, ResumeThread,
    SuspendThread, THREAD_GET_CONTEXT, THREAD_QUERY_INFORMATION, THREAD_SUSPEND_RESUME,
};

use crate::crash::{MAX_FRAMES, locate, unwind_into};

/// Reads `LARP_STACKS` and, if set, starts a thread that prints every
/// thread's stack at each listed time (seconds from now).
pub fn dump_stacks_on_schedule() {
    let Ok(list) = std::env::var("LARP_STACKS") else {
        return;
    };
    let mut times: Vec<f64> = list
        .split(',')
        .filter_map(|t| t.trim().parse().ok())
        .collect();
    times.sort_by(f64::total_cmp);
    let start = std::time::Instant::now();
    std::thread::spawn(move || {
        for t in times {
            let at = std::time::Duration::from_secs_f64(t.max(0.0));
            std::thread::sleep(at.saturating_sub(start.elapsed()));
            dump_stacks();
        }
    });
}

/// `THREAD_BASIC_INFORMATION` (ntddk).
#[repr(C)]
struct BasicInfo {
    exit_status: i32,
    teb: *const usize,
    client_id: [usize; 2],
    affinity: usize,
    priority: i32,
    base_priority: i32,
}

/// `GetThreadContext` wants a 16-byte aligned context.
#[repr(C, align(16))]
struct Aligned(CONTEXT);

/// Logs every other thread's stack, each as soon as it is taken: the
/// process may end before the last. Each thread is suspended only while
/// its context is read and unwound into a buffer allocated beforehand (it
/// may hold the heap lock).
pub fn dump_stacks() {
    walk(|count| tracing::info!("larp: stacks of {count} threads"), |stack| print(&stack));
}

/// A thread's stack as [`frames_of`] found it.
struct Stack {
    id: u32,
    name: String,
    start: usize,
    /// Current and base.
    priority: (i32, i32),
    frames: Vec<u64>,
}

/// With a line that says how many: takes every other thread's stack and
/// gives it to `each` as it is taken.
fn walk(begin: impl FnOnce(usize), mut each: impl FnMut(Stack)) {
    // SAFETY: plain queries and a snapshot of this process's threads.
    let (me, process, snapshot) = unsafe {
        (
            GetCurrentThreadId(),
            GetCurrentProcessId(),
            CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0),
        )
    };
    if snapshot == INVALID_HANDLE_VALUE {
        return;
    }
    let mut ids = Vec::new();
    // SAFETY: zeroed is a valid THREADENTRY32; its size is set before use.
    let mut entry: THREADENTRY32 = unsafe { std::mem::zeroed() };
    entry.dwSize = size_of::<THREADENTRY32>() as u32;
    // SAFETY: `snapshot` is open; `entry` is sized.
    let mut more = unsafe { Thread32First(snapshot, &mut entry) } != 0;
    while more {
        if entry.th32OwnerProcessID == process && entry.th32ThreadID != me {
            ids.push(entry.th32ThreadID);
        }
        // SAFETY: as above.
        more = unsafe { Thread32Next(snapshot, &mut entry) } != 0;
    }
    // SAFETY: we opened it.
    unsafe { CloseHandle(snapshot) };
    begin(ids.len());
    for id in ids {
        // SAFETY: opens a thread of our own process.
        let thread = unsafe {
            OpenThread(
                THREAD_SUSPEND_RESUME | THREAD_GET_CONTEXT | THREAD_QUERY_INFORMATION,
                0,
                id,
            )
        };
        if thread.is_null() {
            continue;
        }
        let (frames, priority) = frames_of(thread);
        each(Stack {
            id,
            name: name_of(thread),
            start: start_of(thread),
            priority,
            frames,
        });
        // SAFETY: we opened it.
        unsafe { CloseHandle(thread) };
    }
}

fn print(s: &Stack) {
    let mut out = format!(
        "  thread {} \"{}\" start {} priority {} (base {})",
        s.id,
        s.name,
        locate(s.start),
        s.priority.0,
        s.priority.1
    );
    for (i, &pc) in s.frames.iter().enumerate() {
        out.push_str(&format!("\n    #{i:<2} {}", locate(pc as usize)));
    }
    tracing::info!("{out}");
}

/// Whether thread `now` has the very stack it had in the sample `before`.
fn stands(now: &Stack, before: &[Stack]) -> bool {
    before.iter().any(|b| b.id == now.id && b.frames == now.frames)
}

/// With a line that says when: takes every other thread's stack and keeps
/// it. With `None`: logs what was kept, each sample under its line, a
/// thread that stands where the sample before had it by its id alone.
/// Naming the places takes longer than the stop being looked at, so that
/// part waits for the frame's end.
pub fn sample_stacks(when: Option<String>) {
    static KEPT: std::sync::Mutex<Vec<(String, Vec<Stack>)>> = std::sync::Mutex::new(Vec::new());
    if let Some(when) = when {
        let mut stacks = Vec::new();
        walk(|_| (), |s| stacks.push(s));
        KEPT.lock().unwrap_or_else(|e| e.into_inner()).push((when, stacks));
        return;
    }
    let kept = std::mem::take(&mut *KEPT.lock().unwrap_or_else(|e| e.into_inner()));
    for (i, (when, stacks)) in kept.iter().enumerate() {
        tracing::info!("hitch stacks: {when}: stacks of {} threads", stacks.len());
        let before = i.checked_sub(1).map(|b| &kept[b].1[..]).unwrap_or_default();
        let (same, moved): (Vec<_>, Vec<_>) = stacks.iter().partition(|s| stands(s, before));
        moved.into_iter().for_each(print);
        if !same.is_empty() {
            let ids: Vec<String> = same.iter().map(|s| s.id.to_string()).collect();
            tracing::info!("  as before: {}", ids.join(" "));
        }
    }
}

/// The thread's frames and its current and base scheduling priority (0-31).
fn frames_of(thread: HANDLE) -> (Vec<u64>, (i32, i32)) {
    let mut frames = Vec::with_capacity(MAX_FRAMES);
    let mut info: BasicInfo = BasicInfo {
        exit_status: 0,
        teb: std::ptr::null(),
        client_id: [0; 2],
        affinity: 0,
        priority: 0,
        base_priority: 0,
    };
    // SAFETY: writes `info`, whose layout and size are the system's.
    let status = unsafe {
        NtQueryInformationThread(
            thread,
            ThreadBasicInformation,
            (&raw mut info).cast(),
            size_of::<BasicInfo>() as u32,
            std::ptr::null_mut(),
        )
    };
    if status != 0 || info.teb.is_null() {
        return (frames, (0, 0));
    }
    // SAFETY: the TEB of a live thread of this process: its NT_TIB holds
    // the stack base at +8 and the stack limit at +0x10.
    let (high, low) = unsafe { (info.teb.add(1).read(), info.teb.add(2).read()) };
    // SAFETY: zeroed is a valid CONTEXT.
    let mut context = Aligned(unsafe { std::mem::zeroed() });
    context.0.ContextFlags = CONTEXT_FULL_AMD64;
    // SAFETY: suspends, reads and resumes a thread that is not this one;
    // nothing between suspend and resume allocates or takes a lock the
    // thread could hold besides the unwinder's own.
    unsafe {
        if SuspendThread(thread) == u32::MAX {
            return (frames, (info.priority, info.base_priority));
        }
        if GetThreadContext(thread, &mut context.0) != 0 {
            unwind_into(context.0, low, high, &mut frames);
        }
        ResumeThread(thread);
    }
    (frames, (info.priority, info.base_priority))
}

fn start_of(thread: HANDLE) -> usize {
    let mut start = 0usize;
    // SAFETY: writes one pointer-sized start address.
    unsafe {
        NtQueryInformationThread(
            thread,
            ThreadQuerySetWin32StartAddress,
            (&raw mut start).cast(),
            size_of::<usize>() as u32,
            std::ptr::null_mut(),
        )
    };
    start
}

fn name_of(thread: HANDLE) -> String {
    let mut name = std::ptr::null_mut();
    // SAFETY: the system allocates the string; we free it with LocalFree.
    unsafe {
        if GetThreadDescription(thread, &mut name) < 0 || name.is_null() {
            return String::new();
        }
        let len = (0..).take_while(|&i| *name.add(i) != 0).count();
        let text = String::from_utf16_lossy(std::slice::from_raw_parts(name, len));
        LocalFree(name.cast::<c_void>());
        text
    }
}
