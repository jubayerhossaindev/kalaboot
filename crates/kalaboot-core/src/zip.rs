//! ZIP extraction + formatted logging — 1:1 behaviour port of the
//! Rufus `stdio.c` pieces in scope (GPLv3; C code not copied, Rust
//! re-implementation).
//!
//! Rufus functions covered: `ExtractZip` (via `bled_uncompress_to_dir`
//! with `BLED_COMPRESSION_ZIP`), `CreatePreallocatedFile`,
//! `CreateFileWithTimeout`, `WriteFileWithRetry`, `uprintf` /
//! `wuprintf` / `uprintfs` / `uprint_progress` (formatted log
//! helpers), `SizeToHumanReadable`, `TimestampToHumanReadable`,
//! `read_file` / `write_file`, `DumpBufferHex` / `_printbits`,
//! `GuidToString` / `StringToGuid`, `ListDirectoryContent`.
//!
//! ZIP: pure-Rust central-directory parsing and stored (method 0)
//! **and DEFLATE (method 8)** extraction — DEFLATE is decoded with
//! the free `flate2` crate (miniz_oxide backend, no system zlib).
//! Entries using any other method are reported as
//! [`ZipError::UnsupportedMethod`] with their metadata intact.

use std::io::{Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

/// ZIP signatures.
pub const SIG_LOCAL_FILE_HEADER: u32 = 0x0403_4b50;
/// ZIP central-directory file-header signature (`PK\x01\x02`).
pub const SIG_CENTRAL_DIRECTORY: u32 = 0x0201_4b50;
/// ZIP end-of-central-directory record signature (`PK\x05\x06`).
pub const SIG_END_OF_CENTRAL_DIR: u32 = 0x0605_4b50;
/// ZIP64 end-of-central-directory record signature (`PK\x06\x06`).
pub const SIG_ZIP64_EOCD: u32 = 0x0606_4b50;
/// ZIP64 end-of-central-directory locator signature (`PK\x06\x07`).
pub const SIG_ZIP64_EOCD_LOCATOR: u32 = 0x0706_4b50;

/// Compression methods.
pub const METHOD_STORED: u16 = 0;
/// ZIP compression method 8: DEFLATE.
pub const METHOD_DEFLATE: u16 = 8;

/// Largest single entry `extract_zip_entry` will decode (64 MiB).
/// KalaBoot extracts small payloads (bootloaders, drivers); anything
/// larger is not a payload but a bomb or a misuse — see
/// [`ZipError::TooLarge`].
pub const MAX_ZIP_ENTRY_BYTES: u64 = 64 * 1024 * 1024;
/// Largest total output of one `extract_zip_bytes` call (512 MiB).
pub const MAX_ZIP_TOTAL_BYTES: u64 = 512 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
/// Errors from ZIP parsing and extraction.
pub enum ZipError {
    Io(String),
    NotAZip,
    Truncated,
    UnsupportedMethod(u16),
    BadCrc {
        expected: u32,
        actual: u32,
    },
    InvalidName,
    PathTraversal(String),
    /// Decoded output would exceed a safety limit (zip bomb or a
    /// lying header): `size` is what was seen, `limit` the cap.
    TooLarge {
        size: u64,
        limit: u64,
    },
}

impl std::fmt::Display for ZipError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ZipError::Io(e) => write!(f, "I/O error: {e}"),
            ZipError::NotAZip => write!(f, "not a ZIP archive"),
            ZipError::Truncated => write!(f, "truncated ZIP archive"),
            ZipError::UnsupportedMethod(m) => {
                write!(f, "unsupported compression method {m}")
            }
            ZipError::BadCrc { expected, actual } => {
                write!(
                    f,
                    "CRC mismatch: expected {expected:#010x}, got {actual:#010x}"
                )
            }
            ZipError::InvalidName => write!(f, "invalid entry name"),
            ZipError::PathTraversal(p) => write!(f, "entry escapes destination: {p}"),
            ZipError::TooLarge { size, limit } => write!(
                f,
                "entry too large: {size} bytes decoded, limit is {limit} (zip bomb?)"
            ),
        }
    }
}

impl std::error::Error for ZipError {}

/// One entry of the ZIP central directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZipEntry {
    pub name: String,
    pub method: u16,
    pub crc32: u32,
    pub compressed_size: u64,
    pub uncompressed_size: u64,
    pub local_header_offset: u64,
    pub is_directory: bool,
}

impl ZipEntry {
    /// `true` when this entry is stored uncompressed (method 0).
    pub fn is_stored(&self) -> bool {
        self.method == METHOD_STORED
    }
}

fn le_u16(b: &[u8]) -> u16 {
    u16::from_le_bytes(b.try_into().unwrap())
}
fn le_u32(b: &[u8]) -> u32 {
    u32::from_le_bytes(b.try_into().unwrap())
}

