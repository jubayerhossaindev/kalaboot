//! Icon extraction and `autorun.inf` — 1:1 port of Rufus `icon.c`
//! (`ExtractAppIcon`, `SetAutorun`).
//!
//! Rufus behaviour ported here:
//! - `ExtractAppIcon`: reads the `RT_GROUP_ICON` resource of the app
//!   (`GRPICONDIR`, max 64 images), writes a `.ico` file: 6-byte header
//!   (`idReserved`/`idType`/`idCount`), one `ICONDIRENTRY` per image
//!   (the group entry minus the trailing `nID`, plus the running file
//!   offset), then each `RT_ICON` image blob.
//! - `SetAutorun`: if `<drive>\autorun.inf` already exists it is kept
//!   (returns `false`); otherwise a UTF-16LE file is written:
//!   `; Created by <app>\n; <url>\n[autorun]\nicon  = autorun.ico\n
//!   label = <label>\n`, then `autorun.inf` -> `autorun.ico`
//!   (last two chars `nf` replaced by `co`) and `ExtractAppIcon` runs.
//!
//! The Windows-only half (loading the group icon / image blobs out of
//! the running executable's resources via `FindResource`/`LoadResource`)
//! is [`load_group_icon_from_module`] / [`extract_app_icon_from_self`] /
//! [`set_autorun_full`] below (raw `kernel32` imports — the `windows`
//! feature set here does not include `LibraryLoader`); the pure
//! conversion above is unit-testable on Linux. `KalaBoot` replaces
//! `Rufus` in the header comment and `rufus.ie` with `kalaboot`
//! (product identity), the format is otherwise identical.

use std::io::Write;
use std::path::Path;

/// Maximum images in a group icon — Rufus asserts `idCount <= 64`.
pub const MAX_ICON_IMAGES: u16 = 64;

/// One entry of a `RT_GROUP_ICON` resource (14 bytes on disk, packed).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GroupIconEntry {
    pub width: u8,
    pub height: u8,
    pub color_count: u8,
    pub reserved: u8,
    pub planes: u16,
    pub bit_count: u16,
    pub bytes_in_res: u32,
    /// Resource ID of the `RT_ICON` image (`nID`).
    pub id: u16,
}

/// A parsed `RT_GROUP_ICON` resource.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupIcon {
    pub entries: Vec<GroupIconEntry>,
}

impl GroupIcon {
    /// Parse a `GRPICONDIR` blob (Rufus `GetResource(..., _RT_GROUP_ICON, ...)`).
    /// Layout: `idReserved: u16`, `idType: u16`, `idCount: u16`, then
    /// `idCount` 14-byte entries.
    pub fn parse(data: &[u8]) -> Option<GroupIcon> {
        if data.len() < 6 {
            return None;
        }
        let reserved = u16::from_le_bytes([data[0], data[1]]);
        let ty = u16::from_le_bytes([data[2], data[3]]);
        let count = u16::from_le_bytes([data[4], data[5]]);
        if reserved != 0 || ty != 1 || count == 0 || count > MAX_ICON_IMAGES {
            return None;
        }
        if data.len() < 6 + count as usize * 14 {
            return None;
        }
        let mut entries = Vec::with_capacity(count as usize);
        for i in 0..count as usize {
            let o = 6 + i * 14;
            entries.push(GroupIconEntry {
                width: data[o],
                height: data[o + 1],
                color_count: data[o + 2],
                reserved: data[o + 3],
                planes: u16::from_le_bytes([data[o + 4], data[o + 5]]),
                bit_count: u16::from_le_bytes([data[o + 6], data[o + 7]]),
                bytes_in_res: u32::from_le_bytes([
                    data[o + 8],
                    data[o + 9],
                    data[o + 10],
                    data[o + 11],
                ]),
                id: u16::from_le_bytes([data[o + 12], data[o + 13]]),
            });
        }
        Some(GroupIcon { entries })
    }
}

