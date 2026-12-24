//! Regression tests (60-agent run 2, Group 2, Agent 7).
//!
//! Each test pins a previously-fixed bug so it can never silently
//! come back. If one of these fails, a fix regressed — do not
//! "fix" the test; fix the code and re-check the original bug.
//!
//! Pinned bugs:
//! 1. cregex `{n}` repeat cap — Rufus caps nothing; `a{100000000}`
//!    made the C compiler try to allocate ~160 GiB and abort
//!    (SIGABRT). KalaBoot caps one interval at `MAX_REPEAT` (1000).
//! 2. cregex nested-repeat program cap — `(a{1000}){1000}` is 10^6
//!    instructions; capped at `MAX_PROGRAM_INSTRUCTIONS` (100_000).
//! 3. Overlapping GPT partitions — two entries claiming the same LBAs
//!    would corrupt each other's filesystem; the writer must refuse
//!    before writing anything. (Note: `tests/partition.rs` also has a
//!    stale comment claiming the writer does NOT check overlap —
//!    that comment is wrong; the check exists in
//!    `format/mod.rs::write_gpt_partitions` and this test pins it.)
//! 4. Malformed DBX list — a corrupt `dbx_*.bin` must never panic
//!    and must never un-revoke a hash seen in an earlier list.
//! 5. ZIP bomb — a DEFLATE stream expanding past 64 MiB must stop at
//!    the cap instead of growing until RAM runs out; a lying header
//!    (4 GiB claimed, a few KiB stored) must be refused before any
//!    allocation.
//! 6. ZIP lying header / bad CRC — size mismatch is `Truncated`,
//!    CRC mismatch is `BadCrc`, never silent acceptance.
//!
//! Dialogs null-pointer (kalaboot-windows `dialogs.rs`:
//! `dialog_data_mut` / `run_modal` returning `None` on a null
//! `USERDATA` pointer instead of `Box::from_raw(null)` UB) is NOT
//! pinned here: those helpers are private and Win32-only, so no
//! Linux test can reach them. It is pinned by code inspection in
//! `docs/60-agents-run-2/group-2/regression.md` with the exact
//! Windows-only verification steps.
//!
//! Temp files / in-memory buffers only — no real disks, no network.

use kalaboot_core::cregex::{compile, MAX_PROGRAM_INSTRUCTIONS, MAX_REPEAT};
use kalaboot_core::format::{write_gpt_partitions, GptPartitionKind};
use kalaboot_core::secureboot::{
    dbx_timestamp, is_revoked_by_dbx, parse_dbx, EFI_CERT_SHA256_GUID,
};
use kalaboot_core::zip::{
    crc32, extract_zip_entry, parse_zip_central_directory, ZipEntry, ZipError, MAX_ZIP_ENTRY_BYTES,
    METHOD_DEFLATE, METHOD_STORED,
};
use std::fs::File;
use std::io::Read;

// ---------------------------------------------------------------------------
// 1 + 2. cregex repeat caps
// ---------------------------------------------------------------------------

#[test]
fn regression_cregex_repeat_cap_rejects_huge_interval() {
    // The original Rufus bug: no cap, `a{100000000}` tried to allocate
    // ~160 GiB and the process aborted (SIGABRT).
    assert_eq!(MAX_REPEAT, 1000);
    assert!(compile("a{1001}").is_none(), "a{{1001}} must be rejected");
    assert!(
        compile("a{0,1001}").is_none(),
        "a{{0,1001}} must be rejected"
    );
    assert!(
        compile("a{100000000}").is_none(),
        "huge repeat must be rejected"
    );
    assert!(
        compile("a{1001,}").is_none(),
        "open-ended over-cap must be rejected"
    );
}