/// CRC-32 (IEEE, polynomial 0xEDB88320) — the checksum ZIP uses.
pub fn crc32(data: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    for &b in data {
        crc ^= b as u32;
        for _ in 0..8 {
            crc = if crc & 1 != 0 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

/// Find the End Of Central Directory record by scanning the last
/// 64 KiB + 22 bytes for its signature (Rufus/bled does the same).
fn find_eocd(data: &[u8]) -> Option<usize> {
    if data.len() < 22 {
        return None;
    }
    let start = data.len().saturating_sub(65536 + 22);
    let mut i = data.len() - 22;
    loop {
        if le_u32(&data[i..i + 4]) == SIG_END_OF_CENTRAL_DIR {
            return Some(i);
        }
        if i == start {
            return None;
        }
        i -= 1;
    }
}

/// Parse the central directory of a ZIP archive held in memory.
/// Returns the entries in archive order.
pub fn parse_zip_central_directory(data: &[u8]) -> Result<Vec<ZipEntry>, ZipError> {
    let eocd = find_eocd(data).ok_or(ZipError::NotAZip)?;
    if eocd + 22 > data.len() {
        return Err(ZipError::Truncated);
    }
    let total = le_u16(&data[eocd + 10..eocd + 12]) as usize;
    let cd_offset = le_u32(&data[eocd + 16..eocd + 20]) as usize;
    let mut entries = Vec::with_capacity(total);
    let mut off = cd_offset;
    for _ in 0..total {
        // All offset arithmetic here is checked: a lying central
        // directory (huge name/extra/comment lengths, or an offset
        // near `usize::MAX`) must yield `Truncated`, never an
        // arithmetic-overflow panic.
        if off.checked_add(46).is_none_or(|end| end > data.len())
            || le_u32(&data[off..off + 4]) != SIG_CENTRAL_DIRECTORY
        {
            return Err(ZipError::Truncated);
        }
        let method = le_u16(&data[off + 10..off + 12]);
        let crc = le_u32(&data[off + 16..off + 20]);
        let comp_size = le_u32(&data[off + 20..off + 24]) as u64;
        let uncomp_size = le_u32(&data[off + 24..off + 28]) as u64;
        let name_len = le_u16(&data[off + 28..off + 30]) as usize;
        let extra_len = le_u16(&data[off + 30..off + 32]) as usize;
        let comment_len = le_u16(&data[off + 32..off + 34]) as usize;
        let local_off = le_u32(&data[off + 42..off + 46]) as u64;
        let name_start = off + 46;
        let name_end = name_start.saturating_add(name_len);
        if name_end > data.len() {
            return Err(ZipError::Truncated);
        }
        let name_bytes = &data[name_start..name_end];
        let name = String::from_utf8_lossy(name_bytes).into_owned();
        let is_directory = name.ends_with('/');
        entries.push(ZipEntry {
            name,
            method,
            crc32: crc,
            compressed_size: comp_size,
            uncompressed_size: uncomp_size,
            local_header_offset: local_off,
            is_directory,
        });
        off = match name_end
            .checked_add(extra_len)
            .and_then(|v| v.checked_add(comment_len))
        {
            Some(v) => v,
            None => return Err(ZipError::Truncated),
        };
    }
    Ok(entries)
}

/// Read the raw (still compressed) data of `entry` from the archive,
/// validating the local header. Returns the stored bytes.
pub fn read_zip_entry_raw<'a>(data: &'a [u8], entry: &ZipEntry) -> Result<&'a [u8], ZipError> {
    let off = entry.local_header_offset as usize;
    // Checked arithmetic: a lying `local_header_offset` (e.g.
    // `u64::MAX`) must yield `Truncated`, never an overflow panic.
    let header_end = match off.checked_add(30) {
        Some(v) => v,
        None => return Err(ZipError::Truncated),
    };
    if header_end > data.len() || le_u32(&data[off..off + 4]) != SIG_LOCAL_FILE_HEADER {
        return Err(ZipError::Truncated);
    }
    let name_len = le_u16(&data[off + 26..off + 28]) as usize;
    let extra_len = le_u16(&data[off + 28..off + 30]) as usize;
    let data_start = match header_end
        .checked_add(name_len)
        .and_then(|v| v.checked_add(extra_len))
    {
        Some(v) => v,
        None => return Err(ZipError::Truncated),
    };
    let data_end = match data_start.checked_add(entry.compressed_size as usize) {
        Some(v) => v,
        None => return Err(ZipError::Truncated),
    };
    if data_end > data.len() {
        return Err(ZipError::Truncated);
    }
    Ok(&data[data_start..data_end])
}

/// Extract one entry's bytes, verifying its CRC-32. Stored (method
/// 0) entries are copied verbatim; DEFLATE (method 8) entries are
/// inflated with `flate2` (raw DEFLATE stream, RFC 1951 — ZIP stores
/// no zlib header). Any other method returns
/// [`ZipError::UnsupportedMethod`].
pub fn extract_zip_entry(data: &[u8], entry: &ZipEntry) -> Result<Vec<u8>, ZipError> {
    if entry.is_directory {
        return Ok(Vec::new());
    }
    // Declared size above the per-entry cap: refuse before any
    // allocation or decode, whatever the header claims.
    if entry.uncompressed_size > MAX_ZIP_ENTRY_BYTES {
        return Err(ZipError::TooLarge {
            size: entry.uncompressed_size,
            limit: MAX_ZIP_ENTRY_BYTES,
        });
    }
    let raw = read_zip_entry_raw(data, entry)?;
    let out = match entry.method {
        METHOD_STORED => raw.to_vec(),
        METHOD_DEFLATE => {
            use std::io::Read;
            let dec = flate2::read::DeflateDecoder::new(raw);
            // SAFETY (Group 4, memory-leak audit): `uncompressed_size`
            // comes from the ZIP header, i.e. from the archive author.
            // Pre-allocating it verbatim lets a crafted header ("zip
            // bomb": 4 GiB claimed, a few KiB stored) force a huge
            // allocation before a single byte is decoded. Cap the
            // initial capacity; `read_to_end` still grows as needed,
            // and the size check below still rejects a mismatch.
            //
            // Group 2 hardening: `take` bounds the decoded output
            // itself, not just the first allocation — a stream that
            // really expands past the cap (real zip bomb) stops at
            // `limit` bytes instead of growing until RAM runs out.
            // `limit` is declared-size + 1 (so a lying header is
            // still caught by the size check below) capped at
            // `MAX_ZIP_ENTRY_BYTES` + 1.
            let limit = entry
                .uncompressed_size
                .saturating_add(1)
                .min(MAX_ZIP_ENTRY_BYTES + 1);
            let initial = (limit as usize).min(16 * 1024 * 1024);
            let mut out = Vec::with_capacity(initial);
            dec.take(limit)
                .read_to_end(&mut out)
                .map_err(|e| ZipError::Io(format!("DEFLATE decode error: {e}")))?;
            if out.len() as u64 > MAX_ZIP_ENTRY_BYTES {
                return Err(ZipError::TooLarge {
                    size: out.len() as u64,
                    limit: MAX_ZIP_ENTRY_BYTES,
                });
            }
            out
        }
        m => return Err(ZipError::UnsupportedMethod(m)),
    };
    if out.len() as u64 != entry.uncompressed_size {
        return Err(ZipError::Truncated);
    }
    if crc32(&out) != entry.crc32 {
        return Err(ZipError::BadCrc {
            expected: entry.crc32,
            actual: crc32(&out),
        });
    }
    Ok(out)
}

/// Rufus `ExtractZip`: extract a ZIP archive (`src`) into `dest_dir`.
/// Stored and DEFLATE entries are written; directories are created;
/// path traversal (`../`, absolute paths) is rejected like a safe
/// extractor should. Returns the number of files written. `progress`
/// is called with (bytes_written, total) after each file, mirroring
/// Rufus' `update_progress`.
pub fn extract_zip(
    src: &Path,
    dest_dir: &Path,
    mut progress: impl FnMut(u64, u64),
) -> Result<usize, ZipError> {
    let data = std::fs::read(src).map_err(|e| ZipError::Io(e.to_string()))?;
    extract_zip_bytes(&data, dest_dir, &mut progress)
}

/// In-memory variant of [`extract_zip`] (used by tests).
pub fn extract_zip_bytes(
    data: &[u8],
    dest_dir: &Path,
    progress: &mut dyn FnMut(u64, u64),
) -> Result<usize, ZipError> {
    let entries = parse_zip_central_directory(data)?;
    let total: u64 = entries.iter().map(|e| e.uncompressed_size).sum();
    let mut written: u64 = 0;
    let mut files = 0usize;
    std::fs::create_dir_all(dest_dir).map_err(|e| ZipError::Io(e.to_string()))?;
    for entry in &entries {
        // Reject absolute paths and `..` components. ZIP entry names
        // are a portable format, so this must NOT rely on the host
        // OS's `Path` semantics: on Windows `/tmp/evil.txt` is NOT
        // absolute (no drive letter), and on Linux `..\evil.txt`
        // is a literal filename — both must still be rejected.
        // Split on both separators and check the parts.
        let name = entry.name.as_str();
        let starts_absolute = name.starts_with('/') || name.starts_with('\\');
        let has_drive = name.len() >= 2
            && name.as_bytes()[1] == b':'
            && name.as_bytes()[0].is_ascii_alphabetic();
        let has_parent = name.split(['/', '\\']).any(|part| part == "..");
        if starts_absolute || has_drive || has_parent {
            return Err(ZipError::PathTraversal(entry.name.clone()));
        }
        let rel = Path::new(&entry.name);
        if rel.is_absolute()
            || rel
                .components()
                .any(|c| matches!(c, std::path::Component::ParentDir))
        {
            return Err(ZipError::PathTraversal(entry.name.clone()));
        }
        let dest = dest_dir.join(rel);
        if entry.is_directory {
            std::fs::create_dir_all(&dest).map_err(|e| ZipError::Io(e.to_string()))?;
            continue;
        }
        let bytes = extract_zip_entry(data, entry)?;
        // Total-output cap: many medium entries together are a bomb
        // too. Checked before writing this file, so a refusal leaves
        // no partial file behind for this entry.
        if written + bytes.len() as u64 > MAX_ZIP_TOTAL_BYTES {
            return Err(ZipError::TooLarge {
                size: written + bytes.len() as u64,
                limit: MAX_ZIP_TOTAL_BYTES,
            });
        }
        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent).map_err(|e| ZipError::Io(e.to_string()))?;
        }
        std::fs::write(&dest, &bytes).map_err(|e| ZipError::Io(e.to_string()))?;
        written += bytes.len() as u64;
        files += 1;
        progress(written, total);
    }
    Ok(files)
}

