//! Beddie: `insertq` with its two immediates done in native code after the
//! first time it faults at a place.
//!
//! The title uses SSE4a's `insertq` (the console's processor has it) in code
//! that runs every frame. An Intel processor has no SSE4a: each execution is
//! an illegal-instruction exception that [`super::emulate`] does in
//! software, microseconds each, thousands a second. Here the first fault at a
//! place writes a few instructions of SSE2 that do the same work into a page
//! of ours (a "thunk"), and the `insertq` becomes a `jmp` to it; the thunk
//! jumps back after it. That place never faults again.
//!
//! - Only a place that faulted is changed: the processor ran an instruction
//!   there, so its start is certain. Nothing is searched for.
//! - Its bytes change in one compare-exchange of the aligned 8 or 16 bytes
//!   that hold them, so a thread running that code sees the old instruction
//!   or the jump, never a mix. A thread that faulted on the old one and then
//!   finds the jump resumes at the same address ([`patched`]).
//! - The thunk does what the emulator does: the field replaced, the high
//!   quadword zeroed, every other register and the flags left as they were.
//!   Its scratch XMM register is kept in 16 bytes it takes off the stack.
//! - Anything that cannot be had (an instruction across a 16-byte line, a
//!   thunk page out of `jmp` reach, a page not executable, the table full)
//!   leaves the place emulated as before, and it is not tried again.
//! - The thunks have no unwind data: a stack walk taken inside one (a crash
//!   report on that thread at that instant) reads one frame wrong. The
//!   clzero thunks of [`super`] are the same.
//!
//! `LARP_PATCH_INSERTQ=0` turns it off.
//!
//! Written for Beddie 2.0. The idea is the one larp-more-better and Tequila
//! ship ("insertq done natively"); none of their code is used.

use std::sync::Mutex;
use std::sync::atomic::{AtomicU8, AtomicU64, AtomicUsize, Ordering::Relaxed};

/// Bytes one thunk and its two constants take.
pub(super) const SLOT: usize = 128;
/// Where the two 16-byte constants sit in a slot (aligned, for `pand`).
const MASK_AT: usize = 96;
const KEEP_AT: usize = 112;
/// Places remembered, changed or refused; past this, places stay emulated.
const PLACES: usize = 256;
/// How far a thunk may be from its place: well inside `jmp rel32`'s reach.
const REACH: u64 = 1 << 30;

