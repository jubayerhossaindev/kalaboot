//! Secure Boot DB/DBX audit tests (Group 4, Agent 1 — 60-agent run 2).
//!
//! Integration tests against the public API of
//! `kalaboot_core::secureboot` only — `secureboot.rs` itself is
//! read-only for this agent. No real disks, no signing, no network.
//!
//! What is verified here (run-1 gap re-check first):
//! * multi-list DBX walk — a hash living only in the 2nd/3rd
//!   signature list must still revoke (run-1: only the first list
//!   was read, so such hashes were missed);
//! * malformed DBX blobs never panic and never revoke;
//! * a valid (non-revoked) hash is accepted, not falsely revoked;
//! * SBAT rejects a bootloader below the minimum version and
//!   accepts one at/above it.

use kalaboot_core::secureboot::{
    is_bootloader_revoked, is_buffer_in_db, is_revoked_by_cert, is_revoked_by_dbx,
    is_revoked_by_sbat, parse_dbx, parse_sbat_level, parse_thumbprints, pe256, sha256, Revocation,
    RevocationInputs, EFI_CERT_SHA256_GUID,
};

// ---------------------------------------------------------------------------
// Fixture builders (same layout as the unit tests inside secureboot.rs)
// ---------------------------------------------------------------------------

/// Minimal 0x600-byte PE: headers (0x200) + `.text` (0x200..0x400)
/// + `.sbat` (0x400..0x600). No signature directory → unsigned.
fn build_test_pe(sbat: Option<&[u8]>) -> Vec<u8> {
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
    for (i, b) in buf[0x200..0x300].iter_mut().enumerate() {
        *b = (i % 251) as u8;
    }
    buf
}

/// One `EFI_SIGNATURE_LIST` holding `hashes` (SHA-256 entries,
/// 16-byte owner GUID + 32-byte hash each).
fn append_list(dbx: &mut Vec<u8>, guid: &[u8; 16], hashes: &[[u8; 32]]) {
    let sig_size = 48u32;
    let list_size = 28 + hashes.len() as u32 * sig_size;
    dbx.extend_from_slice(guid);
    dbx.extend_from_slice(&list_size.to_le_bytes());
    dbx.extend_from_slice(&0u32.to_le_bytes()); // HeaderSize
    dbx.extend_from_slice(&sig_size.to_le_bytes());
    for h in hashes {
        dbx.extend_from_slice(&[0u8; 16]); // owner GUID
        dbx.extend_from_slice(h);
    }
}

/// Full DBX blob: EFI_TIME (16) + AuthInfo header (dwLength 24)
/// + one SHA-256 signature list.
fn build_dbx(hashes: &[[u8; 32]]) -> Vec<u8> {
    let mut dbx = vec![0u8; 16];
    dbx.extend_from_slice(&24u32.to_le_bytes()); // dwLength
    dbx.extend_from_slice(&0x0200u16.to_le_bytes()); // wRevision
    dbx.extend_from_slice(&0x0EF1u16.to_le_bytes()); // wCertificateType
    dbx.extend_from_slice(&[0u8; 16]); // CertType GUID (unused here)
    append_list(&mut dbx, &EFI_CERT_SHA256_GUID, hashes);
    dbx
}

// ---------------------------------------------------------------------------
// 1. Multi-list DBX walk (run-1 gap re-check)
// ---------------------------------------------------------------------------

#[test]
fn dbx_multi_list_walk_finds_hash_in_third_list() {
    // Run-1 gap: only the FIRST signature list was read. A real
    // dbx_*.bin carries several lists; a hash in a later list was
    // missed and the bootloader was wrongly treated as safe.
    let pe = build_test_pe(None);
    let target = pe256(&pe).unwrap();
    let mut dbx = build_dbx(&[[0x11u8; 32]]); // list 1
    append_list(&mut dbx, &EFI_CERT_SHA256_GUID, &[[0x22u8; 32]]); // list 2
    append_list(&mut dbx, &EFI_CERT_SHA256_GUID, &[target]); // list 3: target
    let info = parse_dbx(&dbx).expect("multi-list DBX must parse");
    assert_eq!(info.hashes.len(), 3, "all three lists must be walked");
    assert_eq!(info.hashes[2], target);
    assert!(is_revoked_by_dbx(&target, &dbx));
}

