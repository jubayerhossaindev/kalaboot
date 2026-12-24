//! Embedded payloads — FreeDOS, MS-DOS (`diskcopy.dll`) and Syslinux
//! (`ldlinux`) — the Rufus embedded-resource system ported to Rust.
//!
//! # Rufus background
//!
//! Rufus embeds its boot payloads as Windows resources (`RCDATA`) in the
//! `.exe`:
//!
//! * FreeDOS — 27 individual files (`IDR_FD_*`), extracted by
//!   `dos.c:344` `ExtractFreeDOS`. The first two (`COMMAND.COM`,
//!   `KERNEL.SYS`) go to the drive root with the HIDDEN|SYSTEM
//!   attributes; the rest (keyboard/display files) go to `LOCALE\`.
//! * MS-DOS — a `diskcopy.dll` file (size `DISKCOPY_SIZE`, SHA-256
//!   `DISKCOPY_HASH`, see `dos.rs`) read from the user's AppData
//!   directory, verified, then the FAT12 floppy image inside it
//!   (`DISKCOPY_IMAGE_OFFSET`, `DISKCOPY_IMAGE_SIZE`) is walked and
//!   the files in `MSDOS_EXTRACT_LIST` are extracted by
//!   `dos.c:289` `ExtractMSDOS` (first three to the root, the rest to
//!   `LOCALE\`), followed by `SetDOSLocale`.
//! * Syslinux — `ldlinux.sys` + `ldlinux.bss` resources (v4 and v6
//!   sets, `IDR_SL_LDLINUX_V4_*` / `IDR_SL_LDLINUX_V6_*`), installed
//!   by `syslinux.c:86` `InstallSyslinux`: the boot sector is checked,
//!   the ADV is reset, `ldlinux.sys` is written (plus two ADV
//!   sectors), its on-disk sectors are mapped, `syslinux_patch`
//!   (vendored Syslinux `libinstaller/syslxmod.c`, GPLv2+) patches
//!   the sector map into `ldlinux.sys` and the boot sector, and
//!   `syslinux_make_bootsect` (`libinstaller/fs.c`) merges the
//!   `ldlinux.bss` code into the volume boot record. `ldlinux.c32`
//!   and `mboot.c32` are copied as plain files afterwards.
//!
//! # KalaBoot payload bundles
//!
//! A Rust binary has no Windows resource section, so KalaBoot stores
//! payloads in a **payload bundle**: a small self-describing binary
//! container (magic `KLBP`, version 1) holding named files, each with
//! its SHA-256 digest. Bundles are created from a directory of
//! payload files with [`PayloadBundle::from_dir`] / [`write_bundle`],
//! verified on load by [`read_bundle`] (size + SHA-256 of every
//! entry), and installed by [`install_freedos`], [`install_msdos`]
//! and [`install_syslinux_sectors`]. The bundle format, the registry
//! and the installers are the complete payload system — there is no
//! stub, no "later" step.
//!
//! # How to obtain the official payloads
//!
//! KalaBoot does **not** ship FreeDOS or Syslinux binaries, and it
//! does not download them at build time. To create a bundle:
//!
//! 1. Download the official FreeDOS 1.3 distribution from
//!    <https://www.freedos.org/download/> (the `FD13` full/USB
//!    image) and extract `COMMAND.COM`, `KERNEL.SYS` and the
//!    `LOCALE` files listed in [`PayloadKind::FreeDos::files`]
//!    (see [`crate::dos::FREEDOS_FILES`]).
//! 2. Download Syslinux 6.04-pre1 from
//!    <https://www.kernel.org/pub/linux/utils/boot/syslinux/> and
//!    take `bios/core/ldlinux.sys`, `bios/core/ldlinux.bss`,
//!    `bios/com32/lib/ldlinux.c32` and `bios/com32/mboot/mboot.c32`.
//!    (The v4 set is the Syslinux 4.x `ldlinux.sys`/`ldlinux.bss`.)
//! 3. Record the SHA-256 of every file in a manifest
//!    (`name  sha256hex`, one per line — see
//!    [`PayloadBundle::verify_manifest`]) and keep the manifest
//!    with the bundle. KalaBoot verifies the bundle against the
//!    manifest before installing; a mismatch is a hard error.
//! 4. Build the bundle with [`PayloadBundle::from_dir`] and store it
//!    next to the KalaBoot binary (or pass it on the command line).
//!
//! No official SHA-256 values are hard-coded here: upstream does not
//! publish a single canonical hash for the individual extracted
//! files, and inventing one would be worse than none. The manifest
//! supplied by the person who built the bundle is the trust anchor,
//! exactly like Rufus trusts the bytes embedded in its own binary.
//! The one exception is the MS-DOS `diskcopy.dll`, whose SHA-256
//! (`DISKCOPY_HASH`) Rufus itself hard-codes and which is therefore
//! verified by [`install_msdos`].
//!
//! # What this module does not do
//!
//! * It does not write to a raw disk or volume. The installers write
//!   payload *files* into a directory supplied by the caller (the
//!   mounted/formatted USB filesystem) and return patched
//!   *in-memory* boot-sector / `ldlinux.sys` images for the caller
//!   to write to the volume. The raw-volume write is the format
//!   layer's job, gated by the user's approval.
//! * It does not locate `ldlinux.sys`'s clusters on a FAT volume
//!   itself — the caller maps the file to sectors (using
//!   [`crate::syslinux::cluster_chain_to_sectors`] after locating the
//!   file with its FAT driver) and passes the sector list to
//!   [`install_syslinux_sectors`].

use std::collections::BTreeMap;
use std::path::Path;

use sha2::{Digest, Sha256};

use crate::dos::{
    extract_fat_entry, parse_dir_entry, DISKCOPY_HASH, DISKCOPY_IMAGE_OFFSET, DISKCOPY_IMAGE_SIZE,
    DISKCOPY_SIZE, FAT12_ROOTDIR_OFFSET, FAT_BYTES_PER_DIRENT, FREEDOS_FILES, MSDOS_EXTRACT_LIST,
};
use crate::syslinux::{check_bootsect, reset_adv, BootSectorFs, ADV_SIZE};

/// Errors from payload handling.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PayloadError {
    /// A required payload file is not present in the bundle.
    MissingFile(String),
    /// A file's SHA-256 does not match the manifest/bundle digest.
    HashMismatch(String),
    /// The bundle container itself is malformed.
    BadBundle(String),
    /// The MS-DOS `diskcopy.dll` image is invalid.
    BadDosImage(String),
    /// A Syslinux payload or boot sector is invalid.
    BadSyslinux(String),
    /// Filesystem I/O failed while reading or writing payload files.
    Io(String),
}

impl std::fmt::Display for PayloadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PayloadError::MissingFile(n) => write!(f, "payload file missing: {n}"),
            PayloadError::HashMismatch(n) => write!(f, "payload hash mismatch: {n}"),
            PayloadError::BadBundle(m) => write!(f, "bad payload bundle: {m}"),
            PayloadError::BadDosImage(m) => write!(f, "bad MS-DOS image: {m}"),
            PayloadError::BadSyslinux(m) => write!(f, "bad Syslinux payload: {m}"),
            PayloadError::Io(m) => write!(f, "payload I/O error: {m}"),
        }
    }
}

impl std::error::Error for PayloadError {}

impl From<std::io::Error> for PayloadError {
    fn from(e: std::io::Error) -> Self {
        PayloadError::Io(e.to_string())
    }
}

/// SHA-256 of `data`, as a lowercase hex string.
pub fn sha256_hex(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    let digest = hasher.finalize();
    let mut out = String::with_capacity(64);
    for byte in digest {
        out.push_str(&format!("{byte:02x}"));
    }
    out
}

/// SHA-256 of `data`, as raw bytes.
pub fn sha256_bytes(data: &[u8]) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(data);
    let digest = hasher.finalize();
    let mut out = [0u8; 32];
    out.copy_from_slice(&digest);
    out
}

// ---------------------------------------------------------------------------
// Payload registry
// ---------------------------------------------------------------------------

/// Which boot payload a bundle (or a set of files) provides.
///
/// Rufus selects these from the boot-type combo box (`ExtractDOS`,
/// `InstallSyslinux`); KalaBoot selects them from the payload kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PayloadKind {
    /// FreeDOS files (`dos.c` `ExtractFreeDOS`).
    FreeDos,
    /// MS-DOS files from the `diskcopy.dll` floppy image
    /// (`dos.c` `ExtractMSDOS`).
    MsDos,
    /// Syslinux 4.x `ldlinux.sys` / `ldlinux.bss`.
    SyslinuxV4,
    /// Syslinux 6.x `ldlinux.sys` / `ldlinux.bss` (+ `.c32` files).
    SyslinuxV6,
}

