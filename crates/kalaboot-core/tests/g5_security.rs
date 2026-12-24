//! Group 5 — Security / Hardening / Secrets agents.
//! Audit redaction, log format, and no-network-by-default invariants.

use kalaboot_core::{
    append_event, basename_only, format_log_line, AuditEvent, AuditKind, LogLevel, Settings,
};

#[test]
fn g5_audit_basename_strips_user_paths() {
    assert_eq!(basename_only("/home/jubayer/secret.iso"), "secret.iso");
    assert_eq!(basename_only("win11.iso"), "win11.iso");
    // No full Unix path may leak through the audit trail.
    assert!(!basename_only("/home/jubayer/x.iso").contains("jubayer"));
}

#[test]
fn g5_audit_windows_path_no_longer_leaks() {
    // Fixed (P0-fixes run): `basename_only` honours both `/` and
    // `\` on every platform, so a Windows-style path no longer leaks
    // the username into the audit trail on Linux builds.
    let out = basename_only("C:\\Users\\jubayer\\x.iso");
    assert_eq!(out, "x.iso", "Windows path must reduce to its basename");
    assert!(!out.contains("jubayer"), "username must not leak: {out}");
}

#[test]
fn g5_audit_json_escapes_quotes_and_newlines() {
    let ev = AuditEvent::new(AuditKind::WriteStarted, "disk \"x\"\nline2\\end");
    let line = ev.to_json_line();
    assert!(line.contains("\\\"x\\\""), "quotes must be escaped: {line}");
    assert!(line.contains("\\n"), "newline must be escaped: {line}");
    assert!(!line.contains('\n'), "JSON line must stay one line");
    assert!(line.contains("\"kind\":\"write_started\""));
}

#[test]
fn g5_audit_append_creates_and_appends() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("audit.log");
    append_event(&log, &AuditEvent::new(AuditKind::WriteStarted, "start")).unwrap();
    append_event(&log, &AuditEvent::new(AuditKind::WriteCompleted, "done")).unwrap();
    let text = std::fs::read_to_string(&log).unwrap();
    assert_eq!(text.lines().count(), 2);
    assert!(text.contains("write_started") && text.contains("write_completed"));
}

#[test]
fn g5_log_lines_are_tagged_and_single_line() {
    assert_eq!(format_log_line(LogLevel::Info, "hello"), "[INFO] hello");
    assert_eq!(format_log_line(LogLevel::Warning, "w"), "[WARN] w");
    assert_eq!(format_log_line(LogLevel::Error, "e"), "[ERROR] e");
    assert_eq!(format_log_line(LogLevel::Debug, "d"), "[DEBUG] d");
}

#[test]
fn g5_defaults_are_private_by_default() {
    let s = Settings::default();
    // No network unless the user opts in (update_check OFF).
    assert!(!s.update_check, "update_check must default OFF");
    assert!(s.verify_iso, "ISO verification must default ON");
    assert_eq!(s.language, "", "no language forced by default");
    // Settings text must never carry a credential field.
    let text = s.to_text();
    for bad in ["password", "secret", "api_key", "token"] {
        assert!(
            !text.to_lowercase().contains(bad),
            "settings text leaked {bad}"
        );
    }
}

#[test]
fn g5_settings_ignore_malicious_lines() {
    let weird = "# KalaBoot settings v1\ntheme=black\nnot-a-kv-line\ntheme=garbage\nlanguage=bn\nupdate_check=yes-please\n";
    let s = Settings::from_text(weird);
    // First valid theme wins; garbage theme must not crash or override.
    assert_eq!(s.theme.as_str(), "black");
    assert_eq!(s.language, "bn");
    assert!(
        !s.update_check,
        "unparsable bool must keep the safe default (OFF)"
    );
}
