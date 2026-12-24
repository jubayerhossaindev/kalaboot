//! Partition tables and filesystem formatting (FR-11–FR-14, Phases 58–59).
//!
//! Implemented here, natively in Rust, on an image file or a raw device
//! path (the same file handle the DD writer uses):
//! - [`write_mbr`] — classic MBR with one partition.
//! - [`write_gpt`] — GPT with protective MBR, primary + backup headers
//!   and one partition (basic data or EFI System Partition).
//! - [`format_fat32`] — minimal but valid FAT32 (BPB, FSInfo, two FATs,
//!   root directory with volume label).
//!
//! NTFS is **not** written natively — see [`ntfs_strategy`] (Phase 31
//! spike decision, risk R1). Tests operate on temp files only.

use crate::error::KalabootError;
use crate::write::{open_target_rw, seek_to};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;

#[cfg(test)]
use std::fs::File;

/// Sector size used by all writers in this module.
pub const SECTOR_SIZE: u64 = 512;

/// First partition LBA (1 MiB alignment, Rufus-style).
pub const FIRST_PARTITION_LBA: u64 = 2048;

/// Kind of the single GPT partition [`write_gpt`] creates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GptPartitionKind {
    /// Microsoft basic data partition (NTFS/exFAT data).
    BasicData,
    /// EFI System Partition (FAT32 boot partition, UEFI:NTFS split).
    EfiSystem,
}

impl GptPartitionKind {
    /// Partition-type GUID, stored little-endian as on disk.
    fn type_guid(self) -> [u8; 16] {
        match self {
            // EBD0A0A2-B9E5-4433-87C0-68B6B72699C7
            GptPartitionKind::BasicData => [
                0xA2, 0xA0, 0xD0, 0xEB, 0xE5, 0xB9, 0x33, 0x44, 0x87, 0xC0, 0x68, 0xB6, 0xB7, 0x26,
                0x99, 0xC7,
            ],
            // C12A7328-F81F-11D2-BA4B-00A0C93EC93B
            GptPartitionKind::EfiSystem => [
                0x28, 0x73, 0x2A, 0xC1, 0x1F, 0xF8, 0xD2, 0x11, 0xBA, 0x4B, 0x00, 0xA0, 0xC9, 0x3E,
                0xC9, 0x3B,
            ],
        }
    }
}

/// The Phase 31 spike decision for NTFS (risk R1, PRD FR-13).
///
/// KalaBoot does **not** ship a native Rust NTFS writer: no maintained
/// native NTFS writer exists for Rust, and writing NTFS by hand risks
/// silent corruption of the user's installer media. Instead:
/// 1. On Windows, NTFS formatting goes through the OS format path
///    (`FormatEx` / VDS `IVdsVolumeMF::Format`), exactly as Rufus does
///    in `format.c` — the OS owns the filesystem structures.
/// 2. For UEFI boot with `install.wim` over 4 GiB (FAT32 cannot hold
///    it), KalaBoot uses the UEFI:NTFS split: a small FAT32 EFI System
///    Partition holding the UEFI:NTFS bootloader plus an NTFS data
///    partition with the installer files. The FAT32 boot partition is
///    written by [`format_fat32`] and the GPT by [`write_gpt`].
/// 3. A native NTFS writer must never be claimed; if the OS format path
///    is unavailable the operation fails with `NotSupported`.
pub fn ntfs_strategy() -> &'static str {
    "NTFS via OS format path on Windows (FormatEx/VDS), NOT a native Rust \
     NTFS writer; UEFI:NTFS split (small FAT32 boot + NTFS data) for \
     >4GB install.wim (see format::ntfs_strategy)."
}

// ---------------------------------------------------------------------------
// CRC-32 (IEEE 802.3, poly 0xEDB88320) — used by GPT headers/entries.
// ---------------------------------------------------------------------------

fn crc32_table() -> &'static [u32; 256] {
    use std::sync::OnceLock;
    static TABLE: OnceLock<[u32; 256]> = OnceLock::new();
    TABLE.get_or_init(|| {
        let mut table = [0u32; 256];
        for (i, slot) in table.iter_mut().enumerate() {
            let mut crc = i as u32;
            for _ in 0..8 {
                crc = if crc & 1 != 0 {
                    0xEDB8_8320 ^ (crc >> 1)
                } else {
                    crc >> 1
                };
            }
            *slot = crc;
        }
        table
    })
}

/// CRC-32 (IEEE) of `data`.
pub fn crc32(data: &[u8]) -> u32 {
    let table = crc32_table();
    let mut crc = 0xFFFF_FFFFu32;
    for &b in data {
        crc = table[((crc ^ u32::from(b)) & 0xFF) as usize] ^ (crc >> 8);
    }
    crc ^ 0xFFFF_FFFF
}

// ---------------------------------------------------------------------------
// MBR
// ---------------------------------------------------------------------------

/// Write a classic MBR with a single partition at `path`.
///
/// `partition_type`: `0x0C` (FAT32 LBA), `0x07` (NTFS), `0x83` (Linux),
/// ... `bootable` sets the `0x80` active flag. The partition starts at
/// LBA 2048 (1 MiB aligned) and spans the rest of the image. The file
/// must already be at least one sector long.
pub fn write_mbr(path: &Path, partition_type: u8, bootable: bool) -> Result<(), KalabootError> {
    let mut file = open_target_rw(path)?;
    let size = file.metadata().map_err(KalabootError::Io)?.len();
    if size < SECTOR_SIZE {
        return Err(KalabootError::NotSupported(
            "image smaller than one sector cannot hold an MBR".to_string(),
        ));
    }
    let total_sectors = size / SECTOR_SIZE;
    if total_sectors <= FIRST_PARTITION_LBA {
        return Err(KalabootError::NotSupported(
            "image too small for an MBR partition (needs > 1 MiB)".to_string(),
        ));
    }
    let part_sectors = (total_sectors - FIRST_PARTITION_LBA).min(u64::from(u32::MAX));

    let mut mbr = [0u8; SECTOR_SIZE as usize];
    // Partition entry at offset 446.
    let e = &mut mbr[446..462];
    e[0] = if bootable { 0x80 } else { 0x00 };
    e[1] = 0x00; // CHS first: head 0
    e[2] = 0x02; // sector 2
    e[3] = 0x00; // cylinder 0
    e[4] = partition_type;
    e[5] = 0xFF; // CHS last (clamped)
    e[6] = 0xFF;
    e[7] = 0xFF;
    e[8..12].copy_from_slice(&(FIRST_PARTITION_LBA as u32).to_le_bytes());
    e[12..16].copy_from_slice(&(part_sectors as u32).to_le_bytes());
    mbr[510] = 0x55;
    mbr[511] = 0xAA;
    seek_to(&mut file, 0)?;
    file.write_all(&mbr).map_err(KalabootError::Io)?;
    file.sync_all().map_err(KalabootError::Io)?;
    Ok(())
}

// ---------------------------------------------------------------------------
// GPT
// ---------------------------------------------------------------------------

/// Number of partition entries in the GPT array (UEFI spec default).
pub const GPT_NUM_ENTRIES: u32 = 128;
/// Size of one partition entry in bytes (UEFI spec).
pub const GPT_ENTRY_SIZE: u32 = 128;

/// Fixed disk GUID used for GPT images written by KalaBoot.
/// (Deterministic on purpose: image builds are reproducible.)
const DISK_GUID: [u8; 16] = [
    0x4B, 0x41, 0x4C, 0x41, 0x42, 0x4F, 0x4F, 0x54, 0x2D, 0x47, 0x50, 0x54, 0x2D, 0x30, 0x30, 0x31,
];
/// Fixed unique GUID for the single partition.
const PARTITION_GUID: [u8; 16] = [
    0x4B, 0x41, 0x4C, 0x41, 0x42, 0x4F, 0x4F, 0x54, 0x2D, 0x50, 0x41, 0x52, 0x54, 0x2D, 0x30, 0x31,
];

/// Write a GPT (protective MBR + primary + backup headers, one partition)
/// at `path`. The partition starts at the 1 MiB boundary (LBA 2048,
/// Rufus-style alignment) and spans to the last usable LBA, and is of
/// `kind`. The header's first usable LBA stays 34 (GPT spec); only the
/// partition itself is 1 MiB aligned. The image must be at least 67
/// sectors (34 + 32 + 1) — real USB sticks always are. On an image too
/// small for 1 MiB alignment (first usable LBA 2048 past the last
/// usable LBA, e.g. the 1 MiB test fixture), the partition falls back
/// to the first usable LBA (34) instead of failing.
pub fn write_gpt(path: &Path, kind: GptPartitionKind) -> Result<(), KalabootError> {
    let size = std::fs::metadata(path)
        .map_err(|e| crate::error::io_with_path(e, path))?
        .len();
    let total_sectors = size / SECTOR_SIZE;
    if total_sectors < 67 {
        return Err(KalabootError::NotSupported(
            "image too small for GPT (needs at least 67 sectors)".to_string(),
        ));
    }
    let last_usable = total_sectors - 1 - 32;
    let first = if FIRST_PARTITION_LBA <= last_usable {
        FIRST_PARTITION_LBA
    } else {
        GPT_FIRST_USABLE_LBA
    };
    write_gpt_partitions(path, &[(kind, first, last_usable, "KalaBoot")])
}

