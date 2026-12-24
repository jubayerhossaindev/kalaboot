//! Integration tests for the diagnostics bundle collector
//! (`kalaboot-core/src/diagnostics.rs`).

use kalaboot_core::diagnostics::{
    log_tail, redact_disk, redact_text, DiagnosticsBundle, OsInfo, RedactedDisk, REDACTED, VERSION,
};
use kalaboot_core::disk::Disk;

fn sample_disk() -> Disk {
    Disk {
        index: 1,
        name: "/dev/sdb".to_string(),
        size_bytes: 16_000_000_000,
        serial: "WD-WX12AB34CD56".to_string(),
        removable: true,
        is_system: false,
        drive_letter: None,
        bus_type: "USB".to_string(),
    }
}

/// (1) Redaction: no serial number survives in any form.
#[test]
fn redaction_removes_serials() {
    for raw in [
        "serial=WD-WX12AB34CD56",
        "Serial: WD-WX12AB34CD56",
        "SerialNumber=WD-WX12AB34CD56",
        "sn=WD-WX12AB34CD56",
        "disk serial_no: WD-WX12AB34CD56, size 16GB",
    ] {
        let out = redact_text(raw);
        assert!(
            !out.contains("WD-WX12AB34CD56"),
            "serial leaked in {raw:?} -> {out:?}"
        );
        assert!(out.contains(REDACTED), "no redaction marker in {out:?}");
    }
}

/// (2) Redaction: full paths containing a username are masked, and the
/// redacted disk drops the serial field entirely.
#[test]
fn redaction_removes_username_paths_and_disk_serial() {
    let out = redact_text("iso: /home/jubayer/Downloads/win11.iso");
    assert!(!out.contains("jubayer"), "username leaked: {out:?}");
    assert!(out.contains("/home/[REDACTED]/Downloads/win11.iso"));

    let win = redact_text(r"iso: C:\Users\Jubayer\Downloads\win11.iso");
    assert!(!win.contains("Jubayer"), "username leaked: {win:?}");

    let redacted: RedactedDisk = redact_disk(&sample_disk());
    assert_eq!(redacted.name, "sdb");
    assert_eq!(redacted.size_bytes, 16_000_000_000);
    assert!(redacted.removable);
    // RedactedDisk has no serial field by construction; the Debug form
    // must not contain the original serial either.
    let debug = format!("{redacted:?}");
    assert!(!debug.contains("WD-WX12AB34CD56"));
}

/// (3) Bundle structure: version, OS info, log tail and disk list are
/// all present and well-formed; the log tail keeps only the last N lines.
#[test]
fn bundle_structure() {
    let lines: Vec<String> = (0..10).map(|i| format!("log line {i}")).collect();
    let bundle = DiagnosticsBundle {
        version: VERSION.to_string(),
        os: OsInfo::collect(),
        log_tail: log_tail(&lines, 3),
        disks: vec![redact_disk(&sample_disk())],
    };
    assert_eq!(bundle.version, VERSION);
    assert!(!bundle.os.os.is_empty());
    assert!(!bundle.os.arch.is_empty());
    assert_eq!(
        bundle.log_tail,
        vec!["log line 7", "log line 8", "log line 9"]
    );
    assert_eq!(bundle.disks.len(), 1);
    assert_eq!(bundle.disks[0].name, "sdb");

    let text = bundle.to_text();
    assert!(text.contains("KalaBoot diagnostics bundle"));
    assert!(text.contains(VERSION));
    assert!(text.contains("log line 9"));
    assert!(!text.contains("WD-WX12AB34CD56"));
}

/// (4) Version is present and matches the crate version.
#[test]
fn version_present() {
    assert!(!VERSION.is_empty(), "VERSION must not be empty");
    assert_eq!(VERSION, "0.1.0");
    let bundle = DiagnosticsBundle::collect(&[], false);
    assert_eq!(bundle.version, VERSION);
    assert!(bundle.to_text().contains(&format!("Version: {VERSION}")));
}

/// (5) Empty log handling: an empty session log yields an empty tail —
/// no error, no placeholder line — and the bundle still renders.
#[test]
fn empty_log_handling() {
    assert!(log_tail(&[], 200).is_empty());
    let bundle = DiagnosticsBundle::collect(&[], false);
    assert!(bundle.log_tail.is_empty());
    let text = bundle.to_text();
    assert!(text.contains("Log tail (0 lines):"));
    assert!(text.contains("KalaBoot diagnostics bundle"));
}

/// (6) Redaction applies inside the log tail too.
#[test]
fn log_tail_is_redacted() {
    let lines = vec![
        "starting write to /dev/sdb".to_string(),
        "disk serial=WD-WX12AB34CD56 detected".to_string(),
        "iso: /home/jubayer/win11.iso".to_string(),
    ];
    let tail = log_tail(&lines, 10);
    let joined = tail.join("\n");
    assert!(!joined.contains("WD-WX12AB34CD56"));
    assert!(!joined.contains("jubayer"));
    assert_eq!(tail.len(), 3);
}
