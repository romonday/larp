//! Paging switches for a title whose commit far exceeds a PC's memory.
//!
//! In the world the process commits ~26 GB and keeps ~11 GB resident: the rest is the page file, and
//! a streaming burst that touches cold pages pays for them. A hitch frame of 40-70 ms carried
//! 2,700-5,000 page faults against ~800 in an ordinary frame (2026-12-11), which is where the
//! milliseconds go. These two switches are the levers Windows gives a process over being trimmed:
//!
//! - `LARP_MEM_PRIORITY=<0..5>`: the process's memory priority, 5 (normal) the highest `windows-sys`
//!   names. Pages of a higher-priority process are trimmed after others'.
//! - `LARP_WS_MIN_MB=<mb>`: a hard floor for the working set (`SetProcessWorkingSetSizeEx` with
//!   `QUOTA_LIMITS_HARDWS_MIN_ENABLE`), so Windows keeps at least this much resident.
//!
//! Both are off unless set: a hard floor above what the PC can give turns paging into thrashing, so
//! it is a switch to measure rather than a default.

use windows_sys::Win32::System::Memory::{QUOTA_LIMITS_HARDWS_MIN_ENABLE, SetProcessWorkingSetSizeEx};
use windows_sys::Win32::System::Threading::{
    GetCurrentProcess, MEMORY_PRIORITY_INFORMATION, ProcessMemoryPriority, SetProcessInformation,
};

/// Applies both switches, saying each that was set and whether Windows took it.
pub fn apply() {
    let priority = std::env::var("LARP_MEM_PRIORITY").ok().and_then(|v| v.trim().parse::<u32>().ok()).filter(|&p| p <= 5);
    if let Some(priority) = priority {
        let mut info = MEMORY_PRIORITY_INFORMATION { MemoryPriority: priority };
        // SAFETY: plain process information, a live struct of the size given.
        let done = unsafe {
            SetProcessInformation(
                GetCurrentProcess(),
                ProcessMemoryPriority,
                std::ptr::from_mut(&mut info).cast(),
                std::mem::size_of::<MEMORY_PRIORITY_INFORMATION>() as u32,
            )
        };
        if done == 0 {
            tracing::warn!(
                priority,
                error = %std::io::Error::last_os_error(),
                "paging: the process memory priority was refused (LARP_MEM_PRIORITY)"
            );
        } else {
            tracing::info!(priority, "paging: the process memory priority is set (LARP_MEM_PRIORITY)");
        }
    }

    let floor = std::env::var("LARP_WS_MIN_MB").ok().and_then(|v| v.trim().parse::<u64>().ok()).filter(|&mb| mb > 0);
    if let Some(mb) = floor {
        let min = (mb << 20) as usize;
        let max = min.saturating_mul(2);
        // SAFETY: plain process working-set limits.
        let done = unsafe { SetProcessWorkingSetSizeEx(GetCurrentProcess(), min, max, QUOTA_LIMITS_HARDWS_MIN_ENABLE) };
        if done == 0 {
            tracing::warn!(
                min_mb = mb,
                error = %std::io::Error::last_os_error(),
                "paging: the working-set floor was refused (LARP_WS_MIN_MB)"
            );
        } else {
            tracing::info!(min_mb = mb, max_mb = mb * 2, "paging: a hard working-set floor is set (LARP_WS_MIN_MB)");
        }
    }
}