/// Builds the thunk for `insertq xmm<dst>, xmm<src>, len, index` at
/// address `slot`, jumping back to `back`. None when `back` is out of reach.
pub(super) fn thunk(dst: usize, src: usize, len: u8, index: u8, slot: u64, back: u64) -> Option<[u8; SLOT]> {
    if dst > 15 || src > 15 {
        return None;
    }
    let scratch = (0..16).find(|&t| t != dst && t != src)?;
    let mut c: Vec<u8> = Vec::with_capacity(MASK_AT);
    // A REX prefix for registers 8-15 in ModRM's reg (`r`) or rm (`b`) field.
    let rex = |c: &mut Vec<u8>, r: usize, b: usize| {
        let v = 0x40 | (((r >> 3) & 1) << 2) as u8 | ((b >> 3) & 1) as u8;
        if v != 0x40 {
            c.push(v);
        }
    };
    let modrm = |mode: u8, reg: usize, rm: usize| (mode << 6) | (((reg & 7) as u8) << 3) | (rm & 7) as u8;
    // `pand xmm<reg>, [rip + to]`, the constant at `to` in the slot.
    let pand_rip = |c: &mut Vec<u8>, reg: usize, to: usize| -> Option<()> {
        c.push(0x66);
        rex(c, reg, 0);
        c.extend([0x0f, 0xdb, modrm(0, reg, 0b101)]);
        let end = slot.checked_add(c.len() as u64 + 4)?;
        let disp = i32::try_from(i64::try_from(slot + to as u64).ok()? - i64::try_from(end).ok()?).ok()?;
        c.extend(disp.to_le_bytes());
        Some(())
    };
    // lea rsp, [rsp - 16]: the stack pointer moves, the flags stay.
    c.extend([0x48, 0x8d, 0x64, 0x24, 0xf0]);
    // movdqu [rsp], xmm<scratch>
    c.push(0xf3);
    rex(&mut c, scratch, 0);
    c.extend([0x0f, 0x7f, modrm(0, scratch, 0b100), 0x24]);
    // movdqa xmm<scratch>, xmm<src>
    c.push(0x66);
    rex(&mut c, scratch, src);
    c.extend([0x0f, 0x6f, modrm(3, scratch, src)]);
    // scratch: the source's field bits, moved to the index.
    pand_rip(&mut c, scratch, MASK_AT)?;
    c.push(0x66);
    rex(&mut c, 0, scratch);
    c.extend([0x0f, 0x73, modrm(3, 6, scratch), index & 63]);
    // dst: its field cleared and its high quadword zeroed, then the bits in.
    pand_rip(&mut c, dst, KEEP_AT)?;
    c.push(0x66);
    rex(&mut c, dst, scratch);
    c.extend([0x0f, 0xeb, modrm(3, dst, scratch)]);
    // movdqu xmm<scratch>, [rsp]; lea rsp, [rsp + 16]
    c.push(0xf3);
    rex(&mut c, scratch, 0);
    c.extend([0x0f, 0x6f, modrm(0, scratch, 0b100), 0x24]);
    c.extend([0x48, 0x8d, 0x64, 0x24, 0x10]);
    // jmp back
    let end = slot.checked_add(c.len() as u64 + 5)?;
    let rel = i32::try_from(i64::try_from(back).ok()? - i64::try_from(end).ok()?).ok()?;
    c.push(0xe9);
    c.extend(rel.to_le_bytes());
    if c.len() > MASK_AT {
        return None;
    }
    let mask = super::field_mask(len) << (index & 63);
    let mut out = [0xccu8; SLOT];
    out[..c.len()].copy_from_slice(&c);
    out[MASK_AT..MASK_AT + 8].copy_from_slice(&super::field_mask(len).to_le_bytes());
    out[MASK_AT + 8..MASK_AT + 16].fill(0);
    out[KEEP_AT..KEEP_AT + 8].copy_from_slice(&(!mask).to_le_bytes());
    out[KEEP_AT + 8..KEEP_AT + 16].fill(0);
    Some(out)
}

/// The bytes a place of `len` bytes at `at` takes: a jump to `to`, then
/// one-byte NOPs. None when `to` is out of reach.
pub(super) fn place_bytes(at: u64, len: usize, to: u64) -> Option<Vec<u8>> {
    if len < 5 {
        return None;
    }
    let rel = i32::try_from(i64::try_from(to).ok()? - i64::try_from(at + 5).ok()?).ok()?;
    let mut b = vec![0xe9];
    b.extend(rel.to_le_bytes());
    b.resize(len, 0x90);
    Some(b)
}

/// The aligned window of 8 or 16 bytes that holds `len` bytes at `at`.
pub(super) fn window(at: u64, len: usize) -> Option<(u64, usize)> {
    let len = len as u64;
    if (at & 7) + len <= 8 {
        Some((at & !7, 8))
    } else if (at & 15) + len <= 16 {
        Some((at & !15, 16))
    } else {
        None
    }
}

/// 0 unread, 1 on, 2 off.
static SWITCH: AtomicU8 = AtomicU8::new(0);
/// Places done, then places refused; 0 is an empty entry.
static DONE: [AtomicU64; PLACES] = [const { AtomicU64::new(0) }; PLACES];
static REFUSED: [AtomicU64; PLACES] = [const { AtomicU64::new(0) }; PLACES];
static DONE_COUNT: AtomicUsize = AtomicUsize::new(0);
static REFUSED_COUNT: AtomicUsize = AtomicUsize::new(0);

/// The pages of thunks and the slots used in each.
static PAGES: Mutex<Vec<(u64, usize)>> = Mutex::new(Vec::new());

fn on() -> bool {
    match SWITCH.load(Relaxed) {
        1 => true,
        2 => false,
        _ => {
            let off = std::env::var("LARP_PATCH_INSERTQ").is_ok_and(|v| {
                matches!(v.trim().to_ascii_lowercase().as_str(), "0" | "off" | "false" | "no")
            });
            SWITCH.store(if off { 2 } else { 1 }, Relaxed);
            !off
        }
    }
}

fn listed(table: &[AtomicU64; PLACES], count: &AtomicUsize, at: u64) -> bool {
    table.iter().take(count.load(Relaxed).min(PLACES)).any(|e| e.load(Relaxed) == at)
}

