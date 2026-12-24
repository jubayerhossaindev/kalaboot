//! Disk Clone planning tests (60-agent run 2, Group 6, Agent 8).
//!
//! Planning/validation layer only — no real disk is ever touched.
//! All disks point at temp files via the absolute-path test hook in
//! `kalaboot_core::disk` (a `Disk` whose name is an absolute path), and
//! sizes come from the temp files' metadata. No `write_dd` call happens
//! here; the plan is validated, never executed.

use kalaboot_core::clone::{check_fit, CloneMethod, ClonePlan};
use kalaboot_core::{is_safe_target, Disk, KalabootError};
use std::fs::File;
use std::io::Write;
use std::path::Path;

/// Build a temp-file-backed `Disk`: the file is created with `size`
/// bytes, the disk name is its absolute path (test hook), and
/// `size_bytes` is read back from the file metadata.
fn temp_disk(dir: &Path, name: &str, size: u64, removable: bool, is_system: bool) -> Disk {
    let path = dir.join(name);
    let f = File::create(&path).unwrap();
    f.set_len(size).unwrap();
    drop(f);
    let size_bytes = std::fs::metadata(&path).unwrap().len();
    Disk {
        index: 99,
        name: path.to_string_lossy().into_owned(),
        size_bytes,
        serial: "TEST".to_string(),
        removable,
        is_system,
        drive_letter: None,
        bus_type: "USB".to_string(),
    }
}

fn write_bytes_no_truncate(dir: &Path, name: &str, data: &[u8]) {
    use std::fs::OpenOptions;
    let mut f = OpenOptions::new().write(true).open(dir.join(name)).unwrap();
    f.write_all(data).unwrap();
}

#[test]
fn valid_plan_from_temp_files() {
    let dir = tempfile::tempdir().unwrap();
    // Source: 1 MiB temp file; target: a larger empty temp file.
    let source = temp_disk(dir.path(), "source.img", 1024 * 1024, true, false);
    // Prove the source file really holds data (marker byte, no truncate).
    write_bytes_no_truncate(dir.path(), "source.img", &[0xA5u8; 4096]);
    let target = temp_disk(dir.path(), "target.img", 2 * 1024 * 1024, true, false);

    let plan = ClonePlan::new(source, target).unwrap();
    assert!(plan.fits());
    assert_eq!(plan.bytes_to_copy(), 1024 * 1024);
    assert_eq!(plan.target_slack_bytes(), 1024 * 1024);
    assert_eq!(plan.method, CloneMethod::RawDd);
    assert!(plan.verify_after);
    assert!(plan.validate().is_ok());
    assert!(plan.summary().contains("Clone"));
}

#[test]
fn size_mismatch_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let source = temp_disk(dir.path(), "source.img", 4 * 1024 * 1024, true, false);
    let target = temp_disk(dir.path(), "target.img", 1024 * 1024, true, false);
    assert!(!check_fit(source.size_bytes, target.size_bytes));
    let err = ClonePlan::new(source, target).unwrap_err();
    assert!(
        matches!(err, KalabootError::NotSupported(_)),
        "expected NotSupported, got {err:?}"
    );
}

#[test]
fn same_disk_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let source = temp_disk(dir.path(), "source.img", 1024 * 1024, true, false);
    // Same file/path as target: cloning a disk onto itself.
    let target = source.clone();
    let err = ClonePlan::new(source, target).unwrap_err();
    assert!(
        matches!(err, KalabootError::UnsafeTarget(_)),
        "expected UnsafeTarget, got {err:?}"
    );
}

#[test]
fn system_disk_target_rejected_via_existing_guard() {
    let dir = tempfile::tempdir().unwrap();
    let source = temp_disk(dir.path(), "source.img", 1024 * 1024, true, false);
    let target = temp_disk(dir.path(), "target.img", 2 * 1024 * 1024, true, true);
    // The existing guard is the authority here: it must say unsafe.
    assert!(!is_safe_target(&target));
    let err = ClonePlan::new(source, target).unwrap_err();
    assert!(
        matches!(err, KalabootError::UnsafeTarget(_)),
        "expected UnsafeTarget, got {err:?}"
    );
}

#[test]
fn non_removable_target_rejected_via_existing_guard() {
    let dir = tempfile::tempdir().unwrap();
    let source = temp_disk(dir.path(), "source.img", 1024 * 1024, true, false);
    let target = temp_disk(dir.path(), "target.img", 2 * 1024 * 1024, false, false);
    assert!(!is_safe_target(&target));
    let err = ClonePlan::new(source, target).unwrap_err();
    assert!(matches!(err, KalabootError::UnsafeTarget(_)));
}

#[test]
fn equal_size_clone_fits_exactly() {
    let dir = tempfile::tempdir().unwrap();
    let source = temp_disk(dir.path(), "source.img", 1024 * 1024, true, false);
    let target = temp_disk(dir.path(), "target.img", 1024 * 1024, true, false);
    let plan = ClonePlan::new(source, target).unwrap();
    assert!(plan.fits());
    assert_eq!(plan.target_slack_bytes(), 0);
}

#[test]
fn cloning_from_system_disk_is_allowed_read_only_source() {
    // The source may be the system disk (reads only); only the *target*
    // is gated by is_safe_target. This documents the intended asymmetry.
    let dir = tempfile::tempdir().unwrap();
    let source = temp_disk(dir.path(), "source.img", 1024 * 1024, true, true);
    let target = temp_disk(dir.path(), "target.img", 2 * 1024 * 1024, true, false);
    assert!(ClonePlan::new(source, target).is_ok());
}