#[test]
fn dbx_revoked_hash_in_second_list() {
    let pe = build_test_pe(None);
    let target = pe256(&pe).unwrap();
    let mut dbx = build_dbx(&[[0xAAu8; 32]]); // list 1: unrelated hash
    append_list(&mut dbx, &EFI_CERT_SHA256_GUID, &[target]); // list 2: target
    assert!(is_revoked_by_dbx(&target, &dbx));
    assert!(is_revoked_by_dbx(&[0xAAu8; 32], &dbx));
    // A hash in NO list is not revoked.
    assert!(!is_revoked_by_dbx(&[0xBBu8; 32], &dbx));
}

#[test]
fn dbx_x509_list_between_sha256_lists_is_skipped() {
    let pe = build_test_pe(None);
    let target = pe256(&pe).unwrap();
    let mut dbx = build_dbx(&[[0x11u8; 32]]);
    // X.509 list in the middle: skipped, must not hide later lists.
    append_list(&mut dbx, &[0xCCu8; 16], &[[0x22u8; 32]]);
    append_list(&mut dbx, &EFI_CERT_SHA256_GUID, &[target]);
    let info = parse_dbx(&dbx).unwrap();
    assert_eq!(info.hashes, vec![[0x11u8; 32], target]);
    assert!(is_revoked_by_dbx(&target, &dbx));
    // X.509 entry bytes must NOT be treated as a SHA-256 hash.
    assert!(!is_revoked_by_dbx(&[0x22u8; 32], &dbx));
}

// ---------------------------------------------------------------------------
// 2. Malformed DB
// ---------------------------------------------------------------------------

#[test]
fn dbx_malformed_blobs_never_revoke_and_never_panic() {
    let pe = build_test_pe(None);
    let target = pe256(&pe).unwrap();
    let cases: Vec<Vec<u8>> = vec![
        vec![],                              // empty
        vec![0u8; 10],                       // too short for EFI_TIME + auth
        vec![0u8; 16],                       // EFI_TIME only, no auth header
        vec![0xFFu8; 200],                   // garbage auth length
        build_dbx(&[target])[..40].to_vec(), // truncated mid-list-header
        {
            // First list claims a size past the end of the blob.
            let mut b = build_dbx(&[target]);
            b[56..60].copy_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
            b
        },
        {
            // Signature size smaller than owner GUID + hash.
            let mut b = build_dbx(&[target]);
            b[64..68].copy_from_slice(&16u32.to_le_bytes());
            b
        },
        {
            // Zero signature size.
            let mut b = build_dbx(&[target]);
            b[64..68].copy_from_slice(&0u32.to_le_bytes());
            b
        },
    ];
    for (i, blob) in cases.iter().enumerate() {
        assert!(parse_dbx(blob).is_none(), "case {i} must not parse");
        assert!(
            !is_revoked_by_dbx(&target, blob),
            "case {i} must not revoke (fail open would be wrong here: \
             an unparsable DBX cannot prove revocation)"
        );
    }
}

#[test]
fn dbx_trailing_garbage_list_keeps_earlier_hashes_revoked() {
    // Fail closed for revocation: a trailing garbage list must not
    // un-revoke hashes already seen in earlier lists.
    let pe = build_test_pe(None);
    let target = pe256(&pe).unwrap();
    let mut dbx = build_dbx(&[target]);
    dbx.extend_from_slice(&EFI_CERT_SHA256_GUID);
    dbx.extend_from_slice(&0xFFFF_FFFFu32.to_le_bytes()); // bogus list size
    dbx.extend_from_slice(&0u32.to_le_bytes());
    dbx.extend_from_slice(&48u32.to_le_bytes());
    assert_eq!(parse_dbx(&dbx).unwrap().hashes, vec![target]);
    assert!(is_revoked_by_dbx(&target, &dbx));
}

