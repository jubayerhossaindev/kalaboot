//! PE / ASN.1 / SBAT / thumbprint / token parsing — 1:1 behaviour
//! port of the parsing helpers in Rufus `parser.c`.
//!
//! Covered here:
//! * `GetPeHeader`, `GetPeArch`, `GetPeSection`, `RvaToPhysical`,
//!   `FindResourceRva`, `GetPeSignatureData` — PE32/PE32+ validation
//!   and lookup, with the same bounds checks (`MAX_PE_SIZE` = 256 MiB)
//! * `get_data_from_asn1`, `oid_from_str` — minimal DER walk used to
//!   pull fields out of certificates and PKCS#7 blobs
//! * `GetSbatEntries`, `GetThumbprintEntries` — SBAT level lists and
//!   SHA-1 certificate thumbprint lists
//! * `sanitize_label`, `replace_char`, `filter_chars`, `trim`,
//!   `remove_substr` — string helpers
//! * `get_token_data_buffer`, `get_token_data_line`,
//!   `get_token_data_file_indexed`, `set_token_data_file`,
//!   `insert_section_data`, `parse_update` — `token = value` config
//!   / update-file parsing
//!
//! Not ported: the `.loc` localisation command table (`get_loc_cmd`,
//! `get_loc_data_line`, `get_loc_data_file`, `open_loc_file`,
//! `get_supported_locales`) — those depend on `localization.c`'s
//! `parse_cmd` table and the UI control IDs, which live outside the
//! core crate. Pure `std`, no dependencies. GPLv3.

/// Maximum size of any PE file Rufus processes — `MAX_PE_SIZE`
/// (`rufus.h`).
pub const MAX_PE_SIZE: usize = 256 * 1024 * 1024;

/// `IMAGE_DOS_SIGNATURE` (`MZ`).
pub const IMAGE_DOS_SIGNATURE: u16 = 0x5A4D;
/// `IMAGE_NT_SIGNATURE` (`PE\0\0`).
pub const IMAGE_NT_SIGNATURE: u32 = 0x0000_4550;
/// `IMAGE_NT_OPTIONAL_HDR32_MAGIC`.
pub const IMAGE_NT_OPTIONAL_HDR32_MAGIC: u16 = 0x10B;
/// `IMAGE_NT_OPTIONAL_HDR64_MAGIC`.
pub const IMAGE_NT_OPTIONAL_HDR64_MAGIC: u16 = 0x20B;

/// `IMAGE_FILE_MACHINE_UNKNOWN`.
pub const IMAGE_FILE_MACHINE_UNKNOWN: u16 = 0x0000;
/// `IMAGE_FILE_MACHINE_I386`.
pub const IMAGE_FILE_MACHINE_I386: u16 = 0x014C;
/// `IMAGE_FILE_MACHINE_ARM`.
pub const IMAGE_FILE_MACHINE_ARM: u16 = 0x01C0;
/// `IMAGE_FILE_MACHINE_ARM64`.
pub const IMAGE_FILE_MACHINE_ARM64: u16 = 0xAA64;
/// `IMAGE_FILE_MACHINE_AMD64`.
pub const IMAGE_FILE_MACHINE_AMD64: u16 = 0x8664;

/// Data-directory indices (`IMAGE_DIRECTORY_ENTRY_*`).
pub const IMAGE_DIRECTORY_ENTRY_SECURITY: usize = 4;
/// Data-directory index of the resource directory (`IMAGE_DIRECTORY_ENTRY_RESOURCE`).
pub const IMAGE_DIRECTORY_ENTRY_RESOURCE: usize = 2;

/// `WIN_CERT_TYPE_PKCS_SIGNED_DATA`.
pub const WIN_CERT_TYPE_PKCS_SIGNED_DATA: u16 = 0x0002;

fn le_u16(b: &[u8]) -> u16 {
    u16::from_le_bytes([b[0], b[1]])
}
fn le_u32(b: &[u8]) -> u32 {
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}
fn le_i32(b: &[u8]) -> i32 {
    i32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

// ---------------------------------------------------------------------------
// PE headers — `GetPeHeader`
// ---------------------------------------------------------------------------

/// One section-table entry (`IMAGE_SECTION_HEADER`, 40 bytes).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PeSection {
    /// 8-byte name, NUL-padded.
    pub name: [u8; 8],
    /// `Misc.VirtualSize`.
    pub virtual_size: u32,
    /// `VirtualAddress` (RVA).
    pub virtual_address: u32,
    /// `SizeOfRawData`.
    pub size_of_raw_data: u32,
    /// `PointerToRawData` (file offset).
    pub pointer_to_raw_data: u32,
}

impl PeSection {
    /// Section name as a string, trailing NULs stripped.
    pub fn name_str(&self) -> String {
        let end = self.name.iter().position(|&b| b == 0).unwrap_or(8);
        String::from_utf8_lossy(&self.name[..end]).into_owned()
    }
}

/// Validated PE headers — `GetPeHeader` (+ the optional-header
/// fields `efi_image_parse` / `IsRevokedBySvn` need).
#[derive(Debug, Clone)]
pub struct PeHeader {
    /// `FileHeader.Machine`.
    pub machine: u16,
    /// `true` for PE32+ (64-bit optional header).
    pub is_64bit: bool,
    /// `FileHeader.NumberOfSections`.
    pub number_of_sections: u16,
    /// `FileHeader.SizeOfOptionalHeader`.
    pub size_of_optional_header: u16,
    /// Offset of the NT headers in the file (`e_lfanew`).
    pub nt_offset: usize,
    /// Offset of the section table.
    pub section_table_offset: usize,
    /// `OptionalHeader.SizeOfHeaders`.
    pub size_of_headers: u32,
    /// `OptionalHeader.FileAlignment`.
    pub file_alignment: u32,
    /// `OptionalHeader.CheckSum` file offset (for `efi_image_parse`).
    pub checksum_offset: usize,
    /// `OptionalHeader.NumberOfRvaAndSizes`.
    pub number_of_rva_and_sizes: u32,
    /// Data directories as (RVA, size) pairs.
    pub data_directories: Vec<(u32, u32)>,
    /// Section headers.
    pub sections: Vec<PeSection>,
}

