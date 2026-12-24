//! ISO (file-copy) mode (FR-10): the alternative to DD mode.
//!
//! DD mode (`write_dd`) copies the ISO image byte-for-byte onto the
//! disk. ISO mode instead partitions the disk, formats it, and copies
//! the ISO's **files** onto the formatted volume — the mode Rufus
//! uses for Windows installers, and the only mode in which the WUE
//! bypass options can be applied (via an injected `autounattend.xml`)
//! or a bad-block check can run first.
//!
//! Flow: safety gate → optional bad-block check → partition table
//! (GPT for UEFI, MBR for BIOS) → format (FAT32, or the NTFS path) →
//! copy every ISO file (streamed, 1 MiB chunks) → inject WUE files →
//! sync. Progress reports per file through the same [`Progress`]
//! shape the DD path uses (`current_file` = the file being copied).
//!
//! NTFS (FR-13): FAT32 cannot hold files ≥ 4 GiB, so a Windows ISO
//! with a big `install.wim` takes the UEFI:NTFS chain
//! ([`write_iso_mode_ntfs_with`]): the verified `uefi-ntfs.img`
//! bootloader + GPT layout + the Windows OS format path for the
//! NTFS data partition, then the ISO's files are copied onto the
//! NTFS volume. Off Windows — or without a verified blob or the
//! data partition's drive letter — NTFS mode is refused with
//! `NotSupported` and the exact reason, before anything is written.
//! See [`crate::format::uefi_ntfs_limits`] for the layout-only
//! limits.

use crate::badblocks::check_bad_blocks;
use crate::disk::{is_safe_target, Disk};
use crate::error::KalabootError;
use crate::format::{
    format_fat32_at, write_gpt, write_mbr, Fat32Writer, GptPartitionKind, FIRST_PARTITION_LBA,
    SECTOR_SIZE as FORMAT_SECTOR_SIZE,
};
use crate::iso::{analyse_iso, list_iso_files, IsoFileEntry};
use crate::write::Progress;
use crate::wue::{wue_inject_files, WueOptions};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use std::sync::atomic::AtomicBool;

/// How the image gets onto the disk.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WriteMode {
    /// Raw sector-by-sector copy of the whole image.
    #[default]
    Dd,
    /// Partition + format + copy the ISO's files (this module).
    Iso,
}

/// Filesystem for the ISO-mode partition.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum IsoFileSystem {
    /// FAT32 — the only filesystem ISO mode formats in this build.
    #[default]
    Fat32,
    /// NTFS — the UEFI:NTFS chain (see [`write_iso_mode_ntfs_with`]):
    /// verified `uefi-ntfs.img` + GPT layout + Windows OS format
    /// of the data partition. `write_iso_mode` without a blob
    /// refuses with the download instructions; pass the blob (and,
    /// on Windows, the data partition's drive letter) to
    /// `write_iso_mode_ntfs_with`.
    Ntfs,
}

/// Options for [`write_iso_mode`].
#[derive(Debug, Clone)]
pub struct IsoModeOptions {
    /// Volume label for the formatted partition (≤ 11 chars).
    pub volume_label: String,
    /// Filesystem for the partition. NTFS goes through the UEFI:NTFS
    /// chain — see [`write_iso_mode_ntfs_with`]; `write_iso_mode`
    /// alone refuses NTFS without a verified blob.
    pub file_system: IsoFileSystem,
    /// Windows User Experience bypass options (injected as
    /// `autounattend.xml` when any is enabled; Windows ISOs only).
    pub wue: WueOptions,
    /// Run the bad-block check (1 pass per `bad_block_passes`)
    /// before writing; aborts on any bad block.
    pub check_bad_blocks: bool,
    /// Passes for the bad-block check (1, 2 or 4).
    pub bad_block_passes: u32,
}

impl Default for IsoModeOptions {
    fn default() -> Self {
        IsoModeOptions {
            volume_label: "KALABOOT".to_string(),
            file_system: IsoFileSystem::Fat32,
            wue: WueOptions::default(),
            check_bad_blocks: false,
            bad_block_passes: 1,
        }
    }
}

