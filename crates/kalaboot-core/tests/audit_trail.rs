//! Group 5, Agent 8 (60-agent run 2) — Audit Trail integration tests.
//!
//! Verifies the claims in `kalaboot-core/src/audit.rs` from outside
//! the crate, the way the GUI/CLI would use it:
//! * append-only JSON-lines log, readable back line by line;
//! * PII redaction (`basename_only`) for ISO paths;
//! * all 13 event kinds present with stable strings;
//! * tamper detection — NONE exists today (known gap, see test);
//! * the `AuditLogger` handle the GUI is supposed to own.
//!
//! Wiring status at time of writing (2026-12-24): the GUI
//! (`kalaboot-windows`) and the CLI (`kalaboot-cli`) never construct
//! an `AuditLogger` and never emit an audit event — the trail exists
//! but nothing writes to it in production. These tests pin the
//! library behaviour so wiring it up later cannot silently regress.

use kalaboot_core::audit::{audit_log_path, AuditLogger};
use kalaboot_core::{append_event, basename_only, AuditEvent, AuditKind};

/// All 13 event kinds, in declaration order.
const ALL_KINDS: [AuditKind; 13] = [
    AuditKind::AppStart,
    AuditKind::AppExit,
    AuditKind::IsoSelected,
    AuditKind::IsoVerified,
    AuditKind::IsoVerifyFailed,
    AuditKind::WriteStarted,
    AuditKind::WriteCompleted,
    AuditKind::WriteCancelled,
    AuditKind::WriteFailed,
    AuditKind::SafetyBlocked,
    AuditKind::SettingsChanged,
    AuditKind::FlagChanged,
    AuditKind::KillSwitchActivated,
];

#[test]
fn audit_append_then_read_back_in_order() {
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("kalaboot-audit.log");

    append_event(&log, &AuditEvent::new(AuditKind::AppStart, "v1.0.0")).unwrap();
    append_event(
        &log,
        &AuditEvent::new(
            AuditKind::IsoSelected,
            basename_only("C:\\Users\\jubayer\\isos\\win11.iso"),
        ),
    )
    .unwrap();
    append_event(
        &log,
        &AuditEvent::new(AuditKind::WriteCompleted, "win11.iso"),
    )
    .unwrap();

    let text = std::fs::read_to_string(&log).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 3, "one JSON object per line: {text}");
    assert!(lines[0].contains("\"kind\":\"app_start\""));
    assert!(lines[1].contains("\"kind\":\"iso_selected\""));
    assert!(lines[2].contains("\"kind\":\"write_completed\""));
    // Every line is a flat JSON object with t / kind / detail.
    for line in &lines {
        assert!(
            line.starts_with("{\"t\":"),
            "line must be a JSON object: {line}"
        );
        assert!(
            line.contains("\"detail\":\""),
            "line must carry detail: {line}"
        );
        assert!(line.ends_with('}'), "line must end cleanly: {line}");
    }
    // Append-only: earlier lines are untouched by later appends.
    append_event(&log, &AuditEvent::new(AuditKind::AppExit, "")).unwrap();
    let text2 = std::fs::read_to_string(&log).unwrap();
    assert!(
        text2.starts_with(&text),
        "append must not rewrite earlier lines"
    );
    assert_eq!(text2.lines().count(), 4);
}

#[test]
fn audit_redacts_iso_path_and_username_but_not_a_bare_serial() {
    // A full path (either separator, either OS) reduces to the file
    // name, so no user name or directory leaks into the trail.
    let detail = basename_only("C:\\Users\\jubayer\\isos\\win11.iso");
    assert_eq!(detail, "win11.iso");
    assert!(!detail.contains("jubayer"));

    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("kalaboot-audit.log");
    append_event(&log, &AuditEvent::new(AuditKind::IsoSelected, detail)).unwrap();
    let text = std::fs::read_to_string(&log).unwrap();
    assert!(text.contains("win11.iso"));
    assert!(
        !text.contains("jubayer"),
        "username must not reach the log: {text}"
    );
    assert!(
        !text.contains("C:\\"),
        "full path must not reach the log: {text}"
    );

    // GAP (documented, not fixed here): redaction is caller-side
    // only. `basename_only` is a path helper — a bare disk serial is
    // NOT a path, so it passes through unchanged, and `AuditEvent::new`
    // / `append_event` perform no scrubbing at all. A caller that
    // passes a raw serial (or a raw path) leaks it verbatim:
    let serial = "WD-WX12A34B56C7";
    assert_eq!(basename_only(serial), serial, "serial is not a path");
    let raw = AuditEvent::new(AuditKind::WriteStarted, format!("disk {serial}"));
    assert!(
        raw.to_json_line().contains(serial),
        "no automatic scrubbing in AuditEvent — callers must redact first"
    );
}

