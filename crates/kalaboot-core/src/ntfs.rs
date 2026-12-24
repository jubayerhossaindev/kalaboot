//! NTFS: the OS format path + the UEFI:NTFS split (FR-13).
//!
//! KalaBoot ships **no native Rust NTFS writer** (Phase 31 spike
//! decision, risk R1): writing NTFS structures by hand risks silent
//! corruption of the user's installer media. Instead:
//!
//! 1. **OS format path** — [`format_ntfs_os`]: on Windows the NTFS
//!    format goes through the operating system (`format.com`, the
//!    same `FormatEx` family Rufus uses in `format.c`), on the
//!    volume's drive letter. On any other platform this returns
//!    [`KalabootError::NotSupported`] with the exact reason.
//! 2. **UEFI:NTFS split** — [`crate::format::write_uefi_ntfs_split`]:
//!    GPT with a FAT32 ESP + an NTFS-typed data partition, for
//!    `install.wim` files over 4 GiB. Layout only (see its docs).
//! 3. **UEFI:NTFS chain** — [`write_uefi_ntfs_chain`]: the complete
//!    path. The GPT layout is written, the official `uefi-ntfs.img`
//!    bootloader is DD-copied onto its own 1 MiB ESP partition
//!    (exactly how Rufus uses it), the bytes are read back and
//!    compared, and — on Windows, with the data partition's drive
//!    letter — the data partition is formatted through the OS path.
//!    [`UefiNtfsSplit::data_ntfs_formatted`] and
//!    [`UefiNtfsSplit::bootloader_present`] report the true state:
//!    `bootloader_present` is only `true` when the bytes on disk
//!    match the SHA-256-verified blob.
//!
//! The bootloader blob is **downloaded, not embedded**: the
//! official image lives in the Rufus project
//! (`res/uefi/uefi-ntfs.img`, GPL), and KalaBoot fetches it into
//! its download cache ([`ensure_uefi_ntfs_blob`]) and verifies size
//! + SHA-256 ([`UEFI_NTFS_IMG_SHA256`]) before ever using it. A
//!   missing, wrong-size or wrong-hash blob is a loud
//!   `NotSupported` with the exact download URL and hash — never a
//!   silent fallback to an unbootable stick.

use crate::disk::Disk;
use crate::error::KalabootError;
use std::path::{Path, PathBuf};

/// Format the disk's volume as NTFS through the OS format path.
///
/// On Windows this runs `format.com <letter>: /FS:NTFS /Q /Y` — the
/// OS owns the filesystem structures, exactly as Rufus's `FormatEx`
/// path does. The disk needs a drive letter (a freshly partitioned
/// USB stick normally gets one from Windows); without it, or on any
/// non-Windows platform, this fails with `NotSupported` and a clear
/// message instead of pretending to format.
///
/// This is destructive: everything on the volume is erased.
pub fn format_ntfs_os(disk: &Disk, label: &str) -> Result<(), KalabootError> {
    #[cfg(windows)]
    {
        let Some(letter) = disk.drive_letter else {
            return Err(KalabootError::NotSupported(format!(
                "cannot format disk {} as NTFS: it has no drive letter, so the \
                 Windows OS format path (format.com) has no volume to format",
                disk.index
            )));
        };
        let label_arg = format!("/V:{label}");
        let output = std::process::Command::new("format.com")
            .arg(format!("{letter}:"))
            .arg("/FS:NTFS")
            .arg("/Q")
            .arg("/Y")
            .arg(&label_arg)
            .output()
            .map_err(|e| {
                KalabootError::NotSupported(format!(
                    "could not run the Windows OS format path (format.com): {e}"
                ))
            })?;
        if output.status.success() {
            Ok(())
        } else {
            Err(KalabootError::Io(std::io::Error::other(format!(
                "format.com failed for drive {letter}: (exit {}): {}",
                output.status,
                String::from_utf8_lossy(&output.stderr)
            ))))
        }
    }
    #[cfg(not(windows))]
    {
        let _ = (disk, label);
        Err(KalabootError::NotSupported(
            "NTFS formatting uses the Windows OS format path (format.com / FormatEx) \
             and is not available on this platform; on Windows, KalaBoot formats \
             NTFS through the OS, never with a native Rust NTFS writer"
                .to_string(),
        ))
    }
}

