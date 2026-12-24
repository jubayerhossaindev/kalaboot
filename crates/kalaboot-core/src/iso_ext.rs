//! ISO extras — 1:1 behaviour port of the gaps in Rufus `iso.c`:
//! `GetGrubVersion`, `GetGrubFs`, `GetEfiBootInfo`,
//! `HasEfiImgBootLoaders`, `DumpFatDir`, `OpticalDiscSaveImage` /
//! `OpticalDiscSaveImageThread`, `IsoSaveImageThread`, the UDF
//! extraction path (`udf_extract_files`, via libcdio in C), and
//! `set_iso_extension_mask`.
//!
//! The C code leans on libcdio (`iso9660`/`udf`) and the Windows
//! API for the actual extraction; this port re-implements the
//! on-disk formats directly so the same logic runs anywhere:
//! * UDF (ECMA-167): Anchor Volume Descriptor Pointer → Volume
//!   Descriptor Sequence (PVD/LVD/Partition Descriptor) → File Set
//!   Descriptor → File Entries / File Identifier Descriptors
//! * FAT12/16/32 inside an EFI system-partition image
//!   (`HasEfiImgBootLoaders` / `DumpFatDir`)
//! * GRUB version / filesystem detection by byte scanning
//! * optical-disc image saving as a plain sequential copy
//!   (`OpticalDiscSaveImageThread`) and the `oscdimg.exe` command
//!   line (`IsoSaveImageThread`)
//!
//! No real disks are touched: every function works on byte slices
//! or on `Read`/`Write` streams supplied by the caller. Pure `std`,
//! no dependencies. GPLv3.

use std::io::{Read, Seek, SeekFrom, Write};

// ---------------------------------------------------------------------------
// GRUB version / filesystems — `GetGrubVersion`, `GetGrubFs`
// ---------------------------------------------------------------------------

/// Scan `buf` for a GRUB version string — `GetGrubVersion`.
/// Returns the version (e.g. `"2.06"`) and whether the
/// `grub_debug_is_enabled` marker was seen. The scan is byte-exact
/// like the C code: it looks for the literal format strings
/// `"GRUB  version %s"` / `"GRUB version %s"` and copies the text
/// that follows them (the version is stored right after the format
/// string in GRUB's `core.img`).
pub fn grub_version_from_buffer(buf: &[u8]) -> (Option<String>, bool) {
    const PATTERNS: [&[u8]; 2] = [b"GRUB  version %s", b"GRUB version %s"];
    const DEBUG_MARKER: &[u8] = b"grub_debug_is_enabled";
    const MAX_STRING: usize = 32;
    let mut version: Option<String> = None;
    let mut has_gdie = false;
    if buf.len() > MAX_STRING {
        let mut i = 0usize;
        while i + MAX_STRING < buf.len() {
            for pat in PATTERNS {
                if i + pat.len() <= buf.len() && &buf[i..i + pat.len()] == pat {
                    // CentOS adds a '\n' after the format string.
                    let mut start = i + pat.len() + 1;
                    if buf.get(i + pat.len() + 1) == Some(&0) {
                        start += 1;
                    }
                    let end = buf[start..]
                        .iter()
                        .position(|&b| b == 0)
                        .map(|p| start + p)
                        .unwrap_or(buf.len());
                    let v = String::from_utf8_lossy(&buf[start..end]).into_owned();
                    if !v.is_empty() {
                        version = Some(v);
                    }
                }
            }
            if i + DEBUG_MARKER.len() <= buf.len()
                && &buf[i..i + DEBUG_MARKER.len()] == DEBUG_MARKER
            {
                has_gdie = true;
            }
            i += 1;
        }
    }
    (version, has_gdie)
}

/// Apply the GRUB version suffix rules — the tail of
/// `GetGrubVersion`: a bare `2.06` gets the (sanitized) ISO label
/// appended (to tell patched/unpatched 2.06 builds apart),
/// `-nonstandard` when the GRUB install is non-standard,
/// `-gdie` when `grub_debug_is_enabled` was seen, and the whole
/// thing is label-sanitized. A version starting with `'0'` is
/// dropped (the Kaspersky false-positive workaround in the C code).
pub fn grub_version_labelled(
    version: &str,
    label: &str,
    nonstandard: bool,
    has_gdie: bool,
) -> Option<String> {
    if version.is_empty() || version.starts_with('0') {
        return None;
    }
    let mut v = version.to_string();
    if version == "2.06" {
        if nonstandard {
            v.push_str("-nonstandard");
        }
        if has_gdie {
            v.push_str("-gdie");
        }
        v.push('-');
        v.push_str(label);
    } else {
        if nonstandard {
            v.push_str("-nonstandard");
        }
        if has_gdie {
            v.push_str("-gdie");
        }
    }
    sanitize_label(&v)
}

/// Scan `buf` for GRUB filesystem helpers — `GetGrubFs`. Looks for
/// `"fshelp\0<name>"` sequences with a name shorter than 12 chars.
pub fn grub_filesystems_from_buffer(buf: &[u8]) -> Vec<String> {
    const MARKER: &[u8] = b"fshelp";
    const MAX_STRING: usize = 32;
    let mut out: Vec<String> = Vec::new();
    if buf.len() > MAX_STRING {
        let mut i = 0usize;
        while i + MAX_STRING < buf.len() {
            if i + MARKER.len() < buf.len()
                && &buf[i..i + MARKER.len()] == MARKER
                && buf[i + MARKER.len()] == 0
            {
                let start = i + MARKER.len() + 1;
                if buf.get(start) != Some(&0) {
                    let end = buf[start..]
                        .iter()
                        .position(|&b| b == 0)
                        .map(|p| start + p)
                        .unwrap_or(buf.len());
                    let name = String::from_utf8_lossy(&buf[start..end]).into_owned();
                    if name.len() < 12 && !out.contains(&name) {
                        out.push(name);
                    }
                }
            }
            i += 1;
        }
    }
    out
}

// ---------------------------------------------------------------------------
// EFI boot info — `GetEfiBootInfo`
// ---------------------------------------------------------------------------

/// Kind of EFI bootloader detected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EfiBootKind {
    /// UEFI Shim (`"UEFI SHIM\n$Version: "`).
    Shim,
    /// systemd-boot (`"#### LoaderInfo: systemd-boot "`).
    SystemdBoot,
}

/// Scan `buf` for EFI bootloader version strings —
/// `GetEfiBootInfo`. Returns the first match in buffer order.
pub fn efi_boot_info_from_buffer(buf: &[u8]) -> Option<(EfiBootKind, String)> {
    const PATTERNS: [(EfiBootKind, &[u8]); 2] = [
        (EfiBootKind::Shim, b"UEFI SHIM\n$Version: "),
        (EfiBootKind::SystemdBoot, b"#### LoaderInfo: systemd-boot "),
    ];
    const MAX_STRING: usize = 64;
    if buf.len() <= MAX_STRING {
        return None;
    }
    let mut i = 0usize;
    while i + MAX_STRING < buf.len() {
        for (kind, pat) in PATTERNS {
            if i + pat.len() <= buf.len() && &buf[i..i + pat.len()] == pat {
                let start = i + pat.len();
                let mut end = start;
                while end < buf.len() - 1
                    && end - start < 32
                    && buf[end] != 0
                    && !buf[end].is_ascii_whitespace()
                {
                    end += 1;
                }
                let version = String::from_utf8_lossy(&buf[start..end]).into_owned();
                return Some((kind, version));
            }
        }
        i += 1;
    }
    None
}