#[test]
fn regression_cregex_repeat_cap_boundary_is_usable() {
    // The cap is 1000, not 999: exactly 1000 repeats still compiles
    // and matches (Rufus itself never needs more than this).
    let prog = compile("a{1000}").expect("a{1000} must compile");
    assert!(prog.is_match(&"a".repeat(1000)));
    assert!(!prog.is_match(&"a".repeat(999)));
    let prog = compile("a{0,1000}").expect("a{0,1000} must compile");
    assert!(prog.is_match(""));
    assert!(prog.is_match(&"a".repeat(1000)));
}

#[test]
fn regression_cregex_nested_repeat_program_cap() {
    // Per-interval cap alone cannot stop `(a{1000}){1000}` = 10^6
    // instructions; the whole-program cap must reject it.
    const { assert!(MAX_PROGRAM_INSTRUCTIONS == 100_000) };
    assert!(
        compile("(a{1000}){1000}").is_none(),
        "nested repeats over the program cap must be rejected"
    );
    assert!(
        compile("(a{500}){500}").is_none(),
        "(a{{500}}){{500}} is 250,000 instructions, over the 100,000 cap"
    );
}

#[test]
fn regression_cregex_nested_repeat_small_nesting_still_works() {
    // Small nesting well under the cap keeps working.
    let prog = compile("(ab){10}").expect("(ab){10} must compile");
    assert!(prog.is_match("abababababababababab"));
    assert!(!prog.is_match("abab"));
    // (a{100}){100} is 10,000 instructions — under the cap, compiles.
    assert!(compile("(a{100}){100}").is_some());
}

// ---------------------------------------------------------------------------
// 3. Overlapping GPT partitions
// ---------------------------------------------------------------------------

fn make_img(dir: &std::path::Path, name: &str, bytes: u64) -> std::path::PathBuf {
    let path = dir.join(name);
    let f = File::create(&path).unwrap();
    f.set_len(bytes).unwrap();
    path
}

fn first_sector_is_zero(path: &std::path::Path) -> bool {
    let mut f = File::open(path).unwrap();
    let mut buf = [0u8; 512];
    f.read_exact(&mut buf).unwrap();
    buf.iter().all(|&b| b == 0)
}

#[test]
fn regression_gpt_overlapping_partitions_refused_and_image_untouched() {
    let dir = tempfile::tempdir().unwrap();
    let path = make_img(dir.path(), "gpt.img", 64 * 1024 * 1024);
    let total = 64 * 1024 * 1024 / 512;
    let last_usable = total - 1 - 32;

    // Partial overlap.
    let err = write_gpt_partitions(
        &path,
        &[
            (GptPartitionKind::EfiSystem, 34, 1000, "ESP"),
            (GptPartitionKind::BasicData, 500, 2000, "DATA"),
        ],
    )
    .unwrap_err();
    assert!(
        err.to_string().contains("overlap"),
        "error must say overlap: {err}"
    );

    // Full containment.
    let err = write_gpt_partitions(
        &path,
        &[
            (GptPartitionKind::EfiSystem, 34, last_usable, "ESP"),
            (GptPartitionKind::BasicData, 100, 200, "DATA"),
        ],
    )
    .unwrap_err();
    assert!(
        err.to_string().contains("overlap"),
        "error must say overlap: {err}"
    );

    // A single shared LBA is still an overlap (ranges are inclusive).
    let err = write_gpt_partitions(
        &path,
        &[
            (GptPartitionKind::EfiSystem, 34, 1000, "ESP"),
            (GptPartitionKind::BasicData, 1000, 2000, "DATA"),
        ],
    )
    .unwrap_err();
    assert!(
        err.to_string().contains("overlap"),
        "error must say overlap: {err}"
    );

    // Overlap listed in reverse order must be caught too.
    let err = write_gpt_partitions(
        &path,
        &[
            (GptPartitionKind::BasicData, 500, 2000, "DATA"),
            (GptPartitionKind::EfiSystem, 34, 1000, "ESP"),
        ],
    )
    .unwrap_err();
    assert!(
        err.to_string().contains("overlap"),
        "error must say overlap: {err}"
    );

    // Nothing was written by any refused attempt: the image is still
    // all zeroes (the overlap check runs before any write).
    assert!(
        first_sector_is_zero(&path),
        "refused GPT writes must leave the image untouched"
    );

    // Positive control: adjacent (touching, not overlapping) still works.
    write_gpt_partitions(
        &path,
        &[
            (GptPartitionKind::EfiSystem, 34, 1000, "ESP"),
            (GptPartitionKind::BasicData, 1001, last_usable, "DATA"),
        ],
    )
    .unwrap();
    assert!(!first_sector_is_zero(&path), "accepted write must write");
}

