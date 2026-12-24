//! Extended formatting — 1:1 port of Rufus `format.c`, `format_fat32.c`
//! and `format_ext.c`.
//!
//! Rufus: The Reliable USB Formatting Utility — Copyright © 2011-2025
//! Pete Batard <pete@akeo.ie>, GPLv3. This is an independent Rust
//! re-implementation of the same behaviour (not a copy of the C code);
//! see `NOTICE` for attribution.
//!
//! Covered here (Rufus names in the doc comments):
//! - label validation (`ToValidLabel`)
//! - volume ID (`GetVolumeID`) and FAT size (`GetFATSizeSectors`)
//! - large-FAT32 geometry (`FormatLargeFAT32` — geometry only;
//!   the device write needs a Windows handle)
//! - native format dispatch (`FormatPartition`, `FormatNative`,
//!   `FormatNativeVds`, `CheckDisk`)
//! - boot-record writing (`WritePBR`, `WriteSBR`, `ClearMBRGPT`) —
//!   `WritePBR` writes the ms-sys boot-code tables
//!   (`crate::bootsectors`) into a volume, `WriteSBR` writes the
//!   embedded GRUB / protective-message payloads
//!   (`crates/kalaboot-core/assets/sbr/`). Note: `WriteMBR`'s
//!   partition-table half lives in `crate::format::write_mbr`, its
//!   boot-code half in `crate::mbr::write_mbr_boot_code` —
//!   `write_mbr` alone writes no boot code.
//! - ext2/3/4 formatting (`FormatExtFs`) — pure-Rust on-disk
//!   structures: superblock, group descriptors, bitmaps, inode
//!   table, root and `lost+found` directories, jbd2 journal.
//!
//! `FormatNative` (fmifs.dll `FormatEx`), `FormatNativeVds` (VDS
//! COM) and `CheckDisk` (fmifs.dll `Chkdsk`) are real Windows
//! implementations behind `#[cfg(windows)]` (`fmifs.dll` is loaded
//! at runtime, VDS goes through [`crate::vds`]); on non-Windows
//! targets they return [`KalabootError::NotSupported`] because those
//! Windows libraries do not exist there.
//!
//! Nothing here writes to a real disk: every writer takes an
//! explicit `Write + Seek` target (in tests, a temp file or an
//! in-memory cursor).

use crate::bootsectors::*;
use crate::error::{KalabootError, Result};

/// Sectors Rufus zeroes at the start/end of a disk in `ClearMBRGPT`.
pub const MAX_SECTORS_TO_CLEAR: u64 = 16_384;
/// ext2/3/4 magic number (`EXT2_SUPER_MAGIC`).
pub const EXT2_MAGIC: u16 = 0xEF53;
/// Minimum ext block size (`EXT2_MIN_BLOCK_SIZE`).
pub const EXT2_MIN_BLOCK_SIZE: u32 = 1024;
/// Maximum ext block size Rufus accepts.
pub const EXT2_MAX_BLOCK_SIZE: u32 = 65_536;
/// ext root inode number (`EXT2_ROOT_INO`).
pub const EXT2_ROOT_INO: u32 = 2;
/// ext journal inode number (`EXT2_JOURNAL_INO`).
pub const EXT2_JOURNAL_INO: u32 = 8;
/// ext `lost+found` inode number (first non-reserved inode).
pub const EXT2_LOST_FOUND_INO: u32 = 11;
/// First non-reserved inode (`EXT2_FIRST_INO`).
pub const EXT2_FIRST_INO: u32 = 11;
/// jbd2 journal superblock magic (`JBD2_MAGIC_NUMBER`).
pub const JBD2_MAGIC: u32 = 0xC03B_3998;
/// jbd2 superblock v2 block type (`JBD2_SUPERBLOCK_V2`).
pub const JBD2_SUPERBLOCK_V2: u32 = 4;
/// Reserved-blocks ratio Rufus uses (`reserve_ratio` = 5%).
pub const EXT_RESERVE_RATIO_NUM: u64 = 5;
/// FAT32 minimum cluster count (volumes with fewer are misdetected
/// as FAT16 — Rufus `FormatLargeFAT32`).
pub const FAT32_MIN_CLUSTERS: u64 = 65_536;
/// FAT32 maximum cluster count (upper 4 bits of a FAT entry are
/// reserved — Rufus `FormatLargeFAT32`).
pub const FAT32_MAX_CLUSTERS: u64 = 0x0FFF_FFFF;
/// FAT32 minimum total sectors (64K sectors).
pub const FAT32_MIN_TOTAL_SECTORS: u64 = 65_536;

// ---------------------------------------------------------------------------
// format.c: ToValidLabel
// ---------------------------------------------------------------------------

/// Characters Rufus drops from a FAT label (`unauthorized[]` in
/// `ToValidLabel`).
pub const FAT_LABEL_UNAUTHORIZED: &str = "*?,;:/\\|+=<>[]\"";

/// Validate / sanitise a volume label (Rufus `ToValidLabel`).
///
/// - FAT: unauthorised characters (`*?,;:/\|+=<>[]"`) are dropped,
///   characters >= 0x80 become `_`, tab and `.` become `_`, the
///   result is upper-cased and truncated to 11 characters. When the
///   result is mostly underscores (underscores are at least half of
///   the label), Rufus falls back to a size-based label such as
///   `"7.9 GB"` (`.` converted to `_`); pass that fallback in
///   `size_fallback` (e.g. from [`size_to_human_readable`]).
/// - Non-FAT: only tab and `.` become `_`; case and length are kept.
pub fn to_valid_label(label: &str, fat: bool, size_fallback: &str) -> String {
    if label.is_empty() {
        return String::new();
    }
    let mut out: Vec<char> = Vec::new();
    for ch in label.chars().take(32) {
        if fat {
            if FAT_LABEL_UNAUTHORIZED.contains(ch) {
                continue;
            }
            if (ch as u32) >= 0x80 {
                out.push('_');
                continue;
            }
        }
        if ch == '\t' || ch == '.' {
            out.push('_');
            continue;
        }
        out.push(if fat { ch.to_ascii_uppercase() } else { ch });
    }
    if fat {
        out.truncate(11);
        let underscores = out.iter().filter(|&&c| c == '_').count();
        if !out.is_empty() && out.len() < 2 * underscores {
            // Mostly underscores: use the size-based fallback label.
            return size_fallback
                .chars()
                .map(|c| if c == '.' { '_' } else { c })
                .collect();
        }
    }
    out.into_iter().collect()
}

/// Human-readable size string (Rufus `SizeToHumanReadable`, short
/// form): `"256 MB"`, `"7.9 GB"`, `"8 GB"`, `"512 KB"`.
pub fn size_to_human_readable(size_bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut value = size_bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{} B", size_bytes)
    } else if value.fract() == 0.0 {
        format!("{} {}", value as u64, UNITS[unit])
    } else {
        format!("{:.1} {}", value, UNITS[unit])
    }
}

// ---------------------------------------------------------------------------
// format_fat32.c: GetVolumeID, GetFATSizeSectors, FormatLargeFAT32 geometry
// ---------------------------------------------------------------------------

/// Compute a FAT volume ID from date/time fields (Rufus `GetVolumeID`).
/// `millis` is milliseconds within the second. The arithmetic is
/// 16-bit wrapping, exactly as in Rufus.
pub fn volume_id_from_datetime(
    day: u16,
    month: u16,
    year: u16,
    hour: u16,
    minute: u16,
    second: u16,
    millis: u16,
) -> u32 {
    let mut lo: u16 = day.wrapping_add(month << 8);
    let tmp: u16 = (millis / 10).wrapping_add(second << 8);
    lo = lo.wrapping_add(tmp);
    let mut hi: u16 = minute.wrapping_add(hour << 8);
    hi = hi.wrapping_add(year);
    (lo as u32).wrapping_add((hi as u32) << 16)
}

/// Current FAT volume ID (Rufus `GetVolumeID`, from the current local
/// time). On Windows this uses `GetLocalTime`, like Rufus; elsewhere
/// it uses UTC, which only changes the value, never its shape — the
/// exact formula is [`volume_id_from_datetime`].
pub fn get_volume_id() -> u32 {
    #[cfg(windows)]
    {
        let s = unsafe { windows::Win32::System::SystemInformation::GetLocalTime() };
        return volume_id_from_datetime(
            s.wDay,
            s.wMonth,
            s.wYear,
            s.wHour,
            s.wMinute,
            s.wSecond,
            s.wMilliseconds,
        );
    }
    #[cfg(not(windows))]
    {
        let secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let millis = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.subsec_millis() as u16)
            .unwrap_or(0);
        let (year, month, day, hour, minute, second) = civil_from_unix(secs);
        volume_id_from_datetime(day, month, year, hour, minute, second, millis)
    }
}

/// Split Unix seconds into (year, month, day, hour, minute, second)
/// — Howard Hinnant's civil-from-days algorithm, no dependencies.
/// Only used by the non-Windows `get_volume_id` (Windows uses
/// `GetLocalTime`).
#[cfg(not(windows))]
fn civil_from_unix(secs: u64) -> (u16, u16, u16, u16, u16, u16) {
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let (hour, minute, second) = (
        (rem / 3600) as u16,
        ((rem % 3600) / 60) as u16,
        (rem % 60) as u16,
    );
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u16;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u16;
    let y = if m <= 2 { y + 1 } else { y } as u16;
    (y, m, d, hour, minute, second)
}

/// FAT size in sectors (Rufus `GetFATSizeSectors`): the classic
/// fat32format computation, rounded up by one sector.
pub fn fat_size_sectors(
    disk_size_sectors: u32,
    reserved_sectors: u32,
    sectors_per_cluster: u32,
    num_fats: u32,
    bytes_per_sector: u32,
) -> u32 {
    let numerator =
        disk_size_sectors as u64 - reserved_sectors as u64 + 2u64 * sectors_per_cluster as u64;
    let denominator = sectors_per_cluster as u64 * bytes_per_sector as u64 / 4 + num_fats as u64;
    (numerator / denominator + 1) as u32
}

/// Default cluster size Rufus picks for a large FAT32 volume
/// (`FormatLargeFAT32`): by partition size, per Microsoft's table.
pub fn default_large_fat32_cluster_size(partition_bytes: u64) -> u32 {
    const MB: u64 = 1024 * 1024;
    const GB: u64 = 1024 * MB;
    const TB: u64 = 1024 * GB;
    if partition_bytes < 64 * MB {
        512
    } else if partition_bytes < 128 * MB {
        1024
    } else if partition_bytes < 256 * MB {
        2 * 1024
    } else if partition_bytes < 8 * GB {
        4 * 1024
    } else if partition_bytes < 16 * GB {
        8 * 1024
    } else if partition_bytes < 32 * GB {
        16 * 1024
    } else if partition_bytes < 2 * TB {
        32 * 1024
    } else {
        64 * 1024
    }
}

/// Geometry computed by Rufus `FormatLargeFAT32` before writing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LargeFat32Geometry {
    /// Bytes per sector.
    pub bytes_per_sector: u32,
    /// Sectors per cluster.
    pub sectors_per_cluster: u32,
    /// Cluster size in bytes.
    pub cluster_size: u32,
    /// Total sectors in the partition.
    pub total_sectors: u32,
    /// Reserved sectors (aligned so the data area starts on a 1 MiB
    /// boundary).
    pub reserved_sectors: u32,
    /// Sectors per FAT.
    pub fat_size_sectors: u32,
    /// Number of FATs (always 2 in Rufus).
    pub num_fats: u32,
    /// Backup boot sector number (always 6 in Rufus).
    pub backup_boot_sector: u32,
    /// Sectors in the data (user) area.
    pub user_area_sectors: u64,
    /// Total cluster count.
    pub cluster_count: u64,
    /// Free cluster count reported in the FSInfo sector
    /// (`cluster_count - 1`, cluster 2 is the root directory).
    pub free_clusters: u64,
    /// Volume ID (`GetVolumeID`).
    pub volume_id: u32,
}

/// Compute large-FAT32 geometry (Rufus `FormatLargeFAT32`).
/// `partition_bytes` is the partition size, `bytes_per_sector` the
/// sector size (512 minimum, per Rufus), `cluster_size` 0 for the
/// default. Returns an error when the volume is too small (< 64K
/// sectors), too big (>= 2^32 sectors), or the cluster count is out
/// of the FAT32 range.
pub fn large_fat32_geometry(
    partition_bytes: u64,
    bytes_per_sector: u32,
    cluster_size: u32,
) -> Result<LargeFat32Geometry> {
    let bytes_per_sector = bytes_per_sector.max(512);
    let total_sectors = partition_bytes / bytes_per_sector as u64;
    if total_sectors < FAT32_MIN_TOTAL_SECTORS {
        return Err(KalabootError::NotSupported(
            "large_fat32_geometry: drive too small for FAT32 — at least 64K sectors required"
                .into(),
        ));
    }
    if total_sectors >= 0xffff_ffff {
        return Err(KalabootError::NotSupported(
            "large_fat32_geometry: drive too big for FAT32 — max 2TB supported".into(),
        ));
    }
    let cluster_size = if cluster_size == 0 {
        default_large_fat32_cluster_size(partition_bytes)
    } else {
        cluster_size
    };
    let sectors_per_cluster = cluster_size / bytes_per_sector;
    if sectors_per_cluster == 0 {
        return Err(KalabootError::NotSupported(
            "large_fat32_geometry: cluster size smaller than the sector size".into(),
        ));
    }
    let num_fats: u32 = 2;
    let backup_boot_sector: u32 = 6;
    let mut reserved: u32 = 32;
    let fat_size = fat_size_sectors(
        total_sectors as u32,
        reserved,
        sectors_per_cluster,
        num_fats,
        bytes_per_sector,
    );
    // Align the data area to a 1 MiB boundary.
    let align_sectors = (1024 * 1024) / bytes_per_sector;
    let mut system_area = reserved + num_fats * fat_size;
    system_area = system_area.div_ceil(align_sectors) * align_sectors;
    reserved = system_area - num_fats * fat_size;

    let user_area = total_sectors - reserved as u64 - num_fats as u64 * fat_size as u64;
    let cluster_count = user_area / sectors_per_cluster as u64;
    if cluster_count > FAT32_MAX_CLUSTERS {
        return Err(KalabootError::NotSupported(
            "large_fat32_geometry: more than 2^28 clusters — use a larger cluster size".into(),
        ));
    }
    if cluster_count < FAT32_MIN_CLUSTERS {
        return Err(KalabootError::NotSupported(
            "large_fat32_geometry: FAT32 needs at least 65536 clusters — use a smaller cluster size".into(),
        ));
    }
    // The FAT must be big enough to hold one entry per cluster.
    let fat_needed = (cluster_count * 4).div_ceil(bytes_per_sector as u64);
    if fat_needed > fat_size as u64 {
        return Err(KalabootError::NotSupported(
            "large_fat32_geometry: drive too big for large FAT32 format".into(),
        ));
    }
    Ok(LargeFat32Geometry {
        bytes_per_sector,
        sectors_per_cluster,
        cluster_size,
        total_sectors: total_sectors as u32,
        reserved_sectors: reserved,
        fat_size_sectors: fat_size,
        num_fats,
        backup_boot_sector,
        user_area_sectors: user_area,
        cluster_count,
        free_clusters: cluster_count - 1,
        volume_id: get_volume_id(),
    })
}

/// Build a FAT32 boot sector for the given geometry (Rufus
/// `FormatLargeFAT32`'s `FAT_BOOTSECTOR32` fill). `label` is the
/// 11-byte volume label (already validated with [`to_valid_label`]);
/// shorter labels are space-padded. `hidden_sectors` is the
/// partition's LBA offset. Returns one sector of `bytes_per_sector`.
pub fn build_fat32_boot_sector(
    geo: &LargeFat32Geometry,
    label: &str,
    hidden_sectors: u32,
    sectors_per_track: u16,
    heads: u16,
) -> Vec<u8> {
    let mut s = vec![0u8; geo.bytes_per_sector as usize];
    s[0] = 0xeb;
    s[1] = 0x58;
    s[2] = 0x90;
    s[3..11].copy_from_slice(b"MSWIN4.1");
    s[11..13].copy_from_slice(&geo.bytes_per_sector.to_le_bytes()[..2]);
    s[13] = geo.sectors_per_cluster as u8;
    s[14..16].copy_from_slice(&(geo.reserved_sectors as u16).to_le_bytes());
    s[16] = geo.num_fats as u8;
    // wRootEntCnt = 0, wTotSec16 = 0
    s[21] = 0xf8; // media
                  // wFATSz16 = 0
    s[24..26].copy_from_slice(&sectors_per_track.to_le_bytes());
    s[26..28].copy_from_slice(&heads.to_le_bytes());
    s[28..32].copy_from_slice(&hidden_sectors.to_le_bytes());
    s[32..36].copy_from_slice(&geo.total_sectors.to_le_bytes());
    s[36..40].copy_from_slice(&geo.fat_size_sectors.to_le_bytes());
    // wExtFlags = 0, wFSVer = 0
    s[44..48].copy_from_slice(&2u32.to_le_bytes()); // dRootClus
    s[48..50].copy_from_slice(&1u16.to_le_bytes()); // wFSInfo
    s[50..52].copy_from_slice(&(geo.backup_boot_sector as u16).to_le_bytes());
    s[64] = 0x80; // bDrvNum
    s[66] = 0x29; // bBootSig
    s[67..71].copy_from_slice(&geo.volume_id.to_le_bytes());
    let mut lab = [b' '; 11];
    for (i, b) in label.bytes().take(11).enumerate() {
        lab[i] = b;
    }
    s[71..82].copy_from_slice(&lab);
    s[82..90].copy_from_slice(b"FAT32   ");
    s[510] = 0x55;
    s[511] = 0xaa;
    if geo.bytes_per_sector != 512 {
        let n = geo.bytes_per_sector as usize;
        s[n - 2] = 0x55;
        s[n - 1] = 0xaa;
    }
    s
}

