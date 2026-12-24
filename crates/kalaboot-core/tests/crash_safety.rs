//! Crash / panic-safety tests (Group 1, Agent 1).
//!
//! Feeds truncated, empty and garbage inputs to every pure parser in
//! kalaboot-core and asserts they return `Err`/`None` — never panic.
//! Temp files only; no real disks are ever touched.

use kalaboot_core::cregex::{compile, parse_pattern, regex_is_match};
use kalaboot_core::drive_ext::{
    analyze_mbr, analyze_pbr, fs_name_from_boot_sector, parse_gpt_entries,
};
use kalaboot_core::feature_flags::{find_flag, FlagSet};
use kalaboot_core::format::{fat32_geometry, format_fat32, write_gpt, write_mbr, GptPartitionKind};
use kalaboot_core::iso::analyse_iso;
use kalaboot_core::locfile::{
    parse_int_base0, parse_loc_file, parse_loc_line, parse_uint_base0, validate_loc_bytes,
};
use kalaboot_core::process::parse_system_handle_info_ex;
use kalaboot_core::secureboot::{
    efi_image_parse, is_bootloader_revoked, parse_dbx, RevocationInputs,
};
use kalaboot_core::smart::{
    failing_attributes, parse_smart_attributes, parse_smart_thresholds, smart_attribute_name,
};
use kalaboot_core::syslinux::get_syslinux_version;
use kalaboot_core::vhd::{
    parse_vhd_dynamic_header, parse_vhd_footer, parse_vhdx_header, parse_wim_header,
    vhd_footer_checksum_valid, vhd_geometry, WIM_MAGIC,
};
use kalaboot_core::zip::{
    build_stored_zip, extract_zip_entry, parse_zip_central_directory, read_zip_entry_raw, ZipEntry,
};
use std::fs::File;

fn tmp_file(dir: &std::path::Path, name: &str, bytes: u64) -> std::path::PathBuf {
    let path = dir.join(name);
    let f = File::create(&path).unwrap();
    f.set_len(bytes).unwrap();
    path
}

#[test]
fn truncated_and_empty_inputs_never_panic() {
    // SMART parsers take fixed 512-byte buffers by type, so they cannot
    // be fed short slices; the variable-length parsers below are the
    // panic surface. Empty / 1-byte / all-0xFF inputs must not panic.
    for len in [0usize, 1, 2, 11, 63, 64, 255, 256, 511, 512] {
        let buf = vec![0xFFu8; len];
        let _ = get_syslinux_version(&buf);
        let _ = parse_dbx(&buf);
        let _ = efi_image_parse(&buf);
        let _ = analyze_mbr(&buf);
        let _ = analyze_pbr(&buf);
        let _ = fs_name_from_boot_sector(&buf);
        let _ = parse_gpt_entries(&buf, 128, 1);
        let _ = parse_gpt_entries(&buf, 0, 128);
        let _ = parse_gpt_entries(&buf, 128, 0);
    }
    let zero = vec![0u8; 512];
    let _ = get_syslinux_version(&zero);
    let _ = parse_dbx(&zero);
    let _ = efi_image_parse(&zero);
    // Revocation check on garbage PE must return (NotRevoked-ish, false),
    // never panic.
    let (rev, revoked) = is_bootloader_revoked(
        &zero,
        &RevocationInputs {
            dbx: None,
            ssp_hashes: &[],
            sbat_entries: &[],
            revoked_certs: &[],
        },
    );
    let _ = rev;
    assert!(!revoked);
}

