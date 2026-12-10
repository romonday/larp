//! `LARP_EXEC_BATCH` (bandaid: `crate::queue`'s batch): from the frame's n-th `ExecuteCommandLists`
//! on, a graphics or compute execute whose lists need no cut, on a queue that holds nothing, takes
//! its lists from the title's call (`crate::list::detach`) and returns: the lists wait in a batch
//! with those of the executes after it on the same queue, and one host submission sends them all,
//! in their order.
//!
//! Ported from dsvk/bandaid's `crates/larp-gpu/src/queue.rs` (its `LARP_EXEC_BATCH`), with that
//! tree's `crate::host::late` and `crate::list::detach` mapped onto this tree's: `sendprep` already
//! sends a call's lists ahead in groups, so what was missing here is holding *between* calls.
//!
//! The batch is sent before: an execute that is not batched or is on another queue, any queue's
//! `Signal` or `Wait`, the title's present; when it holds [`BATCH_MOST`] lists; and by the thread
//! `larp-batch` [`BATCH_AFTER`] after the batch's last execute, so a title thread that polls memory
//! a batched list writes is never left waiting for longer than that.
//!
//! In a traced frame (bandaid's own numbers) executes 5 to 8 were each called the moment the one
//! before returned, about 1.1 ms inside the layer each, mostly the stages every submission runs
//! once: they held the title's present. Off unless asked (`LARP_EXEC_BATCH`).

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Condvar, Mutex, OnceLock};

use crate::list::Detached;

/// Why the batch was sent: an execute not batched or on another queue, a signal, a wait, the
/// present, its size, its time.
pub(crate) const F_EXECUTE: usize = 0;
pub(crate) const F_SIGNAL: usize = 1;
pub(crate) const F_WAIT: usize = 2;
pub(crate) const F_PRESENT: usize = 3;
const F_SIZE: usize = 4;
const F_TIME: usize = 5;
const CAUSES: usize = 6;
const B_EXECUTES: usize = 6;
const B_SENT: usize = 7;
const B_LISTS: usize = 8;

/// Lists one batch holds before it is sent.
const BATCH_MOST: usize = 128;
/// How long the batch may hold its last execute's lists with no other join.
const BATCH_AFTER: std::time::Duration = std::time::Duration::from_micros(500);

/// The batch: the queue, the lists taken (in their order), how many lists, and when the last
/// execute joined.
struct Batch {
    queue: usize,
    taken: Vec<Detached>,
    order: Vec<usize>,
    lists: usize,
    last: Option<std::time::Instant>,
}

impl Batch {
    const fn new() -> Self {
        Self { queue: 0, taken: Vec::new(), order: Vec::new(), lists: 0, last: None }
    }

    fn is_empty(&self) -> bool {
        self.lists == 0
    }
}

// SAFETY: D3D12 objects are free-threaded, and the detached lists are touched only by the thread
// that sends them, one at a time under the mutex that holds them (as in bandaid's batch).
unsafe impl Send for Batch {}

static BATCH: Mutex<Batch> = Mutex::new(Batch::new());
static WAKE: Condvar = Condvar::new();
static STATS: [AtomicU64; 9] = [const { AtomicU64::new(0) }; 9];

/// `LARP_EXEC_BATCH`'s first execute of a frame that is batched (0: off).
fn batch_from() -> u64 {
    static N: OnceLock<u64> = OnceLock::new();
    *N.get_or_init(|| {
        let n = match std::env::var("LARP_EXEC_BATCH").ok().map(|v| v.trim().to_owned()).as_deref() {
            None | Some("" | "0") => 0,
            Some("1") => 4,
            Some(n) => n.parse::<u64>().unwrap_or(0).clamp(2, 64),
        };
        if n != 0 {
            if !crate::host::late() {
                tracing::warn!("LARP_EXEC_BATCH needs submissions sent ahead; off");
                return 0;
            }
            match std::thread::Builder::new().name("larp-batch".into()).spawn(thread) {
                Ok(_) => tracing::info!("LARP_EXEC_BATCH: executes are sent in batches"),
                Err(e) => {
                    tracing::warn!(error = %e, "LARP_EXEC_BATCH: no thread; off");
                    return 0;
                }
            }
        }
        n
    })
}

