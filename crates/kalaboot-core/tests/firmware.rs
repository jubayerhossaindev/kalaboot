//! Firmware / Secure Boot revocation integration tests — Group 1, agent 6.
//!
//! Exercises only the public `kalaboot_core::secureboot` API against
//! synthetic DBX blobs built in-memory. No real disk, no firmware
//! access, no flashing — information / verification only.
//!
//! DBX blob layout (Rufus `IsRevokedByDbx`):
//! `EFI_TIME` (16 bytes) + `WIN_CERTIFICATE_UEFI_GUID` AuthInfo
//! (`dwLength` = 24 at offset 16, then revision / cert-type / GUID),
//! then one or more `EFI_SIGNATURE_LIST`s:
//! GUID (16) + ListSize (u32) + HeaderSize (u32) + SignatureSize (u32)
//! + entries of (owner GUID 16 + SHA-256 hash 32).

use kalaboot_core::secureboot::{
    dbx_timestamp, is_revoked_by_dbx, local_dbx_path, parse_dbx, use_local_dbx, Arch,
    EFI_CERT_SHA256_GUID,
};

/// A SHA-256 GUID that is *not* a hash — used as a stand-in X.509 list GUID.
const X509_GUID: [u8; 16] = [0xAA; 16];

const REVOKED: [u8; 32] = [0x42; 32];
const OTHER: [u8; 32] = [0x11; 32];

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

/// Minimal DBX blob: EFI_TIME + AuthInfo header, no signature lists yet.
fn dbx_header() -> Vec<u8> {
    let mut dbx = vec![0u8; 16]; // EFI_TIME (all zero)
    dbx.extend_from_slice(&24u32.to_le_bytes()); // dwLength
    dbx.extend_from_slice(&0x0200u16.to_le_bytes()); // wRevision
    dbx.extend_from_slice(&0x0EF1u16.to_le_bytes()); // wCertificateType
    dbx.extend_from_slice(&[0u8; 16]); // CertType GUID
    dbx
}

fn dbx_with_time(year: u16, month: u8, day: u8) -> Vec<u8> {
    let mut dbx = dbx_header();
    dbx[0..2].copy_from_slice(&year.to_le_bytes());
    dbx[2] = month;
    dbx[3] = day;
    dbx
}

/// 1. Empty list — a DBX with a SHA-256 list that holds zero entries
///    revokes nothing, and `parse_dbx` reports "no hashes" (`None`).
#[test]
fn dbx_empty_list_revokes_nothing() {
    let mut dbx = dbx_header();
    append_list(&mut dbx, &EFI_CERT_SHA256_GUID, &[]);
    assert!(parse_dbx(&dbx).is_none());
    assert!(!is_revoked_by_dbx(&REVOKED, &dbx));
    assert!(!is_revoked_by_dbx(&[0u8; 32], &dbx));
}

/// 1b. Empty / truncated blob — no EFI_TIME, no AuthInfo, no lists.
#[test]
fn dbx_empty_and_truncated_blob() {
    assert!(parse_dbx(&[]).is_none());
    assert!(parse_dbx(&[0u8; 10]).is_none());
    assert!(parse_dbx(&[0u8; 16]).is_none()); // EFI_TIME only, no AuthInfo
    assert!(parse_dbx(&dbx_header()).is_none()); // header only, no lists
    assert!(!is_revoked_by_dbx(&REVOKED, &[]));
    assert!(dbx_timestamp(&[0u8; 10]).is_none());
}

/// 2. Malformed list — each corruption must fail closed: parse to
///    `None` (or stop the walk) and never report a hash as revoked
///    because of garbage, nor panic.
#[test]
fn dbx_malformed_list() {
    // (a) ListSize claims past the end of the blob.
    let mut dbx = dbx_header();
    dbx.extend_from_slice(&EFI_CERT_SHA256_GUID);
    dbx.extend_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
    dbx.extend_from_slice(&0u32.to_le_bytes());
    dbx.extend_from_slice(&48u32.to_le_bytes());
    assert!(parse_dbx(&dbx).is_none());
    assert!(!is_revoked_by_dbx(&REVOKED, &dbx));

    // (b) SignatureSize is zero.
    let mut dbx = dbx_header();
    dbx.extend_from_slice(&EFI_CERT_SHA256_GUID);
    dbx.extend_from_slice(&28u32.to_le_bytes());
    dbx.extend_from_slice(&0u32.to_le_bytes());
    dbx.extend_from_slice(&0u32.to_le_bytes());
    assert!(parse_dbx(&dbx).is_none());

    // (c) ListSize smaller than the 28-byte list header.
    let mut dbx = dbx_header();
    dbx.extend_from_slice(&EFI_CERT_SHA256_GUID);
    dbx.extend_from_slice(&10u32.to_le_bytes());
    dbx.extend_from_slice(&0u32.to_le_bytes());
    dbx.extend_from_slice(&48u32.to_le_bytes());
    assert!(parse_dbx(&dbx).is_none());

    // (d) AuthInfo length runs past the blob (dwLength huge).
    let mut dbx = vec![0u8; 16];
    dbx.extend_from_slice(&0xFFFF_FFFFu32.to_le_bytes());
    assert!(parse_dbx(&dbx).is_none());

    // (e) SignatureSize too small to hold a 32-byte hash (16 + 32).
    let mut dbx = dbx_header();
    dbx.extend_from_slice(&EFI_CERT_SHA256_GUID);
    dbx.extend_from_slice(&60u32.to_le_bytes());
    dbx.extend_from_slice(&0u32.to_le_bytes());
    dbx.extend_from_slice(&20u32.to_le_bytes());
    assert!(parse_dbx(&dbx).is_none());
}

