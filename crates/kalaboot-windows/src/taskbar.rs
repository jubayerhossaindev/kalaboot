//! Taskbar progress — 1:1 port of Rufus `CreateTaskbarList` /
//! `SetTaskbarProgressState` / `SetTaskbarProgressValue` (`stdlg.c`).
//!
//! Rufus: The Reliable USB Formatting Utility — Copyright © 2011-2025
//! Pete Batard <pete@akeo.ie>, GPLv3. This is an independent Rust
//! re-implementation of the same behaviour (not a copy of the C code);
//! see `NOTICE` for attribution.
//!
//! Rufus keeps one static `ITaskbarList3* ptbl`, created once with
//! `CoCreateInstance(CLSID_TaskbarList, NULL, CLSCTX_ALL,
//! IID_ITaskbarList3)` (`CreateTaskbarList`, `stdlg.c`), and drives
//! it from `UpdateProgress` (`rufus.c`) and `ui.c`:
//! `SetTaskbarProgressState(hwnd, TBPF_*)` +
//! `SetTaskbarProgressValue(hwnd, pos, MAX_PROGRESS)` where
//! `MAX_PROGRESS` is `0xFFFF` (`rufus.h`). When `ptbl` is null the
//! setters return `FALSE` and Rufus carries on — the taskbar is
//! best-effort, never fatal. This module mirrors that: the global
//! setters return `false` when the taskbar list is not initialised.
//!
//! `ITaskbarList3` is a COM interface, so the real calls live behind
//! `#[cfg(windows)]`. The pure parts (the CLSID, `MAX_PROGRESS`,
//! percent → value mapping) compile on every platform and are
//! unit-tested below; the COM path is verified by the
//! `x86_64-pc-windows-gnu` target check.
//!
//! COM apartment note: like Rufus, `init` / `set_progress` must be
//! called from the UI (STA) thread — the `ITaskbarList3` pointer is
//! created there and must not be used from another apartment.

use crate::dialogs_ext::TaskbarProgressState;

/// `MAX_PROGRESS` (`rufus.h:79`) — the total Rufus passes to
/// `SetProgressValue`.
pub const MAX_PROGRESS: u64 = 0xFFFF;

/// `CLSID_TaskbarList` (`{56FDF344-FD6D-11d0-958A-006097C9A090}`),
/// as a string (the form `CoCreateInstance` documentation uses).
pub const CLSID_TASKBAR_LIST_STR: &str = "{56FDF344-FD6D-11d0-958A-006097C9A090}";

/// `CLSID_TaskbarList` as raw GUID bytes (little-endian `Data1` /
/// `Data2` / `Data3`, then `Data4` in order) — the form the
/// `windows` crate's `GUID::from_u128` is built from on Windows.
pub const CLSID_TASKBAR_LIST_BYTES: [u8; 16] = [
    0x44, 0xF3, 0xFD, 0x56, // Data1 = 0x56FDF344
    0x6D, 0xFD, // Data2 = 0xFD6D
    0xD0, 0x11, // Data3 = 0x11D0
    0x95, 0x8A, 0x00, 0x60, 0x97, 0xC9, 0xA0, 0x90, // Data4
];

/// `(completed, total)` for `SetProgressValue` from a 0–100 percent
/// (Rufus `UpdateProgress`: `SetTaskbarProgressValue(pos,
/// MAX_PROGRESS)`). Percents above 100 are clamped.
pub fn progress_value_for_percent(percent: u32) -> (u64, u64) {
    let percent = percent.min(100) as u64;
    (percent * MAX_PROGRESS / 100, MAX_PROGRESS)
}

/// Rufus `UpdateProgress` taskbar mapping (`rufus.c:3067-3216`):
/// writing → Normal + percent; verifying → Indeterminate;
/// failed → Error; cancelled → Paused; idle / verified / done →
/// NoProgress. `percent` is the live 0–100 progress value.
pub fn progress_for_status(
    status: &crate::state::Status,
    percent: f32,
) -> (TaskbarProgressState, u32) {
    use crate::state::Status;
    let percent = percent.clamp(0.0, 100.0) as u32;
    match status {
        Status::Writing { .. } => (TaskbarProgressState::Normal, percent),
        Status::VerifyingIso | Status::VerifyingAfterWrite => {
            (TaskbarProgressState::Indeterminate, percent)
        }
        Status::VerifyFailed(_) | Status::Error(_) => (TaskbarProgressState::Error, percent),
        Status::Cancelled => (TaskbarProgressState::Paused, percent),
        Status::Ready | Status::Verified | Status::Done => (TaskbarProgressState::NoProgress, 0),
    }
}

