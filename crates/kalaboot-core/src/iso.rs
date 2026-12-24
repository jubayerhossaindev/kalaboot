//! ISO 9660 image analysis (FR-06).
//!
//! Parses the Primary Volume Descriptor, the El Torito boot record and
//! the directory tree (best effort, bounded reads — a corrupt ISO must
//! produce an error, never a crash or an unbounded allocation; NFR-06).
//! Joliet / UDF supplementary descriptors are not parsed yet; ISO 9660
//! names are matched case-insensitively with the `;1` version suffix
//! stripped, which covers the Windows/Linux images KalaBoot v1.0 targets.

use crate::error::KalabootError;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

/// Sector size of an ISO 9660 image.
pub const SECTOR_SIZE: u64 = 2048;

/// Hard caps so a hostile/truncated image cannot force huge allocations.
const MAX_DIR_BYTES: u64 = 64 * 1024 * 1024;
const MAX_DIR_RECORDS: usize = 200_000;
const MAX_WALK_DEPTH: usize = 8;
const MAX_DESCRIPTORS: u64 = 32;

/// Information extracted from an ISO image.
#[derive(Debug, Clone)]
pub struct IsoInfo {
    /// Path to the image file.
    pub path: PathBuf,
    /// File size in bytes.
    pub size_bytes: u64,
    /// SHA-256 hex digest of the whole file — empty from `analyse_iso`
    /// by contract. The digest is computed once, with progress, by the
    /// verify pass (`checksums_file`, started from
    /// `WM_APP_ISO_ANALYSED`); analysing must stay a fast metadata pass
    /// (PVD + El Torito + directory walk) so the UI gets the volume
    /// label and boot flags immediately instead of waiting minutes for
    /// a full-file hash with no feedback.
    pub sha256: String,
    /// `true` when the image looks like a Windows installer
    /// (`sources/install.wim|esd` or root `setup.exe` present).
    pub is_windows: bool,
    /// `true` when an El Torito EFI boot entry or
    /// `efi/boot/bootx64.efi` (etc.) is present.
    pub is_uefi_bootable: bool,
    /// `true` when an El Torito x86 boot entry is present.
    pub is_bios_bootable: bool,
    /// Volume label from the ISO 9660 Primary Volume Descriptor
    /// (`pvd[40..72]`), trimmed. Empty when the image carries no
    /// volume id. This is what Rufus uses as the volume label when
    /// an ISO is selected — the file name is only a fallback.
    pub volume_label: String,
}