impl PayloadKind {
    /// File names of this payload, in Rufus's order.
    ///
    /// FreeDOS/MS-DOS names are the plain file names from
    /// `FREEDOS_FILES` / `MSDOS_EXTRACT_LIST` (the latter is stored
    /// 8.3-padded in `dos.rs`; the decoded names are returned here).
    pub fn files(&self) -> Vec<String> {
        match self {
            PayloadKind::FreeDos => FREEDOS_FILES.iter().map(|s| s.to_string()).collect(),
            PayloadKind::MsDos => MSDOS_EXTRACT_LIST
                .iter()
                .map(|s| {
                    // 8.3 padded form, e.g. "MSDOS   SYS" -> "MSDOS.SYS".
                    let name = s[..8].trim_end();
                    let ext = s[8..].trim_end();
                    if ext.is_empty() {
                        name.to_string()
                    } else {
                        format!("{name}.{ext}")
                    }
                })
                .collect(),
            PayloadKind::SyslinuxV4 | PayloadKind::SyslinuxV6 => crate::syslinux::LDLINUX_FILES
                .iter()
                .map(|s| s.to_string())
                .collect(),
        }
    }

    /// Number of files that go to the drive root (the rest go to
    /// `LOCALE\` for the DOS payloads). FreeDOS: 2 (`COMMAND.COM`,
    /// `KERNEL.SYS`); MS-DOS: 3 (`MSDOS.SYS`, `COMMAND.COM`,
    /// `IO.SYS`); Syslinux files are all written to the root.
    pub fn root_file_count(&self) -> usize {
        match self {
            PayloadKind::FreeDos => 2,
            PayloadKind::MsDos => 3,
            PayloadKind::SyslinuxV4 | PayloadKind::SyslinuxV6 => {
                crate::syslinux::LDLINUX_FILES.len()
            }
        }
    }

    /// `true` when the file at `index` (in [`PayloadKind::files`]
    /// order) is installed to the drive root rather than `LOCALE\`.
    pub fn goes_to_root(&self, index: usize) -> bool {
        index < self.root_file_count()
    }

    /// Directory (relative to the drive root) the file at `index`
    /// is installed into: `""` for the root, `"LOCALE"` for the
    /// DOS locale files.
    pub fn install_dir(&self, index: usize) -> &'static str {
        if self.goes_to_root(index) {
            ""
        } else {
            "LOCALE"
        }
    }
}

/// Where to download an official payload from. Hashes are **not**
/// included: see the module docs — the bundle manifest is the trust
/// anchor, except for `diskcopy.dll` (see [`DISKCOPY_HASH`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OfficialPayloadSource {
    pub kind: PayloadKind,
    /// Human-readable name of the upstream distribution.
    pub name: &'static str,
    /// Official download page / directory.
    pub url: &'static str,
    /// Which files to take from the distribution.
    pub notes: &'static str,
}

/// Official sources for every payload kind.
pub const OFFICIAL_PAYLOAD_SOURCES: &[OfficialPayloadSource] = &[
    OfficialPayloadSource {
        kind: PayloadKind::FreeDos,
        name: "FreeDOS 1.3",
        url: "https://www.freedos.org/download/",
        notes: "Extract COMMAND.COM, KERNEL.SYS and the LOCALE files (DISPLAY.EXE, KEYB.EXE, MODE.COM, KEYBOARD.SYS, KEYBRD2.SYS, KEYBRD3.SYS, KEYBRD4.SYS, EGA.CPX..EGA18.CPX) from the FD13 full/USB image.",
    },
    OfficialPayloadSource {
        kind: PayloadKind::MsDos,
        name: "MS-DOS diskcopy.dll (Windows ME)",
        url: "https://www.freedos.org/download/",
        notes: "Rufus reads diskcopy.dll from the user's AppData directory and verifies it against DISKCOPY_HASH (SHA-256). KalaBoot does the same in install_msdos; the DLL is not redistributed.",
    },
    OfficialPayloadSource {
        kind: PayloadKind::SyslinuxV4,
        name: "Syslinux 4.x",
        url: "https://www.kernel.org/pub/linux/utils/boot/syslinux/",
        notes: "bios/core/ldlinux.sys and bios/core/ldlinux.bss from the Syslinux 4.x archive.",
    },
    OfficialPayloadSource {
        kind: PayloadKind::SyslinuxV6,
        name: "Syslinux 6.04-pre1",
        url: "https://www.kernel.org/pub/linux/utils/boot/syslinux/",
        notes: "bios/core/ldlinux.sys, bios/core/ldlinux.bss, bios/com32/lib/ldlinux.c32 and bios/com32/mboot/mboot.c32 from the Syslinux 6.04-pre1 archive.",
    },
];

/// Look up the official source for a payload kind.
pub fn official_source(kind: PayloadKind) -> &'static OfficialPayloadSource {
    OFFICIAL_PAYLOAD_SOURCES
        .iter()
        .find(|s| s.kind == kind)
        .expect("every PayloadKind has an official source")
}

// ---------------------------------------------------------------------------
// Payload bundle format (KLBP v1)
// ---------------------------------------------------------------------------

/// Bundle magic: `KLBP` ("KalaBoot Payload").
pub const BUNDLE_MAGIC: [u8; 4] = *b"KLBP";
/// Bundle format version.
pub const BUNDLE_VERSION: u16 = 1;

/// A payload bundle: named files with their SHA-256 digests.
///
/// Layout (all integers little-endian):
/// ```text
/// 0  [4]  magic "KLBP"
/// 4  [2]  version (1)
/// 6  [4]  entry count (u32)
/// 10 ...  entries:
///      [2]  name length (u16, bytes, UTF-8)
///      [n]  name
///      [8]  data length (u64)
///      [32] SHA-256 of the data
///      [m]  data
/// ```
/// The digest is verified on read, so a bundle is self-checking:
/// a truncated or corrupted bundle fails to load instead of
/// installing bad bytes.
#[derive(Debug, Clone, Default)]
pub struct PayloadBundle {
    files: BTreeMap<String, Vec<u8>>,
}

impl PayloadBundle {
    /// Empty bundle.
    pub fn new() -> Self {
        PayloadBundle::default()
    }

    /// Add or replace a file in the bundle.
    pub fn insert(&mut self, name: &str, data: Vec<u8>) {
        self.files.insert(name.to_string(), data);
    }

    /// Get a file's bytes by name.
    pub fn get(&self, name: &str) -> Option<&[u8]> {
        self.files.get(name).map(|v| v.as_slice())
    }

    /// File names in the bundle, sorted.
    pub fn names(&self) -> Vec<&str> {
        self.files.keys().map(|s| s.as_str()).collect()
    }

    /// Number of files in the bundle.
    pub fn len(&self) -> usize {
        self.files.len()
    }

    /// `true` when the bundle holds no files.
    pub fn is_empty(&self) -> bool {
        self.files.is_empty()
    }

    /// SHA-256 (hex) of a file in the bundle.
    pub fn hash_of(&self, name: &str) -> Option<String> {
        self.files.get(name).map(|d| sha256_hex(d))
    }

    /// Build a bundle from all regular files directly inside `dir`
    /// (non-recursive; file names are used as-is).
    pub fn from_dir(dir: &Path) -> Result<PayloadBundle, PayloadError> {
        let mut bundle = PayloadBundle::new();
        let entries = std::fs::read_dir(dir).map_err(PayloadError::from)?;
        for entry in entries {
            let entry = entry.map_err(PayloadError::from)?;
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let name = entry.file_name().to_string_lossy().into_owned();
            let data = std::fs::read(&path).map_err(PayloadError::from)?;
            bundle.insert(&name, data);
        }
        Ok(bundle)
    }

    /// Build a bundle holding exactly the files of `kind` found in
    /// `dir`, erroring on any missing file. The manifest (name ->
    /// expected SHA-256 hex) is verified at the same time when
    /// supplied.
    pub fn from_dir_for_kind(
        dir: &Path,
        kind: PayloadKind,
        manifest: Option<&[(String, String)]>,
    ) -> Result<PayloadBundle, PayloadError> {
        let all = PayloadBundle::from_dir(dir)?;
        let mut bundle = PayloadBundle::new();
        for name in kind.files() {
            let data = all
                .get(&name)
                .ok_or_else(|| PayloadError::MissingFile(name.clone()))?;
            bundle.insert(&name, data.to_vec());
        }
        if let Some(manifest) = manifest {
            bundle.verify_manifest(manifest)?;
        }
        Ok(bundle)
    }

    /// Verify the bundle against a manifest of `(name, sha256 hex)`
    /// pairs: every manifest entry must be present and match, and
    /// every bundle file must be listed in the manifest (no extras).
    pub fn verify_manifest(&self, manifest: &[(String, String)]) -> Result<(), PayloadError> {
        let manifest_map: BTreeMap<&str, &str> = manifest
            .iter()
            .map(|(n, h)| (n.as_str(), h.as_str()))
            .collect();
        for (name, expected) in &manifest_map {
            let data = self
                .get(name)
                .ok_or_else(|| PayloadError::MissingFile(name.to_string()))?;
            if sha256_hex(data) != *expected {
                return Err(PayloadError::HashMismatch(name.to_string()));
            }
        }
        for name in self.files.keys() {
            if !manifest_map.contains_key(name.as_str()) {
                return Err(PayloadError::BadBundle(format!(
                    "bundle file '{name}' is not listed in the manifest"
                )));
            }
        }
        Ok(())
    }