// ---------------------------------------------------------------------------
// UEFI:NTFS bootloader blob (`uefi-ntfs.img`) — manifest, verify,
// download/cache. The image is the ready-to-use FAT partition image
// from the Rufus project (`res/uefi/uefi-ntfs.img`): 1 MiB, FAT12,
// label `RUFUS_BOOT`, containing the UEFI:NTFS loader + NTFS driver
// for x86/x64/ARM. Size and SHA-256 below were verified against the
// official file at
// https://raw.githubusercontent.com/pbatard/rufus/master/res/uefi/uefi-ntfs.img
// (downloaded 2026-12-24, 1,048,576 bytes).
// ---------------------------------------------------------------------------

/// Official download URL of the ready-to-use `uefi-ntfs.img`.
pub const UEFI_NTFS_IMG_URL: &str =
    "https://raw.githubusercontent.com/pbatard/rufus/master/res/uefi/uefi-ntfs.img";
/// Exact size of the official image, in bytes.
pub const UEFI_NTFS_IMG_SIZE: u64 = 1_048_576;
/// Expected SHA-256 (lowercase hex) of the official image.
pub const UEFI_NTFS_IMG_SHA256: &str =
    "72683fa1250eeea772d3399277b434d4e55ba8dd0dc926e52d817e701fc2eb9e";
/// Size of the image in 512-byte sectors (the ESP partition size).
pub const UEFI_NTFS_IMG_SECTORS: u64 = UEFI_NTFS_IMG_SIZE / 512;
/// File name used in the download cache.
pub const UEFI_NTFS_IMG_FILE_NAME: &str = "uefi-ntfs.img";

/// Manifest of one `uefi-ntfs.img` release: where it comes from and
/// how to prove a copy is genuine. The official manifest is
/// [`uefi_ntfs_manifest`]; tests build synthetic ones.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UefiNtfsManifest {
    /// Official download URL of the image.
    pub url: &'static str,
    /// Exact size in bytes.
    pub size_bytes: u64,
    /// Expected SHA-256 (lowercase hex).
    pub sha256_hex: &'static str,
    /// Size in 512-byte sectors.
    pub sectors: u64,
}

/// The official manifest (see the constants above).
pub fn uefi_ntfs_manifest() -> UefiNtfsManifest {
    UefiNtfsManifest {
        url: UEFI_NTFS_IMG_URL,
        size_bytes: UEFI_NTFS_IMG_SIZE,
        sha256_hex: UEFI_NTFS_IMG_SHA256,
        sectors: UEFI_NTFS_IMG_SECTORS,
    }
}

/// Exact download instructions for the user, shown whenever the
/// blob is missing or fails verification. `cache_dir` is where the
/// file must be saved (e.g. `%LOCALAPPDATA%\KalaBoot\files` on
/// Windows); `None` names the Windows cache directory in general.
pub fn uefi_ntfs_download_instructions(cache_dir: Option<&Path>) -> String {
    let dir = cache_dir
        .map(|d| d.display().to_string())
        .unwrap_or_else(|| "%LOCALAPPDATA%\\KalaBoot\\files".to_string());
    format!(
        "Download the official UEFI:NTFS image (uefi-ntfs.img, {size} bytes, SHA-256 {sha}) from {url} and save it as '{dir}\\uefi-ntfs.img'. KalaBoot verifies the size and SHA-256 before using it and never boots from an unverified image. The image is the UEFI:NTFS bootloader from the Rufus project (GPL, (c) Pete Batard) — it is downloaded, not embedded, so the copy on disk stays verifiable against the official source.",
        size = UEFI_NTFS_IMG_SIZE,
        sha = UEFI_NTFS_IMG_SHA256,
        url = UEFI_NTFS_IMG_URL,
        dir = dir,
    )
}

/// What a `uefi-ntfs.img` file on disk turned out to be.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UefiNtfsBlobStatus {
    /// No file at the path.
    Missing,
    /// Size, boot signature and SHA-256 all match the manifest.
    PresentVerified,
    /// Wrong size — stale, truncated or a different file.
    WrongSize { actual: u64 },
    /// Right size, wrong SHA-256 — tampered or corrupt.
    WrongSha256 { actual: String },
    /// Right size, but no `0x55AA` boot signature at offset 510 —
    /// not a bootable FAT image at all.
    BadBootSignature,
}

/// Check a blob file against the official manifest.
pub fn uefi_ntfs_blob_status(path: &Path) -> UefiNtfsBlobStatus {
    uefi_ntfs_blob_status_with_manifest(path, &uefi_ntfs_manifest())
}

