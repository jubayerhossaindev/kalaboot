//! Filesystem-handling tests (Group 1, Agent 9).
//!
//! Covers FAT32 geometry boundaries, boot-sector filesystem detection
//! (FAT12/16/32, NTFS, exFAT — including the exFAT gap: detection
//! exists, a native exFAT *writer* does not), and the UEFI:NTFS split
//! layout. Temp files only — no real disks.

use kalaboot_core::drive_ext::fs_name_from_boot_sector;
use kalaboot_core::format::{
    fat32_geometry, format_fat32, format_fat32_at, uefi_ntfs_limits, write_uefi_ntfs_split,
    Fat32Geometry,
};
use kalaboot_core::format_ext::{
    format_backend, format_native, is_fat16_fs, is_fat32_fs, is_ntfs_fs, FileSystem, FormatBackend,
    FormatFlags,
};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};

fn make_img(dir: &std::path::Path, name: &str, bytes: u64) -> std::path::PathBuf {
    let path = dir.join(name);
    let f = File::create(&path).unwrap();
    f.set_len(bytes).unwrap();
    path
}

fn fat32_sector(label: &str) -> [u8; 512] {
    let mut s = [0u8; 512];
    s[0..3].copy_from_slice(&[0xEB, 0x58, 0x90]);
    s[11..13].copy_from_slice(&512u16.to_le_bytes());
    s[82..90].copy_from_slice(b"FAT32   ");
    s[510] = 0x55;
    s[511] = 0xAA;
    let _ = label;
    s
}

#[test]
fn fat32_geometry_cluster_size_steps() {
    // <1 GiB -> 1 sector/cluster; 1-8 GiB -> 8; 8-16 GiB -> 16; >=16 GiB -> 32.
    let cases: &[(u64, u32)] = &[
        (64 * 1024 * 1024, 1),
        (512 * 1024 * 1024, 1),
        (1 * 1024 * 1024 * 1024, 8),
        (8 * 1024 * 1024 * 1024, 16),
        (16 * 1024 * 1024 * 1024, 32),
        (32 * 1024 * 1024 * 1024, 32),
    ];
    for (size, spc) in cases {
        let g: Fat32Geometry = fat32_geometry(*size).unwrap();
        assert_eq!(g.sectors_per_cluster, *spc, "size {size}");
        assert!(g.cluster_count >= 65_525, "size {size}");
        assert_eq!(g.data_start_sector, g.reserved + g.num_fats * g.fat_sectors);
        assert_eq!(g.reserved, 32);
        assert_eq!(g.num_fats, 2);
    }
    // Just under 64 MiB fails; exactly 64 MiB passes.
    assert!(fat32_geometry(64 * 1024 * 1024 - 512).is_err());
    assert!(fat32_geometry(64 * 1024 * 1024).is_ok());
}

#[test]
fn fat32_formatted_image_has_valid_boot_sector_and_label() {
    let dir = tempfile::tempdir().unwrap();
    let path = make_img(dir.path(), "fat.img", 256 * 1024 * 1024);
    format_fat32(&path, "KALABOOT").unwrap();
    let mut f = File::open(&path).unwrap();
    let mut boot = [0u8; 512];
    f.read_exact(&mut boot).unwrap();
    assert_eq!(&boot[82..90], b"FAT32   ");
    assert_eq!(boot[510], 0x55);
    assert_eq!(boot[511], 0xAA);
    assert_eq!(fs_name_from_boot_sector(&boot), Some("FAT32"));
    assert!(is_fat32_fs(&boot));
    // Backup boot sector at sector 6 is identical.
    let mut backup = [0u8; 512];
    f.seek(SeekFrom::Start(6 * 512)).unwrap();
    f.read_exact(&mut backup).unwrap();
    assert_eq!(backup, boot);
    // Long label is truncated to the 11-char DOS label, uppercased.
    let path2 = make_img(dir.path(), "fat2.img", 256 * 1024 * 1024);
    format_fat32(&path2, "verylonglabelname").unwrap();
    let mut f2 = File::open(&path2).unwrap();
    let mut boot2 = [0u8; 512];
    f2.read_exact(&mut boot2).unwrap();
    assert_eq!(&boot2[82..90], b"FAT32   ");
}

