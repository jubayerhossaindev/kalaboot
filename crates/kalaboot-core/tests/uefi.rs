//! UEFI / GPT / El Torito tests (60-agents run 2, Group 3, Agent 3).
//!
//! Covers the GPT/UEFI surface: GPT header validation (CRC-32, primary +
//! backup), the protective MBR, El Torito boot-catalog parsing (default
//! entry and section headers), and the UEFI:NTFS split layout.
//! Temp files only — no real disks, no signing, no publishing.
//!
//! Run-1 gaps re-checked here (see docs/60-agents-run-2/group-3/uefi.md):
//! 1. Fixed disk GUID — STILL OPEN: `write_gpt` writes the same
//!    `DISK_GUID` ("KALABOOT-GPT-001") into every image. Pinned by
//!    `disk_guid_is_fixed_across_writes` below; that test documents the
//!    gap and must be updated (not deleted) when random GUIDs land.
//! 2. El Torito section-header parsing — STILL OPEN: `read_boot_catalog`
//!    only reads the default entry at catalog offset 32, so an EFI boot
//!    entry hidden behind a section header (0x90/0x91) is missed.
//!    `el_torito_section_header_efi_entry_is_detected` is `#[ignore]`d
//!    until the parser walks section headers.

use kalaboot_core::drive_ext::{find_esp_offset_gpt, parse_gpt_entries};
use kalaboot_core::format::{
    crc32, write_gpt, write_gpt_partitions, write_uefi_ntfs_split, GptPartitionKind,
    GPT_FIRST_USABLE_LBA, UEFI_NTFS_ESP_SECTORS,
};
use kalaboot_core::iso::analyse_iso;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};

/// ESP type GUID C12A7328-F81F-11D2-BA4B-00A0C93EC93B, on-disk byte order.
const ESP_TYPE_GUID: [u8; 16] = [
    0x28, 0x73, 0x2A, 0xC1, 0x1F, 0xF8, 0xD2, 0x11, 0xBA, 0x4B, 0x00, 0xA0, 0xC9, 0x3E, 0xC9, 0x3B,
];
/// Basic-data type GUID EBD0A0A2-B9E5-4433-87C0-68B6B72699C7, on-disk order.
const BASIC_DATA_TYPE_GUID: [u8; 16] = [
    0xA2, 0xA0, 0xD0, 0xEB, 0xE5, 0xB9, 0x33, 0x44, 0x87, 0xC0, 0x68, 0xB6, 0xB7, 0x26, 0x99, 0xC7,
];
/// The fixed disk GUID `write_gpt` currently stamps into every image
/// (ASCII "KALABOOT-GPT-001"). Run-1 gap 1: still open.
const FIXED_DISK_GUID: [u8; 16] = *b"KALABOOT-GPT-001";

const DISK_SECTOR: u64 = 512;
const ISO_SECTOR: u64 = 2048;

fn make_img(dir: &std::path::Path, name: &str, bytes: u64) -> std::path::PathBuf {
    let path = dir.join(name);
    let f = File::create(&path).unwrap();
    f.set_len(bytes).unwrap();
    path
}

fn read_disk_sector(path: &std::path::Path, lba: u64) -> [u8; 512] {
    let mut f = File::open(path).unwrap();
    f.seek(SeekFrom::Start(lba * DISK_SECTOR)).unwrap();
    let mut buf = [0u8; 512];
    f.read_exact(&mut buf).unwrap();
    buf
}

fn read_disk_bytes(path: &std::path::Path, offset: u64, len: usize) -> Vec<u8> {
    let mut f = File::open(path).unwrap();
    f.seek(SeekFrom::Start(offset)).unwrap();
    let mut buf = vec![0u8; len];
    f.read_exact(&mut buf).unwrap();
    buf
}