/// Analyse an ISO image: parse its descriptors, detect Windows and
/// BIOS/UEFI bootability, and compute its SHA-256.
pub fn analyse_iso(path: &Path) -> Result<IsoInfo, KalabootError> {
    let mut file = File::open(path).map_err(|e| crate::error::io_with_path(e, path))?;
    let size_bytes = file
        .metadata()
        .map_err(|e| crate::error::io_with_path(e, path))?
        .len();
    if size_bytes < SECTOR_SIZE * 17 {
        return Err(KalabootError::IsoParse(format!(
            "file too small to be an ISO 9660 image ({} bytes)",
            size_bytes
        )));
    }

    // --- Primary Volume Descriptor (sector 16) ---
    let pvd = read_sector(&mut file, 16)?;
    if pvd[0] != 1 || &pvd[1..6] != b"CD001" {
        return Err(KalabootError::IsoParse(
            "no ISO 9660 primary volume descriptor at sector 16".to_string(),
        ));
    }
    let _system_id = ascii_field(&pvd[8..40]);
    let volume_label = ascii_field(&pvd[40..72]);

    // Root directory record lives at offset 156 of the PVD.
    let root_len = pvd[156] as usize;
    if root_len < 34 {
        return Err(KalabootError::IsoParse(
            "primary volume descriptor has no root directory record".to_string(),
        ));
    }
    let root_extent = le_u32(&pvd[158..162]);
    let root_size = le_u32(&pvd[166..170]);

    // --- El Torito boot record (scan volume descriptors) ---
    let mut el_torito: Option<(bool, bool)> = None; // (bios, uefi)
    for sector in 17..17 + MAX_DESCRIPTORS {
        let desc = read_sector(&mut file, sector)?;
        match desc[0] {
            0 => {
                if &desc[7..30] == b"EL TORITO SPECIFICATION" {
                    let catalog_lba = le_u32(&desc[0x47..0x4b]);
                    el_torito = Some(read_boot_catalog(&mut file, catalog_lba)?);
                }
            }
            255 => break, // volume descriptor set terminator
            _ => {}
        }
    }
    let (bios_bootable, mut uefi_bootable) = el_torito.unwrap_or((false, false));

    // --- Directory walk: Windows + UEFI boot file markers ---
    let has_setup_exe = path_exists(&mut file, root_extent, root_size, &["setup.exe"])?;
    let has_install_wim = path_exists(
        &mut file,
        root_extent,
        root_size,
        &["sources", "install.wim"],
    )? || path_exists(
        &mut file,
        root_extent,
        root_size,
        &["sources", "install.esd"],
    )?;
    let has_efi_boot = path_exists(
        &mut file,
        root_extent,
        root_size,
        &["efi", "boot", "bootx64.efi"],
    )? || path_exists(
        &mut file,
        root_extent,
        root_size,
        &["efi", "boot", "bootia32.efi"],
    )? || path_exists(
        &mut file,
        root_extent,
        root_size,
        &["efi", "boot", "bootaa64.efi"],
    )?;
    if has_efi_boot {
        uefi_bootable = true;
    }

    // No full-file hash here: hashing a 5–7 GB ISO takes minutes on a
    // slow drive, and this function runs before the UI may show the
    // volume label or start the verify worker — the user would see
    // "Verifying SHA-256…" at 0% with no progress at all. The verify
    // pass (`checksums_file`) computes SHA-256 (plus MD5/SHA-1/SHA-512)
    // in one streaming pass, with progress.
    Ok(IsoInfo {
        path: path.to_path_buf(),
        size_bytes,
        sha256: String::new(),
        is_windows: has_setup_exe || has_install_wim,
        is_uefi_bootable: uefi_bootable,
        is_bios_bootable: bios_bootable,
        volume_label,
    })
}

/// One file inside an ISO image, for ISO (file-copy) mode.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IsoFileEntry {
    /// Path inside the ISO, `/`-separated (e.g. `sources/install.wim`).
    pub path: String,
    /// Start sector (2048-byte units) of the file data.
    pub extent: u64,
    /// File size in bytes.
    pub size: u64,
}

/// List every file in the ISO directory tree (ISO mode needs the full
/// file list to copy files onto the formatted target). Directories are
/// not returned — only files, in directory-walk order. Bounded by the
/// same caps as the rest of this module (`MAX_DIR_RECORDS`,
/// `MAX_WALK_DEPTH`).
pub fn list_iso_files(path: &Path) -> Result<Vec<IsoFileEntry>, KalabootError> {
    let mut file = File::open(path).map_err(|e| crate::error::io_with_path(e, path))?;
    let size_bytes = file
        .metadata()
        .map_err(|e| crate::error::io_with_path(e, path))?
        .len();
    if size_bytes < SECTOR_SIZE * 17 {
        return Err(KalabootError::IsoParse(format!(
            "file too small to be an ISO 9660 image ({} bytes)",
            size_bytes
        )));
    }
    let pvd = read_sector(&mut file, 16)?;
    if pvd[0] != 1 || &pvd[1..6] != b"CD001" {
        return Err(KalabootError::IsoParse(
            "no ISO 9660 primary volume descriptor at sector 16".to_string(),
        ));
    }
    let root_len = pvd[156] as usize;
    if root_len < 34 {
        return Err(KalabootError::IsoParse(
            "primary volume descriptor has no root directory record".to_string(),
        ));
    }
    let root_extent = le_u32(&pvd[158..162]);
    let root_size = le_u32(&pvd[166..170]);
    let mut out = Vec::new();
    walk_dir(
        &mut file,
        u64::from(root_extent),
        u64::from(root_size),
        String::new(),
        0,
        &mut out,
    )?;
    Ok(out)
}