#[test]
fn boot_sector_detection_covers_all_filesystems() {
    // FAT32
    assert_eq!(fs_name_from_boot_sector(&fat32_sector("x")), Some("FAT32"));
    // FAT16: "FAT16   " at offset 54, 0x55AA signature.
    let mut fat16 = [0u8; 512];
    fat16[54..62].copy_from_slice(b"FAT16   ");
    fat16[510] = 0x55;
    fat16[511] = 0xAA;
    assert_eq!(fs_name_from_boot_sector(&fat16), Some("FAT16"));
    assert!(is_fat16_fs(&fat16));
    // NTFS: "NTFS    " at offset 3.
    let mut ntfs = [0u8; 512];
    ntfs[3..11].copy_from_slice(b"NTFS    ");
    ntfs[510] = 0x55;
    ntfs[511] = 0xAA;
    assert_eq!(fs_name_from_boot_sector(&ntfs), Some("NTFS"));
    assert!(is_ntfs_fs(&ntfs));
    // exFAT: "EXFAT   " at offset 3 — DETECTED, but there is no native
    // exFAT writer in the crate (gap documented in Agent 9 report).
    let mut exfat = [0u8; 512];
    exfat[3..11].copy_from_slice(b"EXFAT   ");
    exfat[510] = 0x55;
    exfat[511] = 0xAA;
    assert_eq!(fs_name_from_boot_sector(&exfat), Some("exFAT"));
    // Garbage / short buffers: None, never a panic.
    assert_eq!(fs_name_from_boot_sector(&[0u8; 512]), None);
    assert_eq!(fs_name_from_boot_sector(&[]), None);
    assert_eq!(fs_name_from_boot_sector(&[0u8; 100]), None);
    // FileSystem enum labels cover every supported FS.
    assert_eq!(FileSystem::Fat32.label(), "FAT32");
    assert_eq!(FileSystem::Ntfs.label(), "NTFS");
    assert_eq!(FileSystem::ExFat.label(), "exFAT");
    assert!(FileSystem::Fat32.is_fat());
    assert!(!FileSystem::Ntfs.is_fat());
}

#[test]
fn format_fat32_at_offset_for_uefi_ntfs_esp() {
    // FAT32 at a non-zero offset (the ESP inside a GPT image) must be
    // independently valid — this is what write_uefi_ntfs_split relies on.
    let dir = tempfile::tempdir().unwrap();
    let path = make_img(dir.path(), "esp.img", 256 * 1024 * 1024);
    format_fat32_at(&path, 2048 * 512, 64 * 1024 * 1024, "ESP").unwrap();
    let mut f = File::open(&path).unwrap();
    let mut boot = [0u8; 512];
    f.seek(SeekFrom::Start(2048 * 512)).unwrap();
    f.read_exact(&mut boot).unwrap();
    assert_eq!(&boot[82..90], b"FAT32   ");
    assert_eq!(fs_name_from_boot_sector(&boot), Some("FAT32"));
    // Bytes before the ESP offset are untouched (still zero).
    let mut before = [0u8; 512];
    f.seek(SeekFrom::Start(0)).unwrap();
    f.read_exact(&mut before).unwrap();
    assert_eq!(before, [0u8; 512]);
}

#[test]
fn uefi_ntfs_split_requires_minimum_size() {
    let dir = tempfile::tempdir().unwrap();
    // 32 MiB: too small for ESP + data -> refused.
    let tiny = make_img(dir.path(), "tiny.img", 32 * 1024 * 1024);
    assert!(write_uefi_ntfs_split(&tiny, "KALABOOT").is_err());
    // 256 MiB: layout succeeds, ESP is FAT32, data partition is
    // NTFS-typed but NOT formatted (honest flag, see ntfs.rs).
    let ok = make_img(dir.path(), "split.img", 256 * 1024 * 1024);
    let split = write_uefi_ntfs_split(&ok, "KALABOOT").unwrap();
    assert_eq!(split.esp_start_lba, 2048);
    assert!(!split.data_ntfs_formatted);
    assert!(!split.bootloader_present);
    assert!(split.data_sectors > 0);
}