/// Check a blob file against any manifest (tests use synthetic ones).
pub fn uefi_ntfs_blob_status_with_manifest(
    path: &Path,
    manifest: &UefiNtfsManifest,
) -> UefiNtfsBlobStatus {
    let Ok(meta) = std::fs::metadata(path) else {
        return UefiNtfsBlobStatus::Missing;
    };
    if meta.len() != manifest.size_bytes {
        return UefiNtfsBlobStatus::WrongSize { actual: meta.len() };
    }
    // Boot signature 0x55AA at offset 510 — the image is a bootable
    // FAT image, not random data of the right length.
    let boot_ok = std::fs::File::open(path)
        .and_then(|mut f| {
            use std::io::{Read, Seek, SeekFrom};
            let mut sig = [0u8; 2];
            f.seek(SeekFrom::Start(510))
                .and_then(|_| f.read_exact(&mut sig))
                .map(|_| sig == [0x55, 0xAA])
        })
        .unwrap_or(false);
    if !boot_ok {
        return UefiNtfsBlobStatus::BadBootSignature;
    }
    match crate::hash::sha256_file(path, &mut |_, _| {}) {
        Ok(actual) if actual.eq_ignore_ascii_case(manifest.sha256_hex) => {
            UefiNtfsBlobStatus::PresentVerified
        }
        Ok(actual) => UefiNtfsBlobStatus::WrongSha256 { actual },
        Err(e) => UefiNtfsBlobStatus::WrongSha256 {
            actual: format!("could not hash file: {e}"),
        },
    }
}

/// Verify a blob against the official manifest. Every failure is a
/// `NotSupported` carrying the exact download instructions — never
/// a silent pass.
pub fn verify_uefi_ntfs_blob(path: &Path) -> Result<(), KalabootError> {
    verify_uefi_ntfs_blob_with_manifest(path, &uefi_ntfs_manifest())
}

/// Verify a blob against any manifest (tests use synthetic ones).
pub fn verify_uefi_ntfs_blob_with_manifest(
    path: &Path,
    manifest: &UefiNtfsManifest,
) -> Result<(), KalabootError> {
    match uefi_ntfs_blob_status_with_manifest(path, manifest) {
        UefiNtfsBlobStatus::PresentVerified => Ok(()),
        UefiNtfsBlobStatus::Missing => Err(KalabootError::NotSupported(format!(
            "UEFI:NTFS bootloader (uefi-ntfs.img) is missing at '{}'. {}",
            path.display(),
            uefi_ntfs_download_instructions(path.parent())
        ))),
        UefiNtfsBlobStatus::WrongSize { actual } => Err(KalabootError::NotSupported(format!(
            "UEFI:NTFS bootloader (uefi-ntfs.img) at '{}' has the wrong size: {} bytes, expected {} (official image). Delete it and re-download. {}",
            path.display(),
            actual,
            manifest.size_bytes,
            uefi_ntfs_download_instructions(path.parent())
        ))),
        UefiNtfsBlobStatus::WrongSha256 { actual } => Err(KalabootError::NotSupported(format!(
            "UEFI:NTFS bootloader (uefi-ntfs.img) at '{}' failed SHA-256 verification: expected {}, got {actual}. The file is tampered with or corrupt — delete it and re-download. {}",
            path.display(),
            manifest.sha256_hex,
            uefi_ntfs_download_instructions(path.parent())
        ))),
        UefiNtfsBlobStatus::BadBootSignature => Err(KalabootError::NotSupported(format!(
            "UEFI:NTFS bootloader (uefi-ntfs.img) at '{}' has no 0x55AA boot signature — it is not a bootable FAT image. Delete it and re-download. {}",
            path.display(),
            uefi_ntfs_download_instructions(path.parent())
        ))),
    }
}

/// Fetch the official `uefi-ntfs.img` into `cache_dir` (created on
/// demand) and return its path. A verified copy already in the cache
/// is reused with no network traffic. The download resumes a
/// partial file ([`crate::net::download_resumable`]) and is verified
/// (length + SHA-256) before it is trusted; a corrupt download is
/// deleted and reported, never left in the cache.
pub fn ensure_uefi_ntfs_blob<T: crate::net::HttpTransport + ?Sized>(
    transport: &T,
    cache_dir: &Path,
    user_agent: &str,
    progress: impl FnMut(u64, u64),
) -> Result<PathBuf, KalabootError> {
    std::fs::create_dir_all(cache_dir).map_err(|e| crate::error::io_with_path(e, cache_dir))?;
    let path = cache_dir.join(UEFI_NTFS_IMG_FILE_NAME);
    if verify_uefi_ntfs_blob(&path).is_ok() {
        return Ok(path);
    }
    let manifest = uefi_ntfs_manifest();
    crate::net::download_resumable(
        transport,
        manifest.url,
        &path,
        user_agent,
        Some(manifest.size_bytes),
        Some(manifest.sha256_hex),
        progress,
    )
    .map_err(|e| KalabootError::Io(std::io::Error::other(e)))?;
    // `download_resumable` already verified length + SHA-256;
    // verify once more so a corrupt cache can never slip through.
    verify_uefi_ntfs_blob(&path).inspect_err(|_e| {
        let _ = std::fs::remove_file(&path);
    })?;
    Ok(path)
}

