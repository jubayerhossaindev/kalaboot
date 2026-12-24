//! Bootloader integration tests — KalaBoot 60-agent run 2, Group 1.
//!
//! Covers the run-1 P0 gap (Legacy BIOS boot code, first 446 bytes of
//! sector 0) and the payload paths that feed it:
//!
//! * `mbr.rs` — Rufus ms-sys MBR templates written by
//!   [`kalaboot_core::mbr::write_mbr_boot_code`] (+ `0x55AA` bootmark).
//! * `payload.rs` / `syslinux.rs` — ldlinux payloads are **not**
//!   embedded; installing without a bundle must fail closed with
//!   `PayloadError::MissingFile`.
//! * `ntfs.rs` — the `uefi-ntfs.img` blob is **not** embedded; a
//!   missing blob must fail closed with download instructions.
//!
//! All tests run on temp files / in-memory buffers only — no real
//! disk is ever touched.

use kalaboot_core::mbr::{
    analyze_mbr, write_mbr_boot_code, write_mbr_boot_code_file, MbrKind, MBR_RUFUS, MBR_SYSLINUX,
    MBR_WIN7,
};
use kalaboot_core::ntfs::{uefi_ntfs_blob_status, verify_uefi_ntfs_blob, UefiNtfsBlobStatus};
use kalaboot_core::payload::{install_freedos, PayloadBundle, PayloadError, PayloadKind};
use std::io::Cursor;

/// 1. MBR template present — the Win7 template Rufus uses as its
///    default fallback lands byte-for-byte at offset 0 of sector 0.
#[test]
fn mbr_template_present() {
    let mut buf = Cursor::new(vec![0u8; 512]);
    write_mbr_boot_code(&mut buf, MbrKind::Win7).unwrap();
    let img = buf.into_inner();
    assert_eq!(&img[..440], &MBR_WIN7, "Win7 template must be at offset 0");
    assert!(
        img[..440].iter().any(|&b| b != 0),
        "boot code must not be all zeroes"
    );
    assert_eq!(analyze_mbr(&img), Some("Windows 7"));
}

/// 2. Boot signature 0x55AA — every writable template ends with the
///    bootmark at 0x1FE, and a sector that was never written has none.
#[test]
fn boot_signature_55aa() {
    // A fresh zeroed sector has no boot signature.
    let blank = vec![0u8; 512];
    assert_ne!((blank[510], blank[511]), (0x55, 0xAA));
    assert_eq!(analyze_mbr(&blank), Some("Zeroed"));

    for kind in [
        MbrKind::Dos,
        MbrKind::Win95b,
        MbrKind::Mbr2000,
        MbrKind::Vista,
        MbrKind::Win7,
        MbrKind::Rufus,
        MbrKind::ProtectiveMessage,
        MbrKind::ReactOs,
        MbrKind::Grub4Dos,
        MbrKind::Grub2,
        MbrKind::Kolibri,
        MbrKind::Syslinux,
        MbrKind::SyslinuxGpt,
        MbrKind::Zero,
    ] {
        let mut buf = Cursor::new(vec![0u8; 512]);
        write_mbr_boot_code(&mut buf, kind).unwrap();
        let img = buf.into_inner();
        assert_eq!(
            (img[510], img[511]),
            (0x55, 0xAA),
            "{kind:?}: bootmark 0x55AA missing at 0x1FE"
        );
    }
}

/// 3. Template selection — different kinds write different boot code
///    (Rufus's `WriteMBR` selection in `format.c:762`), and detection
///    reports each one back.
#[test]
fn template_selection() {
    let cases = [
        (MbrKind::Win7, &MBR_WIN7[..], "Windows 7"),
        (MbrKind::Rufus, &MBR_RUFUS[..], "Rufus"),
        (MbrKind::Syslinux, &MBR_SYSLINUX[..], "Syslinux"),
    ];
    for (kind, template, expected) in cases {
        let mut buf = Cursor::new(vec![0u8; 512]);
        write_mbr_boot_code(&mut buf, kind).unwrap();
        let img = buf.into_inner();
        assert_eq!(&img[..template.len()], template, "{kind:?}");
        assert_eq!(analyze_mbr(&img), Some(expected), "{kind:?}");
    }
    // The templates really are distinct selections, not aliases.
    assert_ne!(MBR_WIN7[..], MBR_RUFUS[..]);
    assert_ne!(MBR_WIN7[..], MBR_SYSLINUX[..]);
    assert_ne!(MBR_RUFUS[..], MBR_SYSLINUX[..]);

    // ms-sys has no writer for DOS-F2 / ISOLINUX (detection only).
    for kind in [MbrKind::DosF2, MbrKind::Isolinux] {
        let err = write_mbr_boot_code(&mut Cursor::new(vec![0u8; 512]), kind).unwrap_err();
        assert!(
            err.to_string().contains("NotSupported") || err.to_string().contains("no writer"),
            "{kind:?}: expected a not-supported error, got {err}"
        );
    }
}