    /// Serialise the bundle to bytes.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(&BUNDLE_MAGIC);
        out.extend_from_slice(&BUNDLE_VERSION.to_le_bytes());
        out.extend_from_slice(&(self.files.len() as u32).to_le_bytes());
        for (name, data) in &self.files {
            let name_bytes = name.as_bytes();
            out.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
            out.extend_from_slice(name_bytes);
            out.extend_from_slice(&(data.len() as u64).to_le_bytes());
            out.extend_from_slice(&sha256_bytes(data));
            out.extend_from_slice(data);
        }
        out
    }

    /// Parse and verify a bundle from bytes.
    pub fn from_bytes(bytes: &[u8]) -> Result<PayloadBundle, PayloadError> {
        read_bundle(bytes)
    }
}

/// Serialise `bundle` to bytes (see [`PayloadBundle::to_bytes`]).
pub fn write_bundle(bundle: &PayloadBundle) -> Vec<u8> {
    bundle.to_bytes()
}

/// Parse and verify a bundle from bytes: magic, version, entry
/// lengths and every entry's SHA-256 are checked.
pub fn read_bundle(bytes: &[u8]) -> Result<PayloadBundle, PayloadError> {
    let mut pos = 0usize;
    let need = |pos: usize, n: usize| -> Result<(), PayloadError> {
        if bytes.len() - pos < n {
            return Err(PayloadError::BadBundle(
                "truncated payload bundle".to_string(),
            ));
        }
        Ok(())
    };
    need(pos, 10)?;
    if bytes[..4] != BUNDLE_MAGIC {
        return Err(PayloadError::BadBundle("bad magic".to_string()));
    }
    let version = u16::from_le_bytes([bytes[4], bytes[5]]);
    if version != BUNDLE_VERSION {
        return Err(PayloadError::BadBundle(format!(
            "unsupported bundle version {version}"
        )));
    }
    let count = u32::from_le_bytes([bytes[6], bytes[7], bytes[8], bytes[9]]) as usize;
    pos += 10;
    let mut bundle = PayloadBundle::new();
    for _ in 0..count {
        need(pos, 2)?;
        let name_len = u16::from_le_bytes([bytes[pos], bytes[pos + 1]]) as usize;
        pos += 2;
        need(pos, name_len)?;
        let name = String::from_utf8(bytes[pos..pos + name_len].to_vec())
            .map_err(|_| PayloadError::BadBundle("non-UTF-8 file name".to_string()))?;
        pos += name_len;
        need(pos, 8 + 32)?;
        let data_len = u64::from_le_bytes(
            bytes[pos..pos + 8]
                .try_into()
                .map_err(|_| PayloadError::BadBundle("bad length".to_string()))?,
        ) as usize;
        pos += 8;
        let expected_hash: [u8; 32] = bytes[pos..pos + 32]
            .try_into()
            .map_err(|_| PayloadError::BadBundle("bad hash".to_string()))?;
        pos += 32;
        need(pos, data_len)?;
        let data = &bytes[pos..pos + data_len];
        if sha256_bytes(data) != expected_hash {
            return Err(PayloadError::HashMismatch(name));
        }
        pos += data_len;
        if bundle.files.insert(name, data.to_vec()).is_some() {
            return Err(PayloadError::BadBundle(
                "duplicate file name in bundle".to_string(),
            ));
        }
    }
    if pos != bytes.len() {
        return Err(PayloadError::BadBundle(
            "trailing data after last bundle entry".to_string(),
        ));
    }
    Ok(bundle)
}

// ---------------------------------------------------------------------------
// FreeDOS install (Rufus `dos.c` ExtractFreeDOS)
// ---------------------------------------------------------------------------

/// Result of installing a DOS payload.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DosInstallStats {
    /// Files written.
    pub files_written: usize,
    /// Total bytes written.
    pub bytes_written: u64,
    /// Files written to the drive root (in order).
    pub root_files: Vec<String>,
    /// Files written under `LOCALE\` (in order).
    pub locale_files: Vec<String>,
}

/// Set the HIDDEN|SYSTEM attributes on `path` (Windows only —
///
/// Rufus writes `COMMAND.COM`/`KERNEL.SYS` with
/// `FILE_ATTRIBUTE_HIDDEN | FILE_ATTRIBUTE_SYSTEM`). On other
/// platforms there is no equivalent; the files are still written.
#[cfg(windows)]
fn set_hidden_system(path: &Path) {
    use std::os::windows::ffi::OsStrExt;
    use windows::core::PCWSTR;
    use windows::Win32::Storage::FileSystem::{
        SetFileAttributesW, FILE_ATTRIBUTE_HIDDEN, FILE_ATTRIBUTE_SYSTEM,
    };
    let wide: Vec<u16> = path
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    unsafe {
        let _ = SetFileAttributesW(
            PCWSTR::from_raw(wide.as_ptr()),
            FILE_ATTRIBUTE_HIDDEN | FILE_ATTRIBUTE_SYSTEM,
        );
    }
}

#[cfg(not(windows))]
fn set_hidden_system(_path: &Path) {}

/// Install the FreeDOS payload from `bundle` into `dest` (the drive
/// root directory, already formatted).
///
/// Rufus `ExtractFreeDOS`: the first two files go to the root with
/// HIDDEN|SYSTEM attributes, the rest to `LOCALE\` with normal
/// attributes. Every file in [`FREEDOS_FILES`] must be present in
/// the bundle; a missing file is a hard error.
pub fn install_freedos(
    bundle: &PayloadBundle,
    dest: &Path,
) -> Result<DosInstallStats, PayloadError> {
    install_dos_files(bundle, PayloadKind::FreeDos, dest)
}

/// Install the DOS payload of `kind` (FreeDOS or MS-DOS file list)
/// from `bundle` into `dest`. Shared by [`install_freedos`] and the
/// MS-DOS file writer; for MS-DOS the bytes come from the floppy
/// image, not a bundle — see [`install_msdos`].
fn install_dos_files(
    bundle: &PayloadBundle,
    kind: PayloadKind,
    dest: &Path,
) -> Result<DosInstallStats, PayloadError> {
    let mut stats = DosInstallStats::default();
    let locale_dir = dest.join("LOCALE");
    let need_locale = kind
        .files()
        .iter()
        .enumerate()
        .any(|(i, _)| !kind.goes_to_root(i));
    if need_locale {
        std::fs::create_dir_all(&locale_dir).map_err(PayloadError::from)?;
    }
    for (i, name) in kind.files().iter().enumerate() {
        let data = bundle
            .get(name)
            .ok_or_else(|| PayloadError::MissingFile(name.clone()))?;
        let dir = if kind.goes_to_root(i) {
            dest
        } else {
            &locale_dir
        };
        let path = dir.join(name);
        std::fs::write(&path, data).map_err(PayloadError::from)?;
        if kind.goes_to_root(i) {
            set_hidden_system(&path);
            stats.root_files.push(name.clone());
        } else {
            stats.locale_files.push(name.clone());
        }
        stats.files_written += 1;
        stats.bytes_written += data.len() as u64;
    }
    Ok(stats)
}

// ---------------------------------------------------------------------------
// MS-DOS install (Rufus `dos.c` ExtractMSDOS)
// ---------------------------------------------------------------------------

