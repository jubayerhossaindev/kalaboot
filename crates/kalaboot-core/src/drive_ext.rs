//! Extended drive handling — 1:1 port of Rufus `drive.c` / `drive.h`
//! (non-VDS parts).
//!
//! Rufus: The Reliable USB Formatting Utility — Copyright © 2011-2025
//! Pete Batard <pete@akeo.ie>, GPLv3. This is an independent Rust
//! re-implementation of the same behaviour (not a copy of the C code);
//! see `NOTICE` for attribution.
//!
//! Covered here (Rufus names in the doc comments):
//! - partition-table read/write helpers (`AnalyzeMBR`, `AnalyzePBR`,
//!   `GetFsName`, `GetEspOffset`, `GetDrivePartitionData`,
//!   `GetMBRPartitionType`, `GetGPTPartitionType`)
//! - partition create/delete without VDS (`CreatePartition`,
//!   `ClearPartition`, `ClearMBRGPT`, `InitializeDisk`,
//!   `RefreshDriveLayout`, `RefreshLayout`) — the pure layout math is
//!   portable; the `IOCTL_DISK_SET_DRIVE_LAYOUT_EX` call is Windows-only
//!   and uses only enabled `windows` 0.58 features. `DeletePartition`
//!   is VDS-only in Rufus and is implemented for real in
//!   [`crate::vds::delete_partition`] (see [`delete_partition`]).
//! - ESP mount/toggle (`ToggleEsp`, `GetEspGuid`, `StoreEspInfo`,
//!   `ClearEspInfo`) — the toggle itself is done on an in-memory copy of
//!   the layout, so it is unit-testable without a disk; mounting the ESP
//!   goes through VDS (`crate::vds::mount_esp_vds`).
//! - mount/unmount and drive-letter management (`MountVolume`,
//!   `UnmountVolume`, `AltMountVolume`, `AltUnmountVolume`,
//!   `RemountVolume`, `GetDriveLetters`, `GetUnusedDriveLetter`,
//!   `IsDriveLetterInUse`, `RemoveDriveLetters`, `FlushDrive`,
//!   `GetDriveLabel`, `GetDriveSize`, `IsMediaPresent`).
//! - VDS operations (`DeletePartition`, `InitializeDisk`,
//!   `RefreshLayout`, `VdsRescan`) — real VDS COM in
//!   [`crate::vds`].
//!
//! This module never writes to a real disk on its own: every function
//! that touches a device takes an explicit handle/path, and the
//! in-memory helpers work on plain byte slices. Callers must still
//! gate real-disk writes behind [`crate::is_safe_target`].

use crate::error::{KalabootError, Result};

/// Sectors Rufus zeroes at the start of a disk when clearing the
/// MBR/GPT (`MAX_SECTORS_TO_CLEAR` = 8 MiB / 512).
pub const MAX_SECTORS_TO_CLEAR: u64 = 16_384;
/// Sectors Rufus zeroes at the end of a disk (`MAX_SECTORS_TO_CLEAR / 8`).
pub const MAX_SECTORS_TO_CLEAR_TAIL: u64 = MAX_SECTORS_TO_CLEAR / 8;
/// Maximum partitions Rufus handles (`MAX_PARTITIONS`).
pub const MAX_PARTITIONS: usize = 16;
/// Maximum stored ESP-toggle records (`MAX_ESP_TOGGLE`).
pub const MAX_ESP_TOGGLE: usize = 8;
/// Default ESP mount point (`DEFAULT_ESP_MOUNT_POINT` = `S:\`).
pub const DEFAULT_ESP_MOUNT_POINT: &str = "S:\\";
/// Default ESP size Rufus creates (260 MiB).
pub const DEFAULT_ESP_SIZE: u64 = 260 * 1024 * 1024;
/// Default MSR partition size Rufus creates (128 MiB).
pub const DEFAULT_MSR_SIZE: u64 = 128 * 1024 * 1024;
/// First-partition offset Rufus uses for GPT / non-old-BIOS layouts (1 MiB).
pub const FIRST_PARTITION_OFFSET: u64 = 1024 * 1024;
/// GPT backup area: 33 sectors at the end of the disk.
pub const GPT_BACKUP_SECTORS: u64 = 33;

/// EFI System Partition type GUID, little-endian on-disk byte order
/// (`PARTITION_GENERIC_ESP` C12A7328-F81F-11D2-BA4B-00A0C93EC93B).
pub const PARTITION_GENERIC_ESP_GUID: [u8; 16] = [
    0x28, 0x73, 0x2a, 0xc1, 0x1f, 0xf8, 0xd2, 0x11, 0xba, 0x4b, 0x00, 0xa0, 0xc9, 0x3e, 0xc9, 0x3b,
];
/// Microsoft Basic Data partition type GUID
/// (`PARTITION_MICROSOFT_DATA` EBD0A0A2-B9E5-4433-87C0-68B6B72699C7).
pub const PARTITION_MICROSOFT_DATA_GUID: [u8; 16] = [
    0xa2, 0xa0, 0xd0, 0xeb, 0xe5, 0xb9, 0x33, 0x44, 0x87, 0xc0, 0x68, 0xb6, 0xb7, 0x26, 0x99, 0xc7,
];
/// Microsoft Reserved partition type GUID
/// (`PARTITION_MICROSOFT_RESERVED` E3C9E316-0B5C-4DB8-81 7D-F92DF00215AE).
pub const PARTITION_MICROSOFT_RESERVED_GUID: [u8; 16] = [
    0x16, 0xe3, 0xc9, 0xe3, 0x5c, 0x0b, 0xd8, 0x4d, 0x81, 0x7d, 0xf9, 0x2d, 0xf0, 0x02, 0x15, 0xae,
];
/// Linux filesystem data partition type GUID
/// (`PARTITION_LINUX_DATA` 0FC63DAF-8483-4772-8E79-3D69D8477DE4).
pub const PARTITION_LINUX_DATA_GUID: [u8; 16] = [
    0xaf, 0x3d, 0xc6, 0x0f, 0x83, 0x84, 0x72, 0x47, 0x8e, 0x79, 0x3d, 0x69, 0xd8, 0x47, 0x7d, 0xe4,
];

/// MBR partition type for an EFI System Partition (Rufus `ToggleEsp`).
pub const MBR_TYPE_ESP: u8 = 0xef;
/// MBR partition type for FAT32 (non-LBA).
pub const MBR_TYPE_FAT32: u8 = 0x0b;
/// MBR partition type for FAT32 LBA.
pub const MBR_TYPE_FAT32_LBA: u8 = 0x0c;
/// MBR partition type for FAT16 LBA.
pub const MBR_TYPE_FAT16_LBA: u8 = 0x0e;
/// MBR partition type for FAT16 (non-LBA).
pub const MBR_TYPE_FAT16: u8 = 0x06;
/// MBR partition type for FAT12.
pub const MBR_TYPE_FAT12: u8 = 0x01;
/// MBR protective partition type for GPT disks.
pub const MBR_TYPE_GPT_PROTECTIVE: u8 = 0xee;

/// Partition style, mirroring Win32 `PARTITION_STYLE`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartitionStyle {
    /// `PARTITION_STYLE_MBR`.
    Mbr,
    /// `PARTITION_STYLE_GPT`.
    Gpt,
    /// `PARTITION_STYLE_SFD` (super-floppy, no partition table).
    Sfd,
    /// `PARTITION_STYLE_RAW` / unknown.
    Raw,
}

/// One partition entry in a planned layout (Rufus `CreatePartition`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartitionPlan {
    /// Byte offset of the partition on the disk.
    pub offset: u64,
    /// Size in bytes.
    pub size: u64,
    /// GPT type GUID (GPT) or MBR type byte in `mbr_type` (MBR).
    pub gpt_type_guid: [u8; 16],
    /// MBR partition type byte (MBR layouts only).
    pub mbr_type: u8,
    /// `true` when this entry is the bootable / active partition (MBR).
    pub bootable: bool,
    /// GPT partition name (UTF-16 in the real layout; ASCII subset here).
    pub name: String,
}

/// Extra partitions Rufus can add after the main one
/// (`XP_ESP`, `XP_MSR`, `XP_UEFI_NTFS`, `XP_PERSISTENCE`, `XP_COMPAT`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ExtraPartitions {
    /// EFI System Partition up front (GPT only).
    pub esp: bool,
    /// Microsoft Reserved Partition (GPT only, 128 MiB).
    pub msr: bool,
    /// UEFI:NTFS partition at the end of the disk.
    pub uefi_ntfs: bool,
    /// Linux persistence partition at the end of the disk.
    pub persistence: bool,
    /// BIOS compatibility partition (one track).
    pub compat: bool,
}