impl PeHeader {
    /// The data directory at `index`, if present.
    pub fn data_directory(&self, index: usize) -> Option<(u32, u32)> {
        self.data_directories.get(index).copied()
    }
}

/// Validate the DOS and NT headers and the section table of a PE
/// buffer — `GetPeHeader`. Returns `None` when the headers are
/// invalid or do not fit in the buffer.
pub fn get_pe_header(buf: &[u8]) -> Option<PeHeader> {
    if buf.len() >= MAX_PE_SIZE {
        return None;
    }
    if buf.len() < 64 || le_u16(&buf[0..2]) != IMAGE_DOS_SIGNATURE {
        return None;
    }
    let e_lfanew = le_i32(&buf[0x3C..0x40]);
    if e_lfanew < 0 || e_lfanew as usize >= MAX_PE_SIZE {
        return None;
    }
    let nt = e_lfanew as usize;
    // Smallest NT headers struct is the 32-bit one.
    if nt + 24 > buf.len() {
        return None;
    }
    if le_u32(&buf[nt..nt + 4]) != IMAGE_NT_SIGNATURE {
        return None;
    }
    let machine = le_u16(&buf[nt + 4..nt + 6]);
    let number_of_sections = le_u16(&buf[nt + 6..nt + 8]);
    let size_of_optional_header = le_u16(&buf[nt + 20..nt + 22]);
    let is_64bit = !(machine == IMAGE_FILE_MACHINE_I386 || machine == IMAGE_FILE_MACHINE_ARM);
    // The section table immediately follows the NT headers.
    let header_size = if is_64bit { 24 + 240 } else { 24 + 224 };
    let section_table_offset = nt + header_size;
    let sections_end = section_table_offset.checked_add(number_of_sections as usize * 40)?;
    if sections_end > buf.len() {
        return None;
    }
    let opt = nt + 24;
    if opt + size_of_optional_header as usize > buf.len() {
        return None;
    }
    let magic = le_u16(&buf[opt..opt + 2]);
    if magic != IMAGE_NT_OPTIONAL_HDR32_MAGIC && magic != IMAGE_NT_OPTIONAL_HDR64_MAGIC {
        return None;
    }
    // Optional-header layout: CheckSum is at +64 (32-bit) / +64
    // (64-bit); NumberOfRvaAndSizes at +92 / +108; data directories
    // follow at +96 / +112; SizeOfHeaders at +60; FileAlignment +36.
    let (checksum_off, nrva_off, dirs_off, size_of_headers, file_alignment) = if is_64bit {
        (
            opt + 64,
            opt + 108,
            opt + 112,
            le_u32(&buf[opt + 60..opt + 64]),
            le_u32(&buf[opt + 36..opt + 40]),
        )
    } else {
        (
            opt + 64,
            opt + 92,
            opt + 96,
            le_u32(&buf[opt + 60..opt + 64]),
            le_u32(&buf[opt + 36..opt + 40]),
        )
    };
    let number_of_rva_and_sizes = le_u32(&buf[nrva_off..nrva_off + 4]);
    let mut data_directories = Vec::new();
    for i in 0..number_of_rva_and_sizes.min(16) as usize {
        let off = dirs_off + i * 8;
        if off + 8 > buf.len() {
            break;
        }
        data_directories.push((le_u32(&buf[off..off + 4]), le_u32(&buf[off + 4..off + 8])));
    }
    let mut sections = Vec::new();
    for i in 0..number_of_sections as usize {
        let off = section_table_offset + i * 40;
        let s = &buf[off..off + 40];
        let mut name = [0u8; 8];
        name.copy_from_slice(&s[0..8]);
        sections.push(PeSection {
            name,
            virtual_size: le_u32(&s[8..12]),
            virtual_address: le_u32(&s[12..16]),
            size_of_raw_data: le_u32(&s[16..20]),
            pointer_to_raw_data: le_u32(&s[20..24]),
        });
    }
    Some(PeHeader {
        machine,
        is_64bit,
        number_of_sections,
        size_of_optional_header,
        nt_offset: nt,
        section_table_offset,
        size_of_headers,
        file_alignment,
        checksum_offset: checksum_off,
        number_of_rva_and_sizes,
        data_directories,
        sections,
    })
}

/// Return the arch of a PE executable buffer — `GetPeArch`.
/// Returns `IMAGE_FILE_MACHINE_UNKNOWN` when the buffer is not a PE.
pub fn get_pe_arch(buf: &[u8]) -> u16 {
    get_pe_header(buf)
        .map(|h| h.machine)
        .unwrap_or(IMAGE_FILE_MACHINE_UNKNOWN)
}

/// Return the file offset and length of a PE section — `GetPeSection`.
/// `name` is matched against the 8-byte NUL-padded section name.
pub fn get_pe_section(buf: &[u8], name: &str) -> Option<(usize, u32)> {
    let header = get_pe_header(buf)?;
    let mut padded = [0u8; 8];
    let bytes = name.as_bytes();
    let n = bytes.len().min(8);
    padded[..n].copy_from_slice(&bytes[..n]);
    for s in &header.sections {
        if s.name == padded {
            let start = s.pointer_to_raw_data as usize;
            let end = start.checked_add(s.size_of_raw_data as usize)?;
            if end > buf.len() {
                return None;
            }
            return Some((start, s.size_of_raw_data));
        }
    }
    None
}

/// Convert an RVA to a file offset — `RvaToPhysical`.
pub fn rva_to_physical(buf: &[u8], rva: u32) -> Option<usize> {
    let header = get_pe_header(buf)?;
    for s in &header.sections {
        let start = s.virtual_address as u64;
        let end = start + s.virtual_size as u64;
        if start <= rva as u64 && (rva as u64) < end {
            let offset = s.pointer_to_raw_data as u64 + (rva as u64 - start);
            if offset >= buf.len() as u64 - 4 {
                return None;
            }
            return Some(offset as usize);
        }
    }
    None
}

