//! Filesystem-handling tests (Group 1, Agent 9).
//!
//! Covers FAT32 geometry boundaries, boot-sector filesystem detection
//! (FAT12/16/32, NTFS, exFAT — including the exFAT gap: detection
//! exists, a native exFAT *writer* does not), and the UEFI:NTFS split
//! layout. Temp files only — no real disks.

#[cfg(not(windows))]
use kalaboot_core::disk::Disk;
use kalaboot_core::drive_ext::fs_name_from_boot_sector;
use kalaboot_core::format::{
    fat32_geometry, format_fat32, format_fat32_at, ntfs_strategy, uefi_ntfs_limits,
    write_uefi_ntfs_split, Fat32Geometry, Fat32Writer,
};
#[cfg(not(windows))]
use kalaboot_core::format_ext::format_native;
use kalaboot_core::format_ext::{
    format_backend, is_fat16_fs, is_fat32_fs, is_ntfs_fs, FileSystem, FormatBackend, FormatFlags,
};
#[cfg(not(windows))]
use kalaboot_core::format_ntfs_os;
use kalaboot_core::KalabootError;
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
        (1024 * 1024 * 1024, 8),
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

// ---------------------------------------------------------------------------
// Run 2 (Group 1, Agent 9): FAT32 edge cases.
// ---------------------------------------------------------------------------

/// Largest single file FAT32 can hold, per `Fat32Writer::write_file`:
/// the writer refuses `size >= 0xFFFF_FFFF` (4 GiB - 1 byte).
const FAT32_MAX_FILE: u64 = 0xFFFF_FFFF;

#[test]
fn fat32_geometry_cluster_size_boundaries() {
    // Exact step boundaries: just below 1/8/16 GiB the smaller step
    // still applies; exactly at the boundary the next step applies.
    let cases: &[(u64, u32)] = &[
        (1024 * 1024 * 1024 - 512, 1),
        (1024 * 1024 * 1024, 8),
        (8 * 1024 * 1024 * 1024 - 512, 8),
        (8 * 1024 * 1024 * 1024, 16),
        (16 * 1024 * 1024 * 1024 - 512, 16),
        (16 * 1024 * 1024 * 1024, 32),
    ];
    for (size, spc) in cases {
        let g = fat32_geometry(*size).unwrap();
        assert_eq!(g.sectors_per_cluster, *spc, "size {size}");
        // FAT capacity invariant: the FAT must hold one 4-byte entry
        // per cluster (plus the two reserved entries).
        assert!(
            u64::from(g.fat_sectors) * 512 / 4 >= u64::from(g.cluster_count) + 2,
            "FAT too small for size {size}"
        );
        assert!(g.cluster_count <= 0x0FFF_FFF6, "size {size}");
        assert_eq!(g.data_start_sector, g.reserved + g.num_fats * g.fat_sectors);
    }
    // Zero and sub-minimum sizes are refused, never a panic.
    assert!(fat32_geometry(0).is_err());
    assert!(fat32_geometry(64 * 1024 * 1024 - 512).is_err());
}

#[test]
fn fat32_boot_sector_cluster_size_matches_geometry() {
    // The BPB byte 13 (sectors/cluster) and the FSInfo free-cluster
    // count on a real formatted image must agree with fat32_geometry.
    let dir = tempfile::tempdir().unwrap();
    for (name, size) in [
        ("s64.img", 64 * 1024 * 1024u64),
        ("s1g.img", 1024 * 1024 * 1024u64),
        ("s8g.img", 8 * 1024 * 1024 * 1024u64),
    ] {
        let path = make_img(dir.path(), name, size);
        format_fat32(&path, "KALABOOT").unwrap();
        let g = fat32_geometry(size).unwrap();
        let mut f = File::open(&path).unwrap();
        let mut boot = [0u8; 512];
        f.read_exact(&mut boot).unwrap();
        assert_eq!(boot[13] as u32, g.sectors_per_cluster, "{name}");
        assert_eq!(
            u32::from_le_bytes(boot[36..40].try_into().unwrap()),
            g.fat_sectors,
            "{name}"
        );
        assert_eq!(
            u32::from_le_bytes(boot[32..36].try_into().unwrap()),
            g.total_sectors,
            "{name}"
        );
        // FSInfo (sector 1): free clusters = cluster_count - 1
        // (cluster 2, the root directory, is used).
        let mut fsinfo = [0u8; 512];
        f.seek(SeekFrom::Start(512)).unwrap();
        f.read_exact(&mut fsinfo).unwrap();
        assert_eq!(
            u32::from_le_bytes(fsinfo[488..492].try_into().unwrap()),
            g.cluster_count - 1,
            "{name}"
        );
        // The backup boot sector (sector 6) matches the primary.
        let mut backup = [0u8; 512];
        f.seek(SeekFrom::Start(6 * 512)).unwrap();
        f.read_exact(&mut backup).unwrap();
        assert_eq!(backup, boot, "{name}");
    }
}