// ---------------------------------------------------------------------------
// sanitize_label — `sanitize_label` (parser.c)
// ---------------------------------------------------------------------------

/// Sanitize a label / version for bootloader lookup (same rules as
/// `pe_parser::sanitize_label`). Returns `None` when the result is
/// 1 char or less.
pub fn sanitize_label(label: &str) -> Option<String> {
    const REMOVE: &[&str] = &[
        "-i386",
        "-i686",
        "-amd64",
        "-x86-64",
        ".x86-64",
        "-x64",
        "-armhf",
        "-arm64",
        "-aarch64",
        "-32-bit",
        "-64-bit",
        "-32bit",
        "-64bit",
        "-intel",
        "-cd",
        "-dvd",
        "-standard",
        "-live",
        "-install",
        "-server",
        "-net",
        "-desktop",
        "-lts",
        "-studio",
        "-baseos",
        "-kde",
        "-xfce",
        "-lxde",
        "-gnome",
        "-mate",
        "-unstable",
        "-debug",
        "-release",
        "-final",
        "-stream",
        "-cinnamon",
        "-cinn",
        "-leap",
        "-tumbleweed",
        "-budgie",
        "-ws",
        "-iot",
        "-ostree",
        ".iso",
    ];
    let mut s: String = label
        .chars()
        .map(|c| {
            let c = c.to_ascii_lowercase();
            if c.is_ascii_alphanumeric() || c == '.' {
                c
            } else {
                '-'
            }
        })
        .collect();
    while s.starts_with('-') {
        s.remove(0);
    }
    if s.len() <= 1 {
        return None;
    }
    while s.ends_with('-') {
        s.pop();
    }
    if s.len() <= 1 {
        return None;
    }
    let mut dedup = String::with_capacity(s.len());
    for c in s.chars() {
        if !(c == '-' && dedup.ends_with('-')) {
            dedup.push(c);
        }
    }
    s = dedup;
    for r in REMOVE {
        if let Some(pos) = s.find(r) {
            s.replace_range(pos..pos + r.len(), "");
        }
    }
    Some(s)
}

// ---------------------------------------------------------------------------
// ISO extension mask — `set_iso_extension_mask`
// ---------------------------------------------------------------------------

/// ISO extension flags (libcdio `ISO_EXTENSION_*`).
pub const ISO_EXTENSION_ROCK_RIDGE: u32 = 0x01;
/// Joliet extension flag (libcdio `ISO_EXTENSION_JOLIET`).
pub const ISO_EXTENSION_JOLIET: u32 = 0x02;
/// Both ISO extensions (Rock Ridge and Joliet).
pub const ISO_EXTENSION_ALL: u32 = ISO_EXTENSION_ROCK_RIDGE | ISO_EXTENSION_JOLIET;

/// Compute the extension mask — `set_iso_extension_mask`.
/// Joliet is disabled during scanning when Rock Ridge is enabled
/// (and during extraction when long Rock Ridge names or symlinks
/// were found), because Joliet is incompatible with those.
pub fn iso_extension_mask(
    enable_rockridge: bool,
    enable_joliet: bool,
    scan_only: bool,
    has_long_filename: bool,
    has_rockridge_symlinks: bool,
) -> u32 {
    let mut mask = ISO_EXTENSION_ALL;
    if !enable_rockridge {
        mask &= !ISO_EXTENSION_ROCK_RIDGE;
    } else if scan_only || has_long_filename || has_rockridge_symlinks {
        // Joliet is disabled during scanning when Rock Ridge is
        // enabled, and during extraction when long Rock Ridge names
        // or symlinks were found — Joliet is incompatible with those.
        mask &= !ISO_EXTENSION_JOLIET;
    }
    if !enable_joliet {
        mask &= !ISO_EXTENSION_JOLIET;
    }
    mask
}

// ---------------------------------------------------------------------------
// UDF — `udf_extract_files` (ECMA-167)
// ---------------------------------------------------------------------------

fn le_u16(b: &[u8]) -> u16 {
    u16::from_le_bytes([b[0], b[1]])
}
fn le_u32(b: &[u8]) -> u32 {
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}
fn le_u64(b: &[u8]) -> u64 {
    u64::from_le_bytes([b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7]])
}

/// Information about a UDF image.
#[derive(Debug, Clone)]
pub struct UdfInfo {
    /// Volume identifier from the Primary Volume Descriptor.
    pub volume_id: String,
    /// Logical volume identifier from the Logical Volume Descriptor.
    pub logical_volume_id: String,
    /// Logical block size (usually 2048).
    pub block_size: u32,
    /// NSR version string found (`"NSR02"` / `"NSR03"`).
    pub nsr_version: Option<String>,
}

/// One file or directory inside a UDF image.
#[derive(Debug, Clone)]
pub struct UdfFileEntry {
    /// Path inside the image, `/`-separated.
    pub path: String,
    /// File length in bytes (0 for directories).
    pub size: u64,
    /// `true` for directories.
    pub is_dir: bool,
    /// Logical block of the file entry (for `udf_read_file`).
    pub extent_block: u32,
}

struct UdfLayout {
    block_size: usize,
    partition_start: u32,
    root_block: u32,
}

/// Read the descriptor tag id at `off` (first u16), or `None`.
fn udf_tag_id(image: &[u8], off: usize) -> Option<u16> {
    if off + 2 > image.len() {
        return None;
    }
    Some(le_u16(&image[off..off + 2]))
}

/// Decode a UDF dstring (first byte = length, rest = characters).
fn dstring(field: &[u8]) -> String {
    if field.is_empty() {
        return String::new();
    }
    let n = field[0] as usize;
    let end = (1 + n).min(field.len());
    String::from_utf8_lossy(&field[1..end])
        .trim_end_matches('\0')
        .to_string()
}

/// Detect a UDF image and read its volume descriptors —
/// the `udf_open` side of `ExtractISO` / `udf_extract_files`.
pub fn detect_udf(image: &[u8]) -> Option<UdfInfo> {
    // NSR descriptor at sector 17 (and BEA01 at 16).
    let mut nsr_version = None;
    for sector in 16..=18 {
        let off = sector * 2048;
        if off + 5 <= image.len() {
            let id = &image[off + 1..off + 6];
            if id == b"NSR02" || id == b"NSR03" {
                nsr_version = Some(String::from_utf8_lossy(id).into_owned());
            }
        }
    }
    let layout = udf_layout(image)?;
    let (volume_id, logical_volume_id) = udf_volume_ids(image, &layout);
    Some(UdfInfo {
        volume_id,
        logical_volume_id,
        block_size: layout.block_size as u32,
        nsr_version,
    })
}

