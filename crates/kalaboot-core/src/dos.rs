//! DOS extraction + locale — 1:1 behaviour port of Rufus `dos.c`,
//! `dos.h` and `dos_locale.c` (GPLv3; C code not copied, Rust
//! re-implementation).
//!
//! Rufus functions covered: `ExtractDOS`, `ExtractMSDOS`,
//! `ExtractFreeDOS`, `ExtractFAT`, `Patch_COMMAND_COM`,
//! `Patch_IO_SYS`, `FatDateTimeToSystemTime`, `RtlTimeFieldsToTime`,
//! `DaysSinceEpoch`, `IsLeapYear`, and `SetDOSLocale` (+ the
//! `ms_get_kbdrv` / `fd_get_kbdrv` / `ms_get_ega` / `fd_get_ega` /
//! `kb_to_hr` / `cp_to_hr` helpers from `dos_locale.c`).
//!
//! The embedded diskcopy.dll image and FreeDOS resources are **not**
//! included; this module ports the pure logic — FAT12 directory
//! parsing, file extraction from an in-memory floppy image, the two
//! WinME DOS patches (exact bytes/offsets from `dos.c`), FAT
//! date/time conversion, and the keyboard/codepage/EGA tables — so it
//! compiles and tests on Linux.

// FAT12 floppy image layout (dos.h).
/// Byte offset of the root directory in the embedded FAT12 FreeDOS image.
pub const FAT12_ROOTDIR_OFFSET: usize = 0x2600;
/// Cluster size (bytes) of the embedded FAT12 FreeDOS image.
pub const FAT12_CLUSTER_SIZE: usize = 0x200;
/// Byte offset where file data starts in the embedded FAT12 FreeDOS image.
pub const FAT12_DATA_START: usize = 0x4200;
/// Cluster-number offset for the embedded FAT12 image (cluster 2 = data start).
pub const FAT12_CLUSTER_OFFSET: usize = (FAT12_DATA_START / FAT12_CLUSTER_SIZE) - 2;
/// Size (bytes) of one FAT directory entry (32).
pub const FAT_BYTES_PER_DIRENT: usize = 0x20;
/// FAT directory-entry first byte: entry never used (end of directory).
pub const FAT_DIRENT_NEVER_USED: u8 = 0x00;
/// FAT directory-entry first byte: entry deleted.
pub const FAT_DIRENT_DELETED: u8 = 0xe5;
/// FAT attribute bit: read-only.
pub const FAT_DIRENT_ATTR_READ_ONLY: u8 = 0x01;
/// FAT attribute bit: hidden.
pub const FAT_DIRENT_ATTR_HIDDEN: u8 = 0x02;
/// FAT attribute bit: system file.
pub const FAT_DIRENT_ATTR_SYSTEM: u8 = 0x04;
/// FAT attribute bit: volume label entry.
pub const FAT_DIRENT_ATTR_VOLUME_ID: u8 = 0x08;
/// FAT attribute bit: directory.
pub const FAT_DIRENT_ATTR_DIRECTORY: u8 = 0x10;
/// FAT attribute bit: archive.
pub const FAT_DIRENT_ATTR_ARCHIVE: u8 = 0x20;
/// FAT attribute combination marking a long-file-name entry.
pub const FAT_DIRENT_ATTR_LFN: u8 = 0x0f;

// diskcopy.dll constants (rufus.h).
/// Total size (bytes) of the embedded DiskCopy floppy image.
pub const DISKCOPY_SIZE: usize = 0x16ee00;
/// Byte offset of the floppy data inside the embedded DiskCopy image.
pub const DISKCOPY_IMAGE_OFFSET: usize = 0x66d8;
/// Size (bytes) of the floppy data inside the embedded DiskCopy image.
pub const DISKCOPY_IMAGE_SIZE: usize = 0x168000;
/// SHA-256 of the embedded DiskCopy image, used to verify it is intact.
pub const DISKCOPY_HASH: &str = "95fc0786f5bc0a6db5c0604b31ac18fbed0502a2c6858e5fb02a647983ae03c7";