/// Whether executes are being batched.
pub(crate) fn on() -> bool {
    batch_from() != 0
}

/// Adds a call's detached lists to the batch, sent first if it is another queue's or full:
/// whether they were taken.
pub(crate) fn join(taken: Vec<Detached>, order: Vec<usize>, queue: usize) -> bool {
    if taken.is_empty() && order.is_empty() {
        return false;
    }
    let full = {
        let mut batch = BATCH.lock().unwrap_or_else(|e| e.into_inner());
        if !batch.is_empty() && batch.queue != queue {
            drop(batch);
            flush(F_EXECUTE);
            batch = BATCH.lock().unwrap_or_else(|e| e.into_inner());
        }
        let offset = batch.taken.len();
        batch.queue = queue;
        batch.taken.extend(taken);
        batch.order.extend(order.into_iter().map(|i| i + offset));
        batch.lists += 1;
        batch.last = Some(std::time::Instant::now());
        STATS[B_EXECUTES].fetch_add(1, Ordering::Relaxed);
        batch.lists >= BATCH_MOST
    };
    WAKE.notify_one();
    if full {
        flush(F_SIZE);
    }
    true
}

/// Sends what the batch holds, if anything.
pub(crate) fn flush(why: usize) {
    let (taken, order, queue) = {
        let mut batch = BATCH.lock().unwrap_or_else(|e| e.into_inner());
        if batch.is_empty() {
            return;
        }
        STATS[why.min(CAUSES - 1)].fetch_add(1, Ordering::Relaxed);
        STATS[B_SENT].fetch_add(1, Ordering::Relaxed);
        STATS[B_LISTS].fetch_add(batch.order.len() as u64, Ordering::Relaxed);
        let taken = std::mem::take(&mut batch.taken);
        let order = std::mem::take(&mut batch.order);
        batch.lists = 0;
        batch.last = None;
        (taken, order, batch.queue)
    };
    match crate::host::host() {
        Some(host) => host.execute_late(taken, order, queue, [0; 2]),
        None => drop(taken),
    }
}

/// The batch's line for a report (`bandaid batches (LARP_EXEC_BATCH)`), or none while it is off.
pub(crate) fn line(frames: f64) -> Option<String> {
    if !on() {
        return None;
    }
    let executes = STATS[B_EXECUTES].load(Ordering::Relaxed);
    let sent = STATS[B_SENT].load(Ordering::Relaxed);
    let lists = STATS[B_LISTS].load(Ordering::Relaxed);
    let causes: Vec<u64> = (0..CAUSES).map(|i| STATS[i].load(Ordering::Relaxed)).collect();
    let per = if frames > 0.0 { executes as f64 / frames } else { 0.0 };
    Some(format!(
        "bandaid batches (LARP_EXEC_BATCH), a frame: {per:.2} executes batched, {:.1} lists each; sent by cause \
         (execute, signal, wait, present, size, time) {causes:?}; {sent} batches, {lists} lists",
        if sent > 0 { lists as f64 / sent as f64 } else { 0.0 }
    ))
}

/// `larp-batch`: sends the batch [`BATCH_AFTER`] after its last join, and whenever it is told to.
fn thread() {
    loop {
        let mut batch = BATCH.lock().unwrap_or_else(|e| e.into_inner());
        if batch.is_empty() {
            let (guard, _) = WAKE.wait_timeout(batch, std::time::Duration::from_millis(10)).unwrap_or_else(|e| e.into_inner());
            batch = guard;
            if batch.is_empty() {
                continue;
            }
        }
        let left = match batch.last {
            Some(last) => BATCH_AFTER.saturating_sub(last.elapsed()),
            None => std::time::Duration::ZERO,
        };
        if !left.is_zero() {
            let (guard, _) = WAKE.wait_timeout(batch, left).unwrap_or_else(|e| e.into_inner());
            batch = guard;
            if batch.is_empty() {
                continue;
            }
            if batch.last.is_some_and(|last| last.elapsed() < BATCH_AFTER) {
                continue;
            }
        }
        drop(batch);
        flush(F_TIME);
    }
}