#[test]
fn audit_all_thirteen_kinds_have_distinct_stable_strings() {
    let expected = [
        "app_start",
        "app_exit",
        "iso_selected",
        "iso_verified",
        "iso_verify_failed",
        "write_started",
        "write_completed",
        "write_cancelled",
        "write_failed",
        "safety_blocked",
        "settings_changed",
        "flag_changed",
        "kill_switch_activated",
    ];
    let mut seen: Vec<&str> = ALL_KINDS.iter().map(|k| k.as_str()).collect();
    seen.sort_unstable();
    seen.dedup();
    assert_eq!(seen.len(), 13, "13 kinds must map to 13 distinct strings");
    for (kind, want) in ALL_KINDS.iter().zip(expected.iter()) {
        assert_eq!(kind.as_str(), *want, "stable string must never change");
    }

    // Every kind round-trips through a real log file.
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("kalaboot-audit.log");
    for kind in ALL_KINDS {
        append_event(&log, &AuditEvent::new(kind, "probe")).unwrap();
    }
    let text = std::fs::read_to_string(&log).unwrap();
    assert_eq!(text.lines().count(), 13);
    for want in expected {
        assert!(
            text.contains(&format!("\"kind\":\"{want}\"")),
            "missing {want}"
        );
    }
}

#[test]
fn audit_tamper_is_not_detected_today() {
    // GAP (documented, not fixed here): there is no hash chain,
    // checksum or signature anywhere in audit.rs, and no `verify`
    // API. A tampered line is indistinguishable from a genuine one —
    // this test pins that current behaviour so the gap stays visible
    // until a real integrity mechanism lands.
    let dir = tempfile::tempdir().unwrap();
    let log = dir.path().join("kalaboot-audit.log");
    append_event(
        &log,
        &AuditEvent::new(AuditKind::WriteCompleted, "win11.iso"),
    )
    .unwrap();

    let original = std::fs::read_to_string(&log).unwrap();
    let tampered = original.replace("write_completed", "write_started");
    std::fs::write(&log, &tampered).unwrap();

    let read_back = std::fs::read_to_string(&log).unwrap();
    assert!(
        read_back.contains("write_started") && !read_back.contains("write_completed"),
        "tampered line reads back as if genuine — no integrity check exists"
    );
    // Append-only is a file-open mode (`OpenOptions::append`), not a
    // guarantee: nothing stops a reader from rewriting the file.
}

#[test]
fn audit_logger_handle_and_log_path() {
    // The GUI is supposed to own one AuditLogger for the session, with
    // the log next to the settings file.
    let dir = tempfile::tempdir().unwrap();
    let settings = dir.path().join("KalaBoot").join("kalaboot.ini");
    assert_eq!(
        audit_log_path(&settings),
        dir.path().join("KalaBoot").join("kalaboot-audit.log")
    );

    let logger = AuditLogger::new(&audit_log_path(&settings));
    logger.log(AuditKind::AppStart, "v1.0.0");
    logger.log(AuditKind::SafetyBlocked, "system disk");
    // The parent dir does not exist yet and nothing created the file:
    // log() swallows the error instead of panicking — but equally
    // nothing tells the caller the events were lost.
    assert!(
        !logger.path().exists(),
        "logger does not create parent dirs; events to a missing dir are silently dropped"
    );

    let live = AuditLogger::new(&dir.path().join("kalaboot-audit.log"));
    live.log(AuditKind::IsoVerified, "win11.iso");
    let text = std::fs::read_to_string(live.path()).unwrap();
    assert_eq!(text.lines().count(), 1);
    assert!(text.contains("iso_verified"));

    // A directory as log path: log() must swallow the error, never panic.
    let bad = AuditLogger::new(dir.path());
    bad.log(AuditKind::WriteFailed, "disk gone");
}