#[test]
fn smart_attribute_tables_with_no_failing_entries() {
    let mut data = [0u8; 512];
    // Attribute 5 (Reallocated Sector Count), current 100, worst 100,
    // threshold 36 -> not failing.
    data[2] = 5; // id at entry offset +0 (entry starts at byte 2)
    data[5] = 100; // current value at entry offset +3
    data[6] = 100; // worst value at entry offset +4
    let attrs = parse_smart_attributes(&data);
    assert_eq!(attrs.len(), 1);
    assert_eq!(attrs[0].id, 5);
    assert_eq!(attrs[0].raw_value(), 0);
    let mut thr = [0u8; 512];
    thr[2] = 5;
    thr[5] = 36; // threshold byte is at entry offset +3 (entry starts at 2)
    let thresholds = parse_smart_thresholds(&thr);
    assert_eq!(thresholds, vec![(5, 36)]);
    assert!(failing_attributes(&attrs, &thresholds).is_empty());

    // Same attribute with current (10) below threshold (36) -> failing.
    data[5] = 10;
    let attrs = parse_smart_attributes(&data);
    assert_eq!(failing_attributes(&attrs, &thresholds).len(), 1);
}

#[test]
fn format_writers_refuse_undersized_images_with_errors() {
    let dir = tempfile::tempdir().unwrap();
    // MBR needs > 1 MiB; GPT needs >= 67 sectors; FAT32 needs >= 64 MiB.
    let tiny = tmp_file(dir.path(), "tiny.img", 512);
    assert!(write_mbr(&tiny, 0x0C, true).is_err());
    assert!(write_gpt(&tiny, GptPartitionKind::BasicData).is_err());
    assert!(format_fat32(&tiny, "X").is_err());
    assert!(fat32_geometry(0).is_err());
    assert!(fat32_geometry(63 * 1024 * 1024).is_err());
    // 64 MiB is the boundary: geometry must succeed there.
    assert!(fat32_geometry(64 * 1024 * 1024).is_ok());
    // Non-ISO file must be an error, not a panic.
    let junk = tmp_file(dir.path(), "junk.bin", 128 * 1024);
    std::fs::write(&junk, vec![0xA5u8; 128 * 1024]).unwrap();
    assert!(analyse_iso(&junk).is_err());
    assert!(analyse_iso(dir.path().join("does-not-exist.iso").as_path()).is_err());
}

#[test]
fn mbr_analysis_rejects_short_and_unsigned_sectors() {
    assert!(analyze_mbr(&[]).is_err());
    assert!(analyze_mbr(&[0u8; 100]).is_err());
    let mut sector = [0u8; 512];
    // No 0x55AA signature -> Ok with has_signature == false (the
    // caller checks the flag); short buffers are the error case.
    let unsigned = analyze_mbr(&sector).unwrap();
    assert!(!unsigned.has_signature);
    assert!(!unsigned.is_protective_gpt);
    sector[510] = 0x55;
    sector[511] = 0xAA;
    assert!(analyze_mbr(&sector).unwrap().has_signature);
    // fs detection on a short buffer returns None, never panics.
    assert_eq!(fs_name_from_boot_sector(&[]), None);
    assert_eq!(fs_name_from_boot_sector(&[0u8; 10]), None);
}

#[test]
fn cregex_adversarial_patterns_never_panic() {
    // 100-agent run, Agent 1: the old P1 claim was `cregex.rs`
    // `self.next().unwrap()` (lines 204/218/290/344/349). Every one of
    // those sites is reached only after a `peek() == Some(..)` guard,
    // so the unwrap cannot fire — this fuzz-style test pins that
    // behaviour: truncated / malformed patterns must return
    // Some/None, never panic, on every text.
    let patterns = [
        "", "(", ")", "[", "[a-", "[z-a]", "\\", "a**", "a+?", "a{2,1}", "a{,5}", "a{5,}",
        "a{1000}", "(?P<", "(?", "a|", "|a", "^$", ".*.*.*", "a{", "{2}", "*", "a\\", "[\\]", "()",
        "(a", "a)", "\\x", "\\p", "a{0}", "a{1,0}",
    ];
    // NOTE — deliberate exclusion, new finding (see 01-crash-analytics.md):
    // `compile("a{999999999999}")` does NOT return None — it tries to
    // allocate ~160 GiB for the expanded repetition and the process
    // aborts (SIGABRT, "memory allocation of 171798692160 bytes
    // failed"). That is a real crash-safety bug in `cregex.rs`
    // (repeat expansion without a cap), but fixing it means editing
    // `cregex.rs`, which is outside this run's allowed files — so it
    // is documented here, not fixed here, and the killer pattern is
    // kept OUT of this test so the rest of the suite can run.
    let texts = ["", "a", "aaa", "xyz", "aaaaaaaaaa", "aabbaa"];
    for pat in patterns {
        for text in texts {
            // parse + compile + match: all three layers, no panic.
            let _ = parse_pattern(pat);
            let _ = compile(pat);
            let _ = regex_is_match(pat, text);
        }
    }
    // Sanity: a normal pattern still matches after the fuzz corpus.
    assert_eq!(regex_is_match("a+", "aaa"), Some(true));
    assert_eq!(regex_is_match("a+", "bbb"), Some(false));
}