/// Input for [`plan_partitions`] (Rufus `CreatePartition`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PartitionLayoutInput {
    /// Partition style to create.
    pub style: PartitionStyle,
    /// Total disk size in bytes.
    pub disk_size: u64,
    /// Sector size in bytes (usually 512 or 4096).
    pub sector_size: u64,
    /// Sectors per track (geometry; Rufus uses the drive's value).
    pub sectors_per_track: u64,
    /// Cluster size in bytes (0 = default 512).
    pub cluster_size: u64,
    /// `true` when the "old BIOS fixes" option is on.
    pub old_bios_fixes: bool,
    /// `true` when the whole disk is written as an ESP (`write_as_esp`).
    pub write_as_esp: bool,
    /// Extra partitions to create.
    pub extra: ExtraPartitions,
    /// Persistence partition size in bytes (only with `extra.persistence`).
    pub persistence_size: u64,
    /// UEFI:NTFS image size in bytes (only with `extra.uefi_ntfs`).
    pub uefi_ntfs_size: u64,
}

/// Round `value` up to a multiple of `align` (Rufus `CEILING_ALIGN`).
pub fn ceiling_align(value: u64, align: u64) -> u64 {
    if align == 0 {
        return value;
    }
    value.div_ceil(align) * align
}

/// Round `value` down to a multiple of `align` (Rufus `FLOOR_ALIGN`).
pub fn floor_align(value: u64, align: u64) -> u64 {
    if align == 0 {
        return value;
    }
    value / align * align
}

/// Compute the starting offset of the first partition, following Rufus
/// `CreatePartition`: 1 MiB for GPT (or when old-BIOS fixes are off),
/// otherwise a cylinder-aligned offset, doubled for GRUB2, when
/// old-BIOS fixes are on for MBR.
pub fn first_partition_offset(
    style: PartitionStyle,
    old_bios_fixes: bool,
    bytes_per_track: u64,
    cluster_size: u64,
) -> u64 {
    if style == PartitionStyle::Gpt || !old_bios_fixes {
        FIRST_PARTITION_OFFSET
    } else {
        ceiling_align(bytes_per_track, cluster_size) * 2
    }
}

/// Plan the partition layout for a disk, following Rufus `CreatePartition`
/// (layout math only — no disk access).
///
/// Returns the partitions in on-disk order: optional ESP and MSR first,
/// then the main data partition, then any trailing extra partitions.
/// Returns an error when the disk is too small for the requested layout.
pub fn plan_partitions(input: PartitionLayoutInput) -> Result<Vec<PartitionPlan>> {
    if input.style == PartitionStyle::Sfd {
        return Ok(Vec::new());
    }
    if input.disk_size == 0 || input.sector_size == 0 || input.sectors_per_track == 0 {
        return Err(KalabootError::NotSupported(
            "plan_partitions: disk size, sector size and sectors-per-track must be non-zero".into(),
        ));
    }
    let cluster_size = if input.cluster_size == 0 {
        0x200
    } else {
        input.cluster_size
    };
    let bytes_per_track = input.sectors_per_track * input.sector_size;
    let mut parts: Vec<PartitionPlan> = Vec::new();
    let mut offset = first_partition_offset(
        input.style,
        input.old_bios_fixes,
        bytes_per_track,
        cluster_size,
    );

    let is_gpt = input.style == PartitionStyle::Gpt;
    // ESP up front (GPT only; Rufus also requires fixed media or
    // Windows 10 build > 15000 — that check lives in the caller).
    if is_gpt && input.extra.esp {
        parts.push(PartitionPlan {
            offset,
            size: DEFAULT_ESP_SIZE,
            gpt_type_guid: PARTITION_GENERIC_ESP_GUID,
            mbr_type: MBR_TYPE_ESP,
            bootable: false,
            name: "EFI System Partition".to_string(),
        });
        offset = ceiling_align(offset + DEFAULT_ESP_SIZE, bytes_per_track);
        if cluster_size % input.sector_size == 0 {
            offset = floor_align(offset, cluster_size);
        }
    }
    // MSR (GPT only, before the main partition).
    if is_gpt && input.extra.msr {
        parts.push(PartitionPlan {
            offset,
            size: DEFAULT_MSR_SIZE,
            gpt_type_guid: PARTITION_MICROSOFT_RESERVED_GUID,
            mbr_type: 0,
            bootable: false,
            name: "Microsoft Reserved Partition".to_string(),
        });
        offset = ceiling_align(offset + DEFAULT_MSR_SIZE, bytes_per_track);
        if cluster_size % input.sector_size == 0 {
            offset = floor_align(offset, cluster_size);
        }
    }

    let main_index = parts.len();
    parts.push(PartitionPlan {
        offset,
        size: 0, // filled in below
        gpt_type_guid: if input.write_as_esp {
            PARTITION_GENERIC_ESP_GUID
        } else {
            PARTITION_MICROSOFT_DATA_GUID
        },
        mbr_type: 0,
        bootable: false,
        name: if input.write_as_esp {
            "EFI System Partition".to_string()
        } else {
            "Main Data Partition".to_string()
        },
    });

    // Trailing extra partitions (aligned to a track, at the end of disk).
    let mut trailing: Vec<PartitionPlan> = Vec::new();
    if input.extra.persistence {
        if input.persistence_size == 0 {
            return Err(KalabootError::NotSupported(
                "plan_partitions: persistence partition requested with size 0".into(),
            ));
        }
        trailing.push(PartitionPlan {
            offset: 0,
            size: ceiling_align(input.persistence_size, bytes_per_track),
            gpt_type_guid: PARTITION_LINUX_DATA_GUID,
            mbr_type: 0x83,
            bootable: false,
            name: "Linux Persistence".to_string(),
        });
    }
    if input.extra.esp && !is_gpt {
        // ESP at the end (MBR case) — Rufus puts it after the main part.
        trailing.push(PartitionPlan {
            offset: 0,
            size: ceiling_align(DEFAULT_ESP_SIZE, bytes_per_track),
            gpt_type_guid: PARTITION_GENERIC_ESP_GUID,
            mbr_type: MBR_TYPE_ESP,
            bootable: false,
            name: "EFI System Partition".to_string(),
        });
    } else if input.extra.uefi_ntfs {
        if input.uefi_ntfs_size == 0 {
            return Err(KalabootError::NotSupported(
                "plan_partitions: UEFI:NTFS partition requested with size 0".into(),
            ));
        }
        trailing.push(PartitionPlan {
            offset: 0,
            size: ceiling_align(input.uefi_ntfs_size, bytes_per_track),
            gpt_type_guid: PARTITION_MICROSOFT_DATA_GUID,
            mbr_type: 0x07,
            bootable: false,
            name: "UEFI:NTFS".to_string(),
        });
    } else if input.extra.compat {
        trailing.push(PartitionPlan {
            offset: 0,
            size: bytes_per_track,
            gpt_type_guid: PARTITION_MICROSOFT_DATA_GUID,
            mbr_type: 0x07,
            bootable: false,
            name: "BIOS Compatibility".to_string(),
        });
    }
    if parts.len() + trailing.len() > MAX_PARTITIONS {
        return Err(KalabootError::NotSupported(
            "plan_partitions: too many partitions requested".into(),
        ));
    }

    // Trailing partitions grow backwards from the end of the disk
    // (minus the GPT backup area for GPT).
    let mut last_offset = input.disk_size;
    if is_gpt {
        last_offset = last_offset.saturating_sub(GPT_BACKUP_SECTORS * input.sector_size);
    }
    for t in trailing.iter_mut().rev() {
        if t.size >= last_offset {
            return Err(KalabootError::NotSupported(
                "plan_partitions: disk too small for the requested extra partitions".into(),
            ));
        }
        t.offset = floor_align(last_offset - t.size, bytes_per_track);
        last_offset = t.offset;
    }
    parts.extend(trailing);

    // Main partition fills the remaining space, aligned to a track and
    // (when divisible) to the cluster size, like Rufus.
    let main_size = last_offset.saturating_sub(parts[main_index].offset);
    let mut main_size = floor_align(main_size, bytes_per_track);
    if cluster_size % input.sector_size == 0 {
        main_size = floor_align(main_size, cluster_size);
    }
    if main_size == 0 {
        return Err(KalabootError::NotSupported(
            "plan_partitions: disk too small for a main partition".into(),
        ));
    }
    parts[main_index].size = main_size;
    Ok(parts)
}

/// Byte ranges Rufus zeroes when clearing a disk (Rufus `ClearMBRGPT`):
/// `MAX_SECTORS_TO_CLEAR` sectors at the start and
/// `MAX_SECTORS_TO_CLEAR / 8` sectors at the end of the disk.
/// Returns `(offset, length)` pairs.
pub fn clear_mbr_gpt_regions(disk_size: u64, sector_size: u64) -> Vec<(u64, u64)> {
    let head = MAX_SECTORS_TO_CLEAR * sector_size;
    let tail = MAX_SECTORS_TO_CLEAR_TAIL * sector_size;
    let mut regions = vec![(0, head)];
    if disk_size > tail {
        regions.push((disk_size - tail, tail));
    }
    regions
}

/// Zero a partition-sized region in a writable stream (Rufus
/// `ClearPartition`): writes `size` zero bytes at `offset`.
/// Works on any `Write + Seek` target — in tests, a temp file.
pub fn clear_partition_region<W: std::io::Write + std::io::Seek>(
    w: &mut W,
    offset: u64,
    size: u64,
) -> Result<()> {
    use std::io::SeekFrom;
    let zero = vec![0u8; 64 * 1024];
    w.seek(SeekFrom::Start(offset))?;
    let mut left = size;
    while left > 0 {
        let n = left.min(zero.len() as u64) as usize;
        w.write_all(&zero[..n])?;
        left -= n as u64;
    }
    Ok(())
}