fn list(table: &[AtomicU64; PLACES], count: &AtomicUsize, at: u64) {
    let n = count.load(Relaxed);
    if n < PLACES {
        table[n].store(at, Relaxed);
        count.store(n + 1, Relaxed);
    }
}

/// True where this module put a jump at `at`: a thread that faulted on the
/// `insertq` there before it changed resumes at the same address.
pub(super) fn patched(at: u64) -> bool {
    listed(&DONE, &DONE_COUNT, at)
}

/// How many places are done natively.
pub(super) fn count() -> usize {
    DONE_COUNT.load(Relaxed)
}

/// Makes the `insertq` of `len` bytes at `at` jump to a thunk that does its
/// work. False when it was not changed; the caller emulates it either way.
///
/// # Safety
/// `len` bytes at `at` are the instruction the faulting thread ran.
#[cfg(windows)]
pub(super) unsafe fn patch(at: u64, len: usize, dst: usize, src: usize, field_len: u8, index: u8) -> bool {
    use windows_sys::Win32::System::Diagnostics::Debug::FlushInstructionCache;
    use windows_sys::Win32::System::Memory::{PAGE_EXECUTE_READ, PAGE_EXECUTE_READWRITE, VirtualProtect};
    use windows_sys::Win32::System::Threading::GetCurrentProcess;

    if !on() || patched(at) || listed(&REFUSED, &REFUSED_COUNT, at) {
        return false;
    }
    if DONE_COUNT.load(Relaxed) + REFUSED_COUNT.load(Relaxed) >= PLACES {
        return false;
    }
    // One thread changes places at a time; the others emulate meanwhile.
    let Ok(mut pages) = PAGES.try_lock() else { return false };
    if patched(at) || listed(&REFUSED, &REFUSED_COUNT, at) {
        return false;
    }
    let refuse = |why: &str| {
        list(&REFUSED, &REFUSED_COUNT, at);
        tracing::debug!(at = format_args!("{at:#x}"), why, "insertq: left emulated");
        false
    };
    let Some((word, wide)) = window(at, len) else { return refuse("across a 16-byte line") };
    if !executable(at) {
        return refuse("not in executable memory");
    }
    // A page in reach with a free slot, or a new one near the place.
    let near = |page: u64| page.abs_diff(at) < REACH;
    let index_of = pages.iter().position(|&(page, used)| near(page) && used < 4096 / SLOT);
    let at_page = match index_of {
        Some(i) => i,
        None => {
            let Ok(page) = crate::tls::near_block((at as usize) & !0xffff, 0x1_0000, 4096) else {
                return refuse("no page near it");
            };
            let page = page as u64;
            if !near(page) {
                return refuse("no page near it");
            }
            pages.push((page, 0));
            pages.len() - 1
        }
    };
    let (page, used) = pages[at_page];
    let slot = page + (used * SLOT) as u64;
    let Some(code) = thunk(dst, src, field_len, index, slot, at + len as u64) else {
        return refuse("thunk out of reach");
    };
    let Some(new) = place_bytes(at, len, slot) else { return refuse("jump out of reach") };
    // SAFETY: our page; made writable while the slot is written, then
    // executable and read-only again. Earlier slots keep running.
    unsafe {
        let mut old = 0;
        if VirtualProtect(page as *const _, 4096, PAGE_EXECUTE_READWRITE, &mut old) == 0 {
            return refuse("thunk page not writable");
        }
        std::ptr::copy_nonoverlapping(code.as_ptr(), slot as *mut u8, SLOT);
        VirtualProtect(page as *const _, 4096, PAGE_EXECUTE_READ, &mut old);
        FlushInstructionCache(GetCurrentProcess(), slot as *const _, SLOT);
    }
    pages[at_page].1 += 1;
    let offset = (at - word) as usize;
    // SAFETY: the window is code the thread just ran; it is made writable
    // while it changes and given its protection back. The original bytes
    // must still be there, or nothing is written.
    let swapped = unsafe {
        let mut old = 0;
        if VirtualProtect(word as *const _, wide, PAGE_EXECUTE_READWRITE, &mut old) == 0 {
            false
        } else {
            let ok = swap(word, wide, offset, &new);
            VirtualProtect(word as *const _, wide, old, &mut old);
            FlushInstructionCache(GetCurrentProcess(), at as *const _, len);
            ok
        }
    };
    if !swapped {
        return refuse("changed meanwhile");
    }
    list(&DONE, &DONE_COUNT, at);
    let n = count();
    if n <= 8 || n.is_power_of_two() {
        tracing::info!(at = format_args!("{at:#x}"), places = n, "insertq: done natively from now on");
    }
    true
}

