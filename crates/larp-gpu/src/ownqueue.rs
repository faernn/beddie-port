//! Beddie: the swap chain's own queue, for FSR frame generation.
//!
//! A present runs behind every list sent before it to the queue its swap
//! chain was made on. On the title's graphics queue, a generated picture
//! meant for the middle of a frame is copied and presented behind the title's
//! next frame, so two pictures come out together and a long gap follows. On a
//! queue of its own each waits only for the list that made it.
//!
//! Only the swap chain's queue may write its buffers (Windows removes the
//! device otherwise). Frame generation's pictures are therefore put into the
//! buffer by lists that run here ([`OwnQueue::run`]), and the title's plain
//! present is drawn into a picture of ours on the graphics queue and copied
//! here ([`OwnQueue::staging`], [`OwnQueue::copy_staged`]). Before the
//! graphics queue writes a picture this queue reads, it waits for this queue's
//! last list ([`OwnQueue::before_writes`]). That list waits only for work sent
//! to the graphics queue earlier, so the two never wait for each other.
//!
//! Streamline (DLSS) and XeSS bring swap chains and pacing of their own and
//! do not come here.
//!
//! Off by itself: `LARP_PRESENT_QUEUE=fsr` where FSR generates frames at the
//! start of a run on native Windows, `1` always. Up to 2.4.0 the first was the
//! default while [`crate::dlssfg`] still wrote the buffers on the graphics
//! queue, so Windows removed the device at the first generated picture
//! (DXGI_ERROR_ACCESS_DENIED on an RX 6600). With `fsr` it is on trial: a file
//! in the pipeline cache stands until [`TRIAL`] presents went well, and a run
//! that finds one left by the last stays on the graphics queue.
//!
//! The idea and the ordering are those of `present_queue.rs` in
//! MorizBrasco/amer (LarpCity, GPL-3.0-or-later), made smaller here.

use std::any::Any;
use std::ffi::c_void;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use std::sync::{Mutex, MutexGuard, OnceLock};

use windows::Win32::Foundation::HANDLE;
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::System::Threading::{CreateEventW, WaitForSingleObject};
use windows::core::Interface;

use crate::host::transition;

/// Presents after which the queue is taken to work on this PC.
const TRIAL: u32 = 600;

pub(crate) struct OwnQueue {
    queue: ID3D12CommandQueue,
    /// Signalled on the graphics queue behind a drawn plain present.
    drawn: ID3D12Fence,
    /// Signalled here behind each of our lists.
    shown: ID3D12Fence,
    event: usize,
    state: Mutex<State>,
    presents: AtomicU32,
    trial: Option<PathBuf>,
}

#[derive(Default)]
struct State {
    drawn: u64,
    shown: u64,
    staging: Option<(ID3D12Resource, (u64, u32, i32))>,
    lists: Vec<(ID3D12CommandAllocator, ID3D12GraphicsCommandList, u64)>,
    /// What lists here read, each until `shown` passes its value.
    held: Vec<(u64, Box<dyn Any + Send>)>,
}

// SAFETY: D3D12 queues, fences and resources are free-threaded, the lists are
// used under the lock, and the event is a plain handle.
unsafe impl Send for OwnQueue {}
// SAFETY: as above.
unsafe impl Sync for OwnQueue {}

static QUEUE: OnceLock<Option<OwnQueue>> = OnceLock::new();

fn wanted(asked: Option<&str>, native: bool, fsr: bool, failed: bool) -> bool {
    match asked.map(str::trim) {
        None | Some("" | "0" | "off" | "false") => false,
        Some("fsr") => native && fsr && !failed,
        Some(_) => true,
    }
}

/// The queue for a swap chain of the system's own; `None`: the graphics queue.
pub(crate) fn make(device: &ID3D12Device) -> Option<&'static OwnQueue> {
    QUEUE
        .get_or_init(|| {
            let asked = std::env::var("LARP_PRESENT_QUEUE").ok();
            let trial = crate::pipeline::cache_dir().map(|d| d.join("present-queue.trial"));
            let failed = trial.as_ref().is_some_and(|t| t.exists());
            let fsr = crate::dlssfg::fsr_wanted();
            if !wanted(asked.as_deref(), !crate::host::on_wine(), fsr, failed) {
                if failed && fsr {
                    tracing::warn!("presents: on the graphics queue; the last run with a queue of their own ended early");
                }
                return None;
            }
            match create(device, trial) {
                Ok(made) => {
                    if let Some(t) = &made.trial {
                        let _ = std::fs::write(t, "");
                    }
                    tracing::info!("presents: on a queue of their own (LARP_PRESENT_QUEUE)");
                    Some(made)
                }
                Err(error) => {
                    tracing::warn!(%error, "presents: no queue of their own; on the graphics queue");
                    None
                }
            }
        })
        .as_ref()
}