/// One GPT partition for [`write_gpt_partitions`]: kind, first LBA,
/// last LBA (inclusive), and the GPT name shown by partition tools.
pub type GptPartitionSpec<'a> = (GptPartitionKind, u64, u64, &'a str);

/// Write a GPT with the given partitions (1–128). Same protective MBR
/// and headers as [`write_gpt`]; each partition gets its own unique
/// GUID (derived from [`PARTITION_GUID`] by index). Used by the
/// UEFI:NTFS split, which needs two partitions (ESP + NTFS data).
pub fn write_gpt_partitions(
    path: &Path,
    partitions: &[GptPartitionSpec<'_>],
) -> Result<(), KalabootError> {
    if partitions.is_empty() || partitions.len() > GPT_NUM_ENTRIES as usize {
        return Err(KalabootError::NotSupported(
            "GPT needs between 1 and 128 partitions".to_string(),
        ));
    }
    let mut file = open_target_rw(path)?;
    let size = file.metadata().map_err(KalabootError::Io)?.len();
    let total_sectors = size / SECTOR_SIZE;
    if total_sectors < 67 {
        return Err(KalabootError::NotSupported(
            "image too small for GPT (needs at least 67 sectors)".to_string(),
        ));
    }
    let last_lba = total_sectors - 1;
    let first_usable = GPT_FIRST_USABLE_LBA;
    let last_usable = last_lba - 32;
    let entries_sectors = (u64::from(GPT_NUM_ENTRIES) * u64::from(GPT_ENTRY_SIZE)) / SECTOR_SIZE; // 32

    // Overlapping partitions must be refused before anything is
    // written: two entries claiming the same LBAs would corrupt each
    // other's filesystem. Ranges are inclusive on both ends.
    for (i, (_, first_i, last_i, _)) in partitions.iter().enumerate() {
        for (j, (_, first_j, last_j, _)) in partitions.iter().enumerate().take(i) {
            if first_i <= last_j && first_j <= last_i {
                return Err(KalabootError::NotSupported(format!(
                    "GPT partitions {j} ({first_j}..{last_j}) and {i} \
                     ({first_i}..{last_i}) overlap — refusing to write"
                )));
            }
        }
    }

    // --- partition entries array ---
    let mut entries = vec![0u8; (entries_sectors * SECTOR_SIZE) as usize];
    for (i, (kind, first, last, name)) in partitions.iter().enumerate() {
        if *first < first_usable || *last > last_usable || *first > *last {
            return Err(KalabootError::NotSupported(format!(
                "GPT partition {i} ({first}..{last}) is outside the usable range                  {first_usable}..{last_usable}"
            )));
        }
        let entry = &mut entries[i * GPT_ENTRY_SIZE as usize..(i + 1) * GPT_ENTRY_SIZE as usize];
        entry[0..16].copy_from_slice(&kind.type_guid());
        let mut guid = PARTITION_GUID;
        guid[15] = guid[15].wrapping_add(i as u8);
        entry[16..32].copy_from_slice(&guid);
        entry[32..40].copy_from_slice(&first.to_le_bytes());
        entry[40..48].copy_from_slice(&last.to_le_bytes());
        entry[48..56].copy_from_slice(&0u64.to_le_bytes()); // attributes
        let name_utf16: Vec<u8> = name.encode_utf16().flat_map(|u| u.to_le_bytes()).collect();
        let n = name_utf16.len().min(72);
        entry[56..56 + n].copy_from_slice(&name_utf16[..n]);
    }
    let entries_crc = crc32(&entries);

    // --- protective MBR (type 0xEE) ---
    // Rufus writes its protective *message* MBR for GPT disks
    // (format.c:779 write_rufus_msg_mbr): the 432-byte notice code
    // at offset 0, then the 0xEE entry and 0x55AA below.
    let mut pmbr = [0u8; SECTOR_SIZE as usize];
    pmbr[..crate::mbr::MBR_MSG_RUFUS.len()].copy_from_slice(&crate::mbr::MBR_MSG_RUFUS);
    {
        let e = &mut pmbr[446..462];
        e[0] = 0x00;
        e[1] = 0x00;
        e[2] = 0x02;
        e[3] = 0x00;
        e[4] = 0xEE;
        e[5] = 0xFF;
        e[6] = 0xFF;
        e[7] = 0xFF;
        e[8..12].copy_from_slice(&1u32.to_le_bytes());
        let n = (total_sectors - 1).min(u64::from(u32::MAX)) as u32;
        e[12..16].copy_from_slice(&n.to_le_bytes());
    }
    pmbr[510] = 0x55;
    pmbr[511] = 0xAA;

    // --- headers ---
    let primary = gpt_header(1, last_lba, first_usable, last_usable, 2, entries_crc);
    let backup = gpt_header(
        last_lba,
        1,
        first_usable,
        last_usable,
        last_lba - 32,
        entries_crc,
    );

    seek_to(&mut file, 0)?;
    file.write_all(&pmbr).map_err(KalabootError::Io)?;
    seek_to(&mut file, SECTOR_SIZE)?;
    file.write_all(&primary).map_err(KalabootError::Io)?;
    seek_to(&mut file, 2 * SECTOR_SIZE)?;
    file.write_all(&entries).map_err(KalabootError::Io)?;
    seek_to(&mut file, (last_lba - 32) * SECTOR_SIZE)?;
    file.write_all(&entries).map_err(KalabootError::Io)?;
    seek_to(&mut file, last_lba * SECTOR_SIZE)?;
    file.write_all(&backup).map_err(KalabootError::Io)?;
    file.sync_all().map_err(KalabootError::Io)?;
    Ok(())
}

/// Build one 512-byte GPT header sector.
fn gpt_header(
    my_lba: u64,
    alternate_lba: u64,
    first_usable: u64,
    last_usable: u64,
    entries_lba: u64,
    entries_crc: u32,
) -> [u8; SECTOR_SIZE as usize] {
    let mut h = [0u8; SECTOR_SIZE as usize];
    h[0..8].copy_from_slice(b"EFI PART");
    h[8..12].copy_from_slice(&0x0001_0000u32.to_le_bytes()); // revision 1.0
    h[12..16].copy_from_slice(&92u32.to_le_bytes()); // header size
                                                     // bytes 16..20: header CRC32 — filled in below (zero while computing).
    h[24..28].copy_from_slice(&0u32.to_le_bytes()); // reserved
    h[32..40].copy_from_slice(&my_lba.to_le_bytes());
    h[40..48].copy_from_slice(&alternate_lba.to_le_bytes());
    h[48..56].copy_from_slice(&first_usable.to_le_bytes());
    h[56..64].copy_from_slice(&last_usable.to_le_bytes());
    h[64..80].copy_from_slice(&DISK_GUID);
    h[80..88].copy_from_slice(&entries_lba.to_le_bytes());
    h[88..92].copy_from_slice(&GPT_NUM_ENTRIES.to_le_bytes());
    h[92..96].copy_from_slice(&GPT_ENTRY_SIZE.to_le_bytes());
    h[96..100].copy_from_slice(&entries_crc.to_le_bytes());
    let crc = crc32(&h[..92]);
    h[16..20].copy_from_slice(&crc.to_le_bytes());
    h
}

// ---------------------------------------------------------------------------
// FAT32
// ---------------------------------------------------------------------------

/// FAT32 geometry of one formatted region, shared by the formatter
/// ([`format_fat32_at`]) and the file injector ([`Fat32Writer`]) so the
/// two can never disagree about where the FATs and the data area live.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fat32Geometry {
    /// Total sectors in the formatted region.
    pub total_sectors: u32,
    /// Reserved sectors before the first FAT (32).
    pub reserved: u32,
    /// Number of FAT copies (2).
    pub num_fats: u32,
    /// Sectors per cluster (1 / 8 / 16 / 32 by size).
    pub sectors_per_cluster: u32,
    /// Sectors per FAT.
    pub fat_sectors: u32,
    /// Number of clusters in the data area.
    pub cluster_count: u32,
    /// First data sector, relative to the region start.
    pub data_start_sector: u32,
}

/// First usable LBA of a GPT partition (LBA 34: headers + entries).
pub const GPT_FIRST_USABLE_LBA: u64 = 34;
/// Sectors the GPT backup structures occupy at the end of the disk.
pub const GPT_BACKUP_SECTORS: u64 = 33;