#[test]
fn parse_gpt_entries_short_buffers_are_guarded() {
    // 100-agent run, Agent 1: the old P1 claim was `drive_ext.rs`
    // `e[32..40].try_into().unwrap()` on caller-controlled slices.
    // The unwrap sits behind two guards (`entry_size < 128` returns
    // early; `off + 128 > data.len()` breaks), so a short entry can
    // never reach it — pinned here.
    assert!(parse_gpt_entries(&[0xFFu8; 127], 128, 1).is_empty());
    assert!(parse_gpt_entries(&[0xFFu8; 64], 128, 1).is_empty());
    assert!(parse_gpt_entries(&[], 128, 1).is_empty());
    assert!(parse_gpt_entries(&[0xFFu8; 512], 64, 4).is_empty()); // entry_size < 128
    assert!(parse_gpt_entries(&[0xFFu8; 512], 128, 0).is_empty());
    // A full 128-byte entry with a zero type GUID is skipped, not parsed.
    assert!(parse_gpt_entries(&[0u8; 128], 128, 1).is_empty());
    // One valid entry followed by a truncated second entry: the first
    // parses, the second is dropped silently.
    let mut buf = vec![0u8; 128 + 64];
    buf[0] = 0x01; // non-zero type GUID
    buf[32..40].copy_from_slice(&34u64.to_le_bytes());
    buf[40..48].copy_from_slice(&100u64.to_le_bytes());
    let entries = parse_gpt_entries(&buf, 128, 2);
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].first_lba, 34);
    assert_eq!(entries[0].last_lba, 100);
}

#[test]
fn smart_live_read_refuses_non_devices_without_panicking() {
    // 100-agent run, Agent 4 (Disk Health): `read_smart_data_linux`
    // exists (SG_IO passthrough) — a non-device path must be Err,
    // never a panic. `/dev/null` opens fine but answers no ATA
    // IDENTIFY on any bridge, so it must also be Err.
    #[cfg(unix)]
    {
        assert!(kalaboot_core::smart::read_smart_data_linux("/nonexistent/kalaboot-nope").is_err());
        assert!(kalaboot_core::smart::read_smart_data_linux("/dev/null").is_err());
    }
    // Attribute-name table: known IDs resolve, unknown IDs do not panic.
    assert_eq!(smart_attribute_name(5), "Reallocated_Sector_Ct");
    assert_eq!(smart_attribute_name(197), "Current_Pending_Sector");
    assert_eq!(smart_attribute_name(198), "Offline_Uncorrectable");
    assert!(!smart_attribute_name(0).is_empty());
    assert!(!smart_attribute_name(255).is_empty());
}

// --- Run 2, Group 1 Agent 1 (crash analytics): new tests ----------
// Audit result: production code has 53 real unwrap()/expect() sites
// (core 37, windows 16; panic! = 0; the other ~660 unwraps live in
// #[cfg(test)] modules). Every one of them sits behind a length /
// emptiness / type guard, EXCEPT the cregex repeat-expansion
// allocation abort (still P0, unfixed — see crash-analytics.md).
// These tests pin the riskiest write-path-adjacent parsers.

fn eocd(total: u16, cd_offset: u32) -> Vec<u8> {
    let mut buf = vec![0u8; 22];
    buf[0..4].copy_from_slice(&0x0605_4b50u32.to_le_bytes()); // EOCD signature
    buf[10..12].copy_from_slice(&total.to_le_bytes());
    buf[16..20].copy_from_slice(&cd_offset.to_le_bytes());
    buf
}