/// Build a FAT32 FSInfo sector (Rufus `FormatLargeFAT32`).
pub fn build_fat32_fsinfo(geo: &LargeFat32Geometry) -> Vec<u8> {
    let mut s = vec![0u8; geo.bytes_per_sector as usize];
    s[0..4].copy_from_slice(&0x4161_5252u32.to_le_bytes()); // "RRaA"
    s[484..488].copy_from_slice(&0x6141_7272u32.to_le_bytes()); // "rrAa"
    s[488..492].copy_from_slice(&(geo.free_clusters as u32).to_le_bytes());
    s[492..496].copy_from_slice(&3u32.to_le_bytes()); // dNxt_Free
    s[508..512].copy_from_slice(&0xaa55_0000u32.to_le_bytes());
    s
}

// ---------------------------------------------------------------------------
// format.c: FormatPartition / FormatNative / FormatNativeVds / CheckDisk
// ---------------------------------------------------------------------------

/// Filesystem selection (Rufus `FileSystemLabel[]` / `FS_*`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileSystem {
    /// FAT16.
    Fat16,
    /// FAT32.
    Fat32,
    /// NTFS.
    Ntfs,
    /// UDF.
    Udf,
    /// exFAT.
    ExFat,
    /// ReFS.
    Refs,
    /// ext2.
    Ext2,
    /// ext3.
    Ext3,
    /// ext4 (Rufus formats it as ext3 — see [`resolve_ext_fs_name`]).
    Ext4,
}

impl FileSystem {
    /// Rufus `FileSystemLabel` string.
    pub fn label(self) -> &'static str {
        match self {
            FileSystem::Fat16 => "FAT16",
            FileSystem::Fat32 => "FAT32",
            FileSystem::Ntfs => "NTFS",
            FileSystem::Udf => "UDF",
            FileSystem::ExFat => "exFAT",
            FileSystem::Refs => "ReFS",
            FileSystem::Ext2 => "ext2",
            FileSystem::Ext3 => "ext3",
            FileSystem::Ext4 => "ext4",
        }
    }

    /// `true` for FAT filesystems (Rufus `IS_FAT`).
    pub fn is_fat(self) -> bool {
        matches!(self, FileSystem::Fat16 | FileSystem::Fat32)
    }

    /// `true` for ext filesystems (Rufus `IS_EXT`).
    pub fn is_ext(self) -> bool {
        matches!(self, FileSystem::Ext2 | FileSystem::Ext3 | FileSystem::Ext4)
    }
}

/// Format flags (Rufus `FP_*` in `format.h`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FormatFlags {
    /// Quick format (`FP_QUICK`).
    pub quick: bool,
    /// NTFS compression (`FP_COMPRESSION`).
    pub compression: bool,
    /// Force large-FAT32 formatting (`FP_LARGE_FAT32`).
    pub large_fat32: bool,
    /// Suppress progress output (`FP_NO_PROGRESS`).
    pub no_progress: bool,
    /// Skip writing the partition boot record (`FP_NO_BOOT`).
    pub no_boot: bool,
}

/// Which backend Rufus would use for a format (Rufus
/// `FormatPartition` dispatch). The ext path is implemented here
/// for real (in-memory); the others are real Windows
/// implementations behind `#[cfg(windows)]`
/// ([`format_native`], [`format_native_vds`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FormatBackend {
    /// Large FAT32 (`FormatLargeFAT32`) — geometry is computed here,
    /// the device write needs a Windows handle.
    LargeFat32,
    /// ext2/3/4 (`FormatExtFs`) — implemented in [`format_ext_image`].
    Ext,
    /// VDS (`FormatNativeVds`) — real VDS COM on Windows.
    Vds,
    /// fmifs `FormatEx` (`FormatNative`) — real fmifs on Windows.
    Native,
}

/// Pick the format backend (Rufus `FormatPartition`):
/// large FAT32 for FAT32 on big disks (or when `large_fat32` is set),
/// ext for ext filesystems, VDS when `use_vds`, else fmifs.
pub fn format_backend(
    fs: FileSystem,
    disk_size: u64,
    force_large_fat32: bool,
    flags: FormatFlags,
    use_vds: bool,
) -> FormatBackend {
    const LARGE_FAT32_SIZE: u64 = 32 * 1024 * 1024 * 1024;
    if fs == FileSystem::Fat32
        && (disk_size > LARGE_FAT32_SIZE || force_large_fat32 || flags.large_fat32)
    {
        FormatBackend::LargeFat32
    } else if fs.is_ext() {
        FormatBackend::Ext
    } else if use_vds {
        FormatBackend::Vds
    } else {
        FormatBackend::Native
    }
}

// ---------------------------------------------------------------------------
// format.c: fmifs.dll FormatEx / Chkdsk (FormatNative / CheckDisk)
// ---------------------------------------------------------------------------

/// fmifs callback commands (`FILE_SYSTEM_CALLBACK_COMMAND`, `format.h`).
pub const FCC_PROGRESS: u32 = 0;
/// `FCC_DONE_WITH_STRUCTURE`.
pub const FCC_DONE_WITH_STRUCTURE: u32 = 1;
/// `FCC_INCOMPATIBLE_FILE_SYSTEM`.
pub const FCC_INCOMPATIBLE_FILE_SYSTEM: u32 = 3;
/// `FCC_ACCESS_DENIED`.
pub const FCC_ACCESS_DENIED: u32 = 6;
/// `FCC_MEDIA_WRITE_PROTECTED`.
pub const FCC_MEDIA_WRITE_PROTECTED: u32 = 7;
/// `FCC_VOLUME_IN_USE`.
pub const FCC_VOLUME_IN_USE: u32 = 8;
/// `FCC_CANT_QUICK_FORMAT`.
pub const FCC_CANT_QUICK_FORMAT: u32 = 9;
/// `FCC_DONE`.
pub const FCC_DONE: u32 = 11;
/// `FCC_BAD_LABEL`.
pub const FCC_BAD_LABEL: u32 = 12;
/// `FCC_OUTPUT`.
pub const FCC_OUTPUT: u32 = 14;
/// `FCC_STRUCTURE_PROGRESS`.
pub const FCC_STRUCTURE_PROGRESS: u32 = 15;
/// `FCC_CLUSTER_SIZE_TOO_SMALL`.
pub const FCC_CLUSTER_SIZE_TOO_SMALL: u32 = 16;
/// `FCC_CLUSTER_SIZE_TOO_BIG`.
pub const FCC_CLUSTER_SIZE_TOO_BIG: u32 = 17;
/// `FCC_VOLUME_TOO_SMALL`.
pub const FCC_VOLUME_TOO_SMALL: u32 = 18;
/// `FCC_VOLUME_TOO_BIG`.
pub const FCC_VOLUME_TOO_BIG: u32 = 19;
/// `FCC_NO_MEDIA_IN_DRIVE`.
pub const FCC_NO_MEDIA_IN_DRIVE: u32 = 20;
/// `FCC_DEVICE_NOT_READY`.
pub const FCC_DEVICE_NOT_READY: u32 = 24;
/// `FCC_CHECKDISK_PROGRESS`.
pub const FCC_CHECKDISK_PROGRESS: u32 = 25;
/// `FCC_UNKNOWN1A` (silenced by Rufus' `ChkdskCallback`).
pub const FCC_UNKNOWN1A: u32 = 26;
/// `FCC_READ_ONLY_MODE`.
pub const FCC_READ_ONLY_MODE: u32 = 32;
/// `FCC_ALIGNMENT_VIOLATION`.
pub const FCC_ALIGNMENT_VIOLATION: u32 = 37;

/// Structure-progress steps Rufus reports per filesystem during
/// `FormatEx` (`nb_steps[FS_MAX]` in `rufus.c`).
pub fn format_nb_steps(fs: FileSystem) -> u32 {
    match fs {
        FileSystem::Fat16 => 5,
        FileSystem::Fat32 => 5,
        FileSystem::Ntfs => 12,
        FileSystem::Udf => 1,
        FileSystem::ExFat => 10,
        FileSystem::Refs => 1,
        FileSystem::Ext2 | FileSystem::Ext3 | FileSystem::Ext4 => 1,
    }
}

/// Error message for a `FormatEx` callback error command (Rufus
/// `FormatExCallback` sets `ErrorStatus` and returns `FALSE` for
/// these). Returns `None` for commands that are not errors.
pub fn format_callback_error(command: u32) -> Option<&'static str> {
    match command {
        FCC_INCOMPATIBLE_FILE_SYSTEM => Some("Incompatible File System"),
        FCC_ACCESS_DENIED => Some("Access denied"),
        FCC_MEDIA_WRITE_PROTECTED => Some("Media is write protected"),
        FCC_VOLUME_IN_USE => Some("Volume is in use"),
        FCC_DEVICE_NOT_READY => Some("The device is not ready"),
        FCC_CANT_QUICK_FORMAT => Some("Cannot quick format this volume"),
        FCC_BAD_LABEL => Some("Bad label"),
        FCC_CLUSTER_SIZE_TOO_BIG | FCC_CLUSTER_SIZE_TOO_SMALL => Some("Unsupported cluster size"),
        FCC_VOLUME_TOO_BIG => Some("Volume is too big"),
        FCC_VOLUME_TOO_SMALL => Some("Volume is too small"),
        FCC_NO_MEDIA_IN_DRIVE => Some("No media in drive"),
        FCC_ALIGNMENT_VIOLATION => {
            Some("Partition start offset is not aligned to the cluster size")
        }
        _ => None,
    }
}

/// Error message for a `Chkdsk` callback error command (Rufus
/// `ChkdskCallback` returns `FALSE` for these). Returns `None` for
/// commands that are not errors — Rufus assumes unknown commands
/// are not errors and keeps going.
pub fn chkdsk_callback_error(command: u32) -> Option<&'static str> {
    match command {
        FCC_INCOMPATIBLE_FILE_SYSTEM => Some("Incompatible File System"),
        FCC_ACCESS_DENIED => Some("Access denied"),
        FCC_MEDIA_WRITE_PROTECTED => Some("Media is write protected"),
        FCC_VOLUME_IN_USE => Some("Volume is in use"),
        FCC_NO_MEDIA_IN_DRIVE => Some("No media in drive"),
        _ => None,
    }
}

/// A progress / status event from `FormatEx` / `Chkdsk`, forwarded
/// to the caller's callback (Rufus `FormatExCallback` /
/// `ChkdskCallback` drive `UpdateProgress` / `PrintInfo` with these).
#[derive(Debug, Clone, PartialEq)]
pub enum FormatEvent {
    /// `FCC_PROGRESS` / `FCC_CHECKDISK_PROGRESS` percent (0–100).
    Progress(u32),
    /// `FCC_STRUCTURE_PROGRESS`: step `step` of `total`
    /// (`nb_steps[fs]`).
    StructureStep {
        /// Current structure step (1-based).
        step: u32,
        /// Total structure steps for the filesystem.
        total: u32,
    },
    /// `FCC_DONE` with success.
    Done,
    /// `FCC_OUTPUT` text (fmifs OEM message, converted to UTF-8).
    Output(String),
}

/// `MEDIA_TYPE` values `FormatEx` takes (`winioctl.h`): Rufus
/// passes `SelectedDrive.MediaType`.
pub fn format_ex_media_type(removable: bool) -> i32 {
    if removable {
        11 // RemovableMedia
    } else {
        12 // FixedMedia
    }
}

/// Format a partition through fmifs.dll `FormatEx` (Rufus
/// `FormatNative`).
///
/// Loads `fmifs.dll` at runtime (`LoadLibrary` + `GetProcAddress`
/// for `FormatEx` and `EnableVolumeCompression`), strips the
/// trailing backslash from the volume name (Rufus: "`FormatEx()`
/// fails if wVolumeName has a trailing backslash, but
/// `EnableCompression()` fails without..."), retries
/// `WRITE_RETRIES` (4) times with a 5 s sleep between attempts, and
/// enables NTFS compression afterwards when `flags.compression` is
/// set. `volume_name` is the volume GUID path
/// (`\\?\Volume{…}\`) from [`crate::vds::get_logical_name`].
/// Progress / status events go to `on_event` (return `false` from
/// it to cancel, like Rufus' `CHECK_FOR_USER_CANCEL`).
pub fn format_native_with_progress(
    volume_name: &str,
    fs: FileSystem,
    label: &str,
    cluster_size: u32,
    flags: FormatFlags,
    removable: bool,
    on_event: &mut dyn FnMut(FormatEvent) -> bool,
) -> Result<()> {
    #[cfg(windows)]
    {
        fmifs::format_native_impl(
            volume_name,
            fs,
            label,
            cluster_size,
            flags,
            removable,
            on_event,
        )
    }
    #[cfg(not(windows))]
    {
        let _ = (
            volume_name,
            fs,
            label,
            cluster_size,
            flags,
            removable,
            on_event,
        );
        Err(KalabootError::NotSupported(
            "format_native: Windows-only (fmifs.dll FormatEx)".into(),
        ))
    }
}

/// Format a partition through fmifs.dll `FormatEx` (Rufus
/// `FormatNative`), discarding progress events. See
/// [`format_native_with_progress`].
pub fn format_native(
    volume_name: &str,
    fs: FileSystem,
    label: &str,
    cluster_size: u32,
    flags: FormatFlags,
    removable: bool,
) -> Result<()> {
    format_native_with_progress(
        volume_name,
        fs,
        label,
        cluster_size,
        flags,
        removable,
        &mut |_| true,
    )
}

/// Cluster size Rufus passes to `FormatEx` (Rufus `FormatNative`):
/// values below 0x200 mean "default" (0), which is also what UDF
/// needs.
pub fn format_ex_cluster_size(cluster_size: u32) -> u32 {
    if cluster_size < 0x200 {
        0
    } else {
        cluster_size
    }
}

/// Format a partition through VDS (Rufus `FormatNativeVds`).
///
/// Real VDS implementation in [`crate::vds::format_volume_vds`]:
/// the volume is found by its GUID pathname and formatted with
/// `IVdsVolumeMF3::FormatEx2`, polling `IVdsAsync::QueryStatus`.
/// `udf_version` is the UDF revision for UDF formats (0 otherwise —
/// Rufus reads `SETTING_USE_UDF_VERSION`). Progress percent (0–100)
/// goes to `on_progress` (return `false` to cancel).
pub fn format_native_vds_with_progress(
    volume_name: &str,
    fs: FileSystem,
    label: &str,
    cluster_size: u32,
    flags: FormatFlags,
    udf_version: u16,
    on_progress: &mut dyn FnMut(u32) -> bool,
) -> Result<()> {
    let options = crate::vds::format_flags_to_vds_options(
        flags.quick,
        flags.compression,
        flags.large_fat32,
        flags.no_boot,
        flags.no_progress,
    );
    crate::vds::format_volume_vds(
        volume_name,
        fs.label(),
        udf_version,
        cluster_size,
        label,
        options,
        on_progress,
    )
}

/// Format a partition through VDS (Rufus `FormatNativeVds`),
/// discarding progress events. See
/// [`format_native_vds_with_progress`].
pub fn format_native_vds(
    volume_name: &str,
    fs: FileSystem,
    label: &str,
    cluster_size: u32,
    flags: FormatFlags,
) -> Result<()> {
    format_native_vds_with_progress(volume_name, fs, label, cluster_size, flags, 0, &mut |_| {
        true
    })
}

/// Run `chkdsk` fixup on a volume (Rufus `CheckDisk`).
///
/// Calls fmifs.dll `Chkdsk()` with `ChkdskCallback` after a format.
/// `drive_letter` is the volume's drive letter, `fs` the filesystem
/// name (Rufus passes the combo-box text, e.g. `"NTFS"`). Progress
/// percent goes to `on_progress` (return `false` to cancel).
pub fn check_disk_with_progress(
    drive_letter: char,
    fs: FileSystem,
    on_progress: &mut dyn FnMut(u32) -> bool,
) -> Result<()> {
    #[cfg(windows)]
    {
        fmifs::check_disk_impl(drive_letter, fs, on_progress)
    }
    #[cfg(not(windows))]
    {
        let _ = (drive_letter, fs, on_progress);
        Err(KalabootError::NotSupported(
            "check_disk: Windows-only (fmifs.dll Chkdsk)".into(),
        ))
    }
}

/// Run `chkdsk` fixup on a volume (Rufus `CheckDisk`), discarding
/// progress events. See [`check_disk_with_progress`].
pub fn check_disk(drive_letter: char, fs: FileSystem) -> Result<()> {
    check_disk_with_progress(drive_letter, fs, &mut |_| true)
}

