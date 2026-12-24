//! DISM API without a static dismapi.dll import.
//!
//! # Background — the "Entry Point Not Found / DismApplyImage" bug
//!
//! Rufus (and KalaBoot's Windows-To-Go path) applies WIM images with the
//! DISM API: `DismInitialize` / `DismOpenSession` / `DismApplyImage` /
//! `DismMountImage` / `DismUnmountImage` / `DismCloseSession` /
//! `DismShutdown`. Those functions live in **dismapi.dll**, which only
//! exists on Windows 8 and later — and even there, some systems ship a
//! dismapi.dll whose export table does not contain `DismApplyImage`
//! (older DISM builds).
//!
//! KalaBoot used to declare those seven functions with
//! `#[link(name = "dismapi")] extern "system"`, i.e. as *static* imports
//! (the import library itself was hand-generated with dlltool — MinGW
//! ships no `libdismapi.a`). The Windows loader resolves static imports
//! before `main()` runs, so on a machine whose dismapi.dll lacks the
//! export the process died at startup with:
//!
//! ```text
//! kalaboot-portable.exe - Entry Point Not Found
//! The procedure entry point DismApplyImage could not be located in
//! the dynamic link library C:\Users\...\kalaboot-portable.exe.
//! ```
//!
//! This is the same failure class as the earlier
//! `GetWindowSubclass` bug (fixed by `src/subclass.rs` + the embedded
//! manifest): a static import of an API that is not present on every
//! supported Windows. The fix is the same shape:
//!
//! 1. **Dynamic loading (this module)** — the seven functions are
//!    *never* statically imported any more. They are resolved at
//!    runtime with `GetProcAddress` on `dismapi.dll`, all-or-nothing.
//!    If the DLL or any export is missing, every wrapper returns the
//!    `ERROR_MOD_NOT_FOUND` HRESULT (`0x8007007E`) instead of the
//!    process dying at startup, and the callers report a clear
//!    "DISM is not available on this Windows" error.
//! 2. **Graceful degradation at the call sites** — `setup_win_to_go`
//!    and `inject_unattend_into_boot_wim` check [`dism_available`]
//!    first and return `WueError::Unsupported` with a plain-language
//!    message. DISM is only needed for the Windows-To-Go / boot.wim
//!    paths; the main bootable-USB path (DD write) never touches it,
//!    so a machine without DISM can still create a normal bootable
//!    USB.
//!
//! Call sites keep the exact DISM call shapes through the wrappers
//! re-exported below, so no call site had to change its logic —
//! only the function names gained a `dism_` prefix.
//!
//! This module is Windows-only. It is a 1:1 port of the Rufus DISM
//! usage (`SetupWinToGo`, `ApplyWindowsCustomization`), not a
//! redesign: same call order (Initialize → OpenSession → ApplyImage →
//! CloseSession → Shutdown), same flags, same "close the session and
//! shut DISM down even on failure" cleanup.

#[cfg(windows)]
use std::ffi::c_void;
#[cfg(windows)]
use std::sync::OnceLock;
#[cfg(windows)]
use windows::core::{HRESULT, PCSTR, PCWSTR};
#[cfg(windows)]
use windows::Win32::Foundation::{BOOL, FARPROC, HMODULE};
#[cfg(windows)]
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};

/// `ERROR_MOD_NOT_FOUND` (126) as an HRESULT — what every wrapper
/// returns when the DISM API could not be resolved. Callers already
/// treat any failing HRESULT as an error, so this degrades exactly
/// like a DISM call that failed at runtime.
#[cfg(windows)]
pub const HRESULT_DISM_UNAVAILABLE: HRESULT = HRESULT(0x8007_007E_u32 as i32);

/// Plain-language explanation shown when DISM is unavailable.
/// Kept as a constant so the UI and the error path always agree.
#[cfg(windows)]
pub const DISM_UNAVAILABLE_MESSAGE: &str = "DISM (dismapi.dll) is not available on this Windows — \
    Windows To Go / boot.wim customization needs Windows 8 or later with DISM. \
    Normal bootable-USB creation still works.";