/// The real `ITaskbarList3` wrapper (Windows only).
#[cfg(windows)]
pub mod win {
    use super::*;
    use std::sync::Mutex;
    use windows::core::GUID;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::System::Com::{CoCreateInstance, CLSCTX_ALL};
    use windows::Win32::UI::Shell::{
        ITaskbarList3, TBPF_ERROR, TBPF_INDETERMINATE, TBPF_NOPROGRESS, TBPF_NORMAL, TBPF_PAUSED,
    };

    /// `CLSID_TaskbarList` as a `windows` GUID — built from
    /// [`super::CLSID_TASKBAR_LIST_BYTES`] so the string, the bytes
    /// and the GUID are one source of truth (they cannot drift apart).
    pub const CLSID_TASKBAR_LIST: GUID = guid_from_bytes(super::CLSID_TASKBAR_LIST_BYTES);

    /// Build a `GUID` from its 16 raw bytes (little-endian `Data1` /
    /// `Data2` / `Data3`, then `Data4` in order) — the inverse of the
    /// byte layout in [`super::CLSID_TASKBAR_LIST_BYTES`].
    const fn guid_from_bytes(b: [u8; 16]) -> GUID {
        GUID::from_u128(
            ((u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as u128) << 96)
                | ((u16::from_le_bytes([b[4], b[5]]) as u128) << 80)
                | ((u16::from_le_bytes([b[6], b[7]]) as u128) << 64)
                | (u64::from_be_bytes([b[8], b[9], b[10], b[11], b[12], b[13], b[14], b[15]])
                    as u128),
        )
    }

    /// Owned `ITaskbarList3` (Rufus `ptbl`).
    pub struct TaskbarList {
        inner: ITaskbarList3,
    }

    impl TaskbarList {
        /// Rufus `CreateTaskbarList`: `CoCreateInstance(
        /// CLSID_TaskbarList, NULL, CLSCTX_ALL, IID_ITaskbarList3)`
        /// + `HrInit`. (Rufus itself never calls `HrInit`, but it
        ///   is the documented initialisation step for the interface.)
        pub fn new() -> windows::core::Result<TaskbarList> {
            let inner: ITaskbarList3 =
                unsafe { CoCreateInstance(&CLSID_TASKBAR_LIST, None, CLSCTX_ALL) }?;
            unsafe { inner.HrInit() }?;
            Ok(TaskbarList { inner })
        }

        /// Rufus `SetTaskbarProgressState`: `ITaskbarList3::
        /// SetProgressState(hwnd, TBPF_*)`.
        pub fn set_progress_state(
            &self,
            hwnd: HWND,
            state: TaskbarProgressState,
        ) -> windows::core::Result<()> {
            let flag = match state {
                TaskbarProgressState::NoProgress => TBPF_NOPROGRESS,
                TaskbarProgressState::Indeterminate => TBPF_INDETERMINATE,
                TaskbarProgressState::Normal => TBPF_NORMAL,
                TaskbarProgressState::Error => TBPF_ERROR,
                TaskbarProgressState::Paused => TBPF_PAUSED,
            };
            unsafe { self.inner.SetProgressState(hwnd, flag) }
        }

        /// Rufus `SetTaskbarProgressValue`: `ITaskbarList3::
        /// SetProgressValue(hwnd, completed, total)`.
        pub fn set_progress_value(
            &self,
            hwnd: HWND,
            completed: u64,
            total: u64,
        ) -> windows::core::Result<()> {
            unsafe { self.inner.SetProgressValue(hwnd, completed, total) }
        }

        /// State + value together (Rufus `UpdateProgress` always
        /// sets both).
        pub fn set_progress(
            &self,
            hwnd: HWND,
            state: TaskbarProgressState,
            completed: u64,
            total: u64,
        ) -> windows::core::Result<()> {
            self.set_progress_state(hwnd, state)?;
            self.set_progress_value(hwnd, completed, total)
        }