/// Compute the FAT32 geometry for a region of `size_bytes`. Same
/// sizing rule as [`format_fat32`]: ≥ 64 MiB, ≥ 65525 clusters,
/// sectors-per-cluster by size.
pub fn fat32_geometry(size_bytes: u64) -> Result<Fat32Geometry, KalabootError> {
    if size_bytes < 64 * 1024 * 1024 {
        return Err(KalabootError::NotSupported(
            "image too small for FAT32 (needs at least 64 MiB)".to_string(),
        ));
    }
    let total_sectors = (size_bytes / SECTOR_SIZE) as u32;
    let reserved: u32 = 32;
    let num_fats: u32 = 2;
    let spc: u32 = if size_bytes < 1024 * 1024 * 1024 {
        1
    } else if size_bytes < 8 * 1024 * 1024 * 1024 {
        8
    } else if size_bytes < 16 * 1024 * 1024 * 1024 {
        16
    } else {
        32
    };
    // Iteratively size the FAT (Microsoft's algorithm, simplified).
    // The FAT must hold one 4-byte entry per cluster *plus* the two
    // reserved entries (clusters 0 and 1), so the need is computed
    // from `clusters + 2`, not `clusters` — otherwise the FAT ends
    // up a few entries short of the cluster count (e.g. at 8 GiB).
    // Break as soon as the FAT is big enough (`need <= fat_sectors`):
    // with the +2 the iteration can otherwise oscillate between two
    // adjacent sizes instead of landing on an exact fixed point.
    let mut fat_sectors: u32 = 0;
    let (data_sectors, cluster_count) = loop {
        let data = total_sectors
            .saturating_sub(reserved)
            .saturating_sub(num_fats * fat_sectors);
        let clusters = data / spc;
        let need = ((u64::from(clusters) + 2) * 4).div_ceil(SECTOR_SIZE) as u32;
        if need <= fat_sectors {
            break (data, clusters);
        }
        fat_sectors = need;
    };
    if cluster_count < 65_525 {
        return Err(KalabootError::NotSupported(
            "image too small for FAT32 (needs at least 65525 clusters)".to_string(),
        ));
    }
    if cluster_count > 0x0FFF_FFF6 {
        return Err(KalabootError::NotSupported(
            "image too large for FAT32".to_string(),
        ));
    }
    let _ = data_sectors;
    Ok(Fat32Geometry {
        total_sectors,
        reserved,
        num_fats,
        sectors_per_cluster: spc,
        fat_sectors,
        cluster_count,
        data_start_sector: reserved + num_fats * fat_sectors,
    })
}

/// Format the whole image at `path` as FAT32 with the given volume label
/// (up to 11 characters, uppercased, space-padded — the DOS 8.3 label).
///
/// Minimal but valid: boot sector + backup boot sector, FSInfo (+ backup),
/// two FATs, root directory cluster holding the volume-label entry.
/// The image must be large enough for FAT32 (≥ 65525 clusters).
/// Sectors-per-cluster is chosen by image size (1 below 1 GiB, 8 below
/// 8 GiB, 16 below 16 GiB, 32 above).
pub fn format_fat32(path: &Path, label: &str) -> Result<(), KalabootError> {
    let size = std::fs::metadata(path)
        .map_err(|e| crate::error::io_with_path(e, path))?
        .len();
    format_fat32_at(path, 0, size, label)
}

/// Same as [`format_fat32`], but formats the region starting at
/// `offset_bytes` with length `size_bytes` — i.e. one partition of a
/// partitioned image (ISO mode: the FAT32 partition inside a GPT/MBR
/// disk). The boot sector, FSInfo and FATs are all written relative to
/// the region start, exactly as a real formatter would.
pub fn format_fat32_at(
    path: &Path,
    offset_bytes: u64,
    size_bytes: u64,
    label: &str,
) -> Result<(), KalabootError> {
    let mut file = open_target_rw(path)?;
    format_fat32_in(&mut file, offset_bytes, size_bytes, label)
}

fn format_fat32_in(
    file: &mut std::fs::File,
    offset_bytes: u64,
    size_bytes: u64,
    label: &str,
) -> Result<(), KalabootError> {
    let g = fat32_geometry(size_bytes)?;
    let spc = g.sectors_per_cluster;
    let fat_sectors = g.fat_sectors;
    let reserved = g.reserved;
    let num_fats = g.num_fats;
    let total_sectors = g.total_sectors;
    let data_start = g.data_start_sector;
    let free_clusters = g.cluster_count - 1; // cluster 2 (root dir) is used
    let label_11 = dos_label(label);

    // --- boot sector ---
    let mut boot = [0u8; SECTOR_SIZE as usize];
    boot[0] = 0xEB;
    boot[1] = 0x58;
    boot[2] = 0x90;
    boot[3..11].copy_from_slice(b"KALABOOT");
    boot[11..13].copy_from_slice(&512u16.to_le_bytes()); // bytes/sector
    boot[13] = spc as u8; // sectors/cluster
    boot[14..16].copy_from_slice(&(reserved as u16).to_le_bytes()); // reserved sectors
    boot[16] = num_fats as u8;
    boot[17..19].copy_from_slice(&0u16.to_le_bytes()); // root entries (0 for FAT32)
    boot[19..21].copy_from_slice(&0u16.to_le_bytes()); // total16
    boot[21] = 0xF8; // media
    boot[22..24].copy_from_slice(&0u16.to_le_bytes()); // FAT16 size
    boot[24..26].copy_from_slice(&63u16.to_le_bytes()); // sectors/track
    boot[26..28].copy_from_slice(&255u16.to_le_bytes()); // heads
    boot[28..32].copy_from_slice(&0u32.to_le_bytes()); // hidden
    boot[32..36].copy_from_slice(&total_sectors.to_le_bytes()); // total32
    boot[36..40].copy_from_slice(&fat_sectors.to_le_bytes()); // FAT32 size
    boot[40..42].copy_from_slice(&0u16.to_le_bytes()); // ext flags
    boot[42..44].copy_from_slice(&0u16.to_le_bytes()); // FS version
    boot[44..48].copy_from_slice(&2u32.to_le_bytes()); // root cluster
    boot[48..50].copy_from_slice(&1u16.to_le_bytes()); // FSInfo sector
    boot[50..52].copy_from_slice(&6u16.to_le_bytes()); // backup boot sector
    boot[64] = 0x80; // drive number
    boot[66] = 0x29; // boot signature
    boot[67..71].copy_from_slice(&0x4B41_4C41u32.to_le_bytes()); // volume id "KALA"
    boot[71..82].copy_from_slice(&label_11);
    boot[82..90].copy_from_slice(b"FAT32   ");
    boot[510] = 0x55;
    boot[511] = 0xAA;

    // --- FSInfo ---
    let mut fsinfo = [0u8; SECTOR_SIZE as usize];
    fsinfo[0..4].copy_from_slice(&0x4161_5252u32.to_le_bytes()); // "RRaA"
    fsinfo[484..488].copy_from_slice(&0x6141_7272u32.to_le_bytes()); // "rrAa"
    fsinfo[488..492].copy_from_slice(&free_clusters.to_le_bytes());
    fsinfo[492..496].copy_from_slice(&3u32.to_le_bytes()); // next free cluster
    fsinfo[508..512].copy_from_slice(&0xAA55_0000u32.to_le_bytes());

    // --- FAT (first entries only; the rest stays zero) ---
    let mut fat = vec![0u8; (fat_sectors as usize) * SECTOR_SIZE as usize];
    fat[0..4].copy_from_slice(&0x0FFF_FFF8u32.to_le_bytes());
    fat[4..8].copy_from_slice(&0x0FFF_FFFFu32.to_le_bytes());
    fat[8..12].copy_from_slice(&0x0FFF_FFFFu32.to_le_bytes()); // cluster 2 = root dir, EOC

    // --- root directory cluster (cluster 2) ---
    let mut rootdir = vec![0u8; (spc as usize) * SECTOR_SIZE as usize];
    rootdir[0..11].copy_from_slice(&label_11);
    rootdir[11] = 0x08; // volume label attribute
                        // Byte 0 of the next entry stays 0x00 (end-of-directory marker).

    seek_to(file, offset_bytes)?;
    file.write_all(&boot).map_err(KalabootError::Io)?;
    seek_to(file, offset_bytes + SECTOR_SIZE)?;
    file.write_all(&fsinfo).map_err(KalabootError::Io)?;
    seek_to(file, offset_bytes + 6 * SECTOR_SIZE)?;
    file.write_all(&boot).map_err(KalabootError::Io)?; // backup boot sector
    seek_to(file, offset_bytes + 7 * SECTOR_SIZE)?;
    file.write_all(&fsinfo).map_err(KalabootError::Io)?; // backup FSInfo
    for i in 0..num_fats {
        seek_to(
            file,
            offset_bytes + u64::from(reserved + i * fat_sectors) * SECTOR_SIZE,
        )?;
        file.write_all(&fat).map_err(KalabootError::Io)?;
    }
    seek_to(file, offset_bytes + u64::from(data_start) * SECTOR_SIZE)?;
    file.write_all(&rootdir).map_err(KalabootError::Io)?;
    file.sync_all().map_err(KalabootError::Io)?;
    Ok(())
}

/// DOS 8.3 volume label: uppercase, space-padded to 11 bytes.
fn dos_label(label: &str) -> [u8; 11] {
    let mut out = [b' '; 11];
    let upper = label.to_ascii_uppercase();
    let bytes = upper.as_bytes();
    let n = bytes.len().min(11);
    out[..n].copy_from_slice(&bytes[..n]);
    out
}

/// Read one sector of a file (test helper, also used by tests below).
#[cfg(test)]
pub(crate) fn read_sector_at(path: &Path, sector: u64) -> Vec<u8> {
    let mut f = File::open(path).unwrap();
    f.seek(SeekFrom::Start(sector * SECTOR_SIZE)).unwrap();
    let mut buf = vec![0u8; SECTOR_SIZE as usize];
    f.read_exact(&mut buf).unwrap();
    buf
}