// ---------------------------------------------------------------------------
// 4. Malformed DBX
// ---------------------------------------------------------------------------

/// Build a minimal `dbx_*.bin` blob: 16-byte EFI_TIME, 4-byte auth
/// length (8), 4 filler bytes, then one SHA-256 signature list per
/// hash, optionally followed by a trailing garbage list whose
/// declared size runs past the end of the blob.
fn build_dbx(hashes: &[[u8; 32]], trailing_garbage: bool) -> Vec<u8> {
    let mut blob = Vec::new();
    // EFI_TIME: year 2024, month 1, day 1, rest zero.
    blob.extend_from_slice(&2024u16.to_le_bytes());
    blob.push(1);
    blob.push(1);
    blob.extend_from_slice(&[0u8; 12]);
    // AuthInfo length: 8 -> first signature list starts at offset 24.
    blob.extend_from_slice(&8u32.to_le_bytes());
    blob.extend_from_slice(&[0u8; 4]);
    // One SHA-256 list holding all hashes.
    let sig_size = 48u32; // 16-byte owner GUID + 32-byte hash.
    let list_size = 28 + sig_size * hashes.len() as u32;
    blob.extend_from_slice(&EFI_CERT_SHA256_GUID);
    blob.extend_from_slice(&list_size.to_le_bytes());
    blob.extend_from_slice(&0u32.to_le_bytes()); // header_size
    blob.extend_from_slice(&sig_size.to_le_bytes());
    for hash in hashes {
        blob.extend_from_slice(&[0u8; 16]); // owner GUID
        blob.extend_from_slice(hash);
    }
    if trailing_garbage {
        // A second list header claiming far more bytes than remain.
        blob.extend_from_slice(&EFI_CERT_SHA256_GUID);
        blob.extend_from_slice(&0xFFFF_FFF0u32.to_le_bytes());
        blob.extend_from_slice(&0u32.to_le_bytes());
        blob.extend_from_slice(&48u32.to_le_bytes());
    }
    blob
}

#[test]
fn regression_dbx_malformed_blobs_never_panic_and_never_revoke() {
    let hash = [0xABu8; 32];
    // Empty, truncated, and garbage blobs: parse fails cleanly.
    for blob in [
        Vec::new(),
        vec![0u8; 10],
        vec![0u8; 24],
        vec![0xFFu8; 100],
        // auth_len lying far past the end of the blob.
        {
            let mut b = vec![0u8; 24];
            b[16..20].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
            b
        },
    ] {
        assert!(
            parse_dbx(&blob).is_none(),
            "malformed DBX must parse to None"
        );
        assert!(
            !is_revoked_by_dbx(&hash, &blob),
            "malformed DBX must never report revoked"
        );
        assert!(dbx_timestamp(&blob).is_none() || blob.len() >= 16);
    }
    assert!(dbx_timestamp(&[]).is_none());
    assert!(dbx_timestamp(&[0u8; 10]).is_none());
}

#[test]
fn regression_dbx_valid_list_revokes_and_unknown_hash_does_not() {
    let revoked = [0x11u8; 32];
    let other = [0x22u8; 32];
    let blob = build_dbx(&[revoked], false);
    let info = parse_dbx(&blob).expect("valid DBX must parse");
    assert_eq!(info.hashes, vec![revoked]);
    assert!(is_revoked_by_dbx(&revoked, &blob));
    assert!(!is_revoked_by_dbx(&other, &blob));
    assert!(dbx_timestamp(&blob).is_some(), "valid EFI_TIME must parse");
}

