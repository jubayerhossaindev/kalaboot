//! Elevation pre-check (FR-05).
//!
//! Raw-disk writes need Administrator rights on Windows and root on
//! Unix. KalaBoot checks this **before** any write is attempted —
//! at GUI startup, and again right before START — so a non-elevated
//! user gets a clear message ("run as Administrator") instead of a
//! cryptic access-denied error halfway through a write.
//!
//! The check is deliberately *not* enforced inside [`crate::write_dd`]:
//! unit tests write to temp files (the disk-name test hook), which
//! needs no elevation, and must keep working without it. Callers
//! that target a real device must call [`require_elevation_for_disk`]
//! (or [`require_elevation`]) first; the CLI and the GUI both do.

use crate::disk::Disk;
use crate::error::KalabootError;

/// `true` when the process runs elevated (Administrator on Windows,
/// uid 0 on Unix).
pub fn is_elevated() -> bool {
    imp::is_elevated()
}

/// Fail with [`KalabootError::ElevationRequired`] unless elevated.
/// The message tells the user exactly what to do.
pub fn require_elevation() -> Result<(), KalabootError> {
    if is_elevated() {
        Ok(())
    } else {
        Err(KalabootError::ElevationRequired(
            "KalaBoot must run as Administrator to write to a USB disk. \
             Right-click KalaBoot and choose \"Run as administrator\", then try again."
                .to_string(),
        ))
    }
}

/// Elevation gate for a write target: temp-file test targets (a disk
/// name that is an absolute path on the current platform) need no
/// elevation; every real device does. This is what the CLI calls before
/// `write_dd` / `write_iso_mode`, so `--yes` on a real disk without elevation
/// fails fast with a clear message instead of an I/O error.
pub fn require_elevation_for_disk(disk: &Disk) -> Result<(), KalabootError> {
    if std::path::Path::new(&disk.name).is_absolute() {
        return Ok(()); // test hook: temp file, no device involved
    }
    require_elevation()
}

#[cfg(windows)]
mod imp {
    /// Windows implementation: `true` when the process runs elevated (admin), via `IsUserAnAdmin`.
    pub fn is_elevated() -> bool {
        // `IsUserAnAdmin` (shell32) is the documented one-call check
        // Rufus itself uses for the same purpose.
        unsafe { windows::Win32::UI::Shell::IsUserAnAdmin().as_bool() }
    }
}

#[cfg(unix)]
mod imp {
    /// Unix implementation: `true` when the real UID is 0, read from `/proc/self/status` (falling back to the `UID` environment variable).
    pub fn is_elevated() -> bool {
        // No libc dependency: read the real uid from /proc/self/status.
        // Fall back to the UID env var, then to "not elevated".
        if let Ok(status) = std::fs::read_to_string("/proc/self/status") {
            for line in status.lines() {
                if let Some(rest) = line.strip_prefix("Uid:") {
                    let uid: u32 = rest
                        .split_whitespace()
                        .next()
                        .and_then(|s| s.parse().ok())
                        .unwrap_or(u32::MAX);
                    return uid == 0;
                }
            }
        }
        std::env::var("UID")
            .ok()
            .and_then(|v| v.parse::<u32>().ok())
            .is_some_and(|uid| uid == 0)
    }
}

#[cfg(not(any(windows, unix)))]
mod imp {
    /// Fallback for platforms without an elevation check: always reports not elevated.
    pub fn is_elevated() -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elevation_check_agrees_with_uid() {
        // The two APIs must always agree with each other, on every
        // platform (GitHub Windows runners run elevated; dev machines
        // usually do not — either way the agreement holds).
        assert_eq!(require_elevation().is_ok(), is_elevated());
        #[cfg(unix)]
        {
            // This VM runs the tests as root (uid 0), so elevation must
            // report true here; on a non-root machine it reports false.
            // The assertion is written against the same source of truth
            // the implementation reads, so it holds on either.
            let uid0 = std::fs::read_to_string("/proc/self/status")
                .ok()
                .and_then(|s| {
                    s.lines()
                        .find(|l| l.starts_with("Uid:"))
                        .and_then(|l| l[4..].split_whitespace().next()?.parse::<u32>().ok())
                })
                .is_some_and(|uid| uid == 0);
            assert_eq!(is_elevated(), uid0);
        }
        // On Windows there is no UID: `IsUserAnAdmin` is the check,
        // and the agreement assertion above is the meaningful one.
    }

    #[test]
    fn test_hook_disk_needs_no_elevation() {
        let disk = Disk {
            index: 99,
            // Absolute on the current platform (temp_dir is absolute
            // on both Unix and Windows) — the test hook.
            name: std::env::temp_dir()
                .join("kalaboot-test-target.img")
                .to_string_lossy()
                .into_owned(),
            size_bytes: 0,
            serial: "TEST".to_string(),
            removable: true,
            is_system: false,
            drive_letter: None,
            bus_type: "USB".to_string(),
        };
        assert!(require_elevation_for_disk(&disk).is_ok());
    }

    #[test]
    fn elevation_error_message_tells_user_what_to_do() {
        if is_elevated() {
            return; // cannot observe the error path while elevated
        }
        let err = require_elevation().unwrap_err();
        let msg = format!("{err}");
        assert!(msg.contains("Administrator"), "{msg}");
    }
}