// ---------------------------------------------------------------------------
// FAT32 file injection (ISO mode) + UEFI:NTFS split
// ---------------------------------------------------------------------------

/// FAT32 end-of-chain marker.
const FAT32_EOC: u32 = 0x0FFF_FFFF;
/// Largest file FAT32 can hold (4 GiB − 1 byte). A bigger file in ISO
/// mode must go to the NTFS data partition (UEFI:NTFS split), never here.
const FAT32_MAX_FILE_SIZE: u64 = 0xFFFF_FFFF;

/// Size of the UEFI:NTFS EFI System Partition: 64 MiB (131072 sectors).
/// Larger than Rufus's ~1 MiB ESP, because KalaBoot's FAT32 writer
/// needs at least 64 MiB — see [`uefi_ntfs_limits`].
pub const UEFI_NTFS_ESP_SECTORS: u64 = 131_072;

/// Writes files into an already-formatted FAT32 region (see
/// [`format_fat32_at`]) — the piece ISO (file-copy) mode needs to copy
/// an ISO's files onto the target instead of DD-writing the raw image.
///
/// The FAT is held in memory and flushed on [`Fat32Writer::sync`];
/// directory chains are read, edited and written back whole (ISO trees
/// are small — a few hundred entries at most). Long file names get
/// proper LFN entries; short names are generated 8.3-style with `~n`
/// tails on collision.
pub struct Fat32Writer {
    file: std::fs::File,
    offset: u64,
    sectors_per_cluster: u32,
    reserved_sectors: u32,
    num_fats: u32,
    fat_sectors: u32,
    data_start_sector: u32,
    cluster_count: u32,
    root_cluster: u32,
    fat: Vec<u32>,
    next_free: u32,
    cluster_bytes: usize,
}

impl Fat32Writer {
    /// Open the FAT32 region starting at `offset_bytes` in `path`.
    /// The region must already be formatted ([`format_fat32_at`]).
    pub fn open(path: &Path, offset_bytes: u64) -> Result<Self, KalabootError> {
        let mut file = open_target_rw(path)?;
        let mut boot = [0u8; SECTOR_SIZE as usize];
        file.seek(SeekFrom::Start(offset_bytes))
            .map_err(KalabootError::Io)?;
        file.read_exact(&mut boot).map_err(KalabootError::Io)?;
        if boot[510] != 0x55 || boot[511] != 0xAA || &boot[82..90] != b"FAT32   " {
            return Err(KalabootError::NotSupported(
                "no FAT32 boot sector at the given offset — format the region first".to_string(),
            ));
        }
        let bytes_per_sector = u16::from_le_bytes(boot[11..13].try_into().unwrap()) as u64;
        if bytes_per_sector != SECTOR_SIZE {
            return Err(KalabootError::NotSupported(
                "FAT32 region has a sector size other than 512".to_string(),
            ));
        }
        let spc = boot[13] as u32;
        let reserved = u16::from_le_bytes(boot[14..16].try_into().unwrap()) as u32;
        let num_fats = boot[16] as u32;
        let total_sectors = u32::from_le_bytes(boot[32..36].try_into().unwrap());
        let fat_sectors = u32::from_le_bytes(boot[36..40].try_into().unwrap());
        let root_cluster = u32::from_le_bytes(boot[44..48].try_into().unwrap());
        if spc == 0 || num_fats == 0 || fat_sectors == 0 || root_cluster < 2 {
            return Err(KalabootError::NotSupported(
                "FAT32 boot sector has invalid geometry".to_string(),
            ));
        }
        let data_start = reserved + num_fats * fat_sectors;
        let cluster_count = total_sectors.saturating_sub(data_start) / spc;
        let mut fat_bytes = vec![0u8; (fat_sectors as usize) * SECTOR_SIZE as usize];
        file.seek(SeekFrom::Start(
            offset_bytes + u64::from(reserved) * SECTOR_SIZE,
        ))
        .map_err(KalabootError::Io)?;
        file.read_exact(&mut fat_bytes).map_err(KalabootError::Io)?;
        let fat: Vec<u32> = fat_bytes
            .as_chunks::<4>()
            .0
            .iter()
            .map(|c| u32::from_le_bytes(*c))
            .collect();
        let next_free = fat
            .iter()
            .skip(2)
            .position(|&e| e == 0)
            .map(|i| i as u32 + 2)
            .unwrap_or(0);
        Ok(Fat32Writer {
            file,
            offset: offset_bytes,
            sectors_per_cluster: spc,
            reserved_sectors: reserved,
            num_fats,
            fat_sectors,
            data_start_sector: data_start,
            cluster_count,
            root_cluster,
            fat,
            next_free,
            cluster_bytes: (spc as usize) * SECTOR_SIZE as usize,
        })
    }

    fn cluster_offset(&self, cluster: u32) -> u64 {
        self.offset
            + (u64::from(self.data_start_sector)
                + u64::from(cluster - 2) * u64::from(self.sectors_per_cluster))
                * SECTOR_SIZE
    }

    fn read_cluster(&mut self, cluster: u32) -> Result<Vec<u8>, KalabootError> {
        let off = self.cluster_offset(cluster);
        let mut buf = vec![0u8; self.cluster_bytes];
        self.file
            .seek(SeekFrom::Start(off))
            .map_err(KalabootError::Io)?;
        self.file.read_exact(&mut buf).map_err(KalabootError::Io)?;
        Ok(buf)
    }

    fn write_cluster(&mut self, cluster: u32, data: &[u8]) -> Result<(), KalabootError> {
        debug_assert!(data.len() <= self.cluster_bytes);
        let off = self.cluster_offset(cluster);
        self.file
            .seek(SeekFrom::Start(off))
            .map_err(KalabootError::Io)?;
        self.file.write_all(data).map_err(KalabootError::Io)?;
        if data.len() < self.cluster_bytes {
            let pad = vec![0u8; self.cluster_bytes - data.len()];
            self.file.write_all(&pad).map_err(KalabootError::Io)?;
        }
        Ok(())
    }

    /// Allocate one free cluster, marking it end-of-chain.
    fn alloc_cluster(&mut self) -> Result<u32, KalabootError> {
        let start = if self.next_free >= 2 {
            self.next_free as usize
        } else {
            2
        };
        for i in start..self.fat.len() {
            if self.fat[i] == 0 {
                self.fat[i] = FAT32_EOC;
                self.next_free = i as u32 + 1;
                return Ok(i as u32);
            }
        }
        for i in 2..start {
            if self.fat[i] == 0 {
                self.fat[i] = FAT32_EOC;
                self.next_free = i as u32 + 1;
                return Ok(i as u32);
            }
        }
        Err(KalabootError::NotSupported(
            "FAT32 volume is full — no free cluster".to_string(),
        ))
    }

    /// Allocate a chain of `count` clusters, linked in order.
    /// Returns the first cluster (0 when `count` is 0).
    fn alloc_chain(&mut self, count: u32) -> Result<u32, KalabootError> {
        let mut first = 0u32;
        let mut prev = 0u32;
        for _ in 0..count {
            let c = self.alloc_cluster()?;
            if first == 0 {
                first = c;
            } else {
                self.fat[prev as usize] = c;
            }
            prev = c;
        }
        Ok(first)
    }

    fn chain_clusters(&self, first: u32) -> Vec<u32> {
        let mut out = Vec::new();
        let mut c = first;
        let mut guard = 0usize;
        while c >= 2 && (c as usize) < self.fat.len() && guard <= self.fat.len() {
            out.push(c);
            let next = self.fat[c as usize];
            if next >= FAT32_EOC {
                break;
            }
            c = next;
            guard += 1;
        }
        out
    }

    fn read_dir(&mut self, first_cluster: u32) -> Result<Vec<u8>, KalabootError> {
        let mut out = Vec::new();
        for c in self.chain_clusters(first_cluster) {
            out.extend_from_slice(&self.read_cluster(c)?);
        }
        Ok(out)
    }

    fn write_dir(&mut self, first_cluster: u32, data: &[u8]) -> Result<(), KalabootError> {
        let mut chain = self.chain_clusters(first_cluster);
        let need = data.len().div_ceil(self.cluster_bytes).max(1);
        while chain.len() < need {
            let c = self.alloc_cluster()?;
            let last = *chain.last().unwrap();
            self.fat[last as usize] = c;
            self.fat[c as usize] = FAT32_EOC;
            chain.push(c);
        }
        for (i, chunk) in data.chunks(self.cluster_bytes).enumerate() {
            self.write_cluster(chain[i], chunk)?;
        }
        Ok(())
    }

    /// Free clusters left on the volume.
    pub fn free_clusters(&self) -> u32 {
        self.fat.iter().skip(2).filter(|&&e| e == 0).count() as u32
    }

    /// Total clusters in the data area.
    pub fn total_clusters(&self) -> u32 {
        self.cluster_count
    }