/// MS-DOS files Rufus extracts from the diskcopy.dll floppy image
/// (`ExtractMSDOS` `extractlist[]`), in 8.3 padded form.
pub const MSDOS_EXTRACT_LIST: &[&str] = &[
    "MSDOS   SYS",
    "COMMAND COM",
    "IO      SYS",
    "MODE    COM",
    "KEYB    COM",
    "KEYBOARDSYS",
    "KEYBRD2 SYS",
    "KEYBRD3 SYS",
    "KEYBRD4 SYS",
    "DISPLAY SYS",
    "EGA     CPI",
    "EGA2    CPI",
    "EGA3    CPI",
];

/// FreeDOS files Rufus extracts from its resources (`ExtractFreeDOS`
/// `res_name[]`). The first two go to the drive root, the rest to
/// `LOCALE\`.
pub const FREEDOS_FILES: &[&str] = &[
    "COMMAND.COM",
    "KERNEL.SYS",
    "DISPLAY.EXE",
    "KEYB.EXE",
    "MODE.COM",
    "KEYBOARD.SYS",
    "KEYBRD2.SYS",
    "KEYBRD3.SYS",
    "KEYBRD4.SYS",
    "EGA.CPX",
    "EGA2.CPX",
    "EGA3.CPX",
    "EGA4.CPX",
    "EGA5.CPX",
    "EGA6.CPX",
    "EGA7.CPX",
    "EGA8.CPX",
    "EGA9.CPX",
    "EGA10.CPX",
    "EGA11.CPX",
    "EGA12.CPX",
    "EGA13.CPX",
    "EGA14.CPX",
    "EGA15.CPX",
    "EGA16.CPX",
    "EGA17.CPX",
    "EGA18.CPX",
];

/// Which DOS flavour to extract — Rufus `ExtractDOS` switch on the
/// boot-type combo box.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DosKind {
    MsDos,
    FreeDos,
}

impl DosKind {
    /// `true` for files that go to the drive root (FreeDOS: first two).
    pub fn freedos_goes_to_root(index: usize) -> bool {
        index < 2
    }
}

/// One FAT directory entry (32 bytes, `DIR_ENTRY` in `dos.h`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FatDirEntry {
    pub name_83: [u8; 11],
    pub attributes: u8,
    pub creation_time_ten_ms: u8,
    pub creation_date: u16,
    pub creation_time: u16,
    pub last_access_date: u16,
    pub first_cluster_hi: u16,
    pub last_write_date: u16,
    pub last_write_time: u16,
    pub first_cluster: u16,
    pub file_size: u32,
}

/// Parse a 32-byte FAT directory entry. Returns `None` for an empty
/// (never used) or deleted entry, like Rufus skips them in
/// `ExtractMSDOS`.
pub fn parse_dir_entry(bytes: &[u8]) -> Option<FatDirEntry> {
    if bytes.len() < 32 {
        return None;
    }
    if bytes[0] == FAT_DIRENT_NEVER_USED || bytes[0] == FAT_DIRENT_DELETED {
        return None;
    }
    let mut name_83 = [0u8; 11];
    name_83.copy_from_slice(&bytes[0..11]);
    Some(FatDirEntry {
        name_83,
        attributes: bytes[11],
        creation_time_ten_ms: bytes[13],
        creation_time: u16::from_le_bytes([bytes[14], bytes[15]]),
        creation_date: u16::from_le_bytes([bytes[16], bytes[17]]),
        last_access_date: u16::from_le_bytes([bytes[18], bytes[19]]),
        first_cluster_hi: u16::from_le_bytes([bytes[20], bytes[21]]),
        last_write_time: u16::from_le_bytes([bytes[22], bytes[23]]),
        last_write_date: u16::from_le_bytes([bytes[24], bytes[25]]),
        first_cluster: u16::from_le_bytes([bytes[26], bytes[27]]),
        file_size: u32::from_le_bytes([bytes[28], bytes[29], bytes[30], bytes[31]]),
    })
}