#[cfg(windows)]
type DismInitializeFn = unsafe extern "system" fn(u32, PCWSTR, PCWSTR) -> HRESULT;
#[cfg(windows)]
type DismOpenSessionFn = unsafe extern "system" fn(PCWSTR, u32, PCWSTR, *mut usize) -> HRESULT;
#[cfg(windows)]
type DismApplyImageFn =
    unsafe extern "system" fn(usize, PCWSTR, u32, *mut c_void, *mut c_void, *mut c_void) -> HRESULT;
#[cfg(windows)]
type DismMountImageFn = unsafe extern "system" fn(
    PCWSTR,
    PCWSTR,
    u32,
    PCWSTR,
    u32,
    *mut c_void,
    *mut c_void,
    *mut c_void,
) -> HRESULT;
#[cfg(windows)]
type DismUnmountImageFn =
    unsafe extern "system" fn(PCWSTR, BOOL, *mut c_void, *mut c_void, *mut c_void) -> HRESULT;
#[cfg(windows)]
type DismCloseSessionFn = unsafe extern "system" fn(usize) -> HRESULT;
#[cfg(windows)]
type DismShutdownFn = unsafe extern "system" fn() -> HRESULT;

/// The seven DISM functions, resolved at runtime.
#[cfg(windows)]
struct DismApi {
    initialize: DismInitializeFn,
    open_session: DismOpenSessionFn,
    apply_image: DismApplyImageFn,
    mount_image: DismMountImageFn,
    unmount_image: DismUnmountImageFn,
    close_session: DismCloseSessionFn,
    shutdown: DismShutdownFn,
}

#[cfg(windows)]
static DISM_API: OnceLock<Option<DismApi>> = OnceLock::new();

/// Resolve the DISM API once. `None` when dismapi.dll or any of its
/// seven exports is missing — callers then get
/// [`HRESULT_DISM_UNAVAILABLE`] from every wrapper instead of the
/// loader killing the process at startup.
#[cfg(windows)]
fn dism_api() -> Option<&'static DismApi> {
    DISM_API.get_or_init(|| unsafe { load_dism() }).as_ref()
}

#[cfg(windows)]
unsafe fn load_dism() -> Option<DismApi> {
    let name: Vec<u16> = "dismapi.dll"
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let h: HMODULE = LoadLibraryW(PCWSTR(name.as_ptr())).ok()?;
    // All seven must exist; a partial DISM is not a thing, but resolve
    // all seven so a half-present export table can never half-work
    // (e.g. Initialize present but ApplyImage missing — the exact
    // failure users hit before this module existed).
    let initialize = get_proc::<DismInitializeFn>(h, b"DismInitialize\0")?;
    let open_session = get_proc::<DismOpenSessionFn>(h, b"DismOpenSession\0")?;
    let apply_image = get_proc::<DismApplyImageFn>(h, b"DismApplyImage\0")?;
    let mount_image = get_proc::<DismMountImageFn>(h, b"DismMountImage\0")?;
    let unmount_image = get_proc::<DismUnmountImageFn>(h, b"DismUnmountImage\0")?;
    let close_session = get_proc::<DismCloseSessionFn>(h, b"DismCloseSession\0")?;
    let shutdown = get_proc::<DismShutdownFn>(h, b"DismShutdown\0")?;
    Some(DismApi {
        initialize,
        open_session,
        apply_image,
        mount_image,
        unmount_image,
        close_session,
        shutdown,
    })
}

#[cfg(windows)]
unsafe fn get_proc<T>(h: HMODULE, name: &[u8]) -> Option<T> {
    let f: FARPROC = GetProcAddress(h, PCSTR(name.as_ptr()));
    f?;
    // FARPROC (Option<fn>) and every concrete fn-pointer type are one
    // machine word; GetProcAddress returned non-null, so this is exact.
    Some(std::mem::transmute_copy::<FARPROC, T>(&f))
}

// ---------------------------------------------------------------------------
// Public API — same shapes as the DISM functions they replace.
// ---------------------------------------------------------------------------

/// `true` when the full DISM API resolved (dismapi.dll present with
/// all seven exports). Exposed for diagnostics and for the graceful
/// early-exit in the Win-To-Go / boot.wim call sites.
#[cfg(windows)]
pub fn dism_available() -> bool {
    dism_api().is_some()
}