/// MBR partition type name (Rufus `GetMBRPartitionType`, table in
/// `mbr_types.h`). Returns `"Unknown"` for unlisted types.
pub fn mbr_partition_type_name(partition_type: u8) -> &'static str {
    match partition_type {
        0x00 => "Empty",
        0x01 => "FAT12",
        0x02 => "XENIX root",
        0x03 => "XENIX usr",
        0x04 => "Small FAT16",
        0x05 => "Extended",
        0x06 => "FAT16",
        0x07 => "NTFS/exFAT/UDF",
        0x08 => "AIX",
        0x09 => "AIX Bootable",
        0x0a => "OS/2 Boot Manager",
        0x0b => "FAT32",
        0x0c => "FAT32 LBA",
        0x0e => "FAT16 LBA",
        0x0f => "Extended LBA",
        0x10 => "OPUS",
        0x11 => "Hidden FAT12",
        0x12 => "Compaq Diagnostics",
        0x14 => "Hidden Small FAT16",
        0x16 => "Hidden FAT16",
        0x17 => "Hidden NTFS",
        0x18 => "AST SmartSleep",
        0x1b => "Hidden FAT32",
        0x1c => "Hidden FAT32 LBA",
        0x1e => "Hidden FAT16 LBA",
        0x20 | 0x23 => "Windows Mobile XIP",
        0x21 => "SpeedStor",
        0x24 => "NEC DOS",
        0x25 => "Windows Mobile IMGFS",
        0x27 => "Hidden NTFS WinRE",
        0x39 => "Plan 9",
        0x3c => "PMagic Recovery",
        0x40 => "Venix 80286",
        0x41 => "PPC PReP Boot",
        0x42 => "SFS",
        0x4d..=0x4f => "QNX4.x",
        0x50 | 0x51 | 0x53 | 0x54 => "OnTrack DM",
        0x52 => "CP/M",
        0x55 => "EZ Drive",
        0x56 => "Golden Bow",
        0x5c => "Priam EDisk",
        0x61 => "SpeedStor",
        0x63 => "GNU HURD/SysV",
        0x64..=0x69 => "Netware",
        0x70 => "DiskSecure MultiBoot",
        0x75 => "PC/IX",
        0x77 => "Novell",
        0x78 => "XOSL",
        0x7e => "F.I.X.",
        0x80 | 0x81 => "Minix",
        0x82 => "GNU/Linux Swap",
        0x83 => "GNU/Linux",
        0x84 => "Windows Hibernation",
        0x85 => "GNU/Linux Extended",
        0x86 | 0x87 => "NTFS Volume Set",
        0x88 => "GNU/Linux Plaintext",
        0x8d => "FreeDOS Hidden FAT12",
        0x8e => "GNU/Linux LVM",
        0x90 | 0x92 | 0x9a => "FreeDOS Hidden FAT16",
        0x91 | 0x9b => "FreeDOS Hidden Extended",
        0x93 => "GNU/Linux Hidden",
        0x96 => "CHRP ISO-9660",
        0x97 | 0x98 => "FreeDOS Hidden FAT32",
        0x9f => "BSD/OS",
        0xa0 | 0xa1 => "Hibernation",
        0xa2..=0xa4 => "SpeedStor",
        0xa5 => "FreeBSD",
        0xa6 => "OpenBSD",
        0xa7 => "NeXTSTEP",
        0xa8 => "Darwin UFS",
        0xa9 => "NetBSD",
        0xab => "Darwin Boot",
        0xaf => "HFS/HFS+",
        0xb0 => "BootStar Dummy",
        0xb1..=0xb3 => "QNX",
        0xb4 | 0xb6 => "SpeedStor",
        0xb7 => "BSDI",
        0xb8 => "BSDI Swap",
        0xbb => "BootWizard Hidden",
        0xbc => "Acronis SZ",
        0xbe => "Solaris Boot",
        0xbf => "Solaris",
        0xc0 => "Secured FAT",
        0xc1 => "DR DOS FAT12",
        0xc2 => "GNU/Linux Hidden",
        0xc3 => "GNU/Linux Hidden Swap",
        0xc4 => "DR DOS FAT16",
        0xc6 => "DR DOS FAT16",
        0xc7 => "Syrinx",
        0xcd => "ISOHybrid",
        0xda => "Non-FS Data",
        0xdb => "CP/M",
        0xde => "Dell Utility",
        0xdf => "BootIt",
        0xe0 => "ST AVFS",
        0xe1 | 0xe3 | 0xe4 | 0xe6 => "SpeedStor",
        0xe8 => "LUKS",
        0xea => "Rufus Extra",
        0xeb => "BeOS/Haiku",
        0xec => "SkyFS",
        0xed => "GPT Hybrid MBR",
        0xee => "GPT Protective MBR",
        0xef => "EFI System Partition",
        0xf0 => "PA-RISC Boot",
        0xf1 | 0xf3 | 0xf4 | 0xf6 => "SpeedStor",
        0xf2 => "DOS secondary",
        0xfa => "Bochs",
        0xfb => "VMware VMFS",
        0xfc => "VMware VMKCORE",
        0xfd => "GNU/Linux RAID Auto",
        0xfe => "LANstep",
        0xff => "XENIX BBT",
        _ => "Unknown",
    }
}

/// GPT partition type GUID name (Rufus `GetGPTPartitionType`,
/// `gpt_types.h`). The GUID is in on-disk (little-endian) byte order.
pub fn gpt_partition_type_name(guid: &[u8; 16]) -> &'static str {
    if guid == &PARTITION_GENERIC_ESP_GUID {
        "EFI System Partition"
    } else if guid == &PARTITION_MICROSOFT_DATA_GUID {
        "Microsoft Basic Data"
    } else if guid == &PARTITION_MICROSOFT_RESERVED_GUID {
        "Microsoft Reserved Partition"
    } else if guid == &PARTITION_LINUX_DATA_GUID {
        "Linux Filesystem"
    } else {
        "Unknown"
    }
}

/// Filesystem name from a volume boot sector (Rufus `GetFsName`):
/// checks the BPB signatures for FAT12/16/32, NTFS and exFAT.
/// Returns `None` when no known signature is present.
pub fn fs_name_from_boot_sector(sector: &[u8]) -> Option<&'static str> {
    if sector.len() < 512 || sector[510] != 0x55 || sector[511] != 0xaa {
        return None;
    }
    if &sector[0x03..0x0b] == b"NTFS    " {
        return Some("NTFS");
    }
    if &sector[0x03..0x0b] == b"EXFAT   " {
        return Some("exFAT");
    }
    if &sector[0x52..0x5a] == b"FAT32   " {
        return Some("FAT32");
    }
    if &sector[0x36..0x3e] == b"FAT16   " {
        return Some("FAT16");
    }
    if &sector[0x36..0x3e] == b"FAT12   " {
        return Some("FAT12");
    }
    None
}

/// Result of analysing an MBR sector (Rufus `AnalyzeMBR`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MbrAnalysis {
    /// `true` when the 0x55AA signature is present.
    pub has_signature: bool,
    /// `true` when this looks like a protective GPT MBR (type 0xEE).
    pub is_protective_gpt: bool,
    /// MBR partition type bytes of the four entries.
    pub partition_types: [u8; 4],
    /// Bootable flags of the four entries.
    pub bootable: [bool; 4],
    /// Disk signature (bytes 0x1B8..0x1BC), 0 when absent.
    pub disk_signature: u32,
}

/// Analyse a 512-byte MBR sector (Rufus `AnalyzeMBR`).
/// Returns an error when the buffer is not a full sector.
pub fn analyze_mbr(sector: &[u8]) -> Result<MbrAnalysis> {
    if sector.len() < 512 {
        return Err(KalabootError::NotSupported(
            "analyze_mbr: need a full 512-byte sector".into(),
        ));
    }
    let mut types = [0u8; 4];
    let mut bootable = [false; 4];
    for i in 0..4 {
        let e = 0x1be + i * 16;
        bootable[i] = sector[e] == 0x80;
        types[i] = sector[e + 4];
    }
    Ok(MbrAnalysis {
        has_signature: sector[510] == 0x55 && sector[511] == 0xaa,
        is_protective_gpt: types[0] == MBR_TYPE_GPT_PROTECTIVE,
        partition_types: types,
        bootable,
        disk_signature: u32::from_le_bytes([
            sector[0x1b8],
            sector[0x1b9],
            sector[0x1ba],
            sector[0x1bb],
        ]),
    })
}

/// Result of analysing a partition boot sector (Rufus `AnalyzePBR`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PbrAnalysis {
    /// Filesystem detected from the BPB (`None` when unknown).
    pub fs_name: Option<&'static str>,
    /// `true` when the 0x55AA signature is present.
    pub has_signature: bool,
    /// Bytes per sector from the BPB (offset 0x0B), 0 when unreadable.
    pub bytes_per_sector: u16,
    /// Sectors per cluster from the BPB (offset 0x0D).
    pub sectors_per_cluster: u8,
}