/// Build a `.ico` file from a group icon and its image blobs, exactly
/// as Rufus `ExtractAppIcon` writes it: 6-byte header, then per image
/// the 12-byte `ICONDIRENTRY` head (group entry minus `nID`) followed
/// by the 4-byte file offset, then the image blobs in entry order.
/// `images[i]` is the `RT_ICON` blob for `group.entries[i]`; its
/// length must equal `bytes_in_res`.
pub fn build_ico(group: &GroupIcon, images: &[&[u8]]) -> Option<Vec<u8>> {
    if group.entries.len() != images.len() || group.entries.is_empty() {
        return None;
    }
    for (e, img) in group.entries.iter().zip(images.iter()) {
        if e.bytes_in_res as usize != img.len() {
            return None;
        }
    }
    let mut out = Vec::new();
    // Header: idReserved=0, idType=1, idCount.
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&(group.entries.len() as u16).to_le_bytes());
    let mut offset = 6u32 + group.entries.len() as u32 * 16;
    for (e, _img) in group.entries.iter().zip(images.iter()) {
        out.push(e.width);
        out.push(e.height);
        out.push(e.color_count);
        out.push(e.reserved);
        out.extend_from_slice(&e.planes.to_le_bytes());
        out.extend_from_slice(&e.bit_count.to_le_bytes());
        out.extend_from_slice(&e.bytes_in_res.to_le_bytes());
        out.extend_from_slice(&offset.to_le_bytes());
        offset += e.bytes_in_res;
    }
    for img in images {
        out.extend_from_slice(img);
    }
    Some(out)
}

/// Write a `.ico` file — Rufus `ExtractAppIcon(path, ...)` (file half).
/// Returns `false` when the path cannot be created or the blobs do not
/// match the group.
pub fn extract_app_icon(path: &Path, group: &GroupIcon, images: &[&[u8]]) -> bool {
    let Some(ico) = build_ico(group, images) else {
        return false;
    };
    std::fs::write(path, ico).is_ok()
}

/// Build the `autorun.inf` text — Rufus `SetAutorun` body.
/// `app_line` is the main-dialog title (e.g. `KalaBoot v1.0.0`).
/// The file is UTF-16LE (with BOM) when written by [`write_autorun_inf`].
pub fn autorun_inf_text(app_line: &str, label: &str) -> String {
    format!(
        "; Created by {app_line}\n; https://kalaboot.org\n[autorun]\nicon  = autorun.ico\nlabel = {label}\n"
    )
}

/// Encode text as UTF-16LE with BOM, as Rufus opens the file with
/// `"w, ccs=UTF-16LE"`.
pub fn to_utf16le_bom(text: &str) -> Vec<u8> {
    let mut out = vec![0xFF, 0xFE];
    for u in text.encode_utf16() {
        out.extend_from_slice(&u.to_le_bytes());
    }
    out
}

/// Rufus `SetAutorun(path)`: if `<path>autorun.inf` already exists it
/// is kept and this returns `Ok(false)`; otherwise the file is created
/// and `Ok(true)` is returned. The caller then writes `autorun.ico`
/// (see [`extract_app_icon`]) — Rufus derives the `.ico` name by
/// replacing the last two chars of `autorun.inf` (`nf` -> `co`).
pub fn write_autorun_inf(dir: &Path, app_line: &str, label: &str) -> std::io::Result<bool> {
    let inf = dir.join("autorun.inf");
    if inf.exists() {
        return Ok(false);
    }
    let bytes = to_utf16le_bom(&autorun_inf_text(app_line, label));
    let mut f = std::fs::File::create(&inf)?;
    f.write_all(&bytes)?;
    Ok(true)
}

/// Derive the `.ico` path from an `autorun.inf` path, as Rufus does
/// (`filename[strlen-1] = 'o'; filename[strlen-2] = 'c'`).
pub fn autorun_ico_path(inf_path: &Path) -> std::path::PathBuf {
    let mut s = inf_path.as_os_str().to_string_lossy().into_owned();
    if s.len() >= 2 {
        s.truncate(s.len() - 2);
        s.push_str("co");
    }
    std::path::PathBuf::from(s)
}

// ---------------------------------------------------------------------------
// Windows half — loading the resources out of the running executable
// (Rufus `GetResource` / `FindResource` / `LoadResource` /
// `LockResource` / `SizeofResource`).
// ---------------------------------------------------------------------------