/// Puts `new` at `offset` of the aligned `wide`-byte window at `word`, in
/// one compare-exchange, if the rest of the window did not change.
///
/// # Safety
/// The window is writable memory of the process.
#[cfg(windows)]
unsafe fn swap(word: u64, wide: usize, offset: usize, new: &[u8]) -> bool {
    if wide == 8 {
        // SAFETY: an aligned, writable 8-byte word.
        let cell = unsafe { AtomicU64::from_ptr(word as *mut u64) };
        let old = cell.load(Relaxed);
        let mut bytes = old.to_le_bytes();
        bytes[offset..offset + new.len()].copy_from_slice(new);
        cell.compare_exchange(old, u64::from_le_bytes(bytes), Relaxed, Relaxed).is_ok()
    } else {
        // SAFETY: an aligned, writable 16-byte line.
        let old = unsafe { std::ptr::read_volatile(word as *const [u8; 16]) };
        let mut bytes = old;
        bytes[offset..offset + new.len()].copy_from_slice(new);
        // SAFETY: as above; cmpxchg16b needs the 16-byte alignment it has.
        unsafe { cas16(word as *mut u8, u128::from_le_bytes(old), u128::from_le_bytes(bytes)) }
    }
}

/// `lock cmpxchg16b`: true when `old` was there and `new` is now.
///
/// # Safety
/// `at` is 16-byte aligned writable memory.
#[cfg(target_arch = "x86_64")]
unsafe fn cas16(at: *mut u8, old: u128, new: u128) -> bool {
    let ok: u8;
    // SAFETY: forwarded from the caller. RBX is LLVM's own: the new low
    // quadword goes in through another register and is swapped in and out.
    unsafe {
        std::arch::asm!(
            "xchg rbx, {low}",
            "lock cmpxchg16b xmmword ptr [{at}]",
            "sete {ok}",
            "xchg rbx, {low}",
            at = in(reg) at,
            low = inout(reg) new as u64 => _,
            ok = out(reg_byte) ok,
            inout("rax") old as u64 => _,
            inout("rdx") (old >> 64) as u64 => _,
            in("rcx") (new >> 64) as u64,
        );
    }
    ok != 0
}