/// Validate one GPT header sector: signature, revision, size, CRC-32,
/// LBA fields, entry-array CRC. `expected_my_lba` is 1 (primary) or
/// `last_lba` (backup).
fn assert_gpt_header_valid(header: &[u8; 512], expected_my_lba: u64, last_lba: u64) {
    assert_eq!(&header[0..8], b"EFI PART", "GPT signature");
    assert_eq!(
        u32::from_le_bytes(header[8..12].try_into().unwrap()),
        0x0001_0000,
        "GPT revision 1.0"
    );
    assert_eq!(
        u32::from_le_bytes(header[12..16].try_into().unwrap()),
        92,
        "GPT header size"
    );
    // Header CRC-32 is computed over the first 92 bytes with the CRC
    // field itself zeroed.
    let stored_crc = u32::from_le_bytes(header[16..20].try_into().unwrap());
    let mut zeroed = header[..92].to_vec();
    zeroed[16..20].copy_from_slice(&[0; 4]);
    assert_eq!(crc32(&zeroed), stored_crc, "GPT header CRC-32");
    let my_lba = u64::from_le_bytes(header[32..40].try_into().unwrap());
    let alt_lba = u64::from_le_bytes(header[40..48].try_into().unwrap());
    assert_eq!(my_lba, expected_my_lba, "my LBA");
    assert_eq!(
        alt_lba,
        if expected_my_lba == 1 { last_lba } else { 1 },
        "alternate LBA"
    );
    assert_eq!(
        u64::from_le_bytes(header[48..56].try_into().unwrap()),
        GPT_FIRST_USABLE_LBA,
        "first usable LBA is 34"
    );
    assert_eq!(
        u64::from_le_bytes(header[56..64].try_into().unwrap()),
        last_lba - 32,
        "last usable LBA"
    );
    assert_eq!(
        u32::from_le_bytes(header[88..92].try_into().unwrap()),
        128,
        "128 partition entries"
    );
    assert_eq!(
        u32::from_le_bytes(header[92..96].try_into().unwrap()),
        128,
        "128-byte entries"
    );
}

#[test]
fn gpt_headers_are_valid_and_self_consistent() {
    let dir = tempfile::tempdir().unwrap();
    let path = make_img(dir.path(), "gpt-esp.img", 64 * 1024 * 1024);
    write_gpt(&path, GptPartitionKind::EfiSystem).unwrap();

    let total_sectors = 64 * 1024 * 1024 / DISK_SECTOR;
    let last_lba = total_sectors - 1;

    // Primary header (LBA 1) and backup header (last LBA).
    let primary = read_disk_sector(&path, 1);
    assert_gpt_header_valid(&primary, 1, last_lba);
    let backup = read_disk_sector(&path, last_lba);
    assert_gpt_header_valid(&backup, last_lba, last_lba);

    // Entries-array CRC-32 stored in both headers matches the array.
    let entries = read_disk_bytes(&path, 2 * DISK_SECTOR, 32 * 512);
    let entries_crc = crc32(&entries);
    for h in [&primary, &backup] {
        assert_eq!(
            u32::from_le_bytes(h[96..100].try_into().unwrap()),
            entries_crc,
            "entries CRC-32 in header"
        );
    }

    // First entry is the ESP, starting at the 1 MiB boundary (LBA 2048).
    let parsed = parse_gpt_entries(&entries, 128, 128);
    assert_eq!(parsed.len(), 1, "exactly one partition");
    assert_eq!(parsed[0].type_guid, ESP_TYPE_GUID, "ESP type GUID");
    assert_eq!(parsed[0].first_lba, 2048, "first partition at LBA 2048");
    assert_eq!(parsed[0].last_lba, last_lba - 32, "spans to last usable");
    assert_eq!(parsed[0].name, "KalaBoot");
    assert_eq!(
        find_esp_offset_gpt(&parsed, DISK_SECTOR),
        Some(2048 * DISK_SECTOR),
        "ESP offset lookup agrees"
    );
}

#[test]
fn protective_mbr_is_type_ee_with_boot_signature() {
    let dir = tempfile::tempdir().unwrap();
    let path = make_img(dir.path(), "gpt-pmbr.img", 64 * 1024 * 1024);
    write_gpt(&path, GptPartitionKind::BasicData).unwrap();

    let pmbr = read_disk_sector(&path, 0);
    assert_eq!(pmbr[510], 0x55, "boot signature 55");
    assert_eq!(pmbr[511], 0xAA, "boot signature AA");
    // Single partition entry: type 0xEE (GPT protective), starts LBA 1,
    // spans the whole disk (capped at u32::MAX sectors).
    assert_eq!(pmbr[446], 0x00, "protective entry not bootable");
    assert_eq!(pmbr[450], 0xEE, "protective MBR type 0xEE");
    assert_eq!(
        u32::from_le_bytes(pmbr[454..458].try_into().unwrap()),
        1,
        "protective entry starts at LBA 1"
    );
    let total_sectors = 64 * 1024 * 1024 / DISK_SECTOR;
    assert_eq!(
        u32::from_le_bytes(pmbr[458..462].try_into().unwrap()),
        (total_sectors - 1) as u32,
        "protective entry spans the disk"
    );
    // The other three entries are empty.
    assert!(pmbr[462..510].iter().all(|&b| b == 0));
}

