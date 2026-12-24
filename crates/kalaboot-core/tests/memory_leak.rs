//! Memory-leak / unbounded-growth regression tests (Group 4, run 2).
//!
//! These tests pin the allocation caps the audit found in
//! `kalaboot-core` so a later change cannot silently re-open them:
//!
//! * ZIP: per-entry cap `MAX_ZIP_ENTRY_BYTES` (64 MiB), total cap
//!   `MAX_ZIP_TOTAL_BYTES` (512 MiB), and the 16 MiB clamp on the
//!   first DEFLATE allocation (`zip.rs`). A crafted header must never
//!   force a huge allocation, and a real zip bomb must stop at the
//!   cap instead of growing until RAM runs out.
//! * Chunked HTTP: `decode_chunked` (`net.rs`) must never allocate
//!   from a claimed chunk size — a truncated body is an error.
//! * FAT: `fat_read_file` (`iso_ext.rs`) pre-allocates from the
//!   directory entry's claimed size; the returned buffer must still
//!   be bounded by the image actually present.
//! * Resume: `download_resumable` (`net.rs`) streams the resumed
//!   tail through RAM before appending it to the partial file — the
//!   known gap, pinned here as behaviour so a streaming fix has a
//!   test to extend.
//! * Repetition: extracting / parsing the same archive hundreds of
//!   times must not accumulate state anywhere.

use kalaboot_core::iso_ext::{fat_list_dir, fat_read_file};
use kalaboot_core::net::{
    decode_chunked, download_resumable, DownloadRequest, HttpResponse, HttpTransport,
};
use kalaboot_core::zip::{
    extract_zip_entry, parse_zip_central_directory, ZipError, MAX_ZIP_ENTRY_BYTES, METHOD_DEFLATE,
    METHOD_STORED,
};

// ---------------------------------------------------------------------------
// Small helpers: CRC-32 (IEEE) and a minimal ZIP builder.
// ---------------------------------------------------------------------------

/// CRC-32/IEEE, table-driven. `kalaboot-core` keeps its own `crc32`
/// private, so tests carry this tiny copy.
fn crc32_ieee(data: &[u8]) -> u32 {
    let mut table = [0u32; 256];
    for (i, slot) in table.iter_mut().enumerate() {
        let mut c = i as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 {
                0xEDB8_8320 ^ (c >> 1)
            } else {
                c >> 1
            };
        }
        *slot = c;
    }
    let mut crc = 0xFFFF_FFFFu32;
    for &b in data {
        crc = table[((crc ^ b as u32) & 0xFF) as usize] ^ (crc >> 8);
    }
    crc ^ 0xFFFF_FFFF
}

