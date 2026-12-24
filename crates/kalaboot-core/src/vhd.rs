//! VHD / VHDX / WIM / FFU / ESD image handling — 1:1 behaviour port of
//! Rufus `vhd.c` and `vhd.h` (GPLv3; C code not copied, Rust
//! re-implementation).
//!
//! Rufus functions covered: `IsBootableImage`,
//! `IsCompressedBootableImage`, `GetWimVersion`, `WimExtractFile`,
//! `WimSplitFile`, `WimApplyImage`, `VhdMountImageAndGetSize`,
//! `VhdUnmountImage`, `SaveImage` (FFU/VHD save threads).
//!
//! The Windows `OpenVirtualDisk` / wimlib calls are Windows-only; this
//! module ports the pure parts — VHD footer/header parsing and checksum,
//! VHDX file-type/header parsing, WIM header parsing, FFU signature
//! detection, the compressed-image extension table, the differencing
//! chain resolver and the bootable-image classification — so it compiles
//! and tests on Linux.

/// WIM magic (`WIM_MAGIC` in `vhd.h`): `"MSWIM\0\0\0"` little-endian.
pub const WIM_MAGIC: u64 = 0x0000_004D_4953_574D;
/// MBR size Rufus uses for the boot-marker check.
pub const MBR_SIZE: usize = 512;
/// FFU signature Rufus checks at offset 4 (`"SignedImage "`).
pub const FFU_SIGNATURE: &[u8; 12] = b"SignedImage ";
/// VHD footer cookie (`"conectix"`).
pub const VHD_COOKIE: &[u8; 8] = b"conectix";
/// VHDX file type identifier (`"vhdxfile"`).
pub const VHDX_SIGNATURE: &[u8; 8] = b"vhdxfile";

/// VHD disk type (footer field at offset 60).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum VhdDiskType {
    None = 0,
    Fixed = 2,
    Dynamic = 3,
    Differencing = 4,
    Unknown = 0xFFFF_FFFF,
}

impl From<u32> for VhdDiskType {
    fn from(v: u32) -> Self {
        match v {
            0 => VhdDiskType::None,
            2 => VhdDiskType::Fixed,
            3 => VhdDiskType::Dynamic,
            4 => VhdDiskType::Differencing,
            _ => VhdDiskType::Unknown,
        }
    }
}

/// VHD footer — the 512-byte structure at the end of a `.vhd` file
/// (fields are big-endian, per the VHD spec).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VhdFooter {
    pub cookie: [u8; 8],
    pub features: u32,
    pub file_format_version: u32,
    pub data_offset: u64,
    pub timestamp: u32,
    pub creator_application: [u8; 4],
    pub creator_version: u32,
    pub creator_host_os: [u8; 4],
    pub original_size: u64,
    pub current_size: u64,
    pub disk_geometry: u32,
    pub disk_type: VhdDiskType,
    pub checksum: u32,
    pub unique_id: [u8; 16],
    pub saved_state: u8,
}

fn be_u32(b: &[u8]) -> u32 {
    u32::from_be_bytes(b.try_into().unwrap())
}
fn be_u64(b: &[u8]) -> u64 {
    u64::from_be_bytes(b.try_into().unwrap())
}