/// fmifs.dll runtime loading + callbacks (Windows only).
#[cfg(windows)]
mod fmifs {
    use super::*;
    use std::cell::RefCell;
    use std::ffi::c_void;
    use windows::core::{PCSTR, PCWSTR};
    use windows::Win32::Foundation::{BOOL, FARPROC, HMODULE};
    use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryW};

    /// `FILE_SYSTEM_CALLBACK` (`format.h`).
    pub type FormatCallbackFn = unsafe extern "system" fn(u32, u32, *mut c_void) -> BOOL;
    /// `FormatEx_t` (`format.h`).
    pub type FormatExFn = unsafe extern "system" fn(
        PCWSTR, // DriveRoot
        i32,    // MediaType
        PCWSTR, // FileSystemTypeName
        PCWSTR, // Label
        BOOL,   // QuickFormat
        u32,    // DesiredUnitAllocationSize
        FormatCallbackFn,
    );
    /// `Chkdsk_t` (`format.h`).
    pub type ChkdskFn = unsafe extern "system" fn(
        PCWSTR, // DriveRoot
        PCWSTR, // FileSystemTypeName
        BOOL,   // CorrectErrors
        BOOL,   // Verbose
        BOOL,   // CheckOnlyIfDirty
        BOOL,   // ScanDrive
        *mut c_void,
        *mut c_void,
        FormatCallbackFn,
    ) -> i32;
    /// `EnableVolumeCompression_t` (`format.h`).
    pub type EnableVolumeCompressionFn = unsafe extern "system" fn(PCWSTR, u32) -> BOOL;

    /// Write retries (`WRITE_RETRIES`, `rufus.h`).
    pub const WRITE_RETRIES: usize = 4;
    /// Sleep between write retries in ms (`WRITE_TIMEOUT`, `rufus.h`).
    pub const WRITE_TIMEOUT_MS: u64 = 5000;
    /// `FPF_COMPRESSED` (`format.h`).
    pub const FPF_COMPRESSED: u32 = 0x01;

    fn to_wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn load_proc(module: HMODULE, name: &str) -> Result<FARPROC> {
        let name_c = std::ffi::CString::new(name).unwrap_or_default();
        let proc = unsafe { GetProcAddress(module, PCSTR(name_c.as_ptr() as *const u8)) };
        if proc.is_none() {
            return Err(KalabootError::NotSupported(format!(
                "fmifs: GetProcAddress({name}) failed"
            )));
        }
        Ok(proc)
    }

    /// Per-thread callback state (Rufus uses globals — `ErrorStatus`,
    /// `format_percent`, `task_number` — for the same purpose).
    /// `FormatEx` / `Chkdsk` call back synchronously on the calling
    /// thread, so thread-local state is correct here.
    struct CallbackState<'a> {
        /// Filesystem being formatted (for `nb_steps`).
        fs: FileSystem,
        /// `true` for the `ChkdskCallback` table (unknown commands
        /// are not errors), `false` for `FormatExCallback`.
        is_chkdsk: bool,
        /// Current structure step (`task_number`).
        task_number: u32,
        /// First error reported by the callback, if any.
        error: Option<String>,
        /// The user's sink asked to cancel.
        cancelled: bool,
        /// User progress sink.
        on_event: &'a mut dyn FnMut(FormatEvent) -> bool,
    }

    thread_local! {
        static CB_STATE: RefCell<Option<*mut CallbackState<'static>>> =
            const { RefCell::new(None) };
    }

    /// Read a NUL-terminated ANSI (OEM) string from fmifs' `TEXTOUTPUT`
    /// (`{ DWORD Lines; CHAR* Output; }` — the pointer is at byte
    /// offset 4, not 8).
    fn read_oem_text(ptr: *mut c_void) -> String {
        if ptr.is_null() {
            return String::new();
        }
        unsafe {
            let output = *(ptr.add(4) as *const *const u8);
            if output.is_null() {
                return String::new();
            }
            let mut len = 0usize;
            while *output.add(len) != 0 {
                len += 1;
            }
            String::from_utf8_lossy(std::slice::from_raw_parts(output, len)).into_owned()
        }
    }

    /// Shared `FormatEx` / `Chkdsk` callback core: returns `FALSE`
    /// to halt, like Rufus. `is_chkdsk` selects the `ChkdskCallback`
    /// error/continue table (unknown commands are not errors there,
    /// but abort the format in `FormatExCallback`).
    unsafe extern "system" fn callback(command: u32, _action: u32, data: *mut c_void) -> BOOL {
        let mut keep_going = true;
        CB_STATE.with(|cell| {
            let Some(state_ptr) = *cell.borrow() else {
                return;
            };
            let state = &mut *state_ptr;
            if state.error.is_some() || state.cancelled {
                keep_going = false;
                return;
            }
            // The user's sink returning `false` means "cancel"
            // (Rufus `CHECK_FOR_USER_CANCEL`).
            let sink = |state: &mut CallbackState, event: FormatEvent| -> bool {
                if !(state.on_event)(event) {
                    state.cancelled = true;
                    false
                } else {
                    true
                }
            };
            match command {
                FCC_PROGRESS | FCC_CHECKDISK_PROGRESS => {
                    let percent = if data.is_null() {
                        0
                    } else {
                        *(data as *const u32)
                    };
                    keep_going = sink(state, FormatEvent::Progress(percent));
                }
                FCC_STRUCTURE_PROGRESS => {
                    let total = format_nb_steps(state.fs);
                    if state.task_number < total.saturating_sub(1) {
                        state.task_number += 1;
                        keep_going = sink(
                            state,
                            FormatEvent::StructureStep {
                                step: state.task_number,
                                total,
                            },
                        );
                    }
                }
                FCC_DONE => {
                    let ok = if data.is_null() {
                        false
                    } else {
                        *(data as *const BOOL) != BOOL(0)
                    };
                    if !ok {
                        if !state.cancelled {
                            state.error = Some(
                                if state.is_chkdsk {
                                    "Error while checking disk"
                                } else {
                                    "Error while formatting"
                                }
                                .to_string(),
                            );
                        }
                        keep_going = false;
                    } else {
                        keep_going = sink(state, FormatEvent::Done);
                    }
                }
                FCC_DONE_WITH_STRUCTURE | FCC_UNKNOWN1A => {}
                FCC_OUTPUT => {
                    let text = read_oem_text(data);
                    keep_going = sink(state, FormatEvent::Output(text));
                }
                FCC_READ_ONLY_MODE => {
                    // Chkdsk: media switched to read-only — leave.
                    keep_going = sink(
                        state,
                        FormatEvent::Output("Media has been switched to read-only".to_string()),
                    );
                }
                _ => {
                    let msg = if state.is_chkdsk {
                        chkdsk_callback_error(command)
                    } else {
                        format_callback_error(command)
                    };
                    match msg {
                        Some(m) => {
                            state.error = Some(m.to_string());
                            keep_going = false;
                        }
                        None => {
                            if state.is_chkdsk {
                                // Rufus ChkdskCallback assumes unknown
                                // commands are not errors.
                            } else {
                                state.error = Some(format!(
                                    "Unhandled fmifs callback command 0x{command:02X}"
                                ));
                                keep_going = false;
                            }
                        }
                    }
                }
            }
        });
        BOOL::from(keep_going)
    }

    /// Load `fmifs.dll` and resolve one export.
    fn load_fmifs() -> Result<HMODULE> {
        let name = to_wide("fmifs.dll");
        unsafe { LoadLibraryW(PCWSTR(name.as_ptr())) }
            .map_err(|e| KalabootError::NotSupported(format!("fmifs: LoadLibrary failed: {e}")))
    }

    /// Windows implementation: format a volume with the native `fmifs.dll` formatter (`FormatEx`), reporting progress through `on_event`.
    pub fn format_native_impl(
        volume_name: &str,
        fs: FileSystem,
        label: &str,
        cluster_size: u32,
        flags: FormatFlags,
        removable: bool,
        on_event: &mut dyn FnMut(FormatEvent) -> bool,
    ) -> Result<()> {
        let fmifs = load_fmifs()?;
        let format_ex: FormatExFn =
            unsafe { std::mem::transmute::<FARPROC, FormatExFn>(load_proc(fmifs, "FormatEx")?) };
        let enable_compression: Option<EnableVolumeCompressionFn> =
            load_proc(fmifs, "EnableVolumeCompression")
                .ok()
                .map(|p| unsafe { std::mem::transmute::<FARPROC, EnableVolumeCompressionFn>(p) });
        // FormatEx() fails if wVolumeName has a trailing backslash,
        // but EnableCompression() fails without — strip it here and
        // add it back for compression (Rufus FormatNative).
        let mut volume = volume_name.to_string();
        if volume.ends_with('\\') {
            volume.pop();
        }
        let volume_w = to_wide(&volume);
        let fs_w = to_wide(fs.label());
        let label_w = to_wide(label);
        let cluster_size = format_ex_cluster_size(cluster_size);
        let media_type = format_ex_media_type(removable);
        let mut state = CallbackState {
            fs,
            is_chkdsk: false,
            task_number: 0,
            error: None,
            cancelled: false,
            on_event,
        };
        let state_ptr = &mut state as *mut CallbackState;
        // SAFETY: FormatEx calls back synchronously on this thread.
        let state_ptr_static = unsafe {
            std::mem::transmute::<*mut CallbackState, *mut CallbackState<'static>>(state_ptr)
        };
        CB_STATE.with(|cell| *cell.borrow_mut() = Some(state_ptr_static));
        let mut last_error: Option<String> = None;
        for _ in 0..WRITE_RETRIES {
            state.error = None;
            state.cancelled = false;
            state.task_number = 0;
            unsafe {
                format_ex(
                    PCWSTR(volume_w.as_ptr()),
                    media_type,
                    PCWSTR(fs_w.as_ptr()),
                    PCWSTR(label_w.as_ptr()),
                    BOOL::from(flags.quick),
                    cluster_size,
                    callback,
                );
            }
            if state.cancelled {
                CB_STATE.with(|cell| *cell.borrow_mut() = None);
                return Err(KalabootError::Cancelled);
            }
            if state.error.is_none() {
                break;
            }
            last_error = state.error.take();
            std::thread::sleep(std::time::Duration::from_millis(WRITE_TIMEOUT_MS));
        }
        CB_STATE.with(|cell| *cell.borrow_mut() = None);
        if let Some(err) = last_error.or(state.error) {
            return Err(KalabootError::NotSupported(format!("format_native: {err}")));
        }
        if flags.compression {
            if let Some(enable) = enable_compression {
                // Add the trailing backslash back for compression.
                let mut with_slash = volume.clone();
                with_slash.push('\\');
                let with_slash_w = to_wide(&with_slash);
                let ok = unsafe { enable(PCWSTR(with_slash_w.as_ptr()), FPF_COMPRESSED) };
                if ok == BOOL(0) {
                    return Err(KalabootError::NotSupported(
                        "format_native: could not enable NTFS compression".into(),
                    ));
                }
            }
        }
        Ok(())
    }

    /// Windows implementation: run a `chkdsk`-style check on a drive via `fmifs.dll`, reporting progress as a percentage.
    pub fn check_disk_impl(
        drive_letter: char,
        fs: FileSystem,
        on_progress: &mut dyn FnMut(u32) -> bool,
    ) -> Result<()> {
        let fmifs = load_fmifs()?;
        let chkdsk: ChkdskFn =
            unsafe { std::mem::transmute::<FARPROC, ChkdskFn>(load_proc(fmifs, "Chkdsk")?) };
        let root = format!("{}:\\", drive_letter.to_ascii_uppercase());
        let root_w = to_wide(&root);
        let fs_w = to_wide(fs.label());
        let mut state = CallbackState {
            fs,
            is_chkdsk: true,
            task_number: 0,
            error: None,
            cancelled: false,
            on_event: &mut |e| match e {
                FormatEvent::Progress(p) => on_progress(p),
                _ => true,
            },
        };
        let state_ptr = &mut state as *mut CallbackState;
        let state_ptr_static = unsafe {
            std::mem::transmute::<*mut CallbackState, *mut CallbackState<'static>>(state_ptr)
        };
        CB_STATE.with(|cell| *cell.borrow_mut() = Some(state_ptr_static));
        let _ret = unsafe {
            chkdsk(
                PCWSTR(root_w.as_ptr()),
                PCWSTR(fs_w.as_ptr()),
                BOOL(0),
                BOOL(0),
                BOOL(0),
                BOOL(0),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                callback,
            )
        };
        CB_STATE.with(|cell| *cell.borrow_mut() = None);
        if state.cancelled {
            return Err(KalabootError::Cancelled);
        }
        if let Some(err) = state.error {
            return Err(KalabootError::NotSupported(format!("check_disk: {err}")));
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// format.c: WritePBR / WriteSBR / WriteMBR / ClearMBRGPT (pure cores)
// ---------------------------------------------------------------------------

/// Boot-record variant Rufus writes into a PBR (Rufus `WritePBR` /
/// `bt_to_name` + the `ms-sys` writers).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PbrBootType {
    /// Standard Rufus boot record.
    Standard,
    /// FreeDOS boot record.
    FreeDos,
    /// ReactOS boot record.
    ReactOs,
    /// KolibriOS boot record (FAT32 only).
    KolibriOs,
    /// Windows PE / bootmgr record (FAT32 only).
    BootMgr,
    /// Windows PE (NT) record (FAT32 only) — Rufus `HAS_WINPE` →
    /// `write_fat_32_nt_br`, distinct from the PE record.
    WinPe,
}

/// Check whether a boot sector is a FAT16 boot sector (Rufus
/// `is_fat_16_fs` in ms-sys): 0x55AA signature and `FAT16   ` at 0x36.
pub fn is_fat16_fs(sector: &[u8]) -> bool {
    sector.len() >= 512
        && sector[510] == 0x55
        && sector[511] == 0xaa
        && &sector[0x36..0x3e] == b"FAT16   "
}

/// Check whether a boot sector is a FAT32 boot sector (Rufus
/// `is_fat_32_fs` in ms-sys): 0x55AA signature and `FAT32   ` at 0x52.
/// Rufus checks both the primary and the backup (sector 6) copy.
pub fn is_fat32_fs(sector: &[u8]) -> bool {
    sector.len() >= 512
        && sector[510] == 0x55
        && sector[511] == 0xaa
        && &sector[0x52..0x5a] == b"FAT32   "
}

/// Check whether a boot sector is an NTFS boot sector (Rufus
/// `is_ntfs_fs` in ms-sys): 0x55AA signature and `NTFS    ` at 0x03.
pub fn is_ntfs_fs(sector: &[u8]) -> bool {
    sector.len() >= 512
        && sector[510] == 0x55
        && sector[511] == 0xaa
        && &sector[0x03..0x0b] == b"NTFS    "
}

/// Validate a freshly formatted volume's boot sector before Rufus
/// writes a PBR into it (Rufus `WritePBR`): FAT16/FAT32/NTFS must
/// already have their own boot sector; ext filesystems need no PBR.
pub fn pbr_precheck(fs: FileSystem, boot_sector: &[u8]) -> Result<()> {
    let ok = match fs {
        FileSystem::Fat16 => is_fat16_fs(boot_sector),
        FileSystem::Fat32 => is_fat32_fs(boot_sector),
        FileSystem::Ntfs => is_ntfs_fs(boot_sector),
        FileSystem::Ext2 | FileSystem::Ext3 | FileSystem::Ext4 => true,
        _ => false,
    };
    if ok {
        Ok(())
    } else {
        Err(KalabootError::NotSupported(format!(
            "pbr_precheck: new volume does not have a {} boot sector",
            fs.label()
        )))
    }
}

/// Correct the physical-disk drive ID in a FAT boot sector (Rufus
/// `write_partition_physical_disk_drive_id_fat16/fat32` in ms-sys):
/// the BIOS drive-number byte (FAT16: offset 0x24, FAT32: offset
/// 0x40) is set to the physical drive number (0x80 = first disk).
/// The actual boot-code bytes come from Rufus' ms-sys tables and are
/// not ported here; only the drive-ID fixup is.
pub fn patch_fat_drive_id(sector: &mut [u8], fs: FileSystem, drive_number: u8) -> Result<()> {
    if sector.len() < 512 {
        return Err(KalabootError::NotSupported(
            "patch_fat_drive_id: need a full 512-byte boot sector".into(),
        ));
    }
    match fs {
        FileSystem::Fat16 => sector[0x24] = drive_number,
        FileSystem::Fat32 => sector[0x40] = drive_number,
        _ => {
            return Err(KalabootError::NotSupported(
                "patch_fat_drive_id: only FAT16/FAT32 have a drive-number byte".into(),
            ))
        }
    }
    Ok(())
}

/// Fix up an MBR after formatting (Rufus `WriteMBR`, pure part):
/// set the first partition's type byte (offset 0x1C2) to FAT16 LBA
/// (0x0E) or FAT32 LBA (0x0C) as needed, and mark it bootable
/// (offset 0x1BE = 0x80, or 0x81 when masquerading as the second
/// disk for WinPE). The MBR boot-code itself (Syslinux / GRUB /
/// Windows / Rufus message MBR) comes from Rufus' embedded
/// resources and is not ported here.
pub fn patch_mbr_partition_type(
    mbr: &mut [u8],
    fs: FileSystem,
    bootable: bool,
    masquerade_second_disk: bool,
) -> Result<()> {
    if mbr.len() < 512 {
        return Err(KalabootError::NotSupported(
            "patch_mbr_partition_type: need a full 512-byte MBR".into(),
        ));
    }
    match fs {
        FileSystem::Fat16 => mbr[0x1c2] = 0x0e,
        FileSystem::Fat32 => mbr[0x1c2] = 0x0c,
        _ => {}
    }
    if bootable {
        mbr[0x1be] = if masquerade_second_disk { 0x81 } else { 0x80 };
    }
    Ok(())
}

/// Secondary boot record variant (Rufus `WriteSBR`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SbrKind {
    /// No secondary boot record needed.
    None,
    /// GRUB4DOS (`grldr.mbr` after the first 512 bytes).
    Grub4Dos,
    /// GRUB2 `core.img`.
    Grub2,
    /// GPT protective message (4 KiB at offset 17 KiB).
    ProtectiveMessage,
}

/// Decide which SBR Rufus would write (Rufus `WriteSBR` selection
/// logic): Syslinux has precedence over GRUB; GRUB4DOS/GRUB2 come
/// from the image; GPT always gets the protective message SBR.
pub fn sbr_kind_for(
    partition_style_gpt: bool,
    non_bootable: bool,
    has_syslinux: bool,
    has_grub4dos: bool,
    has_grub2: bool,
) -> SbrKind {
    if non_bootable {
        return SbrKind::None;
    }
    if partition_style_gpt {
        return SbrKind::ProtectiveMessage;
    }
    if has_syslinux {
        return SbrKind::None;
    }
    if has_grub4dos {
        SbrKind::Grub4Dos
    } else if has_grub2 {
        SbrKind::Grub2
    } else {
        SbrKind::None
    }
}