/// Decode an 8.3 name (`"COMMAND COM"` → `"COMMAND.COM"`,
/// `"KEYBOARDSYS"` → `"KEYBOARD.SYS"`), as Rufus `ExtractFAT` does.
pub fn decode_83_name(name_83: &[u8; 11]) -> String {
    let base: String = name_83[0..8]
        .iter()
        .take_while(|&&c| c != b' ')
        .map(|&c| c as char)
        .collect();
    let ext: String = name_83[8..11]
        .iter()
        .take_while(|&&c| c != b' ')
        .map(|&c| c as char)
        .collect();
    if ext.is_empty() {
        base
    } else {
        format!("{base}.{ext}")
    }
}

/// Rufus `IsLeapYear`.
pub fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

/// Rufus `DaysSinceEpoch`: days from 1601-01-01 to 1 January `year`.
pub fn days_since_epoch(year: i32) -> i64 {
    let y = (year - 1) as i64;
    let e = (1601 - 1) as i64;
    (y * 365 + y / 4 - y / 100 + y / 400) - (e * 365 + e / 4 - e / 100 + e / 400)
}

const MONTH_LENGTHS: [[u32; 12]; 2] = [
    [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31],
    [31, 29, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31],
];

/// A decoded date/time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DosDateTime {
    pub year: u16,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
    pub second: u8,
    pub milliseconds: u16,
}

/// Rufus `FatDateTimeToSystemTime`: decode a FAT date/time pair into
/// a [`DosDateTime`]. Returns `None` when the fields are invalid
/// (Rufus then zeroes the FILETIME).
pub fn fat_datetime_to_system_time(
    fat_date: u16,
    fat_time: u16,
    ten_ms: Option<u8>,
) -> Option<DosDateTime> {
    let year = 1980 + ((fat_date >> 9) & 0x7f);
    let month = ((fat_date >> 5) & 0x0f) as u8;
    let day = (fat_date & 0x1f) as u8;
    let hour = ((fat_time >> 11) & 0x1f) as u8;
    let minute = ((fat_time >> 5) & 0x3f) as u8;
    let mut second = ((fat_time & 0x1f) << 1) as u8;
    let mut milliseconds = 0u16;
    if let Some(t) = ten_ms {
        second = second.wrapping_add(t / 100);
        milliseconds = ((t % 100) as u16) * 10;
    }
    if second > 59 {
        second = 0;
    }
    if !(1..=12).contains(&month)
        || day == 0
        || day as usize
            > MONTH_LENGTHS[is_leap_year(year as i32) as usize][(month - 1) as usize] as usize
        || hour > 23
        || minute > 59
    {
        return None;
    }
    Some(DosDateTime {
        year,
        month,
        day,
        hour,
        minute,
        second,
        milliseconds,
    })
}

/// Rufus `RtlTimeFieldsToTime` (via `FatDateTimeToSystemTime`):
/// 100-nanosecond ticks since 1601-01-01 (Windows FILETIME epoch).
pub fn dos_datetime_to_filetime(dt: &DosDateTime) -> u64 {
    let mut days = days_since_epoch(dt.year as i32);
    for m in 1..dt.month {
        days += MONTH_LENGTHS[is_leap_year(dt.year as i32) as usize][(m - 1) as usize] as i64;
    }
    days += (dt.day - 1) as i64;
    let secs = days * 86400 + (dt.hour as i64) * 3600 + (dt.minute as i64) * 60 + dt.second as i64;
    (secs as u64) * 10_000_000 + (dt.milliseconds as u64) * 10_000
}

/// Rufus `Patch_COMMAND_COM`: the WinME `COMMAND.COM` (93,040 bytes)
/// must have `75 -> EB` at offset `0x6510`, after verifying the 8
/// expected bytes at `0x650C`. Patches `image` in place.
/// Returns `false` on unexpected size or binary data.
pub fn patch_command_com(image: &mut [u8]) -> bool {
    const EXPECTED: [u8; 8] = [0x15, 0x80, 0xfa, 0x03, 0x75, 0x10, 0xb8, 0x0e];
    if image.len() != 93040 {
        return false;
    }
    if image[0x650c..0x650c + 8] != EXPECTED {
        return false;
    }
    image[0x6510] = 0xeb;
    true
}