/// Analyse a partition boot sector (Rufus `AnalyzePBR`).
pub fn analyze_pbr(sector: &[u8]) -> Result<PbrAnalysis> {
    if sector.len() < 512 {
        return Err(KalabootError::NotSupported(
            "analyze_pbr: need a full 512-byte sector".into(),
        ));
    }
    Ok(PbrAnalysis {
        fs_name: fs_name_from_boot_sector(sector),
        has_signature: sector[510] == 0x55 && sector[511] == 0xaa,
        bytes_per_sector: u16::from_le_bytes([sector[0x0b], sector[0x0c]]),
        sectors_per_cluster: sector[0x0d],
    })
}

/// A GPT partition entry as read from the on-disk table
/// (128-byte entries, `PARTITION_INFORMATION_EX` equivalent).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GptEntry {
    /// Partition type GUID (on-disk byte order).
    pub type_guid: [u8; 16],
    /// Unique partition GUID (on-disk byte order).
    pub unique_guid: [u8; 16],
    /// First LBA.
    pub first_lba: u64,
    /// Last LBA (inclusive).
    pub last_lba: u64,
    /// Attribute flags.
    pub attributes: u64,
    /// Partition name (UTF-16, lossy ASCII view).
    pub name: String,
}

/// Parse GPT partition entries from a raw GPT entry array
/// (Rufus `IOCTL_DISK_GET_DRIVE_LAYOUT_EX` result, in-memory form).
/// `entry_size` is usually 128; entries with a zero type GUID are skipped.
pub fn parse_gpt_entries(data: &[u8], entry_size: usize, count: usize) -> Vec<GptEntry> {
    let mut out = Vec::new();
    if entry_size < 128 {
        return out;
    }
    for i in 0..count {
        let off = i * entry_size;
        if off + 128 > data.len() {
            break;
        }
        let e = &data[off..off + 128];
        let mut type_guid = [0u8; 16];
        type_guid.copy_from_slice(&e[0..16]);
        if type_guid.iter().all(|&b| b == 0) {
            continue;
        }
        let mut unique_guid = [0u8; 16];
        unique_guid.copy_from_slice(&e[16..32]);
        let first_lba = u64::from_le_bytes(e[32..40].try_into().unwrap());
        let last_lba = u64::from_le_bytes(e[40..48].try_into().unwrap());
        let attributes = u64::from_le_bytes(e[48..56].try_into().unwrap());
        let mut name_units = Vec::new();
        for j in 0..36 {
            let u = u16::from_le_bytes([e[56 + j * 2], e[57 + j * 2]]);
            if u == 0 {
                break;
            }
            name_units.push(u);
        }
        out.push(GptEntry {
            type_guid,
            unique_guid,
            first_lba,
            last_lba,
            attributes,
            name: String::from_utf16_lossy(&name_units),
        });
    }
    out
}

/// Find the ESP offset in a GPT entry array (Rufus `GetEspOffset` for
/// GPT): returns the byte offset of the first ESP partition, or `None`.
pub fn find_esp_offset_gpt(entries: &[GptEntry], sector_size: u64) -> Option<u64> {
    entries
        .iter()
        .find(|e| e.type_guid == PARTITION_GENERIC_ESP_GUID)
        .map(|e| e.first_lba * sector_size)
}

/// Find the ESP offset in an MBR (Rufus `GetEspOffset` for MBR):
/// returns the byte offset of the first 0xEF partition, or `None`.
pub fn find_esp_offset_mbr(mbr: &[u8], sector_size: u64) -> Result<Option<u64>> {
    let a = analyze_mbr(mbr)?;
    for (i, &partition_type) in a.partition_types.iter().enumerate() {
        if partition_type == MBR_TYPE_ESP {
            let e = 0x1be + i * 16;
            let lba = u32::from_le_bytes([mbr[e + 8], mbr[e + 9], mbr[e + 10], mbr[e + 11]]) as u64;
            return Ok(Some(lba * sector_size));
        }
    }
    Ok(None)
}

/// FAT MBR types Rufus tries when converting an ESP back to a basic
/// data partition (Rufus `ToggleEsp`, `fat_mbr_types` table).
pub const FAT_MBR_TYPES: [(u8, [u8; 8]); 4] = [
    (0x0b, *b"FAT     "),
    (0x01, *b"FAT12   "),
    (0x0e, *b"FAT16   "),
    (0x0c, *b"FAT32   "),
];

/// Detect the FAT MBR type from the filesystem magic in a boot sector
/// (Rufus `ToggleEsp`): checks offsets 0x36 and 0x52 for the
/// `FAT12   ` / `FAT16   ` / `FAT32   ` / `FAT     ` strings.
/// Defaults to 0x0B (FAT32 non-LBA) when nothing matches.
pub fn fat_mbr_type_for_boot_sector(boot_sector: &[u8]) -> u8 {
    if boot_sector.len() >= 0x5a {
        for offset in [0x36usize, 0x52] {
            for (mbr_type, magic) in FAT_MBR_TYPES {
                if boot_sector[offset..offset + 8] == magic {
                    return mbr_type;
                }
            }
        }
    }
    MBR_TYPE_FAT32
}

/// Toggle a GPT entry between ESP and Microsoft Basic Data in place
/// (Rufus `ToggleEsp`, GPT branch). Returns `true` when an entry was
/// changed. `to_esp` selects the direction.
pub fn toggle_esp_in_gpt_entries(entries: &mut [GptEntry], to_esp: bool) -> bool {
    for e in entries.iter_mut() {
        if to_esp && e.type_guid == PARTITION_MICROSOFT_DATA_GUID {
            e.type_guid = PARTITION_GENERIC_ESP_GUID;
            return true;
        }
        if !to_esp && e.type_guid == PARTITION_GENERIC_ESP_GUID {
            e.type_guid = PARTITION_MICROSOFT_DATA_GUID;
            return true;
        }
    }
    false
}

/// Toggle an MBR partition between ESP (0xEF) and a FAT type in place
/// (Rufus `ToggleEsp`, MBR branch). `boot_sector` is the partition's
/// boot sector, used to pick the FAT type when toggling back.
/// Returns `true` when an entry was changed.
pub fn toggle_esp_in_mbr(mbr: &mut [u8], boot_sector: &[u8], to_esp: bool) -> Result<bool> {
    if mbr.len() < 512 {
        return Err(KalabootError::NotSupported(
            "toggle_esp_in_mbr: need a full 512-byte MBR".into(),
        ));
    }
    for i in 0..4 {
        let e = 0x1be + i * 16;
        if to_esp && mbr[e + 4] != MBR_TYPE_ESP && mbr[e + 4] != 0x00 {
            mbr[e + 4] = MBR_TYPE_ESP;
            return Ok(true);
        }
        if !to_esp && mbr[e + 4] == MBR_TYPE_ESP {
            mbr[e + 4] = fat_mbr_type_for_boot_sector(boot_sector);
            return Ok(true);
        }
    }
    Ok(false)
}

/// Build the MBR-style GUID Rufus derives for an MBR partition when
/// storing ESP-toggle info (Rufus `ToggleEsp`): `Data1` = disk
/// signature, `Data4` = partition byte offset.
pub fn mbr_partition_guid(disk_signature: u32, partition_offset: u64) -> [u8; 16] {
    let mut guid = [0u8; 16];
    guid[0..4].copy_from_slice(&disk_signature.to_le_bytes());
    guid[8..16].copy_from_slice(&partition_offset.to_le_bytes());
    guid
}

// ---------------------------------------------------------------------------
// Windows-only: mount / unmount / drive letters (enabled `windows` features)
// ---------------------------------------------------------------------------

/// Windows-only implementation details. On non-Windows targets every
/// function here is replaced by a stub returning
/// [`KalabootError::NotSupported`].
#[cfg(windows)]
pub mod win {
    use super::*;
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{CloseHandle, HANDLE, INVALID_HANDLE_VALUE};
    use windows::Win32::Storage::FileSystem::{
        CreateFileW, DefineDosDeviceW, DeleteVolumeMountPointW, FlushFileBuffers,
        GetLogicalDriveStringsW, GetVolumeInformationByHandleW, SetVolumeMountPointW,
        DDD_NO_BROADCAST_SYSTEM, DDD_RAW_TARGET_PATH, DDD_REMOVE_DEFINITION, FILE_SHARE_READ,
        FILE_SHARE_WRITE, OPEN_EXISTING,
    };
    use windows::Win32::System::Ioctl::{
        CREATE_DISK, FSCTL_DISMOUNT_VOLUME, IOCTL_DISK_CREATE_DISK, IOCTL_DISK_GET_DRIVE_LAYOUT_EX,
        IOCTL_DISK_SET_DRIVE_LAYOUT_EX, IOCTL_DISK_UPDATE_PROPERTIES,
        IOCTL_STORAGE_GET_DEVICE_NUMBER, PARTITION_STYLE_RAW, STORAGE_DEVICE_NUMBER,
    };
    use windows::Win32::System::IO::DeviceIoControl;