#[test]
fn regression_dbx_trailing_garbage_keeps_earlier_hashes_revoked() {
    // Fail closed for revocation: a trailing garbage list must not
    // un-revoke hashes seen in an earlier, valid list.
    let revoked = [0x33u8; 32];
    let blob = build_dbx(&[revoked], true);
    let info = parse_dbx(&blob).expect("DBX with valid first list must parse");
    assert_eq!(info.hashes, vec![revoked]);
    assert!(is_revoked_by_dbx(&revoked, &blob));
}

// ---------------------------------------------------------------------------
// 5 + 6. ZIP bomb / lying header / bad CRC
// ---------------------------------------------------------------------------

/// Minimal ZIP local-file header + payload for one entry, so the
/// entry can be fed to `extract_zip_entry` directly.
fn zip_with_local_entry(method: u16, name: &[u8], payload: &[u8]) -> Vec<u8> {
    let mut z = Vec::new();
    z.extend_from_slice(&0x0403_4b50u32.to_le_bytes()); // PK\x03\x04
    z.extend_from_slice(&20u16.to_le_bytes()); // version needed
    z.extend_from_slice(&0u16.to_le_bytes()); // flags
    z.extend_from_slice(&method.to_le_bytes());
    z.extend_from_slice(&0u16.to_le_bytes()); // mod time
    z.extend_from_slice(&0u16.to_le_bytes()); // mod date
    z.extend_from_slice(&0u32.to_le_bytes()); // crc (unused here)
    z.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    z.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    z.extend_from_slice(&(name.len() as u16).to_le_bytes());
    z.extend_from_slice(&0u16.to_le_bytes()); // extra len
    z.extend_from_slice(name);
    z.extend_from_slice(payload);
    z
}

