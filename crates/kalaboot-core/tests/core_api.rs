//! Integration tests for the public kalaboot-core API.
//! Temp files only — no real disks are ever touched.

use kalaboot_core::{
    analyse_iso, format_fat32, is_safe_target, ntfs_strategy, sha256_file, verify_after_write,
    write_dd, write_gpt, write_mbr, Disk, GptPartitionKind,
};
use std::fs::File;
use std::io::Write;
use std::sync::atomic::AtomicBool;

fn test_disk(path: &std::path::Path) -> Disk {
    Disk {
        index: 99,
        name: path.to_string_lossy().into_owned(),
        size_bytes: 0,
        serial: "INTEGRATION".to_string(),
        removable: true,
        is_system: false,
        drive_letter: None,
        bus_type: "USB".to_string(),
    }
}

fn make_file(dir: &std::path::Path, name: &str, bytes: u64, fill: u8) -> std::path::PathBuf {
    let path = dir.join(name);
    let f = File::create(&path).unwrap();
    f.set_len(bytes).unwrap();
    drop(f);
    // Fill deterministically so hashes are stable.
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
fn public_api_write_verify_roundtrip() {
    let dir = tempfile::tempdir().unwrap();
    let src = make_file(dir.path(), "src.img", 2 * 1024 * 1024 + 7, 0xA5);
    let target = make_file(dir.path(), "target.img", 4 * 1024 * 1024, 0x00);
    let disk = test_disk(&target);
    assert!(is_safe_target(&disk));
    let cancel = AtomicBool::new(false);
    let mut last_percent = 0f32;
    write_dd(&src, &disk, &mut |p| last_percent = p.percent, &cancel).unwrap();
    assert!((last_percent - 100.0).abs() < f32::EPSILON);
    assert!(verify_after_write(&src, &disk).unwrap());
}

#[test]
fn public_api_format_writers_produce_parseable_images() {
    let dir = tempfile::tempdir().unwrap();
    let mbr = make_file(dir.path(), "mbr.img", 64 * 1024 * 1024, 0x00);
    write_mbr(&mbr, 0x0C, true).unwrap();
    let gpt = make_file(dir.path(), "gpt.img", 64 * 1024 * 1024, 0x00);
    write_gpt(&gpt, GptPartitionKind::EfiSystem).unwrap();
    let fat = make_file(dir.path(), "fat32.img", 64 * 1024 * 1024, 0x00);
    format_fat32(&fat, "KALABOOT").unwrap();
    // The FAT32 image is still a file the hasher can read.
    assert_eq!(sha256_file(&fat, &mut |_, _| {}).unwrap().len(), 64);
    assert!(ntfs_strategy().contains("FormatEx"));
}

#[test]
fn public_api_rejects_non_iso() {
    let dir = tempfile::tempdir().unwrap();
    let path = make_file(dir.path(), "junk.bin", 128 * 1024, 0x00);
    assert!(analyse_iso(&path).is_err());
}