/// Rufus `Patch_IO_SYS`: the WinME `IO.SYS` (116,736 bytes) must have
/// `75 -> EB` at offset `0x3AA`, after verifying the 8 expected
/// bytes at `0x3A8`. Patches `image` in place.
pub fn patch_io_sys(image: &mut [u8]) -> bool {
    const EXPECTED: [u8; 8] = [0xfa, 0x80, 0x75, 0x09, 0x8d, 0xb6, 0x99, 0x00];
    if image.len() != 116736 {
        return false;
    }
    if image[0x3a8..0x3a8 + 8] != EXPECTED {
        return false;
    }
    image[0x3aa] = 0xeb;
    true
}

/// Rufus `ExtractFAT`: extract the file at root-directory `entry`
/// from a FAT12 floppy `image` (already sliced to the disk image).
/// Returns `(file_name, file_bytes)`; applies the WinME patches to
/// `COMMAND.COM` / `IO.SYS`. Bounds-checked like the C code.
pub fn extract_fat_entry(image: &[u8], entry: usize) -> Option<(String, Vec<u8>)> {
    let dir_off = FAT12_ROOTDIR_OFFSET + entry * FAT_BYTES_PER_DIRENT;
    let entry_bytes = image.get(dir_off..dir_off + FAT_BYTES_PER_DIRENT)?;
    let dir = parse_dir_entry(entry_bytes)?;
    let name = decode_83_name(&dir.name_83);
    let file_start = (dir.first_cluster as usize + FAT12_CLUSTER_OFFSET) * FAT12_CLUSTER_SIZE;
    let file_size = dir.file_size as usize;
    if file_start.checked_add(file_size)? > image.len() {
        return None;
    }
    let mut data = image[file_start..file_start + file_size].to_vec();
    if name.eq_ignore_ascii_case("COMMAND.COM") {
        patch_command_com(&mut data);
    } else if name.eq_ignore_ascii_case("IO.SYS") {
        patch_io_sys(&mut data);
    }
    Some((name, data))
}

/// Extracted DOS file: name + contents, as `ExtractFAT` writes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtractedDosFile {
    pub name: String,
    pub data: Vec<u8>,
    /// `true` when the file goes under `LOCALE\` (MS-DOS locale
    /// files) or the FreeDOS locale set.
    pub locale_file: bool,
}

/// Rufus `ExtractMSDOS` file routing: files after the first three
/// (`MSDOS.SYS`, `COMMAND.COM`, `IO.SYS`) — the keyboard/display
/// files — go under `LOCALE\`.
pub fn msdos_is_locale_file(index_in_extract_list: usize) -> bool {
    index_in_extract_list >= 3
}

// ---- dos_locale.c -------------------------------------------------

/// Keyboard driver files and their default codepages
/// (`kbdrv_data[]` in `dos_locale.c`).
pub const KB_DRIVER_DEFAULT_CP: &[(&str, u32)] = &[
    ("keyboard.sys", 437),
    ("keybrd2.sys", 850),
    ("keybrd3.sys", 850),
    ("keybrd4.sys", 853),
];

/// MS-DOS keyboard codes per KEYBOARD.SYS file (`ms_kb1..4`).
pub const MS_KB_LISTS: &[&[&str]] = &[
    &[
        "be", "br", "cf", "cz", "dk", "fr", "gr", "hu", "it", "la", "nl", "no", "pl", "po", "sf",
        "sg", "sl", "sp", "su", "sv", "uk", "us", "yu",
    ],
    &[
        "bg", "br", "cf", "cz", "gk", "gr", "hu", "is", "it", "no", "pl", "ro", "ru", "sl", "su",
        "sv", "tr", "uk", "us", "yc", "yu",
    ],
    &[
        "be", "bl", "cz", "dk", "fr", "gr", "hu", "it", "nl", "pl", "ru", "sf", "sg", "sl", "sp",
        "su", "sv", "uk", "ur", "us", "yu",
    ],
    &["ar", "et", "gk", "he", "pl", "us"],
];