/// True where the page holding `at` may be run.
#[cfg(windows)]
fn executable(at: u64) -> bool {
    use windows_sys::Win32::System::Memory::{
        MEM_COMMIT, PAGE_EXECUTE, PAGE_EXECUTE_READ, PAGE_EXECUTE_READWRITE, PAGE_EXECUTE_WRITECOPY,
    };
    let Some(info) = super::query(at) else { return false };
    info.State == MEM_COMMIT
        && info.Protect & (PAGE_EXECUTE | PAGE_EXECUTE_READ | PAGE_EXECUTE_READWRITE | PAGE_EXECUTE_WRITECOPY) != 0
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced_x86::{Decoder, DecoderOptions, Mnemonic};

    #[test]
    fn the_thunk_decodes_as_the_planned_instructions_for_every_register_pair() {
        let slot = 0x7ff0_0000_1000u64;
        for dst in 0..16 {
            for src in 0..16 {
                let code = thunk(dst, src, 9, 17, slot, slot - 0x4000).expect("in reach");
                let mut d = Decoder::with_ip(64, &code[..MASK_AT], slot, DecoderOptions::NONE);
                let names: Vec<Mnemonic> = (0..10).map(|_| d.decode().mnemonic()).collect();
                assert_eq!(names, [
                    Mnemonic::Lea, Mnemonic::Movdqu, Mnemonic::Movdqa, Mnemonic::Pand, Mnemonic::Psllq,
                    Mnemonic::Pand, Mnemonic::Por, Mnemonic::Movdqu, Mnemonic::Lea, Mnemonic::Jmp,
                ], "{dst} {src}");
                let mut d = Decoder::with_ip(64, &code[..MASK_AT], slot, DecoderOptions::NONE);
                let all: Vec<_> = (0..10).map(|_| d.decode()).collect();
                // movdqa scratch, src; pand dst; por dst, scratch; jmp back.
                assert_eq!(all[2].op1_register().number(), src);
                assert_eq!(all[5].op0_register().number(), dst);
                assert_eq!(all[6].op0_register().number(), dst);
                let scratch = all[2].op0_register().number();
                assert!(scratch != dst && scratch != src);
                assert_eq!(all[6].op1_register().number(), scratch);
                assert_eq!(all[3].memory_displacement64(), slot + MASK_AT as u64);
                assert_eq!(all[5].memory_displacement64(), slot + KEEP_AT as u64);
                assert_eq!(all[9].near_branch_target(), slot - 0x4000);
            }
        }
    }

    #[test]
    fn the_constants_keep_what_the_emulator_keeps() {
        let code = thunk(1, 2, 0, 8, 0x10_0000, 0x10_2000).unwrap();
        let q = |at: usize| u64::from_le_bytes(code[at..at + 8].try_into().unwrap());
        assert_eq!((q(MASK_AT), q(MASK_AT + 8)), (u64::MAX, 0));
        assert_eq!((q(KEEP_AT), q(KEEP_AT + 8)), (0xff, 0));
        let code = thunk(1, 2, 12, 60, 0x10_0000, 0x10_2000).unwrap();
        let q = |at: usize| u64::from_le_bytes(code[at..at + 8].try_into().unwrap());
        assert_eq!(q(MASK_AT), 0xfff);
        assert_eq!(q(KEEP_AT), !(0xfffu64 << 60));
    }

    #[test]
    fn far_targets_and_short_places_are_refused() {
        assert!(thunk(1, 2, 4, 4, 0x1000, 0x1000 + (1 << 33)).is_none());
        assert!(place_bytes(0x1000, 4, 0x2000).is_none());
        assert_eq!(place_bytes(0x1000, 7, 0x1105).unwrap(), [0xe9, 0x00, 0x01, 0, 0, 0x90, 0x90]);
    }

    #[test]
    fn a_place_fits_one_aligned_window_or_none() {
        assert_eq!(window(0x1000, 6), Some((0x1000, 8)));
        assert_eq!(window(0x1002, 6), Some((0x1000, 8)));
        assert_eq!(window(0x1003, 6), Some((0x1000, 16)));
        assert_eq!(window(0x100a, 6), Some((0x1008, 8)));
        assert_eq!(window(0x1006, 6), Some((0x1000, 16)));
        assert_eq!(window(0x100b, 6), None);
        assert_eq!(window(0x1009, 7), Some((0x1008, 8)));
        assert_eq!(window(0x1002, 7), Some((0x1000, 16)));
        assert_eq!(window(0x100a, 7), None);
    }

    /// The thunk run for real on a buffer of code: `insertq` at the start,
    /// `ret` after it, the place changed by [`patch`] through the emulator.
    #[cfg(windows)]
    #[test]
    fn a_faulting_place_is_changed_and_then_runs_natively() {
        use windows_sys::Win32::System::Diagnostics::Debug::CONTEXT;
        use windows_sys::Win32::System::Memory::{
            MEM_COMMIT, MEM_RELEASE, MEM_RESERVE, PAGE_EXECUTE_READWRITE, VirtualAlloc, VirtualFree,
        };
        // SAFETY: a fresh page of ours.
        let page = unsafe { VirtualAlloc(std::ptr::null(), 4096, MEM_COMMIT | MEM_RESERVE, PAGE_EXECUTE_READWRITE) } as *mut u8;
        assert!(!page.is_null());
        for (n, (offset, code, dst, src, len, index)) in [
            // insertq xmm1, xmm2, 12, 20
            (0x10usize, vec![0xf2, 0x0f, 0x78, 0xca, 12, 20], 1usize, 2usize, 12u8, 20u8),
            // insertq xmm9, xmm1, 0, 0 (REX.R), across an 8-byte word
            (0x45, vec![0xf2, 0x44, 0x0f, 0x78, 0xc9, 0, 0], 9, 1, 0, 0),
            // insertq xmm3, xmm3, 8, 60: the field runs past bit 63
            (0x80, vec![0xf2, 0x0f, 0x78, 0xdb, 8, 60], 3, 3, 8, 60),
        ]
        .into_iter()
        .enumerate()
        {
            let at = page as u64 + offset as u64;
            // SAFETY: inside our page.
            unsafe {
                std::ptr::copy_nonoverlapping(code.as_ptr(), at as *mut u8, code.len());
                *((at as usize + code.len()) as *mut u8) = 0xc3;
            }
            let d0 = 0x0123_4567_89ab_cdefu64;
            let s0 = 0xfedc_ba98_7654_3210u64.wrapping_mul(n as u64 + 3);
            let mut ctx: CONTEXT = unsafe { std::mem::zeroed() };
            ctx.Rip = at;
            // SAFETY: the context holds the XMM registers.
            unsafe {
                let xmm = &mut ctx.Anonymous.FltSave.XmmRegisters;
                xmm[dst].Low = d0;
                xmm[dst].High = 0x5555;
                if src != dst {
                    xmm[src].Low = s0;
                }
            }
            let s = if src == dst { d0 } else { s0 };
            let want = super::super::insertq(d0, s, len, index);
            // SAFETY: the instruction's bytes are in our executable page.
            assert_eq!(unsafe { super::super::emulate(&mut ctx) }, -1);
            assert_eq!(ctx.Rip, at + code.len() as u64);
            let low = unsafe { ctx.Anonymous.FltSave.XmmRegisters[dst].Low };
            assert_eq!(low, want, "emulated, case {n}");
            // SAFETY: as above.
            let now = unsafe { std::slice::from_raw_parts(at as *const u8, code.len()) };
            assert_eq!(now[0], 0xe9, "case {n}: the place is a jump now");
            assert!(patched(at));
            // A thread that faulted before the change resumes in place.
            let mut late: CONTEXT = unsafe { std::mem::zeroed() };
            late.Rip = at;
            assert_eq!(unsafe { super::super::emulate(&mut late) }, -1);
            assert_eq!(late.Rip, at);
            // Now for real: the jump, the thunk, back, ret.
            let input = [d0, 0x5555u64];
            let source = [s0, 0x7777u64];
            let mut output = [0u64; 2];
            let mut flags_before = 0u64;
            let mut flags_after = 1u64;
            // SAFETY: calls our code with the registers it reads set; it keeps
            // every other register, as the test checks for the flags.
            unsafe {
                run(at, dst, src, &input, &source, &mut output, &mut flags_before, &mut flags_after);
            }
            assert_eq!(output, [want, 0], "native, case {n}");
            assert_eq!(flags_before, flags_after, "case {n}: the flags are kept");
        }
        assert!(count() >= 3);
        unsafe { VirtualFree(page as _, 0, MEM_RELEASE) };
    }

    /// Loads `input` into xmm<dst> and `source` into xmm<src> (unless they
    /// are the same), calls `at`, stores xmm<dst> into `output`.
    #[cfg(windows)]
    #[allow(clippy::too_many_arguments)]
    unsafe fn run(at: u64, dst: usize, src: usize, input: &[u64; 2], source: &[u64; 2], output: &mut [u64; 2], before: &mut u64, after: &mut u64) {
        macro_rules! with {
            ($d:literal, $s:literal) => {
                // SAFETY: forwarded from the caller.
                unsafe {
                    std::arch::asm!(
                        concat!("movdqu xmm", $d, ", [{i}]"),
                        concat!("movdqu xmm", $s, ", [{s}]"),
                        concat!("movdqu xmm", $d, ", [{i}]"),
                        "cmp {i}, {s}",
                        "pushfq",
                        "pop {b}",
                        "call {at}",
                        "pushfq",
                        "pop {a}",
                        concat!("movdqu [{o}], xmm", $d),
                        at = in(reg) at, i = in(reg) input.as_ptr(), s = in(reg) source.as_ptr(),
                        o = in(reg) output.as_mut_ptr(), b = out(reg) *before, a = out(reg) *after,
                        out("xmm0") _, out("xmm1") _, out("xmm2") _, out("xmm3") _, out("xmm9") _,
                    );
                }
            };
        }
        match (dst, src) {
            (1, 2) => with!("1", "2"),
            (9, 1) => with!("9", "1"),
            (3, 3) => with!("3", "3"),
            _ => unreachable!(),
        }
    }
}