/// Write `iso` onto `target` in ISO (file-copy) mode.
///
/// Refuses unsafe targets exactly like [`crate::write_dd`]. The
/// caller is responsible for the elevation pre-check
/// ([`crate::require_elevation_for_disk`]) and for confirming the
/// destructive warning — this function only does the write.
pub fn write_iso_mode(
    iso: &Path,
    target: &Disk,
    options: &IsoModeOptions,
    progress: &mut dyn FnMut(Progress),
    cancel: &AtomicBool,
) -> Result<(), KalabootError> {
    if !is_safe_target(target) {
        return Err(KalabootError::UnsafeTarget(format!(
            "refusing to write to disk {} ({}, {} bytes): not a removable non-system disk",
            target.index, target.name, target.size_bytes
        )));
    }
    let target_path = crate::disk::device_path(target);
    // NTFS ISO mode goes through the UEFI:NTFS chain (below):
    // verified bootloader + GPT layout + Windows OS format of the
    // data partition, then the ISO's files are copied onto the NTFS
    // volume. Off Windows (or without a blob / drive letter) it is
    // refused with the exact reason — before anything is written.
    if options.file_system == IsoFileSystem::Ntfs {
        return write_iso_mode_ntfs(iso, target, options, progress, cancel);
    }
    let info = analyse_iso(iso)?;
    let files = list_iso_files(iso)?;

    // FAT32 cannot hold a file of 4 GiB or more; a Windows ISO with a
    // big install.wim needs the UEFI:NTFS split (NTFS OS format path
    // + uefi-ntfs.img bootloader). Refuse plainly instead of writing
    // a stick that cannot boot.
    let big_file = files.iter().find(|f| f.size >= 0xFFFF_FFFF);
    if let Some(f) = big_file {
        return Err(KalabootError::NotSupported(format!(
            "ISO mode with FAT32 cannot copy {} ({} bytes, 4 GiB or more). \
             {}",
            f.path,
            f.size,
            crate::format::uefi_ntfs_limits()
        )));
    }
    let total_bytes: u64 = files.iter().map(|f| f.size).sum();
    let target_size = std::fs::metadata(&target_path)
        .map_err(|e| crate::error::io_with_path(e, &target_path))?
        .len();
    if total_bytes > target_size {
        return Err(KalabootError::NotSupported(format!(
            "ISO files need {total_bytes} bytes but the target holds {target_size}"
        )));
    }

    // Optional bad-block check first (FR-21): a failing stick is
    // refused before anything is written onto it.
    if options.check_bad_blocks {
        let report = check_bad_blocks(target, options.bad_block_passes, &mut |_, _| {}, cancel)?;
        if !report.is_clean() {
            return Err(KalabootError::NotSupported(format!(
                "bad-block check found {} bad bytes in {} range(s) — refusing to write to this disk",
                report.bad_bytes(),
                report.bad_ranges.len()
            )));
        }
    }

    // Partition table: GPT for UEFI, MBR for BIOS-only.
    let (part_start_lba, part_sectors) = if info.is_uefi_bootable {
        write_gpt(&target_path, GptPartitionKind::EfiSystem)?;
        let total_sectors = target_size / FORMAT_SECTOR_SIZE;
        // The GPT partition starts at the 1 MiB boundary (LBA 2048);
        // the filesystem must be formatted inside it, not at the
        // GPT first usable LBA (34), which lies before the partition.
        (
            FIRST_PARTITION_LBA,
            total_sectors - FIRST_PARTITION_LBA - 33,
        )
    } else {
        write_mbr(&target_path, 0x0C, true)?;
        // MBR boot code (P0 fix): the partition table alone leaves
        // bytes 0..446 zero, which cannot boot on BIOS. Rufus writes
        // the boot code after formatting (format.c WriteMBR). KalaBoot
        // has no ISO bootloader detection (img_report equivalent)
        // yet, so every BIOS ISO takes Rufus's fallback branch —
        // Windows 7 MBR, which chain-loads the active partition's
        // PBR. Syslinux/GRUB/ReactOS/KolibriOS selection needs that
        // detection first (see docs/p0-fixes-report.md).
        crate::mbr::write_mbr_boot_code_file(&target_path, crate::mbr::MbrKind::Win7)?;
        let total_sectors = target_size / FORMAT_SECTOR_SIZE;
        (FIRST_PARTITION_LBA, total_sectors - FIRST_PARTITION_LBA)
    };
    let part_offset = part_start_lba * FORMAT_SECTOR_SIZE;
    let part_size = part_sectors * FORMAT_SECTOR_SIZE;
    format_fat32_at(&target_path, part_offset, part_size, &options.volume_label)?;

    // Copy the ISO's files into the FAT32 partition.
    let mut writer = Fat32Writer::open(&target_path, part_offset)?;
    let started = std::time::Instant::now();
    let mut done: u64 = 0;
    copy_files(
        iso,
        &files,
        &mut writer,
        &mut done,
        total_bytes,
        progress,
        cancel,
    )?;
    // WUE (Windows ISOs only): inject autounattend.xml at the root.
    if info.is_windows {
        for (name, contents) in wue_inject_files(&options.wue) {
            let size = contents.len() as u64;
            writer.write_file_bytes(&name, &contents)?;
            done += size;
            progress(progress_for(&name, done, total_bytes + size, started));
        }
    }
    writer.sync()?;
    progress(progress_for("", total_bytes, total_bytes, started));
    Ok(())
}