#[test]
fn gpt_rejects_images_too_small_for_headers_and_backup() {
    let dir = tempfile::tempdir().unwrap();
    // 66 sectors < 67 required (34 + 32 + 1).
    let path = make_img(dir.path(), "tiny.img", 66 * DISK_SECTOR);
    let err = write_gpt(&path, GptPartitionKind::EfiSystem).unwrap_err();
    assert!(
        err.to_string().contains("at least 67 sectors"),
        "unexpected error: {err}"
    );
    // Overlapping partitions are refused before anything is written.
    let path2 = make_img(dir.path(), "overlap.img", 64 * 1024 * 1024);
    let err = write_gpt_partitions(
        &path2,
        &[
            (GptPartitionKind::EfiSystem, 2048, 4096, "ESP"),
            (GptPartitionKind::BasicData, 4096, 8192, "DATA"),
        ],
    )
    .unwrap_err();
    assert!(
        err.to_string().contains("overlap"),
        "unexpected error: {err}"
    );
}

// ---------------------------------------------------------------------------
// El Torito synthetic ISOs (built here: iso.rs's test builder is
// #[cfg(test)] inside the crate and not reachable from integration tests).
// ---------------------------------------------------------------------------

fn iso_dir_record(name: &[u8], extent: u32, size: u32, is_dir: bool) -> Vec<u8> {
    let len = 33 + name.len() + if name.len().is_multiple_of(2) { 1 } else { 0 };
    let mut rec = vec![0u8; len];
    rec[0] = len as u8;
    rec[2..6].copy_from_slice(&extent.to_le_bytes());
    rec[6..10].copy_from_slice(&extent.to_be_bytes());
    rec[10..14].copy_from_slice(&size.to_le_bytes());
    rec[14..18].copy_from_slice(&size.to_be_bytes());
    rec[25] = if is_dir { 0x02 } else { 0x00 };
    rec[32] = name.len() as u8;
    rec[33..33 + name.len()].copy_from_slice(name);
    rec
}

fn iso_write_dir(iso: &mut [u8], sector: usize, records: &[Vec<u8>]) {
    let base = sector * ISO_SECTOR as usize;
    let mut off = base;
    let dot = iso_dir_record(&[0x00], sector as u32, ISO_SECTOR as u32, true);
    let dotdot = iso_dir_record(&[0x01], sector as u32, ISO_SECTOR as u32, true);
    for rec in std::iter::once(&dot)
        .chain(std::iter::once(&dotdot))
        .chain(records.iter())
    {
        iso[off..off + rec.len()].copy_from_slice(rec);
        off += rec.len();
    }
}

/// Minimal ISO: PVD (16) + El Torito BRVD (17) + terminator (18) +
/// boot catalog (19) + root dir (20). `catalog` is the 2048-byte boot
/// catalog sector; the root dir contains only "." / ".." so no
/// `efi/boot/*.efi` file can rescue a missed catalog entry — the test
/// measures the catalog parser alone.
fn build_iso_with_catalog(catalog: &[u8; ISO_SECTOR as usize]) -> Vec<u8> {
    let mut iso = vec![0u8; 21 * ISO_SECTOR as usize];
    let pvd = &mut iso[16 * ISO_SECTOR as usize..17 * ISO_SECTOR as usize];
    pvd[0] = 1;
    pvd[1..6].copy_from_slice(b"CD001");
    pvd[6] = 1;
    pvd[40..40 + 7].copy_from_slice(b"TESTVOL");
    let root = iso_dir_record(&[0x00], 20, ISO_SECTOR as u32, true);
    pvd[156..156 + root.len()].copy_from_slice(&root);

    let brvd = &mut iso[17 * ISO_SECTOR as usize..18 * ISO_SECTOR as usize];
    brvd[0] = 0;
    brvd[1..6].copy_from_slice(b"CD001");
    brvd[6] = 1;
    brvd[7..30].copy_from_slice(b"EL TORITO SPECIFICATION");
    brvd[0x47..0x4b].copy_from_slice(&19u32.to_le_bytes());

    iso[18 * ISO_SECTOR as usize] = 255;
    iso[18 * ISO_SECTOR as usize + 1..18 * ISO_SECTOR as usize + 6].copy_from_slice(b"CD001");

    iso[19 * ISO_SECTOR as usize..20 * ISO_SECTOR as usize].copy_from_slice(catalog);
    iso_write_dir(&mut iso, 20, &[]);
    iso
}