/// Find a resource by name and return its (RVA, size) —
/// `FindResourceRva`. `name` is the UTF-16 resource name (e.g. an
/// all-uppercase SBAT product name). The search walks the resource
/// directory tree exactly like the C code, tracking whether the name
/// has been found at the current level.
pub fn find_resource_rva(buf: &[u8], name: &[u16]) -> Option<(u32, u32)> {
    let header = get_pe_header(buf)?;
    let (rva, _) = header.data_directory(IMAGE_DIRECTORY_ENTRY_RESOURCE)?;
    if rva == 0 {
        return None;
    }
    let root = rva_to_physical(buf, rva)?;
    find_resource_recursive(buf, root, root, name, false, 0)
}

fn find_resource_recursive(
    buf: &[u8],
    root: usize,
    dir: usize,
    name: &[u16],
    mut found: bool,
    depth: usize,
) -> Option<(u32, u32)> {
    if depth > 8 || dir + 16 > buf.len() {
        return None;
    }
    let named = le_u16(&buf[dir + 12..dir + 14]) as usize;
    let ids = le_u16(&buf[dir + 14..dir + 16]) as usize;
    let count = named + ids;
    for i in 0..count {
        let entry_off = dir + 16 + i * 8;
        if entry_off + 8 > buf.len() {
            return None;
        }
        let name_field = le_u32(&buf[entry_off..entry_off + 4]);
        let offset_field = le_u32(&buf[entry_off + 4..entry_off + 8]);
        if !found && i < named {
            // Named entry: compare the directory string.
            let str_off = root + (name_field & 0x7FFF_FFFF) as usize;
            if str_off + 2 > buf.len() {
                return None;
            }
            let len = le_u16(&buf[str_off..str_off + 2]) as usize;
            if len != name.len() {
                continue;
            }
            if str_off + 2 + len * 2 > buf.len() {
                return None;
            }
            let mut equal = true;
            for k in 0..len {
                if le_u16(&buf[str_off + 2 + k * 2..str_off + 4 + k * 2]) != name[k] {
                    equal = false;
                    break;
                }
            }
            if !equal {
                continue;
            }
            found = true;
        }
        if offset_field & 0x8000_0000 != 0 {
            let sub = root + (offset_field & 0x7FFF_FFFF) as usize;
            if sub == 0 || sub + 16 > buf.len() {
                return None;
            }
            if let Some(r) = find_resource_recursive(buf, root, sub, name, found, depth + 1) {
                return Some(r);
            }
        } else if found {
            let data_off = root + offset_field as usize;
            if data_off + 16 > buf.len() {
                return None;
            }
            let data_rva = le_u32(&buf[data_off..data_off + 4]);
            let size = le_u32(&buf[data_off + 4..data_off + 8]);
            return Some((data_rva, size));
        }
    }
    None
}

/// Return the file offset and length of the PKCS#7 signature blob —
/// `GetPeSignatureData`. The security directory's VirtualAddress is
/// a file offset, not an RVA. Returns `None` for unsigned files.
pub fn get_pe_signature_data(buf: &[u8]) -> Option<(usize, u32)> {
    let header = get_pe_header(buf)?;
    let (va, size) = header.data_directory(IMAGE_DIRECTORY_ENTRY_SECURITY)?;
    if va == 0 || va as usize >= MAX_PE_SIZE || size == 0 || size as usize >= MAX_PE_SIZE {
        return None;
    }
    if va as usize + size as usize > buf.len() || (size as usize) < 8 {
        return None;
    }
    let cert_off = va as usize;
    let dw_length = le_u32(&buf[cert_off..cert_off + 4]);
    let w_cert_type = le_u16(&buf[cert_off + 6..cert_off + 8]);
    // dwLength includes the WIN_CERTIFICATE header and must fit.
    if dw_length as usize <= 8 || dw_length > size || w_cert_type != WIN_CERT_TYPE_PKCS_SIGNED_DATA
    {
        return None;
    }
    Some((cert_off, dw_length))
}

// ---------------------------------------------------------------------------
// ASN.1 — `get_data_from_asn1`, `oid_from_str`
// ---------------------------------------------------------------------------

/// Encode one base-128 integer — `make_flagged_int`.
fn make_flagged_int(value: u64, out: &mut Vec<u8>) {
    let mut bytes = [0u8; 10];
    let mut n = 0;
    // Emit 7-bit groups, most significant first.
    let mut shift = 63;
    // Find the highest non-zero group.
    while shift > 0 && (value >> shift) == 0 {
        shift -= 7;
    }
    loop {
        let mut b = ((value >> shift) & 0x7F) as u8;
        if shift > 0 {
            b |= 0x80;
        }
        bytes[n] = b;
        n += 1;
        if shift == 0 {
            break;
        }
        shift -= 7;
    }
    out.extend_from_slice(&bytes[..n]);
}

/// Convert an OID string (`"1.2.840.113549.1.7.2"`) to DER bytes —
/// `oid_from_str`. Returns `None` on a malformed OID.
pub fn oid_from_str(oid_str: &str) -> Option<Vec<u8>> {
    if oid_str.is_empty() {
        return None;
    }
    let arcs: Vec<&str> = oid_str.split('.').collect();
    if arcs.len() < 2 {
        return None;
    }
    let mut vals = Vec::new();
    for a in &arcs {
        if a.is_empty() || !a.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        vals.push(a.parse::<u64>().ok()?);
    }
    if vals[0] > 2 || (vals[0] < 2 && vals[1] > 39) {
        return None;
    }
    let mut out = Vec::new();
    if vals[0] < 2 {
        out.push((vals[0] * 40 + vals[1]) as u8);
    } else {
        make_flagged_int(vals[1] + 80, &mut out);
    }
    for &v in &vals[2..] {
        make_flagged_int(v, &mut out);
    }
    if out.len() < 2 || out.len() > 254 {
        return None;
    }
    Some(out)
}

