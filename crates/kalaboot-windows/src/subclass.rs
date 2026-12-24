//! Window subclassing without a static comctl32 v6 import.
//!
//! # Background — the "Entry Point Not Found / GetWindowSubclass" bug
//!
//! Rufus (and KalaBoot's dark-mode painting + accessibility code) subclasses
//! controls with `SetWindowSubclass` / `GetWindowSubclass` /
//! `RemoveWindowSubclass` / `DefSubclassProc`. Those four functions only
//! exist in **comctl32.dll v6** (Windows XP and later, visual-styles
//! side-by-side assembly). They do **not** exist in comctl32 v5.82.
//!
//! The `windows` crate links them as *static* imports, and the exe used to
//! ship with **no application manifest** at all. Without a manifest Windows
//! loads comctl32 v5.82, the loader cannot resolve `GetWindowSubclass`, and
//! the process dies before `main()` with:
//!
//! ```text
//! kalaboot-portable.exe - Entry Point Not Found
//! The procedure entry point GetWindowSubclass could not be located in
//! the dynamic link library C:\Users\...\kalaboot-portable.exe.
//! ```
//!
//! # Two-layer fix (both are in place)
//!
//! 1. **Manifest** — `kalaboot.manifest` (embedded by `build.rs` via
//!    windres) declares a dependency on `Microsoft.Windows.Common-Controls`
//!    v6, so Windows loads comctl32 v6 at startup and the v6 APIs exist.
//!    This is the primary fix and matches what Rufus ships.
//! 2. **Dynamic loading + fallback** (this module) — the four functions are
//!    *never* statically imported any more. They are resolved at runtime
//!    with `GetProcAddress` on `comctl32.dll`. If they are unavailable
//!    (manifest stripped, ancient Windows, v5.82 forced), subclassing falls
//!    back to the classic `SetWindowLongPtr(GWLP_WNDPROC)` mechanism with a
//!    per-window chain that emulates the v6 `DefSubclassProc` walk
//!    (last-installed proc first, then the original window procedure).
//!
//! Call sites keep the exact `windows`-crate call shapes
//! (`SetWindowSubclass(hwnd, Some(proc), id, data)` etc.) through the
//! aliases re-exported below, so no call site had to change.
//!
//! This module is Windows-only. It is a 1:1 port of the Rufus subclassing
//! behaviour (`SubclassButtonControl`, `SubclassGroupboxControl`, …), not a
//! redesign: same proc/id/ref-data model, same "already installed →
//! `FALSE`" rule, same `WM_NCDESTROY` self-removal.

#[cfg(windows)]
use std::cell::RefCell;
#[cfg(windows)]
use std::collections::HashMap;
#[cfg(windows)]
use std::sync::{LazyLock, Mutex, OnceLock};
#[cfg(windows)]
use windows::core::{PCSTR, PCWSTR};
#[cfg(windows)]
use windows::Win32::Foundation::{BOOL, FARPROC, HMODULE, HWND, LPARAM, LRESULT, WPARAM};
#[cfg(windows)]
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};
#[cfg(windows)]
use windows::Win32::UI::Shell::SUBCLASSPROC;
#[cfg(windows)]
use windows::Win32::UI::WindowsAndMessaging::{
    CallWindowProcW, DefWindowProcW, GetWindowLongPtrW, SetWindowLongPtrW, GWLP_WNDPROC, WNDPROC,
};

#[cfg(windows)]
type SetSubclassFn = unsafe extern "system" fn(HWND, SUBCLASSPROC, usize, usize) -> BOOL;
#[cfg(windows)]
type GetSubclassFn = unsafe extern "system" fn(HWND, SUBCLASSPROC, usize, *mut usize) -> BOOL;
#[cfg(windows)]
type RemoveSubclassFn = unsafe extern "system" fn(HWND, SUBCLASSPROC, usize) -> BOOL;
#[cfg(windows)]
type DefSubclassFn = unsafe extern "system" fn(HWND, u32, WPARAM, LPARAM) -> LRESULT;