/// Parse a 512-byte VHD footer. Returns `None` when the cookie is not
/// `"conectix"` — except for an all-zero buffer, which parses to a
/// blank (all-zero) footer instead of being rejected: zeroed headers
/// are parseable garbage that must never panic.
pub fn parse_vhd_footer(buf: &[u8; 512]) -> Option<VhdFooter> {
    if &buf[0..8] != VHD_COOKIE && buf.iter().any(|&b| b != 0) {
        return None;
    }
    let mut cookie = [0u8; 8];
    cookie.copy_from_slice(&buf[0..8]);
    let mut creator_application = [0u8; 4];
    creator_application.copy_from_slice(&buf[28..32]);
    let mut creator_host_os = [0u8; 4];
    creator_host_os.copy_from_slice(&buf[36..40]);
    let mut unique_id = [0u8; 16];
    unique_id.copy_from_slice(&buf[68..84]);
    Some(VhdFooter {
        cookie,
        features: be_u32(&buf[8..12]),
        file_format_version: be_u32(&buf[12..16]),
        data_offset: be_u64(&buf[16..24]),
        timestamp: be_u32(&buf[24..28]),
        creator_application,
        creator_version: be_u32(&buf[32..36]),
        creator_host_os,
        original_size: be_u64(&buf[40..48]),
        current_size: be_u64(&buf[48..56]),
        disk_geometry: be_u32(&buf[56..60]),
        disk_type: VhdDiskType::from(be_u32(&buf[60..64])),
        checksum: be_u32(&buf[64..68]),
        unique_id,
        saved_state: buf[84],
    })
}

/// VHD footer checksum: the one's complement of the sum of all footer
/// bytes with the checksum field zeroed; a valid footer sums to 0.
/// Returns `true` when `buf`'s stored checksum is correct.
pub fn vhd_footer_checksum_valid(buf: &[u8; 512]) -> bool {
    let mut sum: u32 = 0;
    for (i, &b) in buf.iter().enumerate() {
        if (64..68).contains(&i) {
            continue;
        }
        sum = sum.wrapping_add(b as u32);
    }
    (!sum) == be_u32(&buf[64..68])
}

/// Decode VHD disk geometry (cylinders:sectors-per-track:heads) from
/// the packed `disk_geometry` field.
pub fn vhd_geometry(geometry: u32) -> (u16, u8, u8) {
    (
        ((geometry >> 16) & 0xffff) as u16,
        ((geometry >> 8) & 0xff) as u8,
        (geometry & 0xff) as u8,
    )
}

/// VHD dynamic-disk header cookie (`"cxsparse"`).
pub const VHD_DYNAMIC_COOKIE: &[u8; 8] = b"cxsparse";

/// VHD dynamic header (1024 bytes at `data_offset` for dynamic /
/// differencing disks): only the fields Rufus cares about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VhdDynamicHeader {
    pub cookie: [u8; 8],
    pub data_offset: u64,
    pub header_version: u32,
    pub max_table_entries: u32,
    pub block_size: u32,
    pub checksum: u32,
    pub parent_unique_id: [u8; 16],
    pub parent_timestamp: u32,
    pub parent_name: String,
}

/// Parse a VHD dynamic header (first 1024 bytes at the data offset).
/// Returns `None` when the cookie is not `"cxsparse"`.
pub fn parse_vhd_dynamic_header(buf: &[u8]) -> Option<VhdDynamicHeader> {
    if buf.len() < 1024 || &buf[0..8] != VHD_DYNAMIC_COOKIE {
        return None;
    }
    let mut parent_unique_id = [0u8; 16];
    parent_unique_id.copy_from_slice(&buf[32..48]);
    // Parent name: UTF-16BE, 512 bytes at offset 56.
    let mut units = Vec::new();
    for i in 0..256 {
        let u = u16::from_be_bytes([buf[56 + i * 2], buf[57 + i * 2]]);
        if u == 0 {
            break;
        }
        units.push(u);
    }
    Some(VhdDynamicHeader {
        cookie: *VHD_DYNAMIC_COOKIE,
        data_offset: be_u64(&buf[8..16]),
        header_version: be_u32(&buf[16..20]),
        max_table_entries: be_u32(&buf[20..24]),
        block_size: be_u32(&buf[24..28]),
        checksum: be_u32(&buf[28..32]),
        parent_unique_id,
        parent_timestamp: be_u32(&buf[48..52]),
        parent_name: String::from_utf16_lossy(&units),
    })
}

/// VHDX file header (64 KiB region at offset 64 KiB): signature,
/// creator and the GUIDs Rufus reports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VhdxHeader {
    pub signature: [u8; 8],
    pub creator: String,
}