/// Recursive DER walk — `get_data_from_asn1_internal`.
/// Returns `Ok(Some(data))` when the OID + type were found,
/// `Ok(None)` when not found, `Err(())` on malformed DER.
fn asn1_internal<'a>(
    buf: &'a [u8],
    oid: &[u8],
    asn1_type: u8,
    matched: &mut bool,
) -> Result<Option<&'a [u8]>, ()> {
    let mut pos = 0usize;
    while pos < buf.len() {
        let first = buf[pos];
        let is_sequence = first & 0x20 != 0;
        let is_universal = first & 0xC0 == 0x00;
        let tag = first & 0x1F;
        pos += 1;
        if tag == 0x1F {
            return Err(()); // long-form tags unsupported
        }
        let mut len = 0usize;
        if is_universal && tag == 0x05 {
            // NULL tag: skip its (single) length byte.
            pos += 1;
        } else {
            if pos >= buf.len() {
                return Err(());
            }
            if buf[pos] & 0x80 != 0 {
                let len_len = (buf[pos] & 0x7F) as usize;
                pos += 1;
                if len_len > 2 {
                    return Err(()); // length fields > 2 bytes unsupported
                }
                for _ in 0..len_len {
                    if pos >= buf.len() {
                        return Err(());
                    }
                    len = (len << 8) + buf[pos] as usize;
                    pos += 1;
                }
            } else {
                len = buf[pos] as usize;
                pos += 1;
            }
            if len > buf.len() - pos {
                return Err(());
            }
        }
        if len != 0 {
            if is_sequence {
                if let Some(d) = asn1_internal(&buf[pos..pos + len], oid, asn1_type, matched)? {
                    return Ok(Some(d));
                }
            } else if is_universal {
                if !*matched && tag == 0x06 && len == oid.len() && buf[pos..pos + len] == *oid {
                    *matched = true;
                } else if *matched && tag == asn1_type {
                    return Ok(Some(&buf[pos..pos + len]));
                }
            }
            pos += len;
        }
    }
    Ok(None)
}

/// Parse an ASN.1 buffer and return the first data element of type
/// `asn1_type` following the OID `oid_str` — `get_data_from_asn1`.
/// With an empty `oid_str`, the first element of that type is
/// returned. Buffers ≥ 64 KiB are rejected, like the C code.
pub fn get_data_from_asn1<'a>(buf: &'a [u8], oid_str: &str, asn1_type: u8) -> Option<&'a [u8]> {
    if buf.len() >= 65536 {
        return None;
    }
    let mut matched = oid_str.is_empty();
    let oid = if matched {
        Vec::new()
    } else {
        oid_from_str(oid_str)?
    };
    asn1_internal(buf, &oid, asn1_type, &mut matched)
        .ok()
        .flatten()
}

// ---------------------------------------------------------------------------
// SBAT / thumbprints — `GetSbatEntries`, `GetThumbprintEntries`
// ---------------------------------------------------------------------------

/// One SBAT level entry (`sbat_entry_t`): product name + minimum
/// version (`version` may be hex, `0x...`, in the source file).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SbatEntry {
    pub product: String,
    pub version: u32,
}