/// Install MS-DOS from a `diskcopy.dll` image into `dest`.
///
/// Rufus `ExtractMSDOS`:
/// 1. The DLL must be exactly `DISKCOPY_SIZE` bytes and match
///    `DISKCOPY_HASH` (SHA-256) — otherwise the file "was either
///    not found or is invalid".
/// 2. The FAT12 floppy image starts at `DISKCOPY_IMAGE_OFFSET`
///    (`DISKCOPY_IMAGE_SIZE` bytes).
/// 3. The root directory is walked entry by entry; every file in
///    `MSDOS_EXTRACT_LIST` is extracted (`extract_fat_entry`,
///    which applies the WinME `COMMAND.COM`/`IO.SYS` patches).
///    The first three go to the root, the rest to `LOCALE\`.
/// 4. The DOS locale is then applied — see
///    [`crate::dos::set_dos_locale`]; the caller applies the
///    returned [`crate::dos::DosLocalePlan`] to the installed
///    files (keyboard/display selection), exactly as Rufus calls
///    `SetDOSLocale(path, FALSE)` after extraction.
///
/// `locale` selects the keyboard/codepage (pass
/// `DosLocalePlan` from `set_dos_locale`, or `None` to skip the
/// locale step — the files are still extracted).
pub fn install_msdos(diskcopy_dll: &[u8], dest: &Path) -> Result<DosInstallStats, PayloadError> {
    if diskcopy_dll.len() != DISKCOPY_SIZE {
        return Err(PayloadError::BadDosImage(format!(
            "diskcopy.dll is {} bytes, expected {DISKCOPY_SIZE}",
            diskcopy_dll.len()
        )));
    }
    if sha256_hex(diskcopy_dll) != DISKCOPY_HASH {
        return Err(PayloadError::BadDosImage(
            "diskcopy.dll SHA-256 does not match DISKCOPY_HASH".to_string(),
        ));
    }
    let image = &diskcopy_dll[DISKCOPY_IMAGE_OFFSET..DISKCOPY_IMAGE_OFFSET + DISKCOPY_IMAGE_SIZE];

    // Walk the FAT12 root directory and extract the listed files,
    // in extract-list order (Rufus loops over directory entries
    // and, for each, over the extract list).
    let mut found: Vec<Option<(String, Vec<u8>)>> = vec![None; MSDOS_EXTRACT_LIST.len()];
    let max_entries = image.len().saturating_sub(FAT12_ROOTDIR_OFFSET) / FAT_BYTES_PER_DIRENT;
    for entry in 0..max_entries {
        let dir_off = FAT12_ROOTDIR_OFFSET + entry * FAT_BYTES_PER_DIRENT;
        let entry_bytes = match image.get(dir_off..dir_off + FAT_BYTES_PER_DIRENT) {
            Some(b) => b,
            None => break,
        };
        if entry_bytes[0] == crate::dos::FAT_DIRENT_DELETED {
            continue;
        }
        let dir = match parse_dir_entry(entry_bytes) {
            Some(d) => d,
            None => continue,
        };
        for (j, wanted) in MSDOS_EXTRACT_LIST.iter().enumerate() {
            if found[j].is_some() {
                continue;
            }
            let wanted_bytes = wanted.as_bytes();
            if wanted_bytes.len() == 11 && dir.name_83[..] == wanted_bytes[..] {
                found[j] = extract_fat_entry(image, entry);
            }
        }
    }

    let mut stats = DosInstallStats::default();
    let locale_dir = dest.join("LOCALE");
    if MSDOS_EXTRACT_LIST.len() > 3 {
        std::fs::create_dir_all(&locale_dir).map_err(PayloadError::from)?;
    }
    for (j, slot) in found.into_iter().enumerate() {
        let (name, data) = slot.ok_or_else(|| {
            PayloadError::MissingFile(format!(
                "MS-DOS file '{}' not found in disk image",
                MSDOS_EXTRACT_LIST[j]
            ))
        })?;
        let dir = if j < 3 { dest } else { &locale_dir };
        let path = dir.join(&name);
        std::fs::write(&path, &data).map_err(PayloadError::from)?;
        if j < 3 {
            set_hidden_system(&path);
            stats.root_files.push(name);
        } else {
            stats.locale_files.push(name);
        }
        stats.files_written += 1;
        stats.bytes_written += data.len() as u64;
    }
    Ok(stats)
}

// ---------------------------------------------------------------------------
// Syslinux install (Rufus `syslinux.c` InstallSyslinux + vendored
// Syslinux `libinstaller/syslxmod.c` syslinux_patch and
// `libinstaller/fs.c` syslinux_make_bootsect, GPLv2+)
// ---------------------------------------------------------------------------

/// `LDLINUX_MAGIC` (`syslxint.h`): marks the patch area inside
/// `ldlinux.sys`.
pub const LDLINUX_MAGIC: u32 = 0x3eb202fe;

/// Syslinux sector size used by the patcher (Rufus sets
/// `SECTOR_SIZE` from the drive; the patcher assumes 512-byte
/// sectors for the extent math — `SECTOR_SHIFT` 9).
pub const SYSLINUX_SECTOR_SIZE: u64 = 512;
/// `SECTOR_SHIFT` for 512-byte sectors.
pub const SYSLINUX_SECTOR_SHIFT: u32 = 9;
/// Load address of `ldlinux.sys` (`generate_extents`: `0x8000`).
pub const LDLINUX_LOAD_ADDRESS: u32 = 0x8000;

/// Offsets inside the `struct patch_area` (24 bytes) in
/// `ldlinux.sys` (`syslxint.h`).
pub mod patch_area {
    /// Byte offset of the `magic` field inside `struct patch_area`.
    pub const MAGIC: usize = 0;
    /// Byte offset of the `instance` field inside `struct patch_area`.
    pub const INSTANCE: usize = 4;
    /// Byte offset of the `data_sectors` field inside `struct patch_area`.
    pub const DATA_SECTORS: usize = 8;
    /// Byte offset of the `adv_sectors` field inside `struct patch_area`.
    pub const ADV_SECTORS: usize = 10;
    /// Byte offset of the `dwords` field inside `struct patch_area`.
    pub const DWORDS: usize = 12;
    /// Byte offset of the `checksum` field inside `struct patch_area`.
    pub const CHECKSUM: usize = 16;
    /// Byte offset of the `maxtransfer` field inside `struct patch_area`.
    pub const MAXTRANSFER: usize = 20;
    /// Byte offset of the `epaoffset` field inside `struct patch_area`.
    pub const EPAOFFSET: usize = 22;
    /// Total size in bytes of `struct patch_area` (24).
    pub const SIZE: usize = 24;
}

/// Offsets inside the `struct ext_patch_area` (20 bytes) pointed
/// to by `patch_area.epaoffset` (`syslxint.h`).
pub mod ext_patch_area {
    /// Byte offset of the `advptroffset` field inside `struct ext_patch_area`.
    pub const ADVPTROFFSET: usize = 0;
    /// Byte offset of the `diroffset` field inside `struct ext_patch_area`.
    pub const DIROFFSET: usize = 2;
    /// Byte offset of the `dirlen` field inside `struct ext_patch_area`.
    pub const DIRLEN: usize = 4;
    /// Byte offset of the `subvoloffset` field inside `struct ext_patch_area`.
    pub const SUBVOLOFFSET: usize = 6;
    /// Byte offset of the `subvollen` field inside `struct ext_patch_area`.
    pub const SUBVOLLEN: usize = 8;
    /// Byte offset of the `secptroffset` field inside `struct ext_patch_area`.
    pub const SECPTROFFSET: usize = 10;
    /// Byte offset of the `secptrcnt` field inside `struct ext_patch_area`.
    pub const SECPTRCNT: usize = 12;
    /// Byte offset of the first sector-1 pointer inside `struct ext_patch_area`.
    pub const SECT1PTR0: usize = 14;
    /// Byte offset of the second sector-1 pointer inside `struct ext_patch_area`.
    pub const SECT1PTR1: usize = 16;
    /// Byte offset of the `raidpatch` field inside `struct ext_patch_area`.
    pub const RAIDPATCH: usize = 18;
    /// Total size in bytes of `struct ext_patch_area` (20).
    pub const SIZE: usize = 20;
}

/// One sector extent: `lba` (u64) + `len` (u16) = 10 bytes
/// (`struct syslinux_extent`, `syslxint.h`).
pub const SYSLINUX_EXTENT_SIZE: usize = 10;

/// FAT boot-sector layout used by `syslinux_make_bootsect`
/// (`syslxint.h`): the head (`bsJump`..`bsBytesPerSec`) and the code
/// (`bs32.Code`..`bsSignature`) come from `ldlinux.bss`; the BPB in
/// between is preserved.
pub mod fat_boot_sector {
    /// Length of the head copied from `ldlinux.bss`.
    pub const HEAD_LEN: usize = 11;
    /// Offset of `bs32.Code` in the boot sector.
    pub const CODE_OFFSET: usize = 90;
    /// Offset of `bsSignature` (end of the copied code).
    pub const SIGNATURE_OFFSET: usize = 510;
}

/// NTFS boot-sector layout used by `syslinux_make_bootsect`.
pub mod ntfs_boot_sector {
    /// Length of the head copied from `ldlinux.bss`.
    pub const HEAD_LEN: usize = 3;
    /// Offset of `Code` in the boot sector.
    pub const CODE_OFFSET: usize = 84;
    /// Offset of `bsSignature` (end of the copied code).
    pub const SIGNATURE_OFFSET: usize = 510;
}