/// Boot catalog with a single default entry: validation platform
/// `platform`, default entry bootable (0x88).
fn catalog_with_default_entry(platform: u8) -> [u8; ISO_SECTOR as usize] {
    let mut cat = [0u8; ISO_SECTOR as usize];
    cat[0] = 0x01; // validation entry
    cat[1] = platform;
    cat[28] = 0x55;
    cat[29] = 0xAA;
    cat[32] = 0x88; // default entry: bootable
    cat[33] = 0x00; // no emulation
    cat
}

fn write_iso(dir: &std::path::Path, name: &str, iso: &[u8]) -> std::path::PathBuf {
    let path = dir.join(name);
    std::fs::write(&path, iso).unwrap();
    path
}

#[test]
fn el_torito_efi_default_entry_is_uefi_bootable() {
    let dir = tempfile::tempdir().unwrap();
    let path = write_iso(
        dir.path(),
        "efi-default.iso",
        &build_iso_with_catalog(&catalog_with_default_entry(0xEF)),
    );
    let info = analyse_iso(&path).unwrap();
    assert!(info.is_uefi_bootable, "EFI default entry => UEFI bootable");
    assert!(
        !info.is_bios_bootable,
        "EFI default entry is not BIOS bootable"
    );
}

#[test]
fn el_torito_x86_default_entry_is_bios_only() {
    let dir = tempfile::tempdir().unwrap();
    let path = write_iso(
        dir.path(),
        "x86-default.iso",
        &build_iso_with_catalog(&catalog_with_default_entry(0x00)),
    );
    let info = analyse_iso(&path).unwrap();
    assert!(info.is_bios_bootable, "x86 default entry => BIOS bootable");
    assert!(
        !info.is_uefi_bootable,
        "x86-only catalog with no efi/boot files must not claim UEFI"
    );
}

/// Run-1 gap 2, STILL OPEN: an EFI boot entry behind a section header
/// is missed. Catalog layout: x86 validation entry + bootable x86
/// default entry, then a section header (0x91, platform 0xEF, 1 entry)
/// with a bootable EFI section entry (0x88). A correct parser reports
/// UEFI bootable; the current `read_boot_catalog` only looks at the
/// default entry, so this fails until section headers are parsed.
/// Un-ignore this test when the fix lands.
#[test]
#[ignore = "run-1 gap still open: El Torito section-header entries are not parsed (iso.rs read_boot_catalog)"]
fn el_torito_section_header_efi_entry_is_detected() {
    let dir = tempfile::tempdir().unwrap();
    let mut cat = catalog_with_default_entry(0x00); // x86 default entry
                                                    // Section header at offset 64: 0x91 = section header (not last),
                                                    // platform 0xEF (EFI), 1 entry in this section.
    cat[64] = 0x91;
    cat[65] = 0xEF;
    cat[66..68].copy_from_slice(&1u16.to_le_bytes());
    // Section entry at offset 96: 0x88 = bootable, no emulation.
    cat[96] = 0x88;
    cat[97] = 0x00;
    let path = write_iso(dir.path(), "efi-section.iso", &build_iso_with_catalog(&cat));
    let info = analyse_iso(&path).unwrap();
    assert!(info.is_bios_bootable, "x86 default entry still seen");
    assert!(
        info.is_uefi_bootable,
        "EFI entry behind a section header must be detected"
    );
}

#[test]
fn el_torito_bad_validation_entry_is_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let mut cat = catalog_with_default_entry(0xEF);
    cat[0] = 0x02; // not a validation entry
    let path = write_iso(dir.path(), "bad-catalog.iso", &build_iso_with_catalog(&cat));
    let err = analyse_iso(&path).unwrap_err();
    assert!(
        err.to_string().contains("El Torito"),
        "unexpected error: {err}"
    );
}

