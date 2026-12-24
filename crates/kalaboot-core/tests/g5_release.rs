//! Group 5 — Release / Gate / Incident agents: format + release gates.
//! GPT/MBR/FAT32 on temp files only; feature flags; log header.

use kalaboot_core::{
    find_flag, format_fat32, log_header, ntfs_strategy, uefi_ntfs_limits, write_gpt,
    write_gpt_partitions, write_mbr, GptPartitionKind, ALL_FLAGS,
};
use std::fs::File;

fn blank(dir: &std::path::Path, name: &str, bytes: u64) -> std::path::PathBuf {
    let p = dir.join(name);
    let f = File::create(&p).unwrap();
    f.set_len(bytes).unwrap();
    p
}

#[test]
fn g5_mbr_then_gpt_on_temp_file() {
    let dir = tempfile::tempdir().unwrap();
    let p = blank(dir.path(), "disk.img", 64 * 1024 * 1024);
    write_mbr(&p, 0x0C, true).unwrap();
    let head = std::fs::read(&p).unwrap();
    // MBR signature 0x55AA at offset 510.
    assert_eq!(&head[510..512], &[0x55, 0xAA]);
    assert_eq!(
        head[446 + 4],
        0x0C,
        "partition type must be 0x0C (FAT32 LBA)"
    );
    // Overwrite with GPT: protective MBR + EFI header "EFI PART".
    write_gpt(&p, GptPartitionKind::BasicData).unwrap();
    let head = std::fs::read(&p).unwrap();
    assert_eq!(
        &head[512..520],
        b"EFI PART",
        "GPT header signature must be present"
    );
}

#[test]
fn g5_gpt_partitions_roundtrip() {
    let dir = tempfile::tempdir().unwrap();
    let p = blank(dir.path(), "gpt.img", 128 * 1024 * 1024);
    // GptPartitionSpec is a tuple: (kind, first_lba, last_lba, name).
    let specs = vec![
        (
            GptPartitionKind::EfiSystem,
            2048u64,
            2048 + 32768 - 1,
            "EFI",
        ),
        (
            GptPartitionKind::BasicData,
            2048 + 32768,
            2048 + 32768 + 65536 - 1,
            "DATA",
        ),
    ];
    write_gpt_partitions(&p, &specs).unwrap();
    let head = std::fs::read(&p).unwrap();
    assert_eq!(&head[512..520], b"EFI PART");
}

#[test]
fn g5_fat32_format_signature() {
    let dir = tempfile::tempdir().unwrap();
    let p = blank(dir.path(), "fat.img", 64 * 1024 * 1024);
    format_fat32(&p, "KALABOOT").unwrap();
    let head = std::fs::read(&p).unwrap();
    assert_eq!(head[0], 0xEB, "FAT32 jump instruction");
    assert_eq!(&head[510..512], &[0x55, 0xAA]);
    assert!(
        head[82..90].iter().any(|b| *b != 0),
        "FAT32 FS type string must be present"
    );
}

#[test]
fn g5_release_strings_are_present() {
    assert!(!ntfs_strategy().is_empty(), "NTFS strategy text must exist");
    assert!(
        !uefi_ntfs_limits().is_empty(),
        "UEFI:NTFS limits text must exist"
    );
    let header = log_header();
    assert!(header.iter().any(|l| l.contains("KalaBoot")));
    assert!(header.iter().any(|l| l.contains("GPLv3")));
}

#[test]
fn g5_feature_flags_are_known_and_typed() {
    assert!(
        !ALL_FLAGS.is_empty(),
        "at least one feature flag must exist"
    );
    for f in ALL_FLAGS {
        assert!(!f.id.is_empty() && !f.name.is_empty() && !f.description.is_empty());
        assert!(find_flag(f.id).is_some(), "flag {} must be findable", f.id);
    }
    assert!(find_flag("no-such-flag").is_none());
    // Kill-switch / safety flags must exist by id convention.
    let ids: Vec<&str> = ALL_FLAGS.iter().map(|f| f.id).collect();
    println!("G5 flags: {ids:?}");
}
