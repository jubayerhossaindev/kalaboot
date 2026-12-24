//! Secure Boot revocation checks — 1:1 behaviour port of the
//! revocation half of Rufus `hash.c` (`efi_image_parse`,
//! `efi_image_region_add`, `PE256Buffer`, `IsRevokedByDbx`,
//! `IsRevokedBySbat`, `IsRevokedBySvn`, `IsRevokedByCert`,
//! `IsSignedBySecureBootAuthority`, `IsBootloaderRevoked`,
//! `IsBufferInDB`, `MachineToArch`).
//!
//! The embedded revocation databases themselves (the `dbx_*.bin`
//! resources, `db_sbat_level_txt`, `db_sb_active_txt`,
//! `db_sb_revoked_txt`, `pe256ssp`, `sha256db`) are Rufus build
//! resources, not code — callers supply them as byte slices /
//! entry lists, exactly as `IsRevokedByDbx` falls back between a
//! local file and the embedded resource. `use_local_dbx` compares
//! the local file's `EFI_TIME` against the embedded DBX (see
//! `dbx_timestamp`); `local_dbx_path` resolves where the local
//! file lives. WinVerifyTrust-based trust validation lives in
//! `pki.rs` (`validate_file_signature`).
//!
//! What is ported:
//! * PE authenticode region selection (`efi_image_parse`) and the
//!   PE256 (AppLocker SHA-256) hash over those regions, plus the
//!   SHA-1 variant (`pe_sha1`) for Authenticode verification
//! * DBX parsing: `EFI_VARIABLE_AUTHENTICATION_2` +
//!   `EFI_SIGNATURE_LIST` (SHA-256 GUID) — first signature list
//!   only, like the C code
//! * SBAT revocation from the `.sbat` PE section
//! * SVN revocation from PE resources (uppercase SBAT products)
//! * certificate revocation by SHA-1 thumbprint list
//! * Secure Boot authority check via the PKCS#7 signer → issuer
//!   chain (minimal DER parsing, private to this module)
//! * the combined `IsBootloaderRevoked` decision, with the
//!   `CA_2023_SIGNED` (0x100) flag
//!
//! Pure `std`, no dependencies (SHA-256/SHA-1 are implemented
//! inline). GPLv3.

// ---------------------------------------------------------------------------
// SHA-256 (FIPS 180-4) and SHA-1 (FIPS 180-1), small pure-Rust.
// ---------------------------------------------------------------------------

const SHA256_K: [u32; 64] = [
    0x428a_2f98,
    0x7137_4491,
    0xb5c0_fbcf,
    0xe9b5_dba5,
    0x3956_c25b,
    0x59f1_11f1,
    0x923f_82a4,
    0xab1c_5ed5,
    0xd807_aa98,
    0x1283_5b01,
    0x2431_85be,
    0x550c_7dc3,
    0x72be_5d74,
    0x80de_b1fe,
    0x9bdc_06a7,
    0xc19b_f174,
    0xe49b_69c1,
    0xefbe_4786,
    0x0fc1_9dc6,
    0x240c_a1cc,
    0x2de9_2c6f,
    0x4a74_84aa,
    0x5cb0_a9dc,
    0x76f9_88da,
    0x983e_5152,
    0xa831_c66d,
    0xb003_27c8,
    0xbf59_7fc7,
    0xc6e0_0bf3,
    0xd5a7_9147,
    0x06ca_6351,
    0x1429_2967,
    0x27b7_0a85,
    0x2e1b_2138,
    0x4d2c_6dfc,
    0x5338_0d13,
    0x650a_7354,
    0x766a_0abb,
    0x81c2_c92e,
    0x9272_2c85,
    0xa2bf_e8a1,
    0xa81a_664b,
    0xc24b_8b70,
    0xc76c_51a3,
    0xd192_e819,
    0xd699_0624,
    0xf40e_3585,
    0x106a_a070,
    0x19a4_c116,
    0x1e37_6c08,
    0x2748_774c,
    0x34b0_bcb5,
    0x391c_0cb3,
    0x4ed8_aa4a,
    0x5b9c_ca4f,
    0x682e_6ff3,
    0x748f_82ee,
    0x78a5_636f,
    0x84c8_7814,
    0x8cc7_0208,
    0x90be_fffa,
    0xa450_6ceb,
    0xbef9_a3f7,
    0xc671_78f2,
];

/// SHA-256 digest of `data`.
pub fn sha256(data: &[u8]) -> [u8; 32] {
    let mut h: [u32; 8] = [
        0x6a09_e667,
        0xbb67_ae85,
        0x3c6e_f372,
        0xa54f_f53a,
        0x510e_527f,
        0x9b05_688c,
        0x1f83_d9ab,
        0x5be0_cd19,
    ];
    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());
    for block in msg.as_chunks::<64>().0 {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                block[i * 4],
                block[i * 4 + 1],
                block[i * 4 + 2],
                block[i * 4 + 3],
            ]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }
        let (mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh) =
            (h[0], h[1], h[2], h[3], h[4], h[5], h[6], h[7]);
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ (!e & g);
            let t1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(SHA256_K[i])
                .wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }
    let mut out = [0u8; 32];
    for (i, w) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&w.to_be_bytes());
    }
    out
}

/// Incremental SHA-1 (FIPS 180-1). `sha1()` is the one-shot
/// wrapper; WIM apply (`wim.rs`) feeds multi-gigabyte blobs chunk
/// by chunk through this instead of holding the whole blob in
/// memory just to hash it.
pub struct Sha1 {
    h: [u32; 5],
    buf: [u8; 64],
    buf_len: usize,
    total_len: u64,
}

impl Sha1 {
    /// Create a fresh SHA-1 hasher (initial state per FIPS 180-1).
    pub fn new() -> Self {
        Sha1 {
            h: [
                0x6745_2301,
                0xEFCD_AB89,
                0x98BA_DCFE,
                0x1032_5476,
                0xC3D2_E1F0,
            ],
            buf: [0u8; 64],
            buf_len: 0,
            total_len: 0,
        }
    }

    /// Feed more bytes into the hash; may be called any number of times before `finalize`.
    pub fn update(&mut self, mut data: &[u8]) {
        self.total_len = self.total_len.wrapping_add(data.len() as u64);
        if self.buf_len > 0 {
            let need = 64 - self.buf_len;
            let take = need.min(data.len());
            self.buf[self.buf_len..self.buf_len + take].copy_from_slice(&data[..take]);
            self.buf_len += take;
            data = &data[take..];
            if self.buf_len == 64 {
                let block = self.buf;
                self.process_block(&block);
                self.buf_len = 0;
            }
        }
        while data.len() >= 64 {
            let (block, rest) = data.split_at(64);
            let block: &[u8; 64] = block.try_into().unwrap();
            self.process_block(block);
            data = rest;
        }
        if !data.is_empty() {
            self.buf[..data.len()].copy_from_slice(data);
            self.buf_len = data.len();
        }
    }

    /// Finish the hash and return the 20-byte SHA-1 digest.
    pub fn finalize(mut self) -> [u8; 20] {
        let bit_len = self.total_len.wrapping_mul(8);
        self.update(&[0x80]);
        while self.buf_len != 56 {
            self.update(&[0]);
        }
        // `update` above never crosses a block boundary past 56
        // without processing it, so the length fits in the tail.
        self.buf[56..64].copy_from_slice(&bit_len.to_be_bytes());
        let block = self.buf;
        self.process_block(&block);
        let mut out = [0u8; 20];
        for (i, w) in self.h.iter().enumerate() {
            out[i * 4..i * 4 + 4].copy_from_slice(&w.to_be_bytes());
        }
        out
    }