/// Write `iso` onto `target` in ISO mode with NTFS (FR-13): the
/// UEFI:NTFS chain — verified `uefi-ntfs.img` bootloader + GPT
/// layout + the Windows OS format path for the data partition —
///
/// then the ISO's files are copied onto the NTFS volume. NTFS holds
/// files of any size, so the FAT32 4 GiB refusal does not apply.
/// This is the GUI's NTFS entry point: the blob comes from
/// [`crate::ntfs::ensure_uefi_ntfs_blob`] (download cache), and
/// `data_drive_letter` is the letter Windows assigned to the data
/// partition (found by rescanning volumes after the layout-only
/// run, [`crate::ntfs::write_uefi_ntfs_layout`]).
///
/// Refusal order (nothing is written to the target before the
/// failing step):
/// 1. No blob supplied, or the blob fails verification (wrong size /
///    SHA-256 / boot signature) → `NotSupported` with the exact
///    download instructions (URL + SHA-256).
/// 2. Not Windows → `NotSupported`: the OS format path cannot run.
/// 3. (Windows) No data-partition drive letter → `NotSupported`
///    naming the two-call contract (layout first, rescan volumes,
///    re-run with the letter).
pub fn write_iso_mode_ntfs_with(
    iso: &Path,
    target: &Disk,
    options: &IsoModeOptions,
    blob: Option<&Path>,
    data_drive_letter: Option<char>,
    progress: &mut dyn FnMut(Progress),
    cancel: &AtomicBool,
) -> Result<(), KalabootError> {
    use crate::ntfs::{uefi_ntfs_download_instructions, verify_uefi_ntfs_blob};
    // (1) The bootloader blob must be supplied and verified first.
    let Some(blob) = blob else {
        return Err(KalabootError::NotSupported(format!(
            "NTFS ISO mode needs the UEFI:NTFS bootloader (uefi-ntfs.img), which was not supplied. {}",
            uefi_ntfs_download_instructions(None)
        )));
    };
    verify_uefi_ntfs_blob(blob)?;
    // (2) The NTFS data partition is formatted through the Windows
    // OS format path, which does not exist off Windows.
    #[cfg(not(windows))]
    {
        let _ = (iso, target, options, data_drive_letter, progress, cancel);
        Err(KalabootError::NotSupported(
            "NTFS ISO mode needs Windows: the NTFS data partition is formatted through the \
             Windows OS format path (format.com / FormatEx), which is not available on this \
             platform. The UEFI:NTFS bootloader (uefi-ntfs.img) is verified and ready, but \
             the format step cannot run here. Pick FAT32, or use DD mode for this image."
                .to_string(),
        ))
    }
    #[cfg(windows)]
    {
        write_iso_mode_ntfs_windows(
            iso,
            target,
            options,
            blob,
            data_drive_letter,
            progress,
            cancel,
        )
    }
}