    fn to_wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    /// Open `\\.\PhysicalDriveN` (Rufus `GetPhysicalHandle`).
    /// `write` requests `GENERIC_WRITE` as well as `GENERIC_READ`.
    pub fn open_physical_drive(drive_index: u32, write: bool) -> Result<HANDLE> {
        let path = format!("\\\\.\\PhysicalDrive{}", drive_index);
        let wide = to_wide(&path);
        let access = if write {
            windows::Win32::Foundation::GENERIC_READ.0 | windows::Win32::Foundation::GENERIC_WRITE.0
        } else {
            windows::Win32::Foundation::GENERIC_READ.0
        };
        let handle = unsafe {
            CreateFileW(
                PCWSTR(wide.as_ptr()),
                access,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                None,
                OPEN_EXISTING,
                windows::Win32::Storage::FileSystem::FILE_ATTRIBUTE_NORMAL,
                None,
            )
        }
        .map_err(|e| KalabootError::NotSupported(format!("open_physical_drive: {e}")))?;
        if handle == INVALID_HANDLE_VALUE {
            return Err(KalabootError::NotSupported(
                "open_physical_drive: invalid handle".into(),
            ));
        }
        Ok(handle)
    }

    /// Close a handle opened by this module.
    pub fn close_handle(handle: HANDLE) {
        if handle != INVALID_HANDLE_VALUE {
            let _ = unsafe { CloseHandle(handle) };
        }
    }

    /// Unmount a volume (Rufus `UnmountVolume`):
    /// `FSCTL_DISMOUNT_VOLUME` on an open volume handle.
    pub fn unmount_volume(handle: HANDLE) -> Result<()> {
        unsafe { DeviceIoControl(handle, FSCTL_DISMOUNT_VOLUME, None, 0, None, 0, None, None) }
            .map_err(|e| KalabootError::NotSupported(format!("unmount_volume: {e}")))
    }

    /// Mount a volume GUID path at a drive letter (Rufus `MountVolume`):
    /// `SetVolumeMountPointW`, or `DefineDosDeviceW` with
    /// `DDD_RAW_TARGET_PATH` for `\\?\GLOBALROOT` devices.
    pub fn mount_volume(drive_letter: char, volume_name: &str) -> Result<()> {
        if !drive_letter.is_ascii_alphabetic() || volume_name.is_empty() {
            return Err(KalabootError::NotSupported(
                "mount_volume: invalid drive letter or volume name".into(),
            ));
        }
        let mount_point = format!("{}:\\", drive_letter.to_ascii_uppercase());
        if volume_name.starts_with("\\\\?\\GLOBALROOT") {
            let dos_name = format!("{}:", drive_letter.to_ascii_uppercase());
            let target = volume_name.strip_prefix("\\\\?\\GLOBALROOT").unwrap_or("");
            let dos_w = to_wide(&dos_name);
            let target_w = to_wide(target);
            unsafe {
                DefineDosDeviceW(
                    DDD_RAW_TARGET_PATH | DDD_NO_BROADCAST_SYSTEM,
                    PCWSTR(dos_w.as_ptr()),
                    PCWSTR(target_w.as_ptr()),
                )
            }
            .map_err(|e| KalabootError::NotSupported(format!("mount_volume: {e}")))?;
            return Ok(());
        }
        let mp_w = to_wide(&mount_point);
        let vol_w = to_wide(volume_name);
        unsafe { SetVolumeMountPointW(PCWSTR(mp_w.as_ptr()), PCWSTR(vol_w.as_ptr())) }
            .map_err(|e| KalabootError::NotSupported(format!("mount_volume: {e}")))
    }

    /// Remove a drive-letter mount point (Rufus `AltUnmountVolume` /
    /// `DeleteVolumeMountPoint`).
    pub fn delete_volume_mount_point(drive_letter: char) -> Result<()> {
        let mount_point = format!("{}:\\", drive_letter.to_ascii_uppercase());
        let mp_w = to_wide(&mount_point);
        unsafe { DeleteVolumeMountPointW(PCWSTR(mp_w.as_ptr())) }
            .map_err(|e| KalabootError::NotSupported(format!("delete_volume_mount_point: {e}")))
    }

    /// Remove a DOS device definition (Rufus `RemoveDriveLetters` uses
    /// `DefineDosDevice(DDD_REMOVE_DEFINITION, ...)`).
    pub fn remove_dos_device(drive_letter: char) -> Result<()> {
        let dos_name = format!("{}:", drive_letter.to_ascii_uppercase());
        let dos_w = to_wide(&dos_name);
        unsafe {
            DefineDosDeviceW(
                DDD_REMOVE_DEFINITION,
                PCWSTR(dos_w.as_ptr()),
                PCWSTR(std::ptr::null()),
            )
        }
        .map_err(|e| KalabootError::NotSupported(format!("remove_dos_device: {e}")))
    }

    /// Flush a drive's buffers (Rufus `FlushDrive`): opens `\\.\X:` and
    /// calls `FlushFileBuffers`.
    pub fn flush_drive(drive_letter: char) -> Result<()> {
        let path = format!("\\\\.\\{}:", drive_letter.to_ascii_uppercase());
        let wide = to_wide(&path);
        let handle = unsafe {
            CreateFileW(
                PCWSTR(wide.as_ptr()),
                windows::Win32::Foundation::GENERIC_READ.0
                    | windows::Win32::Foundation::GENERIC_WRITE.0,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                None,
                OPEN_EXISTING,
                windows::Win32::Storage::FileSystem::FILE_ATTRIBUTE_NORMAL,
                None,
            )
        }
        .map_err(|e| KalabootError::NotSupported(format!("flush_drive: {e}")))?;
        if handle == INVALID_HANDLE_VALUE {
            return Err(KalabootError::NotSupported(
                "flush_drive: invalid handle".into(),
            ));
        }
        let r = unsafe { FlushFileBuffers(handle) };
        close_handle(handle);
        r.map_err(|e| KalabootError::NotSupported(format!("flush_drive: {e}")))
    }

    /// List all drive letters currently assigned (Rufus
    /// `GetLogicalDriveStrings` usage in `GetUnusedDriveLetter` /
    /// `IsDriveLetterInUse`).
    pub fn list_drive_letters() -> Result<Vec<char>> {
        let mut buf = vec![0u16; 26 * 4 + 1];
        let len = unsafe { GetLogicalDriveStringsW(Some(&mut buf)) };
        if len == 0 {
            return Err(KalabootError::NotSupported(
                "list_drive_letters: GetLogicalDriveStrings failed".into(),
            ));
        }
        let mut out = Vec::new();
        for chunk in buf[..len as usize].split(|&c| c == 0) {
            if let Some(&c) = chunk.first() {
                if c != 0 {
                    out.push(char::from_u32(c as u32).unwrap_or('?'));
                }
            }
        }
        Ok(out)
    }

    /// Return the first unused drive letter, scanning `C:`–`Z:`
    /// (Rufus `GetUnusedDriveLetter`). `None` when all are in use.
    pub fn get_unused_drive_letter() -> Result<Option<char>> {
        let used = list_drive_letters()?;
        for letter in 'C'..='Z' {
            if !used.iter().any(|u| u.eq_ignore_ascii_case(&letter)) {
                return Ok(Some(letter));
            }
        }
        Ok(None)
    }

    /// Check whether a drive letter is in use (Rufus `IsDriveLetterInUse`).
    pub fn is_drive_letter_in_use(drive_letter: char) -> Result<bool> {
        Ok(list_drive_letters()?
            .iter()
            .any(|u| u.eq_ignore_ascii_case(&drive_letter)))
    }

    /// Drive letters belonging to a physical drive (Rufus
    /// `GetDriveLetters` / `_GetDriveLettersAndType`): opens every
    /// `\\.\X:` and compares `IOCTL_STORAGE_GET_DEVICE_NUMBER`.
    pub fn get_drive_letters(drive_index: u32) -> Result<Vec<char>> {
        let mut out = Vec::new();
        for letter in list_drive_letters()? {
            let path = format!("\\\\.\\{}:", letter);
            let wide = to_wide(&path);
            let handle = match unsafe {
                CreateFileW(
                    PCWSTR(wide.as_ptr()),
                    0,
                    FILE_SHARE_READ | FILE_SHARE_WRITE,
                    None,
                    OPEN_EXISTING,
                    windows::Win32::Storage::FileSystem::FILE_ATTRIBUTE_NORMAL,
                    None,
                )
            } {
                Ok(h) if h != INVALID_HANDLE_VALUE => h,
                _ => continue,
            };
            let mut dev_number = STORAGE_DEVICE_NUMBER::default();
            let mut returned = 0u32;
            let ok = unsafe {
                DeviceIoControl(
                    handle,
                    IOCTL_STORAGE_GET_DEVICE_NUMBER,
                    None,
                    0,
                    Some(&mut dev_number as *mut _ as *mut std::ffi::c_void),
                    std::mem::size_of::<STORAGE_DEVICE_NUMBER>() as u32,
                    Some(&mut returned),
                    None,
                )
            }
            .is_ok();
            close_handle(handle);
            if ok && dev_number.DeviceNumber == drive_index {
                out.push(letter);
            }
        }
        Ok(out)
    }

