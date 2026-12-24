//! Group 5 — QA/Test agent: safety-gate + write/verify integration tests.
//! Temp files only — no real disk is ever touched (disk-name test hook).

use kalaboot_core::{is_safe_target, sha256_file, verify_after_write, write_dd, Disk};
use std::fs::File;
use std::io::Write;
use std::sync::atomic::AtomicBool;

fn disk(path: &std::path::Path, removable: bool, is_system: bool) -> Disk {
    Disk {
        index: 99,
        name: path.to_string_lossy().into_owned(),
        size_bytes: 0,
        serial: "G5-QA".to_string(),
        removable,
        is_system,
        drive_letter: None,
        bus_type: "USB".to_string(),
    }
}

fn make_file(dir: &std::path::Path, name: &str, bytes: u64, fill: u8) -> std::path::PathBuf {
    let path = dir.join(name);
    let mut f = File::create(&path).unwrap();
    let chunk = vec![fill; 64 * 1024];
    let mut left = bytes;
    while left > 0 {
        let n = left.min(chunk.len() as u64) as usize;
        f.write_all(&chunk[..n]).unwrap();
        left -= n as u64;
    }
    path
}

#[test]
fn g5_safety_gate_matrix() {
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("t.img");
    // Only removable + non-system is safe.
    assert!(is_safe_target(&disk(&p, true, false)));
    assert!(!is_safe_target(&disk(&p, false, false))); // fixed disk
    assert!(!is_safe_target(&disk(&p, true, true))); // system disk
    assert!(!is_safe_target(&disk(&p, false, true))); // both bad
}

#[test]
fn g5_write_dd_refuses_unsafe_targets() {
    let dir = tempfile::tempdir().unwrap();
    let src = make_file(dir.path(), "src.img", 128 * 1024, 0xA5);
    let tgt = make_file(dir.path(), "tgt.img", 256 * 1024, 0x00);
    let cancel = AtomicBool::new(false);
    for (removable, is_system) in [(false, false), (true, true), (false, true)] {
        let d = disk(&tgt, removable, is_system);
        let r = write_dd(&src, &d, &mut |_| {}, &cancel);
        assert!(
            r.is_err(),
            "write_dd must refuse removable={removable} system={is_system}"
        );
    }
    // Target file must be untouched after the refusals.
    assert_eq!(std::fs::read(&tgt).unwrap()[0], 0x00);
}

#[test]
fn g5_write_verify_roundtrip_on_temp_files() {
    let dir = tempfile::tempdir().unwrap();
    let src = make_file(dir.path(), "src.img", 2 * 1024 * 1024 + 7, 0xA5);
    let tgt = make_file(dir.path(), "tgt.img", 4 * 1024 * 1024, 0x00);
    let d = disk(&tgt, true, false);
    let cancel = AtomicBool::new(false);
    let mut seen = 0f32;
    write_dd(&src, &d, &mut |p| seen = p.percent, &cancel).unwrap();
    assert!(
        (seen - 100.0).abs() < 0.01,
        "final progress must reach 100%, got {seen}"
    );
    assert!(verify_after_write(&src, &d).unwrap());
    // Tamper one byte -> verify must fail.
    {
        let mut f = File::options().write(true).open(&tgt).unwrap();
        use std::io::Seek;
        f.seek(std::io::SeekFrom::Start(0)).unwrap();
        f.write_all(&[0x5A]).unwrap();
    }
    assert!(!verify_after_write(&src, &d).unwrap());
}

#[test]
fn g5_cancel_stops_write_dd() {
    let dir = tempfile::tempdir().unwrap();
    let src = make_file(dir.path(), "src.img", 8 * 1024 * 1024, 0xA5);
    let tgt = make_file(dir.path(), "tgt.img", 16 * 1024 * 1024, 0x00);
    let d = disk(&tgt, true, false);
    let cancel = AtomicBool::new(true); // already cancelled
    let r = write_dd(&src, &d, &mut |_| {}, &cancel);
    assert!(r.is_err(), "pre-cancelled write must fail, got {r:?}");
}

#[test]
fn g5_sha256_is_stable_and_known() {
    let dir = tempfile::tempdir().unwrap();
    let f = make_file(dir.path(), "abc.bin", 3, 0);
    std::fs::write(&f, b"abc").unwrap();
    let h = sha256_file(&f, &mut |_, _| {}).unwrap();
    assert_eq!(
        h,
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(h.len(), 64);
}