// ---------------------------------------------------------------------------
// 3. Valid (non-revoked) key / hash is accepted
// ---------------------------------------------------------------------------

#[test]
fn valid_non_revoked_hash_is_accepted() {
    let pe = build_test_pe(None);
    let hash = pe256(&pe).unwrap();
    // DBX holds other hashes only → this bootloader is accepted.
    let dbx = build_dbx(&[[0x11u8; 32], [0x22u8; 32]]);
    assert!(!is_revoked_by_dbx(&hash, &dbx));
    // Same via the plain hash DB (IsBufferInDB): it hashes the
    // whole buffer (plain SHA-256, NOT the PE256 region hash), so
    // the DB must hold sha256(pe) here.
    let db = vec![sha256(&pe)];
    assert!(is_buffer_in_db(&pe, &db));
    assert!(!is_buffer_in_db(&build_test_pe(Some(b"shim,1\n")), &db));
    // Thumbprint not on the revoked list → not revoked by cert.
    let revoked = parse_thumbprints("0123456789abcdef0123456789abcdef01234567\n");
    assert_eq!(revoked.len(), 1);
    assert!(!is_revoked_by_cert(&[0x99u8; 20], &revoked));
    assert!(is_revoked_by_cert(&revoked[0], &revoked));
    // Combined check on an unsigned PE with empty databases must
    // report Unsigned — never a false revocation.
    let inputs = RevocationInputs {
        dbx: Some(&dbx),
        ssp_hashes: &[],
        sbat_entries: &[],
        revoked_certs: &[],
    };
    assert_eq!(is_bootloader_revoked(&pe, &inputs).0, Revocation::Unsigned);
}

// ---------------------------------------------------------------------------
// 4. SBAT handling
// ---------------------------------------------------------------------------

#[test]
fn sbat_rejects_below_minimum_and_accepts_at_or_above() {
    let entries = parse_sbat_level("shim,2\nsystemd,1\n");
    // Below minimum → revoked.
    assert!(is_revoked_by_sbat(
        &build_test_pe(Some(b"shim,1\n")),
        &entries
    ));
    // Exactly at minimum → accepted.
    assert!(!is_revoked_by_sbat(
        &build_test_pe(Some(b"shim,2\n")),
        &entries
    ));
    // Above minimum → accepted.
    assert!(!is_revoked_by_sbat(
        &build_test_pe(Some(b"shim,5\n")),
        &entries
    ));
    // Unknown product → not revoked by SBAT.
    assert!(!is_revoked_by_sbat(
        &build_test_pe(Some(b"grub,1\n")),
        &entries
    ));
    // No .sbat content / no entries → not revoked.
    assert!(!is_revoked_by_sbat(&build_test_pe(None), &entries));
    assert!(!is_revoked_by_sbat(&build_test_pe(Some(b"shim,1\n")), &[]));
}

/// TEMPORARY PROBE for the audit finding (§3.1): a `.sbat` section
/// whose last line has no trailing newline is NUL-padded, and the
/// version parse must still see it. Remove after confirming.
#[test]
fn sbat_last_line_without_newline_probe() {
    let entries = parse_sbat_level("shim,2\n");
    assert!(is_revoked_by_sbat(
        &build_test_pe(Some(b"shim,1")),
        &entries
    ));
}

#[test]
fn sbat_level_file_parse_rules() {
    let entries = parse_sbat_level("# comment\n\nshim,2\nsystemd,0x1\nemptyver,0\nbadline\n,3\n");
    // Comments, blank lines, version-0 entries and malformed lines
    // are dropped; hex versions are accepted.
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].product, "shim");
    assert_eq!(entries[0].version, 2);
    assert_eq!(entries[1].product, "systemd");
    assert_eq!(entries[1].version, 1);
}