    fn process_block(&mut self, block: &[u8; 64]) {
        let mut w = [0u32; 80];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([
                block[i * 4],
                block[i * 4 + 1],
                block[i * 4 + 2],
                block[i * 4 + 3],
            ]);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let (mut a, mut b, mut c, mut d, mut e) =
            (self.h[0], self.h[1], self.h[2], self.h[3], self.h[4]);
        for (i, &wi) in w.iter().enumerate() {
            let (f, k) = match i / 20 {
                0 => ((b & c) | (!b & d), 0x5A82_7999u32),
                1 => (b ^ c ^ d, 0x6ED9_EBA1),
                2 => ((b & c) | (b & d) | (c & d), 0x8F1B_BCDC),
                _ => (b ^ c ^ d, 0xCA62_C1D6),
            };
            let tmp = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(wi);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = tmp;
        }
        self.h[0] = self.h[0].wrapping_add(a);
        self.h[1] = self.h[1].wrapping_add(b);
        self.h[2] = self.h[2].wrapping_add(c);
        self.h[3] = self.h[3].wrapping_add(d);
        self.h[4] = self.h[4].wrapping_add(e);
    }
}

impl Default for Sha1 {
    fn default() -> Self {
        Self::new()
    }
}

/// SHA-1 digest of `data` (for certificate thumbprints).
pub fn sha1(data: &[u8]) -> [u8; 20] {
    let mut s = Sha1::new();
    s.update(data);
    s.finalize()
}

// ---------------------------------------------------------------------------
// Arch — `MachineToArch`, `efi_archname`
// ---------------------------------------------------------------------------

/// Rufus arch names (`efi_archname`, `iso.c`); index 0 is empty.
pub const EFI_ARCHNAME: [&str; 9] = [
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

/// Arch enum values (`enum ArchType`, `rufus.h`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Arch {
    Unknown = 0,
    X86_32 = 1,
    X86_64 = 2,
    Arm32 = 3,
    Arm64 = 4,
    Ia64 = 5,
    Riscv64 = 6,
    Loongarch64 = 7,
    Ebc = 8,
}

/// Map a PE `Machine` value to an arch — `MachineToArch`.
pub fn machine_to_arch(machine: u16) -> Arch {
    match machine {
        0x014C => Arch::X86_32,
        0x8664 => Arch::X86_64,
        0x01C0 => Arch::Arm32,
        0xAA64 => Arch::Arm64,
        0x0200 => Arch::Ia64,
        0x5032 => Arch::Riscv64,
        0x6264 => Arch::Loongarch64,
        0x0EBC => Arch::Ebc,
        _ => Arch::Unknown,
    }
}

/// `CA_2023_SIGNED` flag (`rufus.h`): OR-ed into the
/// `IsBootloaderRevoked` result when the signer name ends in
/// `"CA 2023"`.
pub const CA_2023_SIGNED: u32 = 0x100;

// ---------------------------------------------------------------------------
// Minimal PE access (private; the full parser lives in `pe_parser.rs`)
// ---------------------------------------------------------------------------

const MAX_PE_SIZE: usize = 256 * 1024 * 1024;

fn le_u16(b: &[u8]) -> u16 {
    u16::from_le_bytes([b[0], b[1]])
}
fn le_u32(b: &[u8]) -> u32 {
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}
fn le_i32(b: &[u8]) -> i32 {
    i32::from_le_bytes([b[0], b[1], b[2], b[3]])
}

struct MiniPe {
    opt_offset: usize,
    size_of_headers: u32,
    file_alignment: u32,
    checksum_offset: usize,
    number_of_rva_and_sizes: u32,
    dirs_offset: usize,
    sections: Vec<(u32, u32, u32, u32, [u8; 8])>, // (va, vs, raw_size, raw_ptr, name)
}

fn parse_mini_pe(buf: &[u8]) -> Option<MiniPe> {
    if buf.len() >= MAX_PE_SIZE || buf.len() < 64 || le_u16(&buf[0..2]) != 0x5A4D {
        return None;
    }
    let e_lfanew = le_i32(&buf[0x3C..0x40]);
    if e_lfanew < 0 {
        return None;
    }
    let nt = e_lfanew as usize;
    if nt + 24 > buf.len() || le_u32(&buf[nt..nt + 4]) != 0x4550 {
        return None;
    }
    let machine = le_u16(&buf[nt + 4..nt + 6]);
    let number_of_sections = le_u16(&buf[nt + 6..nt + 8]);
    let size_of_optional_header = le_u16(&buf[nt + 20..nt + 22]);
    let is_64bit = !(machine == 0x014C || machine == 0x01C0);
    let opt = nt + 24;
    if opt + size_of_optional_header as usize > buf.len() {
        return None;
    }
    let magic = le_u16(&buf[opt..opt + 2]);
    if magic != 0x10B && magic != 0x20B {
        return None;
    }
    let header_size = if is_64bit { 24 + 240 } else { 24 + 224 };
    let st = nt + header_size;
    if st.checked_add(number_of_sections as usize * 40)? > buf.len() {
        return None;
    }
    let (nrva_off, dirs_off) = if is_64bit {
        (opt + 108, opt + 112)
    } else {
        (opt + 92, opt + 96)
    };
    let mut sections = Vec::new();
    for i in 0..number_of_sections as usize {
        let off = st + i * 40;
        let s = &buf[off..off + 40];
        let mut name = [0u8; 8];
        name.copy_from_slice(&s[0..8]);
        sections.push((
            le_u32(&s[12..16]),
            le_u32(&s[8..12]),
            le_u32(&s[16..20]),
            le_u32(&s[20..24]),
            name,
        ));
    }
    Some(MiniPe {
        opt_offset: opt,
        size_of_headers: le_u32(&buf[opt + 60..opt + 64]),
        file_alignment: le_u32(&buf[opt + 36..opt + 40]),
        checksum_offset: opt + 64,
        number_of_rva_and_sizes: le_u32(&buf[nrva_off..nrva_off + 4]),
        dirs_offset: dirs_off,
        sections,
    })
}

impl MiniPe {
    fn data_directory(&self, buf: &[u8], index: usize) -> Option<(u32, u32)> {
        if index as u32 >= self.number_of_rva_and_sizes {
            return None;
        }
        let off = self.dirs_offset + index * 8;
        if off + 8 > buf.len() {
            return None;
        }
        Some((le_u32(&buf[off..off + 4]), le_u32(&buf[off + 4..off + 8])))
    }
    fn section_data<'a>(&self, buf: &'a [u8], name: &str) -> Option<&'a [u8]> {
        let mut padded = [0u8; 8];
        let n = name.len().min(8);
        padded[..n].copy_from_slice(&name.as_bytes()[..n]);
        for (va, vs, raw_size, raw_ptr, sname) in &self.sections {
            let _ = (va, vs);
            if *sname == padded {
                let start = *raw_ptr as usize;
                let end = start.checked_add(*raw_size as usize)?;
                if end > buf.len() {
                    return None;
                }
                return Some(&buf[start..end]);
            }
        }
        None
    }
    fn rva_to_offset(&self, buf: &[u8], rva: u32) -> Option<usize> {
        for (va, vs, _rs, rp, _) in &self.sections {
            let start = *va as u64;
            let end = start + *vs as u64;
            if start <= rva as u64 && (rva as u64) < end {
                let off = *rp as u64 + (rva as u64 - start);
                if off >= buf.len() as u64 - 4 {
                    return None;
                }
                return Some(off as usize);
            }
        }
        None
    }
}

// ---------------------------------------------------------------------------
// efi_image_parse / PE256
// ---------------------------------------------------------------------------

/// One hashed region: (file offset, length).
pub type ImageRegion = (usize, usize);

/// Add a region, rejecting overlaps — `efi_image_region_add`.
/// Regions are kept sorted by offset.
fn region_add(regions: &mut Vec<ImageRegion>, start: usize, end: usize) -> bool {
    if end < start {
        return false;
    }
    for &(s, e) in regions.iter() {
        if start < e && s < end {
            return false; // overlapping region
        }
    }
    regions.push((start, end));
    regions.sort();
    true
}

