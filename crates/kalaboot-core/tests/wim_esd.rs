//! WIM / ESD tests (Group 4, Agent 3 — 60-agent run 2).
//!
//! Covers the FAT32 split plan, ESD detection, malformed WIM
//! headers and split-size math. Pure in-memory tests — no real
//! disks, no real WIM files, no writes.
//!
//! Audit notes pinned here:
//! * ESD detection is header-based (LZMS flag `0x80000`), not
//!   extension-based: an `.esd` file whose header is not LZMS is
//!   still handled as a plain WIM.
//! * There is NO actual WIM splitter writer in the tree (no
//!   `WimSplitFile` implementation that writes `.swm` parts);
//!   only the plan (`wim_split_plan`) and the naming
//!   (`wim_split_part_name`) exist. The split tests below pin the
//!   plan the future writer must follow.
//! * `parse_wim_file_header` (wim.rs) does NOT validate
//!   `header_size` / `chunk_size` by itself — that check lives in
//!   `WimFile::open` (`header_size < 208` rejected there).

use kalaboot_core::vhd::{
    compressed_image_kind, parse_wim_header, wim_header_is_esd, wim_split_part_name,
    wim_split_plan, CompressedImageKind, WimCompression, FAT32_MAX_FILE_SIZE, WIM_MAGIC,
};
use kalaboot_core::wim::{
    compression_from_flags, parse_reshdr, parse_wim_file_header, xpress_decompress, WimError,
    WIM_MAGIC_PIPABLE,
};

/// A minimal 208-byte WIM header. `flags` go at offset 16,
/// `chunk_size` at 20, `image_count` at 44, `boot_index` at 120
/// (MS-WIM §2.1.1 / wimlib `header.c`).
fn make_header(flags: u32, chunk_size: u32, image_count: u32, boot_index: u32) -> Vec<u8> {
    let mut buf = vec![0u8; 208];
    buf[0..8].copy_from_slice(&WIM_MAGIC.to_le_bytes());
    buf[8..12].copy_from_slice(&208u32.to_le_bytes());
    buf[12..16].copy_from_slice(&0x0001_0D00u32.to_le_bytes()); // version 1.3328
    buf[16..20].copy_from_slice(&flags.to_le_bytes());
    buf[20..24].copy_from_slice(&chunk_size.to_le_bytes());
    buf[44..48].copy_from_slice(&image_count.to_le_bytes());
    buf[120..124].copy_from_slice(&boot_index.to_le_bytes());
    buf
}

#[test]
fn split_plan_boundaries() {
    let max = FAT32_MAX_FILE_SIZE;
    assert_eq!(max, 4 * 1024 * 1024 * 1024 - 1, "FAT32 limit is 4 GiB - 1");

    // Exactly at the limit: one part, no split.
    assert_eq!(wim_split_plan(max, max), (1, vec![max]));
    // One byte over: two parts, second part holds exactly 1 byte.
    assert_eq!(wim_split_plan(max + 1, max), (2, vec![max, 1]));
    // Exactly two full parts: no tiny remainder part.
    assert_eq!(wim_split_plan(2 * max, max), (2, vec![max, max]));
    // One byte under two full parts: last part is max - 1.
    assert_eq!(wim_split_plan(2 * max - 1, max), (2, vec![max, max - 1]));
    // Zero-length file: empty plan (nothing to split).
    assert_eq!(wim_split_plan(0, max), (0, Vec::<u64>::new()));
    // Custom small part size is honoured.
    assert_eq!(wim_split_plan(10, 3), (4, vec![3, 3, 3, 1]));
    // A part-size request above the FAT32 limit is clamped, never exceeded.
    let (n, sizes) = wim_split_plan(max + 1, u64::MAX);
    assert_eq!(n, 2);
    assert!(sizes.iter().all(|&s| s <= max));
}