/// The queue, if the swap chain was made on it.
pub(crate) fn get() -> Option<&'static OwnQueue> {
    QUEUE.get().and_then(Option::as_ref)
}

fn create(device: &ID3D12Device, trial: Option<PathBuf>) -> windows::core::Result<OwnQueue> {
    // SAFETY: plain object creation.
    unsafe {
        Ok(OwnQueue {
            queue: device.CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC {
                Type: D3D12_COMMAND_LIST_TYPE_DIRECT,
                Priority: D3D12_COMMAND_QUEUE_PRIORITY_HIGH.0,
                ..Default::default()
            })?,
            drawn: device.CreateFence(0, D3D12_FENCE_FLAG_NONE)?,
            shown: device.CreateFence(0, D3D12_FENCE_FLAG_NONE)?,
            event: CreateEventW(None, false, false, None)?.0 as usize,
            state: Mutex::default(),
            presents: AtomicU32::new(0),
            trial,
        })
    }
}

impl OwnQueue {
    pub(crate) fn queue(&self) -> &ID3D12CommandQueue {
        &self.queue
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// What `graphics` is sent from here on runs behind this queue's last list.
    pub(crate) fn before_writes(&self, graphics: &ID3D12CommandQueue) {
        let value = self.state().shown;
        // SAFETY: a live queue and our fence, whose value's signal was sent.
        if value != 0 && let Err(error) = unsafe { graphics.Wait(&self.shown, value) } {
            crate::host::fail(format_args!("presents: the graphics queue could not wait for the last one ({error})"));
        }
    }

    /// The picture the title's plain present is drawn into, like `buffer`.
    /// At rest it is in the present state.
    pub(crate) fn staging(&self, device: &ID3D12Device, buffer: &ID3D12Resource) -> Option<ID3D12Resource> {
        // SAFETY: a live resource.
        let like = unsafe { buffer.GetDesc() };
        let key = (like.Width, like.Height, like.Format.0);
        let mut state = self.state();
        if let Some((made, made_for)) = &state.staging
            && *made_for == key
        {
            return Some(made.clone());
        }
        let desc = D3D12_RESOURCE_DESC { Alignment: 0, Flags: D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET, ..like };
        let heap = D3D12_HEAP_PROPERTIES { Type: D3D12_HEAP_TYPE_DEFAULT, ..Default::default() };
        let mut made: Option<ID3D12Resource> = None;
        // SAFETY: plain creation of a texture; the out pointer is ours.
        let created = unsafe {
            device.CreateCommittedResource(&heap, D3D12_HEAP_FLAG_NONE, &desc, D3D12_RESOURCE_STATE_PRESENT, None, &mut made)
        };
        let Some(made) = made.filter(|_| created.is_ok()) else {
            tracing::warn!(error = ?created.err(), "presents: no picture of ours for the title's present");
            return None;
        };
        crate::hostmem::committed(crate::hostmem::Pool::Textures, &heap, &made);
        if let Some((old, _)) = state.staging.replace((made.clone(), key)) {
            let value = state.shown;
            state.held.push((value, Box::new(old)));
        }
        Some(made)
    }

    /// Copies `staging`, drawn by what `graphics` was sent so far, into the
    /// swap chain's `buffer`. Call right before the present.
    pub(crate) fn copy_staged(
        &self,
        device: &ID3D12Device,
        graphics: &ID3D12CommandQueue,
        buffer: &ID3D12Resource,
        staging: &ID3D12Resource,
    ) -> bool {
        let value = {
            let mut state = self.state();
            let value = state.drawn + 1;
            // SAFETY: a live queue and our fence.
            if let Err(error) = unsafe { graphics.Signal(&self.drawn, value) } {
                tracing::warn!(%error, "presents: the graphics queue took no signal");
                return false;
            }
            state.drawn = value;
            value
        };
        self.run(device, &self.drawn, value, |list| {
            use D3D12_RESOURCE_STATE_COPY_DEST as TO;
            use D3D12_RESOURCE_STATE_COPY_SOURCE as FROM;
            use D3D12_RESOURCE_STATE_PRESENT as REST;
            // SAFETY: an open list, both pictures in the present state.
            unsafe {
                list.ResourceBarrier(&[transition(staging, REST, FROM), transition(buffer, REST, TO)]);
                list.CopyResource(buffer, staging);
                list.ResourceBarrier(&[transition(staging, FROM, REST), transition(buffer, TO, REST)]);
            }
        })
    }

    /// Runs a list recorded by `record` here, behind `value` on `behind`,
    /// whose signal was sent. False if it did not run.
    pub(crate) fn run(
        &self,
        device: &ID3D12Device,
        behind: &ID3D12Fence,
        value: u64,
        record: impl FnOnce(&ID3D12GraphicsCommandList),
    ) -> bool {
        let mut state = self.state();
        // SAFETY: our fence.
        let finished = unsafe { self.shown.GetCompletedValue() };
        state.held.retain(|(until, _)| *until > finished);
        // One list at a time is taken out, and comes back once it was sent. A
        // list that failed on the way is dropped with its allocator.
        let free = state.lists.iter().position(|l| l.2 <= finished).map(|i| state.lists.swap_remove(i));
        // SAFETY: plain creation, or a list whose last run has finished;
        // `record` records into an open list and it is closed before it runs.
        let sent = unsafe {
            (|| -> windows::core::Result<_> {
                let (allocator, list) = match free {
                    Some((allocator, list, _)) => {
                        allocator.Reset()?;
                        list.Reset(&allocator, None)?;
                        (allocator, list)
                    }
                    None => {
                        let allocator: ID3D12CommandAllocator = device.CreateCommandAllocator(D3D12_COMMAND_LIST_TYPE_DIRECT)?;
                        let list: ID3D12GraphicsCommandList =
                            device.CreateCommandList(0, D3D12_COMMAND_LIST_TYPE_DIRECT, &allocator, None)?;
                        (allocator, list)
                    }
                };
                record(&list);
                list.Close()?;
                let closed: ID3D12CommandList = list.cast()?;
                self.queue.Wait(behind, value)?;
                self.queue.ExecuteCommandLists(&[Some(closed)]);
                Ok((allocator, list))
            })()
        };
        let (allocator, list) = match sent {
            Ok(sent) => sent,
            Err(error) => {
                tracing::warn!(%error, "presents: a list of ours did not run");
                return false;
            }
        };
        let next = state.shown + 1;
        // SAFETY: our queue and fence. Without the signal nothing says when
        // the list has finished, so nothing it uses may be taken again.
        if let Err(error) = unsafe { self.queue.Signal(&self.shown, next) } {
            crate::host::fail(format_args!("presents: a submitted list could not be tracked ({error})"));
        }
        state.shown = next;
        state.lists.push((allocator, list, next));
        true
    }

    /// Keeps `thing` until the last list sent here has finished.
    pub(crate) fn hold(&self, thing: Box<dyn Any + Send>) {
        let mut state = self.state();
        let value = state.shown;
        state.held.push((value, thing));
    }

    /// A present went out.
    pub(crate) fn presented(&self) {
        if self.presents.fetch_add(1, Relaxed) + 1 == TRIAL
            && let Some(trial) = &self.trial
        {
            let _ = std::fs::remove_file(trial);
        }
    }

    /// Waits until every list sent here has finished, for at most two
    /// seconds: a removed device never signals.
    pub(crate) fn idle(&self) {
        let mut state = self.state();
        let value = state.shown;
        // SAFETY: our fence and event; a finite wait.
        let finished = unsafe {
            if self.shown.GetCompletedValue() < value
                && self.shown.SetEventOnCompletion(value, HANDLE(self.event as *mut c_void)).is_ok()
            {
                WaitForSingleObject(HANDLE(self.event as *mut c_void), 2000);
            }
            self.shown.GetCompletedValue()
        };
        state.held.retain(|(until, _)| *until > finished);
    }
}

#[cfg(test)]
mod tests {
    use super::wanted;

    #[test]
    fn the_queue_never_comes_by_itself_and_not_for_fsr_after_a_failed_trial() {
        assert!(!wanted(None, true, true, false));
        assert!(!wanted(Some(""), true, true, false));
        assert!(wanted(Some("fsr"), true, true, false));
        assert!(!wanted(Some("fsr"), false, true, false));
        assert!(!wanted(Some("fsr"), true, false, false));
        assert!(!wanted(Some("fsr"), true, true, true));
        assert!(!wanted(Some("0"), true, true, false));
        assert!(wanted(Some(" 1 "), true, false, true));
    }
}