/// Parse a PE image into its authenticode hash regions —
/// `efi_image_parse`. Returns `None` when the image is not a valid
/// PE or regions overlap.
pub fn efi_image_parse(buf: &[u8]) -> Option<Vec<ImageRegion>> {
    if buf.len() < 0x80 {
        return None;
    }
    let pe = parse_mini_pe(buf)?;
    let mut regions: Vec<ImageRegion> = Vec::new();
    let checksum_off = pe.checksum_offset;
    let subsystem_off = pe.opt_offset + 68;
    let sec_dir_off = pe.dirs_offset + 4 * 8;
    let mut auth_size: u32 = 0;
    // 1. File headers: everything up to CheckSum, then from
    // Subsystem up to (but excluding) the Certificates Table entry,
    // then the remainder of the headers.
    if !region_add(&mut regions, 0, checksum_off) {
        return None;
    }
    if pe.number_of_rva_and_sizes <= 4 {
        if !region_add(&mut regions, subsystem_off, pe.size_of_headers as usize) {
            return None;
        }
    } else {
        if !region_add(&mut regions, subsystem_off, sec_dir_off) {
            return None;
        }
        if !region_add(&mut regions, sec_dir_off + 8, pe.size_of_headers as usize) {
            return None;
        }
        auth_size = pe.data_directory(buf, 4).map(|(_, size)| size).unwrap_or(0);
    }
    let mut bytes_hashed = pe.size_of_headers as usize;
    let align = if pe.file_alignment == 0 {
        1
    } else {
        pe.file_alignment as usize
    };
    // 2. Sections, in ascending VA order (`cmp_pe_section`).
    let mut sorted: Vec<(u32, u32, u32, u32, [u8; 8])> = pe.sections.clone();
    sorted.sort_by_key(|s| s.0);
    for (_va, _vs, raw_size, raw_ptr, _) in &sorted {
        if *raw_size == 0 {
            continue;
        }
        let size = (*raw_size as usize + align - 1) & !(align - 1);
        if !region_add(
            &mut regions,
            *raw_ptr as usize,
            (*raw_ptr as usize).saturating_add(size),
        ) {
            return None;
        }
        bytes_hashed += size;
    }
    // 3. Extra data excluding the Certificates Table.
    if bytes_hashed + auth_size as usize <= buf.len()
        && bytes_hashed + auth_size as usize > bytes_hashed
    {
        let end = buf.len() - auth_size as usize;
        if end > bytes_hashed && !region_add(&mut regions, bytes_hashed, end) {
            return None;
        }
    } else if bytes_hashed < buf.len()
        && auth_size == 0
        && !region_add(&mut regions, bytes_hashed, buf.len())
    {
        return None;
    }
    Some(regions)
}

/// Compute the PE256 (AppLocker SHA-256) hash of a PE buffer —
/// `PE256Buffer`. Only buffers of 1 KiB..64 MiB are accepted, like
/// the C code. Returns `None` when the image is not a valid PE or
/// a region runs past the end of the buffer.
pub fn pe256(buf: &[u8]) -> Option<[u8; 32]> {
    if buf.is_empty() || buf.len() < 1024 || buf.len() > 64 * 1024 * 1024 {
        return None;
    }
    let regions = efi_image_parse(buf)?;
    // Hash the regions in order, checking bounds first.
    let mut msg = Vec::new();
    for &(off, end) in &regions {
        if off > buf.len() || end > buf.len() || end < off {
            return None;
        }
        msg.extend_from_slice(&buf[off..end]);
    }
    Some(sha256(&msg))
}

/// `PE256Buffer` with SHA-1 — the Authenticode SHA-1 digest over
/// the same regions `pe256` hashes. Same 1 KiB..64 MiB limits.
pub fn pe_sha1(buf: &[u8]) -> Option<[u8; 20]> {
    if buf.is_empty() || buf.len() < 1024 || buf.len() > 64 * 1024 * 1024 {
        return None;
    }
    let regions = efi_image_parse(buf)?;
    let mut msg = Vec::new();
    for &(off, end) in &regions {
        if off > buf.len() || end > buf.len() || end < off {
            return None;
        }
        msg.extend_from_slice(&buf[off..end]);
    }
    Some(sha1(&msg))
}

/// `true` when the SHA-256 of `buf` is in `list` —
/// `IsBufferInDB` (the embedded `sha256db` is supplied by the
/// caller as a list of hashes).
pub fn is_buffer_in_db(buf: &[u8], db: &[[u8; 32]]) -> bool {
    let hash = sha256(buf);
    db.contains(&hash)
}

// ---------------------------------------------------------------------------
// DBX — `IsRevokedByDbx`
// ---------------------------------------------------------------------------

/// `EFI_CERT_SHA256_GUID` (`efi.h`): {0xc1c41626, 0x504c, 0x4092,
/// {0xac, 0xa9, 0x41, 0xf9, 0x36, 0x93, 0x43, 0x28}}.
pub const EFI_CERT_SHA256_GUID: [u8; 16] = [
    0x26, 0x16, 0xC4, 0xC1, 0x4C, 0x50, 0x92, 0x40, 0xAC, 0xA9, 0x41, 0xF9, 0x36, 0x93, 0x43, 0x28,
];

/// Parsed DBX — hashes of *every* SHA-256 signature list in the
/// blob (unlike the C code, which reads only the first list).
#[derive(Debug, Clone)]
pub struct DbxInfo {
    /// SHA-256 hashes in the list.
    pub hashes: Vec<[u8; 32]>,
}

/// Parse a `dbx_*.bin` blob — the `EFI_VARIABLE_AUTHENTICATION_2`
/// + `EFI_SIGNATURE_LIST` walk in `IsRevokedByDbx`. Returns `None`
///   when the blob is too small, holds no SHA-256 list, or is
///   malformed.
///
/// Unlike the C code, which stops at the FIRST signature list, this
/// walks *every* `EFI_SIGNATURE_LIST` in the blob and collects the
/// hashes of all SHA-256 lists (non-SHA-256 lists, e.g. X.509, are
/// skipped). A real `dbx_*.bin` can carry several lists, and a hash
/// that lives only in a later list is revoked too. For a
/// single-list DBX the result is identical to the C code.
pub fn parse_dbx(dbx: &[u8]) -> Option<DbxInfo> {
    // EFI_VARIABLE_AUTHENTICATION_2 = EFI_TIME (16) + AuthInfo.
    if dbx.len() <= 16 + 8 {
        return None;
    }
    let auth_len = le_u32(&dbx[16..20]) as usize;
    let mut off = auth_len + 16;
    if dbx.len() <= off {
        return None;
    }
    let mut hashes = Vec::new();
    // Walk every EFI_SIGNATURE_LIST until the blob ends. A list
    // that is malformed stops the walk, but hashes already
    // collected from earlier lists are kept: a trailing garbage
    // list must not un-revoke hashes seen before it (fail closed
    // for revocation — a hash once seen as revoked stays revoked).
    while off + 28 <= dbx.len() {
        let is_sha256 = dbx[off..off + 16] == EFI_CERT_SHA256_GUID;
        let list_size = le_u32(&dbx[off + 16..off + 20]) as usize;
        let header_size = le_u32(&dbx[off + 20..off + 24]) as usize;
        let sig_size = le_u32(&dbx[off + 24..off + 28]) as usize;
        if list_size < 28 + header_size || sig_size == 0 {
            break;
        }
        if list_size > dbx.len() - off {
            break;
        }
        if is_sha256 {
            if sig_size < 16 + 32 {
                break;
            }
            let nb_entries = (list_size - header_size - 28) / sig_size;
            let mut entry = off + 28 + header_size;
            for _ in 0..nb_entries {
                if entry + sig_size > dbx.len() {
                    break;
                }
                let mut hash = [0u8; 32];
                hash.copy_from_slice(&dbx[entry + 16..entry + 48]);
                hashes.push(hash);
                entry += sig_size;
            }
        }
        off += list_size;
    }
    if hashes.is_empty() {
        return None;
    }
    Some(DbxInfo { hashes })
}

