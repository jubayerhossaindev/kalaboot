//! Group 3, Agent 5 (60-agent run 2) — session-log format tests.
//!
//! Covers `crate::log` (`LogLevel`, `format_log_line`, `save_log`) and
//! the PII-redaction contract of the log pipeline:
//!
//! * the session log (`save_log`) writes lines **verbatim** — there is
//!   no redaction step inside `crate::log`;
//! * the only redactor in the crate is `audit::basename_only`, which
//!   reduces a path to its file name (both separators, every platform);
//! * callers (GUI `app.rs`) must therefore redact *before* logging.
//!   Two call sites do not do that yet — see `log_line_does_not_redact`
//!   and `docs/60-agents-run-2/group-3/log.md` (P1 findings).
//!
//! The `*_known_gap` test below pins the current (leaky) behaviour on
//! purpose: when a `redact_log_line` helper lands in `crate::log`,
//! that test must be flipped to assert the redacted output.

use kalaboot_core::{basename_only, format_log_line, save_log, LogLevel};

/// The filtering rule callers are expected to apply (documented in
/// `log.rs`: `Debug` lines are dropped unless verbose mode is on).
/// NOTE: no such helper exists in the crate yet — this predicate lives
/// here only so the ordering contract it relies on is tested.
fn visible_at(level: LogLevel, min_level: LogLevel) -> bool {
    level >= min_level
}

#[test]
fn format_log_line_all_levels_exact() {
    assert_eq!(
        format_log_line(LogLevel::Debug, "sector 16"),
        "[DEBUG] sector 16"
    );
    assert_eq!(format_log_line(LogLevel::Info, "started"), "[INFO] started");
    assert_eq!(
        format_log_line(LogLevel::Warning, "no boot entry"),
        "[WARN] no boot entry"
    );
    assert_eq!(
        format_log_line(LogLevel::Error, "write failed"),
        "[ERROR] write failed"
    );
}

#[test]
fn format_log_line_is_single_line_no_trailing_newline() {
    let line = format_log_line(LogLevel::Info, "KalaBoot 0.1.0 — Ready.");
    assert!(
        !line.ends_with('\n'),
        "log line must not end with a newline: {line:?}"
    );
    assert!(
        !line.contains('\n'),
        "log line must stay one line: {line:?}"
    );
    assert!(
        line.starts_with("[INFO] "),
        "line must start with its level tag: {line:?}"
    );
}

#[test]
fn level_ordering_supports_filtering() {
    // Ordering is the whole filtering mechanism: Debug < Info <
    // Warning < Error, so `level >= min_level` is a valid filter.
    assert!(LogLevel::Debug < LogLevel::Info);
    assert!(LogLevel::Info < LogLevel::Warning);
    assert!(LogLevel::Warning < LogLevel::Error);

    // Default minimum is Info: Debug is hidden, everything else shows.
    assert!(!visible_at(LogLevel::Debug, LogLevel::Info));
    assert!(visible_at(LogLevel::Info, LogLevel::Info));
    assert!(visible_at(LogLevel::Warning, LogLevel::Info));
    assert!(visible_at(LogLevel::Error, LogLevel::Info));

    // Verbose minimum is Debug: everything shows.
    assert!(visible_at(LogLevel::Debug, LogLevel::Debug));

    // Error-only minimum: only errors survive.
    assert!(!visible_at(LogLevel::Warning, LogLevel::Error));
    assert!(visible_at(LogLevel::Error, LogLevel::Error));
}

#[test]
fn basename_only_redacts_windows_path_with_username() {
    // P1 case from the audit: the GUI logged the full ISO path
    // (`Selected ISO: C:\Users\jubayer\...`). The redactor must
    // reduce it to the file name on every platform.
    let out = basename_only("C:\\Users\\jubayer\\isos\\win11.iso");
    assert_eq!(out, "win11.iso");
    assert!(!out.contains("jubayer"), "username must not leak: {out}");
    assert!(
        !out.contains('\\'),
        "no directory separator may survive: {out}"
    );
}

#[test]
fn basename_only_redacts_unix_path_and_serial_like_names() {
    assert_eq!(basename_only("/home/jubayer/secret.iso"), "secret.iso");
    assert!(!basename_only("/home/jubayer/secret.iso").contains("jubayer"));
    // A bare file name passes through unchanged (no path to strip).
    assert_eq!(basename_only("win11.iso"), "win11.iso");
    // Empty / separator-only input never yields an empty leak.
    assert_eq!(basename_only(""), "[unknown]");
    assert_eq!(basename_only("/"), "[unknown]");
    // A disk serial is NOT a path, so basename_only cannot hide it:
    // serials must never be put into a log line in the first place.
    // (The GUI shows the serial in the advanced-drive UI panel only;
    // it is not logged — see docs/60-agents-run-2/group-3/log.md.)
    let serial = "WD-WMC1T1234567";
    assert_eq!(basename_only(serial), serial);
}

#[test]
fn save_log_with_redacted_lines_contains_no_pii() {
    // The workflow callers must follow: redact first, then save.
    // A saved log built this way must contain no username, no full
    // path and no disk serial.
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("kalaboot.log");
    let iso = basename_only("C:\\Users\\jubayer\\isos\\win11.iso");
    let lines = vec![
        format_log_line(LogLevel::Info, "KalaBoot 0.1.0 — Ready."),
        format_log_line(LogLevel::Info, &format!("Selected ISO: {iso}")),
        format_log_line(LogLevel::Info, "Writing win11.iso to USB (ISO mode) …"),
    ];
    save_log(&path, &lines).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(
        text.contains("KalaBoot log"),
        "saved log must carry its header"
    );
    assert!(text.contains("[INFO] Selected ISO: win11.iso"));
    assert!(!text.contains("jubayer"), "username leaked into saved log");
    assert!(
        !text.contains("C:\\Users"),
        "full path leaked into saved log"
    );
    assert!(
        !text.contains("WD-WMC1T1234567"),
        "disk serial leaked into saved log"
    );
}

#[test]
fn log_line_does_not_redact_paths_known_gap() {
    // KNOWN GAP (P1, 60-agent run 2): `format_log_line` formats the
    // message verbatim — it does not strip paths, usernames or
    // serials. So `Selected ISO: C:\Users\jubayer\...` reaches the
    // saved log unchanged when a caller passes the raw path, which
    // `app.rs::on_iso_chosen` and the write-start log line do today.
    // This test pins that behaviour; flip it to assert redaction
    // the day `crate::log` gains a redactor.
    let line = format_log_line(
        LogLevel::Info,
        "Selected ISO: C:\\Users\\jubayer\\isos\\win11.iso",
    );
    assert_eq!(
        line, "[INFO] Selected ISO: C:\\Users\\jubayer\\isos\\win11.iso",
        "format_log_line currently passes PII through verbatim"
    );
    assert!(
        line.contains("jubayer"),
        "gap marker: username still present"
    );
}