fn udf_layout(image: &[u8]) -> Option<UdfLayout> {
    // Anchor Volume Descriptor Pointer at sector 256.
    let avdp = 256 * 2048;
    if avdp + 32 > image.len() || udf_tag_id(image, avdp)? != 2 {
        return None;
    }
    let vds_len = le_u32(&image[avdp + 16..avdp + 20]) as usize;
    let vds_loc = le_u32(&image[avdp + 20..avdp + 24]) as usize;
    let vds_start = vds_loc * 2048;
    let vds_end = vds_start + vds_len;
    if vds_end > image.len() {
        return None;
    }
    let mut block_size = 2048usize;
    let mut partition_start = 0u32;
    let mut fsd_extent: Option<(u32, u32)> = None; // (length, location)
    let mut off = vds_start;
    while off + 16 <= vds_end.min(image.len()) {
        match udf_tag_id(image, off)? {
            1 => {} // PVD
            5 => {
                // Partition Descriptor: starting location @76, length @80.
                partition_start = le_u32(&image[off + 76..off + 80]);
            }
            6 => {
                // Logical Volume Descriptor: block size @148,
                // contents use (FSD long_ad) @184.
                block_size = le_u32(&image[off + 148..off + 152]) as usize;
                if block_size == 0 || block_size > 1 << 20 {
                    return None;
                }
                let len = le_u32(&image[off + 184..off + 188]);
                let loc = le_u32(&image[off + 188..off + 192]);
                fsd_extent = Some((len, loc));
            }
            8 => break, // Terminating descriptor
            _ => {}
        }
        off += block_size.clamp(1, 2048);
        // Descriptors are one block each; step by the block size
        // once known, else 2048.
        if off > vds_end {
            break;
        }
    }
    let (fsd_len, fsd_loc) = fsd_extent?;
    let fsd_off = (partition_start as usize + fsd_loc as usize) * block_size;
    if fsd_off + 180 > image.len() || udf_tag_id(image, fsd_off)? != 8 {
        return None;
    }
    let _ = fsd_len;
    // File Set Descriptor: root directory ICB long_ad @164.
    let root_block = le_u32(&image[fsd_off + 168..fsd_off + 172]);
    Some(UdfLayout {
        block_size,
        partition_start,
        root_block,
    })
}

fn udf_volume_ids(image: &[u8], layout: &UdfLayout) -> (String, String) {
    let avdp = 256 * 2048;
    let vds_loc = le_u32(&image[avdp + 20..avdp + 24]) as usize;
    let vds_len = le_u32(&image[avdp + 16..avdp + 20]) as usize;
    let mut volume_id = String::new();
    let mut logical_volume_id = String::new();
    let mut off = vds_loc * 2048;
    let end = (vds_loc * 2048 + vds_len).min(image.len());
    while off + 16 <= end {
        match udf_tag_id(image, off) {
            Some(1) => {
                if off + 56 <= image.len() {
                    volume_id = dstring(&image[off + 24..off + 56]);
                }
            }
            Some(6) => {
                if off + 148 <= image.len() {
                    logical_volume_id = dstring(&image[off + 20..off + 148]);
                }
            }
            Some(8) => break,
            _ => {}
        }
        off += layout.block_size;
    }
    (volume_id, logical_volume_id)
}

/// One UDF extent: (block, length) in partition-relative blocks.
type UdfExtent = (u32, u32);

/// Decoded File Entry contents: (is_dir, file_length, extents).
type UdfFileEntryData = (bool, u64, Vec<UdfExtent>);

/// Read one File Entry (tag 261) at `block` and return
/// (is_dir, file_length, extents). Extents are (block, length)
/// pairs in partition-relative blocks.
fn udf_read_file_entry(image: &[u8], layout: &UdfLayout, block: u32) -> Option<UdfFileEntryData> {
    let off = (layout.partition_start as usize + block as usize) * layout.block_size;
    if off + 176 > image.len() || udf_tag_id(image, off)? != 261 {
        return None;
    }
    let file_type = image[off + 27];
    let is_dir = file_type == 4;
    let info_len = le_u64(&image[off + 56..off + 64]);
    let ea_len = le_u32(&image[off + 168..off + 172]) as usize;
    let ad_len = le_u32(&image[off + 172..off + 176]) as usize;
    let ad_start = off + 176 + ea_len;
    let ad_end = (ad_start + ad_len).min(image.len());
    let mut extents = Vec::new();
    let mut p = ad_start;
    while p + 8 <= ad_end {
        // short_ad: length (top 2 bits = type) + location.
        let raw_len = le_u32(&image[p..p + 4]);
        let ad_type = raw_len >> 30;
        let len = raw_len & 0x3FFF_FFFF;
        let loc = le_u32(&image[p + 4..p + 8]);
        if ad_type == 0 && len > 0 {
            extents.push((loc, len));
        }
        p += 8;
    }
    Some((is_dir, info_len, extents))
}

/// Read `len` bytes of file data from `extents`.
fn udf_read_extents(image: &[u8], layout: &UdfLayout, extents: &[(u32, u32)], len: u64) -> Vec<u8> {
    let mut out = Vec::with_capacity(len.min(64 * 1024 * 1024) as usize);
    let mut remaining = len;
    for &(block, elen) in extents {
        if remaining == 0 {
            break;
        }
        let take = (elen as u64).min(remaining) as usize;
        let off = (layout.partition_start as usize + block as usize) * layout.block_size;
        if off + take > image.len() {
            break;
        }
        out.extend_from_slice(&image[off..off + take]);
        remaining -= take as u64;
    }
    out
}

/// Decode a UDF file identifier (first byte = compression id:
/// 8 = 8-bit, 16 = UTF-16BE).
fn udf_file_name(raw: &[u8]) -> String {
    if raw.is_empty() {
        return String::new();
    }
    match raw[0] {
        16 => {
            let units: Vec<u16> = raw[1..]
                .as_chunks::<2>()
                .0
                .iter()
                .map(|c| u16::from_be_bytes([c[0], c[1]]))
                .collect();
            String::from_utf16_lossy(&units)
        }
        _ => String::from_utf8_lossy(&raw[1..]).into_owned(),
    }
}

/// List every file in a UDF image — the directory walk of
/// `udf_extract_files`. Bounded: at most 200 000 entries and
/// depth 8, like the ISO 9660 walk.
pub fn list_udf_files(image: &[u8]) -> Result<Vec<UdfFileEntry>, String> {
    let layout =
        udf_layout(image).ok_or_else(|| "not a UDF image (no anchor descriptor)".to_string())?;
    let mut out = Vec::new();
    udf_walk(
        image,
        &layout,
        layout.root_block,
        String::new(),
        0,
        &mut out,
    )?;
    Ok(out)
}