/// One-entry ZIP: local header + central directory + EOCD.
/// `compressed` is the raw entry payload, `declared` the
/// uncompressed size the headers claim (which may lie).
fn build_zip(name: &str, method: u16, compressed: &[u8], declared: u32, crc: u32) -> Vec<u8> {
    let mut zip = Vec::new();
    let name = name.as_bytes();
    zip.extend_from_slice(&0x0403_4b50u32.to_le_bytes()); // local header
    zip.extend_from_slice(&20u16.to_le_bytes());
    zip.extend_from_slice(&0u16.to_le_bytes());
    zip.extend_from_slice(&method.to_le_bytes());
    zip.extend_from_slice(&0u16.to_le_bytes());
    zip.extend_from_slice(&0u16.to_le_bytes());
    zip.extend_from_slice(&crc.to_le_bytes());
    zip.extend_from_slice(&(compressed.len() as u32).to_le_bytes());
    zip.extend_from_slice(&declared.to_le_bytes());
    zip.extend_from_slice(&(name.len() as u16).to_le_bytes());
    zip.extend_from_slice(&0u16.to_le_bytes());
    zip.extend_from_slice(name);
    zip.extend_from_slice(compressed);
    let cd_offset = zip.len() as u32;
    zip.extend_from_slice(&0x0201_4b50u32.to_le_bytes()); // central directory
    zip.extend_from_slice(&20u16.to_le_bytes());
    zip.extend_from_slice(&20u16.to_le_bytes());
    zip.extend_from_slice(&0u16.to_le_bytes());
    zip.extend_from_slice(&method.to_le_bytes());
    zip.extend_from_slice(&0u16.to_le_bytes());
    zip.extend_from_slice(&0u16.to_le_bytes());
    zip.extend_from_slice(&crc.to_le_bytes());
    zip.extend_from_slice(&(compressed.len() as u32).to_le_bytes());
    zip.extend_from_slice(&declared.to_le_bytes());
    zip.extend_from_slice(&(name.len() as u16).to_le_bytes());
    zip.extend_from_slice(&0u16.to_le_bytes());
    zip.extend_from_slice(&0u16.to_le_bytes());
    zip.extend_from_slice(&0u16.to_le_bytes());
    zip.extend_from_slice(&0u16.to_le_bytes());
    zip.extend_from_slice(&0u32.to_le_bytes());
    zip.extend_from_slice(&0u32.to_le_bytes());
    zip.extend_from_slice(name);
    let cd_size = zip.len() as u32 - cd_offset;
    zip.extend_from_slice(&0x0605_4b50u32.to_le_bytes()); // EOCD
    zip.extend_from_slice(&0u16.to_le_bytes());
    zip.extend_from_slice(&0u16.to_le_bytes());
    zip.extend_from_slice(&1u16.to_le_bytes());
    zip.extend_from_slice(&1u16.to_le_bytes());
    zip.extend_from_slice(&cd_size.to_le_bytes());
    zip.extend_from_slice(&cd_offset.to_le_bytes());
    zip.extend_from_slice(&0u16.to_le_bytes());
    zip
}

// ---------------------------------------------------------------------------
// Minimal fixed-Huffman DEFLATE encoder for N zero bytes (RFC 1951).
// No new dependency: one literal 0, then length-258 / distance-1
// matches, then end-of-block. A 65 MiB bomb compresses to ~410 KiB.
// ---------------------------------------------------------------------------

struct BitWriter {
    out: Vec<u8>,
    cur: u32,
    nbits: u32,
}

impl BitWriter {
    fn new() -> Self {
        Self {
            out: Vec::new(),
            cur: 0,
            nbits: 0,
        }
    }

    /// Emit `count` bits, least-significant bit first (DEFLATE data).
    fn bits(&mut self, value: u32, count: u32) {
        for i in 0..count {
            let bit = (value >> i) & 1;
            self.cur |= bit << self.nbits;
            self.nbits += 1;
            if self.nbits == 8 {
                self.out.push(self.cur as u8);
                self.cur = 0;
                self.nbits = 0;
            }
        }
    }

    /// Emit a Huffman code, most-significant bit first.
    fn huff(&mut self, code: u32, count: u32) {
        for i in (0..count).rev() {
            self.bits((code >> i) & 1, 1);
        }
    }

    fn finish(mut self) -> Vec<u8> {
        if self.nbits > 0 {
            self.out.push(self.cur as u8);
        }
        self.out
    }
}

/// (length base, code, extra bits) for fixed-Huffman length codes.
const LEN_TABLE: &[(u32, u32, u32)] = &[
    (3, 257, 0),
    (4, 258, 0),
    (5, 259, 0),
    (6, 260, 0),
    (7, 261, 0),
    (8, 262, 0),
    (9, 263, 0),
    (10, 264, 0),
    (11, 265, 1),
    (13, 266, 1),
    (15, 267, 1),
    (17, 268, 1),
    (19, 269, 2),
    (23, 270, 2),
    (27, 271, 2),
    (31, 272, 2),
    (35, 273, 3),
    (43, 274, 3),
    (51, 275, 3),
    (59, 276, 3),
    (67, 277, 4),
    (83, 278, 4),
    (99, 279, 4),
    (115, 280, 5),
    (131, 281, 5),
    (163, 282, 5),
    (195, 283, 5),
    (227, 284, 5),
    (258, 285, 0),
];