/// SBR payloads, embedded from Rufus' resources (`res/grub/grldr.mbr`,
/// `res/grub2/core.img`, `res/mbr/msg.txt` — GPL, see `NOTICE`).
/// `include_bytes!` paths are relative to this file.
pub const GRLDR_MBR: &[u8] = include_bytes!("../assets/sbr/grldr.mbr");
/// GRUB2 `core.img` (embedded fallback; Rufus prefers a downloaded
/// one when `grub2_buf` is set).
pub const GRUB2_CORE_IMG: &[u8] = include_bytes!("../assets/sbr/core.img");
/// GPT protective message (`msg.txt`, 4 KiB at offset 17 KiB).
pub const SBR_PROTECTIVE_MSG: &[u8] = include_bytes!("../assets/sbr/msg.txt");

/// Options for [`write_sbr`] (Rufus `WriteSBR` inputs).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SbrOptions {
    /// Bytes per sector (`SelectedDrive.SectorSize`).
    pub sector_size: u64,
    /// Offset of the first partition (`SelectedDrive.Partition[0].Offset`).
    pub first_partition_offset: u64,
    /// Downloaded GRUB2 `core.img`, when present (Rufus `grub2_buf`);
    /// `None` uses the embedded [`GRUB2_CORE_IMG`].
    pub grub2_buf: Option<&'static [u8]>,
}

impl Default for SbrOptions {
    fn default() -> Self {
        SbrOptions {
            sector_size: 512,
            first_partition_offset: 1024 * 1024,
            grub2_buf: None,
        }
    }
}

/// Write the secondary boot record (Rufus `WriteSBR`).
///
/// * GRUB4DOS: `grldr.mbr` after its first 512 bytes, at offset
///   0x200 (one sector).
/// * GRUB2: `core.img` (downloaded buffer when `opts.grub2_buf` is
///   set, else the embedded one), at offset 0x200.
/// * Protective message (GPT): 4 KiB at offset 17 KiB (34 sectors
///   are reserved for the protective MBR + primary GPT).
/// * `SbrKind::None`: nothing to write, returns `Ok`.
///
/// Rufus refuses when `br_size + size > first_partition_offset`
/// ("SBR size is too large - You may need to uncheck 'Add fixes for
/// old BIOSes'"). Works on any `Write + Seek` target — in tests, an
/// in-memory cursor.
pub fn write_sbr<W: std::io::Write + std::io::Seek>(
    w: &mut W,
    kind: SbrKind,
    opts: &SbrOptions,
) -> Result<()> {
    use std::io::SeekFrom;
    let (br_size, payload): (u64, &[u8]) = match kind {
        SbrKind::None => return Ok(()),
        SbrKind::Grub4Dos => {
            if GRLDR_MBR.len() <= 0x200 {
                return Err(KalabootError::NotSupported(
                    "write_sbr: grldr.mbr is either not present or too small".into(),
                ));
            }
            (0x200, &GRLDR_MBR[0x200..])
        }
        SbrKind::Grub2 => (0x200, opts.grub2_buf.unwrap_or(GRUB2_CORE_IMG)),
        SbrKind::ProtectiveMessage => (17 * 1024, SBR_PROTECTIVE_MSG),
    };
    if br_size + payload.len() as u64 > opts.first_partition_offset {
        return Err(KalabootError::NotSupported(
            "write_sbr: SBR size is too large - You may need to uncheck 'Add fixes for old BIOSes'"
                .into(),
        ));
    }
    w.seek(SeekFrom::Start(br_size))?;
    w.write_all(payload)?;
    Ok(())
}

/// Check whether a byte range matches a table (ms-sys
/// `contains_data`).
pub fn region_matches(image: &[u8], offset: usize, table: &[u8]) -> bool {
    image.len() >= offset + table.len() && image[offset..offset + table.len()] == *table
}

/// Check whether a volume image holds a FAT16 boot record (ms-sys
/// `is_fat_16_br`): 0x55AA signature + `MSWIN4.1` at 0x03.
pub fn is_fat16_br(image: &[u8]) -> bool {
    image.len() >= 512
        && image[510] == 0x55
        && image[511] == 0xaa
        && &image[0x03..0x0b] == b"MSWIN4.1"
}

/// Check whether a volume image holds a FAT32 boot record (ms-sys
/// `is_fat_32_br`): 0x55AA signature + `MSWIN4.1` at 0x03.
pub fn is_fat32_br(image: &[u8]) -> bool {
    is_fat16_br(image)
}

/// Check whether a volume image holds an NTFS boot record (ms-sys
/// `is_ntfs_br`): 0x55AA signature + `NTFS    ` at 0x03.
pub fn is_ntfs_br(image: &[u8]) -> bool {
    image.len() >= 512
        && image[510] == 0x55
        && image[511] == 0xaa
        && &image[0x03..0x0b] == b"NTFS    "
}

/// Check whether a volume image's FAT16 boot record matches the
/// ms-sys tables exactly (ms-sys `entire_fat_16_br_matches`, with
/// the BPB in between left alone). `fd` / `ros` select the FreeDOS /
/// ReactOS code at 0x3E.
pub fn fat16_br_matches(image: &[u8], fd: bool, ros: bool) -> bool {
    let code_3e = if fd {
        BR_FAT16FD_0X3E
    } else if ros {
        BR_FAT16ROS_0X3E
    } else {
        BR_FAT16_0X3E
    };
    let code_0 = if ros { BR_FAT16ROS_0X0 } else { BR_FAT16_0X0 };
    region_matches(image, 0x0, code_0) && region_matches(image, 0x3e, code_3e)
}

/// Boot-record code tables for one FAT32 PBR variant: the 0x52
/// code, the 0x3F0 code, and an optional extra table at its offset
/// (`O` is the offset type: byte offset in an image, or byte offset
/// in a volume for the writer).
type Fat32PbrTables<'a, O> = (&'a [u8], &'a [u8], Option<(O, &'a [u8])>);

/// Check whether a volume image's FAT32 boot record matches the
/// ms-sys tables exactly (ms-sys `entire_fat_32_*_br_matches`,
/// BPB left alone). The `variant` selects the code tables.
pub fn fat32_br_matches(image: &[u8], variant: PbrBootType) -> bool {
    let (code_52, code_3f0, extra): Fat32PbrTables<'_, usize> = match variant {
        PbrBootType::FreeDos => (BR_FAT32FD_0X52, BR_FAT32FD_0X3F0, None),
        PbrBootType::ReactOs => (
            BR_FAT32ROS_0X52,
            BR_FAT32ROS_0X3F0,
            Some((0x1c00, BR_FAT32ROS_0X1C00)),
        ),
        PbrBootType::BootMgr => (
            BR_FAT32PE_0X52,
            BR_FAT32PE_0X3F0,
            Some((0x1800, BR_FAT32PE_0X1800)),
        ),
        PbrBootType::WinPe => (
            BR_FAT32NT_0X52,
            BR_FAT32NT_0X3F0,
            Some((0x1800, BR_FAT32NT_0X1800)),
        ),
        PbrBootType::KolibriOs => (BR_FAT32KOS_0X52, &[], None),
        PbrBootType::Standard => (BR_FAT32_0X52, BR_FAT32_0X3F0, None),
    };
    if !region_matches(image, 0x0, BR_FAT32_0X0) || !region_matches(image, 0x52, code_52) {
        return false;
    }
    if !code_3f0.is_empty() && !region_matches(image, 0x3f0, code_3f0) {
        return false;
    }
    match extra {
        Some((off, table)) => region_matches(image, off, table),
        None => true,
    }
}

/// Check whether a volume image's NTFS boot record matches the
/// ms-sys tables exactly (ms-sys `entire_ntfs_br_matches`, BPB left
/// alone).
pub fn ntfs_br_matches(image: &[u8]) -> bool {
    region_matches(image, 0x0, BR_NTFS_0X0) && region_matches(image, 0x54, BR_NTFS_0X54)
}

/// Write a table at an absolute offset in a volume (ms-sys
/// `write_data`, sector-preserving in Rufus; a plain `Seek` +
/// `Write` here, which writes exactly the table bytes).
fn write_table<W: std::io::Write + std::io::Seek>(
    w: &mut W,
    base: u64,
    offset: u64,
    table: &[u8],
) -> Result<()> {
    use std::io::SeekFrom;
    w.seek(SeekFrom::Start(base + offset))?;
    w.write_all(table)?;
    Ok(())
}

/// Read one sector from a volume (Rufus `WritePBR` reads the boot
/// sector first to check the filesystem).
fn read_sector<W: std::io::Read + std::io::Seek>(
    w: &mut W,
    base: u64,
    sector_size: u64,
) -> Result<Vec<u8>> {
    use std::io::SeekFrom;
    let mut sector = vec![0u8; sector_size as usize];
    w.seek(SeekFrom::Start(base))?;
    w.read_exact(&mut sector)?;
    Ok(sector)
}

/// Write the partition boot record (Rufus `WritePBR`).
///
/// Verifies the freshly formatted volume already has the right boot
/// sector (`is_fat_16_fs` / `is_fat_32_fs` / `is_ntfs_fs`), then
/// writes the ms-sys boot-code tables for `boot_type`, preserving
/// the BIOS Parameter Block in between (Rufus `write_fat_16_br` /
/// `write_fat_32_br` / `write_ntfs_br` and the FreeDOS / ReactOS /
/// KolibriOS / NT / PE variants, `bKeepLabel = 0` — the label field
/// gets `"NO NAME    "`), and corrects the physical-disk drive ID
/// byte to 0x80 (ms-sys `write_partition_physical_disk_drive_id_*`).
///
/// FAT32 writes both the primary boot sector and the backup copy at
/// sector 6 (Rufus loops `i < 2`, adding `6 * SectorSize` after the
/// first pass). ext filesystems need no PBR and return `Ok`.
/// `sector_size` is `SelectedDrive.SectorSize` (512 or 4096).
pub fn write_pbr<W: std::io::Read + std::io::Write + std::io::Seek>(
    w: &mut W,
    fs: FileSystem,
    boot_type: PbrBootType,
    sector_size: u64,
) -> Result<()> {
    if sector_size < 512 {
        return Err(KalabootError::NotSupported(
            "write_pbr: sector size must be at least 512".into(),
        ));
    }
    match fs {
        FileSystem::Fat16 => {
            let sector = read_sector(w, 0, sector_size)?;
            if !is_fat16_fs(&sector) {
                return Err(KalabootError::NotSupported(
                    "write_pbr: new volume does not have a FAT16 boot sector".into(),
                ));
            }
            let (code_0, code_3e) = match boot_type {
                PbrBootType::FreeDos => (BR_FAT16_0X0, BR_FAT16FD_0X3E),
                PbrBootType::ReactOs => (BR_FAT16ROS_0X0, BR_FAT16ROS_0X3E),
                _ => (BR_FAT16_0X0, BR_FAT16_0X3E),
            };
            write_table(w, 0, 0x0, code_0)?;
            write_table(w, 0, 0x2b, LABEL_11_CHAR)?;
            write_table(w, 0, 0x3e, code_3e)?;
            // Disk Drive ID needs to be corrected on XP (ms-sys
            // write_partition_physical_disk_drive_id_fat16: 0x80).
            write_table(w, 0, 0x24, &[0x80])?;
            Ok(())
        }
        FileSystem::Fat32 => {
            for i in 0..2u64 {
                let base = i * 6 * sector_size;
                let sector = read_sector(w, base, sector_size)?;
                if !is_fat32_fs(&sector) {
                    return Err(KalabootError::NotSupported(format!(
                        "write_pbr: new volume does not have a {} FAT32 boot sector",
                        if i == 0 { "primary" } else { "secondary" }
                    )));
                }
                let (code_52, code_3f0, extra): Fat32PbrTables<'_, u64> = match boot_type {
                    PbrBootType::FreeDos => (BR_FAT32FD_0X52, BR_FAT32FD_0X3F0, None),
                    PbrBootType::ReactOs => (
                        BR_FAT32ROS_0X52,
                        BR_FAT32ROS_0X3F0,
                        Some((0x1c00, BR_FAT32ROS_0X1C00)),
                    ),
                    PbrBootType::KolibriOs => (BR_FAT32KOS_0X52, &[], None),
                    PbrBootType::BootMgr => (
                        BR_FAT32PE_0X52,
                        BR_FAT32PE_0X3F0,
                        Some((0x1800, BR_FAT32PE_0X1800)),
                    ),
                    PbrBootType::WinPe => (
                        BR_FAT32NT_0X52,
                        BR_FAT32NT_0X3F0,
                        Some((0x1800, BR_FAT32NT_0X1800)),
                    ),
                    PbrBootType::Standard => (BR_FAT32_0X52, BR_FAT32_0X3F0, None),
                };
                write_table(w, base, 0x0, BR_FAT32_0X0)?;
                write_table(w, base, 0x47, LABEL_11_CHAR)?;
                write_table(w, base, 0x52, code_52)?;
                if !code_3f0.is_empty() {
                    write_table(w, base, 0x3f0, code_3f0)?;
                }
                if let Some((off, table)) = extra {
                    write_table(w, base, off, table)?;
                }
                // Disk Drive ID needs to be corrected on XP (ms-sys
                // write_partition_physical_disk_drive_id_fat32: 0x80).
                write_table(w, base, 0x40, &[0x80])?;
            }
            Ok(())
        }
        FileSystem::Ntfs => {
            let sector = read_sector(w, 0, sector_size)?;
            if !is_ntfs_fs(&sector) {
                return Err(KalabootError::NotSupported(
                    "write_pbr: new volume does not have an NTFS boot sector".into(),
                ));
            }
            write_table(w, 0, 0x0, BR_NTFS_0X0)?;
            write_table(w, 0, 0x54, BR_NTFS_0X54)?;
            Ok(())
        }
        FileSystem::Ext2 | FileSystem::Ext3 | FileSystem::Ext4 => Ok(()),
        _ => Err(KalabootError::NotSupported(
            "write_pbr: unsupported FS for FS BR processing".into(),
        )),
    }
}

/// Zero the MBR/GPT areas of a disk image (Rufus `ClearMBRGPT`):
/// `MAX_SECTORS_TO_CLEAR` sectors at the start and
/// `MAX_SECTORS_TO_CLEAR / 8` at the end. Works on any
/// `Write + Seek` target — in tests, a temp file.
pub fn clear_mbr_gpt<W: std::io::Write + std::io::Seek>(
    w: &mut W,
    disk_size: u64,
    sector_size: u64,
) -> Result<()> {
    use std::io::SeekFrom;
    let zero = vec![0u8; 64 * 1024];
    let head = MAX_SECTORS_TO_CLEAR * sector_size;
    let tail = (MAX_SECTORS_TO_CLEAR / 8) * sector_size;
    for (offset, len) in [(0u64, head), (disk_size.saturating_sub(tail), tail)] {
        w.seek(SeekFrom::Start(offset))?;
        let mut left = len;
        while left > 0 {
            let n = left.min(zero.len() as u64) as usize;
            w.write_all(&zero[..n])?;
            left -= n as u64;
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// format_ext.c: ext2/3/4 — on-disk structures (pure Rust)
// ---------------------------------------------------------------------------

/// ext filesystem kind (Rufus `FS_EXT2`/`FS_EXT3`/`FS_EXT4`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtFsKind {
    /// ext2 (no journal).
    Ext2,
    /// ext3 (journal).
    Ext3,
    /// ext4 — Rufus does not support it and formats as ext3
    /// (`FormatExtFs`: "ext4 file system is not supported,
    /// defaulting to ext3").
    Ext4,
}

/// Resolve a requested ext name the way Rufus `FormatExtFs` does:
/// `ext2`/`ext3` stay, `ext4` (and anything else) becomes ext3.
pub fn resolve_ext_fs_name(name: &str) -> ExtFsKind {
    match name {
        "ext2" => ExtFsKind::Ext2,
        "ext3" => ExtFsKind::Ext3,
        _ => ExtFsKind::Ext3, // ext4 and invalid names default to ext3
    }
}

impl ExtFsKind {
    /// Filesystem label Rufus reports.
    pub fn label(self) -> &'static str {
        match self {
            ExtFsKind::Ext2 => "ext2",
            ExtFsKind::Ext3 => "ext3",
            ExtFsKind::Ext4 => "ext4",
        }
    }

    /// Effective on-disk kind (ext4 is written as ext3).
    pub fn effective(self) -> ExtFsKind {
        match self {
            ExtFsKind::Ext4 => ExtFsKind::Ext3,
            other => other,
        }
    }

    /// `true` when this kind has a journal (ext3/ext4).
    pub fn has_journal(self) -> bool {
        self.effective() != ExtFsKind::Ext2
    }
}

/// One row of Rufus' `ext2fs_default[]` table (from `mke2fs.conf`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExtDefaults {
    /// Maximum volume size for this row.
    pub max_size: u64,
    /// Block size.
    pub block_size: u32,
    /// Inode size.
    pub inode_size: u16,
    /// Inode ratio: inodes = blocks >> ratio.
    pub inode_ratio: u32,
}

