//! Audit trail (Group 5, Agent 8) — an append-only local record of
//! what KalaBoot did, for bug reports and for proving a write was
//! (or was not) authorised.
//!
//! Format: one JSON object per line in `kalaboot-audit.log`, next to
//! the settings file (portable: next to the exe). No dependency, so
//! the JSON is written by hand and kept deliberately flat.
//!
//! Privacy / redaction — the audit trail MUST NOT contain:
//! * full file paths (only the ISO file *name*, never its directory);
//! * disk serial numbers, volume GUIDs or user names;
//! * ISO contents, keys or hashes of user files (the ISO's own
//!   SHA-256 *verification result* — pass/fail — is recorded, not
//!   the hash itself, so a log shared in a bug report leaks nothing).
//!
//! Events recorded: app start/exit, ISO selected, ISO verification
//! pass/fail, write started / completed / cancelled / failed, disk
//! safety-block, settings changed, feature flag changed, kill-switch
//! activated. Ordinary progress percentages are NOT audited (the
//! session log in [`crate::log`] already covers those).

use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

/// Kinds of auditable events. The `as_str` value is stable — it is
/// what appears in the log file, so never rename one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuditKind {
    AppStart,
    AppExit,
    IsoSelected,
    IsoVerified,
    IsoVerifyFailed,
    WriteStarted,
    WriteCompleted,
    WriteCancelled,
    WriteFailed,
    SafetyBlocked,
    SettingsChanged,
    FlagChanged,
    KillSwitchActivated,
}

impl AuditKind {
    /// Stable string written to the log file. Never rename a value:
    /// old log files and bug reports depend on these strings.
    pub fn as_str(self) -> &'static str {
        match self {
            AuditKind::AppStart => "app_start",
            AuditKind::AppExit => "app_exit",
            AuditKind::IsoSelected => "iso_selected",
            AuditKind::IsoVerified => "iso_verified",
            AuditKind::IsoVerifyFailed => "iso_verify_failed",
            AuditKind::WriteStarted => "write_started",
            AuditKind::WriteCompleted => "write_completed",
            AuditKind::WriteCancelled => "write_cancelled",
            AuditKind::WriteFailed => "write_failed",
            AuditKind::SafetyBlocked => "safety_blocked",
            AuditKind::SettingsChanged => "settings_changed",
            AuditKind::FlagChanged => "flag_changed",
            AuditKind::KillSwitchActivated => "kill_switch_activated",
        }
    }
}

/// One audit event. `detail` is a short free-text note, already
/// redacted by the caller (see module docs).
#[derive(Debug, Clone, PartialEq)]
pub struct AuditEvent {
    pub kind: AuditKind,
    /// Seconds since the Unix epoch.
    pub unix_time: u64,
    pub detail: String,
}

impl AuditEvent {
    /// Build an event stamped with the current Unix time. `detail`
    /// must already be redacted by the caller (see module docs):
    /// ISO file *name* only, never a full path, serial or user name.
    pub fn new(kind: AuditKind, detail: impl Into<String>) -> Self {
        AuditEvent {
            kind,
            unix_time: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0),
            detail: detail.into(),
        }
    }

    /// Render as one JSON line (hand-rolled: flat object, string
    /// escaping for `"` and `\` and control chars only).
    pub fn to_json_line(&self) -> String {
        format!(
            "{{\"t\":{},\"kind\":\"{}\",\"detail\":\"{}\"}}",
            self.unix_time,
            self.kind.as_str(),
            json_escape(&self.detail)
        )
    }
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

/// Keep only the file name of a path for the audit trail — never log
/// a full user path. `C:\isos\win11.iso` → `win11.iso`.
///
/// Both separators are honoured on **every** platform: on Linux a
/// Windows path's `\` is an ordinary character for `std::path`, so
/// `Path::file_name` would return the whole path — username
/// included — into the audit log. Splitting on `/` and `\` by hand
/// keeps the trail free of user names whatever OS wrote the path.
pub fn basename_only(path: &str) -> String {
    let base = path
        .rsplit(['/', '\\'])
        .find(|seg| !seg.is_empty())
        .unwrap_or("");
    if base.is_empty() {
        "[unknown]".to_string()
    } else {
        base.to_string()
    }
}

/// Append one event to the audit log file (created if missing).
/// Failure to write the audit log must never break the operation
/// being audited, so callers should ignore the `Err`.
pub fn append_event(log_path: &Path, event: &AuditEvent) -> std::io::Result<()> {
    let mut f = OpenOptions::new()
        .create(true)
        .append(true)
        .open(log_path)?;
    writeln!(f, "{}", event.to_json_line())?;
    Ok(())
}