// ---------------------------------------------------------------------------
// UEFI:NTFS chain — layout + bootloader + (Windows) OS format.
// ---------------------------------------------------------------------------

/// Write the UEFI:NTFS layout (FR-13): GPT with a 1 MiB EFI System
/// Partition holding the verified `uefi-ntfs.img` plus an NTFS-typed
/// data partition, for Windows ISOs whose `install.wim` is over
/// 4 GiB.
///
/// This is the Rufus layout, 1:1: the ESP partition's *contents*
/// are the `uefi-ntfs.img` image itself (DD-copied, the way Rufus
/// writes it onto its own partition), not a file inside a FAT32
/// volume — the 1 MiB image already is a bootable FAT volume
/// (label `RUFUS_BOOT`) carrying the loader + NTFS driver. The
/// bytes are read back and compared, so
/// [`crate::format::UefiNtfsSplit::bootloader_present`] is only
/// `true` when the disk really holds the verified blob.
///
/// The data partition is laid out but NOT formatted here — that is
/// [`format_uefi_ntfs_data`] (Windows OS format path), which needs
/// the data partition's drive letter. The target must be at least
/// 8 MiB. Nothing is written when the blob fails verification.
pub fn write_uefi_ntfs_layout(
    target: &Path,
    label: &str,
    blob: &Path,
    manifest: &UefiNtfsManifest,
) -> Result<crate::format::UefiNtfsSplit, KalabootError> {
    use crate::format::{
        write_gpt_partitions, GptPartitionKind, FIRST_PARTITION_LBA, GPT_BACKUP_SECTORS,
        SECTOR_SIZE,
    };
    verify_uefi_ntfs_blob_with_manifest(blob, manifest)?;
    let blob_bytes = std::fs::read(blob).map_err(|e| crate::error::io_with_path(e, blob))?;
    let size = std::fs::metadata(target)
        .map_err(|e| crate::error::io_with_path(e, target))?
        .len();
    let total_sectors = size / SECTOR_SIZE;
    let esp_start = FIRST_PARTITION_LBA; // 1 MiB aligned, Rufus-style
    let esp_sectors = manifest.sectors;
    let data_start = esp_start + esp_sectors;
    let last_usable = total_sectors.saturating_sub(1 + GPT_BACKUP_SECTORS);
    if total_sectors < 16_384 || data_start >= last_usable {
        return Err(KalabootError::NotSupported(
            "image too small for the UEFI:NTFS chain (needs at least 8 MiB: \
             1 MiB UEFI:NTFS ESP + NTFS data partition + GPT overhead)"
                .to_string(),
        ));
    }
    write_gpt_partitions(
        target,
        &[
            (
                GptPartitionKind::EfiSystem,
                esp_start,
                data_start - 1,
                "UEFI_NTFS",
            ),
            (GptPartitionKind::BasicData, data_start, last_usable, label),
        ],
    )?;
    // DD-copy the verified blob over the ESP.
    {
        use std::io::{Seek, SeekFrom, Write};
        let mut f = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(target)
            .map_err(|e| crate::error::io_with_path(e, target))?;
        f.seek(SeekFrom::Start(esp_start * SECTOR_SIZE))
            .map_err(KalabootError::Io)?;
        f.write_all(&blob_bytes).map_err(KalabootError::Io)?;
        f.sync_all().map_err(KalabootError::Io)?;
    }
    // Read back: bootloader_present is only true when the bytes on
    // disk are exactly the verified blob.
    let bootloader_present = {
        use std::io::{Read, Seek, SeekFrom};
        let mut f =
            std::fs::File::open(target).map_err(|e| crate::error::io_with_path(e, target))?;
        f.seek(SeekFrom::Start(esp_start * SECTOR_SIZE))
            .map_err(KalabootError::Io)?;
        let mut region = vec![0u8; blob_bytes.len()];
        f.read_exact(&mut region).map_err(KalabootError::Io)?;
        region == blob_bytes
    };
    if !bootloader_present {
        return Err(KalabootError::Io(std::io::Error::other(
            "UEFI:NTFS bootloader written to the ESP but read-back does not match the \
             verified uefi-ntfs.img — the target may be failing; refusing to claim a \
             bootable stick",
        )));
    }
    Ok(crate::format::UefiNtfsSplit {
        esp_start_lba: esp_start,
        esp_sectors,
        data_start_lba: data_start,
        data_sectors: last_usable - data_start + 1,
        data_ntfs_formatted: false,
        bootloader_present: true,
    })
}