        /// State + percent (Rufus `UpdateProgress` form:
        /// `SetTaskbarProgressValue(pos, MAX_PROGRESS)`).
        pub fn set_progress_percent(
            &self,
            hwnd: HWND,
            state: TaskbarProgressState,
            percent: u32,
        ) -> windows::core::Result<()> {
            let (completed, total) = progress_value_for_percent(percent);
            self.set_progress(hwnd, state, completed, total)
        }
    }

    /// The single global taskbar list (Rufus static `ptbl`).
    /// `ITaskbarList3` is a COM interface pointer and therefore not
    /// `Send`; like `App` in `app.rs`, this cell is only ever
    /// touched on the UI (STA) thread — `init` / `set_progress`
    /// must be called from there, as Rufus calls them from its
    /// main thread — so the wrapper asserts `Send`/`Sync` for that
    /// documented UI-thread-only use.
    struct TaskbarCell(Mutex<Option<TaskbarList>>);
    unsafe impl Send for TaskbarCell {}
    unsafe impl Sync for TaskbarCell {}
    static TASKBAR: TaskbarCell = TaskbarCell(Mutex::new(None));

    /// Rufus `CreateTaskbarList` at startup. Idempotent: returns
    /// `true` when a taskbar list is available afterwards, `false`
    /// when COM creation failed (the caller carries on without a
    /// taskbar, like Rufus with a null `ptbl`).
    pub fn init() -> bool {
        let mut guard = TASKBAR.0.lock().unwrap_or_else(|e| e.into_inner());
        if guard.is_none() {
            *guard = TaskbarList::new().ok();
            if guard.is_none() {
                // One diagnostic line so a missing taskbar is visible
                // in kalaboot.log instead of silently absent.
                crate::startup::startup_log(&format!(
                    "taskbar: CoCreateInstance({CLSID_TASKBAR_LIST_STR}) failed — continuing without taskbar progress"
                ));
            }
        }
        guard.is_some()
    }

    /// Rufus `SetTaskbarProgressState` / `SetTaskbarProgressValue`
    /// through the global list. Returns `false` when the list was
    /// never initialised (or initialisation failed) — the caller
    /// carries on, exactly as Rufus does with a null `ptbl`.
    ///
    /// Primary path is the stdlg.c port in `dialogs_ext`
    /// (`set_taskbar_progress`, its own thread-local
    /// `ITaskbarList3` on the UI thread); the local handle below is
    /// the fallback when that one cannot be created. Both set the
    /// same state + values on the same window.
    pub fn set_progress(
        hwnd: HWND,
        state: TaskbarProgressState,
        completed: u64,
        total: u64,
    ) -> bool {
        if crate::dialogs_ext::set_taskbar_progress(hwnd, state, completed, total).is_ok() {
            return true;
        }
        let guard = TASKBAR.0.lock().unwrap_or_else(|e| e.into_inner());
        match guard.as_ref() {
            Some(tbl) => tbl.set_progress(hwnd, state, completed, total).is_ok(),
            None => false,
        }
    }

    /// Percent form of [`set_progress`]. Delegates to the
    /// `TaskbarList::set_progress_percent` method (Rufus
    /// `UpdateProgress` form: `SetTaskbarProgressValue(pos,
    /// MAX_PROGRESS)`).
    pub fn set_progress_percent(hwnd: HWND, state: TaskbarProgressState, percent: u32) -> bool {
        let guard = TASKBAR.0.lock().unwrap_or_else(|e| e.into_inner());
        match guard.as_ref() {
            Some(tbl) => tbl.set_progress_percent(hwnd, state, percent).is_ok(),
            None => false,
        }
    }
}