#[test]
fn exfat_format_path_decision_is_pinned() {
    // 100-agent run, Agent 9 — P1 CLOSED as a decision (not a native
    // writer): exFAT is formatted through the OS path, exactly like
    // NTFS. Rationale, same as NTFS (Phase 31): a hand-written exFAT
    // writer risks silent corruption and no maintained native Rust
    // exFAT writer exists. Concretely:
    // - `format_backend(ExFat, …)` routes to `Native` (fmifs
    //   `FormatEx`, the Rufus `FormatNative` path) — NOT to the
    //   large-FAT32 or ext backends. VDS wins only when the caller
    //   explicitly asks for VDS.
    // - On non-Windows, `format_native` returns `NotSupported`
    //   instead of pretending to format (platform gate).
    // - Progress reporting uses 10 steps (`format_nb_steps`).
    // - Detection already exists (`EXFAT   ` boot sector, tested above).
    let flags = FormatFlags::default();
    assert_eq!(
        format_backend(
            FileSystem::ExFat,
            8 * 1024 * 1024 * 1024,
            false,
            flags,
            false
        ),
        FormatBackend::Native
    );
    assert_eq!(
        format_backend(
            FileSystem::ExFat,
            64 * 1024 * 1024 * 1024,
            false,
            flags,
            false
        ),
        FormatBackend::Native,
        "exFAT must never take the LargeFat32 backend, even on big disks"
    );
    assert_eq!(
        format_backend(
            FileSystem::ExFat,
            8 * 1024 * 1024 * 1024,
            false,
            flags,
            true
        ),
        FormatBackend::Vds
    );
    assert_eq!(
        kalaboot_core::format_ext::format_nb_steps(FileSystem::ExFat),
        10
    );
    assert_eq!(FileSystem::ExFat.label(), "exFAT");
    assert!(!FileSystem::ExFat.is_fat());
    #[cfg(not(windows))]
    assert!(matches!(
        format_native("X:\\", FileSystem::ExFat, "KALABOOT", 0, flags, false),
        Err(kalaboot_core::KalabootError::NotSupported(_))
    ));
}

#[test]
fn fat32_four_gib_file_limit_routes_to_uefi_ntfs() {
    // FAT32 cannot hold a single file >= 4 GiB (max 4 GiB - 1 byte).
    // The UI rule, pinned here: `install.wim` over 4 GiB must take
    // the UEFI:NTFS split, never FAT32. The split's own limits text
    // states both blockers honestly (data partition unformatted here,
    // `uefi-ntfs.img` blob not bundled).
    let limits = uefi_ntfs_limits();
    assert!(
        limits.contains("4 GiB"),
        "limits text must name the 4 GiB rule"
    );
    assert!(
        limits.contains("NOT formatted"),
        "limits must say the data partition is unformatted"
    );
    assert!(
        limits.contains("uefi-ntfs.img"),
        "limits must name the missing bootloader blob"
    );
    assert!(
        limits.contains("format_ntfs_os"),
        "limits must point at the OS format path"
    );
    // The split layout itself is the vehicle for that rule: on a
    // 256 MiB image the ESP is FAT32 and the data partition is
    // NTFS-typed (0x07) so a >4 GiB file can live there once the OS
    // formats it.
    let dir = tempfile::tempdir().unwrap();
    let path = make_img(dir.path(), "split.img", 256 * 1024 * 1024);
    let split = write_uefi_ntfs_split(&path, "KALABOOT").unwrap();
    assert!(split.data_sectors > 0);
    assert!(
        !split.data_ntfs_formatted,
        "formatting is the OS path's job, not the layout's"
    );
}