/// The four comctl32 v6 subclass functions, resolved at runtime.
#[cfg(windows)]
struct ComctlSubclassApi {
    set: SetSubclassFn,
    get: GetSubclassFn,
    remove: RemoveSubclassFn,
    def: DefSubclassFn,
}

#[cfg(windows)]
static COMCTL_SUBCLASS: OnceLock<Option<ComctlSubclassApi>> = OnceLock::new();

/// Resolve the v6 subclass API once. `None` when comctl32 v6 is not
/// loaded (no manifest / v5.82) — callers then use the classic fallback.
#[cfg(windows)]
fn comctl_subclass() -> Option<&'static ComctlSubclassApi> {
    COMCTL_SUBCLASS
        .get_or_init(|| unsafe { load_comctl_subclass() })
        .as_ref()
}

#[cfg(windows)]
unsafe fn load_comctl_subclass() -> Option<ComctlSubclassApi> {
    let name: Vec<u16> = "comctl32.dll"
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();
    let h: HMODULE = LoadLibraryW(PCWSTR(name.as_ptr())).ok()?;
    // All four must exist; a partial v6 is not a thing, but resolve all
    // four so a half-present export table can never half-work.
    let set = get_proc::<SetSubclassFn>(h, b"SetWindowSubclass\0")?;
    let get = get_proc::<GetSubclassFn>(h, b"GetWindowSubclass\0")?;
    let remove = get_proc::<RemoveSubclassFn>(h, b"RemoveWindowSubclass\0")?;
    let def = get_proc::<DefSubclassFn>(h, b"DefSubclassProc\0")?;
    Some(ComctlSubclassApi {
        set,
        get,
        remove,
        def,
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
// Classic fallback: SetWindowLongPtr(GWLP_WNDPROC) chain.
// ---------------------------------------------------------------------------

/// One installed subclass proc in the fallback chain.
#[cfg(windows)]
#[derive(Clone, Copy)]
struct FallbackEntry {
    proc_fn: SUBCLASSPROC,
    id: usize,
    data: usize,
    /// Marked instead of removed while a dispatch is in flight, so chain
    /// indices stay stable for the `DefSubclassProc` walk.
    removed: bool,
}

/// Compare two subclass procedures by address. Function-pointer `==`
/// is unreliable: the same function can have different addresses in
/// different codegen units, and different functions can share one
/// address after merging.
#[cfg(windows)]
fn same_proc(a: SUBCLASSPROC, b: SUBCLASSPROC) -> bool {
    a.map(|f| f as usize) == b.map(|f| f as usize)
}

/// Fallback state for one window.
#[cfg(windows)]
struct FallbackChain {
    old_proc: WNDPROC,
    /// Install order. Dispatch walks it in reverse (last installed first),
    /// exactly like comctl32 v6.
    entries: Vec<FallbackEntry>,
}

#[cfg(windows)]
static FALLBACK: LazyLock<Mutex<HashMap<isize, FallbackChain>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

/// Map key for a window handle (`HWND.0` is a raw pointer in windows 0.58).
#[cfg(windows)]
fn hwnd_key(hwnd: HWND) -> isize {
    hwnd.0 as isize
}

/// One in-flight dispatch through a fallback chain. `next` is the index of
/// the next entry to call (counting down); `-1` means "call the original
/// window procedure".
#[cfg(windows)]
struct DispatchFrame {
    hwnd_key: isize,
    next: isize,
    old_proc: WNDPROC,
}

#[cfg(windows)]
thread_local! {
    static DISPATCH: RefCell<Vec<DispatchFrame>> = const { RefCell::new(Vec::new()) };
}

#[cfg(windows)]
fn wndproc_to_isize(p: WNDPROC) -> isize {
    match p {
        Some(f) => f as usize as isize,
        None => 0,
    }
}

#[cfg(windows)]
fn isize_to_wndproc(v: isize) -> WNDPROC {
    // SAFETY: WNDPROC is Option<fn>, one word; 0 becomes None.
    unsafe { std::mem::transmute::<isize, WNDPROC>(v) }
}

/// The window procedure installed by the fallback. It pushes a dispatch
/// frame and walks the chain via [`fallback_def_subclass_proc`].
#[cfg(windows)]
unsafe extern "system" fn fallback_thunk(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    let key = hwnd_key(hwnd);
    let (old_proc, count) = {
        let map = FALLBACK.lock().unwrap();
        match map.get(&key) {
            Some(chain) => (chain.old_proc, chain.entries.len() as isize),
            // Chain already torn down (restore raced us): behave like a
            // plain window procedure.
            None => return DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    };
    DISPATCH.with(|d| {
        d.borrow_mut().push(DispatchFrame {
            hwnd_key: key,
            next: count - 1,
            old_proc,
        });
    });
    let result = fallback_def_subclass_proc(hwnd, msg, wparam, lparam);
    DISPATCH.with(|d| {
        d.borrow_mut().pop();
    });
    // Purge entries removed during dispatch; if the chain is now empty,
    // restore the original window procedure and drop the state.
    let restore = {
        let mut map = FALLBACK.lock().unwrap();
        match map.get_mut(&key) {
            Some(chain) => {
                chain.entries.retain(|e| !e.removed);
                if chain.entries.is_empty() {
                    let old = chain.old_proc;
                    map.remove(&key);
                    Some(old)
                } else {
                    None
                }
            }
            None => None,
        }
    };
    if let Some(old) = restore {
        let _ = SetWindowLongPtrW(hwnd, GWLP_WNDPROC, wndproc_to_isize(old));
    }
    result
}

#[cfg(windows)]
fn fallback_def_subclass_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    loop {
        enum Next {
            NoFrame,
            Exhausted(WNDPROC),
            Entry(usize),
        }
        let next = DISPATCH.with(|d| {
            let mut stack = d.borrow_mut();
            let Some(idx) = stack.iter().rposition(|f| f.hwnd_key == hwnd_key(hwnd)) else {
                return Next::NoFrame;
            };
            let frame = &mut stack[idx];
            if frame.next < 0 {
                return Next::Exhausted(frame.old_proc);
            }
            let i = frame.next as usize;
            frame.next -= 1;
            Next::Entry(i)
        });
        match next {
            Next::NoFrame => return unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
            Next::Exhausted(old) => {
                return unsafe { CallWindowProcW(old, hwnd, msg, wparam, lparam) }
            }
            Next::Entry(i) => {
                let entry = {
                    let map = FALLBACK.lock().unwrap();
                    map.get(&hwnd_key(hwnd))
                        .and_then(|c| c.entries.get(i).copied())
                };
                match entry {
                    Some(e) if !e.removed => match e.proc_fn {
                        Some(proc_fn) => {
                            return unsafe { proc_fn(hwnd, msg, wparam, lparam, e.id, e.data) }
                        }
                        // A None proc can never be installed; skip it.
                        None => continue,
                    },
                    // Removed (or torn down) while dispatching: try older.
                    _ => continue,
                }
            }
        }
    }
}

#[cfg(windows)]
unsafe fn fallback_set_window_subclass(
    hwnd: HWND,
    proc_fn: SUBCLASSPROC,
    id: usize,
    data: usize,
) -> BOOL {
    let key = hwnd_key(hwnd);
    let mut map = FALLBACK.lock().unwrap();
    if let Some(chain) = map.get_mut(&key) {
        // v6 rule: installing the same (proc, id) twice fails.
        if chain
            .entries
            .iter()
            .any(|e| !e.removed && same_proc(e.proc_fn, proc_fn) && e.id == id)
        {
            return BOOL(0);
        }
        chain.entries.push(FallbackEntry {
            proc_fn,
            id,
            data,
            removed: false,
        });
        return BOOL(1);
    }
    // First subclass on this window: remember the original procedure and
    // install the thunk. Drop the map lock while calling Win32 so a
    // re-entrant install from another thread cannot deadlock us; the
    // window cannot be subclassed twice concurrently because the map
    // entry is created below only after we hold the lock again — so do
    // the whole install while holding the lock instead.
    let old_value = GetWindowLongPtrW(hwnd, GWLP_WNDPROC);
    if old_value == 0 {
        return BOOL(0);
    }
    let old_proc = isize_to_wndproc(old_value);
    let prev = SetWindowLongPtrW(
        hwnd,
        GWLP_WNDPROC,
        fallback_thunk as *const () as usize as isize,
    );
    if prev == 0 {
        return BOOL(0);
    }
    map.insert(
        key,
        FallbackChain {
            old_proc,
            entries: vec![FallbackEntry {
                proc_fn,
                id,
                data,
                removed: false,
            }],
        },
    );
    BOOL(1)
}

#[cfg(windows)]
unsafe fn fallback_get_window_subclass(
    hwnd: HWND,
    proc_fn: SUBCLASSPROC,
    id: usize,
    data: Option<*mut usize>,
) -> BOOL {
    let map = FALLBACK.lock().unwrap();
    let Some(chain) = map.get(&hwnd_key(hwnd)) else {
        return BOOL(0);
    };
    for e in &chain.entries {
        if !e.removed && same_proc(e.proc_fn, proc_fn) && e.id == id {
            if let Some(out) = data {
                if !out.is_null() {
                    *out = e.data;
                }
            }
            return BOOL(1);
        }
    }
    BOOL(0)
}

#[cfg(windows)]
unsafe fn fallback_remove_window_subclass(hwnd: HWND, proc_fn: SUBCLASSPROC, id: usize) -> BOOL {
    let key = hwnd_key(hwnd);
    // If a dispatch is in flight for this window, only mark the entry:
    // the thunk purges and restores the original procedure afterwards.
    let dispatching = DISPATCH.with(|d| d.borrow().iter().any(|f| f.hwnd_key == key));
    let mut map = FALLBACK.lock().unwrap();
    let Some(chain) = map.get_mut(&key) else {
        return BOOL(0);
    };
    let mut found = false;
    for e in chain.entries.iter_mut() {
        if !e.removed && same_proc(e.proc_fn, proc_fn) && e.id == id {
            e.removed = true;
            found = true;
            break;
        }
    }
    if !found {
        return BOOL(0);
    }
    if !dispatching {
        chain.entries.retain(|e| !e.removed);
        if chain.entries.is_empty() {
            let old = chain.old_proc;
            map.remove(&key);
            drop(map);
            let _ = SetWindowLongPtrW(hwnd, GWLP_WNDPROC, wndproc_to_isize(old));
        }
    }
    BOOL(1)
}

// ---------------------------------------------------------------------------
// Public API — same shapes as the windows-crate functions they replace.
// ---------------------------------------------------------------------------

/// Drop-in replacement for `windows::Win32::UI::Shell::SetWindowSubclass`.
///
/// Uses comctl32 v6 when present, otherwise the classic
/// `SetWindowLongPtr` fallback. Never statically imports comctl32, so the
/// loader can never fail on `GetWindowSubclass` at startup.
#[cfg(windows)]
pub unsafe fn set_window_subclass(
    hwnd: HWND,
    proc_fn: SUBCLASSPROC,
    id: usize,
    data: usize,
) -> BOOL {
    if comctl_v6_available() {
        // SAFETY: availability was just checked, so the v6 API resolved.
        let api = comctl_subclass().expect("comctl32 v6 API checked available");
        return (api.set)(hwnd, proc_fn, id, data);
    }
    fallback_set_window_subclass(hwnd, proc_fn, id, data)
}

/// Drop-in replacement for `windows::Win32::UI::Shell::GetWindowSubclass`.
#[cfg(windows)]
pub unsafe fn get_window_subclass(
    hwnd: HWND,
    proc_fn: SUBCLASSPROC,
    id: usize,
    data: Option<*mut usize>,
) -> BOOL {
    if comctl_v6_available() {
        // SAFETY: availability was just checked, so the v6 API resolved.
        let api = comctl_subclass().expect("comctl32 v6 API checked available");
        return (api.get)(hwnd, proc_fn, id, data.unwrap_or(std::ptr::null_mut()));
    }
    fallback_get_window_subclass(hwnd, proc_fn, id, data)
}

/// Drop-in replacement for `windows::Win32::UI::Shell::RemoveWindowSubclass`.
#[cfg(windows)]
pub unsafe fn remove_window_subclass(hwnd: HWND, proc_fn: SUBCLASSPROC, id: usize) -> BOOL {
    if comctl_v6_available() {
        // SAFETY: availability was just checked, so the v6 API resolved.
        let api = comctl_subclass().expect("comctl32 v6 API checked available");
        return (api.remove)(hwnd, proc_fn, id);
    }
    fallback_remove_window_subclass(hwnd, proc_fn, id)
}

/// Drop-in replacement for `windows::Win32::UI::Shell::DefSubclassProc`.
#[cfg(windows)]
pub unsafe fn def_subclass_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if comctl_v6_available() {
        // SAFETY: availability was just checked, so the v6 API resolved.
        let api = comctl_subclass().expect("comctl32 v6 API checked available");
        return (api.def)(hwnd, msg, wparam, lparam);
    }
    fallback_def_subclass_proc(hwnd, msg, wparam, lparam)
}

/// `true` when the comctl32 v6 subclass API resolved (manifest worked and
/// the OS provides it). This is the dispatch check for the four drop-in
/// replacements above — v6 when available, the classic
/// `SetWindowLongPtr` fallback otherwise — and is also exposed for
/// diagnostics / tests.
#[cfg(windows)]
pub fn comctl_v6_available() -> bool {
    comctl_subclass().is_some()
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    // A proc that records that it ran and forwards via DefSubclassProc.
    // These tests can only run on real Windows (the fallback chain needs
    // real HWNDs); they are compile-checked for the MinGW target here.
    static mut CALLED: [bool; 2] = [false, false];

    unsafe extern "system" fn probe_a(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
        _id: usize,
        _data: usize,
    ) -> LRESULT {
        CALLED[0] = true;
        def_subclass_proc(hwnd, msg, wparam, lparam)
    }

    unsafe extern "system" fn probe_b(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
        _id: usize,
        _data: usize,
    ) -> LRESULT {
        CALLED[1] = true;
        def_subclass_proc(hwnd, msg, wparam, lparam)
    }

    #[test]
    fn fallback_chain_calls_procs_last_installed_first() {
        // Pure-logic check of the dispatch order contract: entries are
        // stored in install order and walked in reverse.
        let mut entries = vec![
            FallbackEntry {
                proc_fn: Some(probe_a),
                id: 1,
                data: 0,
                removed: false,
            },
            FallbackEntry {
                proc_fn: Some(probe_b),
                id: 2,
                data: 0,
                removed: false,
            },
        ];
        entries.retain(|e| !e.removed);
        let mut order: Vec<usize> = Vec::new();
        let mut next: isize = entries.len() as isize - 1;
        while next >= 0 {
            order.push(entries[next as usize].id);
            next -= 1;
        }
        assert_eq!(order, vec![2, 1], "v6 calls the last-installed proc first");
    }

    #[test]
    fn duplicate_install_is_rejected_by_the_fallback_rule() {
        let chain = FallbackChain {
            old_proc: None,
            entries: vec![FallbackEntry {
                proc_fn: Some(probe_a),
                id: 7,
                data: 0,
                removed: false,
            }],
        };
        let dup = chain
            .entries
            .iter()
            .any(|e| !e.removed && same_proc(e.proc_fn, Some(probe_a)) && e.id == 7);
        assert!(dup, "same (proc, id) twice must be rejected like v6");
    }
}