/// Where the audit log lives: next to the settings file, named
/// `kalaboot-audit.log` (portable: next to the exe). The GUI/CLI
/// pass the settings path they already resolved, so the two files
/// can never drift apart.
pub fn audit_log_path(settings_path: &Path) -> std::path::PathBuf {
    settings_path
        .parent()
        .map(|d| d.join("kalaboot-audit.log"))
        .unwrap_or_else(|| std::path::PathBuf::from("kalaboot-audit.log"))
}

/// A handle on one audit log file. The GUI owns one of these for the
/// whole session; [`AuditLogger::log`] swallows I/O errors, so an
/// audit failure can never break the operation being audited.
#[derive(Debug, Clone)]
pub struct AuditLogger {
    log_path: std::path::PathBuf,
}

impl AuditLogger {
    /// Create a logger for `log_path` (usually from
    /// [`audit_log_path`]). Nothing is written until [`AuditLogger::log`].
    pub fn new(log_path: &Path) -> Self {
        AuditLogger {
            log_path: log_path.to_path_buf(),
        }
    }

    /// The file this logger appends to.
    pub fn path(&self) -> &Path {
        &self.log_path
    }

    /// Append one event. Errors are swallowed on purpose: the audit
    /// trail is a record, never a gate.
    pub fn log(&self, kind: AuditKind, detail: impl Into<String>) {
        let _ = append_event(&self.log_path, &AuditEvent::new(kind, detail));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn json_line_is_flat_and_escaped() {
        let e = AuditEvent {
            kind: AuditKind::WriteStarted,
            unix_time: 1_700_000_000,
            detail: "iso \"win\" \\ test".to_string(),
        };
        assert_eq!(
            e.to_json_line(),
            r#"{"t":1700000000,"kind":"write_started","detail":"iso \"win\" \\ test"}"#
        );
    }

    #[test]
    fn basename_only_strips_directories() {
        assert_eq!(basename_only("win11.iso"), "win11.iso");
        assert_eq!(basename_only("/home/user/isos/win11.iso"), "win11.iso");
        assert_eq!(basename_only(""), "[unknown]");
    }

    #[test]
    fn basename_only_strips_windows_paths_on_any_platform() {
        // P1 (100-agent run, G5 finding): on Linux a Windows path
        // leaked whole — username included — into the audit trail.
        // Both separators are honoured everywhere now.
        assert_eq!(basename_only("C:\\Users\\jubayer\\x.iso"), "x.iso");
        assert_eq!(
            basename_only("C:\\Users\\jubayer\\isos\\win11.iso"),
            "win11.iso"
        );
        assert!(!basename_only("C:\\Users\\jubayer\\x.iso").contains("jubayer"));
        // Mixed separators, trailing separators, bare separators.
        assert_eq!(basename_only("C:/Users/jubayer/x.iso"), "x.iso");
        assert_eq!(basename_only("/home\\user/mixed\\win11.iso"), "win11.iso");
        assert_eq!(basename_only("C:\\Users\\jubayer\\"), "jubayer");
        assert_eq!(basename_only("/"), "[unknown]");
        assert_eq!(basename_only("\\\\server\\share\\x.iso"), "x.iso");
    }

    #[test]
    fn append_creates_and_appends() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("kalaboot-audit.log");
        append_event(&path, &AuditEvent::new(AuditKind::AppStart, "v1.0.0")).unwrap();
        append_event(&path, &AuditEvent::new(AuditKind::IsoVerified, "win11.iso")).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(text.lines().count(), 2);
        assert!(text.contains("app_start") && text.contains("iso_verified"));
    }

    #[test]
    fn kind_strings_are_stable() {
        assert_eq!(
            AuditKind::KillSwitchActivated.as_str(),
            "kill_switch_activated"
        );
        assert_eq!(AuditKind::SafetyBlocked.as_str(), "safety_blocked");
    }

    #[test]
    fn audit_log_sits_next_to_settings_file() {
        let dir = tempfile::tempdir().unwrap();
        let settings = dir.path().join("KalaBoot").join("kalaboot.ini");
        assert_eq!(
            audit_log_path(&settings),
            dir.path().join("KalaBoot").join("kalaboot-audit.log")
        );
        assert_eq!(
            audit_log_path(Path::new("kalaboot.ini")),
            Path::new("kalaboot-audit.log")
        );
    }

    #[test]
    fn logger_appends_and_never_panics_on_bad_path() {
        let dir = tempfile::tempdir().unwrap();
        let logger = AuditLogger::new(&dir.path().join("kalaboot-audit.log"));
        logger.log(AuditKind::AppStart, "v1.0.0");
        logger.log(AuditKind::IsoSelected, "win11.iso");
        let text = std::fs::read_to_string(logger.path()).unwrap();
        assert_eq!(text.lines().count(), 2);
        assert!(text.contains("app_start") && text.contains("iso_selected"));

        // A directory is not a writable log file: log() must swallow
        // the error, never panic, never break the caller.
        let bad = AuditLogger::new(dir.path());
        bad.log(AuditKind::WriteFailed, "disk gone");
    }
}