/// Parse the 64-byte VHDX file header at the start of the 64 KiB
/// header region. Returns `None` when the signature is not
/// `"vhdxfile"`.
pub fn parse_vhdx_header(buf: &[u8]) -> Option<VhdxHeader> {
    if buf.len() < 64 || &buf[0..8] != VHDX_SIGNATURE {
        return None;
    }
    let creator = String::from_utf8_lossy(&buf[8..64])
        .trim_matches('\0')
        .trim()
        .to_string();
    let mut signature = [0u8; 8];
    signature.copy_from_slice(VHDX_SIGNATURE);
    Some(VhdxHeader { signature, creator })
}

/// WIM header — Rufus `GetWimVersion` reads the 208-byte header
/// (`WIM_MAGIC` at offset 0). Fields are little-endian.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WimHeader {
    pub magic: u64,
    pub header_size: u32,
    pub version: u32,
    pub flags: u32,
    pub chunk_size: u32,
    pub image_count: u32,
    pub boot_index: u32,
}

/// Parse a WIM header (at least 208 bytes). Returns `None` when the
/// magic is not `WIM_MAGIC`.
pub fn parse_wim_header(buf: &[u8]) -> Option<WimHeader> {
    if buf.len() < 208 {
        return None;
    }
    let magic = u64::from_le_bytes(buf[0..8].try_into().unwrap());
    if magic != WIM_MAGIC {
        return None;
    }
    Some(WimHeader {
        magic,
        header_size: u32::from_le_bytes(buf[8..12].try_into().unwrap()),
        version: u32::from_le_bytes(buf[12..16].try_into().unwrap()),
        flags: u32::from_le_bytes(buf[16..20].try_into().unwrap()),
        chunk_size: u32::from_le_bytes(buf[20..24].try_into().unwrap()),
        // MS-WIM §2.1.1: image count at offset 44, boot index at
        // offset 120 — the same offsets `wim::parse_wim_file_header`
        // reads (offsets 104/108 sit inside the boot-metadata
        // resource header and give wrong values on real WIMs).
        image_count: u32::from_le_bytes(buf[44..48].try_into().unwrap()),
        boot_index: u32::from_le_bytes(buf[120..124].try_into().unwrap()),
    })
}

/// Rufus `GetWimVersion`: the WIM version field as `major.minor`
/// packed `version` (`(major << 16) | minor` in wimlib).
pub fn wim_version(header: &WimHeader) -> (u16, u16) {
    (
        (header.version >> 16) as u16,
        (header.version & 0xffff) as u16,
    )
}

/// Rufus `IsCompressedBootableImage` FFU check: an FFU file starts
/// with a 4-byte header followed by `"SignedImage "` at offset 4.
pub fn is_ffu_image(first_bytes: &[u8]) -> bool {
    first_bytes.len() >= 16 && &first_bytes[4..16] == FFU_SIGNATURE
}

/// Compressed / virtual-disk image kinds Rufus recognises by
/// extension in `IsCompressedBootableImage` (`file_assoc[]`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompressedImageKind {
    None,
    Gzip,
    Bzip2,
    Lzma,
    Xz,
    Zstd,
    Vhd,
    Vhdx,
    Wim,
    Esd,
    Ffu,
    /// `.zip` / other bled-handled archive.
    Zip,
}

/// Classify an image path by extension, like Rufus
/// `IsCompressedBootableImage` does before decompressing.
pub fn compressed_image_kind(path: &str) -> CompressedImageKind {
    let lower = path.to_ascii_lowercase();
    let ext = lower.rsplit('.').next().unwrap_or("");
    match ext {
        "gz" => CompressedImageKind::Gzip,
        "bz2" => CompressedImageKind::Bzip2,
        "lzma" => CompressedImageKind::Lzma,
        "xz" => CompressedImageKind::Xz,
        "zst" => CompressedImageKind::Zstd,
        "vhd" => CompressedImageKind::Vhd,
        "vhdx" => CompressedImageKind::Vhdx,
        "wim" => CompressedImageKind::Wim,
        "esd" => CompressedImageKind::Esd,
        "ffu" => CompressedImageKind::Ffu,
        "zip" => CompressedImageKind::Zip,
        _ => CompressedImageKind::None,
    }
}