/// Parse an `sbat_level.txt` document — `GetSbatEntries`.
/// Lines are `product,version[,extra...]`; `#` comments and blank
/// lines are skipped; `\r` is treated as `\n`; entries with version
/// 0 are dropped.
pub fn get_sbat_entries(sbat_level: &str) -> Vec<SbatEntry> {
    let mut out = Vec::new();
    for line in sbat_level.replace('\r', "\n").split('\n') {
        let line = line.trim_end_matches('\n');
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let mut parts = line.splitn(3, ',');
        let product = match parts.next() {
            Some(p) if !p.is_empty() => p,
            _ => continue,
        };
        let version_str = match parts.next() {
            Some(v) => v,
            None => continue,
        };
        let version = if let Some(hex) = version_str.strip_prefix("0x") {
            u32::from_str_radix(hex, 16).unwrap_or(0)
        } else {
            version_str.parse::<u32>().unwrap_or(0)
        };
        if version != 0 {
            out.push(SbatEntry {
                product: product.to_string(),
                version,
            });
        }
    }
    out
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

/// Parse a list of SHA-1 certificate hex thumbprints (one per line)
/// — `GetThumbprintEntries`. Lines not starting with a hex digit
/// are skipped; a thumbprint counts once 40 hex chars (20 bytes)
/// have been read.
pub fn get_thumbprint_entries(text: &str) -> Vec<[u8; 20]> {
    let mut out = Vec::new();
    for line in text.replace('\r', "\n").split('\n') {
        let bytes = line.as_bytes();
        if bytes.is_empty() || hex_val(bytes[0]).is_none() {
            continue;
        }
        let mut thumb = [0u8; 20];
        let mut j = 0usize;
        let mut complete = false;
        for &b in bytes {
            let Some(v) = hex_val(b) else { break };
            if j / 2 >= 20 {
                break;
            }
            thumb[j / 2] = (thumb[j / 2] << 4) | v;
            j += 1;
            if j == 40 {
                complete = true;
            }
        }
        if complete {
            out.push(thumb);
        }
    }
    out
}

// ---------------------------------------------------------------------------
// String helpers — `sanitize_label`, `replace_char`, `filter_chars`,
// `trim`, `remove_substr`
// ---------------------------------------------------------------------------

/// Sanitize an ISO label or GRUB version for bootloader lookup —
/// `sanitize_label`. Lowercases, maps non-alphanumerics (except
/// `.`) to `-`, strips leading/trailing/duplicate `-`, and removes
/// known suffixes (`-amd64`, `-live`, `.iso`, ...). Returns `None`
/// when the result is 1 char or less (the C code returns -1).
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
    // Collapse duplicate '-'.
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

/// Replace every occurrence of `c` with `rep` — `replace_char`.
pub fn replace_char(src: &str, c: char, rep: &str) -> String {
    let mut out = String::with_capacity(src.len());
    for ch in src.chars() {
        if ch == c {
            out.push_str(rep);
        } else {
            out.push(ch);
        }
    }
    out
}

/// Replace every character of `s` that appears in `rem` with `rep`
/// — `filter_chars`.
pub fn filter_chars(s: &str, rem: &str, rep: char) -> String {
    s.chars()
        .map(|c| if rem.contains(c) { rep } else { c })
        .collect()
}

/// Trim leading and trailing whitespace — `trim`.
pub fn trim_str(s: &str) -> String {
    s.trim().to_string()
}

/// Remove all instances of `sub` from `src` — `remove_substr`.
pub fn remove_substr(src: &str, sub: &str) -> Option<String> {
    if sub.is_empty() || sub.len() > src.len() {
        return None;
    }
    Some(src.replace(sub, ""))
}

// ---------------------------------------------------------------------------
// Token data — `get_token_data_line`, `get_token_data_buffer`,
// `get_token_data_file_indexed`, `set_token_data_file`,
// `insert_section_data`, `parse_update`
// ---------------------------------------------------------------------------

/// Extract the data for `token` from one line — `get_token_data_line`.
/// A line matches when it starts (after spaces / an opening `<`)
/// with the token, followed by `=` (or `>` for XML-style lines).
/// The value is unquoted and trailing CR/LF stripped. Returns `None`
/// when the line does not carry this token.
pub fn get_token_data_line(token: &str, line: &str) -> Option<String> {
    if token.is_empty() || line.is_empty() {
        return None;
    }
    let chars: Vec<char> = line.chars().collect();
    let mut i = 0;
    while i < chars.len() && (chars[i] == ' ' || chars[i] == '\t') {
        i += 1;
    }
    if i < chars.len() && chars[i] == '<' {
        i += 1;
    }
    while i < chars.len() && (chars[i] == ' ' || chars[i] == '\t') {
        i += 1;
    }
    let rest: String = chars[i..].iter().collect();
    if !rest
        .to_ascii_lowercase()
        .starts_with(&token.to_ascii_lowercase())
    {
        return None;
    }
    i += token.chars().count();
    while i < chars.len() && (chars[i] == ' ' || chars[i] == '\t') {
        i += 1;
    }
    if i >= chars.len() {
        return None;
    }
    let xml = chars[i] == '>';
    if !xml && chars[i] != '=' {
        return None;
    }
    i += 1;
    while i < chars.len() && (chars[i] == ' ' || chars[i] == '\t') {
        i += 1;
    }
    let mut quoted = false;
    if i < chars.len() && chars[i] == '"' {
        quoted = true;
        i += 1;
    }
    let start = i;
    while i < chars.len() {
        let c = chars[i];
        // Mirror the C loop: stop at a closing quote (when quoted)
        // or at '<' (when in XML mode); anything else continues.
        let keep = (c != '"' && c != '<') || (c == '"' && !quoted) || (c == '<' && !xml);
        if !keep {
            break;
        }
        i += 1;
    }
    let mut end = i;
    while end > start && (chars[end - 1] == '\r' || chars[end - 1] == '\n') {
        end -= 1;
    }
    let value: String = chars[start..end].iter().collect();
    if value.is_empty() {
        None
    } else {
        Some(value)
    }
}

/// Return the data for the `n`-th (1-based) occurrence of `token` in
/// `buffer` — `get_token_data_buffer`. Lines are split on CR/LF,
/// except text between `{` and `}` (RTF) is kept as one line.
/// The buffer must be NUL-terminated and ≤ 64 KiB, like the C code.
pub fn get_token_data_buffer(token: &str, n: usize, buffer: &str) -> Option<String> {
    if buffer.len() <= 4 || buffer.len() > 65536 || n == 0 {
        return None;
    }
    let mut count = 0usize;
    let mut curly = 0i32;
    let mut line_start = 0usize;
    let bytes = buffer.as_bytes();
    let mut i = 0usize;
    while i <= bytes.len() {
        let at_end = i == bytes.len();
        let c = if at_end { 0 } else { bytes[i] };
        if c == b'{' {
            curly += 1;
        } else if c == b'}' {
            curly -= 1;
        }
        if at_end || ((curly <= 0) && (c == b'\n' || c == b'\r' || c == 0)) {
            let line = &buffer[line_start..i];
            if let Some(data) = get_token_data_line(token, line) {
                count += 1;
                if count == n {
                    return Some(data);
                }
            }
            // Skip a CRLF pair as one separator.
            if !at_end && c == b'\r' && i + 1 < bytes.len() && bytes[i + 1] == b'\n' {
                i += 1;
            }
            line_start = i + 1;
        }
        if at_end {
            break;
        }
        i += 1;
    }
    None
}

/// Same as [`get_token_data_buffer`] but with `\n` escape sequences
/// turned into CRLF — `get_sanitized_token_data_buffer`.
pub fn get_sanitized_token_data_buffer(token: &str, n: usize, buffer: &str) -> Option<String> {
    get_token_data_buffer(token, n, buffer).map(|d| d.replace("\\n", "\r\n"))
}

/// Return the data for the `index`-th (1-based) occurrence of
/// `token` in a file — `get_token_data_file_indexed`.
pub fn get_token_data_file_indexed(
    token: &str,
    path: &std::path::Path,
    index: usize,
) -> Option<String> {
    if token.is_empty() || index == 0 {
        return None;
    }
    let content = std::fs::read_to_string(path).ok()?;
    let mut count = 0usize;
    for line in content.lines() {
        if let Some(data) = get_token_data_line(token, line) {
            count += 1;
            if count == index {
                return Some(data);
            }
        }
    }
    None
}

/// Replace (or add) the `token = data` line in a config file —
/// `set_token_data_file`. The file is rewritten in place; the
/// original line endings of untouched lines are preserved.
pub fn set_token_data_file(token: &str, data: &str, path: &std::path::Path) -> Result<(), String> {
    if token.is_empty() || data.is_empty() {
        return Err("token and data must not be empty".to_string());
    }
    let content = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let mut replaced = false;
    let mut out_lines: Vec<String> = Vec::new();
    for line in content.lines() {
        if !replaced && get_token_data_line(token, line).is_some() {
            out_lines.push(format!("{token} = {data}"));
            replaced = true;
        } else {
            out_lines.push(line.to_string());
        }
    }
    if !replaced {
        out_lines.push(format!("{token} = {data}"));
    }
    let mut out = out_lines.join("\n");
    out.push('\n');
    std::fs::write(path, out).map_err(|e| e.to_string())
}

/// Insert `data` under `section` in a config file —
/// `insert_section_data`. `section` includes its delimiters
/// (e.g. `"[section]"`). The data is inserted right after the
/// section header, or appended at the end when the section is
/// missing.
pub fn insert_section_data(
    path: &std::path::Path,
    section: &str,
    data: &str,
) -> Result<(), String> {
    let content = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let mut out_lines: Vec<String> = Vec::new();
    let mut inserted = false;
    for line in content.lines() {
        out_lines.push(line.to_string());
        if !inserted && line.trim() == section {
            out_lines.push(data.to_string());
            inserted = true;
        }
    }
    if !inserted {
        out_lines.push(section.to_string());
        out_lines.push(data.to_string());
    }
    let mut out = out_lines.join("\n");
    out.push('\n');
    std::fs::write(path, out).map_err(|e| e.to_string())
}

/// Parsed update file — `parse_update` (`rufus_update`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UpdateInfo {
    /// `version` as (major, minor, patch).
    pub version: [u16; 3],
    /// `platform_min` as (major, minor); defaults to XP (5.2).
    pub platform_min: [u32; 2],
    /// `download_url[_<arch>]`.
    pub download_url: Option<String>,
    /// `release_notes`.
    pub release_notes: Option<String>,
}