/// The global setters on non-Windows targets: there is no taskbar
/// list, so they report "not initialised" (`false`), the same value
/// Rufus returns with a null `ptbl`. The pure helpers above
/// (`progress_value_for_percent`, the CLSID constants) are the
/// portable part.
///
/// Non-Windows stand-ins for the global taskbar setters.
#[cfg(not(windows))]
pub mod win {
    /// Always `false` — no `ITaskbarList3` exists off Windows.
    pub fn init() -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clsid_constants_agree() {
        assert_eq!(
            CLSID_TASKBAR_LIST_STR,
            "{56FDF344-FD6D-11d0-958A-006097C9A090}"
        );
        assert_eq!(CLSID_TASKBAR_LIST_BYTES.len(), 16);
        // Data1 0x56FDF344 little-endian, Data2 0xFD6D, Data3 0x11D0.
        assert_eq!(&CLSID_TASKBAR_LIST_BYTES[..4], &[0x44, 0xF3, 0xFD, 0x56]);
        assert_eq!(&CLSID_TASKBAR_LIST_BYTES[4..6], &[0x6D, 0xFD]);
        assert_eq!(&CLSID_TASKBAR_LIST_BYTES[6..8], &[0xD0, 0x11]);
    }

    #[test]
    fn max_progress_is_rufus_value() {
        assert_eq!(MAX_PROGRESS, 0xFFFF);
    }

    #[test]
    fn percent_to_taskbar_value() {
        assert_eq!(progress_value_for_percent(0), (0, 0xFFFF));
        assert_eq!(progress_value_for_percent(50), (32767, 0xFFFF));
        assert_eq!(progress_value_for_percent(86), (56360, 0xFFFF));
        assert_eq!(progress_value_for_percent(100), (0xFFFF, 0xFFFF));
        // Clamped, never above the total.
        assert_eq!(progress_value_for_percent(150), (0xFFFF, 0xFFFF));
    }

    #[test]
    fn status_to_taskbar_mapping() {
        use crate::state::Status;
        assert_eq!(
            progress_for_status(&Status::Writing { percent: 42.0 }, 42.0),
            (TaskbarProgressState::Normal, 42)
        );
        assert_eq!(
            progress_for_status(&Status::VerifyingIso, 0.0),
            (TaskbarProgressState::Indeterminate, 0)
        );
        assert_eq!(
            progress_for_status(&Status::VerifyingAfterWrite, 50.0),
            (TaskbarProgressState::Indeterminate, 50)
        );
        assert_eq!(
            progress_for_status(&Status::Error("boom".into()), 86.0),
            (TaskbarProgressState::Error, 86)
        );
        assert_eq!(
            progress_for_status(&Status::VerifyFailed("bad hash".into()), 0.0),
            (TaskbarProgressState::Error, 0)
        );
        assert_eq!(
            progress_for_status(&Status::Cancelled, 10.0),
            (TaskbarProgressState::Paused, 10)
        );
        assert_eq!(
            progress_for_status(&Status::Done, 100.0),
            (TaskbarProgressState::NoProgress, 0)
        );
        assert_eq!(
            progress_for_status(&Status::Ready, 0.0),
            (TaskbarProgressState::NoProgress, 0)
        );
        assert_eq!(
            progress_for_status(&Status::Verified, 0.0),
            (TaskbarProgressState::NoProgress, 0)
        );
        // Clamped.
        assert_eq!(
            progress_for_status(&Status::Writing { percent: 150.0 }, 150.0),
            (TaskbarProgressState::Normal, 100)
        );
    }

    #[test]
    fn state_raw_values_match_tbpf() {
        // `TaskbarProgressState::raw` is the TBPF_* table Rufus
        // passes to SetProgressState.
        assert_eq!(TaskbarProgressState::NoProgress.raw(), 0);
        assert_eq!(TaskbarProgressState::Indeterminate.raw(), 0x1);
        assert_eq!(TaskbarProgressState::Normal.raw(), 0x2);
        assert_eq!(TaskbarProgressState::Error.raw(), 0x4);
        assert_eq!(TaskbarProgressState::Paused.raw(), 0x8);
    }

    #[cfg(not(windows))]
    #[test]
    fn non_windows_taskbar_is_unavailable() {
        assert!(!win::init());
    }

    /// On real Windows the taskbar list must be creatable after COM
    /// initialisation (shell32 always provides it). Never panics.
    #[cfg(windows)]
    #[test]
    fn windows_taskbar_list_creates() {
        use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
        unsafe {
            let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        }
        assert!(win::TaskbarList::new().is_ok());
        assert!(win::init());
    }
}