#[test]
fn split_size_math() {
    let max = FAT32_MAX_FILE_SIZE;
    // Realistic Windows 11 install.wim sizes.
    for total in [
        5 * 1024 * 1024 * 1024u64,
        10 * 1024 * 1024 * 1024,
        6_123_456_789,
        4 * 1024 * 1024 * 1024 + 1,
    ] {
        let (n, sizes) = wim_split_plan(total, max);
        // Part count is ceil(total / max).
        assert_eq!(n as u64, total.div_ceil(max), "total {total}");
        assert_eq!(n as usize, sizes.len());
        // Sizes sum back to the whole file, every part is non-empty
        // and within the FAT32 limit, and every part except the last
        // is exactly full.
        assert_eq!(sizes.iter().sum::<u64>(), total, "total {total}");
        assert!(sizes.iter().all(|&s| s > 0 && s <= max));
        assert!(sizes[..sizes.len() - 1].iter().all(|&s| s == max));
        // Part naming matches Rufus `WimSplitFile`:
        // install.swm, install2.swm, install3.swm, ...
        for (i, _) in sizes.iter().enumerate() {
            let name = wim_split_part_name("install", i as u32 + 1);
            if i == 0 {
                assert_eq!(name, "install.swm");
            } else {
                assert_eq!(name, format!("install{}.swm", i + 1));
            }
        }
    }
}

#[test]
fn esd_detection_is_header_based() {
    // LZMS flag (0x80000) => ESD, whatever the file is called.
    let esd = parse_wim_header(&make_header(0x0008_0000, 32768, 1, 1)).unwrap();
    assert!(wim_header_is_esd(&esd));
    assert_eq!(
        WimCompression::from_header_flags(esd.flags),
        WimCompression::Lzms
    );
    // LZMS combined with READONLY is still ESD.
    let esd_ro = parse_wim_header(&make_header(0x0008_0004, 32768, 1, 1)).unwrap();
    assert!(wim_header_is_esd(&esd_ro));

    // LZX / XPRESS / uncompressed / bare-COMPRESSION headers are WIM, not ESD.
    for flags in [0x0004_0000u32, 0x0002_0000, 0x0000_0002, 0x0] {
        let h = parse_wim_header(&make_header(flags, 32768, 1, 1)).unwrap();
        assert!(!wim_header_is_esd(&h), "flags {flags:#x} must not be ESD");
    }
    // READONLY (0x4) / SPANNED (0x8) alone record no compression at all.
    assert_eq!(WimCompression::from_header_flags(0x4), WimCompression::None);
    assert_eq!(WimCompression::from_header_flags(0x8), WimCompression::None);
    // The two compression decoders agree with each other.
    for flags in [0u32, 0x2, 0x20000, 0x40000, 0x80000, 0x80004] {
        assert_eq!(
            compression_from_flags(flags),
            WimCompression::from_header_flags(flags),
            "flags {flags:#x}"
        );
    }

    // Extension classification says `.esd`, but the header decides:
    // an `.esd` that is really an uncompressed WIM is NOT an ESD
    // by header — callers must not trust the extension alone.
    assert_eq!(
        compressed_image_kind("install.esd"),
        CompressedImageKind::Esd
    );
    let plain_as_esd = parse_wim_header(&make_header(0, 32768, 1, 1)).unwrap();
    assert!(!wim_header_is_esd(&plain_as_esd));
}