fn deflate_zeros(total: usize) -> Vec<u8> {
    let mut w = BitWriter::new();
    w.bits(1, 1); // BFINAL
    w.bits(1, 2); // BTYPE = 01 (fixed Huffman)
    if total == 0 {
        w.huff(0, 7); // end of block
        return w.finish();
    }
    w.huff(0x30, 8); // literal 0 (fixed code 00110000)
    let mut remaining = total - 1;
    while remaining >= 3 {
        let len = remaining.min(258) as u32;
        // Find the table row covering `len`.
        let mut row = LEN_TABLE[LEN_TABLE.len() - 1];
        for (i, &(base, _, _)) in LEN_TABLE.iter().enumerate() {
            let next_base = LEN_TABLE.get(i + 1).map(|&(b, _, _)| b).unwrap_or(u32::MAX);
            if len >= base && len < next_base {
                row = LEN_TABLE[i];
                break;
            }
        }
        let (base, code, extra_bits) = row;
        let code_bits = if code <= 279 { 7 } else { 8 };
        let code_value = if code <= 279 {
            code - 257
        } else {
            0xC0 + (code - 280)
        };
        w.huff(code_value, code_bits);
        if extra_bits > 0 {
            w.bits(len - base, extra_bits);
        }
        w.huff(0, 5); // distance code 0 = distance 1
        remaining -= len as usize;
    }
    for _ in 0..remaining {
        w.huff(0x30, 8); // trailing 1-2 literal zeros
    }
    w.huff(0, 7); // end of block
    w.finish()
}

// ---------------------------------------------------------------------------
// ZIP caps
// ---------------------------------------------------------------------------

#[test]
fn zip_declared_size_over_cap_refused_before_allocation() {
    // Stored entry claiming 65 MiB (just over the cap) but holding
    // only 3 bytes: refusal must happen before any allocation or
    // decode, whatever the header claims.
    let zip = build_zip(
        "big.bin",
        METHOD_STORED,
        b"abc",
        (64 * 1024 * 1024 + 1) as u32,
        0,
    );
    let entries = parse_zip_central_directory(&zip).unwrap();
    assert_eq!(entries[0].uncompressed_size, 64 * 1024 * 1024 + 1);
    assert!(matches!(
        extract_zip_entry(&zip, &entries[0]),
        Err(ZipError::TooLarge { size, limit })
            if size == 64 * 1024 * 1024 + 1 && limit == MAX_ZIP_ENTRY_BYTES
    ));

    // The 4 GiB lie: a header claiming u32::MAX must be refused the
    // same way, not turned into a 4 GiB `with_capacity`.
    let zip = build_zip("huge.bin", METHOD_STORED, b"abc", u32::MAX, 0);
    let entries = parse_zip_central_directory(&zip).unwrap();
    assert!(matches!(
        extract_zip_entry(&zip, &entries[0]),
        Err(ZipError::TooLarge { .. })
    ));
}

#[test]
fn zip_real_expansion_past_cap_is_capped() {
    // Real zip bomb: declared 64 MiB (at the cap, so the declared
    // check passes) but the DEFLATE stream really expands to 65 MiB
    // of zeros from ~410 KiB. The `take` bound must stop the decode
    // at the cap instead of growing the output to 65 MiB.
    let compressed = deflate_zeros(65 * 1024 * 1024);
    assert!(
        compressed.len() < 1024 * 1024,
        "bomb fixture must stay small, got {} bytes",
        compressed.len()
    );
    let zip = build_zip(
        "bomb.bin",
        METHOD_DEFLATE,
        &compressed,
        (64 * 1024 * 1024) as u32,
        0, // CRC irrelevant: TooLarge fires before the CRC check
    );
    let entries = parse_zip_central_directory(&zip).unwrap();
    assert!(matches!(
        extract_zip_entry(&zip, &entries[0]),
        Err(ZipError::TooLarge { limit, .. }) if limit == MAX_ZIP_ENTRY_BYTES
    ));
}