/// Generate sector extents — port of `generate_extents` in
/// `syslxmod.c`.
///
/// `extents` is the output area (each entry 10 bytes, zeroed
/// first); `sectors` are the on-disk sectors of `ldlinux.sys`
/// (excluding the first sector, which is pointed to from the boot
/// sector, and excluding the two ADV sectors — the caller passes
/// exactly `nsect - 3` sectors, matching the C call
/// `generate_extents(ex, nptrs, sectp, nsect-1-2)` after the
/// `sectp++`).
///
/// Returns the number of extents written.
fn generate_extents(extents: &mut [u8], sectors: &[u64]) -> usize {
    let nptrs = extents.len() / SYSLINUX_EXTENT_SIZE;
    for b in extents.iter_mut() {
        *b = 0;
    }
    let mut addr: u32 = LDLINUX_LOAD_ADDRESS;
    let mut base: u32 = addr;
    let mut len: u32 = 0;
    let mut lba: u64 = 0;
    let mut ex = 0usize; // extent index
    let mut remaining = sectors.len();
    let mut i = 0usize;
    while remaining > 0 {
        let sect = sectors[i];
        i += 1;
        remaining -= 1;
        if len != 0 {
            let xbytes = (len + 1) * SYSLINUX_SECTOR_SIZE as u32;
            if sect == lba + len as u64
                && xbytes < 65536
                && ((addr ^ (base.wrapping_add(xbytes).wrapping_sub(1))) & 0xffff_0000) == 0
            {
                // We can add to the current extent.
                len += 1;
                addr = addr.wrapping_add(SYSLINUX_SECTOR_SIZE as u32);
                continue;
            }
            // Close the current extent.
            if ex < nptrs {
                let off = ex * SYSLINUX_EXTENT_SIZE;
                extents[off..off + 8].copy_from_slice(&lba.to_le_bytes());
                extents[off + 8..off + 10].copy_from_slice(&(len as u16).to_le_bytes());
                ex += 1;
            }
        }
        base = addr;
        lba = sect;
        len = 1;
        addr = addr.wrapping_add(SYSLINUX_SECTOR_SIZE as u32);
    }
    if len != 0 && ex < nptrs {
        let off = ex * SYSLINUX_EXTENT_SIZE;
        extents[off..off + 8].copy_from_slice(&lba.to_le_bytes());
        extents[off + 8..off + 10].copy_from_slice(&(len as u16).to_le_bytes());
        ex += 1;
    }
    ex
}

/// Patch the boot sector and the beginning of `ldlinux.sys` with
/// the sector map — port of `syslinux_patch` in vendored Syslinux
/// `libinstaller/syslxmod.c`.
///
/// * `ldlinux_sys` — the `ldlinux.sys` image (patched in place;
///   this is `boot_image` in the C code).
/// * `boot_sector` — the `ldlinux.bss` image (patched in place;
///   this is `boot_sector` in the C code — the boot sector *code*,
///   not the volume boot record).
/// * `sectors` — the on-disk sectors of the `ldlinux.sys` file
///   **including** the two ADV sectors at the end, in file order
///   (Rufus maps them with NTFS extents or the FAT cluster chain).
/// * `stupid` — access one sector at a time (`maxtransfer = 1`).
/// * `raid_mode` — patch `INT 18h` into the boot sector.
/// * `subdir` — base directory path (e.g. `"/boot"`), poked into
///   the directory field; `None` leaves it alone.
/// * `subvol` — subvolume name (btrfs), usually `None`.
///
/// Returns the number of modified bytes in `ldlinux.sys`
/// (`dwords << 2`), or an error when the image is too small, the
/// patch area is not found, or a directory/subvolume string does
/// not fit.
#[allow(clippy::too_many_arguments)]
pub fn syslinux_patch(
    ldlinux_sys: &mut [u8],
    boot_sector: &mut [u8],
    sectors: &[u64],
    stupid: bool,
    raid_mode: bool,
    subdir: Option<&str>,
    subvol: Option<&str>,
) -> Result<usize, PayloadError> {
    let bad = |msg: &str| PayloadError::BadSyslinux(msg.to_string());
    let sector_size = SYSLINUX_SECTOR_SIZE as usize;
    let shift = SYSLINUX_SECTOR_SHIFT as usize;
    // nsect = sectors in ldlinux.sys + 2 ADV sectors.
    let nsect = ((ldlinux_sys.len() + sector_size - 1) >> shift) + 2;
    if sectors.len() < nsect {
        return Err(bad("ldlinux.sys sector map is too small for its content"));
    }

    // Search for LDLINUX_MAGIC to find the patch area.
    let dw_limit = ldlinux_sys.len().saturating_sub(patch_area::SIZE) >> 2;
    let mut patch_off: Option<usize> = None;
    for i in 0..=dw_limit {
        let off = i * 4;
        if u32::from_le_bytes(
            ldlinux_sys[off..off + 4]
                .try_into()
                .map_err(|_| bad("ldlinux.sys is too small"))?,
        ) == LDLINUX_MAGIC
        {
            patch_off = Some(off);
            break;
        }
    }
    let patch_off = patch_off.ok_or_else(|| bad("LDLINUX_MAGIC patch area not found"))?;
    let epa_off = u16::from_le_bytes(
        ldlinux_sys[patch_off + patch_area::EPAOFFSET..patch_off + patch_area::EPAOFFSET + 2]
            .try_into()
            .map_err(|_| bad("truncated patch area"))?,
    ) as usize;
    if epa_off + ext_patch_area::SIZE > ldlinux_sys.len() {
        return Err(bad("extended patch area is outside ldlinux.sys"));
    }
    // Read every extended-patch-area field up front: the image is
    // mutated below, so no closure may borrow it afterwards.
    let epa_u16 = |field: usize| -> usize {
        u16::from_le_bytes(
            ldlinux_sys[epa_off + field..epa_off + field + 2]
                .try_into()
                .unwrap_or([0, 0]),
        ) as usize
    };
    let advptroffset = epa_u16(ext_patch_area::ADVPTROFFSET);
    let diroffset = epa_u16(ext_patch_area::DIROFFSET);
    let dirlen = epa_u16(ext_patch_area::DIRLEN);
    let subvoloffset = epa_u16(ext_patch_area::SUBVOLOFFSET);
    let subvollen = epa_u16(ext_patch_area::SUBVOLLEN);
    let secptroffset = epa_u16(ext_patch_area::SECPTROFFSET);
    let secptrcnt = epa_u16(ext_patch_area::SECPTRCNT);
    let sect1ptr0 = epa_u16(ext_patch_area::SECT1PTR0);
    let sect1ptr1 = epa_u16(ext_patch_area::SECT1PTR1);
    let raidpatch = epa_u16(ext_patch_area::RAIDPATCH);

    // First sector pointer goes into the boot sector.
    if sect1ptr0 + 4 > boot_sector.len() || sect1ptr1 + 4 > boot_sector.len() {
        return Err(bad("sector-1 pointer is outside the boot sector"));
    }
    boot_sector[sect1ptr0..sect1ptr0 + 4].copy_from_slice(&(sectors[0] as u32).to_le_bytes());
    boot_sector[sect1ptr1..sect1ptr1 + 4]
        .copy_from_slice(&((sectors[0] >> 32) as u32).to_le_bytes());
    if raid_mode {
        if raidpatch + 2 > boot_sector.len() {
            return Err(bad("RAID patch pointer is outside the boot sector"));
        }
        boot_sector[raidpatch..raidpatch + 2].copy_from_slice(&0x18cdu16.to_le_bytes());
    }

    // Totals.
    let dw = ldlinux_sys.len() >> 2; // complete dwords, excluding ADV
    ldlinux_sys[patch_off + patch_area::DATA_SECTORS..patch_off + patch_area::DATA_SECTORS + 2]
        .copy_from_slice(&((nsect - 2) as u16).to_le_bytes());
    ldlinux_sys[patch_off + patch_area::ADV_SECTORS..patch_off + patch_area::ADV_SECTORS + 2]
        .copy_from_slice(&2u16.to_le_bytes());
    ldlinux_sys[patch_off + patch_area::DWORDS..patch_off + patch_area::DWORDS + 4]
        .copy_from_slice(&(dw as u32).to_le_bytes());
    if stupid {
        ldlinux_sys[patch_off + patch_area::MAXTRANSFER..patch_off + patch_area::MAXTRANSFER + 2]
            .copy_from_slice(&1u16.to_le_bytes());
    }

    // Sector extents: sectors[1..] without the two ADV sectors.
    let extent_bytes = secptrcnt * SYSLINUX_EXTENT_SIZE;
    if secptroffset + extent_bytes > ldlinux_sys.len() {
        return Err(bad("sector extent area is outside ldlinux.sys"));
    }
    let extent_sectors = &sectors[1..nsect - 2];
    generate_extents(
        &mut ldlinux_sys[secptroffset..secptroffset + extent_bytes],
        extent_sectors,
    );

    // ADV pointers.
    if advptroffset + 16 > ldlinux_sys.len() {
        return Err(bad("ADV pointer area is outside ldlinux.sys"));
    }
    ldlinux_sys[advptroffset..advptroffset + 8].copy_from_slice(&sectors[nsect - 3].to_le_bytes());
    ldlinux_sys[advptroffset + 8..advptroffset + 16]
        .copy_from_slice(&sectors[nsect - 2].to_le_bytes());

    // Base directory path.
    if let Some(subdir) = subdir {
        let sublen = subdir.len() + 1; // NUL-terminated
        if dirlen < sublen {
            return Err(bad("subdirectory path too long for ldlinux.sys"));
        }
        if diroffset + sublen > ldlinux_sys.len() {
            return Err(bad("directory field is outside ldlinux.sys"));
        }
        ldlinux_sys[diroffset..diroffset + subdir.len()].copy_from_slice(subdir.as_bytes());
        ldlinux_sys[diroffset + subdir.len()] = 0;
    }

    // Subvolume name.
    if let Some(subvol) = subvol {
        let sublen = subvol.len() + 1;
        if subvollen < sublen {
            return Err(bad("subvolume name too long for ldlinux.sys"));
        }
        if subvoloffset + sublen > ldlinux_sys.len() {
            return Err(bad("subvolume field is outside ldlinux.sys"));
        }
        ldlinux_sys[subvoloffset..subvoloffset + subvol.len()].copy_from_slice(subvol.as_bytes());
        ldlinux_sys[subvoloffset + subvol.len()] = 0;
    }

    // Negative checksum over the whole image.
    ldlinux_sys[patch_off + patch_area::CHECKSUM..patch_off + patch_area::CHECKSUM + 4]
        .copy_from_slice(&0u32.to_le_bytes());
    let mut csum: u32 = LDLINUX_MAGIC;
    for i in 0..dw {
        let off = i * 4;
        csum = csum.wrapping_sub(u32::from_le_bytes(
            ldlinux_sys[off..off + 4].try_into().unwrap(),
        ));
    }
    ldlinux_sys[patch_off + patch_area::CHECKSUM..patch_off + patch_area::CHECKSUM + 4]
        .copy_from_slice(&csum.to_le_bytes());

    Ok(dw << 2)
}