/// Format the UEFI:NTFS data partition as NTFS through the Windows
/// OS format path. `drive_letter` is the letter Windows assigned to
/// the **data** partition (not the ESP) — the GUI finds it by
/// rescanning volumes after [`write_uefi_ntfs_layout`]. On any
/// non-Windows platform this fails with `NotSupported` before
/// anything is written.
pub fn format_uefi_ntfs_data(drive_letter: char, label: &str) -> Result<(), KalabootError> {
    let disk = Disk {
        index: 0,
        name: String::new(),
        size_bytes: 0,
        serial: String::new(),
        removable: true,
        is_system: false,
        drive_letter: Some(drive_letter),
        bus_type: "USB".to_string(),
    };
    format_ntfs_os(&disk, label)
}

/// The full UEFI:NTFS chain in one call: layout + bootloader
/// ([`write_uefi_ntfs_layout`]) and, when `data_drive_letter` is
/// given, the NTFS format of the data partition
/// ([`format_uefi_ntfs_data`]).
///
/// * `data_drive_letter = Some(letter)` on Windows → both flags
///   are `true` on success; a failed format is an error.
/// * `data_drive_letter = None` → layout + bootloader are written
///   and `bootloader_present` is `true`, but
///   `data_ntfs_formatted` stays `false` — the caller must rescan
///   volumes, find the data partition's letter, and call
///   `format_uefi_ntfs_data` (re-running the layout is safe: it
///   writes identical bytes).
/// * `data_drive_letter = Some(_)` off Windows → refused *before*
///   anything is written, since the OS format path cannot run here.
pub fn write_uefi_ntfs_chain(
    target: &Path,
    label: &str,
    blob: &Path,
    manifest: &UefiNtfsManifest,
    data_drive_letter: Option<char>,
) -> Result<crate::format::UefiNtfsSplit, KalabootError> {
    if data_drive_letter.is_some() && cfg!(not(windows)) {
        return Err(KalabootError::NotSupported(
            "cannot format the NTFS data partition on this platform: the UEFI:NTFS chain \
             needs the Windows OS format path (format.com / FormatEx) for the data \
             partition. The layout + bootloader can still be written with \
             write_uefi_ntfs_layout (data_drive_letter = None) — the format step must \
             run on Windows."
                .to_string(),
        ));
    }
    #[cfg(windows)]
    if let Some(letter) = data_drive_letter {
        // Fail fast, before the layout is written, when the data
        // partition's drive letter has no volume behind it (e.g. a
        // stale letter): format.com would only fail after the layout
        // was already written to the target.
        let root = format!("{letter}:\\");
        if !Path::new(&root).exists() {
            return Err(KalabootError::NotSupported(format!(
                "cannot format the NTFS data partition: drive {letter}: is not available on this Windows system, so the Windows OS format path (format.com) has no volume to format"
            )));
        }
    }
    let mut split = write_uefi_ntfs_layout(target, label, blob, manifest)?;
    if let Some(letter) = data_drive_letter {
        format_uefi_ntfs_data(letter, label)?;
        split.data_ntfs_formatted = true;
    }
    Ok(split)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_disk() -> Disk {
        Disk {
            index: 99,
            name: "/tmp/kalaboot-test-target.img".to_string(),
            size_bytes: 0,
            serial: "TEST".to_string(),
            removable: true,
            is_system: false,
            drive_letter: None,
            bus_type: "USB".to_string(),
        }
    }

    #[test]
    fn ntfs_os_format_reports_its_limit_off_windows() {
        // Off Windows the OS format path does not exist: the error
        // must say so plainly, not pretend to format.
        #[cfg(not(windows))]
        {
            let err = format_ntfs_os(&test_disk(), "TEST").unwrap_err();
            let msg = format!("{err}");
            assert!(
                msg.contains("Windows") && msg.contains("not available"),
                "{msg}"
            );
            assert!(matches!(err, KalabootError::NotSupported(_)));
        }
        // On Windows the OS format path exists, but this test disk
        // has no drive letter, so there is no volume to format.
        #[cfg(windows)]
        {
            let err = format_ntfs_os(&test_disk(), "TEST").unwrap_err();
            let msg = format!("{err}");
            assert!(msg.contains("no drive letter"), "{msg}");
            assert!(matches!(err, KalabootError::NotSupported(_)));
        }
    }

    #[test]
    fn uefi_ntfs_split_layout_is_real() {
        use crate::format::{write_uefi_ntfs_split, UEFI_NTFS_ESP_SECTORS};
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("split.img");
        let f = std::fs::File::create(&path).unwrap();
        f.set_len(256 * 1024 * 1024).unwrap();
        drop(f);
        let split = write_uefi_ntfs_split(&path, "KALABOOT").unwrap();
        assert_eq!(split.esp_start_lba, 2048);
        assert_eq!(split.esp_sectors, UEFI_NTFS_ESP_SECTORS);
        assert_eq!(split.data_start_lba, 2048 + UEFI_NTFS_ESP_SECTORS);
        assert!(split.data_sectors > 0);
        // Honest flags: layout only, nothing formatted or bootable yet.
        assert!(!split.data_ntfs_formatted);
        assert!(!split.bootloader_present);
        // The ESP really is FAT32 at its offset (read back the BPB).
        let mut buf = [0u8; 512];
        use std::io::{Read, Seek, SeekFrom};
        let mut f = std::fs::File::open(&path).unwrap();
        f.seek(SeekFrom::Start(2048 * 512)).unwrap();
        f.read_exact(&mut buf).unwrap();
        assert_eq!(&buf[82..90], b"FAT32   ");
        assert_eq!(&buf[510..512], &[0x55, 0xAA]);
    }

    #[test]
    fn uefi_ntfs_split_too_small_is_refused() {
        use crate::format::write_uefi_ntfs_split;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("tiny.img");
        let f = std::fs::File::create(&path).unwrap();
        f.set_len(32 * 1024 * 1024).unwrap();
        drop(f);
        assert!(matches!(
            write_uefi_ntfs_split(&path, "KALABOOT").unwrap_err(),
            KalabootError::NotSupported(_)
        ));
    }

    // -- UEFI:NTFS blob manifest / verify / chain -------------------

    /// A synthetic 1 MiB blob with a valid boot signature, plus a
    /// manifest whose SHA-256 matches it (the official manifest can
    /// only be satisfied by the real downloaded image).
    fn synthetic_blob_and_manifest() -> (Vec<u8>, UefiNtfsManifest) {
        let mut blob = vec![0xA5u8; UEFI_NTFS_IMG_SIZE as usize];
        blob[0] = 0xEB;
        blob[1] = 0x3C;
        blob[2] = 0x90;
        blob[3..11].copy_from_slice(b"mkfs.fat");
        blob[510] = 0x55;
        blob[511] = 0xAA;
        use sha2::Digest;
        let mut h = sha2::Sha256::new();
        h.update(&blob);
        let sha = format!("{:x}", h.finalize());
        let sha_static: &'static str = Box::leak(sha.into_boxed_str());
        (
            blob,
            UefiNtfsManifest {
                url: "test://uefi-ntfs.img",
                size_bytes: UEFI_NTFS_IMG_SIZE,
                sha256_hex: sha_static,
                sectors: UEFI_NTFS_IMG_SECTORS,
            },
        )
    }

    fn write_blob(dir: &std::path::Path, name: &str, blob: &[u8]) -> std::path::PathBuf {
        let path = dir.join(name);
        std::fs::write(&path, blob).unwrap();
        path
    }

    #[test]
    fn uefi_ntfs_manifest_values() {
        let m = uefi_ntfs_manifest();
        assert_eq!(m.size_bytes, 1_048_576);
        assert_eq!(m.sectors, 2048);
        assert_eq!(m.sha256_hex.len(), 64);
        assert!(m.sha256_hex.chars().all(|c| c.is_ascii_hexdigit()));
        assert!(m.url.starts_with(
            "https://raw.githubusercontent.com/pbatard/rufus/master/res/uefi/uefi-ntfs.img"
        ));
        assert_eq!(
            m.sha256_hex,
            "72683fa1250eeea772d3399277b434d4e55ba8dd0dc926e52d817e701fc2eb9e"
        );
        let instr = uefi_ntfs_download_instructions(None);
        assert!(instr.contains(UEFI_NTFS_IMG_URL), "{instr}");
        assert!(instr.contains(UEFI_NTFS_IMG_SHA256), "{instr}");
    }

    #[test]
    fn uefi_ntfs_blob_status_reports_truthfully() {
        let dir = tempfile::tempdir().unwrap();
        let missing = dir.path().join("nope.img");
        assert_eq!(uefi_ntfs_blob_status(&missing), UefiNtfsBlobStatus::Missing);
        // Wrong size.
        let small = dir.path().join("small.img");
        std::fs::write(&small, b"tiny").unwrap();
        assert!(matches!(
            uefi_ntfs_blob_status(&small),
            UefiNtfsBlobStatus::WrongSize { actual: 4 }
        ));
        // Right size, no boot signature.
        let (blob, manifest) = synthetic_blob_and_manifest();
        let mut no_sig = blob.clone();
        no_sig[510] = 0;
        no_sig[511] = 0;
        let no_sig_path = write_blob(dir.path(), "no-sig.img", &no_sig);
        // The manifest SHA is for the good blob, so the signature
        // check must fire first.
        assert_eq!(
            uefi_ntfs_blob_status_with_manifest(&no_sig_path, &manifest),
            UefiNtfsBlobStatus::BadBootSignature
        );
        // Right size + signature, wrong SHA-256.
        let mut tampered = blob.clone();
        tampered[1000] ^= 0xFF;
        let tampered_path = write_blob(dir.path(), "tampered.img", &tampered);
        assert!(matches!(
            uefi_ntfs_blob_status_with_manifest(&tampered_path, &manifest),
            UefiNtfsBlobStatus::WrongSha256 { .. }
        ));
        // The good blob verifies.
        let good_path = write_blob(dir.path(), "uefi-ntfs.img", &blob);
        assert_eq!(
            uefi_ntfs_blob_status_with_manifest(&good_path, &manifest),
            UefiNtfsBlobStatus::PresentVerified
        );
        assert!(verify_uefi_ntfs_blob_with_manifest(&good_path, &manifest).is_ok());
        // And every failure carries the download instructions.
        let err = verify_uefi_ntfs_blob_with_manifest(&tampered_path, &manifest).unwrap_err();
        let msg = format!("{err}");
        assert!(msg.contains("SHA-256"), "{msg}");
        assert!(msg.contains(UEFI_NTFS_IMG_URL), "{msg}");
    }

    #[test]
    fn uefi_ntfs_chain_writes_bootloader_and_reports_real_flags() {
        let dir = tempfile::tempdir().unwrap();
        let (blob, manifest) = synthetic_blob_and_manifest();
        let blob_path = write_blob(dir.path(), "uefi-ntfs.img", &blob);
        let target = dir.path().join("target.img");
        let f = std::fs::File::create(&target).unwrap();
        f.set_len(256 * 1024 * 1024).unwrap();
        drop(f);
        let split =
            write_uefi_ntfs_chain(&target, "KALABOOT", &blob_path, &manifest, None).unwrap();
        assert_eq!(split.esp_start_lba, 2048);
        assert_eq!(split.esp_sectors, 2048);
        assert_eq!(split.data_start_lba, 4096);
        assert!(split.data_sectors > 0);
        // The honest flags: bootloader really on disk, data not formatted.
        assert!(split.bootloader_present);
        assert!(!split.data_ntfs_formatted);
        // The ESP region is byte-for-byte the verified blob.
        let image = std::fs::read(&target).unwrap();
        let esp = &image[2048 * 512..2048 * 512 + blob.len()];
        assert_eq!(esp, blob.as_slice());
        assert_eq!(&esp[3..11], b"mkfs.fat");
        assert_eq!(&esp[510..512], &[0x55, 0xAA]);
        // GPT entry 1 is an EFI System Partition (type GUID, LE).
        let gpt_entry = &image[2 * 512..2 * 512 + 16];
        assert_eq!(
            gpt_entry,
            &[
                0x28, 0x73, 0x2A, 0xC1, 0x1F, 0xF8, 0xD2, 0x11, 0xBA, 0x4B, 0x00, 0xA0, 0xC9, 0x3E,
                0xC9, 0x3B
            ]
        );
        // GPT entry 2 is a basic data partition starting at 4096.
        let gpt_entry2 = &image[2 * 512 + 128..2 * 512 + 128 + 16];
        assert_eq!(
            gpt_entry2,
            &[
                0xA2, 0xA0, 0xD0, 0xEB, 0xE5, 0xB9, 0x33, 0x44, 0x87, 0xC0, 0x68, 0xB6, 0xB7, 0x26,
                0x99, 0xC7
            ]
        );
    }

    #[test]
    fn uefi_ntfs_chain_rejects_bad_blob_before_writing() {
        let dir = tempfile::tempdir().unwrap();
        let (blob, manifest) = synthetic_blob_and_manifest();
        let mut tampered = blob;
        tampered[1000] ^= 0xFF;
        let blob_path = write_blob(dir.path(), "tampered.img", &tampered);
        let target = dir.path().join("target.img");
        let f = std::fs::File::create(&target).unwrap();
        f.set_len(256 * 1024 * 1024).unwrap();
        drop(f);
        let err =
            write_uefi_ntfs_chain(&target, "KALABOOT", &blob_path, &manifest, None).unwrap_err();
        let msg = format!("{err}");
        assert!(msg.contains("SHA-256"), "{msg}");
        assert!(msg.contains(UEFI_NTFS_IMG_URL), "{msg}");
        // Nothing was written: the image is still all zeros.
        assert!(std::fs::read(&target).unwrap().iter().all(|&b| b == 0));
    }

    #[test]
    fn uefi_ntfs_chain_too_small_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let (blob, manifest) = synthetic_blob_and_manifest();
        let blob_path = write_blob(dir.path(), "uefi-ntfs.img", &blob);
        let target = dir.path().join("tiny.img");
        let f = std::fs::File::create(&target).unwrap();
        f.set_len(4 * 1024 * 1024).unwrap();
        drop(f);
        assert!(matches!(
            write_uefi_ntfs_chain(&target, "KALABOOT", &blob_path, &manifest, None).unwrap_err(),
            KalabootError::NotSupported(_)
        ));
    }

    #[test]
    fn uefi_ntfs_chain_format_needs_windows() {
        // Asking for a format off Windows must fail BEFORE anything
        // is written — the OS format path cannot run here.
        let dir = tempfile::tempdir().unwrap();
        let (blob, manifest) = synthetic_blob_and_manifest();
        let blob_path = write_blob(dir.path(), "uefi-ntfs.img", &blob);
        let target = dir.path().join("target.img");
        let f = std::fs::File::create(&target).unwrap();
        f.set_len(256 * 1024 * 1024).unwrap();
        drop(f);
        let err = write_uefi_ntfs_chain(&target, "KALABOOT", &blob_path, &manifest, Some('E'))
            .unwrap_err();
        let msg = format!("{err}");
        assert!(msg.contains("Windows"), "{msg}");
        assert!(std::fs::read(&target).unwrap().iter().all(|&b| b == 0));
    }

    /// The official image itself (downloaded to /tmp during this
    /// session) must pass the official manifest check. Skipped when
    /// the file is absent — the manifest values are pinned by
    /// `uefi_ntfs_manifest_values` and the download path is covered
    /// by the synthetic-blob tests.
    #[test]
    fn official_blob_verifies_when_present() {
        let path = std::path::Path::new("/tmp/uefi-ntfs.img");
        if !path.exists() {
            return;
        }
        assert_eq!(
            uefi_ntfs_blob_status(path),
            UefiNtfsBlobStatus::PresentVerified
        );
        assert!(verify_uefi_ntfs_blob(path).is_ok());
    }

    /// `ensure_uefi_ntfs_blob` over a transport serving the real
    /// official bytes: downloads into the cache, verifies, and
    /// reuses the cache on the second call without touching the
    /// network. Skipped when /tmp/uefi-ntfs.img is absent.
    #[test]
    fn ensure_uefi_ntfs_blob_downloads_and_reuses_cache() {
        use crate::net::{DownloadRequest, HttpResponse, HttpTransport};
        struct StaticTransport {
            body: Vec<u8>,
            calls: std::sync::atomic::AtomicUsize,
        }
        impl HttpTransport for StaticTransport {
            fn get(&self, _req: &DownloadRequest) -> Result<HttpResponse, String> {
                self.calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                Ok(HttpResponse {
                    status: 200,
                    headers: vec![("Content-Length".to_string(), self.body.len().to_string())],
                    body: self.body.clone(),
                })
            }
        }
        let real = std::path::Path::new("/tmp/uefi-ntfs.img");
        if !real.exists() {
            return;
        }
        let body = std::fs::read(real).unwrap();
        let t = StaticTransport {
            body,
            calls: std::sync::atomic::AtomicUsize::new(0),
        };
        let dir = tempfile::tempdir().unwrap();
        let cache = dir.path().join("files");
        let path = ensure_uefi_ntfs_blob(&t, &cache, "test", &mut |_, _| {}).unwrap();
        assert_eq!(path, cache.join("uefi-ntfs.img"));
        assert_eq!(
            uefi_ntfs_blob_status(&path),
            UefiNtfsBlobStatus::PresentVerified
        );
        assert_eq!(t.calls.load(std::sync::atomic::Ordering::SeqCst), 1);
        // Second call: cache hit, no network.
        let path2 = ensure_uefi_ntfs_blob(&t, &cache, "test", &mut |_, _| {}).unwrap();
        assert_eq!(path2, path);
        assert_eq!(t.calls.load(std::sync::atomic::Ordering::SeqCst), 1);
    }
}