/// Drop-in replacement for `DismInitialize`.
///
/// Returns [`HRESULT_DISM_UNAVAILABLE`] when DISM is not present
/// instead of the loader failing at startup. Never statically
/// imports dismapi.dll.
#[cfg(windows)]
pub unsafe fn dism_initialize(
    log_level: u32,
    log_file_path: PCWSTR,
    scratch_directory: PCWSTR,
) -> HRESULT {
    match dism_api() {
        Some(api) => (api.initialize)(log_level, log_file_path, scratch_directory),
        None => HRESULT_DISM_UNAVAILABLE,
    }
}

/// Drop-in replacement for `DismOpenSession`.
#[cfg(windows)]
pub unsafe fn dism_open_session(
    image_path: PCWSTR,
    image_index: u32,
    image_name: PCWSTR,
    session: *mut usize,
) -> HRESULT {
    match dism_api() {
        Some(api) => (api.open_session)(image_path, image_index, image_name, session),
        None => HRESULT_DISM_UNAVAILABLE,
    }
}

/// Drop-in replacement for `DismApplyImage`.
#[cfg(windows)]
pub unsafe fn dism_apply_image(
    session: usize,
    apply_path: PCWSTR,
    flags: u32,
    progress_callback: *mut c_void,
    cancel: *mut c_void,
    progress_data: *mut c_void,
) -> HRESULT {
    match dism_api() {
        Some(api) => (api.apply_image)(
            session,
            apply_path,
            flags,
            progress_callback,
            cancel,
            progress_data,
        ),
        None => HRESULT_DISM_UNAVAILABLE,
    }
}

/// The three progress/cancel pointers a DISM call takes, grouped so the
/// `dism_mount_image` wrapper stays under clippy's argument limit.
#[cfg(windows)]
#[derive(Clone, Copy)]
pub struct DismProgress {
    pub progress_callback: *mut c_void,
    pub cancel: *mut c_void,
    pub progress_data: *mut c_void,
}

/// Drop-in replacement for `DismMountImage`.
#[cfg(windows)]
pub unsafe fn dism_mount_image(
    image_path: PCWSTR,
    mount_path: PCWSTR,
    image_index: u32,
    image_name: PCWSTR,
    flags: u32,
    progress: DismProgress,
) -> HRESULT {
    match dism_api() {
        Some(api) => (api.mount_image)(
            image_path,
            mount_path,
            image_index,
            image_name,
            flags,
            progress.progress_callback,
            progress.cancel,
            progress.progress_data,
        ),
        None => HRESULT_DISM_UNAVAILABLE,
    }
}

/// Drop-in replacement for `DismUnmountImage`.
#[cfg(windows)]
pub unsafe fn dism_unmount_image(
    mount_path: PCWSTR,
    commit: BOOL,
    progress_callback: *mut c_void,
    cancel: *mut c_void,
    progress_data: *mut c_void,
) -> HRESULT {
    match dism_api() {
        Some(api) => {
            (api.unmount_image)(mount_path, commit, progress_callback, cancel, progress_data)
        }
        None => HRESULT_DISM_UNAVAILABLE,
    }
}

/// Drop-in replacement for `DismCloseSession`.
#[cfg(windows)]
pub unsafe fn dism_close_session(session: usize) -> HRESULT {
    match dism_api() {
        Some(api) => (api.close_session)(session),
        None => HRESULT_DISM_UNAVAILABLE,
    }
}

/// Drop-in replacement for `DismShutdown`.
#[cfg(windows)]
pub unsafe fn dism_shutdown() -> HRESULT {
    match dism_api() {
        Some(api) => (api.shutdown)(),
        None => HRESULT_DISM_UNAVAILABLE,
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn unavailable_sentinel_is_error_mod_not_found() {
        // 0x8007007E = FACILITY_WIN32 | ERROR_MOD_NOT_FOUND (126).
        assert_eq!(HRESULT_DISM_UNAVAILABLE.0 as u32, 0x8007_007E);
        assert!(HRESULT_DISM_UNAVAILABLE.is_err());
    }

    #[test]
    fn availability_check_never_panics() {
        // Loads dismapi.dll when present; returns false when absent.
        // Either outcome is a plain bool — the point is that asking
        // must never crash the process (the old static import did).
        let _ = dism_available();
    }

    #[test]
    fn unavailable_message_names_dism_and_the_requirement() {
        assert!(DISM_UNAVAILABLE_MESSAGE.contains("dismapi.dll"));
        assert!(DISM_UNAVAILABLE_MESSAGE.contains("Windows 8"));
    }
}