/// `true` when `hash` (a PE256) is in the DBX — `IsRevokedByDbx`.
/// `dbx` is the raw `dbx_<arch>.bin` blob. Returns `false` when
/// the blob cannot be parsed (the C code logs a warning and
/// continues as "not revoked").
pub fn is_revoked_by_dbx(hash: &[u8; 32], dbx: &[u8]) -> bool {
    match parse_dbx(dbx) {
        Some(info) => info.hashes.iter().any(|h| h == hash),
        None => false,
    }
}

/// Parse the `EFI_TIME` timestamp at the start of a DBX blob
/// (`EFI_VARIABLE_AUTHENTICATION_2`: 16-byte `EFI_TIME`, then the
/// auth info) to Unix seconds. `None` when the blob is too short
/// or the date is invalid.
///
/// The timestamp is day-granular: it is normalised to noon UTC on
/// the calendar date. DBX blobs are versioned by day (the stamp is
/// only ever compared with [`use_local_dbx`]), and the time-of-day
/// fields of an `EFI_TIME` carry no version signal — worse, they
/// make the comparison timezone-sensitive (Rufus 4.10 had to fix
/// DBX updates being falsely reported in some timezones for exactly
/// this reason). Noon UTC is the pinned value: 2024-12-24 parses
/// to 1_735_041_600 whatever time-of-day the blob carries.
pub fn dbx_timestamp(dbx: &[u8]) -> Option<u64> {
    if dbx.len() < 16 {
        return None;
    }
    let year = le_u16(&dbx[0..2]) as i64;
    let month = dbx[2] as u32;
    let day = dbx[3] as u32;
    let hour = dbx[4] as u32;
    let minute = dbx[5] as u32;
    let second = dbx[6] as u32;
    if !(1..=12).contains(&month) || day == 0 || day > 31 || hour > 23 || minute > 59 || second > 60
    {
        return None;
    }
    // days_from_civil (Howard Hinnant's algorithm).
    let y = if month <= 2 { year - 1 } else { year };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = if month > 2 { month - 3 } else { month + 9 } as i64;
    let doy = (153 * mp + 2) / 5 + day as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    // Noon UTC on the date; the time-of-day fields are validated
    // above but carry no version signal (see doc comment).
    Some((days * 86_400 + 12 * 3600) as u64)
}

/// Whether a more recent local DBX should be preferred —
/// `UseLocalDbx` (`net.c`). The C version compares the stored
/// `DBXTimestamp_<arch>` setting (the timestamp of the local
/// `dbx_<arch>.bin` file) against the embedded DBX timestamp; the
/// setting is just the local file's timestamp, so this compares
/// the two blobs' `EFI_TIME` timestamps directly. `true` only
/// when the local DBX is strictly newer.
pub fn use_local_dbx(local_dbx: &[u8], embedded_dbx: &[u8]) -> bool {
    match (dbx_timestamp(local_dbx), dbx_timestamp(embedded_dbx)) {
        (Some(local), Some(embedded)) => local > embedded,
        _ => false,
    }
}

/// Resolve the local DBX path for `arch` — where a downloaded
/// `dbx_<arch>.bin` lives: `%LOCALAPPDATA%\KalaBoot\` on Windows,
/// `$XDG_DATA_HOME/kalaboot/` (else `~/.local/share/kalaboot/`)
/// on other platforms. `None` when no app-data directory can be
/// resolved from the environment.
pub fn local_dbx_path(arch: Arch) -> Option<std::path::PathBuf> {
    let name = EFI_ARCHNAME.get(arch as usize).copied().unwrap_or("");
    if name.is_empty() {
        return None;
    }
    let file = format!("dbx_{name}.bin");
    #[cfg(windows)]
    {
        std::env::var_os("LOCALAPPDATA")
            .map(|base| std::path::PathBuf::from(base).join("KalaBoot").join(file))
    }
    #[cfg(not(windows))]
    {
        if let Some(xdg) = std::env::var_os("XDG_DATA_HOME") {
            if !xdg.is_empty() {
                return Some(std::path::PathBuf::from(xdg).join("kalaboot").join(file));
            }
        }
        std::env::var_os("HOME").map(|home| {
            std::path::PathBuf::from(home)
                .join(".local/share/kalaboot")
                .join(file)
        })
    }
}

// ---------------------------------------------------------------------------
// SBAT / SVN / cert revocation — `IsRevokedBySbat`, `IsRevokedBySvn`,
// `IsRevokedByCert`
// ---------------------------------------------------------------------------

/// One SBAT level entry (`sbat_entry_t`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SbatEntry {
    pub product: String,
    pub version: u32,
}