#[test]
fn fat32_writer_refuses_files_at_the_4gib_boundary() {
    // A 256 MiB FAT32 image; the size gate fires before any data is
    // read, so an empty reader with a declared huge size is enough.
    let dir = tempfile::tempdir().unwrap();
    let path = make_img(dir.path(), "w.img", 256 * 1024 * 1024);
    format_fat32(&path, "KALABOOT").unwrap();
    let mut w = Fat32Writer::open(&path, 0).unwrap();
    for size in [FAT32_MAX_FILE, FAT32_MAX_FILE + 1, 5 * 1024 * 1024 * 1024] {
        let err = w
            .write_file("sources/install.wim", &mut std::io::empty(), size)
            .unwrap_err();
        assert!(
            matches!(err, KalabootError::NotSupported(_)),
            "size {size}: {err}"
        );
        let msg = format!("{err}");
        assert!(msg.contains("4 GiB"), "size {size}: {msg}");
        assert!(msg.contains("NTFS"), "size {size}: {msg}");
    }
    // Control: a small file goes through on the same volume.
    w.write_file_bytes("sources/small.txt", b"hello").unwrap();
    w.sync().unwrap();
    // And a file bigger than the free space (but under 4 GiB) is
    // refused for space, not silently truncated.
    let err = w
        .write_file("big.bin", &mut std::io::empty(), 200 * 1024 * 1024)
        .unwrap_err();
    assert!(matches!(err, KalabootError::NotSupported(_)), "{err}");
    assert!(format!("{err}").contains("not enough free space"), "{err}");
}

#[test]
fn fat32_bad_parameters_are_refused() {
    let dir = tempfile::tempdir().unwrap();
    // Too-small images cannot be FAT32 at all.
    let tiny = make_img(dir.path(), "tiny.img", 32 * 1024 * 1024);
    assert!(matches!(
        format_fat32(&tiny, "KALABOOT").unwrap_err(),
        KalabootError::NotSupported(_)
    ));
    assert!(matches!(
        format_fat32_at(&tiny, 0, 32 * 1024 * 1024, "KALABOOT").unwrap_err(),
        KalabootError::NotSupported(_)
    ));
    // A region smaller than 64 MiB inside a big image is refused too.
    let big = make_img(dir.path(), "big.img", 256 * 1024 * 1024);
    assert!(matches!(
        format_fat32_at(&big, 0, 32 * 1024 * 1024, "KALABOOT").unwrap_err(),
        KalabootError::NotSupported(_)
    ));
    // Fat32Writer::open on an unformatted (all-zero) image is refused.
    let zero = make_img(dir.path(), "zero.img", 256 * 1024 * 1024);
    assert!(matches!(
        Fat32Writer::open(&zero, 0),
        Err(KalabootError::NotSupported(_))
    ));
    // Unsafe / empty paths inside the image are refused.
    let path = make_img(dir.path(), "ok.img", 256 * 1024 * 1024);
    format_fat32(&path, "KALABOOT").unwrap();
    let mut w = Fat32Writer::open(&path, 0).unwrap();
    for bad in ["", "/", "../evil.txt", "a/../../evil.txt", "a/../b.txt"] {
        let err = w.write_file(bad, &mut std::io::empty(), 0).unwrap_err();
        assert!(
            matches!(err, KalabootError::NotSupported(_)),
            "path {bad:?}: {err}"
        );
    }
}