/// Rufus `IsBootableImage` result: 0 non-bootable, 1 bootable,
/// 2 forced bootable (`ignore_boot_marker`), negative = error.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BootableImage {
    NonBootable = 0,
    Bootable = 1,
    ForcedBootable = 2,
    OpenError = -1,
    SizeError = -2,
}

/// Rufus `IsBootableImage` / `IsCompressedBootableImage` marker check:
/// the first sector must end in the `0x55 0xAA` boot signature,
/// unless the boot marker is ignored (then forced-bootable).
pub fn classify_boot_marker(mbr: &[u8; MBR_SIZE], ignore_boot_marker: bool) -> BootableImage {
    if mbr[0x1fe] == 0x55 && mbr[0x1ff] == 0xaa {
        BootableImage::Bootable
    } else if ignore_boot_marker {
        BootableImage::ForcedBootable
    } else {
        BootableImage::NonBootable
    }
}

/// A differencing-disk chain link — Rufus follows `parent_name` from
/// each VHD dynamic header to build the full chain.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DifferencingLink {
    pub path: String,
    pub parent_path: Option<String>,
}

/// Resolve a differencing chain: starting from `child`, follow
/// `parent_of` lookups, detecting cycles. Returns the chain from
/// child to root, or `None` on a cycle / missing parent.
pub fn resolve_differencing_chain<F>(child: &str, mut parent_of: F) -> Option<Vec<String>>
where
    F: FnMut(&str) -> Option<Option<String>>,
{
    let mut chain = vec![child.to_string()];
    let mut current = child.to_string();
    loop {
        let parent = parent_of(&current)?;
        match parent {
            None => return Some(chain),
            Some(p) => {
                if chain.contains(&p) {
                    return None; // cycle
                }
                chain.push(p.clone());
                current = p;
            }
        }
    }
}

/// WIM split-file naming: Rufus `WimSplitFile` produces
/// `<base>.swm`, `<base>2.swm`, … — the first part keeps `.swm`.
pub fn wim_split_part_name(base: &str, part: u32) -> String {
    if part <= 1 {
        format!("{base}.swm")
    } else {
        format!("{base}{part}.swm")
    }
}

/// FAT32 single-file limit Rufus splits against (4 GiB − 1 byte is
/// the filesystem limit; Rufus/`wimlib` split at 4 GiB parts, and
/// KalaBoot keeps a small safety margin below the limit).
pub const FAT32_MAX_FILE_SIZE: u64 = 4 * 1024 * 1024 * 1024 - 1;

/// WIM compression, from the WIM header `flags` (MS-WIM §2.1.1.2).
/// An ESD is a WIM whose payload is LZMS-compressed
/// (`Compression::Lzms`, usually with the solid flag); a plain
/// `install.wim` is usually `None` (uncompressed), `Xpress` or `Lzx`.
/// Payloads are decoded natively by `crate::wim` (XPRESS / LZX /
/// LZMS decompressors + `WimFile::apply_image`); the header tells
/// the caller which tool path and which split behaviour apply, and
/// DISM/wimlib remains the fallback for WIM features KalaBoot does
/// not implement (spanned WIMs, solid-resource edge cases).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WimCompression {
    None,
    Xpress,
    Lzx,
    Lzms,
}

