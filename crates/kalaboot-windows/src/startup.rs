//! Startup diagnostics for the Windows GUI.
//!
//! The GUI runs with `windows_subsystem = "windows"`, so there is no
//! console: without this module a panic anywhere on the startup path,
//! or a failed `RegisterClassExW` / `CreateWindowExW`, kills the
//! process silently and the user sees nothing at all — the exact
//! "open hoina, kichu show korena" report.
//!
//! This module gives every startup failure a visible face:
//! * a panic hook that writes the panic to `kalaboot.log` (next to
//!   the exe) and shows a message box with the same text;
//! * `startup_log`, a best-effort append-only log next to the exe, so
//!   the user can send us the file and we can see how far startup got;
//! * `show_fatal`, a message box for failures `run()` detects itself
//!   (window class / window creation).
//!
//! Windows-only (`cfg(windows)`).

use std::sync::atomic::{AtomicBool, Ordering};

use windows::core::PCWSTR;
use windows::Win32::Foundation::HWND;
use windows::Win32::System::LibraryLoader::GetModuleFileNameW;
use windows::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK};

/// Set by the panic hook when a panic fires during startup. `run()`
/// checks it after a failed `CreateWindowExW` so it does not show a
/// second, redundant message box — the hook already showed one.
pub static STARTUP_PANIC: AtomicBool = AtomicBool::new(false);

/// Re-entrancy guard for the panic hook itself.
static IN_HOOK: AtomicBool = AtomicBool::new(false);

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn timestamp_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Path of the startup log: `kalaboot.log` next to the exe.
pub fn log_path() -> std::path::PathBuf {
    unsafe {
        let mut buf = [0u16; 260];
        let len = GetModuleFileNameW(None, &mut buf);
        if len > 0 {
            let exe = String::from_utf16_lossy(&buf[..len as usize]);
            if let Some(dir) = std::path::Path::new(&exe).parent() {
                return dir.join("kalaboot.log");
            }
        }
    }
    std::env::current_dir()
        .unwrap_or_default()
        .join("kalaboot.log")
}

/// Append one line to `kalaboot.log` (best-effort; never panics).
pub fn startup_log(msg: &str) {
    let line = format!("[{}] {}\r\n", timestamp_secs(), msg);
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(log_path())
    {
        use std::io::Write;
        let _ = f.write_all(line.as_bytes());
    }
}

/// Show a fatal startup error in a message box (best-effort).
pub fn show_fatal(msg: &str) {
    let title = wide("KalaBoot — Startup error");
    let text = wide(msg);
    unsafe {
        let _ = MessageBoxW(
            HWND::default(),
            PCWSTR(text.as_ptr()),
            PCWSTR(title.as_ptr()),
            MB_OK | MB_ICONERROR,
        );
    }
}

/// Install the panic hook: every panic is written to `kalaboot.log`
/// and shown in a message box, so a crash during startup is never
/// silent again. Safe to call once at the start of `run()`.
pub fn install_panic_hook() {
    std::panic::set_hook(Box::new(|info| {
        STARTUP_PANIC.store(true, Ordering::SeqCst);
        let detail = info.to_string();
        startup_log(&format!("PANIC: {detail}"));
        // A panic inside the hook itself must not recurse forever.
        if !IN_HOOK.swap(true, Ordering::SeqCst) {
            show_fatal(&format!(
                "KalaBoot crashed during startup.\n\n{detail}\n\nDetails were written to:\n{}",
                log_path().display()
            ));
        }
    }));
}