/// `write_iso_mode`'s NTFS branch: no blob is supplied through
/// `IsoModeOptions`, so this always refuses with the download
/// instructions (the blob travels via [`write_iso_mode_ntfs_with`]).
fn write_iso_mode_ntfs(
    iso: &Path,
    target: &Disk,
    options: &IsoModeOptions,
    progress: &mut dyn FnMut(Progress),
    cancel: &AtomicBool,
) -> Result<(), KalabootError> {
    write_iso_mode_ntfs_with(iso, target, options, None, None, progress, cancel)
}

/// Windows half of [`write_iso_mode_ntfs_with`]: layout + OS format
/// + file copy. The blob is already verified by the caller.
#[cfg(windows)]
fn write_iso_mode_ntfs_windows(
    iso: &Path,
    target: &Disk,
    options: &IsoModeOptions,
    blob: &Path,
    data_drive_letter: Option<char>,
    progress: &mut dyn FnMut(Progress),
    cancel: &AtomicBool,
) -> Result<(), KalabootError> {
    // (3) The data partition's drive letter must be known BEFORE
    // the layout is written: without it the chain cannot format,
    // and refusing after repartitioning would leave a half-done
    // stick. The GUI rescans volumes after a layout-only run to
    // find it (see ntfs::write_uefi_ntfs_layout).
    let Some(letter) = data_drive_letter else {
        return Err(KalabootError::NotSupported(
            "NTFS ISO mode needs the data partition's drive letter: Windows assigns it only after partitioning. Run the UEFI:NTFS layout first (ntfs::write_uefi_ntfs_layout), rescan volumes to find the data partition's letter, then run ISO mode again with that letter — the layout step is rewritten identically, then the data partition is formatted and the files are copied."
                .to_string(),
        ));
    };
    let info = analyse_iso(iso)?;
    let files = list_iso_files(iso)?;
    let total_bytes: u64 = files.iter().map(|f| f.size).sum();
    let target_path = crate::disk::device_path(target);
    let target_size = std::fs::metadata(&target_path)
        .map_err(|e| crate::error::io_with_path(e, &target_path))?
        .len();
    if total_bytes > target_size {
        return Err(KalabootError::NotSupported(format!(
            "ISO files need {total_bytes} bytes but the target holds {target_size}"
        )));
    }
    if options.check_bad_blocks {
        let report = check_bad_blocks(target, options.bad_block_passes, &mut |_, _| {}, cancel)?;
        if !report.is_clean() {
            return Err(KalabootError::NotSupported(format!(
                "bad-block check found {} bad bytes in {} range(s) — refusing to write to this disk",
                report.bad_bytes(),
                report.bad_ranges.len()
            )));
        }
    }
    // GPT layout + verified bootloader, then the OS format of the
    // data partition (NTFS holds files of any size, so the FAT32
    // 4 GiB refusal does not apply here).
    let split = crate::ntfs::write_uefi_ntfs_chain(
        &target_path,
        &options.volume_label,
        blob,
        &crate::ntfs::uefi_ntfs_manifest(),
        Some(letter),
    )?;
    if !split.bootloader_present || !split.data_ntfs_formatted {
        return Err(KalabootError::NotSupported(format!(
            "UEFI:NTFS chain finished in an unexpected state (bootloader_present={}, data_ntfs_formatted={}) — refusing to copy files onto a stick that may not boot",
            split.bootloader_present, split.data_ntfs_formatted
        )));
    }
    // Copy the ISO's files onto the NTFS volume via its drive letter.
    let root = std::path::PathBuf::from(format!("{letter}:\\"));
    let started = std::time::Instant::now();
    let mut done = copy_iso_files_to_dir(iso, &files, &root, total_bytes, progress, cancel)?;
    // WUE (Windows ISOs only): inject autounattend.xml at the root.
    if info.is_windows {
        for (name, contents) in wue_inject_files(&options.wue) {
            let size = contents.len() as u64;
            std::fs::write(root.join(&name), &contents)
                .map_err(|e| crate::error::io_with_path(e, &root.join(&name)))?;
            done += size;
            progress(progress_for(&name, done, total_bytes + size, started));
        }
    }
    progress(progress_for("", total_bytes, total_bytes, started));
    Ok(())
}