    /// Write one file (streamed — `data` is read in cluster-sized
    /// chunks, never loaded whole) at `rel_path` (`/`-separated,
    /// e.g. `sources/install.wim`). Parent directories are created
    /// as needed. Files ≥ 4 GiB are refused: FAT32 cannot hold them.
    pub fn write_file(
        &mut self,
        rel_path: &str,
        data: &mut dyn Read,
        size: u64,
    ) -> Result<(), KalabootError> {
        if size >= FAT32_MAX_FILE_SIZE {
            return Err(KalabootError::NotSupported(format!(
                "file {rel_path} is {size} bytes — FAT32 cannot hold files of 4 GiB or more; \
                 use NTFS (UEFI:NTFS split) instead"
            )));
        }
        let components: Vec<&str> = rel_path.split('/').filter(|c| !c.is_empty()).collect();
        if components.is_empty() || components.contains(&"..") {
            return Err(KalabootError::NotSupported(format!(
                "invalid path inside the image: {rel_path}"
            )));
        }
        let (dirs, file_name) = components.split_at(components.len() - 1);
        let file_name = file_name[0];
        let mut dir_cluster = self.root_cluster;
        for dir in dirs {
            dir_cluster = self.ensure_dir(dir_cluster, dir)?;
        }
        // Allocate the data chain first, then stream the file into it.
        let nclusters = if size == 0 {
            0
        } else {
            size.div_ceil(self.cluster_bytes as u64) as u32
        };
        if u64::from(nclusters) > u64::from(self.free_clusters()) {
            return Err(KalabootError::NotSupported(format!(
                "not enough free space on the FAT32 volume for {rel_path} ({size} bytes)"
            )));
        }
        let first = self.alloc_chain(nclusters)?;
        let chain = self.chain_clusters(first);
        let mut buf = vec![0u8; self.cluster_bytes];
        let mut remaining = size;
        for &cluster in &chain {
            let want = remaining.min(self.cluster_bytes as u64) as usize;
            if want > 0 {
                // A source that ends before delivering the declared
                // `size` means the declared file cannot be completed
                // on this volume as stated: refuse it with the same
                // capacity error as the pre-flight space check (and
                // no directory entry is created, so nothing partial
                // is left behind) instead of a mid-copy I/O error.
                data.read_exact(&mut buf[..want]).map_err(|e| {
                    if e.kind() == std::io::ErrorKind::UnexpectedEof {
                        KalabootError::NotSupported(format!(
                            "not enough free space on the FAT32 volume for {rel_path} ({size} bytes)"
                        ))
                    } else {
                        KalabootError::Io(e)
                    }
                })?;
            }
            self.write_cluster(cluster, &buf[..want])?;
            remaining -= want as u64;
        }
        if remaining != 0 {
            return Err(KalabootError::Io(std::io::Error::new(
                std::io::ErrorKind::UnexpectedEof,
                format!("short read while copying {rel_path}"),
            )));
        }
        self.add_entry(dir_cluster, file_name, 0x20, first, size as u32)?;
        Ok(())
    }

    /// Convenience wrapper for small in-memory files (e.g. the WUE
    /// `autounattend.xml`).
    pub fn write_file_bytes(&mut self, rel_path: &str, data: &[u8]) -> Result<(), KalabootError> {
        let mut cursor = std::io::Cursor::new(data);
        self.write_file(rel_path, &mut cursor, data.len() as u64)
    }

    /// Find (or create) a sub-directory `name` inside `parent_cluster`.
    fn ensure_dir(&mut self, parent_cluster: u32, name: &str) -> Result<u32, KalabootError> {
        let dir = self.read_dir(parent_cluster)?;
        let taken = taken_short_names(&dir);
        let (short, _) = short_name_for(name, &taken);
        if let Some(off) = find_short_entry(&dir, &short) {
            let entry = &dir[off..off + 32];
            if entry[11] & 0x10 == 0 {
                return Err(KalabootError::NotSupported(format!(
                    "{name} exists as a file, not a directory"
                )));
            }
            let lo = u16::from_le_bytes(entry[26..28].try_into().unwrap()) as u32;
            let hi = u16::from_le_bytes(entry[20..22].try_into().unwrap()) as u32;
            return Ok((hi << 16) | lo);
        }
        let cluster = self.alloc_cluster()?;
        let mut data = vec![0u8; self.cluster_bytes];
        data[0..32].copy_from_slice(&dir_entry_raw(b".          ", 0x10, cluster, 0));
        let dotdot_cluster = if parent_cluster == self.root_cluster {
            0
        } else {
            parent_cluster
        };
        data[32..64].copy_from_slice(&dir_entry_raw(b"..         ", 0x10, dotdot_cluster, 0));
        self.write_cluster(cluster, &data)?;
        self.add_entry(parent_cluster, name, 0x10, cluster, 0)?;
        Ok(cluster)
    }

    /// Append LFN + short entries for `name` into directory
    /// `parent_cluster`.
    fn add_entry(
        &mut self,
        parent_cluster: u32,
        name: &str,
        attr: u8,
        first_cluster: u32,
        size: u32,
    ) -> Result<(), KalabootError> {
        let mut dir = self.read_dir(parent_cluster)?;
        let taken = taken_short_names(&dir);
        let (short, needs_lfn) = short_name_for(name, &taken);
        let mut entries: Vec<[u8; 32]> = Vec::new();
        if needs_lfn {
            entries.extend(lfn_entries(name, &short));
        }
        entries.push(dir_entry_raw(&short, attr, first_cluster, size));
        let need = entries.len();
        let mut slot = find_free_slot(&dir, need);
        if slot.is_none() {
            // Grow the directory by one cluster and retry.
            dir.extend_from_slice(&vec![0u8; self.cluster_bytes]);
            slot = find_free_slot(&dir, need);
        }
        let slot = slot.ok_or_else(|| {
            KalabootError::NotSupported(format!("directory is full, cannot add {name}"))
        })?;
        for (i, e) in entries.iter().enumerate() {
            dir[slot + i * 32..slot + (i + 1) * 32].copy_from_slice(e);
        }
        self.write_dir(parent_cluster, &dir)?;
        Ok(())
    }

    /// Flush both FAT copies, refresh the FSInfo free-cluster count
    /// and sync the image file. Call once after all files are written.
    pub fn sync(&mut self) -> Result<(), KalabootError> {
        self.flush_fat()?;
        self.update_fsinfo()?;
        self.file.sync_all().map_err(KalabootError::Io)?;
        Ok(())
    }

    fn flush_fat(&mut self) -> Result<(), KalabootError> {
        let mut bytes = vec![0u8; self.fat.len() * 4];
        for (i, v) in self.fat.iter().enumerate() {
            bytes[i * 4..i * 4 + 4].copy_from_slice(&v.to_le_bytes());
        }
        for i in 0..self.num_fats {
            let off =
                self.offset + u64::from(self.reserved_sectors + i * self.fat_sectors) * SECTOR_SIZE;
            self.file
                .seek(SeekFrom::Start(off))
                .map_err(KalabootError::Io)?;
            self.file.write_all(&bytes).map_err(KalabootError::Io)?;
        }
        Ok(())
    }

    fn update_fsinfo(&mut self) -> Result<(), KalabootError> {
        let free = self.free_clusters();
        let next_free = self
            .fat
            .iter()
            .skip(2)
            .position(|&e| e == 0)
            .map(|i| i as u32 + 2)
            .unwrap_or(0);
        let mut fsinfo = [0u8; SECTOR_SIZE as usize];
        fsinfo[0..4].copy_from_slice(&0x4161_5252u32.to_le_bytes());
        fsinfo[484..488].copy_from_slice(&0x6141_7272u32.to_le_bytes());
        fsinfo[488..492].copy_from_slice(&free.to_le_bytes());
        fsinfo[492..496].copy_from_slice(&next_free.to_le_bytes());
        fsinfo[508..512].copy_from_slice(&0xAA55_0000u32.to_le_bytes());
        for sector in [1u64, 7u64] {
            self.file
                .seek(SeekFrom::Start(self.offset + sector * SECTOR_SIZE))
                .map_err(KalabootError::Io)?;
            self.file.write_all(&fsinfo).map_err(KalabootError::Io)?;
        }
        Ok(())
    }
}

/// Short names already used in one directory (for `~n` tails).
fn taken_short_names(dir: &[u8]) -> Vec<[u8; 11]> {
    let mut out = Vec::new();
    for chunk in dir.as_chunks::<32>().0 {
        if chunk[0] == 0x00 {
            break;
        }
        if chunk[0] == 0xE5 || chunk[11] == 0x0F {
            continue;
        }
        let mut name = [0u8; 11];
        name.copy_from_slice(&chunk[..11]);
        out.push(name);
    }
    out
}

/// Offset of the short entry `short` in `dir`, or `None`.
fn find_short_entry(dir: &[u8], short: &[u8; 11]) -> Option<usize> {
    for (i, chunk) in dir.as_chunks::<32>().0.iter().enumerate() {
        if chunk[0] == 0x00 {
            break;
        }
        if chunk[0] == 0xE5 || chunk[11] == 0x0F {
            continue;
        }
        if &chunk[..11] == short {
            return Some(i * 32);
        }
    }
    None
}