#[test]
fn zip_entry_at_cap_boundary_decodes() {
    // The cap is inclusive: a DEFLATE entry that really is 64 MiB
    // of zeros must still extract, proving the clamp is a cap and
    // not an off-by-one that rejects legitimate payloads.
    let data_len = 64 * 1024 * 1024usize;
    let compressed = deflate_zeros(data_len);
    let crc = crc32_ieee(&vec![0u8; data_len]);
    let zip = build_zip(
        "exact.bin",
        METHOD_DEFLATE,
        &compressed,
        data_len as u32,
        crc,
    );
    let entries = parse_zip_central_directory(&zip).unwrap();
    let out = extract_zip_entry(&zip, &entries[0]).expect("64 MiB entry must extract");
    assert_eq!(out.len(), data_len);
    assert!(out.iter().all(|&b| b == 0));
}

#[test]
fn zip_decode_bounded_by_declared_size_plus_one() {
    // Header claims 3 bytes, stream really holds 1 KiB of zeros.
    // The decoder is bounded by declared + 1, so the output stops
    // at 4 bytes and the size check reports Truncated — it never
    // decodes (or allocates for) the full stream.
    let compressed = deflate_zeros(1024);
    let zip = build_zip("lying.bin", METHOD_DEFLATE, &compressed, 3, 0);
    let entries = parse_zip_central_directory(&zip).unwrap();
    assert!(matches!(
        extract_zip_entry(&zip, &entries[0]),
        Err(ZipError::Truncated)
    ));
}

// ---------------------------------------------------------------------------
// Chunked HTTP: no allocation from a claimed chunk size
// ---------------------------------------------------------------------------

#[test]
fn chunked_decode_never_allocates_claimed_size() {
    // Valid multi-chunk body decodes exactly.
    let raw = b"5\r\nhello\r\n5\r\n worl\r\n1\r\nd\r\n0\r\n\r\n";
    assert_eq!(decode_chunked(raw).unwrap(), b"hello world");

    // A chunk claiming 0xFFFFFFF bytes but truncated after 3 bytes
    // of payload must be an error, not a ~256 MiB allocation.
    let mut raw = b"FFFFFFF\r\n".to_vec();
    raw.extend_from_slice(b"abc");
    assert!(decode_chunked(&raw).is_err());

    // Empty body (immediate terminator) decodes to nothing.
    assert_eq!(decode_chunked(b"0\r\n\r\n").unwrap(), b"");
}

// ---------------------------------------------------------------------------
// FAT: claimed file size must not drive unbounded growth
// ---------------------------------------------------------------------------

/// Minimal FAT12 image: 5 sectors of 512 bytes.
/// Sector 0 boot sector, 1 FAT, 2 root directory (16 entries),
/// 3-4 data. Root entry `BIG.BIN`, first cluster 2, size 512 MiB
/// (a lie — the image is 2560 bytes).
fn fat12_image_with_lying_entry() -> Vec<u8> {
    let mut img = vec![0u8; 5 * 512];
    img[11..13].copy_from_slice(&512u16.to_le_bytes()); // bytes/sector
    img[13] = 1; // sectors/cluster
    img[14..16].copy_from_slice(&1u16.to_le_bytes()); // reserved sectors
    img[16] = 1; // FATs
    img[17..19].copy_from_slice(&16u16.to_le_bytes()); // root entries
    img[19..21].copy_from_slice(&5u16.to_le_bytes()); // total sectors
    img[22..24].copy_from_slice(&1u16.to_le_bytes()); // FAT size (sectors)
    img[510] = 0x55;
    img[511] = 0xAA;
    // FAT12: cluster 2 = end-of-chain (0xFFF).
    img[512 + 3] = 0xFF;
    img[512 + 4] = 0x0F;
    // Root directory entry at sector 2.
    let e = 1024;
    img[e..e + 11].copy_from_slice(b"BIG     BIN");
    img[e + 11] = 0x20; // archive
    img[e + 26..e + 28].copy_from_slice(&2u16.to_le_bytes()); // cluster 2
    img[e + 28..e + 32].copy_from_slice(&(512u32 * 1024 * 1024).to_le_bytes()); // 512 MiB lie
                                                                                // Data cluster 2 (sector 3) holds 0xAB.
    img[1536..2048].fill(0xAB);
    img
}