    /// Remove all drive letters of a physical drive (Rufus
    /// `RemoveDriveLetters`): `DefineDosDevice(DDD_REMOVE_DEFINITION)`
    /// plus `DeleteVolumeMountPoint` for each letter. Returns the
    /// first (or last, when `return_last`) letter removed, if any.
    pub fn remove_drive_letters(drive_index: u32, return_last: bool) -> Result<Option<char>> {
        let letters = get_drive_letters(drive_index)?;
        if letters.is_empty() {
            return get_unused_drive_letter();
        }
        for &letter in &letters {
            let _ = remove_dos_device(letter);
            let _ = delete_volume_mount_point(letter);
        }
        Ok(if return_last {
            letters.last().copied()
        } else {
            letters.first().copied()
        })
    }

    /// Volume label and filesystem name for a volume handle (Rufus
    /// `GetDriveLabel` / `GetDrivePartitionData`, via
    /// `GetVolumeInformationByHandleW`).
    pub fn get_volume_info(handle: HANDLE) -> Result<(String, String)> {
        let mut label = vec![0u16; 261];
        let mut fs_name = vec![0u16; 64];
        unsafe {
            GetVolumeInformationByHandleW(
                handle,
                Some(&mut label),
                None,
                None,
                None,
                Some(&mut fs_name),
            )
        }
        .map_err(|e| KalabootError::NotSupported(format!("get_volume_info: {e}")))?;
        let label_end = label.iter().position(|&c| c == 0).unwrap_or(label.len());
        let fs_end = fs_name
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(fs_name.len());
        Ok((
            String::from_utf16_lossy(&label[..label_end]),
            String::from_utf16_lossy(&fs_name[..fs_end]),
        ))
    }

    /// Refresh a drive's layout (Rufus `RefreshDriveLayout`):
    /// `IOCTL_DISK_UPDATE_PROPERTIES`.
    pub fn refresh_drive_layout(handle: HANDLE) -> Result<()> {
        unsafe {
            DeviceIoControl(
                handle,
                IOCTL_DISK_UPDATE_PROPERTIES,
                None,
                0,
                None,
                0,
                None,
                None,
            )
        }
        .map_err(|e| KalabootError::NotSupported(format!("refresh_drive_layout: {e}")))
    }

    /// Re-read the partition table (Rufus `RefreshLayout`):
    /// `IOCTL_DISK_GET_DRIVE_LAYOUT_EX`, returning the raw bytes.
    pub fn get_drive_layout_raw(handle: HANDLE) -> Result<Vec<u8>> {
        let mut buf = vec![0u8; 4096];
        let mut returned = 0u32;
        unsafe {
            DeviceIoControl(
                handle,
                IOCTL_DISK_GET_DRIVE_LAYOUT_EX,
                None,
                0,
                Some(buf.as_mut_ptr() as *mut std::ffi::c_void),
                buf.len() as u32,
                Some(&mut returned),
                None,
            )
        }
        .map_err(|e| KalabootError::NotSupported(format!("get_drive_layout_raw: {e}")))?;
        buf.truncate(returned as usize);
        Ok(buf)
    }

    /// Apply a planned layout (Rufus `CreatePartition`'s
    /// `IOCTL_DISK_SET_DRIVE_LAYOUT_EX` call). The caller builds the
    /// `DRIVE_LAYOUT_INFORMATION_EX` bytes; this only issues the ioctl.
    /// The buffer must start with a valid `DRIVE_LAYOUT_INFORMATION_EX`.
    pub fn set_drive_layout(handle: HANDLE, layout_bytes: &[u8]) -> Result<()> {
        unsafe {
            DeviceIoControl(
                handle,
                IOCTL_DISK_SET_DRIVE_LAYOUT_EX,
                Some(layout_bytes.as_ptr() as *const std::ffi::c_void),
                layout_bytes.len() as u32,
                None,
                0,
                None,
                None,
            )
        }
        .map_err(|e| KalabootError::NotSupported(format!("set_drive_layout: {e}")))
    }

    /// Initialise a disk (Rufus `InitializeDisk`): delete the drive
    /// layout with `IOCTL_DISK_CREATE_DISK` (`CREATE_DISK` of style
    /// `PARTITION_STYLE_RAW`), then refresh it with
    /// `IOCTL_DISK_UPDATE_PROPERTIES`.
    pub fn initialize_disk(drive_index: u32) -> Result<()> {
        let handle = open_physical_drive(drive_index, true)?;
        let create_disk = CREATE_DISK {
            PartitionStyle: PARTITION_STYLE_RAW,
            ..Default::default()
        };
        let r = unsafe {
            DeviceIoControl(
                handle,
                IOCTL_DISK_CREATE_DISK,
                Some(&create_disk as *const _ as *const std::ffi::c_void),
                std::mem::size_of::<CREATE_DISK>() as u32,
                None,
                0,
                None,
                None,
            )
        };
        if let Err(e) = r {
            close_handle(handle);
            return Err(KalabootError::NotSupported(format!(
                "initialize_disk: could not delete drive layout: {e}"
            )));
        }
        let r = refresh_drive_layout(handle);
        close_handle(handle);
        r.map_err(|e| {
            KalabootError::NotSupported(format!(
                "initialize_disk: could not refresh drive layout: {e}"
            ))
        })
    }
}

/// Non-Windows stubs for the Windows-only drive operations above.
/// Every stub returns [`KalabootError::NotSupported`] naming the Win32
/// API it would need.
#[cfg(not(windows))]
pub mod win {
    use super::*;

    /// Stub (Windows: `CreateFileW` on `\\.\PhysicalDriveN`).
    pub fn open_physical_drive(_drive_index: u32, _write: bool) -> Result<()> {
        Err(KalabootError::NotSupported(
            "open_physical_drive: Windows-only (CreateFileW \\\\.\\PhysicalDriveN)".into(),
        ))
    }
    /// Stub (Windows: `FSCTL_DISMOUNT_VOLUME`).
    pub fn unmount_volume() -> Result<()> {
        Err(KalabootError::NotSupported(
            "unmount_volume: Windows-only (FSCTL_DISMOUNT_VOLUME)".into(),
        ))
    }
    /// Stub (Windows: `SetVolumeMountPointW` / `DefineDosDeviceW`).
    pub fn mount_volume(_drive_letter: char, _volume_name: &str) -> Result<()> {
        Err(KalabootError::NotSupported(
            "mount_volume: Windows-only (SetVolumeMountPointW)".into(),
        ))
    }
    /// Stub (Windows: `DeleteVolumeMountPointW`).
    pub fn delete_volume_mount_point(_drive_letter: char) -> Result<()> {
        Err(KalabootError::NotSupported(
            "delete_volume_mount_point: Windows-only (DeleteVolumeMountPointW)".into(),
        ))
    }
    /// Stub (Windows: `DefineDosDeviceW`).
    pub fn remove_dos_device(_drive_letter: char) -> Result<()> {
        Err(KalabootError::NotSupported(
            "remove_dos_device: Windows-only (DefineDosDeviceW)".into(),
        ))
    }
    /// Stub (Windows: `FlushFileBuffers`).
    pub fn flush_drive(_drive_letter: char) -> Result<()> {
        Err(KalabootError::NotSupported(
            "flush_drive: Windows-only (FlushFileBuffers)".into(),
        ))
    }
    /// Stub (Windows: `GetLogicalDriveStringsW`).
    pub fn list_drive_letters() -> Result<Vec<char>> {
        Err(KalabootError::NotSupported(
            "list_drive_letters: Windows-only (GetLogicalDriveStringsW)".into(),
        ))
    }
    /// Stub (Windows: `GetLogicalDriveStringsW`).
    pub fn get_unused_drive_letter() -> Result<Option<char>> {
        Err(KalabootError::NotSupported(
            "get_unused_drive_letter: Windows-only (GetLogicalDriveStringsW)".into(),
        ))
    }
    /// Stub (Windows: `GetLogicalDriveStringsW`).
    pub fn is_drive_letter_in_use(_drive_letter: char) -> Result<bool> {
        Err(KalabootError::NotSupported(
            "is_drive_letter_in_use: Windows-only (GetLogicalDriveStringsW)".into(),
        ))
    }
    /// Stub (Windows: `IOCTL_STORAGE_GET_DEVICE_NUMBER`).
    pub fn get_drive_letters(_drive_index: u32) -> Result<Vec<char>> {
        Err(KalabootError::NotSupported(
            "get_drive_letters: Windows-only (IOCTL_STORAGE_GET_DEVICE_NUMBER)".into(),
        ))
    }
    /// Stub (Windows: `DefineDosDeviceW` + `DeleteVolumeMountPointW`).
    pub fn remove_drive_letters(_drive_index: u32, _return_last: bool) -> Result<Option<char>> {
        Err(KalabootError::NotSupported(
            "remove_drive_letters: Windows-only (DefineDosDeviceW)".into(),
        ))
    }
    /// Stub (Windows: `IOCTL_DISK_UPDATE_PROPERTIES`).
    pub fn refresh_drive_layout() -> Result<()> {
        Err(KalabootError::NotSupported(
            "refresh_drive_layout: Windows-only (IOCTL_DISK_UPDATE_PROPERTIES)".into(),
        ))
    }
    /// Stub (Windows: `IOCTL_DISK_GET_DRIVE_LAYOUT_EX`).
    pub fn get_drive_layout_raw() -> Result<Vec<u8>> {
        Err(KalabootError::NotSupported(
            "get_drive_layout_raw: Windows-only (IOCTL_DISK_GET_DRIVE_LAYOUT_EX)".into(),
        ))
    }
    /// Stub (Windows: `IOCTL_DISK_SET_DRIVE_LAYOUT_EX`).
    pub fn set_drive_layout(_layout_bytes: &[u8]) -> Result<()> {
        Err(KalabootError::NotSupported(
            "set_drive_layout: Windows-only (IOCTL_DISK_SET_DRIVE_LAYOUT_EX)".into(),
        ))
    }
}