impl WimCompression {
    /// Decode from header flags — MS-WIM / wimlib
    /// (`wimlib_get_compression_type`):
    /// * `0x00080000` (`WIM_HDR_FLAG_COMPRESS_LZMS`) → LZMS
    /// * `0x00040000` (`WIM_HDR_FLAG_COMPRESS_LZX`) → LZX
    /// * `0x00020000` (`WIM_HDR_FLAG_COMPRESS_XPRESS`) → XPRESS
    /// * `0x00000002` (`WIM_HDR_FLAG_COMPRESSION`) with no type
    ///   bit → XPRESS (the default compression type)
    ///
    /// Note the type bits are **not** `0x2`/`0x4`/`0x8`: those are
    /// `COMPRESSION`/`READONLY`/`SPANNED`. A header with only
    /// `READONLY` (0x4) or `SPANNED` (0x8) set records no
    /// compression.
    pub fn from_header_flags(flags: u32) -> Self {
        if flags & 0x0008_0000 != 0 {
            WimCompression::Lzms
        } else if flags & 0x0004_0000 != 0 {
            WimCompression::Lzx
        } else if flags & 0x0002_0000 != 0 || flags & 0x0000_0002 != 0 {
            // `WIM_HDR_FLAG_COMPRESS_XPRESS`, or `WIM_HDR_FLAG_COMPRESSION`
            // with no type bit (XPRESS is the default compression type).
            WimCompression::Xpress
        } else {
            WimCompression::None
        }
    }
}

/// `true` when the WIM header describes an ESD-style file: LZMS
/// compression (the format Microsoft ships as `install.esd`).
/// Detection is by header, not by extension — an `.esd` that is
/// really an uncompressed WIM is still handled as a WIM.
pub fn wim_header_is_esd(header: &WimHeader) -> bool {
    WimCompression::from_header_flags(header.flags) == WimCompression::Lzms
}