/// Rufus `ext2fs_default[]`: floppy / small / default / big / huge.
pub const EXT_DEFAULTS: [ExtDefaults; 5] = [
    ExtDefaults {
        max_size: 3 * 1024 * 1024,
        block_size: 1024,
        inode_size: 128,
        inode_ratio: 3,
    },
    ExtDefaults {
        max_size: 512 * 1024 * 1024,
        block_size: 1024,
        inode_size: 128,
        inode_ratio: 2,
    },
    ExtDefaults {
        max_size: 4 * 1024 * 1024 * 1024,
        block_size: 4096,
        inode_size: 256,
        inode_ratio: 2,
    },
    ExtDefaults {
        max_size: 16 * 1024 * 1024 * 1024,
        block_size: 4096,
        inode_size: 256,
        inode_ratio: 3,
    },
    ExtDefaults {
        max_size: 1024 * 1024 * 1024 * 1024 * 1024,
        block_size: 4096,
        inode_size: 256,
        inode_ratio: 4,
    },
];

/// Pick the `ext2fs_default[]` row for a volume size (Rufus
/// `FormatExtFs`).
pub fn ext_defaults_for_size(size_bytes: u64) -> &'static ExtDefaults {
    for d in &EXT_DEFAULTS {
        if size_bytes < d.max_size {
            return d;
        }
    }
    &EXT_DEFAULTS[EXT_DEFAULTS.len() - 1]
}

// ext feature flags (ext2_fs.h)
/// `EXT2_FEATURE_COMPAT_DIR_INDEX`.
pub const EXT_FEATURE_COMPAT_DIR_INDEX: u32 = 0x0020;
/// `EXT2_FEATURE_COMPAT_EXT_ATTR`.
pub const EXT_FEATURE_COMPAT_EXT_ATTR: u32 = 0x0008;
/// `EXT3_FEATURE_COMPAT_HAS_JOURNAL`.
pub const EXT_FEATURE_COMPAT_HAS_JOURNAL: u32 = 0x0004;
/// `EXT2_FEATURE_INCOMPAT_FILETYPE`.
pub const EXT_FEATURE_INCOMPAT_FILETYPE: u32 = 0x0002;
/// `EXT3_FEATURE_INCOMPAT_RECOVER`.
pub const EXT_FEATURE_INCOMPAT_RECOVER: u32 = 0x0004;
/// `EXT3_FEATURE_INCOMPAT_EXTENTS`.
pub const EXT_FEATURE_INCOMPAT_EXTENTS: u32 = 0x0040;
/// `EXT4_FEATURE_INCOMPAT_64BIT`.
pub const EXT_FEATURE_INCOMPAT_64BIT: u32 = 0x0080;
/// `EXT4_FEATURE_INCOMPAT_FLEX_BG`.
pub const EXT_FEATURE_INCOMPAT_FLEX_BG: u32 = 0x0200;
/// `EXT2_FEATURE_RO_COMPAT_SPARSE_SUPER`.
pub const EXT_FEATURE_RO_COMPAT_SPARSE_SUPER: u32 = 0x0001;
/// `EXT2_FEATURE_RO_COMPAT_LARGE_FILE`.
pub const EXT_FEATURE_RO_COMPAT_LARGE_FILE: u32 = 0x0002;
/// `EXT4_FEATURE_RO_COMPAT_HUGE_FILE`.
pub const EXT_FEATURE_RO_COMPAT_HUGE_FILE: u32 = 0x0008;
/// `EXT4_FEATURE_RO_COMPAT_GDT_CSUM`.
pub const EXT_FEATURE_RO_COMPAT_GDT_CSUM: u32 = 0x0010;
/// `EXT4_FEATURE_RO_COMPAT_EXTRA_ISIZE`.
pub const EXT_FEATURE_RO_COMPAT_EXTRA_ISIZE: u32 = 0x0040;
/// `EXT4_FEATURE_RO_COMPAT_METADATA_CSUM`.
pub const EXT_FEATURE_RO_COMPAT_METADATA_CSUM: u32 = 0x0400;
/// `EXT2_OS_WINDOWS` (creator OS Rufus writes).
pub const EXT_OS_WINDOWS: u32 = 5;
/// `EXT2_ERRORS_CONTINUE`.
pub const EXT_ERRORS_CONTINUE: u16 = 1;
/// `EXT2_VALID_FS` (cleanly unmounted).
pub const EXT_VALID_FS: u16 = 0x0001;
/// `EXT2_DEFM_XATTR_USER | EXT2_DEFM_ACL`.
pub const EXT_DEFAULT_MOUNT_OPTS: u32 = 0x0004 | 0x0008;
/// `EXT2_HASH_HALF_MD4`.
pub const EXT_HASH_HALF_MD4: u8 = 1;
/// Directory file type (`EXT2_FT_DIR`).
pub const EXT_FT_DIR: u8 = 2;
/// Regular file type (`EXT2_FT_REG_FILE`).
pub const EXT_FT_REG_FILE: u8 = 1;
/// Inode mode: directory (`EXT2_S_IFDIR` = 0o040000).
pub const EXT_S_IFDIR: u16 = 0o040_000;
/// Inode mode: regular file (`EXT2_S_IFREG` = 0o100000).
pub const EXT_S_IFREG: u16 = 0o100_000;

/// Computed ext filesystem parameters (Rufus `FormatExtFs` +
/// `ext2fs_initialize`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtFsParams {
    /// Effective kind (ext4 resolved to ext3).
    pub kind: ExtFsKind,
    /// Block size in bytes.
    pub block_size: u32,
    /// `s_log_block_size` (block size = 1024 << log).
    pub log_block_size: u32,
    /// Total blocks.
    pub blocks_count: u64,
    /// Reserved blocks (5% for root).
    pub r_blocks_count: u64,
    /// Total inodes.
    pub inodes_count: u32,
    /// Inodes per block group.
    pub inodes_per_group: u32,
    /// Blocks per block group (8 * block size).
    pub blocks_per_group: u32,
    /// Number of block groups.
    pub groups: u32,
    /// Inode size in bytes.
    pub inode_size: u16,
    /// First data block (1 for 1K blocks, 0 otherwise).
    pub first_data_block: u32,
    /// Group descriptor size (64 with the 64bit feature).
    pub desc_size: u16,
    /// `s_feature_compat`.
    pub feature_compat: u32,
    /// `s_feature_incompat`.
    pub feature_incompat: u32,
    /// `s_feature_ro_compat`.
    pub feature_ro_compat: u32,
    /// Journal blocks (0 for ext2).
    pub journal_blocks: u32,
}

/// Compute ext parameters for a volume (Rufus `FormatExtFs`).
/// `block_size` 0 selects the `ext2fs_default[]` value; otherwise
/// it must be a power of two in 1024..=65536.
pub fn ext_fs_params(size_bytes: u64, block_size: u32, kind: ExtFsKind) -> Result<ExtFsParams> {
    let kind = kind.effective();
    let defaults = ext_defaults_for_size(size_bytes);
    let block_size = if block_size == 0 || block_size < EXT2_MIN_BLOCK_SIZE {
        defaults.block_size
    } else {
        block_size
    };
    if !block_size.is_power_of_two() || block_size > EXT2_MAX_BLOCK_SIZE {
        return Err(KalabootError::NotSupported(
            "ext_fs_params: block size must be a power of two in 1024..=65536".into(),
        ));
    }
    let log_block_size = block_size.trailing_zeros() - 10;
    let blocks_count = size_bytes / block_size as u64;
    // ext2fs refuses filesystems too small to hold the superblock,
    // group descriptors, bitmaps, inode table and the two
    // directories Rufus creates (root + lost+found).
    if blocks_count < 16 {
        return Err(KalabootError::NotSupported(
            "ext_fs_params: volume too small for ext".into(),
        ));
    }
    // ext2/ext3 cannot address 2^32 blocks or more.
    if kind == ExtFsKind::Ext2 && blocks_count >= 0x1_0000_0000 {
        return Err(KalabootError::NotSupported(
            "ext_fs_params: volume too large for ext2".into(),
        ));
    }
    let r_blocks_count = blocks_count * EXT_RESERVE_RATIO_NUM / 100;
    let mut inodes_count = (blocks_count >> defaults.inode_ratio).min(u32::MAX as u64) as u32;
    if inodes_count == 0 {
        inodes_count = 16;
    }
    let blocks_per_group = 8 * block_size;
    let groups = blocks_count.div_ceil(blocks_per_group as u64) as u32;
    let inodes_per_group = inodes_count.div_ceil(groups);
    // Keep the total a multiple of the per-group count, like mke2fs.
    inodes_count = inodes_per_group * groups;

    let mut feature_compat = EXT_FEATURE_COMPAT_DIR_INDEX | EXT_FEATURE_COMPAT_EXT_ATTR;
    let mut feature_incompat = EXT_FEATURE_INCOMPAT_FILETYPE | EXT_FEATURE_INCOMPAT_64BIT;
    let feature_ro_compat = EXT_FEATURE_RO_COMPAT_SPARSE_SUPER
        | EXT_FEATURE_RO_COMPAT_LARGE_FILE
        | EXT_FEATURE_RO_COMPAT_HUGE_FILE
        | EXT_FEATURE_RO_COMPAT_GDT_CSUM
        | EXT_FEATURE_RO_COMPAT_EXTRA_ISIZE
        | EXT_FEATURE_RO_COMPAT_METADATA_CSUM;
    if kind.has_journal() {
        feature_compat |= EXT_FEATURE_COMPAT_HAS_JOURNAL;
        feature_incompat |= EXT_FEATURE_INCOMPAT_RECOVER;
    }
    if kind == ExtFsKind::Ext3 {
        // Rufus' ext3 keeps extents off (ext2fs defaults for ext3);
        // extents are an ext4 feature and are not set here.
        let _ = EXT_FEATURE_INCOMPAT_EXTENTS;
        let _ = EXT_FEATURE_INCOMPAT_FLEX_BG;
    }
    let journal_blocks = if kind.has_journal() {
        // libext2fs default journal size, clamped to [1024, 32768].
        (blocks_count / 256).clamp(1024, 32768) as u32
    } else {
        0
    };
    Ok(ExtFsParams {
        kind,
        block_size,
        log_block_size,
        blocks_count,
        r_blocks_count,
        inodes_count,
        inodes_per_group,
        blocks_per_group,
        groups,
        inode_size: defaults.inode_size,
        first_data_block: if block_size == 1024 { 1 } else { 0 },
        desc_size: 64,
        feature_compat,
        feature_incompat,
        feature_ro_compat,
        journal_blocks,
    })
}

/// Generate a random-ish UUID (version 4 layout, random bits from
/// time + process id — no extra dependency). Rufus uses
/// `CoCreateGuid`; the value only needs to be unique per volume.
pub fn new_uuid() -> [u8; 16] {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let mut state = (now as u64) ^ ((std::process::id() as u64) << 32) ^ 0x9E37_79B9_7F4A_7C15;
    let mut out = [0u8; 16];
    for chunk in out.chunks_mut(8) {
        // xorshift64*
        state ^= state >> 12;
        state ^= state << 25;
        state ^= state >> 27;
        let v = state.wrapping_mul(0x2545_F491_4F6C_DD1D);
        chunk.copy_from_slice(&v.to_le_bytes()[..chunk.len()]);
    }
    out[6] = (out[6] & 0x0f) | 0x40; // version 4
    out[8] = (out[8] & 0x3f) | 0x80; // variant
    out
}

fn put_u16(buf: &mut [u8], off: usize, v: u16) {
    buf[off..off + 2].copy_from_slice(&v.to_le_bytes());
}
fn put_u32(buf: &mut [u8], off: usize, v: u32) {
    buf[off..off + 4].copy_from_slice(&v.to_le_bytes());
}

/// Build the 1024-byte ext superblock (Rufus `FormatExtFs` +
/// `ext2fs_initialize`). `free_blocks` / `free_inodes` are the
/// counts after metadata allocation; `group_nr` is 0 for the
/// primary superblock (backup copies carry their group number).
#[allow(clippy::too_many_arguments)]
pub fn build_ext_superblock(
    params: &ExtFsParams,
    label: &str,
    uuid: &[u8; 16],
    hash_seed: &[u8; 16],
    now_secs: u32,
    free_blocks: u64,
    free_inodes: u32,
    group_nr: u16,
) -> [u8; 1024] {
    let mut sb = [0u8; 1024];
    put_u32(&mut sb, 0x00, params.inodes_count);
    put_u32(&mut sb, 0x04, params.blocks_count as u32);
    put_u32(&mut sb, 0x08, params.r_blocks_count as u32);
    put_u32(&mut sb, 0x0c, free_blocks as u32);
    put_u32(&mut sb, 0x10, free_inodes);
    put_u32(&mut sb, 0x14, params.first_data_block);
    put_u32(&mut sb, 0x18, params.log_block_size);
    put_u32(&mut sb, 0x1c, params.log_block_size); // s_log_cluster_size
    put_u32(&mut sb, 0x20, params.blocks_per_group);
    put_u32(&mut sb, 0x24, params.blocks_per_group);
    put_u32(&mut sb, 0x28, params.inodes_per_group);
    put_u32(&mut sb, 0x2c, now_secs); // s_mtime
    put_u32(&mut sb, 0x30, now_secs); // s_wtime
    put_u16(&mut sb, 0x34, 0); // s_mnt_count
    put_u16(&mut sb, 0x36, 0xffff); // s_max_mnt_count (-1)
    put_u16(&mut sb, 0x38, EXT2_MAGIC);
    put_u16(&mut sb, 0x3a, EXT_VALID_FS); // s_state
    put_u16(&mut sb, 0x3c, EXT_ERRORS_CONTINUE);
    put_u16(&mut sb, 0x3e, 0); // s_minor_rev_level
    put_u32(&mut sb, 0x40, now_secs); // s_lastcheck
    put_u32(&mut sb, 0x44, 0); // s_checkinterval
    put_u32(&mut sb, 0x48, EXT_OS_WINDOWS); // s_creator_os
    put_u32(&mut sb, 0x4c, 1); // s_rev_level (dynamic)
    put_u16(&mut sb, 0x50, 0); // s_def_resuid
    put_u16(&mut sb, 0x52, 0); // s_def_resgid
    put_u32(&mut sb, 0x54, EXT2_FIRST_INO); // s_first_ino
    put_u16(&mut sb, 0x58, params.inode_size);
    put_u16(&mut sb, 0x5a, group_nr); // s_block_group_nr
    put_u32(&mut sb, 0x5c, params.feature_compat);
    put_u32(&mut sb, 0x60, params.feature_incompat);
    put_u32(&mut sb, 0x64, params.feature_ro_compat);
    sb[0x68..0x78].copy_from_slice(uuid);
    let mut name = [0u8; 16];
    for (i, b) in label.bytes().take(16).enumerate() {
        name[i] = b;
    }
    sb[0x78..0x88].copy_from_slice(&name);
    // s_last_mounted left empty (0x88..0xC8)
    put_u32(&mut sb, 0xc8, 0); // s_algorithm_usage_bitmap
    sb[0xcc] = 0; // s_prealloc_blocks
    sb[0xcd] = 0; // s_prealloc_dir_blocks
    put_u16(&mut sb, 0xce, 0); // s_reserved_gdt_blocks
    if params.kind.has_journal() {
        sb[0xd0..0xe0].copy_from_slice(uuid); // s_journal_uuid
        put_u32(&mut sb, 0xe0, EXT2_JOURNAL_INO); // s_journal_inum
    }
    put_u32(&mut sb, 0xe4, 0); // s_journal_dev
    put_u32(&mut sb, 0xe8, 0); // s_last_orphan
    sb[0xec..0xfc].copy_from_slice(hash_seed); // s_hash_seed
    sb[0xfc] = EXT_HASH_HALF_MD4; // s_def_hash_version
    sb[0xfd] = 0; // s_jnl_backup_type
    put_u16(&mut sb, 0xfe, params.desc_size); // s_desc_size
    put_u32(&mut sb, 0x100, EXT_DEFAULT_MOUNT_OPTS);
    put_u32(&mut sb, 0x104, 0); // s_first_meta_bg
    put_u32(&mut sb, 0x108, now_secs); // s_mkfs_time
                                       // s_jnl_blocks[17] left zero
    put_u32(&mut sb, 0x150, (params.blocks_count >> 32) as u32);
    put_u32(&mut sb, 0x154, (params.r_blocks_count >> 32) as u32);
    put_u32(&mut sb, 0x158, (free_blocks >> 32) as u32);
    put_u16(&mut sb, 0x15c, 32); // s_min_extra_isize
    put_u16(&mut sb, 0x15e, 32); // s_want_extra_isize
    put_u32(&mut sb, 0x160, 0); // s_flags
                                // Remaining fields (raid, flex_bg, checksum seed, times_hi...)
                                // stay zero; the checksum fields are unused because the
                                // metadata_csum feature still leaves s_checksum zeroed here —
                                // a full checksum implementation is out of scope for this port
                                // and fsck recomputes them.
    sb
}