// ---------------------------------------------------------------------------
// UEFI:NTFS split
// ---------------------------------------------------------------------------

#[test]
fn uefi_ntfs_split_layout_esp_fat32_plus_ntfs_data() {
    let dir = tempfile::tempdir().unwrap();
    let path = make_img(dir.path(), "uefi-ntfs.img", 256 * 1024 * 1024);
    let split = write_uefi_ntfs_split(&path, "KalaBoot").unwrap();

    assert_eq!(split.esp_start_lba, 2048, "ESP at the 1 MiB boundary");
    assert_eq!(
        split.esp_sectors, UEFI_NTFS_ESP_SECTORS,
        "ESP is 64 MiB (131072 sectors)"
    );
    assert_eq!(
        split.data_start_lba,
        2048 + UEFI_NTFS_ESP_SECTORS,
        "data partition follows the ESP"
    );
    assert!(
        !split.data_ntfs_formatted,
        "NTFS data is laid out, NOT formatted here"
    );
    assert!(
        !split.bootloader_present,
        "UEFI:NTFS bootloader is not bundled"
    );

    // GPT entries: [ESP (EfiSystem), data (BasicData)].
    let entries = read_disk_bytes(&path, 2 * DISK_SECTOR, 32 * 512);
    let parsed = parse_gpt_entries(&entries, 128, 128);
    assert_eq!(parsed.len(), 2, "exactly two partitions");
    assert_eq!(
        parsed[0].type_guid, ESP_TYPE_GUID,
        "first partition is the ESP"
    );
    assert_eq!(parsed[0].first_lba, 2048);
    assert_eq!(parsed[0].last_lba, 2048 + UEFI_NTFS_ESP_SECTORS - 1);
    assert_eq!(parsed[0].name, "UEFI_NTFS");
    assert_eq!(
        parsed[1].type_guid, BASIC_DATA_TYPE_GUID,
        "second is NTFS data"
    );
    assert_eq!(parsed[1].first_lba, 2048 + UEFI_NTFS_ESP_SECTORS);
    assert_eq!(parsed[1].name, "KalaBoot");
    assert_eq!(
        find_esp_offset_gpt(&parsed, DISK_SECTOR),
        Some(2048 * DISK_SECTOR),
        "ESP offset lookup finds the split ESP"
    );

    // The ESP itself is a real FAT32 volume (boot sector signature).
    let esp_boot = read_disk_bytes(&path, 2048 * DISK_SECTOR, 512);
    assert_eq!(&esp_boot[82..90], b"FAT32   ", "ESP is FAT32");
    assert_eq!(esp_boot[510], 0x55);
    assert_eq!(esp_boot[511], 0xAA);

    // Protective MBR + primary header still valid on the split image.
    let pmbr = read_disk_sector(&path, 0);
    assert_eq!(pmbr[450], 0xEE);
    assert_eq!((pmbr[510], pmbr[511]), (0x55, 0xAA));
    let total_sectors = 256 * 1024 * 1024 / DISK_SECTOR;
    assert_gpt_header_valid(&read_disk_sector(&path, 1), 1, total_sectors - 1);
}

/// Run-1 gap 1, STILL OPEN: every GPT image gets the same fixed disk
/// GUID, so two KalaBoot sticks plugged in at once share a disk GUID
/// and can confuse the OS. This test pins the current (deterministic)
/// behaviour so the gap stays visible: two independent images must
/// currently have identical disk GUIDs. When random GUIDs are
/// implemented, flip this test to assert the GUIDs differ.
#[test]
fn disk_guid_is_fixed_across_writes() {
    let dir = tempfile::tempdir().unwrap();
    let a = make_img(dir.path(), "guid-a.img", 64 * 1024 * 1024);
    let b = make_img(dir.path(), "guid-b.img", 64 * 1024 * 1024);
    write_gpt(&a, GptPartitionKind::EfiSystem).unwrap();
    write_gpt(&b, GptPartitionKind::BasicData).unwrap();

    let guid_a = read_disk_sector(&a, 1)[64..80].to_vec();
    let guid_b = read_disk_sector(&b, 1)[64..80].to_vec();
    assert_eq!(
        guid_a, FIXED_DISK_GUID,
        "disk GUID is the fixed KALABOOT value"
    );
    assert_eq!(
        guid_a, guid_b,
        "two images share one disk GUID (gap 1, still open)"
    );
}