#[cfg(windows)]
mod win32_impl {
    use super::*;
    use std::ffi::c_void;

    type HModule = *mut c_void;
    type HResource = *mut c_void;
    type HGlobal = *mut c_void;

    // `kernel32.dll` — the `windows` 0.58 feature set in this crate
    // does not include `Win32_System_LibraryLoader`, so the resource
    // APIs are declared directly.
    #[link(name = "kernel32")]
    extern "system" {
        fn GetModuleHandleW(lpmodulename: *const u16) -> HModule;
        fn FindResourceW(hmodule: HModule, lpname: *const u16, lptype: *const u16) -> HResource;
        fn LoadResource(hmodule: HModule, hresinfo: HResource) -> HGlobal;
        fn LockResource(hresdata: HGlobal) -> *mut c_void;
        fn SizeofResource(hmodule: HModule, hresinfo: HResource) -> u32;
    }

    const RT_ICON: u16 = 3;
    const RT_GROUP_ICON: u16 = 14;
    /// Rufus `IDI_ICON` (`resource.h:15`) — the group-icon resource
    /// id Rufus embeds its app icon under.
    const IDI_ICON_RUFUS: u16 = 120;

    /// `MAKEINTRESOURCE(id)` — a resource id passed as a pointer.
    fn make_int_resource(id: u16) -> *const u16 {
        id as *const u16
    }

    /// Load the app's own `RT_GROUP_ICON` + its `RT_ICON` image
    /// blobs out of the running executable (Rufus `GetResource`).
    /// Tries the KalaBoot icon id (1) first, then Rufus' `IDI_ICON`
    /// (120), then 101 — the binary may embed its icon under any of
    /// these. Returns `None` when no usable group icon is embedded
    /// (e.g. a test binary without an `.rc` icon).
    pub fn load_group_icon_from_module() -> Option<(GroupIcon, Vec<Vec<u8>>)> {
        unsafe {
            let module = GetModuleHandleW(std::ptr::null());
            if module.is_null() {
                return None;
            }
            let mut group = None;
            for id in [1u16, IDI_ICON_RUFUS, 101] {
                let res = FindResourceW(
                    module,
                    make_int_resource(id),
                    make_int_resource(RT_GROUP_ICON),
                );
                if res.is_null() {
                    continue;
                }
                let size = SizeofResource(module, res);
                if size == 0 {
                    continue;
                }
                let data = LoadResource(module, res);
                if data.is_null() {
                    continue;
                }
                let ptr = LockResource(data) as *const u8;
                if ptr.is_null() {
                    continue;
                }
                let blob = std::slice::from_raw_parts(ptr, size as usize);
                if let Some(g) = GroupIcon::parse(blob) {
                    group = Some(g);
                    break;
                }
            }
            let group = group?;
            let mut images = Vec::with_capacity(group.entries.len());
            for e in &group.entries {
                let res =
                    FindResourceW(module, make_int_resource(e.id), make_int_resource(RT_ICON));
                if res.is_null() {
                    return None;
                }
                let size = SizeofResource(module, res);
                let data = LoadResource(module, res);
                if data.is_null() {
                    return None;
                }
                let ptr = LockResource(data) as *const u8;
                if ptr.is_null() {
                    return None;
                }
                images.push(std::slice::from_raw_parts(ptr, size as usize).to_vec());
            }
            Some((group, images))
        }
    }

    /// Rufus `ExtractAppIcon(path)` — write the app's own icon to
    /// `path` as a `.ico` file. Returns `false` when the binary has
    /// no embedded group icon or the file cannot be written.
    pub fn extract_app_icon_from_self(path: &Path) -> bool {
        let Some((group, images)) = load_group_icon_from_module() else {
            return false;
        };
        let refs: Vec<&[u8]> = images.iter().map(|v| v.as_slice()).collect();
        extract_app_icon(path, &group, &refs)
    }