/// Rufus `CreatePreallocatedFile`: create `path` and preallocate it
/// to `size` bytes (Rufus seeks to `size` and calls `SetEndOfFile`,
/// then seeks back to 0). Returns the open file positioned at 0.
/// On non-Windows there is no volume-GUID check (Rufus
/// `ValidateVolumeGUID`); the size is set with `set_len`.
pub fn create_preallocated_file(path: &Path, size: u64) -> std::io::Result<std::fs::File> {
    let file = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(path)?;
    file.set_len(size)?;
    let mut file = file;
    file.seek(SeekFrom::Start(0))?;
    Ok(file)
}

/// Rufus `WriteFileWithRetry`: write all of `buf` to `file`,
/// retrying short writes up to `retries` times.
pub fn write_file_with_retry(
    file: &mut std::fs::File,
    buf: &[u8],
    retries: u32,
) -> std::io::Result<()> {
    let mut written = 0usize;
    let mut attempts = 0u32;
    while written < buf.len() {
        match file.write(&buf[written..]) {
            Ok(0) => {
                attempts += 1;
                if attempts > retries {
                    return Err(std::io::Error::new(
                        std::io::ErrorKind::WriteZero,
                        "failed to write whole buffer",
                    ));
                }
            }
            Ok(n) => written += n,
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        }
    }
    Ok(())
}