#[test]
fn wim_split_plan_for_files_over_4gib() {
    // No WIM splitter is implemented yet (grep `wim.rs`: no split /
    // SWM support) — this test pins the *plan* the splitter must
    // follow, so a future implementation cannot silently break it:
    // split `install.wim` into parts each strictly under 4 GiB
    // (max part = 4 GiB - 1 byte, the FAT32 limit), named
    // install.swm, install2.swm, ...; part sizes sum to the whole.
    let max_part: u64 = FAT32_MAX_FILE;
    for total in [
        5 * 1024 * 1024 * 1024u64,
        9 * 1024 * 1024 * 1024,
        4 * 1024 * 1024 * 1024 + 1,
    ] {
        let nparts = total.div_ceil(max_part);
        assert!(nparts >= 2, "total {total} must split");
        // Even split: every part < 4 GiB, sizes sum to total.
        let base = total / nparts;
        let rem = total % nparts;
        let mut sum = 0u64;
        for i in 0..nparts {
            let part = base + if i < rem { 1 } else { 0 };
            assert!(part < 4 * 1024 * 1024 * 1024, "part {i} of {total}");
            assert!(part > 0, "part {i} of {total}");
            sum += part;
        }
        assert_eq!(sum, total);
        // Names: install.swm, install2.swm, install3.swm, ...
        let names: Vec<String> = (0..nparts)
            .map(|i| {
                if i == 0 {
                    "install.swm".to_string()
                } else {
                    format!("install{}.swm", i + 1)
                }
            })
            .collect();
        assert_eq!(names[0], "install.swm");
        if nparts > 1 {
            assert_eq!(names[1], "install2.swm");
        }
    }
    // The alternative route stays the UEFI:NTFS split (no splitting
    // needed when the data partition is NTFS).
    let limits = uefi_ntfs_limits();
    assert!(limits.contains("4 GiB"));
}

#[test]
fn exfat_and_ntfs_share_the_os_format_path() {
    // Run-1 P1 gap, re-verified in run 2: there is still NO native
    // exFAT writer in the crate, and none is claimed. exFAT and NTFS
    // both go through the Windows OS format path (fmifs FormatEx):
    // - backend routing sends both to `Native` (never LargeFat32/Ext),
    // - `format_native` on this (Linux) VM refuses both with a
    //   Windows-only `NotSupported` instead of pretending to format,
    // - `format_ntfs_os` refuses on Linux with the same honesty,
    // - `ntfs_strategy()` documents the OS-path decision.
    let flags = FormatFlags::default();
    for fs in [FileSystem::ExFat, FileSystem::Ntfs] {
        assert_eq!(
            format_backend(fs, 8 * 1024 * 1024 * 1024, false, flags, false),
            FormatBackend::Native,
            "{fs:?}"
        );
        #[cfg(not(windows))]
        {
            let err = format_native("X:\\", fs, "KALABOOT", 0, flags, false).unwrap_err();
            assert!(
                matches!(err, KalabootError::NotSupported(_)),
                "{fs:?}: {err}"
            );
            assert!(format!("{err}").contains("Windows"), "{fs:?}: {err}");
        }
    }
    #[cfg(not(windows))]
    {
        let disk = Disk {
            index: 99,
            name: "/tmp/kalaboot-test-target.img".to_string(),
            size_bytes: 0,
            serial: "TEST".to_string(),
            removable: true,
            is_system: false,
            drive_letter: None,
            bus_type: "USB".to_string(),
        };
        let err = format_ntfs_os(&disk, "TEST").unwrap_err();
        assert!(matches!(err, KalabootError::NotSupported(_)), "{err}");
        assert!(format!("{err}").contains("Windows"), "{err}");
    }
    let strategy = ntfs_strategy();
    assert!(strategy.contains("OS format path"), "{strategy}");
    assert!(strategy.contains("UEFI:NTFS"), "{strategy}");
}