    /// Rufus `SetAutorun` in full: write `autorun.inf` (kept when it
    /// already exists — `Ok(false)`), then extract the app icon to
    /// `autorun.ico` next to it. Returns `Ok(false)` when the `.inf`
    /// already existed or the icon could not be extracted.
    pub fn set_autorun_full(dir: &Path, app_line: &str, label: &str) -> std::io::Result<bool> {
        if !write_autorun_inf(dir, app_line, label)? {
            return Ok(false);
        }
        let ico = autorun_ico_path(&dir.join("autorun.inf"));
        Ok(extract_app_icon_from_self(&ico))
    }
}

#[cfg(windows)]
pub use win32_impl::*;

#[cfg(test)]
mod tests {
    use super::*;

    fn group_blob() -> Vec<u8> {
        // 1 image: 32x32, 0 colors, planes 1, 32bpp, 4 bytes, id 1.
        let mut b = vec![0, 0, 1, 0, 1, 0];
        b.extend_from_slice(&[32, 32, 0, 0, 1, 0, 32, 0, 4, 0, 0, 0, 1, 0]);
        b
    }

    #[test]
    fn group_icon_parse_roundtrip() {
        let g = GroupIcon::parse(&group_blob()).unwrap();
        assert_eq!(g.entries.len(), 1);
        assert_eq!(g.entries[0].width, 32);
        assert_eq!(g.entries[0].id, 1);
        assert!(GroupIcon::parse(&[0, 0, 1, 0, 65, 0]).is_none()); // > 64
        assert!(GroupIcon::parse(&[0, 0, 2, 0, 1, 0]).is_none()); // wrong type
    }

    #[test]
    fn ico_layout_matches_rufus() {
        let g = GroupIcon::parse(&group_blob()).unwrap();
        let img: &[u8] = &[0xAA, 0xBB, 0xCC, 0xDD];
        let ico = build_ico(&g, &[img]).unwrap();
        // header (6) + entry (16) + image (4) = 26 bytes.
        assert_eq!(ico.len(), 26);
        assert_eq!(&ico[0..6], &[0, 0, 1, 0, 1, 0]);
        // entry: width/height/color/reserved, planes, bitcount, size, offset=22.
        assert_eq!(ico[6], 32);
        assert_eq!(u32::from_le_bytes([ico[18], ico[19], ico[20], ico[21]]), 22);
        assert_eq!(&ico[22..], img);
        assert!(build_ico(&g, &[&[1u8][..]]).is_none()); // size mismatch
    }

    #[test]
    fn autorun_inf_text_and_utf16le() {
        let t = autorun_inf_text("KalaBoot v1.0.0", "WINDOWS11_23H2");
        assert!(t.contains("[autorun]\nicon  = autorun.ico\nlabel = WINDOWS11_23H2\n"));
        let b = to_utf16le_bom(&t);
        assert_eq!(&b[0..2], &[0xFF, 0xFE]);
        assert_eq!(b.len(), 2 + t.encode_utf16().count() * 2);
    }

    #[test]
    fn set_autorun_keeps_existing_and_derives_ico() {
        let dir = tempfile::tempdir().unwrap();
        assert!(write_autorun_inf(dir.path(), "KalaBoot v1.0.0", "TEST").unwrap());
        assert!(!write_autorun_inf(dir.path(), "KalaBoot v1.0.0", "TEST").unwrap());
        let ico = autorun_ico_path(&dir.path().join("autorun.inf"));
        assert!(ico.ends_with("autorun.ico"));
    }

    /// The test binary embeds no icon resource, so the Windows half
    /// reports "no group icon" — but `set_autorun_full` still writes
    /// the `.inf` and returns `Ok(false)` for the missing icon.
    #[test]
    #[cfg(windows)]
    fn windows_half_reports_missing_icon() {
        assert!(load_group_icon_from_module().is_none());
        let dir = tempfile::tempdir().unwrap();
        assert!(!extract_app_icon_from_self(&dir.path().join("app.ico")));
        assert!(!set_autorun_full(dir.path(), "KalaBoot v1.0.0", "TEST").unwrap());
        assert!(dir.path().join("autorun.inf").exists());
        // Second call keeps the existing .inf.
        assert!(!set_autorun_full(dir.path(), "KalaBoot v1.0.0", "TEST").unwrap());
    }
}