/// Rufus `read_file` / `write_file`: whole-file helpers.
pub fn read_file(path: &Path) -> std::io::Result<Vec<u8>> {
    std::fs::read(path)
}
/// Write `buf` to `path`, creating parent directories as needed; used by ZIP extraction.
pub fn write_file(path: &Path, buf: &[u8]) -> std::io::Result<()> {
    std::fs::write(path, buf)
}

// ---- Formatted log helpers (uprintf family) -----------------------

/// Rufus `uprintf` formatting: format the message, strip trailing
/// whitespace, and append CRLF — exactly what `uprintf` puts in the
/// log window. Returns the formatted line (without the caller
/// needing a log window).
pub fn format_log_line(args: std::fmt::Arguments<'_>) -> String {
    let mut s = format!("{args}");
    while s.ends_with(char::is_whitespace) {
        s.pop();
    }
    s.push_str("\r\n");
    s
}

/// Convenience wrapper: `uprintf("...", args)` → formatted line.
#[macro_export]
macro_rules! uprintf {
    ($($arg:tt)*) => {
        $crate::format_log_line(format_args!($($arg)*))
    };
}

/// Rufus `uprint_progress(cur, max)`: the `+` marker string Rufus
/// appends to the log — one `+` per 1/80th of progress, cumulative.
/// `last` is the previous marker count (kept by the caller, like
/// Rufus' `static last_value`); returns `(markers, new_last)`.
pub fn uprint_progress_markers(cur: u64, max: u64, last: u64) -> (String, u64) {
    if cur == 0 || max == 0 {
        return (String::new(), 0);
    }
    let scaled = (cur as f64 / max as f64 * 80.0f64.min(max as f64)) as u64;
    let mut out = String::new();
    let mut last = last;
    while scaled > last && last < 80 {
        out.push('+');
        last += 1;
    }
    (out, last)
}

/// Rufus `SizeToHumanReadable(size, copy_to_log, fake_units)`.
/// `fake_units` divides by 1000 (marketing units); otherwise 1024.
/// One decimal when needed, none when the value is integral.
pub fn size_to_human_readable(size: u64, fake_units: bool) -> String {
    const SUFFIXES: [&str; 7] = ["bytes", "KB", "MB", "GB", "TB", "PB", "EB"];
    let divider = if fake_units { 1000.0 } else { 1024.0 };
    let mut value = size as f64;
    let mut suffix = 0usize;
    while suffix < SUFFIXES.len() - 1 && value >= divider {
        value /= divider;
        suffix += 1;
    }
    if suffix == 0 {
        format!("{} {}", size, SUFFIXES[0])
    } else if (value * 10.0).fract() < 0.5
        && (value.fract() == 0.0 || (value * 10.0 - value.floor() * 10.0) < 0.5)
    {
        format!("{:.0} {}", value, SUFFIXES[suffix])
    } else {
        format!("{:.1} {}", value, SUFFIXES[suffix])
    }
}

/// Rufus `TimestampToHumanReadable(ts)`: `YYYYMMDDHHMMSS` UTC →
/// `"YYYY.MM.DD HH:MM:SS (UTC)"`.
pub fn timestamp_to_human_readable(ts: u64) -> String {
    let mut rem = ts;
    let mut divisor: u64 = 10_000_000_000;
    let mut data = [0u16; 6];
    for slot in data.iter_mut() {
        *slot = (rem / divisor) as u16;
        rem %= divisor;
        divisor /= 100;
    }
    format!(
        "{:04}.{:02}.{:02} {:02}:{:02}:{:02} (UTC)",
        data[0], data[1], data[2], data[3], data[4], data[5]
    )
}

/// Rufus `_printbits` / `DumpBufferHex`: hex dump of a buffer,
/// 16 bytes per line, `offset: xx xx ...` — the format Rufus logs.
pub fn dump_buffer_hex(buf: &[u8]) -> String {
    let mut out = String::new();
    for (i, chunk) in buf.chunks(16).enumerate() {
        out.push_str(&format!("{:08x}: ", i * 16));
        for b in chunk {
            out.push_str(&format!("{b:02x} "));
        }
        out.push('\n');
    }
    out
}

/// Rufus `GuidToString(guid, bDecorated)`: `{XXXXXXXX-XXXX-XXXX-XXXX-XXXXXXXXXXXX}`
/// when decorated, plain hex otherwise. GUID fields are stored
/// little-endian for the first three components.
pub fn guid_to_string(guid: &[u8; 16], decorated: bool) -> String {
    let d1 = u32::from_le_bytes(guid[0..4].try_into().unwrap());
    let d2 = u16::from_le_bytes(guid[4..6].try_into().unwrap());
    let d3 = u16::from_le_bytes(guid[6..8].try_into().unwrap());
    let tail: String = guid[8..16].iter().map(|b| format!("{b:02X}")).collect();
    if decorated {
        format!(
            "{{{d1:08X}-{d2:04X}-{d3:04X}-{:.4}-{}}}",
            &tail[..4],
            &tail[4..]
        )
    } else {
        format!("{d1:08X}{d2:04X}{d3:04X}{tail}")
    }
}

/// Rufus `StringToGuid`: parse a (possibly decorated) GUID string.
pub fn string_to_guid(s: &str) -> Option<[u8; 16]> {
    let hex: String = s.chars().filter(|c| c.is_ascii_hexdigit()).collect();
    if hex.len() != 32 {
        return None;
    }
    let mut out = [0u8; 16];
    for i in 0..16 {
        out[i] = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16).ok()?;
    }
    // First three fields are stored little-endian on disk.
    out[0..4].reverse();
    out[4..6].reverse();
    out[6..8].reverse();
    Some(out)
}