fn walk_dir(
    file: &mut File,
    extent: u64,
    size: u64,
    prefix: String,
    depth: usize,
    out: &mut Vec<IsoFileEntry>,
) -> Result<(), KalabootError> {
    if depth > MAX_WALK_DEPTH || out.len() > MAX_DIR_RECORDS {
        return Ok(());
    }
    for entry in read_dir_entries(file, extent, size)? {
        if entry.is_dir {
            let child_prefix = if prefix.is_empty() {
                entry.name.clone()
            } else {
                format!("{}/{}", prefix, entry.name)
            };
            walk_dir(file, entry.extent, entry.size, child_prefix, depth + 1, out)?;
        } else {
            let path = if prefix.is_empty() {
                entry.name.clone()
            } else {
                format!("{}/{}", prefix, entry.name)
            };
            out.push(IsoFileEntry {
                path,
                extent: entry.extent,
                size: entry.size,
            });
        }
    }
    Ok(())
}

/// One directory record from an ISO directory extent.
struct DirEntry {
    name: String,
    extent: u64,
    size: u64,
    is_dir: bool,
}

/// Read all records of one directory extent. Corrupt records stop the
/// scan of that directory (never a crash, never an unbounded read).
fn read_dir_entries(
    file: &mut File,
    extent: u64,
    size: u64,
) -> Result<Vec<DirEntry>, KalabootError> {
    if size == 0 || size > MAX_DIR_BYTES {
        return Ok(Vec::new());
    }
    let mut data = vec![0u8; size as usize];
    file.seek(SeekFrom::Start(extent * SECTOR_SIZE))
        .map_err(KalabootError::Io)?;
    file.read_exact(&mut data)
        .map_err(|_| KalabootError::IsoParse("truncated ISO directory data".to_string()))?;

    let mut entries = Vec::new();
    let mut offset = 0usize;
    let mut records = 0usize;
    while offset < data.len() {
        let rec_len = data[offset] as usize;
        if rec_len == 0 {
            // Padding to the next sector boundary.
            offset = (offset / SECTOR_SIZE as usize + 1) * SECTOR_SIZE as usize;
            continue;
        }
        if rec_len < 34 || offset + rec_len > data.len() {
            break; // corrupt record: stop this directory, do not crash
        }
        records += 1;
        if records > MAX_DIR_RECORDS {
            break;
        }
        let rec = &data[offset..offset + rec_len];
        let entry_extent = u64::from(le_u32(&rec[2..6]));
        let entry_size = u64::from(le_u32(&rec[10..14]));
        let flags = rec[25];
        let name_len = rec[32] as usize;
        if name_len > 0 && 33 + name_len <= rec.len() {
            let raw_name = &rec[33..33 + name_len];
            // Skip "." (0x00) and ".." (0x01) entries, and any entry
            // whose name contains a NUL byte: a NUL can never occur
            // in a real ISO 9660 name, and yielding it would hand
            // callers a path that cannot name a file on any OS.
            if !(name_len == 1 && (raw_name[0] == 0x00 || raw_name[0] == 0x01))
                && !raw_name.contains(&0)
            {
                entries.push(DirEntry {
                    name: iso_name(raw_name),
                    extent: entry_extent,
                    size: entry_size,
                    is_dir: flags & 0x02 != 0,
                });
            }
        }
        offset += rec_len;
    }
    Ok(entries)
}
fn read_sector(file: &mut File, sector: u64) -> Result<[u8; SECTOR_SIZE as usize], KalabootError> {
    let mut buf = [0u8; SECTOR_SIZE as usize];
    file.seek(SeekFrom::Start(sector * SECTOR_SIZE))
        .map_err(KalabootError::Io)?;
    file.read_exact(&mut buf)
        .map_err(|_| KalabootError::IsoParse(format!("truncated ISO at sector {sector}")))?;
    Ok(buf)
}

