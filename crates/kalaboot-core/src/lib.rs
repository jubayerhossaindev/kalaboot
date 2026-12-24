//! KalaBoot core — disk detection, ISO parsing, hashing, DD write,
//! verify-after-write, ISO (file-copy) mode, and format (GPT/MBR/FAT32).
//!
//! Platform notes:
//! - Windows: disk enumeration uses the Win32 API (`\\.\PhysicalDriveN`,
//!   `IOCTL_STORAGE_QUERY_PROPERTY`, `IOCTL_DISK_GET_DRIVE_GEOMETRY_EX`).
//! - Linux/macOS: disk enumeration reads `/sys/block` (with a
//!   `/proc/partitions` fallback) and never reports the system/root disk
//!   as a safe target.
//!
//! Safety rule (FR-03 / FR-06, risk R7): [`is_safe_target`] is the single
//! gate for every write path. [`write_dd`] and [`write_iso_mode`] refuse
//! any disk for which it returns `false`, and the CLI additionally
//! requires `--yes`. Callers must also run the elevation pre-check
//! ([`require_elevation_for_disk`]) before any real-disk write.

pub mod audit;
pub mod badblocks;
pub mod bootsectors;
pub mod clone;
pub mod cregex;
pub mod dev_ext;
pub mod diagnostics;
pub mod disk;
pub mod dos;
pub mod drive_ext;
pub mod elevation;
pub mod error;
pub mod feature_flags;
pub mod format;
pub mod format_ext;
pub mod hash;
pub mod icon;
pub mod iso;
pub mod iso_ext;
pub mod iso_mode;
pub mod locfile;
pub mod log;
pub mod mbr;
pub mod net;
pub mod ntfs;
pub mod payload;
pub mod pe_parser;
pub mod pki;
pub mod process;
pub mod secureboot;
pub mod settings;
pub mod smart;
pub mod speed;
pub mod stdfn_ext;
pub mod syslinux;
pub mod vds;
pub mod vhd;
pub mod wim;
pub mod write;
pub mod wue;
pub mod xml;
pub mod zip;

pub use audit::{append_event, basename_only, AuditEvent, AuditKind};
pub use badblocks::{check_bad_blocks, BadBlockReport};
pub use disk::{is_safe_target, list_disks, Disk};
pub use elevation::{is_elevated, require_elevation, require_elevation_for_disk};
pub use error::KalabootError;
pub use feature_flags::{find_flag, FeatureFlag, FlagSet, ALL_FLAGS};
pub use format::{
    format_fat32, format_fat32_at, ntfs_strategy, uefi_ntfs_limits, write_gpt,
    write_gpt_partitions, write_mbr, write_uefi_ntfs_split, Fat32Geometry, Fat32Writer,
    GptPartitionKind, GptPartitionSpec, UefiNtfsSplit, GPT_BACKUP_SECTORS, GPT_FIRST_USABLE_LBA,
};
pub use hash::{checksums_file, md5_file, sha1_file, sha256_file, sha512_file, ChecksumSet};
pub use iso::{analyse_iso, list_iso_files, IsoFileEntry, IsoInfo};
pub use iso_mode::{write_iso_mode, IsoFileSystem, IsoModeOptions, WriteMode};
pub use log::{format_log_line, log_header, save_log, LogLevel};
pub use mbr::{write_mbr_boot_code, write_mbr_boot_code_file, MbrKind};
pub use ntfs::format_ntfs_os;
pub use settings::{settings_path, Settings, ThemeMode};
pub use speed::{
    measure_read_speed, measure_write_speed, run_speed_test, SpeedResult, SpeedSample,
    SpeedTestConfig, SpeedVerdict,
};
pub use write::{verify_after_write, write_dd, Progress};
pub use wue::{build_autounattend_xml, wue_inject_files, WueOptions};