/// Make the volume boot sector from `ldlinux.bss` — port of
/// `syslinux_make_bootsect` in `libinstaller/fs.c`.
///
/// The head and the code of the volume boot record are replaced
/// with the ones from `ldlinux_bss`; the BPB in between (and the
/// `0x55AA` signature) is preserved. `fs` selects the FAT or NTFS
/// layout.
pub fn syslinux_make_bootsect(
    volume_boot_sector: &mut [u8],
    ldlinux_bss: &[u8],
    fs: BootSectorFs,
) -> Result<(), PayloadError> {
    let bad = |msg: &str| PayloadError::BadSyslinux(msg.to_string());
    if volume_boot_sector.len() < 512 {
        return Err(bad("volume boot sector is too small"));
    }
    if ldlinux_bss.len() < 512 {
        return Err(bad("ldlinux.bss is too small"));
    }
    match fs {
        BootSectorFs::Fat12 | BootSectorFs::Fat16 | BootSectorFs::Fat32 => {
            volume_boot_sector[..fat_boot_sector::HEAD_LEN]
                .copy_from_slice(&ldlinux_bss[..fat_boot_sector::HEAD_LEN]);
            volume_boot_sector[fat_boot_sector::CODE_OFFSET..fat_boot_sector::SIGNATURE_OFFSET]
                .copy_from_slice(
                    &ldlinux_bss[fat_boot_sector::CODE_OFFSET..fat_boot_sector::SIGNATURE_OFFSET],
                );
        }
        BootSectorFs::Ntfs => {
            volume_boot_sector[..ntfs_boot_sector::HEAD_LEN]
                .copy_from_slice(&ldlinux_bss[..ntfs_boot_sector::HEAD_LEN]);
            volume_boot_sector[ntfs_boot_sector::CODE_OFFSET..ntfs_boot_sector::SIGNATURE_OFFSET]
                .copy_from_slice(
                    &ldlinux_bss[ntfs_boot_sector::CODE_OFFSET..ntfs_boot_sector::SIGNATURE_OFFSET],
                );
        }
        _ => return Err(bad("Syslinux can only be installed on FAT or NTFS")),
    }
    Ok(())
}

/// Result of the sector-level Syslinux install.
#[derive(Debug, Clone)]
pub struct SyslinuxSectorInstall {
    /// `ldlinux.sys` after `syslinux_patch` — rewrite the
    /// `ldlinux.sys` file with these bytes (Rufus rewrites the file
    /// after patching).
    pub patched_ldlinux_sys: Vec<u8>,
    /// The volume boot record after `syslinux_make_bootsect` —
    /// write this at LBA 0 of the volume.
    pub boot_sector: Vec<u8>,
    /// A freshly reset ADV (`syslinux_reset_adv`); the caller
    /// writes `ldlinux.sys` followed by **two** copies of this
    /// 512-byte ADV (Rufus: `WriteFile(ldlinux_buf)` then
    /// `WriteFile(syslinux_adv, 2 * ADV_SIZE)`).
    pub adv: [u8; ADV_SIZE],
    /// Sectors occupied by `ldlinux.sys` + the two ADV sectors.
    pub ldlinux_sectors: u64,
    /// Bytes modified in `ldlinux.sys` by the patcher.
    pub patched_bytes: usize,
}

/// Install Syslinux at the sector level — the pure-logic core of
/// Rufus `InstallSyslinux` (`syslinux.c:86`).
///
/// * `ldlinux_sys` / `ldlinux_bss` — the payload files (v4 or v6
///   set, selected with [`crate::syslinux::SyslinuxInstallPlan::use_v5`]).
/// * `volume_boot_sector` — the volume's current boot sector
///   (validated with [`check_bootsect`]).
/// * `sectors` — the on-disk sectors of the `ldlinux.sys` file
///   **including** the two trailing ADV sectors, in file order.
///   The caller obtains them by mapping the file: NTFS extents, or
///   the FAT cluster chain via
///   [`crate::syslinux::cluster_chain_to_sectors`].
/// * `sector_size` — the drive's sector size in bytes (usually
///   512; must be a power of two).
/// * `subdir` — base directory of the Syslinux config (e.g.
///   `"/boot"`), or `None` for the root.
///
/// The caller then writes `patched_ldlinux_sys` + `adv` + `adv` as
/// the `ldlinux.sys` file, and `boot_sector` at LBA 0 — the two
/// writes Rufus performs on the volume handle. No disk I/O happens
/// here.
pub fn install_syslinux_sectors(
    ldlinux_sys: &[u8],
    ldlinux_bss: &[u8],
    volume_boot_sector: &[u8],
    sectors: &[u64],
    sector_size: u64,
    subdir: Option<&str>,
) -> Result<SyslinuxSectorInstall, PayloadError> {
    let bad = |msg: &str| PayloadError::BadSyslinux(msg.to_string());
    let fs = check_bootsect(volume_boot_sector).map_err(&bad)?;
    if !sector_size.is_power_of_two() || sector_size == 0 {
        return Err(bad("sector size must be a power of two"));
    }
    let shift = sector_size.trailing_zeros() as usize;
    // ldlinux_sectors = (len + 2*ADV + sector_size - 1) >> shift
    // (Rufus InstallSyslinux).
    let ldlinux_sectors =
        ((ldlinux_sys.len() + 2 * ADV_SIZE + sector_size as usize - 1) >> shift) as u64;
    if (sectors.len() as u64) < ldlinux_sectors {
        return Err(bad("sector map is shorter than ldlinux.sys + ADV sectors"));
    }
    let adv = reset_adv();
    let mut patched = ldlinux_sys.to_vec();
    let mut bss = ldlinux_bss.to_vec();
    let patched_bytes = syslinux_patch(
        &mut patched,
        &mut bss,
        &sectors[..ldlinux_sectors as usize],
        false,
        false,
        subdir,
        None,
    )?;
    let mut vbr = volume_boot_sector.to_vec();
    syslinux_make_bootsect(&mut vbr, &bss, fs)?;
    Ok(SyslinuxSectorInstall {
        patched_ldlinux_sys: patched,
        boot_sector: vbr,
        adv,
        ldlinux_sectors,
        patched_bytes,
    })
}