/// Read the El Torito boot catalog at `catalog_lba`.
/// Returns `(bios_bootable, uefi_bootable)`.
fn read_boot_catalog(file: &mut File, catalog_lba: u32) -> Result<(bool, bool), KalabootError> {
    let catalog = read_sector(file, u64::from(catalog_lba))?;
    // Validation entry (32 bytes): [0]=0x01, [1]=platform (0x00 x86,
    // 0xEF EFI), [28..30]=0x55AA id.
    if catalog[0] != 0x01 {
        return Err(KalabootError::IsoParse(
            "El Torito boot catalog validation entry is invalid".to_string(),
        ));
    }
    let platform = catalog[1];
    // Default entry at offset 32: [0]=0x88 when bootable.
    let default_entry = &catalog[32..64];
    let bootable = default_entry[0] == 0x88;
    let bios = bootable && platform == 0x00;
    let uefi = bootable && platform == 0xEF;
    Ok((bios, uefi))
}

/// Does `components` (e.g. `["sources", "install.wim"]`) exist in the
/// ISO directory tree, starting at the given root directory extent?
fn path_exists(
    file: &mut File,
    root_extent: u32,
    root_size: u32,
    components: &[&str],
) -> Result<bool, KalabootError> {
    let mut extent = u64::from(root_extent);
    let mut size = u64::from(root_size);
    for (depth, component) in components.iter().enumerate() {
        let last = depth == components.len() - 1;
        match find_in_dir(file, extent, size, component, !last)? {
            Some((child_extent, child_size)) => {
                extent = child_extent;
                size = child_size;
            }
            None => return Ok(false),
        }
        if depth >= MAX_WALK_DEPTH {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Scan one directory extent for `name`; returns the entry's
/// `(extent, size)` when found. When `want_dir` is set, only directory
/// entries match.
fn find_in_dir(
    file: &mut File,
    extent: u64,
    size: u64,
    name: &str,
    want_dir: bool,
) -> Result<Option<(u64, u64)>, KalabootError> {
    for entry in read_dir_entries(file, extent, size)? {
        if entry.name.eq_ignore_ascii_case(name) {
            if want_dir == entry.is_dir || (!want_dir && !entry.is_dir) {
                return Ok(Some((entry.extent, entry.size)));
            }
            // Name matches but the wrong kind (file vs dir).
            if want_dir != entry.is_dir {
                return Ok(None);
            }
        }
    }
    Ok(None)
}

/// ISO 9660 file name: strip the `;1` version suffix, keep the rest.
fn iso_name(raw: &[u8]) -> String {
    let s = String::from_utf8_lossy(raw);
    match s.find(';') {
        Some(i) => s[..i].to_string(),
        None => s.into_owned(),
    }
}

fn ascii_field(bytes: &[u8]) -> String {
    // ISO 9660 text fields are space-padded; synthetic/test images
    // may pad with NULs instead — trim both, plus any whitespace.
    String::from_utf8_lossy(bytes)
        .trim_matches(|c: char| c == '\0' || c.is_whitespace())
        .to_string()
}

fn le_u32(bytes: &[u8]) -> u32 {
    u32::from_le_bytes(bytes.try_into().unwrap_or([0; 4]))
}

#[cfg(test)]
pub(crate) mod test_iso {
    use super::SECTOR_SIZE;
    /// Build a minimal synthetic ISO in memory:
    /// PVD (sector 16) + El Torito boot record (17) + terminator (18)
    /// + boot catalog (19) + root dir (20) + setup.exe (21)
    /// + sources/ (22) + efi/ (23) + efi/boot/ (24).
    pub(crate) fn build_test_iso() -> Vec<u8> {
        let mut iso = vec![0u8; 26 * SECTOR_SIZE as usize];

        // --- sector 16: Primary Volume Descriptor ---
        let pvd = &mut iso[16 * SECTOR_SIZE as usize..17 * SECTOR_SIZE as usize];
        pvd[0] = 1;
        pvd[1..6].copy_from_slice(b"CD001");
        pvd[6] = 1;
        pvd[8..8 + 16].copy_from_slice(b"KALABOOT-TEST   ");
        pvd[40..40 + 7].copy_from_slice(b"TESTVOL");
        // Root directory record at offset 156: extent 20, size 2048.
        let root = dir_record(&[0x00], 20, SECTOR_SIZE as u32, true);
        pvd[156..156 + root.len()].copy_from_slice(&root);

        // --- sector 17: Boot Record Volume Descriptor (El Torito) ---
        let brvd = &mut iso[17 * SECTOR_SIZE as usize..18 * SECTOR_SIZE as usize];
        brvd[0] = 0;
        brvd[1..6].copy_from_slice(b"CD001");
        brvd[6] = 1;
        brvd[7..30].copy_from_slice(b"EL TORITO SPECIFICATION");
        brvd[0x47..0x4b].copy_from_slice(&19u32.to_le_bytes());

        // --- sector 18: terminator ---
        iso[18 * SECTOR_SIZE as usize] = 255;
        iso[18 * SECTOR_SIZE as usize + 1..18 * SECTOR_SIZE as usize + 6].copy_from_slice(b"CD001");

        // --- sector 19: boot catalog ---
        let cat = &mut iso[19 * SECTOR_SIZE as usize..20 * SECTOR_SIZE as usize];
        cat[0] = 0x01; // validation entry
        cat[1] = 0x00; // platform: x86
        cat[28] = 0x55;
        cat[29] = 0xAA;
        cat[32] = 0x88; // default entry: bootable
        cat[33] = 0x00; // media type: no emulation
        cat[36] = 0x00; // system type

        // --- sector 20: root directory ---
        write_dir(
            &mut iso,
            20,
            &[
                dir_record(b"SETUP.EXE;1", 21, 4, false),
                dir_record(b"SOURCES", 22, SECTOR_SIZE as u32, true),
                dir_record(b"EFI", 23, SECTOR_SIZE as u32, true),
            ],
        );
        // --- sector 22: sources/ ---
        write_dir(&mut iso, 22, &[dir_record(b"INSTALL.WIM;1", 25, 8, false)]);
        // --- sector 23: efi/ ---
        write_dir(
            &mut iso,
            23,
            &[dir_record(b"BOOT", 24, SECTOR_SIZE as u32, true)],
        );
        // --- sector 24: efi/boot/ ---
        write_dir(&mut iso, 24, &[dir_record(b"BOOTX64.EFI;1", 25, 8, false)]);
        iso
    }

    pub(crate) fn dir_record(name: &[u8], extent: u32, size: u32, is_dir: bool) -> Vec<u8> {
        let len = 33 + name.len() + if name.len().is_multiple_of(2) { 1 } else { 0 };
        let mut rec = vec![0u8; len];
        rec[0] = len as u8;
        rec[2..6].copy_from_slice(&extent.to_le_bytes());
        rec[6..10].copy_from_slice(&extent.to_be_bytes());
        rec[10..14].copy_from_slice(&size.to_le_bytes());
        rec[14..18].copy_from_slice(&size.to_be_bytes());
        rec[25] = if is_dir { 0x02 } else { 0x00 };
        rec[32] = name.len() as u8;
        rec[33..33 + name.len()].copy_from_slice(name);
        rec
    }

    pub(crate) fn write_dir(iso: &mut [u8], sector: usize, records: &[Vec<u8>]) {
        let base = sector * SECTOR_SIZE as usize;
        let mut off = base;
        let dot = dir_record(&[0x00], sector as u32, SECTOR_SIZE as u32, true);
        let dotdot = dir_record(&[0x01], sector as u32, SECTOR_SIZE as u32, true);
        for rec in std::iter::once(&dot)
            .chain(std::iter::once(&dotdot))
            .chain(records.iter())
        {
            iso[off..off + rec.len()].copy_from_slice(rec);
            off += rec.len();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn analyse_synthetic_windows_iso() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.iso");
        std::fs::write(&path, test_iso::build_test_iso()).unwrap();
        let info = analyse_iso(&path).unwrap();
        assert_eq!(info.size_bytes, 26 * SECTOR_SIZE);
        assert!(info.is_windows, "setup.exe + install.wim present");
        assert_eq!(
            info.volume_label, "TESTVOL",
            "PVD volume id (sector 16, bytes 40..72) must survive as volume_label"
        );
        assert!(info.is_bios_bootable, "El Torito x86 boot entry");
        assert!(info.is_uefi_bootable, "efi/boot/bootx64.efi present");
        // analyse_iso is a fast metadata pass: it must NOT hash the
        // whole file (the verify pass does that, with progress), so
        // the digest field stays empty here by contract.
        assert!(
            info.sha256.is_empty(),
            "analyse_iso must not hash the file — the verify pass computes SHA-256"
        );
    }

    #[test]
    fn list_iso_files_walks_the_tree() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.iso");
        std::fs::write(&path, test_iso::build_test_iso()).unwrap();
        let files = list_iso_files(&path).unwrap();
        let names: Vec<&str> = files.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(
            names,
            ["SETUP.EXE", "SOURCES/INSTALL.WIM", "EFI/BOOT/BOOTX64.EFI"]
        );
        assert_eq!(files[0].size, 4);
        assert_eq!(files[1].size, 8);
    }

    #[test]
    fn non_iso_file_is_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("not-an-iso.bin");
        std::fs::write(&path, vec![0u8; 64 * 1024]).unwrap();
        let err = analyse_iso(&path).unwrap_err();
        assert!(matches!(err, KalabootError::IsoParse(_)));
    }

    #[test]
    fn truncated_file_is_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("tiny.iso");
        std::fs::write(&path, b"CD001").unwrap();
        assert!(matches!(
            analyse_iso(&path).unwrap_err(),
            KalabootError::IsoParse(_)
        ));
    }

    #[test]
    fn missing_file_is_io_error() {
        let err = analyse_iso(Path::new("/tmp/kalaboot-does-not-exist-12345.iso")).unwrap_err();
        assert!(matches!(err, KalabootError::Io(_)));
    }

    #[test]
    fn empty_file_is_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("empty.iso");
        std::fs::write(&path, b"").unwrap();
        assert!(matches!(
            analyse_iso(&path).unwrap_err(),
            KalabootError::IsoParse(_)
        ));
    }

    #[test]
    fn iso_truncated_after_pvd_is_rejected() {
        // Valid PVD (sector 16) but the file ends there: sector 17
        // cannot be read, so the descriptor scan must fail, not panic.
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("cut.iso");
        let mut iso = test_iso::build_test_iso();
        iso.truncate(17 * SECTOR_SIZE as usize);
        std::fs::write(&path, iso).unwrap();
        assert!(matches!(
            analyse_iso(&path).unwrap_err(),
            KalabootError::IsoParse(_)
        ));
    }

    #[test]
    fn iso_with_bad_el_torito_catalog_is_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("badcat.iso");
        let mut iso = test_iso::build_test_iso();
        // Boot catalog validation entry type must be 0x01.
        iso[19 * SECTOR_SIZE as usize] = 0x00;
        std::fs::write(&path, iso).unwrap();
        assert!(matches!(
            analyse_iso(&path).unwrap_err(),
            KalabootError::IsoParse(_)
        ));
    }

    #[test]
    fn iso_with_root_dir_beyond_eof_is_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("baddir.iso");
        let mut iso = test_iso::build_test_iso();
        // Root directory record extent (PVD offset 158..162) -> sector
        // 1000, past the end of the file: directory read must fail.
        let pvd = 16 * SECTOR_SIZE as usize;
        iso[pvd + 158..pvd + 162].copy_from_slice(&1000u32.to_le_bytes());
        std::fs::write(&path, iso).unwrap();
        assert!(matches!(
            analyse_iso(&path).unwrap_err(),
            KalabootError::IsoParse(_)
        ));
    }
}