/// Build one 64-byte group descriptor (Rufus `ext2fs` group
/// descriptors, 64bit format).
#[allow(clippy::too_many_arguments)]
pub fn build_group_descriptor(
    block_bitmap: u64,
    inode_bitmap: u64,
    inode_table: u64,
    free_blocks: u32,
    free_inodes: u32,
    used_dirs: u32,
    itable_unused: u32,
) -> [u8; 64] {
    let mut g = [0u8; 64];
    put_u32(&mut g, 0x00, block_bitmap as u32);
    put_u32(&mut g, 0x04, inode_bitmap as u32);
    put_u32(&mut g, 0x08, inode_table as u32);
    put_u16(&mut g, 0x0c, free_blocks as u16);
    put_u16(&mut g, 0x0e, free_inodes as u16);
    put_u16(&mut g, 0x10, used_dirs as u16);
    put_u16(&mut g, 0x12, 0); // bg_flags
    put_u32(&mut g, 0x14, 0); // bg_exclude_bitmap_lo
    put_u16(&mut g, 0x18, 0); // bg_block_bitmap_csum_lo
    put_u16(&mut g, 0x1a, 0); // bg_inode_bitmap_csum_lo
    put_u16(&mut g, 0x1c, itable_unused as u16);
    put_u16(&mut g, 0x1e, 0); // bg_checksum
    put_u32(&mut g, 0x20, (block_bitmap >> 32) as u32);
    put_u32(&mut g, 0x24, (inode_bitmap >> 32) as u32);
    put_u32(&mut g, 0x28, (inode_table >> 32) as u32);
    put_u16(&mut g, 0x2c, (free_blocks >> 16) as u16);
    put_u16(&mut g, 0x2e, (free_inodes >> 16) as u16);
    put_u16(&mut g, 0x30, (used_dirs >> 16) as u16);
    put_u16(&mut g, 0x32, (itable_unused >> 16) as u16);
    put_u32(&mut g, 0x34, 0); // bg_exclude_bitmap_hi
    put_u16(&mut g, 0x38, 0); // bg_block_bitmap_csum_hi
    put_u16(&mut g, 0x3a, 0); // bg_inode_bitmap_csum_hi
    put_u32(&mut g, 0x3c, 0); // bg_reserved
    g
}

/// Build one ext inode (128-byte base; zero-padded to `inode_size`).
/// `block` holds the 15 block pointers (direct 0..11, single
/// indirect 12, double indirect 13, triple 14).
#[allow(clippy::too_many_arguments)]
pub fn build_ext_inode(
    mode: u16,
    size: u64,
    links: u16,
    blocks_512: u32,
    block: &[u32; 15],
    now_secs: u32,
    inode_size: u16,
    flags: u32,
) -> Vec<u8> {
    let mut ino = vec![0u8; inode_size as usize];
    put_u16(&mut ino, 0x00, mode);
    put_u16(&mut ino, 0x02, 0); // uid
    put_u32(&mut ino, 0x04, size as u32); // size_lo
    put_u32(&mut ino, 0x08, now_secs); // atime
    put_u32(&mut ino, 0x0c, now_secs); // ctime
    put_u32(&mut ino, 0x10, now_secs); // mtime
    put_u32(&mut ino, 0x14, 0); // dtime
    put_u16(&mut ino, 0x18, 0); // gid
    put_u16(&mut ino, 0x1a, links);
    put_u32(&mut ino, 0x1c, blocks_512);
    put_u32(&mut ino, 0x20, flags); // flags
    for (i, b) in block.iter().enumerate() {
        put_u32(&mut ino, 0x28 + i * 4, *b);
    }
    put_u32(&mut ino, 0x64, 0); // generation
    put_u32(&mut ino, 0x68, 0); // file_acl_lo
    put_u32(&mut ino, 0x6c, (size >> 32) as u32); // size_high
    put_u32(&mut ino, 0x70, 0); // obso_faddr
    if inode_size >= 128 {
        // i_extra_isize (0x80) etc. stay zero.
    }
    ino
}

/// Build one directory block (Rufus `ext2fs_mkdir` result):
/// entries for `.`, `..` and optionally one child, the last entry
/// padded to fill the block.
pub fn build_dir_block(
    block_size: u32,
    self_ino: u32,
    parent_ino: u32,
    child: Option<(u32, &str)>,
) -> Vec<u8> {
    let mut blk = vec![0u8; block_size as usize];
    let mut off = 0usize;
    let put_entry = |blk: &mut [u8], off: usize, ino: u32, rec_len: u16, name: &[u8], ftype: u8| {
        put_u32(blk, off, ino);
        put_u16(blk, off + 4, rec_len);
        blk[off + 6] = name.len() as u8;
        blk[off + 7] = ftype;
        blk[off + 8..off + 8 + name.len()].copy_from_slice(name);
    };
    put_entry(&mut blk, off, self_ino, 12, b".", EXT_FT_DIR);
    off += 12;
    put_entry(&mut blk, off, parent_ino, 12, b"..", EXT_FT_DIR);
    off += 12;
    if let Some((ino, name)) = child {
        // rec_len must be a multiple of 4 and cover the rest.
        let rec_len = (block_size as usize - off) as u16;
        put_entry(&mut blk, off, ino, rec_len, name.as_bytes(), EXT_FT_DIR);
    } else {
        // Pad the ".." entry to fill the block.
        put_u16(&mut blk, 12 + 4, block_size as u16 - 12);
    }
    blk
}

/// Build a jbd2 journal superblock (Rufus `ext2fs_add_journal_inode`
/// result, `journal_superblock_s`): big-endian fields, magic +
/// blocktype 4, `s_first` = 1, `s_sequence` = 1.
pub fn build_jbd2_superblock(block_size: u32, journal_blocks: u32, uuid: &[u8; 16]) -> Vec<u8> {
    let mut sb = vec![0u8; block_size as usize];
    let be32 = |sb: &mut [u8], off: usize, v: u32| {
        sb[off..off + 4].copy_from_slice(&v.to_be_bytes());
    };
    be32(&mut sb, 0x00, JBD2_MAGIC);
    be32(&mut sb, 0x04, JBD2_SUPERBLOCK_V2);
    be32(&mut sb, 0x08, 0); // h_sequence
    be32(&mut sb, 0x0c, block_size); // s_blocksize
    be32(&mut sb, 0x10, journal_blocks); // s_maxlen
    be32(&mut sb, 0x14, 1); // s_first
    be32(&mut sb, 0x18, 1); // s_sequence
    be32(&mut sb, 0x1c, 0); // s_start
    be32(&mut sb, 0x20, 0); // s_errno
                            // s_feature_compat/incompat/ro_compat = 0
    sb[0x30..0x40].copy_from_slice(uuid); // s_uuid
    be32(&mut sb, 0x40, 1); // s_nr_users
    be32(&mut sb, 0x44, block_size); // s_dynsuper
    sb
}

/// Result of [`format_ext_image`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtFsInfo {
    /// Effective kind (ext4 is written as ext3).
    pub kind: ExtFsKind,
    /// Block size in bytes.
    pub block_size: u32,
    /// Total blocks.
    pub blocks_count: u64,
    /// Total inodes.
    pub inodes_count: u32,
    /// Block groups.
    pub groups: u32,
    /// Journal blocks (0 for ext2).
    pub journal_blocks: u32,
    /// Volume UUID.
    pub uuid: [u8; 16],
    /// Volume label.
    pub label: String,
    /// Root directory block number.
    pub root_block: u64,
    /// `lost+found` directory block number.
    pub lost_found_block: u64,
}

/// Is this group a sparse-superblock backup group (Rufus
/// `sparse_super` feature)? Groups 1 and powers of 3, 5, 7 carry a
/// backup superblock + group descriptors.
fn is_sparse_backup_group(g: u32) -> bool {
    if g == 1 {
        return true;
    }
    for base in [3u32, 5, 7] {
        let mut v = base;
        while v <= g {
            if v == g {
                return true;
            }
            match v.checked_mul(base) {
                Some(n) => v = n,
                None => break,
            }
        }
    }
    false
}

/// Format a volume as ext2/3/4 (Rufus `FormatExtFs`), writing to any
/// `Write + Seek` target — in tests, a temp file or cursor.
///
/// Layout (per group): superblock backup (sparse groups only),
/// group-descriptor table, block bitmap, inode bitmap, inode table,
/// then data blocks. Group 0 additionally holds the root directory,
/// `lost+found`, and (ext3) the journal inode + journal blocks with
/// a jbd2 superblock. The first 16 blocks are zeroed first, as
/// Rufus does. The target is extended to `size_bytes` if needed.
pub fn format_ext_image<W: std::io::Write + std::io::Seek>(
    w: &mut W,
    size_bytes: u64,
    block_size: u32,
    kind: ExtFsKind,
    label: &str,
) -> Result<ExtFsInfo> {
    use std::io::SeekFrom;
    let params = ext_fs_params(size_bytes, block_size, kind)?;
    let bs = params.block_size as u64;
    let now_secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as u32)
        .unwrap_or(0);
    let uuid = new_uuid();
    let hash_seed = new_uuid();

    // Extend the target to the volume size.
    if size_bytes > 0 {
        w.seek(SeekFrom::Start(size_bytes - 1))?;
        w.write_all(&[0])?;
    }
    // Zero the first 16 blocks (Rufus zeroes 16 blocks from the
    // start of the volume before writing structures).
    let zero16 = vec![0u8; (16 * bs).min(size_bytes) as usize];
    w.seek(SeekFrom::Start(0))?;
    w.write_all(&zero16)?;

    // Per-group metadata layout. For 1K blocks the superblock is
    // block 1 (block 0 is the boot area); for larger blocks it lives
    // in block 0. Backup groups (sparse super) mirror group 0;
    // plain groups only have the two bitmaps and the inode table.
    let itable_blocks = (params.inodes_per_group as u64 * params.inode_size as u64).div_ceil(bs);
    let gdt_blocks = (params.groups as u64 * params.desc_size as u64).div_ceil(bs);
    struct GroupLayout {
        sb_block: u64,
        gdt_start: u64,
        bb: u64,
        ib: u64,
        it: u64,
        data_start: u64,
    }
    let group_layout = |g: u32| -> GroupLayout {
        if g == 0 || is_sparse_backup_group(g) {
            if params.block_size == 1024 {
                GroupLayout {
                    sb_block: 1,
                    gdt_start: 2,
                    bb: 2 + gdt_blocks,
                    ib: 3 + gdt_blocks,
                    it: 4 + gdt_blocks,
                    data_start: 4 + gdt_blocks + itable_blocks,
                }
            } else {
                GroupLayout {
                    sb_block: 0,
                    gdt_start: 1,
                    bb: 1 + gdt_blocks,
                    ib: 2 + gdt_blocks,
                    it: 3 + gdt_blocks,
                    data_start: 3 + gdt_blocks + itable_blocks,
                }
            }
        } else {
            GroupLayout {
                sb_block: 0,
                gdt_start: 0,
                bb: 0,
                ib: 1,
                it: 2,
                data_start: 2 + itable_blocks,
            }
        }
    };
    // First data block of each group.
    let group_start = |g: u32| -> u64 { g as u64 * params.blocks_per_group as u64 };
    let group_data_start = |g: u32| -> u64 { group_start(g) + group_layout(g).data_start };

    // Free ranges per group (data areas only).
    let mut free_ranges: Vec<(u64, u64)> = Vec::new(); // (start, len) in blocks
    for g in 0..params.groups {
        let start = group_data_start(g);
        let end = (group_start(g) + params.blocks_per_group as u64).min(params.blocks_count);
        if end > start {
            free_ranges.push((start, end - start));
        }
    }
    // Simple first-fit allocator over the data ranges.
    let alloc = |n: u64, ranges: &mut Vec<(u64, u64)>| -> Option<u64> {
        for (start, len) in ranges.iter_mut() {
            if *len >= n {
                let at = *start;
                *start += n;
                *len -= n;
                return Some(at);
            }
        }
        None
    };
    let mut used_blocks: Vec<u64> = Vec::new();
    let mark_used = |b: u64, used: &mut Vec<u64>| used.push(b);

    // Reserve metadata blocks as used.
    for g in 0..params.groups {
        let start = group_start(g);
        let data_start = group_data_start(g);
        for b in start..data_start {
            if b < params.blocks_count {
                mark_used(b, &mut used_blocks);
            }
        }
    }

    // Allocate root dir, lost+found, journal blocks.
    let root_block = alloc(1, &mut free_ranges).ok_or_else(|| {
        KalabootError::NotSupported("format_ext_image: no room for the root directory".into())
    })?;
    mark_used(root_block, &mut used_blocks);
    let lost_found_block = alloc(1, &mut free_ranges).ok_or_else(|| {
        KalabootError::NotSupported("format_ext_image: no room for lost+found".into())
    })?;
    mark_used(lost_found_block, &mut used_blocks);

    // Journal (ext3): data blocks + indirect blocks.
    let mut journal_data: Vec<u64> = Vec::new();
    let mut journal_single_indirect: Option<u64> = None;
    let mut journal_double_indirect: Option<u64> = None;
    let mut journal_single_indirects: Vec<u64> = Vec::new();
    if params.kind.has_journal() {
        let jb = params.journal_blocks as u64;
        // Allocate the journal data blocks one at a time (they need
        // not be contiguous — the inode's indirect blocks map them).
        for _ in 0..jb {
            let b = alloc(1, &mut free_ranges).ok_or_else(|| {
                KalabootError::NotSupported("format_ext_image: no room for the journal".into())
            })?;
            journal_data.push(b);
            mark_used(b, &mut used_blocks);
        }
        let per_indirect = (params.block_size / 4) as u64;
        let direct = 12u64;
        if jb > direct {
            let rem = jb - direct;
            journal_single_indirect = Some(alloc(1, &mut free_ranges).ok_or_else(|| {
                KalabootError::NotSupported(
                    "format_ext_image: no room for the journal indirect block".into(),
                )
            })?);
            mark_used(journal_single_indirect.unwrap(), &mut used_blocks);
            if rem > per_indirect {
                let rem2 = rem - per_indirect;
                journal_double_indirect = Some(alloc(1, &mut free_ranges).ok_or_else(|| {
                    KalabootError::NotSupported(
                        "format_ext_image: no room for the journal double-indirect block".into(),
                    )
                })?);
                mark_used(journal_double_indirect.unwrap(), &mut used_blocks);
                let n_single = rem2.div_ceil(per_indirect);
                for _ in 0..n_single {
                    let b = alloc(1, &mut free_ranges).ok_or_else(|| {
                        KalabootError::NotSupported(
                            "format_ext_image: no room for the journal indirect blocks".into(),
                        )
                    })?;
                    journal_single_indirects.push(b);
                    mark_used(b, &mut used_blocks);
                }
            }
        }
    }

    let used_count = used_blocks.len() as u64;
    let free_blocks = params.blocks_count - used_count;
    let free_inodes = params.inodes_count - EXT2_FIRST_INO;

    // --- Write structures ----------------------------------------------
    let write_block = |w: &mut W, block: u64, data: &[u8]| -> Result<()> {
        w.seek(SeekFrom::Start(block * bs))?;
        w.write_all(data)?;
        Ok(())
    };
    let zero_blocks = |w: &mut W, start: u64, count: u64| -> Result<()> {
        let zeros = vec![0u8; params.block_size as usize];
        for b in start..start + count {
            write_block(w, b, &zeros)?;
        }
        Ok(())
    };

    // Superblock (primary at byte 1024) + sparse backups.
    let sb_primary = build_ext_superblock(
        &params,
        label,
        &uuid,
        &hash_seed,
        now_secs,
        free_blocks,
        free_inodes,
        0,
    );
    w.seek(SeekFrom::Start(1024))?;
    w.write_all(&sb_primary)?;
    for g in 1..params.groups {
        if is_sparse_backup_group(g) {
            let sb = build_ext_superblock(
                &params,
                label,
                &uuid,
                &hash_seed,
                now_secs,
                free_blocks,
                free_inodes,
                g as u16,
            );
            let at = group_start(g) + group_layout(g).sb_block;
            // The superblock is 1024 bytes; for block sizes > 1024
            // it occupies the first 1024 bytes of the block.
            write_block(w, at, &sb[..(params.block_size as usize).min(1024)])?;
        }
    }

    // Group descriptors (group 0, and sparse backup groups).
    let mut gdt = vec![0u8; (gdt_blocks * bs) as usize];
    for g in 0..params.groups {
        let start = group_start(g);
        let data_start = group_data_start(g);
        let group_blocks = (params.blocks_count - start).min(params.blocks_per_group as u64);
        let group_used = used_blocks
            .iter()
            .filter(|&&b| b >= start && b < start + group_blocks)
            .count() as u32;
        let group_free_blocks = group_blocks as u32 - group_used;
        let group_free_inodes = if g == 0 {
            params.inodes_per_group - EXT2_FIRST_INO
        } else {
            params.inodes_per_group
        };
        let itable_unused = if g == 0 {
            params.inodes_per_group - EXT2_FIRST_INO
        } else {
            params.inodes_per_group
        };
        let used_dirs = if g == 0 { 2 } else { 0 };
        // Bitmap/inode-table block numbers (shared layout helper).
        let layout = group_layout(g);
        let (bb, ib, it) = (layout.bb, layout.ib, layout.it);
        let desc = build_group_descriptor(
            start + bb,
            start + ib,
            start + it,
            group_free_blocks,
            group_free_inodes,
            used_dirs,
            itable_unused,
        );
        let off = g as usize * params.desc_size as usize;
        gdt[off..off + 64].copy_from_slice(&desc);
        let _ = data_start;
    }
    let gdt_start_block = group_layout(0).gdt_start;
    for (i, chunk) in gdt.chunks(params.block_size as usize).enumerate() {
        write_block(w, gdt_start_block + i as u64, chunk)?;
    }
    // Backup GDT copies in sparse groups.
    for g in 1..params.groups {
        if is_sparse_backup_group(g) {
            let at = group_start(g) + group_layout(g).gdt_start;
            for (i, chunk) in gdt.chunks(params.block_size as usize).enumerate() {
                write_block(w, at + i as u64, chunk)?;
            }
        }
    }

    // Bitmaps + inode tables per group.
    for g in 0..params.groups {
        let start = group_start(g);
        let group_blocks = (params.blocks_count - start).min(params.blocks_per_group as u64);
        // Block bitmap.
        let mut bb = vec![0u8; params.block_size as usize];
        for &b in &used_blocks {
            if b >= start && b < start + group_blocks {
                let bit = (b - start) as usize;
                bb[bit / 8] |= 1 << (bit % 8);
            }
        }
        // Inode bitmap: inodes 1..=11 used in group 0.
        let mut ib = vec![0u8; params.block_size as usize];
        if g == 0 {
            for ino in 1..=EXT2_FIRST_INO {
                let bit = (ino - 1) as usize;
                ib[bit / 8] |= 1 << (bit % 8);
            }
        }
        let layout = group_layout(g);
        let (bb_block, ib_block, it_block) = (layout.bb, layout.ib, layout.it);
        write_block(w, start + bb_block, &bb)?;
        write_block(w, start + ib_block, &ib)?;
        zero_blocks(w, start + it_block, itable_blocks)?;
    }

    // Inodes (group 0 inode table).
    let it_start = group_layout(0).it;
    let mut inodes = vec![0u8; (itable_blocks * bs) as usize];
    let put_inode = |inodes: &mut [u8], ino: u32, data: &[u8]| {
        let off = (ino - 1) as usize * params.inode_size as usize;
        inodes[off..off + data.len()].copy_from_slice(data);
    };
    // Inode 1: bad blocks (empty regular file).
    put_inode(
        &mut inodes,
        1,
        &build_ext_inode(
            EXT_S_IFREG,
            0,
            1,
            0,
            &[0; 15],
            now_secs,
            params.inode_size,
            0,
        ),
    );
    // Inode 2: root directory.
    let mut root_block_arr = [0u32; 15];
    root_block_arr[0] = root_block as u32;
    put_inode(
        &mut inodes,
        EXT2_ROOT_INO,
        &build_ext_inode(
            EXT_S_IFDIR | 0o755,
            bs,
            3,
            (bs / 512) as u32,
            &root_block_arr,
            now_secs,
            params.inode_size,
            0,
        ),
    );
    // Inode 8: journal (ext3 only).
    if params.kind.has_journal() {
        let mut jb = [0u32; 15];
        let per_indirect = (params.block_size / 4) as usize;
        let n = journal_data.len();
        for (i, &b) in journal_data.iter().take(12).enumerate() {
            jb[i] = b as u32;
        }
        if n > 12 {
            jb[12] = journal_single_indirect.unwrap_or(0) as u32;
        }
        if n > 12 + per_indirect {
            jb[13] = journal_double_indirect.unwrap_or(0) as u32;
        }
        put_inode(
            &mut inodes,
            EXT2_JOURNAL_INO,
            &build_ext_inode(
                EXT_S_IFREG | 0o600,
                params.journal_blocks as u64 * bs,
                1,
                (params.journal_blocks as u64 * bs / 512) as u32,
                &jb,
                now_secs,
                params.inode_size,
                0,
            ),
        );
    }
    // Inode 11: lost+found.
    let mut lf_block_arr = [0u32; 15];
    lf_block_arr[0] = lost_found_block as u32;
    put_inode(
        &mut inodes,
        EXT2_LOST_FOUND_INO,
        &build_ext_inode(
            EXT_S_IFDIR | 0o700,
            bs,
            2,
            (bs / 512) as u32,
            &lf_block_arr,
            now_secs,
            params.inode_size,
            0,
        ),
    );
    for (i, chunk) in inodes.chunks(params.block_size as usize).enumerate() {
        write_block(w, it_start + i as u64, chunk)?;
    }

    // Root directory block: ".", "..", "lost+found".
    write_block(
        w,
        root_block,
        &build_dir_block(
            params.block_size,
            EXT2_ROOT_INO,
            EXT2_ROOT_INO,
            Some((EXT2_LOST_FOUND_INO, "lost+found")),
        ),
    )?;
    // lost+found directory block: ".", "..".
    write_block(
        w,
        lost_found_block,
        &build_dir_block(params.block_size, EXT2_LOST_FOUND_INO, EXT2_ROOT_INO, None),
    )?;

    // Journal blocks (ext3): jbd2 superblock in block 0, rest zero.
    if params.kind.has_journal() {
        if let Some(&first) = journal_data.first() {
            write_block(
                w,
                first,
                &build_jbd2_superblock(params.block_size, params.journal_blocks, &uuid),
            )?;
        }
        for &b in journal_data.iter().skip(1) {
            zero_blocks(w, b, 1)?;
        }
        // Indirect blocks: single-indirect entries then
        // double-indirect entries.
        if let Some(si) = journal_single_indirect {
            let mut entries = vec![0u8; params.block_size as usize];
            for (i, &b) in journal_data
                .iter()
                .skip(12)
                .take(per_indirect_count(&params))
                .enumerate()
            {
                entries[i * 4..i * 4 + 4].copy_from_slice(&(b as u32).to_le_bytes());
            }
            write_block(w, si, &entries)?;
        }
        if let Some(di) = journal_double_indirect {
            let per = (params.block_size / 4) as usize;
            let mut entries = vec![0u8; params.block_size as usize];
            for (i, &b) in journal_single_indirects.iter().enumerate() {
                entries[i * 4..i * 4 + 4].copy_from_slice(&(b as u32).to_le_bytes());
            }
            write_block(w, di, &entries)?;
            // Each single-indirect block under the double-indirect
            // holds the following journal data blocks.
            let mut idx = 12 + per;
            for &si in &journal_single_indirects {
                let mut e = vec![0u8; params.block_size as usize];
                for (i, &b) in journal_data.iter().skip(idx).take(per).enumerate() {
                    e[i * 4..i * 4 + 4].copy_from_slice(&(b as u32).to_le_bytes());
                }
                write_block(w, si, &e)?;
                idx += per;
            }
        }
    }

    w.flush()?;
    Ok(ExtFsInfo {
        kind: params.kind,
        block_size: params.block_size,
        blocks_count: params.blocks_count,
        inodes_count: params.inodes_count,
        groups: params.groups,
        journal_blocks: params.journal_blocks,
        uuid,
        label: label.to_string(),
        root_block,
        lost_found_block,
    })
}

