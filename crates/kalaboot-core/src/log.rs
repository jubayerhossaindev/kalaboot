//! Save Log (FR-20): write the session log to a file.
//!
//! The GUI accumulates log lines in memory and hands them here when
//! the user clicks "Save Log"; the CLI can do the same. The file
//! starts with a short header (product, version, timestamp) so a
//! saved log is self-describing in a bug report.

use crate::error::KalabootError;
use std::path::Path;
use std::time::SystemTime;

/// Header lines written at the top of every saved log.
pub fn log_header() -> Vec<String> {
    vec![
        "KalaBoot log".to_string(),
        "KalaBoot 0.1.0 (GPLv3, 1:1 port of Rufus)".to_string(),
        format!("Saved: {:?}", SystemTime::now()),
        String::new(),
    ]
}

/// Write `lines` to `path` (overwrites), with the [`log_header`].
/// Each line is written verbatim, one per line.
pub fn save_log(path: &Path, lines: &[String]) -> Result<(), KalabootError> {
    let mut text = log_header().join("\n");
    if !text.ends_with('\n') {
        text.push('\n');
    }
    for line in lines {
        text.push_str(line);
        text.push('\n');
    }
    std::fs::write(path, text).map_err(|e| crate::error::io_with_path(e, path))
}

/// Log severity for one session-log line.
///
/// Levels in increasing severity. The GUI/CLI default to `Info`; `Debug`
/// is only enabled from a verbose flag so a saved log never grows
/// unboundedly on a multi-GB write, and no line ever contains a secret
/// (paths and hashes only — see `docs/60-agents-run/group-3/05-logging.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum LogLevel {
    Debug,
    Info,
    Warning,
    Error,
}

impl LogLevel {
    /// Short tag used at the start of a formatted line.
    pub fn tag(self) -> &'static str {
        match self {
            LogLevel::Debug => "DEBUG",
            LogLevel::Info => "INFO",
            LogLevel::Warning => "WARN",
            LogLevel::Error => "ERROR",
        }
    }
}

/// Format one log line: `[LEVEL] message`.
///
/// The timestamp lives in the saved-log header ([`log_header`]), not on
/// every line — Rufus-style logs are line-oriented and the per-line
/// timestamp would double the log size on long writes for no benefit.
/// `Debug` lines are dropped by callers unless verbose mode is on.
pub fn format_log_line(level: LogLevel, message: &str) -> String {
    format!("[{}] {}", level.tag(), message)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_log_writes_header_and_lines() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("kalaboot.log");
        save_log(&path, &["first line".to_string(), "second line".into()]).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("KalaBoot log"));
        assert!(text.contains("first line"));
        assert!(text.contains("second line"));
        // Overwriting replaces, never appends.
        save_log(&path, &["only this".to_string()]).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(!text.contains("first line"));
        assert!(text.contains("only this"));
    }

    #[test]
    fn save_log_to_missing_directory_is_io_error() {
        let err = save_log(Path::new("/tmp/kalaboot-no-such-dir-12345/x.log"), &[]).unwrap_err();
        assert!(matches!(err, KalabootError::Io(_)));
    }

    #[test]
    fn format_log_line_tags_levels() {
        assert_eq!(format_log_line(LogLevel::Info, "started"), "[INFO] started");
        assert_eq!(
            format_log_line(LogLevel::Error, "write failed"),
            "[ERROR] write failed"
        );
        assert_eq!(
            format_log_line(LogLevel::Warning, "no boot entry"),
            "[WARN] no boot entry"
        );
        assert_eq!(
            format_log_line(LogLevel::Debug, "sector 16"),
            "[DEBUG] sector 16"
        );
    }

    #[test]
    fn log_levels_order_by_severity() {
        assert!(LogLevel::Debug < LogLevel::Info);
        assert!(LogLevel::Info < LogLevel::Warning);
        assert!(LogLevel::Warning < LogLevel::Error);
    }
}