/// Delete a partition (Rufus `DeletePartition`).
///
/// Real VDS implementation in [`crate::vds::delete_partition`]:
/// `IVdsAdvancedDisk::QueryPartitions` finds the partition at
/// `partition_offset`, then `IVdsAdvancedDisk::DeletePartition` (with
/// a forced VDS rescan + retry when Windows has "lost" the disk).
/// `partition_offset == 0` deletes every partition on the disk.
/// On non-Windows targets VDS does not exist, so this returns
/// [`KalabootError::NotSupported`]; the Windows code path is verified
/// with `cargo check --target x86_64-pc-windows-gnu`.
pub fn delete_partition(drive_index: u32, partition_offset: u64) -> Result<()> {
    crate::vds::delete_partition(drive_index, partition_offset)
}

/// Initialise a disk (Rufus `InitializeDisk`): on Windows this opens
/// `\\.\PhysicalDriveN` and issues `IOCTL_DISK_CREATE_DISK` with a
/// `CREATE_DISK` of style `PARTITION_STYLE_RAW` (deleting the drive
/// layout), then `IOCTL_DISK_UPDATE_PROPERTIES` to refresh it.
/// The portable part — planning a fresh layout — is [`plan_partitions`].
/// On non-Windows targets this returns
/// [`KalabootError::NotSupported`]; the Windows code path is verified
/// with `cargo check --target x86_64-pc-windows-gnu`.
pub fn initialize_disk(drive_index: u32) -> Result<()> {
    #[cfg(windows)]
    {
        win::initialize_disk(drive_index)
    }
    #[cfg(not(windows))]
    {
        let _ = drive_index;
        Err(KalabootError::NotSupported(
            "initialize_disk: Windows-only (IOCTL_DISK_CREATE_DISK)".into(),
        ))
    }
}

/// Refresh the drive layout through VDS (Rufus `RefreshLayout`):
/// `IVdsService::CleanupObsoleteMountPoints`, `Refresh`,
/// `Reenumerate`. See [`crate::vds::refresh_layout`].
pub fn refresh_layout_vds() -> Result<()> {
    crate::vds::refresh_layout()
}

/// Force a VDS rescan (Rufus `VdsRescan`). See
/// [`crate::vds::vds_rescan`].
pub fn vds_rescan(rescan_type: u32, sleep_ms: u64) -> Result<()> {
    crate::vds::vds_rescan(rescan_type, sleep_ms)
}

/// Mount the ESP of a disk through VDS at `mount_point` (e.g. `S:\`)
/// — Rufus `ToggleEsp` mount side, via `GetLogicalName` +
/// `IVdsVolumeMF::AddAccessPath`. See [`crate::vds::mount_esp_vds`].
pub fn mount_esp(drive_index: u32, partition_offset: u64, mount_point: &str) -> Result<()> {
    crate::vds::mount_esp_vds(drive_index, partition_offset, mount_point)
}

/// Unmount the ESP of a disk through VDS — Rufus `ToggleEsp` unmount
/// side. See [`crate::vds::unmount_esp_vds`].
pub fn unmount_esp(drive_index: u32, partition_offset: u64, mount_point: &str) -> Result<()> {
    crate::vds::unmount_esp_vds(drive_index, partition_offset, mount_point)
}

/// Check whether VDS is available (Rufus `IsVdsAvailable`). See
/// [`crate::vds::is_vds_available`].
pub fn is_vds_available() -> bool {
    crate::vds::is_vds_available()
}

/// Check whether a drive letter is in use, without any OS call:
/// scans a `GetLogicalDriveStrings`-style list (`"C:\\\0D:\\\0..."`)
/// the caller obtained. Pure helper for the Windows implementation
/// and for tests (Rufus `IsDriveLetterInUse` logic).
pub fn is_letter_in_list(drive_letter: char, drive_strings: &str) -> bool {
    let want = drive_letter.to_ascii_uppercase();
    drive_strings
        .split('\0')
        .filter_map(|s| s.chars().next())
        .any(|c| c.to_ascii_uppercase() == want)
}