/// Copy the ISO's files into a directory tree — the NTFS volume
/// root on Windows (via its drive letter), a temp dir in tests.
/// Returns bytes copied. Unlike [`copy_files`] this writes plain
/// files with `std::fs`, because the target is a mounted NTFS
/// volume, not a FAT32 region.
//
// Only compiled where it is used: the Windows NTFS ISO-mode path
// (`write_iso_mode_ntfs_windows`) and the round-trip test below.
#[cfg(any(windows, test))]
fn copy_iso_files_to_dir(
    iso: &Path,
    files: &[IsoFileEntry],
    root: &Path,
    total_bytes: u64,
    progress: &mut dyn FnMut(Progress),
    cancel: &AtomicBool,
) -> Result<u64, KalabootError> {
    let mut iso_file = File::open(iso).map_err(|e| crate::error::io_with_path(e, iso))?;
    let started = std::time::Instant::now();
    let mut done: u64 = 0;
    for entry in files {
        if cancel.load(std::sync::atomic::Ordering::Relaxed) {
            return Err(KalabootError::Cancelled);
        }
        progress(progress_for(&entry.path, done, total_bytes, started));
        let dest = root.join(&entry.path);
        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent).map_err(|e| crate::error::io_with_path(e, parent))?;
        }
        iso_file
            .seek(SeekFrom::Start(entry.extent * crate::iso::SECTOR_SIZE))
            .map_err(KalabootError::Io)?;
        let mut reader = (&mut iso_file).take(entry.size);
        let mut out = File::create(&dest).map_err(|e| crate::error::io_with_path(e, &dest))?;
        std::io::copy(&mut reader, &mut out).map_err(KalabootError::Io)?;
        done += entry.size;
        progress(progress_for(&entry.path, done, total_bytes, started));
    }
    Ok(done)
}

fn progress_for(
    current_file: &str,
    done: u64,
    total: u64,
    started: std::time::Instant,
) -> Progress {
    let elapsed = started.elapsed().as_secs_f64();
    let bytes_per_sec = if elapsed > 0.0 {
        done as f64 / elapsed
    } else {
        0.0
    };
    Progress {
        bytes_done: done,
        total_bytes: total,
        bytes_per_sec,
        eta_secs: if bytes_per_sec > 0.0 && total > done {
            Some(((total - done) as f64 / bytes_per_sec).ceil() as u64)
        } else {
            None
        },
        current_file: current_file.to_string(),
        percent: if total > 0 {
            done as f32 / total as f32 * 100.0
        } else {
            100.0
        },
    }
}