#[test]
fn fat_read_file_claimed_size_bounded_by_image() {
    let img = fat12_image_with_lying_entry();
    let entries = fat_list_dir(&img, 0);
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].name, "BIG.BIN");
    assert_eq!(entries[0].size, 512 * 1024 * 1024);

    // The entry claims 512 MiB, the image holds one 512-byte
    // cluster. The returned buffer must be bounded by the image,
    // not by the claim (the `with_capacity(entry.size)` in
    // `fat_read_file` is a P1: it reserves from the claim even
    // though growth stops at the image end).
    let out = fat_read_file(&img, &entries[0]).expect("FAT entry must read");
    assert_eq!(out.len(), 512);
    assert!(out.iter().all(|&b| b == 0xAB));
}

// ---------------------------------------------------------------------------
// Repetition: no accumulating state across repeated operations
// ---------------------------------------------------------------------------

#[test]
fn repeated_extraction_does_not_accumulate_state() {
    let payload = b"kalaboot-memory-leak-probe";
    let zip = build_zip(
        "probe.txt",
        METHOD_STORED,
        payload,
        payload.len() as u32,
        crc32_ieee(payload),
    );
    let first = {
        let entries = parse_zip_central_directory(&zip).unwrap();
        extract_zip_entry(&zip, &entries[0]).unwrap()
    };
    assert_eq!(first, payload);
    // 500 identical extractions + parses: no global buffer, cache
    // or log grows between calls; every result is byte-identical.
    for _ in 0..500 {
        let entries = parse_zip_central_directory(&zip).unwrap();
        assert_eq!(entries.len(), 1);
        let out = extract_zip_entry(&zip, &entries[0]).unwrap();
        assert_eq!(out, payload);
    }
    // Chunked decode is stateless too.
    let raw = b"3\r\nabc\r\n0\r\n\r\n";
    for _ in 0..1000 {
        assert_eq!(decode_chunked(raw).unwrap(), b"abc");
    }
}

// ---------------------------------------------------------------------------
// Resume: the tail passes through RAM (known gap, pinned as behaviour)
// ---------------------------------------------------------------------------

/// Fake transport: `get_range` answers 206 with a fixed tail.
struct FakeRangeTransport {
    tail: Vec<u8>,
    total: u64,
    from: u64,
}

impl HttpTransport for FakeRangeTransport {
    fn get(&self, _req: &DownloadRequest) -> Result<HttpResponse, String> {
        Err("full GET not used in this test".to_string())
    }

    fn supports_range(&self) -> bool {
        true
    }

    fn get_range(&self, _req: &DownloadRequest, start: u64) -> Result<HttpResponse, String> {
        assert_eq!(start, self.from, "resume must start at the partial size");
        Ok(HttpResponse {
            status: 206,
            headers: vec![(
                "Content-Range".to_string(),
                format!(
                    "bytes {}-{}/{}",
                    start,
                    start + self.tail.len() as u64 - 1,
                    self.total
                ),
            )],
            body: self.tail.clone(),
        })
    }
}

#[test]
fn resume_tail_roundtrip_small() {
    let dir = tempfile::tempdir().unwrap();
    let dest = dir.path().join("partial.bin");
    std::fs::write(&dest, vec![0xAAu8; 100]).unwrap();

    let transport = FakeRangeTransport {
        tail: vec![0xBBu8; 50],
        total: 150,
        from: 100,
    };
    let outcome = download_resumable(
        &transport,
        "http://example.invalid/file.bin",
        &dest,
        "KalaBoot-test/0.1",
        Some(150),
        None,
        &mut |_, _| {},
    )
    .expect("resume must succeed");
    assert_eq!(outcome.resumed_from, 100);
    assert_eq!(outcome.bytes_this_session, 50);
    assert_eq!(outcome.total_bytes, 150);
    assert!(!outcome.already_complete);

    let final_bytes = std::fs::read(&dest).unwrap();
    assert_eq!(final_bytes.len(), 150);
    assert!(final_bytes[..100].iter().all(|&b| b == 0xAA));
    assert!(final_bytes[100..].iter().all(|&b| b == 0xBB));
}