/// First unused drive letter in a `GetLogicalDriveStrings`-style list
/// (Rufus `GetUnusedDriveLetter` logic, pure form). Returns `None`
/// when `C:`–`Z:` are all taken.
pub fn first_unused_letter(drive_strings: &str) -> Option<char> {
    ('C'..='Z').find(|&l| !is_letter_in_list(l, drive_strings))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(style: PartitionStyle) -> PartitionLayoutInput {
        PartitionLayoutInput {
            style,
            disk_size: 8 * 1024 * 1024 * 1024,
            sector_size: 512,
            sectors_per_track: 63,
            cluster_size: 4096,
            old_bios_fixes: false,
            write_as_esp: false,
            extra: ExtraPartitions::default(),
            persistence_size: 0,
            uefi_ntfs_size: 0,
        }
    }

    #[test]
    fn gpt_plan_single_main_partition() {
        let parts = plan_partitions(input(PartitionStyle::Gpt)).unwrap();
        assert_eq!(parts.len(), 1);
        assert_eq!(parts[0].offset, 1024 * 1024);
        assert!(parts[0].size > 0);
        assert_eq!(parts[0].gpt_type_guid, PARTITION_MICROSOFT_DATA_GUID);
        // Main partition ends before the GPT backup area.
        assert!(parts[0].offset + parts[0].size <= 8 * 1024 * 1024 * 1024 - 33 * 512);
    }

    #[test]
    fn gpt_plan_with_esp_and_msr() {
        let mut i = input(PartitionStyle::Gpt);
        i.extra.esp = true;
        i.extra.msr = true;
        let parts = plan_partitions(i).unwrap();
        assert_eq!(parts.len(), 3);
        assert_eq!(parts[0].name, "EFI System Partition");
        assert_eq!(parts[0].size, DEFAULT_ESP_SIZE);
        assert_eq!(parts[1].name, "Microsoft Reserved Partition");
        assert_eq!(parts[1].size, DEFAULT_MSR_SIZE);
        assert_eq!(parts[2].name, "Main Data Partition");
        assert!(parts[1].offset >= parts[0].offset + parts[0].size);
        assert!(parts[2].offset >= parts[1].offset + parts[1].size);
    }

    #[test]
    fn gpt_plan_with_uefi_ntfs_trailing() {
        let mut i = input(PartitionStyle::Gpt);
        i.extra.uefi_ntfs = true;
        i.uefi_ntfs_size = 1024 * 1024;
        let parts = plan_partitions(i).unwrap();
        assert_eq!(parts.len(), 2);
        assert_eq!(parts[1].name, "UEFI:NTFS");
        assert!(parts[1].offset > parts[0].offset + parts[0].size);
    }

    #[test]
    fn mbr_plan_old_bios_offset() {
        let mut i = input(PartitionStyle::Mbr);
        i.old_bios_fixes = true;
        let parts = plan_partitions(i).unwrap();
        // CEILING_ALIGN(63*512, 4096) * 2 = 32768 * 2
        assert_eq!(parts[0].offset, 65_536);
    }

    #[test]
    fn sfd_plan_is_empty() {
        assert!(plan_partitions(input(PartitionStyle::Sfd))
            .unwrap()
            .is_empty());
    }

    #[test]
    fn plan_rejects_tiny_disk() {
        let mut i = input(PartitionStyle::Gpt);
        i.disk_size = 512 * 1024;
        assert!(plan_partitions(i).is_err());
    }

    #[test]
    fn clear_regions_head_and_tail() {
        let regions = clear_mbr_gpt_regions(8 * 1024 * 1024 * 1024, 512);
        assert_eq!(regions[0], (0, 16_384 * 512));
        assert_eq!(regions[1].0 + regions[1].1, 8 * 1024 * 1024 * 1024);
        assert_eq!(regions[1].1, 2048 * 512);
    }

    #[test]
    fn clear_partition_region_writes_zeros() {
        let dir = std::env::temp_dir();
        let path = dir.join(format!(
            "kalaboot-drive-ext-test-{}.bin",
            std::process::id()
        ));
        let mut f = std::fs::File::create(&path).unwrap();
        f.set_len(1 << 20).unwrap();
        clear_partition_region(&mut f, 4096, 8192).unwrap();
        drop(f);
        let data = std::fs::read(&path).unwrap();
        assert!(data[4096..12288].iter().all(|&b| b == 0));
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn mbr_type_names() {
        assert_eq!(mbr_partition_type_name(0x0b), "FAT32");
        assert_eq!(mbr_partition_type_name(0x0c), "FAT32 LBA");
        assert_eq!(mbr_partition_type_name(0x07), "NTFS/exFAT/UDF");
        assert_eq!(mbr_partition_type_name(0xef), "EFI System Partition");
        assert_eq!(mbr_partition_type_name(0xee), "GPT Protective MBR");
        assert_eq!(mbr_partition_type_name(0x83), "GNU/Linux");
        assert_eq!(mbr_partition_type_name(0x42), "SFS");
    }

    #[test]
    fn gpt_type_names() {
        assert_eq!(
            gpt_partition_type_name(&PARTITION_GENERIC_ESP_GUID),
            "EFI System Partition"
        );
        assert_eq!(
            gpt_partition_type_name(&PARTITION_MICROSOFT_DATA_GUID),
            "Microsoft Basic Data"
        );
        assert_eq!(gpt_partition_type_name(&[0u8; 16]), "Unknown");
    }

    fn fat32_boot_sector() -> [u8; 512] {
        let mut s = [0u8; 512];
        s[0x0b] = 0x00;
        s[0x0c] = 0x02; // 512 bytes/sector
        s[0x0d] = 8; // sectors/cluster
        s[0x52..0x5a].copy_from_slice(b"FAT32   ");
        s[510] = 0x55;
        s[511] = 0xaa;
        s
    }

    #[test]
    fn fs_name_detection() {
        assert_eq!(
            fs_name_from_boot_sector(&fat32_boot_sector()),
            Some("FAT32")
        );
        let mut ntfs = [0u8; 512];
        ntfs[0x03..0x0b].copy_from_slice(b"NTFS    ");
        ntfs[510] = 0x55;
        ntfs[511] = 0xaa;
        assert_eq!(fs_name_from_boot_sector(&ntfs), Some("NTFS"));
        let mut exfat = [0u8; 512];
        exfat[0x03..0x0b].copy_from_slice(b"EXFAT   ");
        exfat[510] = 0x55;
        exfat[511] = 0xaa;
        assert_eq!(fs_name_from_boot_sector(&exfat), Some("exFAT"));
        assert_eq!(fs_name_from_boot_sector(&[0u8; 512]), None);
    }

    #[test]
    fn analyze_mbr_and_pbr() {
        let mut mbr = [0u8; 512];
        mbr[510] = 0x55;
        mbr[511] = 0xaa;
        mbr[0x1be] = 0x80;
        mbr[0x1be + 4] = 0x0c;
        mbr[0x1be + 8] = 0x00;
        mbr[0x1be + 9] = 0x08;
        mbr[0x1b8..0x1bc].copy_from_slice(&0x1234_5678u32.to_le_bytes());
        let a = analyze_mbr(&mbr).unwrap();
        assert!(a.has_signature);
        assert_eq!(a.partition_types[0], 0x0c);
        assert!(a.bootable[0]);
        assert_eq!(a.disk_signature, 0x1234_5678);
        assert!(!a.is_protective_gpt);

        let pbr = analyze_pbr(&fat32_boot_sector()).unwrap();
        assert_eq!(pbr.fs_name, Some("FAT32"));
        assert!(pbr.has_signature);
        assert_eq!(pbr.bytes_per_sector, 512);
        assert_eq!(pbr.sectors_per_cluster, 8);
    }

    #[test]
    fn esp_offset_gpt_and_mbr() {
        let mut raw = vec![0u8; 256];
        // Entry 0: ESP at LBA 2048; entry 1: basic data at LBA 4096.
        raw[0..16].copy_from_slice(&PARTITION_GENERIC_ESP_GUID);
        raw[32..40].copy_from_slice(&2048u64.to_le_bytes());
        raw[128..144].copy_from_slice(&PARTITION_MICROSOFT_DATA_GUID);
        raw[160..168].copy_from_slice(&4096u64.to_le_bytes());
        let entries = parse_gpt_entries(&raw, 128, 2);
        assert_eq!(entries.len(), 2);
        assert_eq!(find_esp_offset_gpt(&entries, 512), Some(2048 * 512));

        let mut mbr = [0u8; 512];
        mbr[510] = 0x55;
        mbr[511] = 0xaa;
        mbr[0x1be + 4] = 0xef;
        mbr[0x1be + 8..0x1be + 12].copy_from_slice(&2048u32.to_le_bytes());
        assert_eq!(find_esp_offset_mbr(&mbr, 512).unwrap(), Some(2048 * 512));
    }

    #[test]
    fn toggle_esp_gpt_roundtrip() {
        let mut entries = vec![GptEntry {
            type_guid: PARTITION_GENERIC_ESP_GUID,
            unique_guid: [1u8; 16],
            first_lba: 2048,
            last_lba: 4096,
            attributes: 0,
            name: "ESP".to_string(),
        }];
        assert!(toggle_esp_in_gpt_entries(&mut entries, false));
        assert_eq!(entries[0].type_guid, PARTITION_MICROSOFT_DATA_GUID);
        assert!(toggle_esp_in_gpt_entries(&mut entries, true));
        assert_eq!(entries[0].type_guid, PARTITION_GENERIC_ESP_GUID);
        assert!(!toggle_esp_in_gpt_entries(&mut entries, true));
    }

    #[test]
    fn toggle_esp_mbr_roundtrip() {
        let mut mbr = [0u8; 512];
        mbr[0x1be + 4] = 0xef;
        let bs = fat32_boot_sector();
        assert!(toggle_esp_in_mbr(&mut mbr, &bs, false).unwrap());
        assert_eq!(mbr[0x1be + 4], 0x0c); // FAT32 LBA from the FAT32 magic
        assert!(toggle_esp_in_mbr(&mut mbr, &bs, true).unwrap());
        assert_eq!(mbr[0x1be + 4], 0xef);
    }

    #[test]
    fn fat_mbr_type_detection() {
        assert_eq!(fat_mbr_type_for_boot_sector(&fat32_boot_sector()), 0x0c);
        let mut fat16 = [0u8; 512];
        fat16[0x36..0x3e].copy_from_slice(b"FAT16   ");
        assert_eq!(fat_mbr_type_for_boot_sector(&fat16), 0x0e);
        assert_eq!(fat_mbr_type_for_boot_sector(&[0u8; 512]), 0x0b);
    }

    #[test]
    fn mbr_partition_guid_matches_rufus() {
        let g = mbr_partition_guid(0x1234_5678, 1_048_576);
        assert_eq!(&g[0..4], &0x1234_5678u32.to_le_bytes());
        assert_eq!(&g[8..16], &1_048_576u64.to_le_bytes());
    }

    #[test]
    fn drive_letter_helpers_pure() {
        let list = "C:\\\0D:\\\0E:\\\0";
        assert!(is_letter_in_list('c', list));
        assert!(!is_letter_in_list('Z', list));
        assert_eq!(first_unused_letter(list), Some('F'));
        assert_eq!(first_unused_letter(""), Some('C'));
    }

    /// On non-Windows targets VDS / the disk ioctls do not exist, so
    /// the VDS-backed operations report NotSupported (platform gate —
    /// the real code is the `#[cfg(windows)]` path, verified by the
    /// x86_64-pc-windows-gnu target check).
    #[cfg(not(windows))]
    #[test]
    fn vds_operations_are_platform_gated_off_windows() {
        assert!(!is_vds_available());
        assert!(matches!(
            delete_partition(1, 0),
            Err(KalabootError::NotSupported(_))
        ));
        assert!(matches!(
            initialize_disk(1),
            Err(KalabootError::NotSupported(_))
        ));
        assert!(matches!(
            refresh_layout_vds(),
            Err(KalabootError::NotSupported(_))
        ));
        assert!(matches!(
            mount_esp(1, 0, "S:\\"),
            Err(KalabootError::NotSupported(_))
        ));
    }

    /// On real Windows these calls reach the genuine VDS service /
    /// disk ioctls. They must fail cleanly (no panic) for a
    /// nonexistent drive index — success would mean a real disk was
    /// touched, which this test never arranges.
    #[cfg(windows)]
    #[test]
    fn vds_operations_fail_cleanly_for_missing_drive() {
        // Drive 250 does not exist on any real machine.
        let _ = delete_partition(250, 0);
        let _ = initialize_disk(250);
        let _ = refresh_layout_vds();
    }

    #[cfg(not(windows))]
    #[test]
    fn windows_helpers_are_stubs_off_windows() {
        assert!(win::mount_volume('S', "\\\\?\\Volume{abc}").is_err());
        assert!(win::flush_drive('C').is_err());
        assert!(win::get_unused_drive_letter().is_err());
    }
}