/// Offset of `need` consecutive free entries (0x00 end-marker counts
/// as free space to the end of the directory buffer).
fn find_free_slot(dir: &[u8], need: usize) -> Option<usize> {
    let mut run = 0usize;
    let mut run_start = 0usize;
    for (i, chunk) in dir.as_chunks::<32>().0.iter().enumerate() {
        let free = chunk[0] == 0x00 || chunk[0] == 0xE5;
        if free {
            if run == 0 {
                run_start = i * 32;
            }
            run += 1;
            if run >= need {
                return Some(run_start);
            }
            if chunk[0] == 0x00 {
                // Everything after the end marker is free too.
                return Some(run_start);
            }
        } else {
            run = 0;
        }
    }
    None
}

/// 8.3 short name for `long` plus whether LFN entries are needed.
/// `taken` is the set of short names already used in the directory.
fn short_name_for(long: &str, taken: &[[u8; 11]]) -> ([u8; 11], bool) {
    let (base, ext) = match long.rfind('.') {
        Some(i) if i > 0 => (&long[..i], &long[i + 1..]),
        _ => (long, ""),
    };
    let clean = |s: &str| -> String {
        s.chars()
            .map(|c| {
                let u = c.to_ascii_uppercase();
                if u.is_ascii_alphanumeric() || "$%'-_@~`!(){}^#&".contains(u) {
                    u
                } else {
                    '_'
                }
            })
            .filter(|c| *c != ' ')
            .collect()
    };
    let base_c = clean(base);
    let ext_c = clean(ext);
    let fits = base_c.len() <= 8
        && ext_c.len() <= 3
        && base_c == base.to_ascii_uppercase()
        && ext_c == ext.to_ascii_uppercase()
        && !base_c.is_empty();
    if fits {
        let mut short = [b' '; 11];
        short[..base_c.len()].copy_from_slice(base_c.as_bytes());
        short[8..8 + ext_c.len()].copy_from_slice(ext_c.as_bytes());
        if !taken.contains(&short) {
            return (short, false);
        }
    }
    // Needs a ~n tail (long name, lowercase, or collision).
    let stem: String = base_c.chars().take(6).collect();
    for n in 1..=99u32 {
        let tail = format!("~{n}");
        let base_n = format!("{stem}{tail}");
        let base_n: String = base_n.chars().take(8).collect();
        let ext_n: String = ext_c.chars().take(3).collect();
        let mut short = [b' '; 11];
        short[..base_n.len()].copy_from_slice(base_n.as_bytes());
        short[8..8 + ext_n.len()].copy_from_slice(ext_n.as_bytes());
        if !taken.contains(&short) {
            return (short, true);
        }
    }
    // Practically unreachable (99 collisions in one directory).
    let mut short = [b' '; 11];
    short[..8].copy_from_slice(b"FILE~99");
    (short, true)
}

/// Render a short name as `BASE.EXT` (no dot when there is no ext).
#[cfg(test)]
fn render_short(short: &[u8; 11]) -> String {
    let base = String::from_utf8_lossy(&short[..8]).trim_end().to_string();
    let ext = String::from_utf8_lossy(&short[8..11])
        .trim_end()
        .to_string();
    if ext.is_empty() {
        base
    } else {
        format!("{base}.{ext}")
    }
}

/// LFN entries for `long` (UTF-16), newest sequence first on disk is
/// handled by the caller order: entries are returned in on-disk order
/// (highest sequence number first).
fn lfn_entries(long: &str, short: &[u8; 11]) -> Vec<[u8; 32]> {
    let checksum = short
        .iter()
        .fold(0u8, |sum, &b| sum.rotate_right(1).wrapping_add(b));
    let units: Vec<u16> = long.encode_utf16().collect();
    // 13 UTF-16 code units per entry, plus a 0x0000 terminator.
    let mut units = units;
    units.push(0x0000);
    let n = units.len().div_ceil(13);
    let mut out = Vec::with_capacity(n);
    for seq in (1..=n).rev() {
        let mut e = [0u8; 32];
        let mut s = seq as u8;
        if seq == n {
            s |= 0x40; // last LFN entry
        }
        e[0] = s;
        e[11] = 0x0F; // LFN attribute
        e[12] = 0; // type
        e[13] = checksum;
        let chunk = &units[(seq - 1) * 13..((seq * 13).min(units.len()))];
        for (i, &u) in chunk.iter().enumerate() {
            let off = match i {
                0..=4 => 1 + i * 2,
                5..=10 => 14 + (i - 5) * 2,
                _ => 28 + (i - 11) * 2,
            };
            e[off..off + 2].copy_from_slice(&u.to_le_bytes());
        }
        // Unused slots read 0xFFFF.
        for i in chunk.len()..13 {
            let off = match i {
                0..=4 => 1 + i * 2,
                5..=10 => 14 + (i - 5) * 2,
                _ => 28 + (i - 11) * 2,
            };
            e[off..off + 2].copy_from_slice(&0xFFFFu16.to_le_bytes());
        }
        out.push(e);
    }
    out
}

/// One 32-byte directory entry.
fn dir_entry_raw(name: &[u8; 11], attr: u8, first_cluster: u32, size: u32) -> [u8; 32] {
    let mut e = [0u8; 32];
    e[..11].copy_from_slice(name);
    e[11] = attr;
    e[20..22].copy_from_slice(&((first_cluster >> 16) as u16).to_le_bytes());
    e[26..28].copy_from_slice(&(first_cluster as u16).to_le_bytes());
    e[28..32].copy_from_slice(&size.to_le_bytes());
    e
}

// ---------------------------------------------------------------------------
// UEFI:NTFS split
// ---------------------------------------------------------------------------

/// Result of [`write_uefi_ntfs_split`]: the two-partition GPT layout.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UefiNtfsSplit {
    /// First LBA of the FAT32 EFI System Partition.
    pub esp_start_lba: u64,
    /// Size of the ESP in sectors (64 MiB).
    pub esp_sectors: u64,
    /// First LBA of the NTFS data partition.
    pub data_start_lba: u64,
    /// Size of the data partition in sectors.
    pub data_sectors: u64,
    /// Always `false` here: the data partition is laid out but NOT
    /// formatted — NTFS formatting goes through the OS format path
    /// (see `ntfs::format_ntfs_os`).
    pub data_ntfs_formatted: bool,
    /// Always `false` here: the UEFI:NTFS bootloader binary
    /// (`uefi-ntfs.img`) is not bundled with KalaBoot.
    pub bootloader_present: bool,
}

/// Write the UEFI:NTFS split layout (FR-13): GPT with a small FAT32
/// EFI System Partition plus an NTFS-typed data partition, for Windows
/// ISOs whose `install.wim` is over 4 GiB (FAT32 cannot hold it).
///
/// What this really does: writes the two-partition GPT and formats
/// the ESP as FAT32. What it does NOT do — see [`uefi_ntfs_limits`]:
/// format the data partition as NTFS, or copy the UEFI:NTFS
/// bootloader. The image must be at least 64 MiB (ESP) + 1 MiB +
/// GPT overhead.
pub fn write_uefi_ntfs_split(path: &Path, label: &str) -> Result<UefiNtfsSplit, KalabootError> {
    let size = std::fs::metadata(path)
        .map_err(|e| crate::error::io_with_path(e, path))?
        .len();
    let total_sectors = size / SECTOR_SIZE;
    let esp_start = FIRST_PARTITION_LBA; // 1 MiB aligned, Rufus-style
    let esp_sectors = UEFI_NTFS_ESP_SECTORS;
    let data_start = esp_start + esp_sectors;
    let last_usable = total_sectors.saturating_sub(1 + GPT_BACKUP_SECTORS);
    if total_sectors < 67 || data_start >= last_usable {
        return Err(KalabootError::NotSupported(
            "image too small for the UEFI:NTFS split (needs 64 MiB ESP + data partition + GPT)"
                .to_string(),
        ));
    }
    write_gpt_partitions(
        path,
        &[
            (
                GptPartitionKind::EfiSystem,
                esp_start,
                data_start - 1,
                "UEFI_NTFS",
            ),
            (
                GptPartitionKind::BasicData,
                data_start,
                last_usable,
                "KalaBoot",
            ),
        ],
    )?;
    format_fat32_at(
        path,
        esp_start * SECTOR_SIZE,
        esp_sectors * SECTOR_SIZE,
        "UEFI_NTFS",
    )?;
    let _ = label;
    Ok(UefiNtfsSplit {
        esp_start_lba: esp_start,
        esp_sectors,
        data_start_lba: data_start,
        data_sectors: last_usable - data_start + 1,
        data_ntfs_formatted: false,
        bootloader_present: false,
    })
}

/// The honest limits of the UEFI:NTFS split in this build. Shown to
/// the user whenever NTFS ISO mode cannot proceed.
pub fn uefi_ntfs_limits() -> &'static str {
    "UEFI:NTFS split limits: the EFI System Partition (64 MiB FAT32) is \
     created and the NTFS data partition is laid out, but (1) the NTFS \
     data partition is NOT formatted here — format it through the Windows \
     OS format path (ntfs::format_ntfs_os); and (2) the UEFI:NTFS \
     bootloader binary (uefi-ntfs.img) is NOT bundled with KalaBoot and \
     must be copied onto the ESP (\\EFI\\BOOT\\BOOTX64.EFI) before the \
     stick can boot an install.wim over 4 GiB. The 64 MiB ESP (vs \
     Rufus's ~1 MiB) is because KalaBoot's FAT32 writer needs at least \
     64 MiB."
}