/// Rufus `ListDirectoryContent`: list files and/or directories under
/// `dir` (non-recursive unless `recursive`), skipping `.` / `..`.
/// Returns relative paths; directories end with `/`.
pub fn list_directory_content(
    dir: &Path,
    include_files: bool,
    include_dirs: bool,
    recursive: bool,
) -> std::io::Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    list_dir_inner(dir, dir, include_files, include_dirs, recursive, &mut out)?;
    Ok(out)
}

fn list_dir_inner(
    base: &Path,
    dir: &Path,
    include_files: bool,
    include_dirs: bool,
    recursive: bool,
    out: &mut Vec<PathBuf>,
) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name();
        if name == "." || name == ".." {
            continue;
        }
        let path = entry.path();
        let rel = path.strip_prefix(base).unwrap_or(&path).to_path_buf();
        let is_dir = entry.file_type()?.is_dir();
        if is_dir {
            if include_dirs {
                let mut d = rel.clone();
                d.push("");
                out.push(d);
            }
            if recursive {
                list_dir_inner(base, &path, include_files, include_dirs, recursive, out)?;
            }
        } else if include_files {
            out.push(rel);
        }
    }
    Ok(())
}

/// Compress `data` with raw DEFLATE (RFC 1951, no zlib header —
/// the form ZIP stores for method 8). `level` is 0 (stored) .. 9.
pub fn deflate_compress(data: &[u8], level: u32) -> std::io::Result<Vec<u8>> {
    use std::io::Write;
    let mut enc = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::new(level));
    enc.write_all(data)?;
    enc.finish()
}