/// 4. Missing-payload error path — with no payload bundle and no
///    `uefi-ntfs.img` blob on disk, every install path fails closed
///    instead of writing a stick that cannot boot.
///
/// a) FreeDOS install from an empty bundle -> MissingFile.
/// b) Syslinux bundle build from an empty dir -> MissingFile(ldlinux.sys).
/// c) UEFI:NTFS blob missing -> status Missing, verify errors.
#[test]
fn missing_payload_error_path() {
    // a) FreeDOS: the first file Rufus extracts is COMMAND.COM.
    let empty = PayloadBundle::new();
    let dir = tempfile::tempdir().unwrap();
    let err = install_freedos(&empty, dir.path()).unwrap_err();
    assert_eq!(
        err,
        PayloadError::MissingFile("COMMAND.COM".to_string()),
        "empty bundle must fail on the first missing file"
    );

    // b) Syslinux: ldlinux.sys is the first file of the v6 set.
    let err =
        PayloadBundle::from_dir_for_kind(dir.path(), PayloadKind::SyslinuxV6, None).unwrap_err();
    assert_eq!(
        err,
        PayloadError::MissingFile("ldlinux.sys".to_string()),
        "empty dir must fail on ldlinux.sys"
    );

    // c) UEFI:NTFS blob: nothing ships in the repo or the cache.
    let blob_path = dir.path().join("uefi-ntfs.img");
    assert_eq!(
        uefi_ntfs_blob_status(&blob_path),
        UefiNtfsBlobStatus::Missing
    );
    let err = verify_uefi_ntfs_blob(&blob_path).unwrap_err();
    let msg = err.to_string();
    assert!(
        msg.contains("uefi-ntfs.img"),
        "verify error must name the blob: {msg}"
    );
    assert!(
        msg.contains(
            "https://raw.githubusercontent.com/pbatard/rufus/master/res/uefi/uefi-ntfs.img"
        ),
        "verify error must carry the download URL: {msg}"
    );
}

/// 5. Real write order (temp file only): partition table first
///    (`format::write_mbr`), boot code second — the order Rufus uses —
///    and the partition entry survives the boot-code write.
#[test]
fn write_mbr_then_boot_code_keeps_partition_entry() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("boot.img");
    {
        let f = std::fs::File::create(&path).unwrap();
        f.set_len(64 * 1024 * 1024).unwrap();
    }
    kalaboot_core::format::write_mbr(&path, 0x0C, true).unwrap();
    write_mbr_boot_code_file(&path, MbrKind::Win7).unwrap();
    let sector = std::fs::read(&path).unwrap();
    let sector = &sector[..512];
    assert_eq!(&sector[..440], &MBR_WIN7);
    assert_eq!(sector[446], 0x80, "active flag must survive");
    assert_eq!(sector[450], 0x0C, "partition type must survive");
    assert_eq!(
        u32::from_le_bytes(sector[454..458].try_into().unwrap()),
        2048,
        "partition start LBA must survive"
    );
    assert_eq!((sector[510], sector[511]), (0x55, 0xAA));
    assert_eq!(analyze_mbr(sector), Some("Windows 7"));
}

/// 6. Win95B two-segment write: the 6 bytes at 0xDA..0xE0 are never
///    written by ms-sys, so pre-existing bytes there must survive.
#[test]
fn win95b_gap_bytes_untouched() {
    let mut buf = Cursor::new(vec![0xA5u8; 512]);
    write_mbr_boot_code(&mut buf, MbrKind::Win95b).unwrap();
    let img = buf.into_inner();
    assert!(
        img[0xDA..0xE0].iter().all(|&b| b == 0xA5),
        "Win95b gap 0xDA..0xE0 must stay untouched"
    );
    assert_eq!(analyze_mbr(&img), Some("Windows 95B/98/98SE/ME"));
}