/// Parse an `sbat_level.txt` document — `GetSbatEntries` (same
/// rules as `pe_parser.rs`: `#` comments, blank lines, `0x` hex
/// versions, version-0 entries dropped).
pub fn parse_sbat_level(text: &str) -> Vec<SbatEntry> {
    let mut out = Vec::new();
    for line in text.replace('\r', "\n").split('\n') {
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

/// `true` when the PE's `.sbat` section lists a product version
/// below the SBAT minimum — `IsRevokedBySbat`.
pub fn is_revoked_by_sbat(pe: &[u8], sbat_entries: &[SbatEntry]) -> bool {
    let Some(header) = parse_mini_pe(pe) else {
        return false;
    };
    let Some(sbat) = header.section_data(pe, ".sbat") else {
        return false;
    };
    let text = String::from_utf8_lossy(sbat);
    for line in text.split('\n') {
        // The `.sbat` section is NUL-padded to its raw size, so a
        // last line without a trailing newline carries trailing
        // NULs that would otherwise break the version parse below
        // (`"1\0\0…"` is not a number) and silently drop the entry.
        let line = line.trim_end_matches(['\r', '\0']);
        if line.is_empty() {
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
        let version: u32 = match version_str.trim().parse() {
            Ok(v) => v,
            Err(_) => continue,
        };
        if version == 0 {
            continue;
        }
        for entry in sbat_entries {
            if entry.product == product && version < entry.version {
                return true;
            }
        }
    }
    false
}

fn find_resource_rva(pe: &[u8], header: &MiniPe, name: &[u16]) -> Option<(u32, u32)> {
    let (rva, _) = header.data_directory(pe, 2)?;
    if rva == 0 {
        return None;
    }
    let root = header.rva_to_offset(pe, rva)?;
    find_resource_recursive(pe, root, root, name, false, 0)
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
    for i in 0..named + ids {
        let entry_off = dir + 16 + i * 8;
        if entry_off + 8 > buf.len() {
            return None;
        }
        let name_field = le_u32(&buf[entry_off..entry_off + 4]);
        let offset_field = le_u32(&buf[entry_off + 4..entry_off + 8]);
        if !found && i < named {
            let str_off = root + (name_field & 0x7FFF_FFFF) as usize;
            if str_off + 2 > buf.len() {
                return None;
            }
            let len = le_u16(&buf[str_off..str_off + 2]) as usize;
            if len != name.len() || str_off + 2 + len * 2 > buf.len() {
                continue;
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

/// `true` when a PE resource SVN is below the SBAT minimum —
/// `IsRevokedBySvn`. Only all-uppercase SBAT products are
/// considered (SVN resource names are uppercase).
pub fn is_revoked_by_svn(pe: &[u8], sbat_entries: &[SbatEntry]) -> bool {
    if sbat_entries.is_empty() {
        return false;
    }
    let Some(header) = parse_mini_pe(pe) else {
        return false;
    };
    for entry in sbat_entries {
        if entry.product.is_empty() || !entry.product.bytes().all(|b| b.is_ascii_uppercase()) {
            continue;
        }
        let name: Vec<u16> = entry.product.encode_utf16().collect();
        let Some((rsrc_rva, rsrc_len)) = find_resource_rva(pe, &header, &name) else {
            continue;
        };
        if rsrc_len != 4 {
            continue;
        }
        let Some(off) = header.rva_to_offset(pe, rsrc_rva) else {
            continue;
        };
        if off + 4 > pe.len() {
            continue;
        }
        let svn = le_u32(&pe[off..off + 4]);
        if svn < entry.version {
            return true;
        }
    }
    false
}

/// `true` when a certificate thumbprint is in the revoked list —
/// `IsRevokedByCert` (the expert-mode gate is the caller's job:
/// the C code only checks when `expert_mode` is set).
pub fn is_revoked_by_cert(thumbprint: &[u8; 20], revoked: &[[u8; 20]]) -> bool {
    revoked.iter().any(|t| t == thumbprint)
}

/// Parse a thumbprint list file (one SHA-1 hex string per line) —
/// `GetThumbprintEntries`.
pub fn parse_thumbprints(text: &str) -> Vec<[u8; 20]> {
    fn hex_val(b: u8) -> Option<u8> {
        match b {
            b'0'..=b'9' => Some(b - b'0'),
            b'a'..=b'f' => Some(b - b'a' + 10),
            b'A'..=b'F' => Some(b - b'A' + 10),
            _ => None,
        }
    }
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
// Secure Boot authority — `IsSignedBySecureBootAuthority`
// (minimal DER parsing, private to this module)
// ---------------------------------------------------------------------------

fn der_read_tlv(buf: &[u8], pos: usize) -> Option<(u8, bool, &[u8], usize)> {
    if pos >= buf.len() {
        return None;
    }
    let tag = buf[pos];
    if tag & 0x1F == 0x1F {
        return None;
    }
    let mut p = pos + 1;
    if p >= buf.len() {
        return None;
    }
    let lb = buf[p];
    p += 1;
    let len: usize;
    if lb & 0x80 != 0 {
        let n = (lb & 0x7F) as usize;
        if n == 0 || n > 4 || p + n > buf.len() {
            return None;
        }
        let mut v = 0usize;
        for i in 0..n {
            v = (v << 8) | buf[p + i] as usize;
        }
        len = v;
        p += n;
    } else {
        len = lb as usize;
    }
    if p + len > buf.len() {
        return None;
    }
    Some((tag, tag & 0x20 != 0, &buf[p..p + len], p + len))
}

fn der_children(value: &[u8]) -> Vec<(u8, bool, &[u8])> {
    let mut out = Vec::new();
    let mut pos = 0usize;
    while let Some((tag, cons, val, next)) = der_read_tlv(value, pos) {
        out.push((tag, cons, val));
        if next <= pos {
            break;
        }
        pos = next;
    }
    out
}

fn der_oid_string(value: &[u8]) -> Option<String> {
    if value.is_empty() {
        return None;
    }
    let mut arcs = vec![(value[0] / 40) as u64, (value[0] % 40) as u64];
    let mut i = 1;
    while i < value.len() {
        let mut v: u64 = 0;
        loop {
            if i >= value.len() {
                return None;
            }
            let b = value[i];
            i += 1;
            v = (v << 7) | (b & 0x7F) as u64;
            if b & 0x80 == 0 {
                break;
            }
        }
        arcs.push(v);
    }
    Some(
        arcs.iter()
            .map(|a| a.to_string())
            .collect::<Vec<_>>()
            .join("."),
    )
}

fn der_string(tag: u8, value: &[u8]) -> String {
    match tag {
        0x1E => {
            let units: Vec<u16> = value
                .as_chunks::<2>()
                .0
                .iter()
                .map(|c| u16::from_be_bytes([c[0], c[1]]))
                .collect();
            String::from_utf16_lossy(&units)
        }
        _ => String::from_utf8_lossy(value).into_owned(),
    }
}

/// Extract CN (OID 2.5.4.3) from a Name TLV value; also returns the
/// full Name value bytes for identity comparison.
fn name_cn(name_value: &[u8]) -> Option<String> {
    for rdn in der_children(name_value) {
        for atv in der_children(rdn.2) {
            let parts = der_children(atv.2);
            if parts.len() >= 2
                && parts[0].0 == 0x06
                && der_oid_string(parts[0].2).as_deref() == Some("2.5.4.3")
            {
                return Some(der_string(parts[1].0, parts[1].2));
            }
        }
    }
    None
}

struct MiniCert {
    issuer_name: Vec<u8>,
    subject_name: Vec<u8>,
    serial: Vec<u8>,
    subject_cn: Option<String>,
    thumbprint: [u8; 20],
}

fn parse_mini_cert(der: &[u8]) -> Option<MiniCert> {
    let (tag, _, value, _) = der_read_tlv(der, 0)?;
    if tag != 0x30 {
        return None;
    }
    let top = der_children(value);
    let tbs = top.iter().find(|c| c.0 == 0x30)?;
    let parts = der_children(tbs.2);
    let mut idx = 0;
    if idx < parts.len() && parts[idx].0 == 0xA0 {
        idx += 1; // [0] version
    }
    let serial = if idx < parts.len() && parts[idx].0 == 0x02 {
        let v = parts[idx].2.to_vec();
        idx += 1;
        v
    } else {
        return None;
    };
    idx += 1; // signature algorithm
    let issuer = if idx < parts.len() && parts[idx].0 == 0x30 {
        let v = parts[idx].2.to_vec();
        idx += 1;
        v
    } else {
        return None;
    };
    idx += 1; // validity
    let subject = if idx < parts.len() && parts[idx].0 == 0x30 {
        let v = parts[idx].2.to_vec();
        idx += 1;
        v
    } else {
        return None;
    };
    let _ = idx;
    Some(MiniCert {
        subject_cn: name_cn(&subject),
        issuer_name: issuer,
        subject_name: subject,
        serial,
        thumbprint: sha1(der),
    })
}

/// Signer/issuer info from a PE's PKCS#7 blob — the pure-parsing
/// core of `GetIssuerCertificateInfo`: returns
/// (return_code, name, thumbprint) with the C codes 0/1/2.
fn issuer_certificate_info(pe: &[u8]) -> (i32, Option<(String, [u8; 20])>) {
    let Some(header) = parse_mini_pe(pe) else {
        return (0, None);
    };
    let Some((va, size)) = header.data_directory(pe, 4) else {
        return (0, None);
    };
    if va == 0 || size == 0 || size < 8 {
        return (0, None);
    }
    let off = va as usize;
    if off + size as usize > pe.len() {
        return (0, None);
    }
    let cert = &pe[off..off + size as usize];
    let dw_length = le_u32(&cert[0..4]) as usize;
    let w_cert_type = le_u16(&cert[6..8]);
    if dw_length <= 8 || dw_length > size as usize || w_cert_type != 0x0002 {
        return (0, None);
    }
    let pkcs7 = &cert[8..dw_length];
    // ContentInfo { OID signedData, [0] SignedData }.
    let (tag, _, outer_value, _) = match der_read_tlv(pkcs7, 0) {
        Some(t) => t,
        None => return (0, None),
    };
    if tag != 0x30 {
        return (0, None);
    }
    let outer = der_children(outer_value);
    if outer.len() < 2 || outer[0].0 != 0x06 {
        return (0, None);
    }
    if der_oid_string(outer[0].2).as_deref() != Some("1.2.840.113549.1.7.2") {
        return (0, None);
    }
    if outer[1].0 != 0xA0 {
        return (0, None);
    }
    let (sd_tag, _, sd_value, _) = match der_read_tlv(outer[1].2, 0) {
        Some(t) => t,
        None => return (0, None),
    };
    if sd_tag != 0x30 {
        return (0, None);
    }
    let sd = der_children(sd_value);
    let mut certs: Vec<MiniCert> = Vec::new();
    let mut signer_issuer: Option<(Vec<u8>, Vec<u8>)> = None;
    for part in sd.iter().skip(3) {
        if part.0 == 0xA0 {
            // Certificates bag.
            let mut pos = 0usize;
            while let Some((_t, _, _, next)) = der_read_tlv(part.2, pos) {
                if let Some(c) = parse_mini_cert(&part.2[pos..next]) {
                    certs.push(c);
                }
                if next <= pos {
                    break;
                }
                pos = next;
            }
        } else if part.0 == 0x31 {
            // signerInfos: first SignerInfo's issuer+serial.
            for si in der_children(part.2) {
                let si_parts = der_children(si.2);
                if si_parts.len() < 2 {
                    continue;
                }
                let ias = der_children(si_parts[1].2);
                if ias.len() >= 2 && ias[0].0 == 0x30 && ias[1].0 == 0x02 {
                    signer_issuer = Some((ias[0].2.to_vec(), ias[1].2.to_vec()));
                    break;
                }
            }
        }
    }
    let Some((issuer_name, serial)) = signer_issuer else {
        return (0, None);
    };
    let signer = match certs
        .iter()
        .find(|c| c.issuer_name == issuer_name && c.serial == serial)
    {
        Some(c) => c,
        None => return (0, None),
    };
    // Issuer = the cert whose subject is the signer's issuer.
    let issuer = certs
        .iter()
        .find(|c| c.subject_name == signer.issuer_name && !std::ptr::eq(*c, signer));
    match issuer {
        Some(iss) => (2, iss.subject_cn.clone().map(|n| (n, iss.thumbprint))),
        None => (1, signer.subject_cn.clone().map(|n| (n, signer.thumbprint))),
    }
}

/// `true` when the PE is signed by a Secure Boot authority —
/// `IsSignedBySecureBootAuthority`: the issuer (or signer, when
/// no separate issuer is present) thumbprint must be in
/// `active_thumbprints` (the `db_sb_active_txt` list).
pub fn is_signed_by_secure_boot_authority(pe: &[u8], active_thumbprints: &[[u8; 20]]) -> bool {
    let (ret, info) = issuer_certificate_info(pe);
    if ret == 0 {
        return false;
    }
    let Some((_, thumbprint)) = info else {
        return false;
    };
    active_thumbprints.contains(&thumbprint)
}

// ---------------------------------------------------------------------------
// IsBootloaderRevoked
// ---------------------------------------------------------------------------

/// Outcome of `IsBootloaderRevoked`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Revocation {
    /// Not signed (C prints "(Unsigned Bootloader)", returns 0).
    Unsigned,
    /// Signed and not revoked (returns 0).
    NotRevoked,
    /// Revoked via DBX (1).
    Dbx,
    /// Revoked via Microsoft SSP hash list (2).
    Ssp,
    /// Revoked via SBAT (3).
    Sbat,
    /// Revoked via SVN (4).
    Svn,
    /// Revoked via certificate thumbprint (5).
    Cert,
    /// Invalid PE (C returns -2).
    Invalid,
    /// PE256 could not be computed (C returns -1).
    HashError,
}

/// Full revocation inputs — the databases Rufus keeps as globals
/// (`sbat_entries`, `sb_active_certs`, `sb_revoked_certs`,
/// `pe256ssp`, embedded `dbx_*.bin`).
pub struct RevocationInputs<'a> {
    /// Raw `dbx_<arch>.bin` blob, if available.
    pub dbx: Option<&'a [u8]>,
    /// Microsoft SSP PE256 hashes.
    pub ssp_hashes: &'a [[u8; 32]],
    /// SBAT minimum versions.
    pub sbat_entries: &'a [SbatEntry],
    /// Revoked certificate thumbprints (only consulted when
    /// `expert_mode` is set in Rufus — pass an empty slice
    /// otherwise).
    pub revoked_certs: &'a [[u8; 20]],
}

/// Combined Secure Boot revocation check — `IsBootloaderRevoked`.
/// Returns `(outcome, ca2023_signed)`: `ca2023_signed` mirrors the
/// `CA_2023_SIGNED` bit Rufus ORs into the result when the signer
/// name ends in `"CA 2023"`.
pub fn is_bootloader_revoked(pe: &[u8], inputs: &RevocationInputs) -> (Revocation, bool) {
    if pe.len() < 0x100 || le_u16(&pe[0..2]) != 0x5A4D {
        return (Revocation::Invalid, false);
    }
    let e_lfanew = le_i32(&pe[0x3C..0x40]);
    if e_lfanew < 0 || e_lfanew as usize > MAX_PE_SIZE || e_lfanew as usize + 24 + 240 > pe.len() {
        return (Revocation::Invalid, false);
    }
    let nt = e_lfanew as usize;
    if le_u32(&pe[nt..nt + 4]) != 0x4550 {
        return (Revocation::Invalid, false);
    }
    let (ret, info) = issuer_certificate_info(pe);
    if ret == 0 {
        return (Revocation::Unsigned, false);
    }
    let mut ca2023 = false;
    if let Some((name, _)) = &info {
        if name.ends_with("CA 2023") {
            ca2023 = true;
        }
    }
    let Some(hash) = pe256(pe) else {
        return (Revocation::HashError, ca2023);
    };
    if let Some(dbx) = inputs.dbx {
        if is_revoked_by_dbx(&hash, dbx) {
            return (Revocation::Dbx, ca2023);
        }
    }
    if inputs.ssp_hashes.contains(&hash) {
        return (Revocation::Ssp, ca2023);
    }
    if is_revoked_by_sbat(pe, inputs.sbat_entries) {
        return (Revocation::Sbat, ca2023);
    }
    if is_revoked_by_svn(pe, inputs.sbat_entries) {
        return (Revocation::Svn, ca2023);
    }
    if let Some((_, thumbprint)) = &info {
        if is_revoked_by_cert(thumbprint, inputs.revoked_certs) {
            return (Revocation::Cert, ca2023);
        }
    }
    (Revocation::NotRevoked, ca2023)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build_test_pe(sbat: Option<&[u8]>) -> Vec<u8> {
        // 0x600 bytes: headers (0x200) + .text (0x200..0x400) +
        // .sbat (0x400..0x600, FileAlignment-rounded).
        let mut buf = vec![0u8; 0x600];
        buf[0] = b'M';
        buf[1] = b'Z';
        buf[0x3C..0x40].copy_from_slice(&0x80u32.to_le_bytes());
        let nt = 0x80;
        buf[nt..nt + 4].copy_from_slice(b"PE\0\0");
        buf[nt + 4..nt + 6].copy_from_slice(&0x8664u16.to_le_bytes());
        buf[nt + 6..nt + 8].copy_from_slice(&2u16.to_le_bytes());
        buf[nt + 20..nt + 22].copy_from_slice(&240u16.to_le_bytes());
        let opt = nt + 24;
        buf[opt..opt + 2].copy_from_slice(&0x20Bu16.to_le_bytes());
        buf[opt + 36..opt + 40].copy_from_slice(&0x200u32.to_le_bytes()); // FileAlignment
        buf[opt + 60..opt + 64].copy_from_slice(&0x200u32.to_le_bytes()); // SizeOfHeaders
        buf[opt + 108..opt + 112].copy_from_slice(&16u32.to_le_bytes()); // NumberOfRvaAndSizes
        let st = opt + 240;
        // .text: VA 0x1000, VS 0x100, raw 0x200 size 0x100.
        buf[st..st + 8].copy_from_slice(b".text\0\0\0");
        buf[st + 8..st + 12].copy_from_slice(&0x100u32.to_le_bytes());
        buf[st + 12..st + 16].copy_from_slice(&0x1000u32.to_le_bytes());
        buf[st + 16..st + 20].copy_from_slice(&0x100u32.to_le_bytes());
        buf[st + 20..st + 24].copy_from_slice(&0x200u32.to_le_bytes());
        // .sbat: VA 0x2000, VS 0x40, raw 0x400 size 0x40.
        let st2 = st + 40;
        buf[st2..st2 + 8].copy_from_slice(b".sbat\0\0\0");
        buf[st2 + 8..st2 + 12].copy_from_slice(&0x40u32.to_le_bytes());
        buf[st2 + 12..st2 + 16].copy_from_slice(&0x2000u32.to_le_bytes());
        buf[st2 + 16..st2 + 20].copy_from_slice(&0x40u32.to_le_bytes());
        buf[st2 + 20..st2 + 24].copy_from_slice(&0x400u32.to_le_bytes());
        if let Some(s) = sbat {
            buf[0x400..0x400 + s.len()].copy_from_slice(s);
        }
        // Fill .text with a pattern so the hash is stable.
        for (i, b) in buf[0x200..0x300].iter_mut().enumerate() {
            *b = (i % 251) as u8;
        }
        buf
    }

    fn build_dbx(hashes: &[[u8; 32]]) -> Vec<u8> {
        // EFI_TIME (16) + WIN_CERTIFICATE_UEFI_GUID header:
        // dwLength covers the AuthInfo header (8 + 16 = 24).
        let mut dbx = vec![0u8; 16];
        dbx.extend_from_slice(&24u32.to_le_bytes()); // dwLength
        dbx.extend_from_slice(&0x0200u16.to_le_bytes()); // wRevision
        dbx.extend_from_slice(&0x0EF1u16.to_le_bytes()); // wCertificateType
        dbx.extend_from_slice(&[0u8; 16]); // CertType GUID (unused here)
                                           // EFI_SIGNATURE_LIST: GUID + ListSize + HeaderSize + SigSize.
        let sig_size = 48u32;
        let list_size = 28 + hashes.len() as u32 * sig_size;
        dbx.extend_from_slice(&EFI_CERT_SHA256_GUID);
        dbx.extend_from_slice(&list_size.to_le_bytes());
        dbx.extend_from_slice(&0u32.to_le_bytes());
        dbx.extend_from_slice(&sig_size.to_le_bytes());
        for h in hashes {
            dbx.extend_from_slice(&[0u8; 16]); // owner GUID
            dbx.extend_from_slice(h);
        }
        dbx
    }

    #[test]
    fn sha256_vectors() {
        assert_eq!(
            sha256(b""),
            [
                0xe3, 0xb0, 0xc4, 0x42, 0x98, 0xfc, 0x1c, 0x14, 0x9a, 0xfb, 0xf4, 0xc8, 0x99, 0x6f,
                0xb9, 0x24, 0x27, 0xae, 0x41, 0xe4, 0x64, 0x9b, 0x93, 0x4c, 0xa4, 0x95, 0x99, 0x1b,
                0x78, 0x52, 0xb8, 0x55
            ]
        );
        assert_eq!(
            sha256(b"abc"),
            [
                0xba, 0x78, 0x16, 0xbf, 0x8f, 0x01, 0xcf, 0xea, 0x41, 0x41, 0x40, 0xde, 0x5d, 0xae,
                0x22, 0x23, 0xb0, 0x03, 0x61, 0xa3, 0x96, 0x17, 0x7a, 0x9c, 0xb4, 0x10, 0xff, 0x61,
                0xf2, 0x00, 0x15, 0xad
            ]
        );
    }

    #[test]
    fn efi_image_regions_cover_headers_and_sections() {
        let pe = build_test_pe(None);
        let regions = efi_image_parse(&pe).unwrap();
        // Header regions: [0, CheckSum) and [Subsystem, SizeOfHeaders).
        assert!(regions.contains(&(0, 0x80 + 24 + 64)));
        assert!(regions.iter().any(|&(s, e)| s <= 0x200 && e == 0x200));
        // .text section region (rounded to FileAlignment 0x200).
        assert!(regions.contains(&(0x200, 0x400)));
        // Overlapping regions are rejected.
        let mut r = vec![(0usize, 10usize)];
        assert!(!region_add(&mut r, 5, 15));
        assert!(region_add(&mut r, 10, 20));
        assert_eq!(r, vec![(0, 10), (10, 20)]);
    }

    #[test]
    fn pe256_is_stable_and_bounded() {
        let pe = build_test_pe(None);
        let h1 = pe256(&pe).unwrap();
        let h2 = pe256(&pe).unwrap();
        assert_eq!(h1, h2);
        // Changing a hashed byte changes the hash.
        let mut pe2 = pe.clone();
        pe2[0x200] ^= 0xFF;
        assert_ne!(pe256(&pe2).unwrap(), h1);
        // Too small / too large are rejected.
        assert!(pe256(&pe[..512]).is_none());
        assert!(pe256(&[]).is_none());
    }

    #[test]
    fn dbx_parse_and_revoke() {
        let pe = build_test_pe(None);
        let hash = pe256(&pe).unwrap();
        let dbx = build_dbx(&[hash]);
        assert_eq!(parse_dbx(&dbx).unwrap().hashes, vec![hash]);
        assert!(is_revoked_by_dbx(&hash, &dbx));
        assert!(!is_revoked_by_dbx(&[0u8; 32], &dbx));
        // Non-SHA256 list is not parseable.
        let mut bad = dbx.clone();
        bad[40] ^= 0xFF;
        assert!(parse_dbx(&bad).is_none());
        assert!(parse_dbx(&[0u8; 10]).is_none());
    }

    #[test]
    fn sbat_revocation() {
        let entries = parse_sbat_level("shim,2\nsystemd,1\n");
        assert_eq!(entries.len(), 2);
        let pe_old = build_test_pe(Some(b"shim,1\n"));
        assert!(is_revoked_by_sbat(&pe_old, &entries));
        let pe_ok = build_test_pe(Some(b"shim,2\n"));
        assert!(!is_revoked_by_sbat(&pe_ok, &entries));
        let pe_new = build_test_pe(Some(b"shim,3\n"));
        assert!(!is_revoked_by_sbat(&pe_new, &entries));
        assert!(!is_revoked_by_sbat(&build_test_pe(None), &entries));
        assert!(!is_revoked_by_sbat(&build_test_pe(Some(b"shim,1\n")), &[]));
    }

    #[test]
    fn cert_revocation_by_thumbprint() {
        let revoked = parse_thumbprints("0123456789abcdef0123456789abcdef01234567\n");
        assert_eq!(revoked.len(), 1);
        assert!(is_revoked_by_cert(&revoked[0], &revoked));
        assert!(!is_revoked_by_cert(&[0u8; 20], &revoked));
    }

    #[test]
    fn bootloader_revoked_unsigned_and_invalid() {
        let inputs = RevocationInputs {
            dbx: None,
            ssp_hashes: &[],
            sbat_entries: &[],
            revoked_certs: &[],
        };
        // Valid PE, no signature directory → unsigned.
        assert_eq!(
            is_bootloader_revoked(&build_test_pe(None), &inputs).0,
            Revocation::Unsigned
        );
        assert_eq!(
            is_bootloader_revoked(b"not a pe", &inputs).0,
            Revocation::Invalid
        );
        assert_eq!(
            is_bootloader_revoked(&[0u8; 10], &inputs).0,
            Revocation::Invalid
        );
    }

    #[test]
    fn bootloader_revoked_via_sbat() {
        let pe = build_test_pe(Some(b"shim,1\n"));
        let entries = parse_sbat_level("shim,2\n");
        // Unsigned PEs never reach the SBAT check (C only checks
        // signed bootloaders), so this stays Unsigned here; the
        // SBAT path itself is covered by `sbat_revocation`.
        let inputs = RevocationInputs {
            dbx: None,
            ssp_hashes: &[],
            sbat_entries: &entries,
            revoked_certs: &[],
        };
        assert_eq!(is_bootloader_revoked(&pe, &inputs).0, Revocation::Unsigned);
        let _ = entries;
    }

    #[test]
    fn dbx_second_signature_list_is_seen() {
        // A real `dbx_*.bin` can carry several signature lists. The
        // C code (`IsRevokedByDbx`) reads only the FIRST list, so a
        // hash living only in a later list was missed; this port
        // walks every list, so the second list's hash revokes too.
        let pe = build_test_pe(None);
        let hash = pe256(&pe).unwrap();
        let mut dbx = build_dbx(&[[0x11u8; 32]]); // list 1: other hash
                                                  // Append a second SHA-256 list holding `hash`.
        let sig_size = 48u32;
        let list_size = 28 + sig_size;
        dbx.extend_from_slice(&EFI_CERT_SHA256_GUID);
        dbx.extend_from_slice(&list_size.to_le_bytes());
        dbx.extend_from_slice(&0u32.to_le_bytes());
        dbx.extend_from_slice(&sig_size.to_le_bytes());
        dbx.extend_from_slice(&[0u8; 16]);
        dbx.extend_from_slice(&hash);
        assert_eq!(parse_dbx(&dbx).unwrap().hashes, vec![[0x11u8; 32], hash]);
        assert!(is_revoked_by_dbx(&hash, &dbx));
        assert!(is_revoked_by_dbx(&[0x11u8; 32], &dbx));
    }

    #[test]
    fn dbx_x509_list_between_sha256_lists_is_skipped() {
        // List order: SHA-256, X.509 (skipped), SHA-256 — all
        // SHA-256 hashes must be found.
        let pe = build_test_pe(None);
        let hash = pe256(&pe).unwrap();
        let mut dbx = build_dbx(&[[0x11u8; 32]]);
        // X.509 list: any non-SHA-256 GUID, one 48-byte entry.
        let x509_guid = [0xAAu8; 16];
        append_list(&mut dbx, &x509_guid, &[[0x22u8; 32]]);
        append_list(&mut dbx, &EFI_CERT_SHA256_GUID, &[hash]);
        let info = parse_dbx(&dbx).unwrap();
        assert_eq!(info.hashes, vec![[0x11u8; 32], hash]);
        assert!(is_revoked_by_dbx(&hash, &dbx));
        // The X.509 entry's bytes are NOT treated as a hash.
        assert!(!is_revoked_by_dbx(&[0x22u8; 32], &dbx));
    }

    #[test]
    fn dbx_malformed_trailing_list_keeps_earlier_hashes() {
        let pe = build_test_pe(None);
        let hash = pe256(&pe).unwrap();
        let mut dbx = build_dbx(&[hash]);
        // Trailing list header claims a size past the end of the
        // blob: the walk stops, but the first list's hash stays
        // revoked (fail closed for revocation).
        dbx.extend_from_slice(&EFI_CERT_SHA256_GUID);
        dbx.extend_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
        dbx.extend_from_slice(&0u32.to_le_bytes());
        dbx.extend_from_slice(&48u32.to_le_bytes());
        assert_eq!(parse_dbx(&dbx).unwrap().hashes, vec![hash]);
        assert!(is_revoked_by_dbx(&hash, &dbx));
        // A blob whose FIRST list is malformed still parses to None
        // (list header at offset 40: GUID 40..56, list size 56..60).
        let mut bad_first = build_dbx(&[hash]);
        bad_first[56..60].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
        assert!(parse_dbx(&bad_first).is_none());
    }

    #[test]
    fn sha1_incremental_matches_one_shot() {
        // FIPS 180-1 vectors.
        assert_eq!(
            sha1(b""),
            [
                0xda, 0x39, 0xa3, 0xee, 0x5e, 0x6b, 0x4b, 0x0d, 0x32, 0x55, 0xbf, 0xef, 0x95, 0x60,
                0x18, 0x90, 0xaf, 0xd8, 0x07, 0x09
            ]
        );
        assert_eq!(
            sha1(b"abc"),
            [
                0xa9, 0x99, 0x3e, 0x36, 0x47, 0x06, 0x81, 0x6a, 0xba, 0x3e, 0x25, 0x71, 0x78, 0x50,
                0xc2, 0x6c, 0x9c, 0xd0, 0xd8, 0x9d
            ]
        );
        // Same digest whether fed at once, byte by byte, or in
        // odd chunks straddling the 64-byte block boundary.
        let data: Vec<u8> = (0..100_000u32).map(|i| (i * 31 + 7) as u8).collect();
        let expected = sha1(&data);
        for chunk in [1usize, 7, 63, 64, 65, 1000] {
            let mut s = Sha1::new();
            for c in data.chunks(chunk) {
                s.update(c);
            }
            assert_eq!(s.finalize(), expected, "chunk size {chunk}");
        }
        let mut s = Sha1::new();
        s.update(&data[..55]);
        s.update(&data[55..56]);
        s.update(&data[56..]);
        assert_eq!(s.finalize(), expected);
    }

    fn append_list(dbx: &mut Vec<u8>, guid: &[u8; 16], hashes: &[[u8; 32]]) {
        let sig_size = 48u32;
        let list_size = 28 + hashes.len() as u32 * sig_size;
        dbx.extend_from_slice(guid);
        dbx.extend_from_slice(&list_size.to_le_bytes());
        dbx.extend_from_slice(&0u32.to_le_bytes());
        dbx.extend_from_slice(&sig_size.to_le_bytes());
        for h in hashes {
            dbx.extend_from_slice(&[0u8; 16]);
            dbx.extend_from_slice(h);
        }
    }

    #[test]
    fn dbx_timestamp_and_local_preference() {
        // EFI_TIME: 2024-12-24 12:00:00 vs 2023-01-01 00:00:00.
        fn dbx_with_time(year: u16, month: u8, day: u8) -> Vec<u8> {
            let mut dbx = vec![0u8; 16];
            dbx[0..2].copy_from_slice(&year.to_le_bytes());
            dbx[2] = month;
            dbx[3] = day;
            dbx[4] = 12;
            dbx
        }
        let newer = dbx_with_time(2024, 12, 24);
        let older = dbx_with_time(2023, 1, 1);
        assert_eq!(dbx_timestamp(&newer), Some(1_735_041_600));
        assert!(use_local_dbx(&newer, &older));
        assert!(!use_local_dbx(&older, &newer));
        assert!(!use_local_dbx(&newer, &newer));
        assert!(dbx_timestamp(&[0u8; 10]).is_none());
        // A month-13 timestamp is invalid.
        assert!(dbx_timestamp(&dbx_with_time(2024, 13, 1)).is_none());
        // Local path resolution.
        let path = local_dbx_path(Arch::X86_64).unwrap();
        assert!(path.ends_with("dbx_x64.bin"));
        assert!(local_dbx_path(Arch::Unknown).is_none());
    }

    #[test]
    fn pe_sha1_matches_regions() {
        let pe = build_test_pe(None);
        let digest = pe_sha1(&pe).unwrap();
        assert_eq!(
            digest,
            sha1(&{
                let regions = efi_image_parse(&pe).unwrap();
                let mut msg = Vec::new();
                for &(off, end) in &regions {
                    msg.extend_from_slice(&pe[off..end]);
                }
                msg
            })
        );
        assert!(pe_sha1(b"short").is_none());
    }

    #[test]
    fn arch_mapping() {
        assert_eq!(machine_to_arch(0x8664), Arch::X86_64);
        assert_eq!(machine_to_arch(0x014C), Arch::X86_32);
        assert_eq!(machine_to_arch(0xAA64), Arch::Arm64);
        assert_eq!(machine_to_arch(0x1234), Arch::Unknown);
        assert_eq!(EFI_ARCHNAME[2], "x64");
    }

    #[test]
    fn buffer_in_db() {
        let db = vec![sha256(b"hello")];
        assert!(is_buffer_in_db(b"hello", &db));
        assert!(!is_buffer_in_db(b"world", &db));
    }
}