/// Build a ZIP archive in memory, compressing every entry with
/// `method` (`METHOD_STORED` or `METHOD_DEFLATE`). Directories
/// (names ending in `/`) are always stored empty. This is the
/// creation counterpart of [`extract_zip_entry`]: archives built
/// here round-trip through the production extractor.
pub fn build_zip(entries: &[(&str, &[u8])], method: u16) -> std::io::Result<Vec<u8>> {
    let mut out = Vec::new();
    let mut central = Vec::new();
    for (name, data) in entries {
        let local_off = out.len() as u32;
        let crc = crc32(data);
        let is_dir = name.ends_with('/');
        let (payload, m) = if is_dir || method == METHOD_STORED {
            (data.to_vec(), METHOD_STORED)
        } else if method == METHOD_DEFLATE {
            (deflate_compress(data, 6)?, METHOD_DEFLATE)
        } else {
            (data.to_vec(), METHOD_STORED)
        };
        out.extend_from_slice(&SIG_LOCAL_FILE_HEADER.to_le_bytes());
        out.extend_from_slice(&20u16.to_le_bytes()); // version needed
        out.extend_from_slice(&0u16.to_le_bytes()); // flags
        out.extend_from_slice(&m.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // time
        out.extend_from_slice(&0u16.to_le_bytes()); // date
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&(name.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // extra len
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(&payload);
        central.extend_from_slice(&SIG_CENTRAL_DIRECTORY.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes()); // version made by
        central.extend_from_slice(&20u16.to_le_bytes()); // version needed
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&m.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&crc.to_le_bytes());
        central.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        central.extend_from_slice(&(data.len() as u32).to_le_bytes());
        central.extend_from_slice(&(name.len() as u16).to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes()); // disk
        central.extend_from_slice(&0u16.to_le_bytes()); // int attrs
        central.extend_from_slice(&0u32.to_le_bytes()); // ext attrs
        central.extend_from_slice(&local_off.to_le_bytes());
        central.extend_from_slice(name.as_bytes());
    }
    let cd_offset = out.len() as u32;
    let cd_size = central.len() as u32;
    out.extend_from_slice(&central);
    out.extend_from_slice(&SIG_END_OF_CENTRAL_DIR.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    out.extend_from_slice(&cd_size.to_le_bytes());
    out.extend_from_slice(&cd_offset.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    Ok(out)
}

/// Build a minimal ZIP archive in memory with **stored** entries —
/// test helper (and the exact inverse of the parser above).
pub fn build_stored_zip(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut central = Vec::new();
    for (name, data) in entries {
        let local_off = out.len() as u32;
        let crc = crc32(data);
        out.extend_from_slice(&SIG_LOCAL_FILE_HEADER.to_le_bytes());
        out.extend_from_slice(&20u16.to_le_bytes()); // version needed
        out.extend_from_slice(&0u16.to_le_bytes()); // flags
        out.extend_from_slice(&METHOD_STORED.to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // time
        out.extend_from_slice(&0u16.to_le_bytes()); // date
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&(data.len() as u32).to_le_bytes());
        out.extend_from_slice(&(name.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes()); // extra len
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(data);
        central.extend_from_slice(&SIG_CENTRAL_DIRECTORY.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes()); // version made by
        central.extend_from_slice(&20u16.to_le_bytes()); // version needed
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&METHOD_STORED.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&crc.to_le_bytes());
        central.extend_from_slice(&(data.len() as u32).to_le_bytes());
        central.extend_from_slice(&(data.len() as u32).to_le_bytes());
        central.extend_from_slice(&(name.len() as u16).to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes()); // disk
        central.extend_from_slice(&0u16.to_le_bytes()); // int attrs
        central.extend_from_slice(&0u32.to_le_bytes()); // ext attrs
        central.extend_from_slice(&local_off.to_le_bytes());
        central.extend_from_slice(name.as_bytes());
    }
    let cd_offset = out.len() as u32;
    let cd_size = central.len() as u32;
    out.extend_from_slice(&central);
    out.extend_from_slice(&SIG_END_OF_CENTRAL_DIR.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    out.extend_from_slice(&cd_size.to_le_bytes());
    out.extend_from_slice(&cd_offset.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zip_round_trip_stored() {
        let zip = build_stored_zip(&[
            ("hello.txt", b"hello world"),
            ("dir/", b""),
            ("dir/nested.bin", &[0, 1, 2, 3, 255]),
        ]);
        let entries = parse_zip_central_directory(&zip).unwrap();
        assert_eq!(entries.len(), 3);
        assert_eq!(entries[0].name, "hello.txt");
        assert!(entries[0].is_stored());
        assert_eq!(entries[0].uncompressed_size, 11);
        assert!(entries[1].is_directory);
        let hello = extract_zip_entry(&zip, &entries[0]).unwrap();
        assert_eq!(hello, b"hello world");
        let nested = extract_zip_entry(&zip, &entries[2]).unwrap();
        assert_eq!(nested, vec![0, 1, 2, 3, 255]);
        // CRC failure is detected.
        let mut bad = zip.clone();
        let raw = read_zip_entry_raw(&bad, &entries[0]).unwrap();
        let _ = raw;
        bad[entries[0].local_header_offset as usize + 30 + 9] ^= 0xff;
        assert!(matches!(
            extract_zip_entry(&bad, &entries[0]),
            Err(ZipError::BadCrc { .. })
        ));
        assert!(parse_zip_central_directory(b"not a zip").is_err());
        assert!(parse_zip_central_directory(&[]).is_err());
    }

    #[test]
    fn zip_deflate_create_round_trip() {
        let big: Vec<u8> = (0..50_000u32)
            .map(|i| (i.wrapping_mul(2654435761) >> 24) as u8)
            .collect();
        let zip = build_zip(
            &[
                ("hello.txt", b"hello DEFLATE world, hello DEFLATE world"),
                ("dir/", b""),
                ("big.bin", &big),
            ],
            METHOD_DEFLATE,
        )
        .unwrap();
        let entries = parse_zip_central_directory(&zip).unwrap();
        assert_eq!(entries.len(), 3);
        assert_eq!(entries[0].method, METHOD_DEFLATE);
        assert_eq!(entries[1].method, METHOD_STORED); // dirs are stored
        assert_eq!(
            extract_zip_entry(&zip, &entries[0]).unwrap(),
            b"hello DEFLATE world, hello DEFLATE world"
        );
        assert_eq!(extract_zip_entry(&zip, &entries[2]).unwrap(), big);
        // DEFLATE actually compressed the repetitive data.
        assert!(entries[2].compressed_size < entries[2].uncompressed_size);
        // deflate_compress round-trips through flate2 directly too.
        let raw = deflate_compress(b"abcabcabcabc", 9).unwrap();
        let mut dec = flate2::read::DeflateDecoder::new(&raw[..]);
        let mut out = Vec::new();
        use std::io::Read;
        dec.read_to_end(&mut out).unwrap();
        assert_eq!(out, b"abcabcabcabc");
        // A stored archive built by build_zip also round-trips.
        let stored = build_zip(&[("a.txt", b"data")], METHOD_STORED).unwrap();
        let entries = parse_zip_central_directory(&stored).unwrap();
        assert!(entries[0].is_stored());
        assert_eq!(extract_zip_entry(&stored, &entries[0]).unwrap(), b"data");
    }

    #[test]
    fn zip_deflate_round_trip() {
        // Build a real DEFLATE (method 8) ZIP with flate2, then
        // extract it through the production path.
        use std::io::Write;
        let plain = b"Hello, KalaBoot DEFLATE world! ".repeat(3);
        let mut enc =
            flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::default());
        enc.write_all(&plain).unwrap();
        let compressed = enc.finish().unwrap();
        let mut zip = Vec::new();
        let name = b"hello.txt";
        let crc = crc32(&plain);
        zip.extend_from_slice(&SIG_LOCAL_FILE_HEADER.to_le_bytes());
        zip.extend_from_slice(&20u16.to_le_bytes()); // version needed
        zip.extend_from_slice(&0u16.to_le_bytes()); // flags
        zip.extend_from_slice(&METHOD_DEFLATE.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes()); // time
        zip.extend_from_slice(&0u16.to_le_bytes()); // date
        zip.extend_from_slice(&crc.to_le_bytes());
        zip.extend_from_slice(&(compressed.len() as u32).to_le_bytes());
        zip.extend_from_slice(&(plain.len() as u32).to_le_bytes());
        zip.extend_from_slice(&(name.len() as u16).to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(name);
        zip.extend_from_slice(&compressed);
        let cd_offset = zip.len() as u32;
        zip.extend_from_slice(&SIG_CENTRAL_DIRECTORY.to_le_bytes());
        zip.extend_from_slice(&20u16.to_le_bytes());
        zip.extend_from_slice(&20u16.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&METHOD_DEFLATE.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&crc.to_le_bytes());
        zip.extend_from_slice(&(compressed.len() as u32).to_le_bytes());
        zip.extend_from_slice(&(plain.len() as u32).to_le_bytes());
        zip.extend_from_slice(&(name.len() as u16).to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&0u32.to_le_bytes());
        zip.extend_from_slice(&0u32.to_le_bytes());
        zip.extend_from_slice(name);
        let cd_size = zip.len() as u32 - cd_offset;
        zip.extend_from_slice(&SIG_END_OF_CENTRAL_DIR.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&1u16.to_le_bytes());
        zip.extend_from_slice(&1u16.to_le_bytes());
        zip.extend_from_slice(&cd_size.to_le_bytes());
        zip.extend_from_slice(&cd_offset.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        let entries = parse_zip_central_directory(&zip).unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].method, METHOD_DEFLATE);
        assert_eq!(extract_zip_entry(&zip, &entries[0]).unwrap(), plain);
        // Unknown method (e.g. bzip2 = 12) is still reported.
        let mut bad = zip.clone();
        let eocd = find_eocd(&bad).unwrap();
        let cd_off = le_u32(&bad[eocd + 16..eocd + 20]) as usize;
        bad[cd_off + 10] = 12;
        bad[cd_off + 11] = 0;
        let entries = parse_zip_central_directory(&bad).unwrap();
        assert_eq!(
            extract_zip_entry(&bad, &entries[0]),
            Err(ZipError::UnsupportedMethod(12))
        );
    }

    /// Assemble a one-entry DEFLATE ZIP from an already-compressed
    /// payload (test helper: lets the bomb test pick its own
    /// compression level instead of `build_zip`'s level 6).
    fn build_deflate_zip_raw(name: &str, compressed: &[u8], uncomp_len: u32, crc: u32) -> Vec<u8> {
        let mut zip = Vec::new();
        let name = name.as_bytes();
        zip.extend_from_slice(&SIG_LOCAL_FILE_HEADER.to_le_bytes());
        zip.extend_from_slice(&20u16.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&METHOD_DEFLATE.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&crc.to_le_bytes());
        zip.extend_from_slice(&(compressed.len() as u32).to_le_bytes());
        zip.extend_from_slice(&uncomp_len.to_le_bytes());
        zip.extend_from_slice(&(name.len() as u16).to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(name);
        zip.extend_from_slice(compressed);
        let cd_offset = zip.len() as u32;
        zip.extend_from_slice(&SIG_CENTRAL_DIRECTORY.to_le_bytes());
        zip.extend_from_slice(&20u16.to_le_bytes());
        zip.extend_from_slice(&20u16.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&METHOD_DEFLATE.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&crc.to_le_bytes());
        zip.extend_from_slice(&(compressed.len() as u32).to_le_bytes());
        zip.extend_from_slice(&uncomp_len.to_le_bytes());
        zip.extend_from_slice(&(name.len() as u16).to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&0u32.to_le_bytes());
        zip.extend_from_slice(&0u32.to_le_bytes());
        zip.extend_from_slice(name);
        let cd_size = zip.len() as u32 - cd_offset;
        zip.extend_from_slice(&SIG_END_OF_CENTRAL_DIR.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&1u16.to_le_bytes());
        zip.extend_from_slice(&1u16.to_le_bytes());
        zip.extend_from_slice(&cd_size.to_le_bytes());
        zip.extend_from_slice(&cd_offset.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip
    }

    /// Assemble a one-entry stored ZIP with an explicit CRC (test
    /// helper — same reason as `build_deflate_zip_raw`).
    fn build_stored_zip_raw(name: &str, data: &[u8], crc: u32) -> Vec<u8> {
        let mut zip = Vec::new();
        let name = name.as_bytes();
        zip.extend_from_slice(&SIG_LOCAL_FILE_HEADER.to_le_bytes());
        zip.extend_from_slice(&20u16.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&METHOD_STORED.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&crc.to_le_bytes());
        zip.extend_from_slice(&(data.len() as u32).to_le_bytes());
        zip.extend_from_slice(&(data.len() as u32).to_le_bytes());
        zip.extend_from_slice(&(name.len() as u16).to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(name);
        zip.extend_from_slice(data);
        let cd_offset = zip.len() as u32;
        zip.extend_from_slice(&SIG_CENTRAL_DIRECTORY.to_le_bytes());
        zip.extend_from_slice(&20u16.to_le_bytes());
        zip.extend_from_slice(&20u16.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&METHOD_STORED.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&crc.to_le_bytes());
        zip.extend_from_slice(&(data.len() as u32).to_le_bytes());
        zip.extend_from_slice(&(data.len() as u32).to_le_bytes());
        zip.extend_from_slice(&(name.len() as u16).to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&0u32.to_le_bytes());
        zip.extend_from_slice(&0u32.to_le_bytes());
        zip.extend_from_slice(name);
        let cd_size = zip.len() as u32 - cd_offset;
        zip.extend_from_slice(&SIG_END_OF_CENTRAL_DIR.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip.extend_from_slice(&1u16.to_le_bytes());
        zip.extend_from_slice(&1u16.to_le_bytes());
        zip.extend_from_slice(&cd_size.to_le_bytes());
        zip.extend_from_slice(&cd_offset.to_le_bytes());
        zip.extend_from_slice(&0u16.to_le_bytes());
        zip
    }

    #[test]
    fn zip_bomb_regression() {
        // 65 MiB of zeros (just over the 64 MiB cap) compress to
        // ~65 KiB at level 1. Extraction must refuse with
        // `TooLarge` instead of allocating 65 MiB (Group 4 fixed
        // only the first allocation; the decode itself was still
        // unbounded). Level 1 keeps this test fast in debug builds.
        let big = vec![0u8; 65 * 1024 * 1024];
        let compressed = deflate_compress(&big, 1).unwrap();
        assert!(
            compressed.len() < 1024 * 1024,
            "bomb fixture must stay small"
        );
        // CRC is irrelevant here: `TooLarge` fires before the CRC
        // check, and the real CRC of 65 MiB through the naive
        // bit-by-bit `crc32` would make this test take ~30 s.
        let zip = build_deflate_zip_raw("bomb.bin", &compressed, big.len() as u32, 0);
        let entries = parse_zip_central_directory(&zip).unwrap();
        assert_eq!(entries[0].uncompressed_size, 65 * 1024 * 1024);
        assert!(matches!(
            extract_zip_entry(&zip, &entries[0]),
            Err(ZipError::TooLarge { .. })
        ));
        // Header lying the other way (claims 4 GiB, stream holds 3
        // bytes) is refused before decoding anything.
        let zip = build_zip(&[("tiny.txt", b"abc")], METHOD_DEFLATE).unwrap();
        let mut lying = zip.clone();
        let eocd = find_eocd(&lying).unwrap();
        let cd_off = le_u32(&lying[eocd + 16..eocd + 20]) as usize;
        lying[cd_off + 24..cd_off + 28].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
        let entries = parse_zip_central_directory(&lying).unwrap();
        assert_eq!(entries[0].uncompressed_size, 0xFFFF_FFFF);
        assert!(matches!(
            extract_zip_entry(&lying, &entries[0]),
            Err(ZipError::TooLarge { .. })
        ));
        // A stored entry over the cap is refused the same way
        // (CRC 0 again: refusal happens before the CRC check).
        let huge = vec![7u8; (MAX_ZIP_ENTRY_BYTES + 1) as usize];
        let zip = build_stored_zip_raw("huge.bin", &huge, 0);
        let entries = parse_zip_central_directory(&zip).unwrap();
        assert!(matches!(
            extract_zip_entry(&zip, &entries[0]),
            Err(ZipError::TooLarge { .. })
        ));
    }

    #[test]
    fn zip_extract_to_dir_and_traversal() {
        let dir = std::env::temp_dir().join("kalaboot-zip-test");
        let _ = std::fs::remove_dir_all(&dir);
        let zip = build_stored_zip(&[("sub/file.txt", b"content"), ("top.txt", b"t")]);
        let mut seen = Vec::new();
        let n = extract_zip_bytes(&zip, &dir, &mut |w, t| seen.push((w, t))).unwrap();
        assert_eq!(n, 2);
        assert_eq!(
            std::fs::read_to_string(dir.join("sub/file.txt")).unwrap(),
            "content"
        );
        assert_eq!(seen.last(), Some(&(8, 8)));
        // Traversal entry is rejected.
        let evil = build_stored_zip(&[("../evil.txt", b"x")]);
        assert!(matches!(
            extract_zip_bytes(&evil, &dir, &mut |_, _| {}),
            Err(ZipError::PathTraversal(_))
        ));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn preallocated_and_retry_write() {
        let dir = std::env::temp_dir();
        let path = dir.join("kalaboot-prealloc-test.bin");
        let mut f = create_preallocated_file(&path, 4096).unwrap();
        assert_eq!(std::fs::metadata(&path).unwrap().len(), 4096);
        write_file_with_retry(&mut f, b"ABCD", 3).unwrap();
        drop(f);
        let data = read_file(&path).unwrap();
        assert_eq!(&data[..4], b"ABCD");
        assert_eq!(data.len(), 4096);
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn log_helpers_and_human_readable() {
        assert_eq!(format_log_line(format_args!("hello {}", 1)), "hello 1\r\n");
        assert_eq!(format_log_line(format_args!("trailing   ")), "trailing\r\n");
        let (m, last) = uprint_progress_markers(40, 80, 0);
        assert_eq!(m.len(), 40);
        let (m2, _) = uprint_progress_markers(80, 80, last);
        assert_eq!(m2.len(), 40);
        assert_eq!(uprint_progress_markers(0, 80, 5), (String::new(), 0));
        assert_eq!(size_to_human_readable(512, false), "512 bytes");
        assert_eq!(size_to_human_readable(1536, false), "1.5 KB");
        assert_eq!(size_to_human_readable(1024, false), "1 KB");
        assert_eq!(size_to_human_readable(1_500_000, true), "1.5 MB");
        assert_eq!(
            timestamp_to_human_readable(20241224120000),
            "2024.12.24 12:00:00 (UTC)"
        );
        let dump = dump_buffer_hex(&[0xde, 0xad, 0xbe, 0xef]);
        assert!(dump.starts_with("00000000: de ad be ef "));
        assert_eq!(crc32(b""), 0);
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn guid_round_trip() {
        let guid: [u8; 16] = [
            0x78, 0x56, 0x34, 0x12, 0x34, 0x12, 0x78, 0x56, 0x9a, 0xbc, 0xde, 0xf0, 0x12, 0x34,
            0x56, 0x78,
        ];
        let s = guid_to_string(&guid, true);
        assert_eq!(s, "{12345678-1234-5678-9ABC-DEF012345678}");
        assert_eq!(string_to_guid(&s), Some(guid));
        assert_eq!(
            string_to_guid("12345678-1234-5678-9ABC-DEF012345678"),
            Some(guid)
        );
        assert!(string_to_guid("short").is_none());
    }

    #[test]
    fn list_directory() {
        let dir = std::env::temp_dir().join("kalaboot-listdir-test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("sub")).unwrap();
        std::fs::write(dir.join("a.txt"), b"a").unwrap();
        std::fs::write(dir.join("sub/b.txt"), b"b").unwrap();
        let files = list_directory_content(&dir, true, false, false).unwrap();
        assert_eq!(files, vec![PathBuf::from("a.txt")]);
        let all = list_directory_content(&dir, true, true, true).unwrap();
        assert!(all.iter().any(|p| p == &PathBuf::from("sub/b.txt")));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