/// 3. Second signature list — a hash that lives ONLY in the second
///    SHA-256 list must still revoke. (Rufus C code reads only the
///    first list; this port walks every list.)
#[test]
fn dbx_second_signature_list_is_seen() {
    let mut dbx = dbx_header();
    append_list(&mut dbx, &EFI_CERT_SHA256_GUID, &[OTHER]); // list 1
    append_list(&mut dbx, &EFI_CERT_SHA256_GUID, &[REVOKED]); // list 2
    let info = parse_dbx(&dbx).expect("both lists parse");
    assert_eq!(info.hashes, vec![OTHER, REVOKED]);
    assert!(is_revoked_by_dbx(&REVOKED, &dbx));
    assert!(is_revoked_by_dbx(&OTHER, &dbx));
    assert!(!is_revoked_by_dbx(&[0x99u8; 32], &dbx));
}

/// 4. Revoked hash present — single-list DBX holding the target
///    hash revokes it; any other hash does not.
#[test]
fn dbx_revoked_hash_present() {
    let mut dbx = dbx_header();
    append_list(&mut dbx, &EFI_CERT_SHA256_GUID, &[REVOKED]);
    assert_eq!(parse_dbx(&dbx).unwrap().hashes, vec![REVOKED]);
    assert!(is_revoked_by_dbx(&REVOKED, &dbx));
    assert!(!is_revoked_by_dbx(&OTHER, &dbx));
    assert!(!is_revoked_by_dbx(&[0u8; 32], &dbx));
}

/// 5. Non-SHA-256 (X.509) list between two SHA-256 lists is skipped,
///    and its entry bytes are never mistaken for a revoked hash.
#[test]
fn dbx_x509_list_between_sha256_lists_is_skipped() {
    let mut dbx = dbx_header();
    append_list(&mut dbx, &EFI_CERT_SHA256_GUID, &[OTHER]);
    append_list(&mut dbx, &X509_GUID, &[REVOKED]); // X.509 entry
    append_list(&mut dbx, &EFI_CERT_SHA256_GUID, &[REVOKED]);
    let info = parse_dbx(&dbx).unwrap();
    assert_eq!(info.hashes, vec![OTHER, REVOKED]);
    // A DBX with ONLY an X.509 list holds no SHA-256 hashes.
    let mut x509_only = dbx_header();
    append_list(&mut x509_only, &X509_GUID, &[REVOKED]);
    assert!(parse_dbx(&x509_only).is_none());
    assert!(!is_revoked_by_dbx(&REVOKED, &x509_only));
}

/// 6. Malformed trailing list must not un-revoke hashes from earlier
///    lists (fail closed for revocation).
#[test]
fn dbx_malformed_trailing_list_keeps_earlier_hashes() {
    let mut dbx = dbx_header();
    append_list(&mut dbx, &EFI_CERT_SHA256_GUID, &[REVOKED]);
    dbx.extend_from_slice(&EFI_CERT_SHA256_GUID);
    dbx.extend_from_slice(&0xFFFF_FFFFu32.to_le_bytes()); // bogus size
    dbx.extend_from_slice(&0u32.to_le_bytes());
    dbx.extend_from_slice(&48u32.to_le_bytes());
    assert_eq!(parse_dbx(&dbx).unwrap().hashes, vec![REVOKED]);
    assert!(is_revoked_by_dbx(&REVOKED, &dbx));
}

/// 7. `use_local_dbx` / `dbx_timestamp` — the local DBX wins only
///    when strictly newer; equal or older loses; invalid dates lose.
#[test]
fn dbx_timestamp_and_local_preference() {
    let newer = dbx_with_time(2024, 12, 24);
    let older = dbx_with_time(2023, 1, 1);
    assert_eq!(dbx_timestamp(&newer), Some(1_735_041_600));
    assert!(use_local_dbx(&newer, &older));
    assert!(!use_local_dbx(&older, &newer));
    assert!(!use_local_dbx(&newer, &newer));
    assert!(dbx_timestamp(&dbx_with_time(2024, 13, 1)).is_none());
    assert!(!use_local_dbx(&dbx_with_time(2024, 13, 1), &older));
    // Local path resolution (no file is read or created).
    assert!(local_dbx_path(Arch::X86_64)
        .unwrap()
        .ends_with("dbx_x64.bin"));
    assert!(local_dbx_path(Arch::Unknown).is_none());
}
