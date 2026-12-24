//! Shared fuzz harnesses for KalaBoot core.
//!
//! Each harness takes arbitrary bytes and feeds them to a parser or
//! writer. The property under test is simple on purpose:
//! **arbitrary input must never panic, hang, or corrupt memory** —
//! it may only produce an `Err` or a self-consistent output.
//!
//! Safety: everything runs on temp files only. No real disk is ever
//! touched — the writers here take a temp-file path, never a
//! `\\.\PhysicalDriveN` / `/dev/*` path.
//!
//! The same functions back two runners:
//! - `fuzz_targets/*.rs` — real libFuzzer targets under `cargo fuzz`
//!   (nightly, `libfuzzer` feature).
//! - `src/bin/fuzz_runner.rs` — a stable-Rust corpus runner
//!   (`cargo run --bin fuzz-runner -- corpus/`) that feeds every file
//!   in a directory through the harnesses, so the harness logic is
//!   exercised even without nightly.

use kalaboot_core::format::crc32;
use kalaboot_core::{analyse_iso, format_fat32, write_gpt, write_mbr, GptPartitionKind};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;

const SECTOR_SIZE: u64 = 512;
/// Largest image the GPT/FAT32 harness builds (64 MiB, sparse).
const MAX_IMAGE_BYTES: u64 = 64 * 1024 * 1024;

/// Feed arbitrary bytes to the ISO 9660 parser (`analyse_iso`).
///
/// Any `Err` is fine (empty / truncated / corrupt input is expected);
/// a successful parse must be self-consistent: the SHA-256 is 64 hex
/// characters and the size matches the input length.
pub fn fuzz_iso(data: &[u8]) {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("fuzz.iso");
    std::fs::write(&path, data).expect("write fuzz input");
    if let Ok(info) = analyse_iso(&path) {
        assert_eq!(info.size_bytes, data.len() as u64, "size mismatch");
        assert_eq!(info.sha256.len(), 64, "sha256 is not 64 hex chars");
        assert!(
            info.sha256.chars().all(|c| c.is_ascii_hexdigit()),
            "sha256 is not hex"
        );
    }
}

/// Feed arbitrary bytes to the GPT / MBR / FAT32 writers.
///
/// The first 8 bytes (little-endian) pick an image size, clamped to
/// 0..=64 MiB; the input bytes become the image's initial content.
/// Each writer either fails cleanly or produces a self-consistent
/// image (signatures and GPT CRCs verified below) — never a panic.
pub fn fuzz_gpt_fat32(data: &[u8]) {
    let mut size_bytes = [0u8; 8];
    let n = data.len().min(8);
    size_bytes[..n].copy_from_slice(&data[..n]);
    let size = (u64::from_le_bytes(size_bytes) % (MAX_IMAGE_BYTES + 1)) & !(SECTOR_SIZE - 1);

    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("fuzz.img");
    {
        let mut f = File::create(&path).expect("create fuzz image");
        f.set_len(size).expect("size fuzz image");
        // Arbitrary initial content (first 1 MiB at most, to stay fast).
        let prefix = data.len().min(1024 * 1024).min(size as usize);
        if prefix > 0 {
            f.write_all(&data[..prefix]).expect("fill fuzz image");
        }
    }

    if write_mbr(&path, 0x0C, true).is_ok() {
        let sector = read_sector(&path, 0);
        assert_eq!(&sector[510..512], &[0x55, 0xAA], "MBR signature");
        assert_eq!(sector[450], 0x0C, "MBR partition type");
    }

    if write_gpt(&path, GptPartitionKind::BasicData).is_ok() {
        check_gpt_self_consistent(&path);
    }

    if format_fat32(&path, "FUZZ").is_ok() {
        let boot = read_sector(&path, 0);
        assert_eq!(&boot[0..3], &[0xEB, 0x58, 0x90], "FAT32 jump");
        assert_eq!(&boot[82..90], b"FAT32   ", "FAT32 signature");
        assert_eq!(&boot[510..512], &[0x55, 0xAA], "FAT32 boot signature");
    }
}

/// Verify a GPT image written by [`write_gpt`]: protective MBR,
/// primary header CRC, partition-entries CRC, backup header CRC.
/// A mismatch panics — that is a real bug, and the fuzzer reports it
/// as a crash.
fn check_gpt_self_consistent(path: &Path) {
    let total_sectors = File::open(path)
        .expect("open")
        .metadata()
        .expect("meta")
        .len()
        / 512;
    let pmbr = read_sector(path, 0);
    assert_eq!(pmbr[450], 0xEE, "protective MBR type");
    let primary = read_sector(path, 1);
    assert_eq!(&primary[0..8], b"EFI PART", "GPT signature");
    let stored = u32::from_le_bytes(primary[16..20].try_into().unwrap());
    let mut zeroed = primary.clone();
    zeroed[16..20].copy_from_slice(&0u32.to_le_bytes());
    assert_eq!(crc32(&zeroed[..92]), stored, "primary header CRC");
    let entries_crc = u32::from_le_bytes(primary[96..100].try_into().unwrap());
    let mut entries = Vec::new();
    for s in 2..34 {
        entries.extend_from_slice(&read_sector(path, s));
    }
    assert_eq!(crc32(&entries), entries_crc, "entries CRC");
    let backup = read_sector(path, total_sectors - 1);
    assert_eq!(&backup[0..8], b"EFI PART", "backup GPT signature");
    let backup_crc = u32::from_le_bytes(backup[16..20].try_into().unwrap());
    let mut backup_zeroed = backup.clone();
    backup_zeroed[16..20].copy_from_slice(&0u32.to_le_bytes());
    assert_eq!(crc32(&backup_zeroed[..92]), backup_crc, "backup header CRC");
}

fn read_sector(path: &Path, sector: u64) -> Vec<u8> {
    let mut f = File::open(path).expect("open sector");
    f.seek(SeekFrom::Start(sector * SECTOR_SIZE))
        .expect("seek sector");
    let mut buf = vec![0u8; SECTOR_SIZE as usize];
    f.read_exact(&mut buf).expect("read sector");
    buf
}