fn udf_walk(
    image: &[u8],
    layout: &UdfLayout,
    dir_block: u32,
    prefix: String,
    depth: usize,
    out: &mut Vec<UdfFileEntry>,
) -> Result<(), String> {
    if depth > 8 || out.len() > 200_000 {
        return Ok(());
    }
    let Some((_, _, extents)) = udf_read_file_entry(image, layout, dir_block) else {
        return Ok(());
    };
    let dir_data = udf_read_extents(image, layout, &extents, u64::MAX);
    let mut p = 0usize;
    while p + 38 <= dir_data.len() {
        if udf_tag_id(&dir_data, p) != Some(257) {
            break;
        }
        let characteristics = dir_data[p + 18];
        let name_len = dir_data[p + 19] as usize;
        let icb_len = le_u32(&dir_data[p + 20..p + 24]);
        let icb_loc = le_u32(&dir_data[p + 24..p + 28]);
        let iu_len = le_u16(&dir_data[p + 36..p + 38]) as usize;
        let name_start = p + 38 + iu_len;
        if name_start + name_len > dir_data.len() {
            break;
        }
        let name = udf_file_name(&dir_data[name_start..name_start + name_len]);
        // Advance to the next descriptor (4-byte aligned).
        let total = 38 + iu_len + name_len;
        p += (total + 3) & !3;
        if name.is_empty() {
            continue;
        }
        let _ = icb_len;
        let Some((is_dir, size, _)) = udf_read_file_entry(image, layout, icb_loc) else {
            continue;
        };
        let _ = characteristics;
        let path = if prefix.is_empty() {
            name.clone()
        } else {
            format!("{prefix}/{name}")
        };
        if is_dir {
            out.push(UdfFileEntry {
                path: path.clone(),
                size: 0,
                is_dir: true,
                extent_block: icb_loc,
            });
            udf_walk(image, layout, icb_loc, path, depth + 1, out)?;
        } else {
            out.push(UdfFileEntry {
                path,
                size,
                is_dir: false,
                extent_block: icb_loc,
            });
        }
    }
    Ok(())
}

/// Read one UDF file's data — the read loop of
/// `udf_extract_files` (without the file creation).
pub fn udf_read_file(image: &[u8], entry: &UdfFileEntry) -> Option<Vec<u8>> {
    let layout = udf_layout(image)?;
    let (_, size, extents) = udf_read_file_entry(image, &layout, entry.extent_block)?;
    Some(udf_read_extents(image, &layout, &extents, size))
}

// ---------------------------------------------------------------------------
// FAT inside an EFI image — `HasEfiImgBootLoaders`, `DumpFatDir`
// ---------------------------------------------------------------------------

/// EFI architecture names (`efi_archname`, `iso.c`).
pub const EFI_ARCH_NAMES: [&str; 9] = [
    "",
    "ia32",
    "x64",
    "arm",
    "aa64",
    "ia64",
    "riscv64",
    "loongarch64",
    "ebc",
];

fn is_fat_type(t: u8) -> bool {
    matches!(t, 0x01 | 0x04 | 0x06 | 0x0B | 0x0C | 0x0E | 0x1C)
}

struct FatFs<'a> {
    data: &'a [u8],
    bytes_per_sector: usize,
    sectors_per_cluster: usize,
    reserved_sectors: usize,
    num_fats: usize,
    fat_size_sectors: usize,
    root_entries: usize,
    first_data_sector: usize,
    root_cluster: u32,
    fat_bits: u8, // 12, 16 or 32
}