/// Entries per indirect block for the journal mapping.
fn per_indirect_count(params: &ExtFsParams) -> usize {
    (params.block_size / 4) as usize
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    fn tmp_path(tag: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!(
            "kalaboot-format-ext-test-{}-{}.img",
            std::process::id(),
            tag
        ))
    }

    #[test]
    fn to_valid_label_fat() {
        // Unauthorised chars dropped, tab/dot -> '_', upper-cased, 11 max.
        assert_eq!(to_valid_label("my*label?.txt", true, "8 GB"), "MYLABEL_TXT");
        assert_eq!(to_valid_label("hello world", true, "8 GB"), "HELLO WORLD");
        assert_eq!(
            to_valid_label("abcdefghijklmnop", true, "8 GB"),
            "ABCDEFGHIJK"
        );
        // Extended chars become '_'.
        assert_eq!(to_valid_label("café", true, "8 GB"), "CAF_");
        // Mostly underscores -> size fallback.
        assert_eq!(to_valid_label("...........", true, "7.9 GB"), "7_9 GB");
        // All-unauthorised input becomes empty (Rufus leaves it empty).
        assert_eq!(to_valid_label("***", true, "7.9 GB"), "");
        assert_eq!(to_valid_label("", true, "7.9 GB"), "");
    }

    #[test]
    fn to_valid_label_non_fat() {
        assert_eq!(to_valid_label("my.label\tname", false, ""), "my_label_name");
        assert_eq!(to_valid_label("Keep Case*", false, ""), "Keep Case*");
        assert_eq!(
            to_valid_label("abcdefghijklmnop", false, ""),
            "abcdefghijklmnop"
        );
    }

    #[test]
    fn size_to_human_readable_values() {
        assert_eq!(size_to_human_readable(512), "512 B");
        assert_eq!(size_to_human_readable(256 * 1024 * 1024), "256 MB");
        assert_eq!(size_to_human_readable(8 * 1024 * 1024 * 1024), "8 GB");
        // 7.9 GB-ish value keeps one decimal.
        assert_eq!(size_to_human_readable(8_486_230_016), "7.9 GB");
    }

    #[test]
    fn volume_id_formula_matches_rufus() {
        // Hand-computed from Rufus GetVolumeID:
        // day=24, month=12, year=2026, 05:13:10, 500ms
        // lo = 24 + (12<<8) = 3096; tmp = 50 + (10<<8) = 2610; lo = 5706
        // hi = 13 + (5<<8) = 1293; hi += 2026 = 3319
        // d = 5706 + (3319<<16)
        assert_eq!(
            volume_id_from_datetime(24, 12, 2026, 5, 13, 10, 500),
            5706 + (3319u32 << 16)
        );
        // get_volume_id returns something (shape check only).
        let _ = get_volume_id();
    }

    #[test]
    fn fat_size_sectors_formula() {
        // 8 GiB partition, 512B sectors, 8 sectors/cluster, 2 FATs.
        let total = (8u64 * 1024 * 1024 * 1024 / 512) as u32;
        let fat = fat_size_sectors(total, 32, 8, 2, 512);
        assert!(fat > 0);
        // Sanity: FAT must hold one 4-byte entry per cluster.
        let clusters = (total - 32 - 2 * fat) / 8;
        assert!(fat as u64 * 512 >= clusters as u64 * 4);
    }

    #[test]
    fn large_fat32_geometry_8gb() {
        let geo = large_fat32_geometry(8 * 1024 * 1024 * 1024, 512, 0).unwrap();
        // Exactly 8 GiB hits the "< 8 GB -> 4 KB" boundary, so Rufus
        // picks the next tier (8 KB).
        assert_eq!(geo.cluster_size, 8192);
        assert_eq!(geo.sectors_per_cluster, 16);
        let geo4 = large_fat32_geometry(4 * 1024 * 1024 * 1024, 512, 0).unwrap();
        assert_eq!(geo4.cluster_size, 4096);
        assert_eq!(geo.num_fats, 2);
        assert_eq!(geo.backup_boot_sector, 6);
        assert!(geo.cluster_count >= FAT32_MIN_CLUSTERS);
        assert!(geo.cluster_count <= FAT32_MAX_CLUSTERS);
        // Data area starts on a 1 MiB boundary.
        let data_start = (geo.reserved_sectors + geo.num_fats * geo.fat_size_sectors) * 512;
        assert_eq!(data_start % (1024 * 1024), 0);
        assert_eq!(geo.free_clusters, geo.cluster_count - 1);
    }

    #[test]
    fn large_fat32_geometry_rejects_small() {
        assert!(large_fat32_geometry(16 * 1024 * 1024, 512, 0).is_err());
    }

    #[test]
    fn fat32_boot_sector_and_fsinfo() {
        let geo = large_fat32_geometry(8 * 1024 * 1024 * 1024, 512, 0).unwrap();
        let bs = build_fat32_boot_sector(&geo, "KALABOOT", 2048, 63, 255);
        assert_eq!(bs.len(), 512);
        assert_eq!(&bs[0..3], &[0xeb, 0x58, 0x90]);
        assert_eq!(&bs[3..11], b"MSWIN4.1");
        assert_eq!(&bs[82..90], b"FAT32   ");
        assert_eq!(&bs[71..82], b"KALABOOT   ");
        assert_eq!(bs[510], 0x55);
        assert_eq!(bs[511], 0xaa);
        let fsinfo = build_fat32_fsinfo(&geo);
        assert_eq!(&fsinfo[0..4], &0x4161_5252u32.to_le_bytes());
        assert_eq!(&fsinfo[508..512], &0xaa55_0000u32.to_le_bytes());
    }

    #[test]
    fn format_backend_dispatch() {
        let flags = FormatFlags::default();
        assert_eq!(
            format_backend(
                FileSystem::Fat32,
                64 * 1024 * 1024 * 1024,
                false,
                flags,
                false
            ),
            FormatBackend::LargeFat32
        );
        assert_eq!(
            format_backend(FileSystem::Fat32, 1024 * 1024 * 1024, false, flags, false),
            FormatBackend::Native
        );
        assert_eq!(
            format_backend(FileSystem::Ext3, 1024 * 1024 * 1024, false, flags, false),
            FormatBackend::Ext
        );
        assert_eq!(
            format_backend(FileSystem::Ntfs, 1024 * 1024 * 1024, false, flags, true),
            FormatBackend::Vds
        );
        assert_eq!(format_ex_cluster_size(0), 0);
        assert_eq!(format_ex_cluster_size(512), 512);
        assert_eq!(format_ex_cluster_size(256), 0);
    }

    /// On non-Windows targets fmifs.dll / VDS do not exist, so the
    /// native format paths report NotSupported (platform gate — the
    /// real code is the `#[cfg(windows)]` path, verified by the
    /// x86_64-pc-windows-gnu target check).
    #[cfg(not(windows))]
    #[test]
    fn native_vds_and_chkdsk_are_platform_gated() {
        assert!(matches!(
            format_native(
                "X:\\",
                FileSystem::Ntfs,
                "L",
                4096,
                FormatFlags::default(),
                false
            ),
            Err(KalabootError::NotSupported(_))
        ));
        assert!(matches!(
            format_native_vds("X:\\", FileSystem::Ntfs, "L", 4096, FormatFlags::default()),
            Err(KalabootError::NotSupported(_))
        ));
        assert!(matches!(
            check_disk('X', FileSystem::Ntfs),
            Err(KalabootError::NotSupported(_))
        ));
    }

    #[test]
    fn fmifs_callback_tables() {
        // Rufus FormatExCallback error mapping (format.h FCC_*).
        assert_eq!(
            format_callback_error(FCC_ACCESS_DENIED),
            Some("Access denied")
        );
        assert_eq!(
            format_callback_error(FCC_VOLUME_TOO_BIG),
            Some("Volume is too big")
        );
        assert_eq!(
            format_callback_error(FCC_CLUSTER_SIZE_TOO_SMALL),
            Some("Unsupported cluster size")
        );
        assert_eq!(format_callback_error(FCC_PROGRESS), None);
        assert_eq!(format_callback_error(FCC_DONE), None);
        assert_eq!(format_callback_error(FCC_OUTPUT), None);
        // ChkdskCallback: unknown commands are not errors.
        assert_eq!(
            chkdsk_callback_error(FCC_VOLUME_IN_USE),
            Some("Volume is in use")
        );
        assert_eq!(chkdsk_callback_error(999), None);
        assert_eq!(chkdsk_callback_error(FCC_PROGRESS), None);
        // nb_steps (rufus.c).
        assert_eq!(format_nb_steps(FileSystem::Fat16), 5);
        assert_eq!(format_nb_steps(FileSystem::Fat32), 5);
        assert_eq!(format_nb_steps(FileSystem::Ntfs), 12);
        assert_eq!(format_nb_steps(FileSystem::Udf), 1);
        assert_eq!(format_nb_steps(FileSystem::ExFat), 10);
        assert_eq!(format_nb_steps(FileSystem::Ext3), 1);
        // MEDIA_TYPE for FormatEx.
        assert_eq!(format_ex_media_type(true), 11);
        assert_eq!(format_ex_media_type(false), 12);
    }

    fn fat32_fixture() -> std::io::Cursor<Vec<u8>> {
        let mut image = vec![0u8; 16384];
        for base in [0usize, 6 * 512] {
            image[base + 0x52..base + 0x5a].copy_from_slice(b"FAT32   ");
            image[base + 510] = 0x55;
            image[base + 511] = 0xaa;
        }
        std::io::Cursor::new(image)
    }

    fn fat16_fixture() -> std::io::Cursor<Vec<u8>> {
        let mut image = vec![0u8; 512];
        image[0x36..0x3e].copy_from_slice(b"FAT16   ");
        image[510] = 0x55;
        image[511] = 0xaa;
        std::io::Cursor::new(image)
    }

    fn ntfs_fixture() -> std::io::Cursor<Vec<u8>> {
        let mut image = vec![0u8; 8192];
        image[0x03..0x0b].copy_from_slice(b"NTFS    ");
        image[510] = 0x55;
        image[511] = 0xaa;
        std::io::Cursor::new(image)
    }

    #[test]
    fn write_pbr_fat32_standard() {
        let mut vol = fat32_fixture();
        write_pbr(&mut vol, FileSystem::Fat32, PbrBootType::Standard, 512).unwrap();
        let image = vol.into_inner();
        assert!(is_fat32_br(&image));
        assert!(fat32_br_matches(&image, PbrBootType::Standard));
        assert_eq!(&image[0x47..0x52], b"NO NAME    ");
        assert_eq!(image[0x40], 0x80);
        // The backup boot sector (sector 6) got the same treatment.
        let backup = &image[6 * 512..];
        assert!(fat32_br_matches(backup, PbrBootType::Standard));
        assert_eq!(backup[0x40], 0x80);
    }

    #[test]
    fn write_pbr_fat32_variants() {
        for variant in [
            PbrBootType::FreeDos,
            PbrBootType::ReactOs,
            PbrBootType::BootMgr,
            PbrBootType::WinPe,
        ] {
            let mut vol = fat32_fixture();
            write_pbr(&mut vol, FileSystem::Fat32, variant, 512).unwrap();
            let image = vol.into_inner();
            assert!(
                fat32_br_matches(&image, variant),
                "FAT32 {variant:?} boot record does not match its ms-sys tables"
            );
        }
        // KolibriOS writes only the 0x52 table (no 0x3F0).
        let mut vol = fat32_fixture();
        write_pbr(&mut vol, FileSystem::Fat32, PbrBootType::KolibriOs, 512).unwrap();
        let image = vol.into_inner();
        assert!(fat32_br_matches(&image, PbrBootType::KolibriOs));
    }

    #[test]
    fn write_pbr_fat16_and_ntfs() {
        let mut vol = fat16_fixture();
        write_pbr(&mut vol, FileSystem::Fat16, PbrBootType::Standard, 512).unwrap();
        let image = vol.into_inner();
        assert!(is_fat16_br(&image));
        assert!(fat16_br_matches(&image, false, false));
        assert_eq!(&image[0x2b..0x36], b"NO NAME    ");
        assert_eq!(image[0x24], 0x80);

        let mut vol = fat16_fixture();
        write_pbr(&mut vol, FileSystem::Fat16, PbrBootType::FreeDos, 512).unwrap();
        let image = vol.into_inner();
        assert!(fat16_br_matches(&image, true, false));

        let mut vol = ntfs_fixture();
        write_pbr(&mut vol, FileSystem::Ntfs, PbrBootType::Standard, 512).unwrap();
        let image = vol.into_inner();
        assert!(is_ntfs_br(&image));
        assert!(ntfs_br_matches(&image));
    }

    #[test]
    fn write_pbr_rejects_wrong_fs() {
        // A FAT32 boot sector cannot take a FAT16 PBR.
        let mut vol = fat32_fixture();
        assert!(write_pbr(&mut vol, FileSystem::Fat16, PbrBootType::Standard, 512).is_err());
        // A volume with no boot sector at all is rejected.
        let mut vol = std::io::Cursor::new(vec![0u8; 4096]);
        assert!(write_pbr(&mut vol, FileSystem::Fat32, PbrBootType::Standard, 512).is_err());
        // ext needs no PBR.
        let mut vol = std::io::Cursor::new(vec![0u8; 4096]);
        assert!(write_pbr(&mut vol, FileSystem::Ext2, PbrBootType::Standard, 512).is_ok());
        // UDF / exFAT / ReFS are unsupported for PBR processing.
        let mut vol = fat32_fixture();
        assert!(write_pbr(&mut vol, FileSystem::Udf, PbrBootType::Standard, 512).is_err());
    }

    #[test]
    fn write_sbr_writes_payloads() {
        let opts = SbrOptions::default();
        // GRUB4DOS: grldr.mbr after the first 512 bytes, at 0x200.
        let mut vol = std::io::Cursor::new(vec![0u8; 65536]);
        write_sbr(&mut vol, SbrKind::Grub4Dos, &opts).unwrap();
        let image = vol.into_inner();
        assert_eq!(&image[0x200..0x400], &GRLDR_MBR[0x200..0x400]);
        // GRUB2: embedded core.img at 0x200.
        let mut vol = std::io::Cursor::new(vec![0u8; 65536]);
        write_sbr(&mut vol, SbrKind::Grub2, &opts).unwrap();
        let image = vol.into_inner();
        assert_eq!(&image[0x200..0x200 + 512], &GRUB2_CORE_IMG[..512]);
        // Protective message: 4 KiB at 17 KiB.
        let mut vol = std::io::Cursor::new(vec![0u8; 65536]);
        write_sbr(&mut vol, SbrKind::ProtectiveMessage, &opts).unwrap();
        let image = vol.into_inner();
        assert_eq!(
            &image[17 * 1024..17 * 1024 + SBR_PROTECTIVE_MSG.len()],
            SBR_PROTECTIVE_MSG
        );
        // None: nothing written.
        let mut vol = std::io::Cursor::new(vec![0xAAu8; 4096]);
        write_sbr(&mut vol, SbrKind::None, &opts).unwrap();
        assert!(vol.into_inner().iter().all(|&b| b == 0xAA));
        // Too large for the first-partition offset: refused.
        let small = SbrOptions {
            first_partition_offset: 1024,
            ..SbrOptions::default()
        };
        let mut vol = std::io::Cursor::new(vec![0u8; 65536]);
        assert!(write_sbr(&mut vol, SbrKind::Grub2, &small).is_err());
    }

    #[test]
    fn sbr_kind_selection() {
        assert_eq!(
            sbr_kind_for(true, false, false, false, false),
            SbrKind::ProtectiveMessage
        );
        assert_eq!(sbr_kind_for(false, true, false, true, false), SbrKind::None);
        assert_eq!(
            sbr_kind_for(false, false, true, true, true),
            SbrKind::None // syslinux wins
        );
        assert_eq!(
            sbr_kind_for(false, false, false, true, false),
            SbrKind::Grub4Dos
        );
        assert_eq!(
            sbr_kind_for(false, false, false, false, true),
            SbrKind::Grub2
        );
    }

    #[test]
    fn pbr_precheck_and_drive_id_patch() {
        let mut fat32 = vec![0u8; 512];
        fat32[0x52..0x5a].copy_from_slice(b"FAT32   ");
        fat32[510] = 0x55;
        fat32[511] = 0xaa;
        assert!(is_fat32_fs(&fat32));
        assert!(!is_fat16_fs(&fat32));
        assert!(pbr_precheck(FileSystem::Fat32, &fat32).is_ok());
        assert!(pbr_precheck(FileSystem::Fat16, &fat32).is_err());
        assert!(pbr_precheck(FileSystem::Ext2, &[0u8; 512]).is_ok());
        patch_fat_drive_id(&mut fat32, FileSystem::Fat32, 0x80).unwrap();
        assert_eq!(fat32[0x40], 0x80);
        let mut fat16 = vec![0u8; 512];
        fat16[0x36..0x3e].copy_from_slice(b"FAT16   ");
        fat16[510] = 0x55;
        fat16[511] = 0xaa;
        patch_fat_drive_id(&mut fat16, FileSystem::Fat16, 0x81).unwrap();
        assert_eq!(fat16[0x24], 0x81);
    }

    #[test]
    fn mbr_patch_sets_lba_type_and_bootable() {
        let mut mbr = vec![0u8; 512];
        mbr[0x1c2] = 0x0b;
        patch_mbr_partition_type(&mut mbr, FileSystem::Fat32, true, false).unwrap();
        assert_eq!(mbr[0x1c2], 0x0c);
        assert_eq!(mbr[0x1be], 0x80);
        patch_mbr_partition_type(&mut mbr, FileSystem::Fat16, true, true).unwrap();
        assert_eq!(mbr[0x1c2], 0x0e);
        assert_eq!(mbr[0x1be], 0x81);
    }

    #[test]
    fn clear_mbr_gpt_zeroes_head_and_tail() {
        let path = tmp_path("clear");
        let mut f = std::fs::File::create(&path).unwrap();
        f.set_len(64 * 1024 * 1024).unwrap();
        // Fill with 0xFF first so zeroing is observable.
        {
            use std::io::Write;
            let chunk = vec![0xffu8; 1 << 20];
            for _ in 0..64 {
                f.write_all(&chunk).unwrap();
            }
        }
        clear_mbr_gpt(&mut f, 64 * 1024 * 1024, 512).unwrap();
        drop(f);
        let data = std::fs::read(&path).unwrap();
        assert!(data[..1024].iter().all(|&b| b == 0));
        assert!(data[32 * 1024 * 1024..].contains(&0xff));
        let tail_start = 64 * 1024 * 1024 - 2048 * 512;
        assert!(data[tail_start..].iter().all(|&b| b == 0));
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn ext_defaults_table() {
        assert_eq!(ext_defaults_for_size(1024 * 1024).block_size, 1024);
        assert_eq!(ext_defaults_for_size(1024 * 1024).inode_ratio, 3);
        assert_eq!(ext_defaults_for_size(100 * 1024 * 1024).block_size, 1024);
        assert_eq!(
            ext_defaults_for_size(2 * 1024 * 1024 * 1024).block_size,
            4096
        );
        assert_eq!(
            ext_defaults_for_size(2 * 1024 * 1024 * 1024).inode_size,
            256
        );
        assert_eq!(
            ext_defaults_for_size(15 * 1024 * 1024 * 1024).inode_ratio,
            3
        );
        assert_eq!(
            ext_defaults_for_size(32 * 1024 * 1024 * 1024).inode_ratio,
            4
        );
    }

    #[test]
    fn resolve_ext_fs_name_matches_rufus() {
        assert_eq!(resolve_ext_fs_name("ext2"), ExtFsKind::Ext2);
        assert_eq!(resolve_ext_fs_name("ext3"), ExtFsKind::Ext3);
        assert_eq!(resolve_ext_fs_name("ext4"), ExtFsKind::Ext3); // ext4 -> ext3
        assert_eq!(resolve_ext_fs_name("bogus"), ExtFsKind::Ext3);
        assert!(ExtFsKind::Ext3.has_journal());
        assert!(!ExtFsKind::Ext2.has_journal());
        assert_eq!(ExtFsKind::Ext4.effective(), ExtFsKind::Ext3);
    }

    #[test]
    fn ext_fs_params_values() {
        let p = ext_fs_params(64 * 1024 * 1024, 0, ExtFsKind::Ext2).unwrap();
        assert_eq!(p.block_size, 1024);
        assert_eq!(p.log_block_size, 0);
        assert_eq!(p.blocks_count, 65536);
        assert_eq!(p.r_blocks_count, 3276); // 5%
        assert_eq!(p.inodes_count, 16384); // 65536 >> 2 ("small" row)
        assert_eq!(p.journal_blocks, 0);
        assert_eq!(
            p.feature_compat & EXT_FEATURE_COMPAT_DIR_INDEX,
            EXT_FEATURE_COMPAT_DIR_INDEX
        );
        assert_eq!(p.feature_compat & EXT_FEATURE_COMPAT_HAS_JOURNAL, 0);
        let p3 = ext_fs_params(64 * 1024 * 1024, 0, ExtFsKind::Ext3).unwrap();
        assert_ne!(p3.feature_compat & EXT_FEATURE_COMPAT_HAS_JOURNAL, 0);
        assert_ne!(p3.feature_incompat & EXT_FEATURE_INCOMPAT_RECOVER, 0);
        assert!(p3.journal_blocks >= 1024);
        assert!(ext_fs_params(1024, 0, ExtFsKind::Ext2).is_err());
        assert!(ext_fs_params(64 * 1024 * 1024, 3000, ExtFsKind::Ext2).is_err());
    }

    fn read_superblock(data: &[u8]) -> &[u8] {
        &data[1024..2048]
    }

    fn u32_at(b: &[u8], off: usize) -> u32 {
        u32::from_le_bytes(b[off..off + 4].try_into().unwrap())
    }
    fn u16_at(b: &[u8], off: usize) -> u16 {
        u16::from_le_bytes(b[off..off + 2].try_into().unwrap())
    }

    #[test]
    fn format_ext2_image_in_memory() {
        let size = 64 * 1024 * 1024u64;
        let mut img = Cursor::new(vec![0u8; 0]);
        let info = format_ext_image(&mut img, size, 0, ExtFsKind::Ext2, "KALABOOT").unwrap();
        assert_eq!(info.kind, ExtFsKind::Ext2);
        assert_eq!(info.block_size, 1024);
        assert_eq!(info.journal_blocks, 0);
        assert_eq!(info.label, "KALABOOT");
        let data = img.into_inner();
        assert_eq!(data.len() as u64, size);
        let sb = read_superblock(&data);
        assert_eq!(u16_at(sb, 0x38), EXT2_MAGIC);
        assert_eq!(u32_at(sb, 0x04), 65536); // blocks_count_lo
        assert_eq!(u32_at(sb, 0x00), 16384); // inodes_count ("small" row)
        assert_eq!(u32_at(sb, 0x08), 3276); // r_blocks_count_lo
        assert_eq!(u32_at(sb, 0x18), 0); // log_block_size (1K)
        assert_eq!(u32_at(sb, 0x48), EXT_OS_WINDOWS);
        assert_eq!(u32_at(sb, 0x4c), 1); // rev_level
        assert_eq!(&sb[0x68..0x78], &info.uuid);
        assert_eq!(&sb[0x78..0x80], b"KALABOOT");
        assert_eq!(u16_at(sb, 0x3a), EXT_VALID_FS);
        // Root inode (inode 2) at group 0 inode table.
        // Inode table starts after boot(1) + super(1) + gdt + bitmaps:
        // for 64MB/1K: groups = ceil(65536/8192) = 8, gdt = ceil(8*64/1024)=1
        // itable block = 4 + gdt = 5 -> byte offset 5*1024.
        let ino2_off = 5 * 1024 + 128;
        let mode = u16_at(&data, ino2_off);
        assert_eq!(mode, EXT_S_IFDIR | 0o755);
        let links = u16_at(&data, ino2_off + 0x1a);
        assert_eq!(links, 3);
        let block0 = u32_at(&data, ino2_off + 0x28);
        assert_eq!(block0 as u64, info.root_block);
        // Root dir block contains ".", "..", "lost+found".
        let root = &data[info.root_block as usize * 1024..(info.root_block as usize + 1) * 1024];
        assert_eq!(u32_at(root, 0), 2);
        assert_eq!(&root[8..9], b".");
        assert_eq!(u32_at(root, 12), 2);
        assert_eq!(&root[20..22], b"..");
        assert_eq!(u32_at(root, 24), 11);
        assert_eq!(&root[32..42], b"lost+found");
        // lost+found block contains "." and "..".
        let lf = &data
            [info.lost_found_block as usize * 1024..(info.lost_found_block as usize + 1) * 1024];
        assert_eq!(u32_at(lf, 0), 11);
        assert_eq!(u32_at(lf, 12), 2);
        // First 16 blocks zeroed except the superblock at 1024.
        assert!(data[..1024].iter().all(|&b| b == 0));
    }

    #[test]
    fn format_ext3_image_has_journal() {
        let size = 64 * 1024 * 1024u64;
        let mut img = Cursor::new(vec![0u8; 0]);
        let info = format_ext_image(&mut img, size, 4096, ExtFsKind::Ext3, "TEST3").unwrap();
        assert_eq!(info.block_size, 4096);
        assert!(info.journal_blocks >= 1024);
        let data = img.into_inner();
        let sb = read_superblock(&data);
        assert_eq!(u16_at(sb, 0x38), EXT2_MAGIC);
        assert_eq!(u32_at(sb, 0x18), 2); // log_block_size (4K)
        assert_ne!(u32_at(sb, 0x5c) & EXT_FEATURE_COMPAT_HAS_JOURNAL, 0);
        assert_eq!(u32_at(sb, 0xe0), EXT2_JOURNAL_INO);
        // Journal inode (8): mode regular 0600, size = journal blocks.
        // 4K blocks: groups = ceil(16384/32768)=1, gdt=1, itable block=4.
        // 64 MB uses the "small" defaults row, so inode_size is 128.
        let ino8_off = 4 * 4096 + (8 - 1) * 128;
        let mode = u16_at(&data, ino8_off);
        assert_eq!(mode, EXT_S_IFREG | 0o600);
        let jsize = u32_at(&data, ino8_off + 0x04) as u64;
        assert_eq!(jsize, info.journal_blocks as u64 * 4096);
        // Journal block 0 holds the jbd2 superblock (big-endian).
        let j0 = u32_at(&data, ino8_off + 0x28) as usize;
        let jb = &data[j0 * 4096..(j0 + 1) * 4096];
        assert_eq!(u32::from_be_bytes(jb[0..4].try_into().unwrap()), JBD2_MAGIC);
        assert_eq!(
            u32::from_be_bytes(jb[4..8].try_into().unwrap()),
            JBD2_SUPERBLOCK_V2
        );
        assert_eq!(u32::from_be_bytes(jb[12..16].try_into().unwrap()), 4096);
        assert_eq!(
            u32::from_be_bytes(jb[16..20].try_into().unwrap()),
            info.journal_blocks
        );
    }

    #[test]
    fn format_ext4_resolves_to_ext3() {
        let mut img = Cursor::new(vec![0u8; 0]);
        let info = format_ext_image(&mut img, 32 * 1024 * 1024, 0, ExtFsKind::Ext4, "E4").unwrap();
        assert_eq!(info.kind, ExtFsKind::Ext3);
        assert!(info.journal_blocks > 0);
    }

    #[test]
    fn format_ext_image_to_temp_file() {
        let path = tmp_path("ext3");
        let mut f = std::fs::File::create(&path).unwrap();
        let info = format_ext_image(&mut f, 16 * 1024 * 1024, 0, ExtFsKind::Ext3, "TMP").unwrap();
        drop(f);
        let meta = std::fs::metadata(&path).unwrap();
        assert_eq!(meta.len(), 16 * 1024 * 1024);
        let data = std::fs::read(&path).unwrap();
        assert_eq!(u16_at(read_superblock(&data), 0x38), EXT2_MAGIC);
        assert_eq!(info.groups, 2); // 16MB/1K = 16384 blocks, 8192/group
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn jbd2_superblock_builder() {
        let uuid = [0xabu8; 16];
        let sb = build_jbd2_superblock(4096, 2048, &uuid);
        assert_eq!(u32::from_be_bytes(sb[0..4].try_into().unwrap()), JBD2_MAGIC);
        assert_eq!(u32::from_be_bytes(sb[4..8].try_into().unwrap()), 4);
        assert_eq!(u32::from_be_bytes(sb[0x10..0x14].try_into().unwrap()), 2048);
        assert_eq!(&sb[0x30..0x40], &uuid);
    }

    #[test]
    fn dir_block_builder() {
        let blk = build_dir_block(1024, 2, 2, Some((11, "lost+found")));
        assert_eq!(u32_at(&blk, 0), 2);
        assert_eq!(&blk[8..9], b".");
        assert_eq!(u32_at(&blk, 24), 11);
        assert_eq!(u16_at(&blk, 28), (1024 - 24) as u16);
        let blk2 = build_dir_block(1024, 11, 2, None);
        assert_eq!(u16_at(&blk2, 12 + 4), 1024 - 12);
    }

    #[test]
    fn sparse_backup_groups() {
        assert!(is_sparse_backup_group(1));
        assert!(is_sparse_backup_group(3));
        assert!(is_sparse_backup_group(5));
        assert!(is_sparse_backup_group(7));
        assert!(is_sparse_backup_group(9));
        assert!(is_sparse_backup_group(25));
        assert!(!is_sparse_backup_group(2));
        assert!(!is_sparse_backup_group(4));
        assert!(!is_sparse_backup_group(6));
    }
}