/// Parse an update data file — `parse_update`. The buffer must be
/// NUL-terminated in C; here it is a plain `&str` (≤ 64 KiB).
/// Characters outside the allowed sets are replaced with a space,
/// exactly like the C sanitiser.
pub fn parse_update(buf: &str, arch: &str) -> UpdateInfo {
    const ALLOWED_RTF: &str = "abcdefghijklmnopqrstuvwxyz|~-_:*'";
    const ALLOWED_STD: &str = "\r\n ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789!\"$%^&+=<>(){}[].,;#@/?";
    if buf.len() > 64 * 1024 {
        return UpdateInfo {
            platform_min: [5, 2],
            ..Default::default()
        };
    }
    let mut clean = String::with_capacity(buf.len());
    let mut chars = buf.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.peek() {
                Some(&n) if ALLOWED_RTF.contains(n) => clean.push(c),
                _ => clean.push(' '),
            }
        } else if ALLOWED_RTF.contains(c) || ALLOWED_STD.contains(c) || c.is_ascii_lowercase() {
            clean.push(c);
        } else {
            clean.push(' ');
        }
    }
    let mut info = UpdateInfo {
        platform_min: [5, 2],
        ..Default::default()
    };
    if let Some(v) = get_sanitized_token_data_buffer("version", 1, &clean) {
        for (i, tok) in v.split('.').take(3).enumerate() {
            info.version[i] = tok.trim().parse().unwrap_or(0);
        }
    }
    if let Some(v) = get_sanitized_token_data_buffer("platform_min", 1, &clean) {
        for (i, tok) in v.split('.').take(2).enumerate() {
            info.platform_min[i] = tok.trim().parse().unwrap_or(0);
        }
    }
    let arch_token = format!("download_url_{}", arch.to_ascii_lowercase());
    info.download_url = get_sanitized_token_data_buffer(&arch_token, 1, &clean)
        .or_else(|| get_sanitized_token_data_buffer("download_url", 1, &clean));
    info.release_notes = get_sanitized_token_data_buffer("release_notes", 1, &clean);
    info
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Build a minimal synthetic PE32+ image in memory:
    /// DOS header + PE signature + COFF + optional header +
    /// one `.sbat` section and one `.text` section.
    fn build_test_pe() -> Vec<u8> {
        let mut buf = vec![0u8; 0x400];
        buf[0] = b'M';
        buf[1] = b'Z';
        buf[0x3C..0x40].copy_from_slice(&0x80u32.to_le_bytes());
        let nt = 0x80;
        buf[nt..nt + 4].copy_from_slice(b"PE\0\0");
        // COFF: machine AMD64, 2 sections, optional header size 240.
        buf[nt + 4..nt + 6].copy_from_slice(&0x8664u16.to_le_bytes());
        buf[nt + 6..nt + 8].copy_from_slice(&2u16.to_le_bytes());
        buf[nt + 20..nt + 22].copy_from_slice(&240u16.to_le_bytes());
        let opt = nt + 24;
        buf[opt..opt + 2].copy_from_slice(&0x20Bu16.to_le_bytes()); // PE32+
        buf[opt + 36..opt + 40].copy_from_slice(&0x200u32.to_le_bytes()); // FileAlignment
        buf[opt + 60..opt + 64].copy_from_slice(&0x200u32.to_le_bytes()); // SizeOfHeaders
        buf[opt + 108..opt + 112].copy_from_slice(&16u32.to_le_bytes()); // NumberOfRvaAndSizes
                                                                         // Data directory 4 (security): offset 0x300, size 0x20.
        let sec_dir = opt + 112 + 4 * 8;
        buf[sec_dir..sec_dir + 4].copy_from_slice(&0x300u32.to_le_bytes());
        buf[sec_dir + 4..sec_dir + 8].copy_from_slice(&0x20u32.to_le_bytes());
        // Section table at opt + 240.
        let st = opt + 240;
        // .text: VA 0x1000, VirtualSize 0x100, raw 0x200 size 0x100.
        buf[st..st + 8].copy_from_slice(b".text\0\0\0");
        buf[st + 8..st + 12].copy_from_slice(&0x100u32.to_le_bytes());
        buf[st + 12..st + 16].copy_from_slice(&0x1000u32.to_le_bytes());
        buf[st + 16..st + 20].copy_from_slice(&0x100u32.to_le_bytes());
        buf[st + 20..st + 24].copy_from_slice(&0x200u32.to_le_bytes());
        // .sbat: VA 0x2000, VirtualSize 0x40, raw 0x300 size 0x40.
        let st2 = st + 40;
        buf[st2..st2 + 8].copy_from_slice(b".sbat\0\0\0");
        buf[st2 + 8..st2 + 12].copy_from_slice(&0x40u32.to_le_bytes());
        buf[st2 + 12..st2 + 16].copy_from_slice(&0x2000u32.to_le_bytes());
        buf[st2 + 16..st2 + 20].copy_from_slice(&0x40u32.to_le_bytes());
        buf[st2 + 20..st2 + 24].copy_from_slice(&0x300u32.to_le_bytes());
        // .sbat content at 0x300 is the WIN_CERTIFICATE in this
        // synthetic image; put SBAT text at 0x340 instead and point
        // the section there — simpler: write SBAT text at 0x300+8
        // after the cert header below.
        // WIN_CERTIFICATE at 0x300: dwLength 0x20, wCertificateType PKCS_SIGNED_DATA.
        buf[0x300..0x304].copy_from_slice(&0x20u32.to_le_bytes());
        buf[0x306..0x308].copy_from_slice(&0x0002u16.to_le_bytes());
        buf
    }

    fn build_pe_with_sbat() -> Vec<u8> {
        let mut buf = build_test_pe();
        // .sbat section raw data lives at 0x300 in this fixture;
        // overwrite the cert area with SBAT text for the SBAT test
        // (signature test uses the plain fixture).
        let sbat = b"shim,2\nsystemd,1\n";
        buf[0x300..0x300 + sbat.len()].copy_from_slice(sbat);
        buf
    }

    #[test]
    fn pe_header_and_arch() {
        let buf = build_test_pe();
        let h = get_pe_header(&buf).unwrap();
        assert_eq!(h.machine, 0x8664);
        assert!(h.is_64bit);
        assert_eq!(h.number_of_sections, 2);
        assert_eq!(h.sections[0].name_str(), ".text");
        assert_eq!(h.sections[1].name_str(), ".sbat");
        assert_eq!(get_pe_arch(&buf), 0x8664);
        assert_eq!(get_pe_arch(b"not a pe"), IMAGE_FILE_MACHINE_UNKNOWN);
        assert_eq!(get_pe_arch(&[]), IMAGE_FILE_MACHINE_UNKNOWN);
        // Truncated section table is rejected.
        assert!(get_pe_header(&buf[..0x100]).is_none());
        // Bad magic is rejected.
        let mut bad = buf.clone();
        bad[0] = b'X';
        assert!(get_pe_header(&bad).is_none());
    }

    #[test]
    fn pe_section_and_rva() {
        let buf = build_test_pe();
        assert_eq!(get_pe_section(&buf, ".text"), Some((0x200, 0x100)));
        assert_eq!(get_pe_section(&buf, ".sbat"), Some((0x300, 0x40)));
        assert_eq!(get_pe_section(&buf, ".nope"), None);
        assert_eq!(rva_to_physical(&buf, 0x1000), Some(0x200));
        assert_eq!(rva_to_physical(&buf, 0x1040), Some(0x240));
        assert_eq!(rva_to_physical(&buf, 0x2000), Some(0x300));
        assert_eq!(rva_to_physical(&buf, 0x9999), None);
    }

    #[test]
    fn pe_signature_data() {
        let buf = build_test_pe();
        assert_eq!(get_pe_signature_data(&buf), Some((0x300, 0x20)));
        // Wrong cert type is rejected.
        let mut buf = build_test_pe();
        buf[0x306..0x308].copy_from_slice(&0x0001u16.to_le_bytes());
        assert_eq!(get_pe_signature_data(&buf), None);
    }

    #[test]
    fn oid_from_str_vectors() {
        // 1.2.840.113549.1.7.2 (signedData)
        assert_eq!(
            oid_from_str("1.2.840.113549.1.7.2").unwrap(),
            vec![0x2A, 0x86, 0x48, 0x86, 0xF7, 0x0D, 0x01, 0x07, 0x02]
        );
        // 2.5.4.3 (commonName)
        assert_eq!(oid_from_str("2.5.4.3").unwrap(), vec![0x55, 0x04, 0x03]);
        assert!(oid_from_str("").is_none());
        assert!(oid_from_str("1").is_none());
        assert!(oid_from_str("1.2.x").is_none());
        assert!(oid_from_str("9.2").is_none());
    }

    #[test]
    fn asn1_finds_oid_typed_data() {
        // SEQUENCE { OID 2.5.4.3, UTF8String "KalaBoot" } — content is 15 bytes.
        let mut der = vec![0x30, 0x0F];
        der.extend_from_slice(&[0x06, 0x03, 0x55, 0x04, 0x03]);
        der.extend_from_slice(&[0x0C, 0x08]);
        der.extend_from_slice(b"KalaBoot");
        let data = get_data_from_asn1(&der, "2.5.4.3", 0x0C).unwrap();
        assert_eq!(data, b"KalaBoot");
        assert!(get_data_from_asn1(&der, "2.5.4.6", 0x0C).is_none());
        // No OID: first UTF8String.
        assert_eq!(get_data_from_asn1(&der, "", 0x0C).unwrap(), b"KalaBoot");
        // Long-form tag is rejected.
        assert!(get_data_from_asn1(&[0x1F, 0x01, 0x00], "", 0x0C).is_none());
    }

    #[test]
    fn sbat_entries_parse() {
        let txt = "# comment\nshim,2\nsystemd,1\ngrub,0x10\nbadline\nzero,0\n";
        let entries = get_sbat_entries(txt);
        assert_eq!(
            entries,
            vec![
                SbatEntry {
                    product: "shim".into(),
                    version: 2
                },
                SbatEntry {
                    product: "systemd".into(),
                    version: 1
                },
                SbatEntry {
                    product: "grub".into(),
                    version: 0x10
                },
            ]
        );
        // CR line endings count too.
        assert_eq!(get_sbat_entries("shim,3\rgrub,4\r").len(), 2);
    }

    #[test]
    fn thumbprint_entries_parse() {
        let txt = "0123456789abcdef0123456789abcdef01234567\n# not hex\nzz top\n0123456789ABCDEF0123456789abcdef01234567\n";
        let entries = get_thumbprint_entries(txt);
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0][0], 0x01);
        assert_eq!(entries[0][19], 0x67);
        assert_eq!(entries[1][0], 0x01);
        // Short line does not count.
        assert!(get_thumbprint_entries("abcd\n").is_empty());
    }

    #[test]
    fn sanitize_label_vectors() {
        assert_eq!(
            sanitize_label("Ubuntu-22.04-amd64.iso"),
            Some("ubuntu-22.04".to_string())
        );
        assert_eq!(
            sanitize_label("Fedora-Live-x86_64"),
            Some("fedora".to_string())
        );
        assert_eq!(sanitize_label("A"), None);
        assert_eq!(sanitize_label("My--Label!!"), Some("my-label".to_string()));
    }

    #[test]
    fn string_helpers() {
        assert_eq!(replace_char("a-b-c", '-', "--"), "a--b--c");
        assert_eq!(filter_chars("a/b\\c", "/\\", '-'), "a-b-c");
        assert_eq!(trim_str("  hi \t\n"), "hi");
        assert_eq!(remove_substr("hello world", "o").unwrap(), "hell wrld");
        assert!(remove_substr("hi", "hello").is_none());
    }

    #[test]
    fn token_data_line_and_buffer() {
        assert_eq!(
            get_token_data_line("version", "version = 4.5.6"),
            Some("4.5.6".to_string())
        );
        assert_eq!(
            get_token_data_line("version", "  version=\"4.5.6\"  "),
            Some("4.5.6".to_string())
        );
        assert_eq!(get_token_data_line("version", "other = 1"), None);
        // XML-style line: `<name>Windows</name>` carries the token.
        assert_eq!(
            get_token_data_line("name", "<name>Windows</name>"),
            Some("Windows".to_string())
        );
        // Token as a prefix of a longer word is not a match
        // (the next char must be '=' or '>').
        assert_eq!(get_token_data_line("name", "names = x"), None);
        let buf = "version = 1.0.0\nversion = 2.0.0\ndownload_url = https://example.com/x\n";
        assert_eq!(
            get_token_data_buffer("version", 1, buf).as_deref(),
            Some("1.0.0")
        );
        assert_eq!(
            get_token_data_buffer("version", 2, buf).as_deref(),
            Some("2.0.0")
        );
        assert_eq!(get_token_data_buffer("version", 3, buf), None);
        assert_eq!(
            get_token_data_buffer("download_url", 1, buf).as_deref(),
            Some("https://example.com/x")
        );
        // RTF braces keep a multi-line value together.
        let rtf = "release_notes = {line1\nline2}\n";
        assert_eq!(
            get_token_data_buffer("release_notes", 1, rtf).as_deref(),
            Some("{line1\nline2}")
        );
    }

    #[test]
    fn token_data_file_indexed_and_set() {
        let dir = std::env::temp_dir().join("kalaboot-pe-test");
        let _ = std::fs::create_dir_all(&dir);
        let path = dir.join("cfg.txt");
        std::fs::write(&path, "version = 1.0\nfoo = bar\nversion = 2.0\n").unwrap();
        assert_eq!(
            get_token_data_file_indexed("version", &path, 2).as_deref(),
            Some("2.0")
        );
        set_token_data_file("foo", "baz", &path).unwrap();
        assert_eq!(
            get_token_data_file_indexed("foo", &path, 1).as_deref(),
            Some("baz")
        );
        set_token_data_file("newkey", "newval", &path).unwrap();
        assert_eq!(
            get_token_data_file_indexed("newkey", &path, 1).as_deref(),
            Some("newval")
        );
        insert_section_data(&path, "[section]", "key = value").unwrap();
        let content = std::fs::read_to_string(&path).unwrap();
        assert!(content.contains("[section]\nkey = value"));
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn parse_update_vectors() {
        let buf = "version = 4.5.6\nplatform_min = 6.1\ndownload_url = https://example.com/rufus.exe\nrelease_notes = Hello\\nWorld\n";
        let info = parse_update(buf, "x64");
        assert_eq!(info.version, [4, 5, 6]);
        assert_eq!(info.platform_min, [6, 1]);
        assert_eq!(
            info.download_url.as_deref(),
            Some("https://example.com/rufus.exe")
        );
        assert_eq!(info.release_notes.as_deref(), Some("Hello\r\nWorld"));
        // Arch-specific URL wins.
        let buf = "download_url_x64 = https://example.com/x64.exe\ndownload_url = https://example.com/any.exe\n";
        let info = parse_update(buf, "x64");
        assert_eq!(
            info.download_url.as_deref(),
            Some("https://example.com/x64.exe")
        );
        // Defaults: platform_min XP.
        let info = parse_update("version = 1.2.3\n", "arm64");
        assert_eq!(info.platform_min, [5, 2]);
    }

    #[test]
    fn sbat_section_bytes_readable_via_pe_section() {
        let buf = build_pe_with_sbat();
        let (off, len) = get_pe_section(&buf, ".sbat").unwrap();
        assert_eq!(&buf[off..off + 6], b"shim,2");
        assert_eq!(len, 0x40);
    }
}