/// Bit writer for hand-built DEFLATE streams: bits are packed
/// LSB-first into bytes, Huffman codes are written MSB-first
/// (RFC 1951).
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

    /// Write the low `n` bits of `value`, LSB-first (block header fields).
    fn bits(&mut self, value: u32, n: u32) {
        for i in 0..n {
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

    /// Write a Huffman code of `n` bits, MSB-first.
    fn code(&mut self, code: u32, n: u32) {
        for i in (0..n).rev() {
            let bit = (code >> i) & 1;
            self.cur |= bit << self.nbits;
            self.nbits += 1;
            if self.nbits == 8 {
                self.out.push(self.cur as u8);
                self.cur = 0;
                self.nbits = 0;
            }
        }
    }

    fn finish(mut self) -> Vec<u8> {
        if self.nbits > 0 {
            self.out.push(self.cur as u8);
        }
        self.out
    }
}

/// A fixed-Huffman DEFLATE stream expanding to `n_zero_runs * 258 + 1`
/// zero bytes: one literal `0`, then `n_zero_runs` length-258 /
/// distance-1 matches, then end-of-block.
fn deflate_zeros(n_zero_runs: usize) -> Vec<u8> {
    let mut w = BitWriter::new();
    w.bits(1, 1); // BFINAL
    w.bits(0b01, 2); // BTYPE = 01 fixed Huffman
    w.code(0b0011_0000, 8); // literal 0 (fixed code 00110000)
    for _ in 0..n_zero_runs {
        // Length 258 is code 285, which in the fixed Huffman table
        // is an 8-bit code: 0xC0 + (285 - 280) = 0xC5 (RFC 1951
        // §3.2.6: codes 280-287 are 8 bits, not 7).
        w.code(0b1100_0101, 8); // length 258 (code 285)
        w.code(0b00000, 5); // distance 1
    }
    w.code(0b000_0000, 7); // end of block (256)
    w.finish()
}

/// Full in-memory ZIP (local header + central directory + EOCD) for
/// one DEFLATE entry, so `parse_zip_central_directory` is exercised
/// too. CRC is deliberately 0: the bomb path returns `TooLarge`
/// before the CRC check, which is part of what is pinned.
fn zip_with_deflate_entry(name: &str, deflate: &[u8], declared_uncomp: u32) -> Vec<u8> {
    let mut z = Vec::new();
    // Local header.
    z.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
    z.extend_from_slice(&20u16.to_le_bytes());
    z.extend_from_slice(&0u16.to_le_bytes());
    z.extend_from_slice(&METHOD_DEFLATE.to_le_bytes());
    z.extend_from_slice(&0u16.to_le_bytes());
    z.extend_from_slice(&0u16.to_le_bytes());
    z.extend_from_slice(&0u32.to_le_bytes()); // crc
    z.extend_from_slice(&(deflate.len() as u32).to_le_bytes());
    z.extend_from_slice(&declared_uncomp.to_le_bytes());
    z.extend_from_slice(&(name.len() as u16).to_le_bytes());
    z.extend_from_slice(&0u16.to_le_bytes());
    z.extend_from_slice(name.as_bytes());
    z.extend_from_slice(deflate);
    // Central directory.
    let cd_offset = z.len() as u32;
    z.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
    z.extend_from_slice(&20u16.to_le_bytes()); // version made by
    z.extend_from_slice(&20u16.to_le_bytes()); // version needed
    z.extend_from_slice(&0u16.to_le_bytes()); // flags
    z.extend_from_slice(&METHOD_DEFLATE.to_le_bytes());
    z.extend_from_slice(&0u16.to_le_bytes());
    z.extend_from_slice(&0u16.to_le_bytes());
    z.extend_from_slice(&0u32.to_le_bytes()); // crc
    z.extend_from_slice(&(deflate.len() as u32).to_le_bytes());
    z.extend_from_slice(&declared_uncomp.to_le_bytes());
    z.extend_from_slice(&(name.len() as u16).to_le_bytes());
    z.extend_from_slice(&0u16.to_le_bytes()); // extra
    z.extend_from_slice(&0u16.to_le_bytes()); // comment
    z.extend_from_slice(&0u16.to_le_bytes()); // disk
    z.extend_from_slice(&0u16.to_le_bytes()); // internal attrs
    z.extend_from_slice(&0u32.to_le_bytes()); // external attrs
    z.extend_from_slice(&0u32.to_le_bytes()); // local header offset
    z.extend_from_slice(name.as_bytes());
    let cd_size = z.len() as u32 - cd_offset;
    // EOCD.
    z.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
    z.extend_from_slice(&0u16.to_le_bytes());
    z.extend_from_slice(&0u16.to_le_bytes());
    z.extend_from_slice(&1u16.to_le_bytes());
    z.extend_from_slice(&1u16.to_le_bytes());
    z.extend_from_slice(&cd_size.to_le_bytes());
    z.extend_from_slice(&cd_offset.to_le_bytes());
    z.extend_from_slice(&0u16.to_le_bytes());
    z
}

#[test]
fn regression_zip_deflate_bit_writer_sanity() {
    // Sanity check for the hand-built DEFLATE stream used by the bomb
    // test: one match expands to exactly 259 zero bytes. If this
    // fails, the bomb test below is meaningless — fix the writer.
    let stream = deflate_zeros(1);
    let declared = 259u32;
    let data = zip_with_deflate_entry("z.bin", &stream, declared);
    let entries = parse_zip_central_directory(&data).expect("zip must parse");
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].uncompressed_size, 259);
    // CRC of 259 zero bytes is what extract will verify.
    let mut entries = entries;
    entries[0].crc32 = crc32(&vec![0u8; 259]);
    let out = extract_zip_entry(&data, &entries[0]).expect("small deflate must extract");
    assert_eq!(out, vec![0u8; 259]);
}