impl<'a> FatFs<'a> {
    /// Open a FAT filesystem at the start of `data` — the
    /// `libfat_open` side of `HasEfiImgBootLoaders`. `data` is the
    /// EFI image (or the first FAT partition inside it).
    fn open(data: &'a [u8]) -> Option<FatFs<'a>> {
        if data.len() < 512 || data[510] != 0x55 || data[511] != 0xAA {
            return None;
        }
        let bytes_per_sector = le_u16(&data[11..13]) as usize;
        if bytes_per_sector == 0 || !bytes_per_sector.is_power_of_two() || bytes_per_sector > 4096 {
            return None;
        }
        let sectors_per_cluster = data[13] as usize;
        if sectors_per_cluster == 0 || !sectors_per_cluster.is_power_of_two() {
            return None;
        }
        let reserved_sectors = le_u16(&data[14..16]) as usize;
        let num_fats = data[16] as usize;
        let root_entries = le_u16(&data[17..19]) as usize;
        let total16 = le_u16(&data[19..21]) as usize;
        let total32 = le_u32(&data[32..36]) as usize;
        let total_sectors = if total16 != 0 { total16 } else { total32 };
        let fat16 = le_u16(&data[22..24]) as usize;
        let fat32 = le_u32(&data[36..40]) as usize;
        let fat_size_sectors = if fat16 != 0 { fat16 } else { fat32 };
        if num_fats == 0 || fat_size_sectors == 0 || total_sectors == 0 {
            return None;
        }
        let root_dir_sectors = (root_entries * 32).div_ceil(bytes_per_sector);
        let first_data_sector = reserved_sectors + num_fats * fat_size_sectors + root_dir_sectors;
        let data_sectors = total_sectors.saturating_sub(first_data_sector);
        let clusters = data_sectors / sectors_per_cluster;
        let fat_bits = if clusters < 4085 {
            12
        } else if clusters < 65525 {
            16
        } else {
            32
        };
        let root_cluster = if fat_bits == 32 {
            le_u32(&data[44..48])
        } else {
            0
        };
        Some(FatFs {
            data,
            bytes_per_sector,
            sectors_per_cluster,
            reserved_sectors,
            num_fats,
            fat_size_sectors,
            root_entries,
            first_data_sector,
            root_cluster,
            fat_bits,
        })
    }

    fn fat_offset(&self, cluster: u32) -> usize {
        self.reserved_sectors * self.bytes_per_sector
            + match self.fat_bits {
                12 => cluster as usize + cluster as usize / 2,
                16 => cluster as usize * 2,
                _ => cluster as usize * 4,
            }
    }

    fn next_cluster(&self, cluster: u32) -> Option<u32> {
        let off = self.fat_offset(cluster);
        if off + 4 > self.data.len() {
            return None;
        }
        let v = match self.fat_bits {
            12 => {
                if off + 2 > self.data.len() {
                    return None;
                }
                let w = le_u16(&self.data[off..off + 2]) as u32;
                if cluster & 1 != 0 {
                    w >> 4
                } else {
                    w & 0x0FFF
                }
            }
            16 => le_u16(&self.data[off..off + 2]) as u32,
            _ => le_u32(&self.data[off..off + 4]) & 0x0FFF_FFFF,
        };
        let eoc = match self.fat_bits {
            12 => 0x0FF8,
            16 => 0xFFF8,
            _ => 0x0FFF_FFF8,
        };
        if v >= eoc {
            None
        } else {
            Some(v)
        }
    }

    fn cluster_offset(&self, cluster: u32) -> Option<usize> {
        if cluster < 2 {
            return None;
        }
        let sector = self.first_data_sector + (cluster as usize - 2) * self.sectors_per_cluster;
        let off = sector * self.bytes_per_sector;
        if off >= self.data.len() {
            return None;
        }
        Some(off)
    }

    fn cluster_chain(&self, start: u32) -> Vec<u32> {
        let mut chain = vec![start];
        let mut c = start;
        for _ in 0..1_000_000 {
            match self.next_cluster(c) {
                Some(n) if n >= 2 => {
                    chain.push(n);
                    c = n;
                }
                _ => break,
            }
        }
        chain
    }

    /// Read all directory entries of a directory starting at
    /// `cluster` (0 = root). Returns raw 32-byte entries.
    fn read_dir(&self, cluster: u32) -> Vec<[u8; 32]> {
        let mut out = Vec::new();
        if cluster == 0 {
            // FAT12/16 root directory: fixed region.
            if self.fat_bits == 32 {
                return self.read_dir(self.root_cluster);
            }
            let root_off = (self.reserved_sectors + self.num_fats * self.fat_size_sectors)
                * self.bytes_per_sector;
            let bytes = self.root_entries * 32;
            for i in 0..self.root_entries {
                let off = root_off + i * 32;
                if off + 32 > self.data.len() {
                    break;
                }
                let mut e = [0u8; 32];
                e.copy_from_slice(&self.data[off..off + 32]);
                if e[0] == 0x00 {
                    break;
                }
                out.push(e);
            }
            let _ = bytes;
            return out;
        }
        for c in self.cluster_chain(cluster) {
            let Some(off) = self.cluster_offset(c) else {
                break;
            };
            let cluster_bytes = self.sectors_per_cluster * self.bytes_per_sector;
            let mut p = off;
            let end = (off + cluster_bytes).min(self.data.len());
            while p + 32 <= end {
                let mut e = [0u8; 32];
                e.copy_from_slice(&self.data[p..p + 32]);
                if e[0] == 0x00 {
                    return out;
                }
                out.push(e);
                p += 32;
            }
        }
        out
    }
}

/// One FAT directory entry.
#[derive(Debug, Clone)]
pub struct FatDirEntry {
    /// 8.3 short name, e.g. `"BOOTX64 EFI"`.
    pub short_name: String,
    /// Long name when LFN entries were present, else the short name.
    pub name: String,
    /// Attribute byte (0x10 = directory).
    pub attributes: u8,
    /// First cluster.
    pub cluster: u32,
    /// File size in bytes.
    pub size: u32,
}

/// Decode an 8.3 short name to `"NAME.EXT"` form.
fn short_name_str(raw: &[u8]) -> String {
    let name = String::from_utf8_lossy(&raw[0..8]).trim_end().to_string();
    let ext = String::from_utf8_lossy(&raw[8..11]).trim_end().to_string();
    if ext.is_empty() {
        name
    } else {
        format!("{name}.{ext}")
    }
}

/// Decode a long-file-name entry (attribute 0x0F): UTF-16 chars
/// in slots 1..11, 14..26, 28..32.
fn lfn_chars(entry: &[u8; 32]) -> Vec<u16> {
    let mut out = Vec::new();
    for &i in [1usize, 3, 5, 7, 9, 14, 16, 18, 20, 22, 24, 26, 28, 30].iter() {
        let u = le_u16(&entry[i..i + 2]);
        if u == 0x0000 || u == 0xFFFF {
            break;
        }
        out.push(u);
    }
    out
}

/// List the entries of a FAT directory — the `libfat_dumpdir` side
/// of `DumpFatDir`. `cluster` is 0 for the root.
pub fn fat_list_dir(data: &[u8], cluster: u32) -> Vec<FatDirEntry> {
    let Some(fs) = FatFs::open(data) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    let mut lfn: Vec<u16> = Vec::new();
    for e in fs.read_dir(cluster) {
        if e[0] == 0xE5 {
            lfn.clear();
            continue; // deleted
        }
        let attr = e[11];
        if attr == 0x0F {
            // LFN entry: sequence number in e[0] (bit 0x40 = last).
            let seq = e[0] & 0x1F;
            let mut chars = lfn_chars(&e);
            if seq == 1 {
                lfn = chars;
            } else {
                chars.append(&mut lfn);
                lfn = chars;
            }
            continue;
        }
        if e[0] == 0x00 {
            break;
        }
        let name = if lfn.is_empty() {
            short_name_str(&e[0..11])
        } else {
            String::from_utf16_lossy(&lfn)
        };
        lfn.clear();
        let cluster_lo = le_u16(&e[26..28]) as u32;
        let cluster_hi = le_u16(&e[20..22]) as u32;
        out.push(FatDirEntry {
            short_name: short_name_str(&e[0..11]),
            name,
            attributes: attr,
            cluster: (cluster_hi << 16) | cluster_lo,
            size: le_u32(&e[28..32]),
        });
    }
    out
}

/// Find a directory entry by (case-insensitive) name in `cluster`.
fn fat_find(data: &[u8], cluster: u32, name: &str) -> Option<FatDirEntry> {
    fat_list_dir(data, cluster)
        .into_iter()
        .find(|e| e.name.eq_ignore_ascii_case(name) || e.short_name.eq_ignore_ascii_case(name))
}

/// Read a file's data by following its cluster chain.
pub fn fat_read_file(data: &[u8], entry: &FatDirEntry) -> Option<Vec<u8>> {
    let fs = FatFs::open(data)?;
    let mut out = Vec::with_capacity(entry.size as usize);
    for c in fs.cluster_chain(entry.cluster) {
        let Some(off) = fs.cluster_offset(c) else {
            break;
        };
        let n = (entry.size as usize - out.len()).min(fs.sectors_per_cluster * fs.bytes_per_sector);
        if off + n > data.len() {
            break;
        }
        out.extend_from_slice(&data[off..off + n]);
        if out.len() >= entry.size as usize {
            break;
        }
    }
    out.truncate(entry.size as usize);
    Some(out)
}

/// Skip an MBR partition table to the first FAT partition, like
/// `HasEfiImgBootLoaders` does: when the image starts with a
/// bootable MBR whose first partition is FAT, return the offset of
/// that partition's boot sector.
fn efi_img_fat_offset(img: &[u8]) -> usize {
    if img.len() >= 512
        && img[0x1FE] == 0x55
        && img[0x1FF] == 0xAA
        && img[0x1BE] == 0x80
        && is_fat_type(img[0x1C2])
    {
        let lba = le_u32(&img[0x1C6..0x1CA]) as usize;
        if lba.is_multiple_of(4) {
            return lba * 512;
        }
    }
    0
}

/// Detect EFI bootloaders inside an EFI system-partition image —
/// `HasEfiImgBootLoaders`. Looks in `/EFI/BOOT` for
/// `boot<arch>.efi` for every arch in `EFI_ARCH_NAMES` and returns
/// the names found (e.g. `"bootx64.efi"`). The 8.3 short names
/// (`BOOTX64 EFI`, `BOOTRI~1 EFI`, ...) are matched the way the C
/// code builds them.
pub fn has_efi_img_boot_loaders(img: &[u8]) -> Vec<String> {
    let off = efi_img_fat_offset(img);
    if off >= img.len() {
        return Vec::new();
    }
    let data = &img[off..];
    let Some(efi) = fat_find(data, 0, "EFI") else {
        return Vec::new();
    };
    if efi.attributes & 0x10 == 0 {
        return Vec::new();
    }
    let Some(boot) = fat_find(data, efi.cluster, "BOOT") else {
        return Vec::new();
    };
    if boot.attributes & 0x10 == 0 {
        return Vec::new();
    }
    let entries = fat_list_dir(data, boot.cluster);
    let mut found = Vec::new();
    for arch in EFI_ARCH_NAMES.iter().skip(1) {
        // Short-name form from the C code: "BOOT" + arch[0..2] +
        // ('~' + '1' when the arch name is longer than 4 chars,
        // else arch[2] and arch[3] or a space) + "EFI".
        let a: Vec<char> = arch.chars().collect();
        let (c3, c4) = if arch.len() > 4 {
            ('~', '1')
        } else if arch.len() > 3 {
            (a[2], a[3])
        } else {
            (a[2], ' ')
        };
        let short = format!(
            "BOOT{}{}{}EFI",
            a[0].to_ascii_uppercase(),
            a[1].to_ascii_uppercase(),
            format!("{}{}", c3, c4).to_ascii_uppercase()
        );
        let long = format!("boot{arch}.efi");
        if entries.iter().any(|e| {
            e.short_name
                .replace(' ', "")
                .eq_ignore_ascii_case(&short.replace(' ', ""))
                || e.name.eq_ignore_ascii_case(&long)
        }) {
            found.push(long);
        }
    }
    found
}

// ---------------------------------------------------------------------------
// Optical disc save — `OpticalDiscSaveImageThread`, `OpticalDiscSaveImage`,
// `IsoSaveImageThread`
// ---------------------------------------------------------------------------

/// Pick the copy buffer size for an optical disc — `OpticalDiscSaveImage`:
/// start at 32 MiB and halve while over 8 MiB and the disc is at
/// most 64× the buffer.
pub fn optical_buffer_size(device_size: u64) -> u64 {
    const MB: u64 = 1024 * 1024;
    let mut buf_size = 32 * MB;
    while buf_size > 8 * MB && device_size <= buf_size * 64 {
        buf_size /= 2;
    }
    buf_size
}

/// Build the `oscdimg.exe` command line — `IsoSaveImageThread`.
/// UDF only (`-u2 -udfver102`), label truncated to 32 chars
/// (UDF labels cannot be longer).
pub fn oscdimg_command(
    app_data_dir: &str,
    arch: &str,
    label: &str,
    drive_letter: char,
    image_path: &str,
) -> String {
    let label: String = label.chars().take(32).collect();
    format!(
        "\"{app_data_dir}\\files\\oscdimg_{arch}.exe\" -g -h -k -l\"{label}\" -m -u2 -udfver102 {drive_letter}:\\ \"{image_path}\""
    )
}

/// Copy a disc image sequentially — the loop of
/// `OpticalDiscSaveImageThread`. Reads `src` in `buf_size` chunks
/// and writes them to `dst`, reporting `(bytes_written, total)`
/// after every chunk. Returns the total bytes copied.
pub fn copy_image<R: Read, W: Write>(
    src: &mut R,
    dst: &mut W,
    total: u64,
    buf_size: usize,
    progress: &mut dyn FnMut(u64, u64),
) -> std::io::Result<u64> {
    let mut buf = vec![0u8; buf_size.max(1)];
    let mut written: u64 = 0;
    loop {
        let n = src.read(&mut buf)?;
        if n == 0 {
            break;
        }
        dst.write_all(&buf[..n])?;
        written += n as u64;
        progress(written, total);
        if total > 0 && written >= total {
            break;
        }
    }
    dst.flush()?;
    Ok(written)
}

/// Save a disc image to a file, with write retries —
/// `OpticalDiscSaveImageThread` on a seekable file. `src` is read
/// sequentially; the destination is (re)positioned on retry, like
/// the C code's `SetFilePointerEx` + `WriteFileWithRetry`.
pub fn save_image_to_file<R: Read>(
    src: &mut R,
    dest: &std::path::Path,
    total: u64,
    buf_size: usize,
    progress: &mut dyn FnMut(u64, u64),
) -> std::io::Result<u64> {
    let mut out = std::fs::File::create(dest)?;
    let mut buf = vec![0u8; buf_size.max(1)];
    let mut written: u64 = 0;
    loop {
        let n = src.read(&mut buf)?;
        if n == 0 {
            break;
        }
        // Up to 3 write attempts, repositioning on failure.
        let mut attempt = 0;
        loop {
            out.seek(SeekFrom::Start(written))?;
            match out.write_all(&buf[..n]) {
                Ok(()) => break,
                Err(e) if attempt < 2 => {
                    attempt += 1;
                    std::thread::sleep(std::time::Duration::from_millis(200));
                    let _ = &e;
                }
                Err(e) => return Err(e),
            }
        }
        written += n as u64;
        progress(written, total);
        if total > 0 && written >= total {
            break;
        }
    }
    out.flush()?;
    Ok(written)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn grub_version_scan() {
        let mut buf = vec![0u8; 512];
        let pat = b"GRUB  version %s";
        buf[100..100 + pat.len()].copy_from_slice(pat);
        buf[100 + pat.len()] = 0x01; // skipped byte
        buf[100 + pat.len() + 1..100 + pat.len() + 5].copy_from_slice(b"2.06");
        let (v, gdie) = grub_version_from_buffer(&buf);
        assert_eq!(v.as_deref(), Some("2.06"));
        assert!(!gdie);
        // Debug marker.
        let mut buf2 = vec![0u8; 512];
        buf2[50..50 + 21].copy_from_slice(b"grub_debug_is_enabled");
        let (_, gdie) = grub_version_from_buffer(&buf2);
        assert!(gdie);
        assert_eq!(grub_version_from_buffer(&[0u8; 10]).0, None);
    }

    #[test]
    fn grub_version_labelled_rules() {
        // 2.06 gets the sanitized label appended.
        assert_eq!(
            grub_version_labelled("2.06", "Ubuntu-22.04-amd64", true, true).as_deref(),
            Some("2.06-nonstandard-gdie-ubuntu-22.04")
        );
        assert_eq!(
            grub_version_labelled("2.12", "Fedora", false, false).as_deref(),
            Some("2.12")
        );
        // Versions starting with '0' are dropped.
        assert_eq!(grub_version_labelled("0.97", "x", false, false), None);
    }

    #[test]
    fn grub_fs_scan() {
        let mut buf = vec![0u8; 256];
        buf[10..16].copy_from_slice(b"fshelp");
        buf[16] = 0;
        buf[17..21].copy_from_slice(b"ext2");
        buf[21] = 0;
        buf[100..106].copy_from_slice(b"fshelp");
        buf[106] = 0;
        buf[107..110].copy_from_slice(b"fat");
        let fs = grub_filesystems_from_buffer(&buf);
        assert_eq!(fs, vec!["ext2".to_string(), "fat".to_string()]);
    }

    #[test]
    fn efi_boot_info_scan() {
        let mut buf = vec![0u8; 256];
        let pat = b"UEFI SHIM\n$Version: ";
        buf[20..20 + pat.len()].copy_from_slice(pat);
        buf[20 + pat.len()..20 + pat.len() + 4].copy_from_slice(b"15.8");
        assert_eq!(
            efi_boot_info_from_buffer(&buf),
            Some((EfiBootKind::Shim, "15.8".to_string()))
        );
        let mut buf = vec![0u8; 256];
        let pat = b"#### LoaderInfo: systemd-boot ";
        buf[20..20 + pat.len()].copy_from_slice(pat);
        buf[20 + pat.len()..20 + pat.len() + 4].copy_from_slice(b"253.");
        assert_eq!(
            efi_boot_info_from_buffer(&buf),
            Some((EfiBootKind::SystemdBoot, "253.".to_string()))
        );
        assert_eq!(efi_boot_info_from_buffer(&[0u8; 32]), None);
    }

    #[test]
    fn extension_mask_rules() {
        assert_eq!(
            iso_extension_mask(true, true, false, false, false),
            ISO_EXTENSION_ALL
        );
        // Scan-only with Rock Ridge: Joliet off.
        assert_eq!(
            iso_extension_mask(true, true, true, false, false),
            ISO_EXTENSION_ROCK_RIDGE
        );
        // Long RR names at extract time: Joliet off.
        assert_eq!(
            iso_extension_mask(true, true, false, true, false),
            ISO_EXTENSION_ROCK_RIDGE
        );
        assert_eq!(iso_extension_mask(false, false, false, false, false), 0);
    }

    // --- UDF fixture: AVDP + PVD + LVD + PD + FSD + root FE + one file ---
    fn build_udf_image() -> Vec<u8> {
        const BS: usize = 2048;
        let mut img = vec![0u8; 512 * BS];
        // Sector 16: BEA01, sector 17: NSR02.
        img[16 * BS + 1..16 * BS + 6].copy_from_slice(b"BEA01");
        img[17 * BS + 1..17 * BS + 6].copy_from_slice(b"NSR02");
        // AVDP at 256: tag 2, main VDS extent (length 3*BS, location 32).
        img[256 * BS..256 * BS + 2].copy_from_slice(&2u16.to_le_bytes());
        img[256 * BS + 16..256 * BS + 20].copy_from_slice(&(3 * BS as u32).to_le_bytes());
        img[256 * BS + 20..256 * BS + 24].copy_from_slice(&32u32.to_le_bytes());
        // VDS at 32: PVD (tag 1), LVD (tag 6), PD (tag 5), terminator (tag 8).
        let vds = 32 * BS;
        img[vds..vds + 2].copy_from_slice(&1u16.to_le_bytes());
        // PVD volume id dstring @24: len 8, "TESTVOL".
        img[vds + 24] = 8;
        img[vds + 25..vds + 32].copy_from_slice(b"TESTVOL");
        let lvd = vds + BS;
        img[lvd..lvd + 2].copy_from_slice(&6u16.to_le_bytes());
        img[lvd + 20] = 7; // logical volume id length
        img[lvd + 21..lvd + 27].copy_from_slice(b"TESTLV");
        img[lvd + 148..lvd + 152].copy_from_slice(&(BS as u32).to_le_bytes());
        // Contents use: FSD long_ad @184: length BS, location 48.
        img[lvd + 184..lvd + 188].copy_from_slice(&(BS as u32).to_le_bytes());
        img[lvd + 188..lvd + 192].copy_from_slice(&48u32.to_le_bytes());
        let pd = vds + 2 * BS;
        img[pd..pd + 2].copy_from_slice(&5u16.to_le_bytes());
        img[pd + 76..pd + 80].copy_from_slice(&16u32.to_le_bytes()); // partition start
        img[pd + 80..pd + 84].copy_from_slice(&400u32.to_le_bytes()); // partition length
                                                                      // FSD at partition block 48 → file block (16+48)*BS.
        let fsd = (16 + 48) * BS;
        img[fsd..fsd + 2].copy_from_slice(&8u16.to_le_bytes());
        // Root ICB long_ad @164: length BS, location 64.
        img[fsd + 164..fsd + 168].copy_from_slice(&(BS as u32).to_le_bytes());
        img[fsd + 168..fsd + 172].copy_from_slice(&64u32.to_le_bytes());
        // Root File Entry at partition block 64 → (16+64)*BS.
        let root_fe = (16 + 64) * BS;
        img[root_fe..root_fe + 2].copy_from_slice(&261u16.to_le_bytes());
        img[root_fe + 27] = 4; // directory
        img[root_fe + 56..root_fe + 64].copy_from_slice(&0u64.to_le_bytes());
        img[root_fe + 172..root_fe + 176].copy_from_slice(&8u32.to_le_bytes()); // 1 short_ad
                                                                                // short_ad: length BS (type 0), location 65.
        img[root_fe + 176..root_fe + 180].copy_from_slice(&(BS as u32).to_le_bytes());
        img[root_fe + 180..root_fe + 184].copy_from_slice(&65u32.to_le_bytes());
        // Directory data at partition block 65 → (16+65)*BS: one FID.
        let dir = (16 + 65) * BS;
        img[dir..dir + 2].copy_from_slice(&257u16.to_le_bytes());
        img[dir + 18] = 0; // file
        img[dir + 19] = 10; // name length: 1 compression + 9 chars
        img[dir + 20..dir + 24].copy_from_slice(&(BS as u32).to_le_bytes());
        img[dir + 24..dir + 28].copy_from_slice(&66u32.to_le_bytes()); // file FE block
        img[dir + 38] = 8; // compression id
        img[dir + 39..dir + 48].copy_from_slice(b"hello.txt");
        // File File Entry at partition block 66 → (16+66)*BS.
        let fe = (16 + 66) * BS;
        img[fe..fe + 2].copy_from_slice(&261u16.to_le_bytes());
        img[fe + 27] = 5; // file
        img[fe + 56..fe + 64].copy_from_slice(&5u64.to_le_bytes()); // length 5
        img[fe + 172..fe + 176].copy_from_slice(&8u32.to_le_bytes());
        img[fe + 176..fe + 180].copy_from_slice(&5u32.to_le_bytes());
        img[fe + 180..fe + 184].copy_from_slice(&67u32.to_le_bytes());
        // File data at partition block 67.
        img[(16 + 67) * BS..(16 + 67) * BS + 5].copy_from_slice(b"HELLO");
        img
    }

    #[test]
    fn udf_detect_and_list() {
        let img = build_udf_image();
        let info = detect_udf(&img).unwrap();
        assert_eq!(info.volume_id, "TESTVOL");
        assert_eq!(info.logical_volume_id, "TESTLV");
        assert_eq!(info.block_size, 2048);
        assert_eq!(info.nsr_version.as_deref(), Some("NSR02"));
        let files = list_udf_files(&img).unwrap();
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].path, "hello.txt");
        assert_eq!(files[0].size, 5);
        assert!(!files[0].is_dir);
        assert_eq!(udf_read_file(&img, &files[0]).unwrap(), b"HELLO");
        assert!(detect_udf(&[0u8; 4096]).is_none());
        assert!(list_udf_files(&[0u8; 4096]).is_err());
    }

    // --- FAT fixture: FAT16 with EFI/BOOT/BOOTX64.EFI ---
    fn build_fat16_image() -> Vec<u8> {
        const BPS: usize = 512;
        // 64 sectors: reserved 1, 1 FAT (1 sector), root 1 sector (16 entries),
        // data from sector 3.
        let mut img = vec![0u8; 64 * BPS];
        img[510] = 0x55;
        img[511] = 0xAA;
        img[11..13].copy_from_slice(&512u16.to_le_bytes()); // bytes/sector
        img[13] = 1; // sectors/cluster
        img[14..16].copy_from_slice(&1u16.to_le_bytes()); // reserved
        img[16] = 1; // fats
        img[17..19].copy_from_slice(&16u16.to_le_bytes()); // root entries
        img[19..21].copy_from_slice(&64u16.to_le_bytes()); // total sectors
        img[21] = 0xF8; // media
        img[22..24].copy_from_slice(&1u16.to_le_bytes()); // FAT size
                                                          // FAT: cluster 2 → 3, 3 → 4, 4 → EOC, 5 → EOC.
        let fat = BPS;
        img[fat + 4..fat + 6].copy_from_slice(&3u16.to_le_bytes());
        img[fat + 6..fat + 8].copy_from_slice(&4u16.to_le_bytes());
        img[fat + 8..fat + 10].copy_from_slice(&0xFFFFu16.to_le_bytes());
        img[fat + 10..fat + 12].copy_from_slice(&0xFFFFu16.to_le_bytes());
        // Root dir at sector 2: EFI directory, cluster 2.
        let root = 2 * BPS;
        img[root..root + 11].copy_from_slice(b"EFI        ");
        img[root + 11] = 0x10;
        img[root + 26..root + 28].copy_from_slice(&2u16.to_le_bytes());
        // Cluster 2 (sector 3): BOOT directory, cluster 3.
        let c2 = 3 * BPS;
        img[c2..c2 + 11].copy_from_slice(b"BOOT       ");
        img[c2 + 11] = 0x10;
        img[c2 + 26..c2 + 28].copy_from_slice(&3u16.to_le_bytes());
        // Cluster 3 (sector 4): BOOTX64.EFI, cluster 4, size 4.
        let c3 = 4 * BPS;
        img[c3..c3 + 11].copy_from_slice(b"BOOTX64 EFI");
        img[c3 + 11] = 0x20;
        img[c3 + 26..c3 + 28].copy_from_slice(&4u16.to_le_bytes());
        img[c3 + 28..c3 + 32].copy_from_slice(&4u32.to_le_bytes());
        // Cluster 4 (sector 5): file data.
        img[5 * BPS..5 * BPS + 4].copy_from_slice(b"MZ\x90\x00");
        img
    }

    #[test]
    fn fat_boot_loaders_detected() {
        let img = build_fat16_image();
        let found = has_efi_img_boot_loaders(&img);
        assert_eq!(found, vec!["bootx64.efi".to_string()]);
        let root = fat_list_dir(&img, 0);
        assert_eq!(root.len(), 1);
        assert_eq!(root[0].name, "EFI");
        assert_eq!(root[0].attributes, 0x10);
        let boot = fat_list_dir(&img, 2);
        assert_eq!(boot.len(), 1);
        assert_eq!(boot[0].name, "BOOT");
        let files = fat_list_dir(&img, 3);
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].name, "BOOTX64.EFI");
        assert_eq!(fat_read_file(&img, &files[0]).unwrap(), b"MZ\x90\x00");
        // No EFI dir → nothing found.
        assert!(has_efi_img_boot_loaders(&[0u8; 4096]).is_empty());
    }

    #[test]
    fn fat_mbr_partition_is_skipped() {
        let mut img = build_fat16_image();
        // Prepend an MBR: bootable FAT partition at LBA 4 (sector 4
        // of the new image) — shift the FAT image by 4 sectors.
        let mut with_mbr = vec![0u8; img.len() + 4 * 512];
        with_mbr[4 * 512..].copy_from_slice(&img);
        with_mbr[0x1FE] = 0x55;
        with_mbr[0x1FF] = 0xAA;
        with_mbr[0x1BE] = 0x80;
        with_mbr[0x1C2] = 0x0C; // FAT32 LBA
        with_mbr[0x1C6..0x1CA].copy_from_slice(&4u32.to_le_bytes());
        let found = has_efi_img_boot_loaders(&with_mbr);
        assert_eq!(found, vec!["bootx64.efi".to_string()]);
        let _ = &mut img;
    }

    #[test]
    fn optical_buffer_size_rules() {
        assert_eq!(optical_buffer_size(700 * 1024 * 1024), 8 * 1024 * 1024);
        // 4 GiB disc: 32 MiB buffer (64×32MiB = 2 GiB < 4 GiB).
        assert_eq!(
            optical_buffer_size(4 * 1024 * 1024 * 1024),
            32 * 1024 * 1024
        );
        // Tiny disc: halved down to 8 MiB.
        assert_eq!(optical_buffer_size(1024 * 1024), 8 * 1024 * 1024);
    }

    #[test]
    fn oscdimg_command_shape() {
        let cmd = oscdimg_command(
            "C:\\Users\\x\\AppData",
            "x64",
            "MYDISC",
            'D',
            "C:\\out\\disc.iso",
        );
        assert!(cmd.contains("oscdimg_x64.exe"));
        assert!(cmd.contains("-u2 -udfver102"));
        assert!(cmd.contains("-l\"MYDISC\""));
        assert!(cmd.contains("D:\\"));
        // Long labels are truncated to 32 chars.
        let cmd = oscdimg_command("C:\\App", "x64", &"A".repeat(40), 'E', "o.iso");
        assert!(cmd.contains(&format!("-l\"{}\"", "A".repeat(32))));
    }

    #[test]
    fn copy_image_roundtrip() {
        let data: Vec<u8> = (0..100_000u32).map(|i| (i % 251) as u8).collect();
        let mut src = Cursor::new(data.clone());
        let mut dst: Vec<u8> = Vec::new();
        let mut seen = Vec::new();
        let n = copy_image(
            &mut src,
            &mut dst,
            data.len() as u64,
            8192,
            &mut |done, total| {
                seen.push((done, total));
            },
        )
        .unwrap();
        assert_eq!(n, 100_000);
        assert_eq!(dst, data);
        assert_eq!(seen.last(), Some(&(100_000, 100_000)));
    }

    #[test]
    fn save_image_to_file_roundtrip() {
        let dir = std::env::temp_dir().join("kalaboot-iso-ext-test");
        let _ = std::fs::create_dir_all(&dir);
        let dest = dir.join("disc.iso");
        let data: Vec<u8> = (0..50_000u32).map(|i| (i % 253) as u8).collect();
        let mut src = Cursor::new(data.clone());
        let n =
            save_image_to_file(&mut src, &dest, data.len() as u64, 4096, &mut |_, _| {}).unwrap();
        assert_eq!(n, 50_000);
        assert_eq!(std::fs::read(&dest).unwrap(), data);
        let _ = std::fs::remove_file(&dest);
    }
}