#[test]
fn zip_lying_central_directory_never_panics() {
    // EOCD claims 0xFFFF entries at an offset past EOF.
    assert!(parse_zip_central_directory(&eocd(0xFFFF, u32::MAX)).is_err());
    assert!(parse_zip_central_directory(&eocd(0xFFFF, 0)).is_err());
    // EOCD claims entries, but the central directory is truncated.
    let mut buf = eocd(1, 0);
    buf[0..4].copy_from_slice(&0x0201_4b50u32.to_le_bytes()); // fake CD sig at 0
    assert!(parse_zip_central_directory(&buf).is_err());
    // Short / empty / garbage buffers: NotAZip or Truncated, never panic.
    for len in [0usize, 1, 4, 21, 22, 100] {
        assert!(parse_zip_central_directory(&vec![0xFFu8; len]).is_err());
    }
    // A real stored zip parses, then a corrupted entry (local header
    // offset past EOF, declared sizes huge) must be Err, not panic.
    let good = build_stored_zip(&[("a.txt", b"hello")]);
    let entries = parse_zip_central_directory(&good).unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(extract_zip_entry(&good, &entries[0]).unwrap(), b"hello");
    let mut lying = entries[0].clone();
    lying.local_header_offset = u64::MAX;
    lying.compressed_size = u64::MAX;
    lying.uncompressed_size = u64::MAX;
    assert!(read_zip_entry_raw(&good, &lying).is_err());
    assert!(extract_zip_entry(&good, &lying).is_err());
    // Entry whose local header points into the middle of the archive.
    let mut mid = entries[0].clone();
    mid.local_header_offset = (good.len() - 1) as u64;
    assert!(read_zip_entry_raw(&good, &mid).is_err());
    // Zero-size entry struct with garbage offsets on an empty archive.
    let empty = ZipEntry {
        name: String::new(),
        method: 8,
        crc32: 0,
        compressed_size: 0,
        uncompressed_size: 0,
        local_header_offset: 0,
        is_directory: false,
    };
    assert!(read_zip_entry_raw(&[], &empty).is_err());
    assert!(extract_zip_entry(&[], &empty).is_err());
}

#[test]
fn wim_and_vhd_headers_reject_garbage_without_panicking() {
    // parse_wim_header: < 208 bytes -> None; 208 bytes wrong magic -> None.
    for len in [0usize, 1, 100, 207] {
        assert!(parse_wim_header(&vec![0xFFu8; len]).is_none());
    }
    assert!(parse_wim_header(&[0u8; 208]).is_none());
    assert!(parse_wim_header(&[0xFFu8; 208]).is_none());
    // Correct magic parses (all fields 0xFF except magic is fine).
    let mut buf = vec![0xFFu8; 208];
    buf[0..8].copy_from_slice(&WIM_MAGIC.to_le_bytes());
    let hdr = parse_wim_header(&buf).unwrap();
    assert_eq!(hdr.magic, WIM_MAGIC);
    assert_eq!(hdr.chunk_size, u32::MAX);
    // VHD footer is type-guaranteed 512 bytes: garbage never panics.
    assert!(!vhd_footer_checksum_valid(&[0xFFu8; 512]));
    assert!(parse_vhd_footer(&[0u8; 512]).is_some());
    // Dynamic / VHDX headers: short buffers and wrong cookies -> None.
    for len in [0usize, 63, 64, 1023] {
        assert!(parse_vhd_dynamic_header(&vec![0u8; len]).is_none());
        assert!(parse_vhdx_header(&vec![0u8; len]).is_none());
    }
    assert!(parse_vhd_dynamic_header(&[0xFFu8; 1024]).is_none());
    assert!(parse_vhdx_header(&[0xFFu8; 64]).is_none());
    // Geometry on extreme values must not panic.
    let _ = vhd_geometry(0);
    let _ = vhd_geometry(u32::MAX);
}