#[test]
fn regression_zip_bomb_deflate_stream_capped() {
    // Real zip bomb: ~390 KiB of DEFLATE expands to 64 MiB + 1 zero
    // bytes. The decoder must stop at the cap and return TooLarge —
    // never allocate/grow past 64 MiB + 1.
    assert_eq!(MAX_ZIP_ENTRY_BYTES, 64 * 1024 * 1024);
    let runs = (MAX_ZIP_ENTRY_BYTES as usize) / 258 + 1;
    let stream = deflate_zeros(runs);
    assert!(stream.len() < 1024 * 1024, "bomb fixture must stay small");
    // Declared size is exactly at the cap, so the early header check
    // passes and the decode-path cap is what must catch it.
    let data = zip_with_deflate_entry("bomb.bin", &stream, MAX_ZIP_ENTRY_BYTES as u32);
    let entries = parse_zip_central_directory(&data).expect("zip must parse");
    assert_eq!(entries.len(), 1);
    match extract_zip_entry(&data, &entries[0]) {
        Err(ZipError::TooLarge { size, limit }) => {
            assert_eq!(limit, MAX_ZIP_ENTRY_BYTES);
            assert!(size > MAX_ZIP_ENTRY_BYTES, "size must exceed the cap");
        }
        other => panic!("zip bomb must be TooLarge, got {other:?}"),
    }
}

#[test]
fn regression_zip_bomb_lying_header_refused_before_decode() {
    // "4 GiB claimed, a few KiB stored": the declared size alone must
    // refuse the entry before any allocation or decode.
    let payload = b"tiny";
    let data = zip_with_local_entry(METHOD_STORED, b"a.txt", payload);
    let entry = ZipEntry {
        name: "a.txt".to_string(),
        method: METHOD_STORED,
        crc32: crc32(payload),
        compressed_size: payload.len() as u64,
        uncompressed_size: 4 * 1024 * 1024 * 1024, // 4 GiB lie
        local_header_offset: 0,
        is_directory: false,
    };
    match extract_zip_entry(&data, &entry) {
        Err(ZipError::TooLarge { size, limit }) => {
            assert_eq!(size, 4 * 1024 * 1024 * 1024);
            assert_eq!(limit, MAX_ZIP_ENTRY_BYTES);
        }
        other => panic!("lying header must be TooLarge, got {other:?}"),
    }
}

#[test]
fn regression_zip_lying_size_mismatch_is_truncated_not_accepted() {
    // Stored entry claims 100 bytes but only 4 are present: the size
    // check must reject it, never silently return short data.
    let payload = b"data";
    let data = zip_with_local_entry(METHOD_STORED, b"b.txt", payload);
    let entry = ZipEntry {
        name: "b.txt".to_string(),
        method: METHOD_STORED,
        crc32: crc32(payload),
        compressed_size: payload.len() as u64,
        uncompressed_size: 100,
        local_header_offset: 0,
        is_directory: false,
    };
    assert_eq!(
        extract_zip_entry(&data, &entry),
        Err(ZipError::Truncated),
        "size mismatch must be Truncated"
    );
}

#[test]
fn regression_zip_bad_crc_is_rejected() {
    // Right size, wrong CRC: must be BadCrc, never accepted.
    let payload = b"data";
    let data = zip_with_local_entry(METHOD_STORED, b"c.txt", payload);
    let entry = ZipEntry {
        name: "c.txt".to_string(),
        method: METHOD_STORED,
        crc32: crc32(payload) ^ 0xFFFF_FFFF,
        compressed_size: payload.len() as u64,
        uncompressed_size: payload.len() as u64,
        local_header_offset: 0,
        is_directory: false,
    };
    match extract_zip_entry(&data, &entry) {
        Err(ZipError::BadCrc { expected, actual }) => {
            assert_eq!(expected, crc32(payload) ^ 0xFFFF_FFFF);
            assert_eq!(actual, crc32(payload));
        }
        other => panic!("bad CRC must be BadCrc, got {other:?}"),
    }
    // And the honest entry extracts fine (positive control).
    let entry = ZipEntry {
        crc32: crc32(payload),
        ..entry
    };
    assert_eq!(extract_zip_entry(&data, &entry).unwrap(), payload);
}