/// FreeDOS keyboard codes per KEYBOARD.SYS file (`fd_kb1..4`).
pub const FD_KB_LISTS: &[&[&str]] = &[
    &[
        "be", "br", "cf", "co", "cz", "dk", "dv", "fr", "gr", "hu", "it", "jp", "la", "lh", "nl",
        "no", "pl", "po", "rh", "sf", "sg", "sk", "sp", "su", "sv", "uk", "us", "yu",
    ],
    &["bg", "ce", "gk", "is", "ro", "ru", "rx", "tr", "tt", "yc"],
    &[
        "az", "bl", "et", "fo", "hy", "il", "ka", "kk", "ky", "lt", "lv", "mk", "mn", "mt", "ph",
        "sq", "tj", "tm", "ur", "uz", "vi",
    ],
    &[
        "ar", "bn", "bx", "fx", "ix", "kx", "ne", "ng", "px", "sx", "ux",
    ],
];

/// Rufus `ms_get_kbdrv` / `fd_get_kbdrv`: index of the KEYBOARD.SYS
/// file (0–3) containing keyboard `kb`, or `None`.
pub fn ms_get_kbdrv(kb: &str) -> Option<usize> {
    MS_KB_LISTS.iter().position(|list| list.contains(&kb))
}
/// Look up a FreeDOS keyboard-layout name (e.g. `"us"`, `"fr"`) and return its driver index, or `None` when unknown.
pub fn fd_get_kbdrv(kb: &str) -> Option<usize> {
    FD_KB_LISTS.iter().position(|list| list.contains(&kb))
}

/// Human-readable keyboard description (`kb_to_hr`, `kb_hr_list`).
pub fn kb_to_hr(kb: &str) -> &'static str {
    match kb {
        "ar" => "Arabic",
        "bg" => "Bulgarian",
        "ch" => "Chinese",
        "us" => "US",
        "uk" => "UK",
        "fr" => "French",
        "gr" => "German",
        "it" => "Italian",
        "sp" => "Spanish",
        "ru" => "Russian",
        "jp" => "Japanese",
        "dk" => "Danish",
        "nl" => "Dutch",
        "no" => "Norwegian",
        "sv" => "Swedish",
        "su" => "Finnish",
        "pl" => "Polish",
        "cz" => "Czech",
        "hu" => "Hungarian",
        "tr" => "Turkish",
        "gk" => "Greek",
        "he" => "Hebrew",
        _ => "Unknown",
    }
}

/// Rufus `ms_get_ega`: EGA file for a codepage (MS-DOS).
pub fn ms_get_ega(cp: u32) -> Option<&'static str> {
    match cp {
        437 | 850 | 852 | 860 | 863 | 865 => Some("ega.cpi"),
        857 | 861 | 869 | 737 => Some("ega2.cpi"),
        775 | 855 | 866 => Some("ega3.cpi"),
        _ => None,
    }
}

/// Rufus `fd_get_ega`: EGA file for a codepage (FreeDOS).
pub fn fd_get_ega(cp: u32) -> Option<&'static str> {
    match cp {
        437 | 850 | 852 | 853 | 857 | 858 => Some("ega.cpx"),
        775 | 859 | 1116 | 1117 | 1118 | 1119 => Some("ega2.cpx"),
        771 | 772 | 808 | 855 | 866 | 872 => Some("ega3.cpx"),
        848 | 849 | 1125 | 1131 | 3012 | 30010 => Some("ega4.cpx"),
        113 | 737 | 851 | 869 => Some("ega5.cpx"),
        899 | 30008 | 58210 | 59829 | 60258 | 60853 => Some("ega6.cpx"),
        _ => None,
    }
}

/// Rufus `SetDOSLocale` plan: which keyboard, codepage and EGA file
/// to use, plus the `CONFIG.SYS` / `FDCONFIG.SYS` lines Rufus writes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DosLocalePlan {
    pub keyboard: String,
    pub keyboard_hr: String,
    pub codepage: u32,
    pub ega_file: String,
    pub keyboard_sys_file: String,
    /// Lines for the DOS config file.
    pub config_lines: Vec<String>,
}

/// Keyboard tables + EGA-file resolver for one DOS flavour
/// (FreeDOS vs MS-DOS): the keyboard lists and the function that
/// picks the EGA file for a codepage.
type DosLocaleTables<'a> = (&'a [&'a [&'a str]], fn(u32) -> Option<&'static str>);