#[test]
fn locfile_garbage_lines_never_panic() {
    // parse_loc_line: the chars.next().unwrap() at locfile.rs:317 is
    // guarded by the empty/blank checks above it — pin every shape.
    for line in [
        "",
        " ",
        "\t",
        "#comment",
        "  # indented",
        "x",
        "l",
        "é",
        "é x",
        "l\t",
        "l ",
    ] {
        let _ = parse_loc_line(line, 1);
    }
    // A bare command letter with no separator is a syntax error, not a panic.
    assert!(parse_loc_line("lfoo", 1).is_err());
    assert!(parse_loc_line("tfoo", 1).is_err());
    // Whole-file parsing on garbage / non-UTF8 bytes.
    assert!(parse_loc_file("").is_ok());
    let _ = parse_loc_file("\u{0}\u{0}\u{0}\n\u{FF}\n");
    assert!(validate_loc_bytes(&[0xFF, 0xFE, 0x00, 0x80]).is_err());
    assert!(validate_loc_bytes(b"l en\n").is_ok());
    // Integer parsers on overflow / empty / malformed input.
    assert_eq!(parse_int_base0(""), None);
    assert_eq!(parse_int_base0("99999999999999999999"), None);
    assert_eq!(parse_int_base0("0x"), None);
    assert_eq!(parse_int_base0("0x10"), Some(16));
    assert_eq!(parse_uint_base0("0xFFFFFFFF"), Some(u32::MAX));
    assert_eq!(parse_uint_base0("4294967296"), None);
}

#[test]
fn cregex_bounded_repetitions_never_panic() {
    // The P0 allocation abort (a{999999999999} -> ~160 GiB alloc) is
    // deliberately NOT exercised here — it would abort the test
    // process. These bounded repetitions pin the safe side of the
    // same code path: large-but-feasible repeats must compile/match
    // and return, never panic.
    for pat in [
        "a{1000}",
        "a{10000}",
        "a{0,1000}",
        "(a{100}){100}",
        "a{100}b{100}",
    ] {
        let _ = parse_pattern(pat);
        let _ = compile(pat);
        let _ = regex_is_match(pat, "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaa");
    }
    assert_eq!(regex_is_match("a{1000}", &"a".repeat(1000)), Some(true));
    assert_eq!(regex_is_match("a{1000}", &"a".repeat(999)), Some(false));
    assert_eq!(
        regex_is_match("(a{100}){10}", &"a".repeat(1000)),
        Some(true)
    );
}

#[test]
fn system_handle_and_flag_parsers_reject_garbage() {
    // parse_system_handle_info_ex: the try_into().unwrap() sites at
    // process.rs:90-95 sit behind the `8 + count * 32` length guard.
    assert!(parse_system_handle_info_ex(&[]).is_none());
    assert!(parse_system_handle_info_ex(&[0u8; 7]).is_none());
    // count = u64::MAX with a short buffer -> None (checked_mul guard).
    let mut buf = vec![0u8; 8];
    buf[0..8].copy_from_slice(&u64::MAX.to_le_bytes());
    assert!(parse_system_handle_info_ex(&buf).is_none());
    // count = 2 but only 1 entry present -> None.
    let mut buf = vec![0u8; 8 + 32];
    buf[0..8].copy_from_slice(&2u64.to_le_bytes());
    assert!(parse_system_handle_info_ex(&buf).is_none());
    // count = 1 with exactly one entry -> Some, fields read without panic.
    buf[0..8].copy_from_slice(&1u64.to_le_bytes());
    let entries = parse_system_handle_info_ex(&buf).unwrap();
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].process_id, 0);
    // Feature flags: the find_flag(id).unwrap() at feature_flags.rs:122
    // is guarded by the is_none() early return just above it — unknown
    // ids (e.g. from a stale settings file) must be ignored, not panic.
    assert_eq!(find_flag("no-such-flag"), None);
    assert_eq!(find_flag(""), None);
    let mut set = FlagSet::default();
    set.set("no-such-flag", true);
    set.set("", true);
    assert!(!set.is_enabled("no-such-flag"));
    assert!(!set.is_enabled(""));
    set.set("white_mode", true);
    assert!(set.is_enabled("white_mode"));
}