#[test]
fn malformed_header_rejected() {
    // Bad magic: neither parser accepts it.
    let mut bad = make_header(0, 32768, 1, 1);
    bad[0] = b'X';
    assert!(parse_wim_file_header(&bad).is_none());
    assert!(parse_wim_header(&bad).is_none());
    // All-zero buffer: not a WIM.
    assert!(parse_wim_file_header(&[0u8; 208]).is_none());
    assert!(parse_wim_header(&[0u8; 208]).is_none());
    // Short buffer (< 208 bytes): not a WIM.
    assert!(parse_wim_file_header(&[0u8; 100]).is_none());
    assert!(parse_wim_header(&[0u8; 100]).is_none());
    assert!(parse_wim_file_header(&[]).is_none());
    // Pipable WIM magic (WLPWM): accepted by wim.rs (the header
    // lives at the end of the file; `WimFile::open` re-reads it
    // from the tail), but NOT by the vhd.rs parser — callers
    // must use the wim.rs parser for pipable WIMs.
    let mut pipable = make_header(0, 32768, 1, 1);
    pipable[0..8].copy_from_slice(&WIM_MAGIC_PIPABLE.to_le_bytes());
    assert!(parse_wim_file_header(&pipable).is_some());
    assert!(parse_wim_header(&pipable).is_none());
    // Truncated resource header (< 24 bytes) parses to nothing.
    assert!(parse_reshdr(&[0u8; 23]).is_none());
    assert!(parse_reshdr(&[]).is_none());
    // A resource header with the solid-resource magic size is
    // recognised as such.
    let mut reshdr = [0u8; 24];
    reshdr[16..24].copy_from_slice(&0x1_0000_0000u64.to_le_bytes());
    assert!(parse_reshdr(&reshdr).unwrap().is_solid_resource());
    // Malformed compressed data is an error, not a panic or
    // silent garbage: XPRESS chunk shorter than its 256-byte
    // Huffman table.
    let mut out = vec![0u8; 16];
    assert_eq!(
        xpress_decompress(&[0u8; 10], &mut out),
        Err(WimError::BadCompressedData(
            "XPRESS chunk shorter than Huffman table".to_string()
        ))
    );
}

#[test]
fn wim_header_fields_parse() {
    // Full-field check against the wim.rs parser (MS-WIM layout).
    let buf = make_header(0x0004_0000, 32768, 3, 1);
    let h = parse_wim_file_header(&buf).unwrap();
    assert_eq!(h.header_size, 208);
    assert_eq!(h.version_pair(), (1, 0x0D00));
    assert_eq!(h.compression(), WimCompression::Lzx);
    assert_eq!(h.image_count, 3);
    assert_eq!(h.boot_index, 1);
    assert!(!h.is_spanned());
    assert!(!h.is_readonly());
    // Spanned + readonly flags round-trip.
    let spanned = parse_wim_file_header(&make_header(0x0000_000C, 32768, 2, 2)).unwrap();
    assert!(spanned.is_spanned());
    assert!(spanned.is_readonly());
    // NOTE (audit gap): `parse_wim_file_header` alone does NOT
    // reject `header_size < 208` — only `WimFile::open` does.
    // Pinning current behaviour so a future tightening is visible.
    let mut small = make_header(0, 32768, 1, 1);
    small[8..12].copy_from_slice(&100u32.to_le_bytes());
    assert!(parse_wim_file_header(&small).is_some());
}

#[test]
fn vhd_header_image_count_matches_wim_parser() {
    // KNOWN BUG (audit finding, 2026-12-24 — not fixed here, this
    // file is tests-only): `vhd::parse_wim_header` reads
    // `image_count` from offset 104 and `boot_index` from offset
    // 108, but MS-WIM puts them at offsets 44 and 120
    // (`wim::parse_wim_file_header` reads the correct offsets).
    // Offsets 104..112 sit inside the boot-metadata resource
    // header, so a real install.wim gets wrong image_count /
    // boot_index from the vhd parser. This test fails until the
    // vhd parser is fixed to read offsets 44 and 120.
    let buf = make_header(0x0008_0000, 32768, 3, 1);
    let wim_h = parse_wim_file_header(&buf).unwrap();
    let vhd_h = parse_wim_header(&buf).unwrap();
    assert_eq!(wim_h.image_count, 3);
    assert_eq!(wim_h.boot_index, 1);
    assert_eq!(
        vhd_h.image_count, wim_h.image_count,
        "vhd parser image_count (offset 104) != wim parser (offset 44)"
    );
    assert_eq!(
        vhd_h.boot_index, wim_h.boot_index,
        "vhd parser boot_index (offset 108) != wim parser (offset 120)"
    );
}