/// Rufus `SetDOSLocale(path, bFreeDOS)`: resolve keyboard + codepage
/// + EGA file and build the config lines. `keyboard` is the 2-letter
///   code (default `"us"`), `codepage` the OEM codepage (default 437;
///   65001/UTF-8 falls back to the keyboard's default codepage).
pub fn set_dos_locale(keyboard: &str, codepage: u32, free_dos: bool) -> Option<DosLocalePlan> {
    let kb = if keyboard.is_empty() { "us" } else { keyboard };
    let (lists, ega_fn): DosLocaleTables<'_> = if free_dos {
        (FD_KB_LISTS, fd_get_ega)
    } else {
        (MS_KB_LISTS, ms_get_ega)
    };
    let _ = lists;
    let kbdrv = if free_dos {
        fd_get_kbdrv(kb)
    } else {
        ms_get_kbdrv(kb)
    }?;
    let kb_sys = KB_DRIVER_DEFAULT_CP[kbdrv].0;
    let default_cp = KB_DRIVER_DEFAULT_CP[kbdrv].1;
    // Rufus: GetOEMCP() may return UTF-8 (65001); fall back to the
    // keyboard's default codepage.
    let cp = if codepage == 65001 || codepage == 0 {
        default_cp
    } else {
        codepage
    };
    let ega = ega_fn(cp)?;
    let config_lines = if free_dos {
        vec![
            "MENU".to_string(),
            "12?".to_string(),
            format!("mode con codepage prepare=((%cp%) \\locale\\{ega}) > NUL"),
        ]
    } else {
        vec![
            "[1]".to_string(),
            "device=\\locale\\display.sys con=(ega,,1)".to_string(),
            "[2]".to_string(),
            format!("mode con codepage prepare=((%cp%) \\locale\\{ega}) > NUL"),
        ]
    };
    Some(DosLocalePlan {
        keyboard: kb.to_string(),
        keyboard_hr: kb_to_hr(kb).to_string(),
        codepage: cp,
        ega_file: ega.to_string(),
        keyboard_sys_file: kb_sys.to_string(),
        config_lines,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dir_entry_and_name() {
        let mut e = [0u8; 32];
        e[0..11].copy_from_slice(b"COMMAND COM");
        e[11] = 0x20;
        e[26..28].copy_from_slice(&3u16.to_le_bytes());
        e[28..32].copy_from_slice(&100u32.to_le_bytes());
        let dir = parse_dir_entry(&e).unwrap();
        assert_eq!(decode_83_name(&dir.name_83), "COMMAND.COM");
        assert_eq!(dir.first_cluster, 3);
        assert_eq!(dir.file_size, 100);
        assert!(parse_dir_entry(&[0u8; 32]).is_none());
        let mut del = e;
        del[0] = 0xe5;
        assert!(parse_dir_entry(&del).is_none());
        assert_eq!(decode_83_name(b"KEYBOARDSYS"), "KEYBOARD.SYS");
        assert_eq!(decode_83_name(b"IO      SYS"), "IO.SYS");
    }

    #[test]
    fn fat_datetime_conversion() {
        assert!(is_leap_year(2024));
        assert!(!is_leap_year(2023));
        assert!(is_leap_year(2000));
        assert!(!is_leap_year(1900));
        // 2024-06-15 10:30:00
        let date: u16 = ((2024 - 1980) << 9) | (6 << 5) | 15;
        let time: u16 = (10 << 11) | (30 << 5);
        let dt = fat_datetime_to_system_time(date, time, None).unwrap();
        assert_eq!(
            dt,
            DosDateTime {
                year: 2024,
                month: 6,
                day: 15,
                hour: 10,
                minute: 30,
                second: 0,
                milliseconds: 0
            }
        );
        // Invalid month -> None (Rufus zeroes the FILETIME).
        assert!(fat_datetime_to_system_time(0, time, None).is_none());
        // FILETIME for 1601-01-01 00:00:00 is 0.
        let epoch =
            fat_datetime_to_system_time(((1601 - 1980) as u16) << 9 | (1 << 5) | 1, 0, None);
        // Year < 1980 wraps in FAT; use the direct conversion instead.
        let dt1601 = DosDateTime {
            year: 1601,
            month: 1,
            day: 1,
            hour: 0,
            minute: 0,
            second: 0,
            milliseconds: 0,
        };
        assert_eq!(dos_datetime_to_filetime(&dt1601), 0);
        assert_eq!(days_since_epoch(1601), 0);
        assert_eq!(days_since_epoch(1602), 365);
        let _ = epoch;
    }

    #[test]
    fn winme_patches() {
        let mut cmd = vec![0u8; 93040];
        cmd[0x650c..0x650c + 8].copy_from_slice(&[0x15, 0x80, 0xfa, 0x03, 0x75, 0x10, 0xb8, 0x0e]);
        assert!(patch_command_com(&mut cmd));
        assert_eq!(cmd[0x6510], 0xeb);
        assert!(!patch_command_com(&mut [0u8; 100]));
        let mut bad = vec![0u8; 93040];
        assert!(!patch_command_com(&mut bad));
        let mut io = vec![0u8; 116736];
        io[0x3a8..0x3a8 + 8].copy_from_slice(&[0xfa, 0x80, 0x75, 0x09, 0x8d, 0xb6, 0x99, 0x00]);
        assert!(patch_io_sys(&mut io));
        assert_eq!(io[0x3aa], 0xeb);
        assert!(!patch_io_sys(&mut vec![0u8; 116736]));
    }

    #[test]
    fn extract_fat_entry_bounds() {
        // Minimal fake floppy image: root dir entry 0 = TEST.TXT,
        // cluster 2, 5 bytes at FAT12_DATA_START.
        let mut image = vec![0u8; FAT12_DATA_START + 0x200];
        let off = FAT12_ROOTDIR_OFFSET;
        image[off..off + 11].copy_from_slice(b"TEST    TXT");
        image[off + 26..off + 28].copy_from_slice(&2u16.to_le_bytes());
        image[off + 28..off + 32].copy_from_slice(&5u32.to_le_bytes());
        image[FAT12_DATA_START..FAT12_DATA_START + 5].copy_from_slice(b"hello");
        let (name, data) = extract_fat_entry(&image, 0).unwrap();
        assert_eq!(name, "TEST.TXT");
        assert_eq!(data, b"hello");
        // Out-of-bounds file size -> None.
        image[off + 28..off + 32].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
        assert!(extract_fat_entry(&image, 0).is_none());
        // Entry past the image -> None.
        assert!(extract_fat_entry(&image, 10_000).is_none());
    }

    #[test]
    fn locale_tables_and_plan() {
        assert_eq!(ms_get_kbdrv("us"), Some(0));
        assert_eq!(ms_get_kbdrv("bg"), Some(1));
        assert_eq!(ms_get_kbdrv("ar"), Some(3));
        assert_eq!(ms_get_kbdrv("zz"), None);
        assert_eq!(fd_get_kbdrv("us"), Some(0));
        assert_eq!(fd_get_kbdrv("az"), Some(2));
        assert_eq!(ms_get_ega(437), Some("ega.cpi"));
        assert_eq!(ms_get_ega(866), Some("ega3.cpi"));
        assert_eq!(ms_get_ega(9999), None);
        assert_eq!(fd_get_ega(437), Some("ega.cpx"));
        assert_eq!(fd_get_ega(866), Some("ega3.cpx"));
        assert_eq!(kb_to_hr("us"), "US");
        assert_eq!(kb_to_hr("fr"), "French");
        let plan = set_dos_locale("us", 437, true).unwrap();
        assert_eq!(plan.keyboard_sys_file, "keyboard.sys");
        assert_eq!(plan.ega_file, "ega.cpx");
        assert_eq!(plan.codepage, 437);
        // UTF-8 codepage falls back to the keyboard default.
        let plan2 = set_dos_locale("us", 65001, false).unwrap();
        assert_eq!(plan2.codepage, 437);
        assert_eq!(plan2.ega_file, "ega.cpi");
        assert!(set_dos_locale("zz", 437, true).is_none());
        assert!(msdos_is_locale_file(3));
        assert!(!msdos_is_locale_file(0));
        assert_eq!(MSDOS_EXTRACT_LIST.len(), 13);
        assert_eq!(FREEDOS_FILES.len(), 27);
        assert!(DosKind::freedos_goes_to_root(0));
        assert!(!DosKind::freedos_goes_to_root(5));
    }
}