/// Read one file back out of a FAT32 region (test helper: verifies
/// what [`Fat32Writer`] wrote, LFN-aware).
#[cfg(test)]
pub(crate) fn fat32_read_file(
    path: &Path,
    offset_bytes: u64,
    rel_path: &str,
) -> std::io::Result<Vec<u8>> {
    use std::io::ErrorKind;
    let mut file = std::fs::File::open(path)?;
    let mut boot = [0u8; SECTOR_SIZE as usize];
    file.seek(SeekFrom::Start(offset_bytes))?;
    file.read_exact(&mut boot)?;
    if &boot[82..90] != b"FAT32   " {
        return Err(std::io::Error::new(ErrorKind::InvalidData, "not FAT32"));
    }
    let spc = boot[13] as u64;
    let reserved = u16::from_le_bytes(boot[14..16].try_into().unwrap()) as u64;
    let num_fats = boot[16] as u64;
    let fat_sectors = u32::from_le_bytes(boot[36..40].try_into().unwrap()) as u64;
    let root_cluster = u32::from_le_bytes(boot[44..48].try_into().unwrap());
    let data_start = reserved + num_fats * fat_sectors;
    let cluster_bytes = spc as usize * SECTOR_SIZE as usize;
    let fat_len = (fat_sectors * SECTOR_SIZE) as usize;
    let mut fat_bytes = vec![0u8; fat_len];
    file.seek(SeekFrom::Start(offset_bytes + reserved * SECTOR_SIZE))?;
    file.read_exact(&mut fat_bytes)?;
    let fat: Vec<u32> = fat_bytes
        .as_chunks::<4>()
        .0
        .iter()
        .map(|c| u32::from_le_bytes(*c))
        .collect();
    let read_cluster = |file: &mut std::fs::File, cluster: u32| -> std::io::Result<Vec<u8>> {
        let off = offset_bytes + (data_start + (u64::from(cluster) - 2) * spc) * SECTOR_SIZE;
        let mut buf = vec![0u8; cluster_bytes];
        file.seek(SeekFrom::Start(off))?;
        file.read_exact(&mut buf)?;
        Ok(buf)
    };
    let read_dir = |file: &mut std::fs::File, mut cluster: u32| -> std::io::Result<Vec<u8>> {
        let mut out = Vec::new();
        let mut guard = 0usize;
        while cluster >= 2 && (cluster as usize) < fat.len() && guard <= fat.len() {
            out.extend_from_slice(&read_cluster(file, cluster)?);
            let next = fat[cluster as usize];
            if next >= FAT32_EOC {
                break;
            }
            cluster = next;
            guard += 1;
        }
        Ok(out)
    };
    let mut dir_cluster = root_cluster;
    let components: Vec<&str> = rel_path.split('/').filter(|c| !c.is_empty()).collect();
    for (i, component) in components.iter().enumerate() {
        let last = i == components.len() - 1;
        let dir = read_dir(&mut file, dir_cluster)?;
        let mut lfn = String::new();
        let mut found: Option<(u32, u32, bool)> = None; // (cluster, size, is_dir)
        for chunk in dir.as_chunks::<32>().0 {
            if chunk[0] == 0x00 {
                break;
            }
            if chunk[11] == 0x0F {
                // LFN entry: collect its 13 UTF-16 units.
                let mut units = Vec::new();
                for off in [1usize, 3, 5, 7, 9, 14, 16, 18, 20, 22, 24, 28, 30] {
                    let u = u16::from_le_bytes(chunk[off..off + 2].try_into().unwrap());
                    if u == 0x0000 || u == 0xFFFF {
                        break;
                    }
                    units.push(u);
                }
                let part = String::from_utf16_lossy(&units);
                if chunk[0] & 0x40 != 0 {
                    lfn = part;
                } else {
                    lfn = part + &lfn;
                }
                continue;
            }
            if chunk[0] == 0xE5 {
                lfn.clear();
                continue;
            }
            let mut short = [0u8; 11];
            short.copy_from_slice(&chunk[..11]);
            let name_matches = lfn.eq_ignore_ascii_case(component)
                || render_short(&short).eq_ignore_ascii_case(component);
            lfn.clear();
            if name_matches {
                let lo = u16::from_le_bytes(chunk[26..28].try_into().unwrap()) as u32;
                let hi = u16::from_le_bytes(chunk[20..22].try_into().unwrap()) as u32;
                let size = u32::from_le_bytes(chunk[28..32].try_into().unwrap());
                found = Some(((hi << 16) | lo, size, chunk[11] & 0x10 != 0));
                break;
            }
        }
        let (cluster, size, is_dir) = found.ok_or_else(|| {
            std::io::Error::new(ErrorKind::NotFound, format!("{component} not found"))
        })?;
        if last {
            if is_dir {
                return Err(std::io::Error::new(
                    ErrorKind::InvalidData,
                    format!("{component} is a directory"),
                ));
            }
            let mut out = Vec::new();
            let mut c = cluster;
            let mut guard = 0usize;
            while c >= 2 && (c as usize) < fat.len() && guard <= fat.len() {
                out.extend_from_slice(&read_cluster(&mut file, c)?);
                let next = fat[c as usize];
                if next >= FAT32_EOC {
                    break;
                }
                c = next;
                guard += 1;
            }
            out.truncate(size as usize);
            return Ok(out);
        }
        if !is_dir {
            return Err(std::io::Error::new(
                ErrorKind::InvalidData,
                format!("{component} is a file, not a directory"),
            ));
        }
        dir_cluster = cluster;
    }
    Err(std::io::Error::new(
        ErrorKind::NotFound,
        "empty path".to_string(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sized_image(dir: &Path, name: &str, bytes: u64) -> std::path::PathBuf {
        let path = dir.join(name);
        let f = File::create(&path).unwrap();
        f.set_len(bytes).unwrap();
        path
    }

    #[test]
    fn crc32_matches_known_vector() {
        // CRC-32 of "123456789" is 0xCBF43926.
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn mbr_has_signature_and_partition() {
        let dir = tempfile::tempdir().unwrap();
        let path = sized_image(dir.path(), "mbr.img", 64 * 1024 * 1024);
        write_mbr(&path, 0x0C, true).unwrap();
        let sector = read_sector_at(&path, 0);
        assert_eq!(&sector[510..512], &[0x55, 0xAA]);
        assert_eq!(sector[446], 0x80); // bootable
        assert_eq!(sector[450], 0x0C); // FAT32 LBA
        assert_eq!(
            u32::from_le_bytes(sector[454..458].try_into().unwrap()),
            2048
        );
        let sectors = u32::from_le_bytes(sector[458..462].try_into().unwrap());
        assert_eq!(u64::from(sectors) + 2048, 64 * 1024 * 1024 / 512);
    }

    #[test]
    fn mbr_rejects_tiny_image() {
        let dir = tempfile::tempdir().unwrap();
        let path = sized_image(dir.path(), "tiny.img", 512);
        assert!(matches!(
            write_mbr(&path, 0x0C, true).unwrap_err(),
            KalabootError::NotSupported(_)
        ));
    }

    #[test]
    fn gpt_headers_and_entries_are_self_consistent() {
        let dir = tempfile::tempdir().unwrap();
        let path = sized_image(dir.path(), "gpt.img", 64 * 1024 * 1024);
        write_gpt(&path, GptPartitionKind::BasicData).unwrap();

        // Protective MBR.
        let pmbr = read_sector_at(&path, 0);
        assert_eq!(pmbr[450], 0xEE);
        assert_eq!(&pmbr[510..512], &[0x55, 0xAA]);

        // Primary header.
        let primary = read_sector_at(&path, 1);
        assert_eq!(&primary[0..8], b"EFI PART");
        let stored_crc = u32::from_le_bytes(primary[16..20].try_into().unwrap());
        let mut zeroed = primary.clone();
        zeroed[16..20].copy_from_slice(&0u32.to_le_bytes());
        assert_eq!(crc32(&zeroed[..92]), stored_crc);
        assert_eq!(u64::from_le_bytes(primary[32..40].try_into().unwrap()), 1);
        assert_eq!(u64::from_le_bytes(primary[80..88].try_into().unwrap()), 2);

        // Entries CRC matches the header's stored value.
        let entries_crc = u32::from_le_bytes(primary[96..100].try_into().unwrap());
        let mut entries = Vec::new();
        for s in 2..34 {
            entries.extend_from_slice(&read_sector_at(&path, s));
        }
        assert_eq!(crc32(&entries), entries_crc);
        // First entry: basic-data GUID, spans 2048..last usable.
        assert_eq!(&entries[0..16], &GptPartitionKind::BasicData.type_guid());
        assert_eq!(
            u64::from_le_bytes(entries[32..40].try_into().unwrap()),
            2048
        );
        let total_sectors = 64 * 1024 * 1024 / 512;
        assert_eq!(
            u64::from_le_bytes(entries[40..48].try_into().unwrap()),
            total_sectors - 33
        );

        // Backup header at the last LBA.
        let backup = read_sector_at(&path, total_sectors - 1);
        assert_eq!(&backup[0..8], b"EFI PART");
        assert_eq!(
            u64::from_le_bytes(backup[32..40].try_into().unwrap()),
            total_sectors - 1
        );
        assert_eq!(u64::from_le_bytes(backup[40..48].try_into().unwrap()), 1);
    }

    #[test]
    fn gpt_efi_system_partition_type() {
        let dir = tempfile::tempdir().unwrap();
        let path = sized_image(dir.path(), "gpt-esp.img", 64 * 1024 * 1024);
        write_gpt(&path, GptPartitionKind::EfiSystem).unwrap();
        let mut entries = Vec::new();
        for s in 2..34 {
            entries.extend_from_slice(&read_sector_at(&path, s));
        }
        assert_eq!(&entries[0..16], &GptPartitionKind::EfiSystem.type_guid());
    }

    #[test]
    fn fat32_boot_sector_and_root_dir_are_valid() {
        let dir = tempfile::tempdir().unwrap();
        let path = sized_image(dir.path(), "fat32.img", 64 * 1024 * 1024);
        format_fat32(&path, "KALABOOT").unwrap();

        let boot = read_sector_at(&path, 0);
        assert_eq!(&boot[0..3], &[0xEB, 0x58, 0x90]);
        assert_eq!(&boot[3..11], b"KALABOOT");
        assert_eq!(u16::from_le_bytes(boot[11..13].try_into().unwrap()), 512);
        assert_eq!(boot[13], 1); // sectors/cluster for a 64 MiB image
        assert_eq!(u16::from_le_bytes(boot[14..16].try_into().unwrap()), 32);
        assert_eq!(boot[16], 2); // two FATs
        assert_eq!(boot[21], 0xF8);
        assert_eq!(&boot[82..90], b"FAT32   ");
        assert_eq!(&boot[510..512], &[0x55, 0xAA]);
        let fat_sectors = u32::from_le_bytes(boot[36..40].try_into().unwrap());
        assert!(fat_sectors > 0);

        // FSInfo.
        let fsinfo = read_sector_at(&path, 1);
        assert_eq!(&fsinfo[0..4], &0x4161_5252u32.to_le_bytes());
        assert_eq!(&fsinfo[484..488], &0x6141_7272u32.to_le_bytes());
        assert_eq!(&fsinfo[508..512], &0xAA55_0000u32.to_le_bytes());

        // Backup boot sector + backup FSInfo.
        assert_eq!(read_sector_at(&path, 6), boot);
        assert_eq!(read_sector_at(&path, 7), fsinfo);

        // FAT[0..2] media + EOC markers.
        let fat = read_sector_at(&path, 32);
        assert_eq!(
            u32::from_le_bytes(fat[0..4].try_into().unwrap()),
            0x0FFF_FFF8
        );
        assert_eq!(
            u32::from_le_bytes(fat[4..8].try_into().unwrap()),
            0x0FFF_FFFF
        );
        assert_eq!(
            u32::from_le_bytes(fat[8..12].try_into().unwrap()),
            0x0FFF_FFFF
        );

        // Root directory cluster: volume label entry.
        let data_start = 32 + 2 * fat_sectors;
        let root = read_sector_at(&path, u64::from(data_start));
        assert_eq!(&root[0..11], b"KALABOOT   ");
        assert_eq!(root[11], 0x08);
        assert_eq!(root[32], 0x00); // end-of-directory marker
    }

    #[test]
    fn fat32_rejects_tiny_image() {
        let dir = tempfile::tempdir().unwrap();
        let path = sized_image(dir.path(), "tiny.img", 1024 * 1024);
        assert!(matches!(
            format_fat32(&path, "KALABOOT").unwrap_err(),
            KalabootError::NotSupported(_)
        ));
    }

    #[test]
    fn ntfs_strategy_documents_os_format_path() {
        let s = ntfs_strategy();
        assert!(s.contains("FormatEx"));
        assert!(s.contains("NOT a native Rust"));
        assert!(s.contains("UEFI:NTFS"));
    }

    /// Test-only GPT validator: checks the protective MBR, the primary
    /// header CRC, the partition-entries CRC and the backup header CRC.
    /// Returns the first inconsistency found. There is no GPT *reader*
    /// in shipped code (only the writer), so this validator lives in
    /// the tests — it is the oracle for the "bad GPT CRC" edge cases.
    fn validate_gpt(path: &Path) -> Result<(), String> {
        let total_sectors = File::open(path)
            .map_err(|e| e.to_string())?
            .metadata()
            .map_err(|e| e.to_string())?
            .len()
            / SECTOR_SIZE;
        if total_sectors < 67 {
            return Err("image too small for GPT".to_string());
        }
        let pmbr = read_sector_at(path, 0);
        if pmbr[450] != 0xEE {
            return Err("protective MBR is not type 0xEE".to_string());
        }
        if pmbr[510..512] != [0x55, 0xAA] {
            return Err("protective MBR signature missing".to_string());
        }
        let primary = read_sector_at(path, 1);
        if &primary[0..8] != b"EFI PART" {
            return Err("primary header signature missing".to_string());
        }
        let stored_crc = u32::from_le_bytes(primary[16..20].try_into().unwrap());
        let mut zeroed = primary.clone();
        zeroed[16..20].copy_from_slice(&0u32.to_le_bytes());
        if crc32(&zeroed[..92]) != stored_crc {
            return Err("primary header CRC mismatch".to_string());
        }
        let entries_crc = u32::from_le_bytes(primary[96..100].try_into().unwrap());
        let mut entries = Vec::new();
        for s in 2..34 {
            entries.extend_from_slice(&read_sector_at(path, s));
        }
        if crc32(&entries) != entries_crc {
            return Err("partition entries CRC mismatch".to_string());
        }
        let backup = read_sector_at(path, total_sectors - 1);
        if &backup[0..8] != b"EFI PART" {
            return Err("backup header signature missing".to_string());
        }
        let backup_crc = u32::from_le_bytes(backup[16..20].try_into().unwrap());
        let mut backup_zeroed = backup.clone();
        backup_zeroed[16..20].copy_from_slice(&0u32.to_le_bytes());
        if crc32(&backup_zeroed[..92]) != backup_crc {
            return Err("backup header CRC mismatch".to_string());
        }
        Ok(())
    }

    /// Flip one byte of a file in place (corruption helper for CRC tests).
    fn corrupt_byte(path: &Path, offset: u64) {
        use std::io::SeekFrom;
        let mut f = File::options().read(true).write(true).open(path).unwrap();
        f.seek(SeekFrom::Start(offset)).unwrap();
        let mut b = [0u8; 1];
        f.read_exact(&mut b).unwrap();
        f.seek(SeekFrom::Start(offset)).unwrap();
        f.write_all(&[b[0] ^ 0xFF]).unwrap();
    }

    #[test]
    fn gpt_validator_accepts_written_image() {
        let dir = tempfile::tempdir().unwrap();
        let path = sized_image(dir.path(), "gpt.img", 64 * 1024 * 1024);
        write_gpt(&path, GptPartitionKind::BasicData).unwrap();
        assert!(validate_gpt(&path).is_ok());
    }

    #[test]
    fn gpt_validator_rejects_bad_header_crc() {
        let dir = tempfile::tempdir().unwrap();
        let path = sized_image(dir.path(), "gpt.img", 64 * 1024 * 1024);
        write_gpt(&path, GptPartitionKind::BasicData).unwrap();
        // Corrupt one byte inside the primary header (my_lba field).
        corrupt_byte(&path, SECTOR_SIZE + 32);
        let err = validate_gpt(&path).unwrap_err();
        assert!(err.contains("header CRC"), "{err}");
    }

    #[test]
    fn gpt_validator_rejects_bad_entries_crc() {
        let dir = tempfile::tempdir().unwrap();
        let path = sized_image(dir.path(), "gpt.img", 64 * 1024 * 1024);
        write_gpt(&path, GptPartitionKind::BasicData).unwrap();
        // Corrupt the first partition entry (sector 2).
        corrupt_byte(&path, 2 * SECTOR_SIZE);
        let err = validate_gpt(&path).unwrap_err();
        assert!(err.contains("entries CRC"), "{err}");
    }

    #[test]
    fn gpt_validator_rejects_bad_backup_header_crc() {
        let dir = tempfile::tempdir().unwrap();
        let path = sized_image(dir.path(), "gpt.img", 64 * 1024 * 1024);
        write_gpt(&path, GptPartitionKind::BasicData).unwrap();
        let total_sectors = 64 * 1024 * 1024 / SECTOR_SIZE;
        // Corrupt one byte inside the backup header (last LBA).
        corrupt_byte(&path, (total_sectors - 1) * SECTOR_SIZE + 32);
        let err = validate_gpt(&path).unwrap_err();
        assert!(err.contains("header CRC"), "{err}");
    }

    #[test]
    fn gpt_rejects_tiny_image() {
        let dir = tempfile::tempdir().unwrap();
        let path = sized_image(dir.path(), "tiny.img", 33 * SECTOR_SIZE);
        assert!(matches!(
            write_gpt(&path, GptPartitionKind::BasicData).unwrap_err(),
            KalabootError::NotSupported(_)
        ));
    }
}