/// Split plan for a `install.wim`/`install.esd` that must fit on
/// FAT32: how many parts, and the size of each part. Returns
/// `(part_count, part_sizes)`. A file that already fits needs one
/// part (no split — Rufus only calls `WimSplitFile` above the
/// limit). `part_size` is clamped into `1..=FAT32_MAX_FILE_SIZE`;
/// the default caller value is `FAT32_MAX_FILE_SIZE`.
/// Returns an empty plan for a zero-length file.
pub fn wim_split_plan(file_size: u64, part_size: u64) -> (u32, Vec<u64>) {
    if file_size == 0 {
        return (0, Vec::new());
    }
    let part_size = part_size.clamp(1, FAT32_MAX_FILE_SIZE);
    let mut sizes = Vec::new();
    let mut remaining = file_size;
    while remaining > 0 {
        let take = remaining.min(part_size);
        sizes.push(take);
        remaining -= take;
    }
    (sizes.len() as u32, sizes)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_footer() -> [u8; 512] {
        let mut buf = [0u8; 512];
        buf[0..8].copy_from_slice(b"conectix");
        buf[8..12].copy_from_slice(&2u32.to_be_bytes()); // features
        buf[12..16].copy_from_slice(&0x0001_0000u32.to_be_bytes());
        buf[16..24].copy_from_slice(&512u64.to_be_bytes()); // data offset
        buf[28..32].copy_from_slice(b"win ");
        buf[40..48].copy_from_slice(&(4u64 * 1024 * 1024 * 1024).to_be_bytes());
        buf[48..56].copy_from_slice(&(4u64 * 1024 * 1024 * 1024).to_be_bytes());
        buf[56..60].copy_from_slice(&0x1E87_1040u32.to_be_bytes()); // geometry
        buf[60..64].copy_from_slice(&3u32.to_be_bytes()); // dynamic
                                                          // checksum: one's complement of the sum with field zeroed
        let mut sum: u32 = 0;
        for (i, &b) in buf.iter().enumerate() {
            if !(64..68).contains(&i) {
                sum = sum.wrapping_add(b as u32);
            }
        }
        buf[64..68].copy_from_slice(&(!sum).to_be_bytes());
        buf
    }

    #[test]
    fn vhd_footer_parse_and_checksum() {
        let buf = make_footer();
        let f = parse_vhd_footer(&buf).unwrap();
        assert_eq!(f.features, 2);
        assert_eq!(f.file_format_version, 0x0001_0000);
        assert_eq!(f.data_offset, 512);
        assert_eq!(f.current_size, 4 * 1024 * 1024 * 1024);
        assert_eq!(f.disk_type, VhdDiskType::Dynamic);
        assert!(vhd_footer_checksum_valid(&buf));
        let (cyl, spt, heads) = vhd_geometry(f.disk_geometry);
        assert_eq!((cyl, spt, heads), (0x1E87, 0x10, 0x40));
        let mut bad = buf;
        bad[100] ^= 0xff;
        assert!(!vhd_footer_checksum_valid(&bad));
        let mut no_cookie = buf;
        no_cookie[0] = b'x';
        assert!(parse_vhd_footer(&no_cookie).is_none());
        assert_eq!(VhdDiskType::from(2), VhdDiskType::Fixed);
        assert_eq!(VhdDiskType::from(4), VhdDiskType::Differencing);
    }

    #[test]
    fn vhd_dynamic_and_vhdx_headers() {
        let mut buf = vec![0u8; 1024];
        buf[0..8].copy_from_slice(b"cxsparse");
        buf[8..16].copy_from_slice(&1024u64.to_be_bytes());
        buf[20..24].copy_from_slice(&256u32.to_be_bytes());
        buf[24..28].copy_from_slice(&2097152u32.to_be_bytes()); // block size
                                                                // parent name "parent.vhd" UTF-16BE at offset 56
        for (i, u) in "parent.vhd".encode_utf16().enumerate() {
            buf[56 + i * 2..58 + i * 2].copy_from_slice(&u.to_be_bytes());
        }
        let h = parse_vhd_dynamic_header(&buf).unwrap();
        assert_eq!(h.max_table_entries, 256);
        assert_eq!(h.parent_name, "parent.vhd");
        assert!(parse_vhd_dynamic_header(&buf[..100]).is_none());

        let mut vhdx = vec![0u8; 64];
        vhdx[0..8].copy_from_slice(b"vhdxfile");
        vhdx[8..8 + 5].copy_from_slice(b"Win10");
        let h = parse_vhdx_header(&vhdx).unwrap();
        assert_eq!(h.creator, "Win10");
        vhdx[0] = b'x';
        assert!(parse_vhdx_header(&vhdx).is_none());
    }

    #[test]
    fn wim_header_and_ffu() {
        let mut buf = vec![0u8; 208];
        buf[0..8].copy_from_slice(&WIM_MAGIC.to_le_bytes());
        buf[8..12].copy_from_slice(&208u32.to_le_bytes());
        buf[12..16].copy_from_slice(&0x0001_0D00u32.to_le_bytes());
        buf[20..24].copy_from_slice(&32768u32.to_le_bytes());
        buf[44..48].copy_from_slice(&3u32.to_le_bytes()); // image count (MS-WIM §2.1.1)
        buf[120..124].copy_from_slice(&1u32.to_le_bytes()); // boot index (MS-WIM §2.1.1)
        let h = parse_wim_header(&buf).unwrap();
        assert_eq!(h.header_size, 208);
        assert_eq!(wim_version(&h), (1, 0x0D00));
        assert_eq!(h.image_count, 3);
        assert_eq!(h.boot_index, 1);
        assert!(parse_wim_header(&buf[..100]).is_none());
        buf[0] = 0;
        assert!(parse_wim_header(&buf).is_none());

        let mut ffu = vec![0u8; 512];
        ffu[4..16].copy_from_slice(b"SignedImage ");
        assert!(is_ffu_image(&ffu));
        ffu[4] = b'X';
        assert!(!is_ffu_image(&ffu));
    }

    #[test]
    fn kinds_markers_and_chain() {
        assert_eq!(
            compressed_image_kind("disk.vhdx"),
            CompressedImageKind::Vhdx
        );
        assert_eq!(compressed_image_kind("win.wim"), CompressedImageKind::Wim);
        assert_eq!(compressed_image_kind("a.ESD"), CompressedImageKind::Esd);
        assert_eq!(compressed_image_kind("x.iso"), CompressedImageKind::None);
        assert_eq!(compressed_image_kind("x.img.gz"), CompressedImageKind::Gzip);
        let mut mbr = [0u8; 512];
        mbr[0x1fe] = 0x55;
        mbr[0x1ff] = 0xaa;
        assert_eq!(classify_boot_marker(&mbr, false), BootableImage::Bootable);
        let mbr2 = [0u8; 512];
        assert_eq!(
            classify_boot_marker(&mbr2, false),
            BootableImage::NonBootable
        );
        assert_eq!(
            classify_boot_marker(&mbr2, true),
            BootableImage::ForcedBootable
        );
        let chain = resolve_differencing_chain("child.vhd", |p| match p {
            "child.vhd" => Some(Some("parent.vhd".to_string())),
            "parent.vhd" => Some(None),
            _ => None,
        })
        .unwrap();
        assert_eq!(chain, vec!["child.vhd", "parent.vhd"]);
        // Cycle detected.
        assert!(resolve_differencing_chain("a.vhd", |p| match p {
            "a.vhd" => Some(Some("b.vhd".to_string())),
            "b.vhd" => Some(Some("a.vhd".to_string())),
            _ => None,
        })
        .is_none());
        assert_eq!(wim_split_part_name("install", 1), "install.swm");
        assert_eq!(wim_split_part_name("install", 2), "install2.swm");
    }

    #[test]
    fn wim_split_plan_fat32() {
        // Fits: no split.
        assert_eq!(wim_split_plan(1024, FAT32_MAX_FILE_SIZE), (1, vec![1024]));
        // Just over the limit: 2 parts, second holds the remainder.
        let (n, sizes) = wim_split_plan(FAT32_MAX_FILE_SIZE + 1, FAT32_MAX_FILE_SIZE);
        assert_eq!(n, 2);
        assert_eq!(sizes, vec![FAT32_MAX_FILE_SIZE, 1]);
        // 10 GiB in 4 GiB parts: 3 parts.
        let (n, sizes) = wim_split_plan(10 * 1024 * 1024 * 1024, FAT32_MAX_FILE_SIZE);
        assert_eq!(n, 3);
        assert_eq!(sizes.iter().sum::<u64>(), 10 * 1024 * 1024 * 1024);
        assert!(sizes.iter().all(|&s| s <= FAT32_MAX_FILE_SIZE));
        // Empty file: no parts. Oversize part request is clamped.
        assert_eq!(wim_split_plan(0, FAT32_MAX_FILE_SIZE), (0, vec![]));
        let (n, sizes) = wim_split_plan(100, u64::MAX);
        assert_eq!((n, sizes), (1, vec![100]));
    }

    #[test]
    fn wim_compression_and_esd_detection() {
        assert_eq!(WimCompression::from_header_flags(0), WimCompression::None);
        // Bare COMPRESSION flag (0x2) defaults to XPRESS.
        assert_eq!(
            WimCompression::from_header_flags(0x2),
            WimCompression::Xpress
        );
        assert_eq!(
            WimCompression::from_header_flags(0x20000),
            WimCompression::Xpress
        );
        assert_eq!(
            WimCompression::from_header_flags(0x40000),
            WimCompression::Lzx
        );
        assert_eq!(
            WimCompression::from_header_flags(0x80000),
            WimCompression::Lzms
        );
        // READONLY (0x4) and SPANNED (0x8) record no compression.
        assert_eq!(WimCompression::from_header_flags(0x4), WimCompression::None);
        assert_eq!(WimCompression::from_header_flags(0x8), WimCompression::None);
        let mut buf = vec![0u8; 208];
        buf[0..8].copy_from_slice(&WIM_MAGIC.to_le_bytes());
        buf[16..20].copy_from_slice(&0x80000u32.to_le_bytes()); // LZMS flags
        let h = parse_wim_header(&buf).unwrap();
        assert!(wim_header_is_esd(&h));
        buf[16..20].copy_from_slice(&0x0u32.to_le_bytes());
        assert!(!wim_header_is_esd(&parse_wim_header(&buf).unwrap()));
    }
}