fn copy_files(
    iso: &Path,
    files: &[IsoFileEntry],
    writer: &mut Fat32Writer,
    done: &mut u64,
    total_bytes: u64,
    progress: &mut dyn FnMut(Progress),
    cancel: &AtomicBool,
) -> Result<(), KalabootError> {
    let started = std::time::Instant::now();
    let mut iso_file = File::open(iso).map_err(|e| crate::error::io_with_path(e, iso))?;
    for entry in files {
        if cancel.load(std::sync::atomic::Ordering::Relaxed) {
            return Err(KalabootError::Cancelled);
        }
        progress(progress_for(&entry.path, *done, total_bytes, started));
        iso_file
            .seek(SeekFrom::Start(entry.extent * crate::iso::SECTOR_SIZE))
            .map_err(KalabootError::Io)?;
        let mut reader = (&mut iso_file).take(entry.size);
        // Stream through the take-reader: the writer consumes it
        // cluster by cluster, so the whole file is never in memory.
        writer.write_file(&entry.path, &mut reader, entry.size)?;
        *done += entry.size;
        progress(progress_for(&entry.path, *done, total_bytes, started));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::fat32_read_file;
    use crate::iso::test_iso::build_test_iso;

    fn test_disk(path: &Path) -> Disk {
        Disk {
            index: 99,
            name: path.to_string_lossy().into_owned(), // absolute → test hook
            size_bytes: 0,
            serial: "TEST".to_string(),
            removable: true,
            is_system: false,
            drive_letter: None,
            bus_type: "USB".to_string(),
        }
    }

    fn write_iso_and_target(dir: &Path) -> (std::path::PathBuf, std::path::PathBuf) {
        let iso = dir.join("test.iso");
        std::fs::write(&iso, build_test_iso()).unwrap();
        let target = dir.join("target.img");
        let f = File::create(&target).unwrap();
        f.set_len(128 * 1024 * 1024).unwrap();
        drop(f);
        (iso, target)
    }

    #[test]
    fn iso_mode_bios_writes_mbr_boot_code() {
        // P0 (100-agent run): ISO mode + MBR + BIOS left bytes 0..446
        // zero, so the stick could not boot. The MBR path must now
        // carry the Rufus fallback boot code (Windows 7 MBR).
        let dir = tempfile::tempdir().unwrap();
        let mut iso_bytes = build_test_iso();
        // Hide the EFI directory (last root record: sector 20,
        // offset 152 — dot 34 + dotdot 34 + SETUP.EXE 44 + SOURCES
        // 40). The ISO stays BIOS-bootable (El Torito x86 entry)
        // but is no longer UEFI-bootable, so ISO mode takes the MBR
        // path. A zero-length record stops the directory scan.
        iso_bytes[20 * 2048 + 152] = 0;
        let iso = dir.path().join("bios.iso");
        std::fs::write(&iso, &iso_bytes).unwrap();
        let info = analyse_iso(&iso).unwrap();
        assert!(info.is_bios_bootable);
        assert!(!info.is_uefi_bootable, "EFI dir must be hidden");
        let target = dir.path().join("target.img");
        let f = File::create(&target).unwrap();
        f.set_len(128 * 1024 * 1024).unwrap();
        drop(f);
        let disk = test_disk(&target);
        let cancel = AtomicBool::new(false);
        write_iso_mode(
            &iso,
            &disk,
            &IsoModeOptions::default(),
            &mut |_| {},
            &cancel,
        )
        .unwrap();
        let image = std::fs::read(&target).unwrap();
        let sector = &image[..512];
        assert_eq!(
            &sector[..440],
            &crate::mbr::MBR_WIN7,
            "sector 0 must carry the Windows 7 MBR boot code"
        );
        assert_eq!(sector[446], 0x80, "active flag must be set");
        assert_eq!(sector[450], 0x0C, "partition type must be FAT32 LBA");
        assert_eq!(sector[510], 0x55);
        assert_eq!(sector[511], 0xAA);
        assert_eq!(crate::mbr::analyze_mbr(sector), Some("Windows 7"));
        // The FAT32 partition at LBA 2048 still got its files.
        let offset = FIRST_PARTITION_LBA * FORMAT_SECTOR_SIZE;
        let setup = fat32_read_file(&target, offset, "SETUP.EXE").unwrap();
        assert_eq!(setup, vec![0u8; 4]);
    }

    #[test]
    fn iso_mode_copies_files_onto_fat32_partition() {
        let dir = tempfile::tempdir().unwrap();
        let (iso, target) = write_iso_and_target(dir.path());
        let disk = test_disk(&target);
        let cancel = AtomicBool::new(false);
        let mut seen_files = Vec::new();
        write_iso_mode(
            &iso,
            &disk,
            &IsoModeOptions::default(),
            &mut |p| {
                if !p.current_file.is_empty() {
                    seen_files.push(p.current_file.clone());
                }
            },
            &cancel,
        )
        .unwrap();
        // The GPT partition starts at LBA 2048 (1 MiB boundary).
        let offset = FIRST_PARTITION_LBA * FORMAT_SECTOR_SIZE;
        let setup = fat32_read_file(&target, offset, "SETUP.EXE").unwrap();
        assert_eq!(setup, vec![0u8; 4]);
        let wim = fat32_read_file(&target, offset, "SOURCES/INSTALL.WIM").unwrap();
        assert_eq!(wim, vec![0u8; 8]);
        let efi = fat32_read_file(&target, offset, "EFI/BOOT/BOOTX64.EFI").unwrap();
        assert_eq!(efi, vec![0u8; 8]);
        assert!(seen_files.iter().any(|f| f.contains("SETUP.EXE")));
    }

    #[test]
    fn iso_mode_with_wue_injects_autounattend_xml() {
        let dir = tempfile::tempdir().unwrap();
        let (iso, target) = write_iso_and_target(dir.path());
        let disk = test_disk(&target);
        let cancel = AtomicBool::new(false);
        let mut opts = IsoModeOptions::default();
        opts.wue.bypass_tpm_secure_boot_ram = true;
        opts.wue.local_account_username = "Jubayer".to_string();
        write_iso_mode(&iso, &disk, &opts, &mut |_| {}, &cancel).unwrap();
        let offset = FIRST_PARTITION_LBA * FORMAT_SECTOR_SIZE;
        let xml = fat32_read_file(&target, offset, "autounattend.xml").unwrap();
        let xml = String::from_utf8(xml).unwrap();
        assert!(xml.contains("BypassTPMCheck"));
        assert!(xml.contains("Jubayer"));
    }

    #[test]
    fn iso_mode_with_wue_disabled_injects_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let (iso, target) = write_iso_and_target(dir.path());
        let disk = test_disk(&target);
        let cancel = AtomicBool::new(false);
        write_iso_mode(
            &iso,
            &disk,
            &IsoModeOptions::default(),
            &mut |_| {},
            &cancel,
        )
        .unwrap();
        let offset = FIRST_PARTITION_LBA * FORMAT_SECTOR_SIZE;
        assert!(fat32_read_file(&target, offset, "autounattend.xml").is_err());
    }

    #[test]
    fn iso_mode_ntfs_is_refused_with_its_limit() {
        let dir = tempfile::tempdir().unwrap();
        let (iso, target) = write_iso_and_target(dir.path());
        let disk = test_disk(&target);
        let cancel = AtomicBool::new(false);
        let opts = IsoModeOptions {
            file_system: IsoFileSystem::Ntfs,
            ..Default::default()
        };
        let err = write_iso_mode(&iso, &disk, &opts, &mut |_| {}, &cancel).unwrap_err();
        let msg = format!("{err}");
        assert!(msg.contains("NTFS"), "{msg}");
        assert!(msg.contains("uefi-ntfs.img"), "{msg}");
    }

    #[test]
    fn iso_mode_ntfs_without_blob_gives_download_instructions() {
        // No blob at all: the refusal must name the official URL
        // and SHA-256 so the user can fetch it — no silent dead end.
        let dir = tempfile::tempdir().unwrap();
        let (iso, target) = write_iso_and_target(dir.path());
        let disk = test_disk(&target);
        let cancel = AtomicBool::new(false);
        let opts = IsoModeOptions {
            file_system: IsoFileSystem::Ntfs,
            ..Default::default()
        };
        let err = write_iso_mode(&iso, &disk, &opts, &mut |_| {}, &cancel).unwrap_err();
        let msg = format!("{err}");
        assert!(msg.contains(crate::ntfs::UEFI_NTFS_IMG_URL), "{msg}");
        assert!(msg.contains(crate::ntfs::UEFI_NTFS_IMG_SHA256), "{msg}");
        // And nothing was written to the target.
        assert!(std::fs::read(&target).unwrap().iter().all(|&b| b == 0));
    }

    #[test]
    fn iso_mode_ntfs_with_verified_blob_needs_windows_or_letter() {
        // The real official blob (downloaded to /tmp this session):
        // on Linux the chain stops at the OS format path; on
        // Windows it stops at the missing drive letter. Either way
        // the refusal names the missing piece. Skipped when the
        // blob file is absent.
        let real = std::path::Path::new("/tmp/uefi-ntfs.img");
        if !real.exists() {
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        let (iso, target) = write_iso_and_target(dir.path());
        let disk = test_disk(&target);
        let cancel = AtomicBool::new(false);
        let opts = IsoModeOptions {
            file_system: IsoFileSystem::Ntfs,
            ..Default::default()
        };
        let err =
            write_iso_mode_ntfs_with(&iso, &disk, &opts, Some(real), None, &mut |_| {}, &cancel)
                .unwrap_err();
        let msg = format!("{err}");
        #[cfg(not(windows))]
        assert!(msg.contains("Windows"), "{msg}");
        #[cfg(windows)]
        assert!(msg.contains("drive letter"), "{msg}");
        // Nothing was written to the target either way.
        assert!(std::fs::read(&target).unwrap().iter().all(|&b| b == 0));
    }

    #[test]
    fn iso_mode_ntfs_copy_files_to_dir_roundtrip() {
        // The NTFS file-copy half (plain std::fs into a directory
        // tree) works the same on every platform: this is what the
        // Windows path runs against the mounted NTFS volume.
        let dir = tempfile::tempdir().unwrap();
        let (iso, _target) = write_iso_and_target(dir.path());
        let files = list_iso_files(&iso).unwrap();
        let total: u64 = files.iter().map(|f| f.size).sum();
        let out = dir.path().join("ntfs-root");
        let cancel = AtomicBool::new(false);
        let copied =
            copy_iso_files_to_dir(&iso, &files, &out, total, &mut |_| {}, &cancel).unwrap();
        assert_eq!(copied, total);
        assert_eq!(std::fs::read(out.join("SETUP.EXE")).unwrap(), vec![0u8; 4]);
        assert_eq!(
            std::fs::read(out.join("SOURCES/INSTALL.WIM")).unwrap(),
            vec![0u8; 8]
        );
        assert_eq!(
            std::fs::read(out.join("EFI/BOOT/BOOTX64.EFI")).unwrap(),
            vec![0u8; 8]
        );
    }

    #[test]
    fn iso_mode_refuses_system_disk() {
        let dir = tempfile::tempdir().unwrap();
        let (iso, target) = write_iso_and_target(dir.path());
        let mut disk = test_disk(&target);
        disk.is_system = true;
        let cancel = AtomicBool::new(false);
        let err = write_iso_mode(
            &iso,
            &disk,
            &IsoModeOptions::default(),
            &mut |_| {},
            &cancel,
        )
        .unwrap_err();
        assert!(matches!(err, KalabootError::UnsafeTarget(_)));
    }

    #[test]
    fn iso_mode_long_names_roundtrip_via_lfn() {
        // A file whose name needs LFN entries must come back intact.
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("target.img");
        {
            let f = File::create(&target).unwrap();
            f.set_len(128 * 1024 * 1024).unwrap();
        }
        format_fat32_at(&target, 0, 128 * 1024 * 1024, "KALABOOT").unwrap();
        let mut w = Fat32Writer::open(&target, 0).unwrap();
        w.write_file_bytes("autounattend.xml", b"<unattend/>")
            .unwrap();
        w.write_file_bytes("my long file name.txt", b"hello")
            .unwrap();
        w.sync().unwrap();
        assert_eq!(
            fat32_read_file(&target, 0, "autounattend.xml").unwrap(),
            b"<unattend/>"
        );
        assert_eq!(
            fat32_read_file(&target, 0, "my long file name.txt").unwrap(),
            b"hello"
        );
        assert_eq!(
            fat32_read_file(&target, 0, "MY LONG FILE NAME.TXT").unwrap(),
            b"hello",
            "short-name lookup still finds the LFN file"
        );
    }
}