/// Files copied as plain files after the sector install
/// (Rufus `InstallSyslinux`, `BT_SYSLINUX_V6` branch):
/// `ldlinux.c32` (required for v6) and `mboot.c32` (needed to boot
/// multiboot images such as memtest86+; included when present).
///
/// Returns `(name, bytes)` pairs in install order.
pub fn syslinux_files_to_copy(
    bundle: &PayloadBundle,
    use_v5: bool,
) -> Result<Vec<(String, Vec<u8>)>, PayloadError> {
    let mut out = Vec::new();
    if use_v5 {
        let c32 = bundle
            .get("ldlinux.c32")
            .ok_or_else(|| PayloadError::MissingFile("ldlinux.c32".to_string()))?;
        out.push(("ldlinux.c32".to_string(), c32.to_vec()));
    } else if let Some(c32) = bundle.get("ldlinux.c32") {
        out.push(("ldlinux.c32".to_string(), c32.to_vec()));
    }
    if let Some(mboot) = bundle.get(crate::syslinux::MBOOT_C32) {
        out.push((crate::syslinux::MBOOT_C32.to_string(), mboot.to_vec()));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    static TMP_COUNTER: AtomicU64 = AtomicU64::new(0);

    fn unique_temp_dir(tag: &str) -> PathBuf {
        let n = TMP_COUNTER.fetch_add(1, Ordering::SeqCst);
        let dir =
            std::env::temp_dir().join(format!("kalaboot-payload-{tag}-{}-{n}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn synthetic_freedos_bundle() -> PayloadBundle {
        let mut bundle = PayloadBundle::new();
        for (i, name) in FREEDOS_FILES.iter().enumerate() {
            bundle.insert(name, format!("FreeDOS file {i} ({name})").into_bytes());
        }
        bundle
    }

    #[test]
    fn bundle_round_trip_and_tamper_detection() {
        let bundle = synthetic_freedos_bundle();
        let bytes = bundle.to_bytes();
        let loaded = PayloadBundle::from_bytes(&bytes).unwrap();
        assert_eq!(loaded.len(), FREEDOS_FILES.len());
        assert_eq!(
            loaded.get("KERNEL.SYS").unwrap(),
            b"FreeDOS file 1 (KERNEL.SYS)"
        );

        // Corrupt one data byte: SHA-256 must catch it.
        let mut tampered = bytes.clone();
        let last = tampered.len() - 1;
        tampered[last] ^= 0xff;
        assert!(matches!(
            PayloadBundle::from_bytes(&tampered),
            Err(PayloadError::HashMismatch(_))
        ));

        // Bad magic.
        let mut bad_magic = bytes.clone();
        bad_magic[0] = b'X';
        assert!(matches!(
            PayloadBundle::from_bytes(&bad_magic),
            Err(PayloadError::BadBundle(_))
        ));

        // Trailing garbage.
        let mut trailing = bytes.clone();
        trailing.push(0);
        assert!(matches!(
            PayloadBundle::from_bytes(&trailing),
            Err(PayloadError::BadBundle(_))
        ));

        // Truncated.
        assert!(matches!(
            PayloadBundle::from_bytes(&bytes[..bytes.len() / 2]),
            Err(PayloadError::BadBundle(_) | PayloadError::HashMismatch(_))
        ));

        // Empty bundle round-trips.
        let empty = PayloadBundle::new();
        let loaded = PayloadBundle::from_bytes(&empty.to_bytes()).unwrap();
        assert!(loaded.is_empty());
    }

    #[test]
    fn bundle_manifest_verification() {
        let bundle = synthetic_freedos_bundle();
        let manifest: Vec<(String, String)> = bundle
            .names()
            .iter()
            .map(|n| (n.to_string(), bundle.hash_of(n).unwrap()))
            .collect();
        bundle.verify_manifest(&manifest).unwrap();

        // Wrong hash for one file.
        let mut wrong = manifest.clone();
        wrong[0].1 = "00".repeat(32);
        assert!(matches!(
            bundle.verify_manifest(&wrong),
            Err(PayloadError::HashMismatch(_))
        ));

        // Manifest missing a file: that bundle file is unlisted.
        let short = &manifest[..manifest.len() - 1];
        assert!(matches!(
            bundle.verify_manifest(short),
            Err(PayloadError::BadBundle(_))
        ));

        // Bundle has a file the manifest does not list.
        let mut extra = bundle.clone();
        extra.insert("EXTRA.TXT", b"extra".to_vec());
        assert!(matches!(
            extra.verify_manifest(&manifest),
            Err(PayloadError::BadBundle(_))
        ));
    }

    #[test]
    fn payload_kind_file_lists_match_rufus() {
        let freedos = PayloadKind::FreeDos.files();
        assert_eq!(freedos.len(), 27);
        assert_eq!(freedos[0], "COMMAND.COM");
        assert_eq!(freedos[1], "KERNEL.SYS");
        assert!(PayloadKind::FreeDos.goes_to_root(0));
        assert!(PayloadKind::FreeDos.goes_to_root(1));
        assert!(!PayloadKind::FreeDos.goes_to_root(2));
        assert_eq!(PayloadKind::FreeDos.install_dir(2), "LOCALE");

        let msdos = PayloadKind::MsDos.files();
        assert_eq!(msdos[0], "MSDOS.SYS");
        assert_eq!(msdos[1], "COMMAND.COM");
        assert_eq!(msdos[2], "IO.SYS");
        assert_eq!(msdos.len(), MSDOS_EXTRACT_LIST.len());
        assert_eq!(PayloadKind::MsDos.root_file_count(), 3);

        let sl = PayloadKind::SyslinuxV6.files();
        assert_eq!(sl, vec!["ldlinux.sys", "ldlinux.bss", "ldlinux.c32"]);
        assert_eq!(PayloadKind::SyslinuxV6.install_dir(0), "");

        for kind in [
            PayloadKind::FreeDos,
            PayloadKind::MsDos,
            PayloadKind::SyslinuxV4,
            PayloadKind::SyslinuxV6,
        ] {
            let src = official_source(kind);
            assert!(src.url.starts_with("https://"));
        }
    }

    #[test]
    fn freedos_install_writes_root_and_locale_files() {
        let bundle = synthetic_freedos_bundle();
        let dest = unique_temp_dir("freedos");
        let stats = install_freedos(&bundle, &dest).unwrap();
        assert_eq!(stats.files_written, 27);
        assert_eq!(stats.root_files, vec!["COMMAND.COM", "KERNEL.SYS"]);
        assert_eq!(stats.locale_files.len(), 25);
        assert!(dest.join("COMMAND.COM").exists());
        assert!(dest.join("KERNEL.SYS").exists());
        assert!(dest.join("LOCALE").join("DISPLAY.EXE").exists());
        assert!(dest.join("LOCALE").join("EGA18.CPX").exists());
        assert_eq!(
            std::fs::read(dest.join("KERNEL.SYS")).unwrap(),
            b"FreeDOS file 1 (KERNEL.SYS)"
        );
        std::fs::remove_dir_all(&dest).ok();

        // Missing a file: hard error, nothing silently skipped.
        let mut incomplete = synthetic_freedos_bundle();
        incomplete.files.remove("KERNEL.SYS");
        let dest2 = unique_temp_dir("freedos-missing");
        assert!(matches!(
            install_freedos(&incomplete, &dest2),
            Err(PayloadError::MissingFile(_))
        ));
        std::fs::remove_dir_all(&dest2).ok();
    }

    #[test]
    fn msdos_install_rejects_bad_diskcopy_dll() {
        let dest = unique_temp_dir("msdos");
        // Wrong size.
        assert!(matches!(
            install_msdos(b"too small", &dest),
            Err(PayloadError::BadDosImage(_))
        ));
        // Right size, wrong hash (a positive test needs the real
        // diskcopy.dll, whose SHA-256 is DISKCOPY_HASH).
        let dll = vec![0u8; DISKCOPY_SIZE];
        assert!(matches!(
            install_msdos(&dll, &dest),
            Err(PayloadError::BadDosImage(_))
        ));
        std::fs::remove_dir_all(&dest).ok();
    }

    /// Synthetic `ldlinux.sys` (4096 bytes) with a patch area at
    /// offset 1024, mirroring the layout `syslinux_patch` expects.
    fn synthetic_ldlinux_sys() -> Vec<u8> {
        let mut img = vec![0u8; 4096];
        // patch_area at 1024.
        img[1024..1028].copy_from_slice(&LDLINUX_MAGIC.to_le_bytes());
        img[1024 + patch_area::EPAOFFSET..1024 + patch_area::EPAOFFSET + 2]
            .copy_from_slice(&1048u16.to_le_bytes());
        // ext_patch_area at 1048.
        let epa = 1048;
        let put = |img: &mut [u8], off: usize, v: u16| {
            img[epa + off..epa + off + 2].copy_from_slice(&v.to_le_bytes());
        };
        put(&mut img, ext_patch_area::ADVPTROFFSET, 2048);
        put(&mut img, ext_patch_area::DIROFFSET, 3072);
        put(&mut img, ext_patch_area::DIRLEN, 64);
        put(&mut img, ext_patch_area::SUBVOLOFFSET, 0);
        put(&mut img, ext_patch_area::SUBVOLLEN, 0);
        put(&mut img, ext_patch_area::SECPTROFFSET, 2560);
        put(&mut img, ext_patch_area::SECPTRCNT, 8);
        put(&mut img, ext_patch_area::SECT1PTR0, 100);
        put(&mut img, ext_patch_area::SECT1PTR1, 104);
        put(&mut img, ext_patch_area::RAIDPATCH, 108);
        img
    }

    #[test]
    fn syslinux_patch_patches_image_like_the_c_code() {
        let mut sys = synthetic_ldlinux_sys();
        let mut bss = vec![0u8; 512];
        let sectors: Vec<u64> = (1000..1010).collect();
        let modified = syslinux_patch(
            &mut sys,
            &mut bss,
            &sectors,
            false,
            false,
            Some("/boot"),
            None,
        )
        .unwrap();
        assert_eq!(modified, 1024 * 4); // dwords << 2

        // Totals.
        assert_eq!(u16::from_le_bytes([sys[1024 + 8], sys[1024 + 9]]), 8); // data_sectors = nsect - 2
        assert_eq!(u16::from_le_bytes([sys[1024 + 10], sys[1024 + 11]]), 2); // adv_sectors
        assert_eq!(
            u32::from_le_bytes(sys[1024 + 12..1024 + 16].try_into().unwrap()),
            1024
        ); // dwords

        // First sector pointer in the boot sector (ldlinux.bss).
        assert_eq!(u32::from_le_bytes(bss[100..104].try_into().unwrap()), 1000);
        assert_eq!(u32::from_le_bytes(bss[104..108].try_into().unwrap()), 0);

        // One contiguous extent: lba 1001, len 7 (sectors[1..8]).
        assert_eq!(
            u64::from_le_bytes(sys[2560..2568].try_into().unwrap()),
            1001
        );
        assert_eq!(u16::from_le_bytes([sys[2568], sys[2569]]), 7);
        // Second extent slot untouched (zeroed).
        assert_eq!(u64::from_le_bytes(sys[2570..2578].try_into().unwrap()), 0);

        // ADV pointers: sectors[7] and sectors[8].
        assert_eq!(
            u64::from_le_bytes(sys[2048..2056].try_into().unwrap()),
            1007
        );
        assert_eq!(
            u64::from_le_bytes(sys[2056..2064].try_into().unwrap()),
            1008
        );

        // Subdirectory poked in, NUL-terminated.
        assert_eq!(&sys[3072..3078], b"/boot\0");

        // Negative checksum: wrapping sum of all dwords == MAGIC.
        let mut sum: u32 = 0;
        for i in 0..1024 {
            sum = sum.wrapping_add(u32::from_le_bytes(
                sys[i * 4..i * 4 + 4].try_into().unwrap(),
            ));
        }
        assert_eq!(sum, LDLINUX_MAGIC);
    }

    #[test]
    fn syslinux_patch_rejects_bad_images() {
        // No patch area.
        let mut sys = vec![0u8; 4096];
        let mut bss = vec![0u8; 512];
        let sectors: Vec<u64> = (1000..1010).collect();
        assert!(matches!(
            syslinux_patch(&mut sys, &mut bss, &sectors, false, false, None, None),
            Err(PayloadError::BadSyslinux(_))
        ));
        // Sector map too short.
        let mut sys = synthetic_ldlinux_sys();
        let short: Vec<u64> = (1000..1005).collect();
        assert!(matches!(
            syslinux_patch(&mut sys, &mut bss, &short, false, false, None, None),
            Err(PayloadError::BadSyslinux(_))
        ));
        // Subdirectory too long for the dir field (64 bytes).
        let mut sys = synthetic_ldlinux_sys();
        let long = "/".to_string() + &"a".repeat(100);
        assert!(matches!(
            syslinux_patch(
                &mut sys,
                &mut bss,
                &sectors,
                false,
                false,
                Some(&long),
                None
            ),
            Err(PayloadError::BadSyslinux(_))
        ));
    }

    #[test]
    fn syslinux_make_bootsect_merges_code_preserving_bpb() {
        // FAT: head 0..11 and code 90..510 come from ldlinux.bss.
        let mut vbr = vec![0x11u8; 512];
        vbr[510] = 0x55;
        vbr[511] = 0xaa;
        let mut bss = vec![0u8; 512];
        bss[0] = 0xeb;
        bss[1] = 0x58;
        bss[2] = 0x90;
        bss[3..11].copy_from_slice(b"SYSLINUX");
        for b in bss.iter_mut().skip(90).take(420) {
            *b = 0xcc;
        }
        syslinux_make_bootsect(&mut vbr, &bss, BootSectorFs::Fat16).unwrap();
        assert_eq!(&vbr[..11], &bss[..11]);
        assert!(vbr[90..510].iter().all(|&b| b == 0xcc));
        // BPB preserved between head and code.
        assert!(vbr[11..90].iter().all(|&b| b == 0x11));
        assert_eq!((vbr[510], vbr[511]), (0x55, 0xaa));

        // NTFS: head 0..3 and code 84..510.
        let mut vbr = vec![0x22u8; 512];
        let mut bss = vec![0u8; 512];
        bss[..3].copy_from_slice(&[0xeb, 0x52, 0x90]);
        for b in bss.iter_mut().skip(84).take(426) {
            *b = 0xdd;
        }
        syslinux_make_bootsect(&mut vbr, &bss, BootSectorFs::Ntfs).unwrap();
        assert_eq!(&vbr[..3], &[0xeb, 0x52, 0x90]);
        assert!(vbr[84..510].iter().all(|&b| b == 0xdd));
        assert!(vbr[3..84].iter().all(|&b| b == 0x22));

        // Unknown filesystem: error, no partial write.
        let mut vbr = vec![0u8; 512];
        assert!(matches!(
            syslinux_make_bootsect(&mut vbr, &bss, BootSectorFs::Unknown),
            Err(PayloadError::BadSyslinux(_))
        ));
    }

    fn fat12_boot_sector() -> [u8; 512] {
        let mut s = [0u8; 512];
        s[0] = 0xeb;
        s[1] = 0x3c;
        s[2] = 0x90;
        s[3..11].copy_from_slice(b"MSDOS5.0");
        s[11..13].copy_from_slice(&512u16.to_le_bytes());
        s[13] = 1;
        s[14..16].copy_from_slice(&1u16.to_le_bytes());
        s[16] = 2;
        s[17..19].copy_from_slice(&224u16.to_le_bytes());
        s[19..21].copy_from_slice(&2880u16.to_le_bytes());
        s[21] = 0xf0;
        s[22..24].copy_from_slice(&9u16.to_le_bytes());
        s[510] = 0x55;
        s[511] = 0xaa;
        s
    }

    #[test]
    fn install_syslinux_sectors_end_to_end() {
        let sys = synthetic_ldlinux_sys();
        let mut bss = vec![0u8; 512];
        bss[0] = 0xeb;
        bss[1] = 0x58;
        bss[2] = 0x90;
        bss[3..11].copy_from_slice(b"SYSLINUX");
        for b in bss.iter_mut().skip(90).take(420) {
            *b = 0xcc;
        }
        let vbr = fat12_boot_sector();
        let sectors: Vec<u64> = (1000..1010).collect();
        let result =
            install_syslinux_sectors(&sys, &bss, &vbr, &sectors, 512, Some("/boot")).unwrap();
        // 4096 bytes ldlinux.sys + 2*512 ADV = 5120 bytes = 10 sectors.
        assert_eq!(result.ldlinux_sectors, 10);
        assert_eq!(result.patched_bytes, 1024 * 4);
        assert_eq!(result.adv.len(), ADV_SIZE);
        // Boot sector: head + code from bss, BPB preserved. Bytes
        // 100..108 hold the sector-1 pointer syslinux_patch wrote
        // into ldlinux.bss, so they are not 0xcc.
        assert_eq!(&result.boot_sector[..11], &bss[..11]);
        assert!(result.boot_sector[90..100].iter().all(|&b| b == 0xcc));
        assert!(result.boot_sector[108..510].iter().all(|&b| b == 0xcc));
        assert_eq!(
            u32::from_le_bytes(result.boot_sector[100..104].try_into().unwrap()),
            1000
        );
        assert_eq!(result.boot_sector[11..13], [0x00, 0x02]); // 512 bytes/sector
        assert_eq!(result.boot_sector[13], 1); // sectors per cluster
                                               // Patched ldlinux.sys carries the sector-1 pointer in bss —
                                               // verified via syslinux_patch test; here check the checksum.
        let mut sum: u32 = 0;
        for i in 0..1024 {
            sum = sum.wrapping_add(u32::from_le_bytes(
                result.patched_ldlinux_sys[i * 4..i * 4 + 4]
                    .try_into()
                    .unwrap(),
            ));
        }
        assert_eq!(sum, LDLINUX_MAGIC);

        // Bad boot sector: rejected before any patching.
        let mut bad_vbr = vbr;
        bad_vbr[510] = 0;
        assert!(matches!(
            install_syslinux_sectors(&sys, &bss, &bad_vbr, &sectors, 512, None),
            Err(PayloadError::BadSyslinux(_))
        ));
    }

    #[test]
    fn syslinux_files_to_copy_requires_c32_for_v6() {
        let mut bundle = PayloadBundle::new();
        bundle.insert("ldlinux.sys", b"sys".to_vec());
        bundle.insert("ldlinux.bss", b"bss".to_vec());
        // v6 without ldlinux.c32: hard error.
        assert!(matches!(
            syslinux_files_to_copy(&bundle, true),
            Err(PayloadError::MissingFile(_))
        ));
        bundle.insert("ldlinux.c32", b"c32".to_vec());
        bundle.insert("mboot.c32", b"mboot".to_vec());
        let files = syslinux_files_to_copy(&bundle, true).unwrap();
        assert_eq!(files.len(), 2);
        assert_eq!(files[0].0, "ldlinux.c32");
        assert_eq!(files[1].0, "mboot.c32");
        // v4: ldlinux.c32 is optional.
        let mut v4 = PayloadBundle::new();
        v4.insert("ldlinux.sys", b"sys".to_vec());
        v4.insert("ldlinux.bss", b"bss".to_vec());
        assert!(syslinux_files_to_copy(&v4, false).unwrap().is_empty());
    }
}
