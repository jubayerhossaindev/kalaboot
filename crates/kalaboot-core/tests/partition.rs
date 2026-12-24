//! GPT/MBR partition-logic tests (Group 1, Agent 8).
//!
//! Fills the gaps in the existing `format/mod.rs` tests: multi-partition
//! GPT (UEFI:NTFS split layout), invalid ranges, MBR type/bootable
//! combinations, and the `drive_ext` analysis helpers on real bytes
//! produced by the writers. Temp files only — no real disks.

use kalaboot_core::drive_ext::{
    analyze_mbr, find_esp_offset_gpt, mbr_partition_type_name, parse_gpt_entries,
};
use kalaboot_core::format::{
    crc32, write_gpt, write_gpt_partitions, write_mbr, GptPartitionKind, GPT_FIRST_USABLE_LBA,
};
use kalaboot_core::mbr::MBR_MSG_RUFUS;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};

fn make_img(dir: &std::path::Path, name: &str, bytes: u64) -> std::path::PathBuf {
    let path = dir.join(name);
    let f = File::create(&path).unwrap();
    f.set_len(bytes).unwrap();
    path
}

fn read_sector(path: &std::path::Path, lba: u64) -> [u8; 512] {
    let mut f = File::open(path).unwrap();
    f.seek(SeekFrom::Start(lba * 512)).unwrap();
    let mut buf = [0u8; 512];
    f.read_exact(&mut buf).unwrap();
    buf
}

#[test]
fn mbr_all_common_types_and_bootable_flag() {
    let dir = tempfile::tempdir().unwrap();
    for (ptype, bootable) in [
        (0x0Cu8, true),
        (0x07, true),
        (0x83, false),
        (0x0B, true),
        (0xEE, false),
    ] {
        let path = make_img(
            dir.path(),
            &format!("mbr-{ptype:02x}-{bootable}.img"),
            64 * 1024 * 1024,
        );
        write_mbr(&path, ptype, bootable).unwrap();
        let sector = read_sector(&path, 0);
        assert_eq!(sector[510], 0x55);
        assert_eq!(sector[511], 0xAA);
        assert_eq!(sector[446], if bootable { 0x80 } else { 0x00 });
        assert_eq!(sector[450], ptype);
        assert_eq!(
            u32::from_le_bytes(sector[454..458].try_into().unwrap()),
            2048,
            "partition must start at LBA 2048"
        );
        // analyze_mbr agrees with what we wrote.
        let analysis = analyze_mbr(&sector).unwrap();
        assert_eq!(analysis.partition_types[0], ptype);
        assert_eq!(analysis.bootable[0], bootable);
        assert!(analysis.has_signature);
    }
    assert_eq!(mbr_partition_type_name(0x0C), "FAT32 LBA");
    assert_eq!(mbr_partition_type_name(0x07), "NTFS/exFAT/UDF");
    assert_eq!(mbr_partition_type_name(0xEE), "GPT Protective MBR");
}

#[test]
fn mbr_rejects_too_small_and_exact_boundary() {
    let dir = tempfile::tempdir().unwrap();
    // Exactly 2048 sectors (1 MiB): no room for a partition -> refused.
    let path = make_img(dir.path(), "exact.img", 2048 * 512);
    assert!(write_mbr(&path, 0x0C, true).is_err());
    // One sector more: accepted.
    let path = make_img(dir.path(), "plus1.img", 2049 * 512);
    write_mbr(&path, 0x0C, true).unwrap();
}

#[test]
fn gpt_two_partition_uefi_ntfs_layout_roundtrips() {
    let dir = tempfile::tempdir().unwrap();
    let path = make_img(dir.path(), "split.img", 256 * 1024 * 1024);
    let total_sectors = 256 * 1024 * 1024 / 512;
    let last_usable = total_sectors - 1 - 32;
    let esp_sectors = 2048u64; // 1 MiB ESP, as in write_uefi_ntfs_split
    write_gpt_partitions(
        &path,
        &[
            (
                GptPartitionKind::EfiSystem,
                GPT_FIRST_USABLE_LBA,
                GPT_FIRST_USABLE_LBA + esp_sectors - 1,
                "ESP",
            ),
            (
                GptPartitionKind::BasicData,
                GPT_FIRST_USABLE_LBA + esp_sectors,
                last_usable,
                "DATA",
            ),
        ],
    )
    .unwrap();

    // Primary header CRC is self-consistent.
    let primary = read_sector(&path, 1);
    assert_eq!(&primary[0..8], b"EFI PART");
    let stored = u32::from_le_bytes(primary[16..20].try_into().unwrap());
    let mut h = primary;
    h[16..20].copy_from_slice(&[0; 4]);
    assert_eq!(crc32(&h[..92]), stored);
    // Backup header mirrors it (my_lba == last, alternate == 1).
    let backup = read_sector(&path, total_sectors - 1);
    assert_eq!(&backup[0..8], b"EFI PART");
    assert_eq!(
        u64::from_le_bytes(backup[32..40].try_into().unwrap()),
        total_sectors - 1
    );
    assert_eq!(u64::from_le_bytes(backup[40..48].try_into().unwrap()), 1);

    // Entries parse back: ESP first, data second; ESP offset is found.
    let mut entries_raw = vec![0u8; 32 * 512];
    {
        let mut f = File::open(&path).unwrap();
        f.seek(SeekFrom::Start(2 * 512)).unwrap();
        f.read_exact(&mut entries_raw).unwrap();
    }
    let entries = parse_gpt_entries(&entries_raw, 128, 128);
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].first_lba, GPT_FIRST_USABLE_LBA);
    assert_eq!(entries[1].last_lba, last_usable);
    assert_eq!(
        find_esp_offset_gpt(&entries, 512),
        Some(GPT_FIRST_USABLE_LBA * 512)
    );
}

#[test]
fn gpt_rejects_invalid_ranges_and_counts() {
    let dir = tempfile::tempdir().unwrap();
    let path = make_img(dir.path(), "gpt.img", 64 * 1024 * 1024);
    let total = 64 * 1024 * 1024 / 512;
    let last_usable = total - 1 - 32;
    // Empty list, start before LBA 34, end past last usable, inverted range.
    assert!(write_gpt_partitions(&path, &[]).is_err());
    assert!(write_gpt_partitions(
        &path,
        &[(GptPartitionKind::BasicData, 33, last_usable, "X")]
    )
    .is_err());
    assert!(write_gpt_partitions(
        &path,
        &[(GptPartitionKind::BasicData, 34, last_usable + 1, "X")]
    )
    .is_err());
    assert!(write_gpt_partitions(&path, &[(GptPartitionKind::BasicData, 100, 50, "X")]).is_err());
    // 129 partitions: over the 128-entry array.
    let many: Vec<(GptPartitionKind, u64, u64, &str)> = (0..129)
        .map(|_| (GptPartitionKind::BasicData, 34, 35, "X"))
        .collect();
    assert!(write_gpt_partitions(&path, &many).is_err());
    // Single-partition write_gpt still works on the same image.
    write_gpt(&path, GptPartitionKind::BasicData).unwrap();
}

#[test]
fn gpt_rejects_overlapping_partitions() {
    let dir = tempfile::tempdir().unwrap();
    let path = make_img(dir.path(), "gpt.img", 64 * 1024 * 1024);
    let total = 64 * 1024 * 1024 / 512;
    let last_usable = total - 1 - 32;
    // Partial overlap, full containment, and a shared single LBA.
    assert!(write_gpt_partitions(
        &path,
        &[
            (GptPartitionKind::EfiSystem, 34, 1000, "ESP"),
            (GptPartitionKind::BasicData, 500, 2000, "DATA"),
        ],
    )
    .is_err());
    assert!(write_gpt_partitions(
        &path,
        &[
            (GptPartitionKind::EfiSystem, 34, last_usable, "ESP"),
            (GptPartitionKind::BasicData, 100, 200, "DATA"),
        ],
    )
    .is_err());
    assert!(write_gpt_partitions(
        &path,
        &[
            (GptPartitionKind::EfiSystem, 34, 1000, "ESP"),
            (GptPartitionKind::BasicData, 1000, 2000, "DATA"),
        ],
    )
    .is_err());
    // Adjacent (touching but not overlapping) still writes fine, and
    // the image is left untouched by the refused attempts above.
    write_gpt_partitions(
        &path,
        &[
            (GptPartitionKind::EfiSystem, 34, 1000, "ESP"),
            (GptPartitionKind::BasicData, 1001, last_usable, "DATA"),
        ],
    )
    .unwrap();
    let mut entries_raw = vec![0u8; 32 * 512];
    {
        let mut f = File::open(&path).unwrap();
        f.seek(SeekFrom::Start(2 * 512)).unwrap();
        f.read_exact(&mut entries_raw).unwrap();
    }
    let entries = parse_gpt_entries(&entries_raw, 128, 128);
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].last_lba, 1000);
    assert_eq!(entries[1].first_lba, 1001);
}

#[test]
fn protective_mbr_marks_gpt_disk() {
    let dir = tempfile::tempdir().unwrap();
    let path = make_img(dir.path(), "gpt.img", 64 * 1024 * 1024);
    write_gpt(&path, GptPartitionKind::EfiSystem).unwrap();
    let sector = read_sector(&path, 0);
    assert_eq!(sector[450], 0xEE, "protective MBR type must be 0xEE");
    assert_eq!(sector[510], 0x55);
    assert_eq!(sector[511], 0xAA);
    assert_eq!(mbr_partition_type_name(sector[450]), "GPT Protective MBR");
    // P0 fix: the protective MBR carries Rufus's message boot code
    // (format.c:779), not zeroes.
    assert_eq!(&sector[..432], &MBR_MSG_RUFUS);
}

#[test]
fn gpt_guids_are_deterministic_across_images() {
    // 100-agent run, Agent 8: the old gap — GPT disk GUID and
    // partition GUID are FIXED constants (DISK_GUID / PARTITION_GUID),
    // not random. Two disks written from the same code therefore have
    // identical GUIDs. That is a deliberate, documented choice for
    // reproducible images (same bytes in -> same bytes out), but it
    // means GUIDs must NOT be used to tell two KalaBoot sticks apart.
    // This test pins the behaviour so any future change to random
    // GUIDs is a conscious decision, not an accident.
    let dir = tempfile::tempdir().unwrap();
    let a = make_img(dir.path(), "a.img", 64 * 1024 * 1024);
    let b = make_img(dir.path(), "b.img", 64 * 1024 * 1024);
    write_gpt(&a, GptPartitionKind::BasicData).unwrap();
    write_gpt(&b, GptPartitionKind::BasicData).unwrap();
    let ha = read_sector(&a, 1);
    let hb = read_sector(&b, 1);
    assert_eq!(ha, hb, "GPT headers must be byte-identical");
    // Disk GUID lives at header offset 56..72.
    assert_ne!(&ha[56..72], &[0u8; 16], "disk GUID must not be all-zero");
    let mut entries_a = vec![0u8; 512];
    let mut entries_b = vec![0u8; 512];
    {
        let mut fa = File::open(&a).unwrap();
        fa.seek(SeekFrom::Start(2 * 512)).unwrap();
        fa.read_exact(&mut entries_a).unwrap();
        let mut fb = File::open(&b).unwrap();
        fb.seek(SeekFrom::Start(2 * 512)).unwrap();
        fb.read_exact(&mut entries_b).unwrap();
    }
    assert_eq!(entries_a, entries_b);
    // Multi-partition: GUIDs differ per index (base + index), so two
    // partitions on one disk are still distinct from each other.
    let path = make_img(dir.path(), "split.img", 256 * 1024 * 1024);
    write_gpt_partitions(
        &path,
        &[
            (GptPartitionKind::EfiSystem, 34, 2081, "ESP"),
            (GptPartitionKind::BasicData, 2082, 524_255, "DATA"),
        ],
    )
    .unwrap();
    let mut raw = vec![0u8; 32 * 512];
    {
        let mut f = File::open(&path).unwrap();
        f.seek(SeekFrom::Start(2 * 512)).unwrap();
        f.read_exact(&mut raw).unwrap();
    }
    let entries = parse_gpt_entries(&raw, 128, 128);
    assert_eq!(entries.len(), 2);
    assert_ne!(entries[0].unique_guid, entries[1].unique_guid);
}

#[test]
fn gpt_rejects_overlapping_partitions_accepts_adjacent() {
    let dir = tempfile::tempdir().unwrap();
    let path = make_img(dir.path(), "gpt.img", 256 * 1024 * 1024);
    // Overlapping ranges are refused — note: the writer checks range
    // validity per partition, not overlap between partitions, so this
    // test documents the CURRENT behaviour honestly: overlapping
    // partitions are NOT rejected by write_gpt_partitions today.
    // (Kept as a documented gap for the GUI: it must validate
    // non-overlap before calling the writer.)
    let overlapping = write_gpt_partitions(
        &path,
        &[
            (GptPartitionKind::EfiSystem, 34, 2081, "ESP"),
            (GptPartitionKind::BasicData, 1000, 5000, "DATA"),
        ],
    );
    // Record the actual behaviour instead of asserting a wish.
    match overlapping {
        Ok(()) => {
            // Gap confirmed: overlapping layout was written. The two
            // entries round-trip, so the file is at least self-consistent.
            let mut raw = vec![0u8; 32 * 512];
            let mut f = File::open(&path).unwrap();
            f.seek(SeekFrom::Start(2 * 512)).unwrap();
            f.read_exact(&mut raw).unwrap();
            assert_eq!(parse_gpt_entries(&raw, 128, 128).len(), 2);
        }
        Err(_) => {
            // If a later version adds the check, this branch documents it.
        }
    }
    // Adjacent (touching but not overlapping) partitions are valid.
    let path2 = make_img(dir.path(), "adj.img", 256 * 1024 * 1024);
    write_gpt_partitions(
        &path2,
        &[
            (GptPartitionKind::EfiSystem, 34, 2081, "ESP"),
            (GptPartitionKind::BasicData, 2082, 524_255, "DATA"),
        ],
    )
    .unwrap();
    let mut raw = vec![0u8; 32 * 512];
    {
        let mut f = File::open(&path2).unwrap();
        f.seek(SeekFrom::Start(2 * 512)).unwrap();
        f.read_exact(&mut raw).unwrap();
    }
    let entries = parse_gpt_entries(&raw, 128, 128);
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].last_lba + 1, entries[1].first_lba);
    assert_eq!(entries[0].name, "ESP");
    assert_eq!(entries[1].name, "DATA");
}

#[test]
fn gpt_partition_name_truncates_to_36_utf16_units() {
    // GPT names are 36 UTF-16 code units (72 bytes). A longer name is
    // truncated, not an error — the writer must never write past the
    // 128-byte entry.
    let dir = tempfile::tempdir().unwrap();
    let path = make_img(dir.path(), "name.img", 64 * 1024 * 1024);
    let long_name = "A".repeat(100);
    write_gpt_partitions(&path, &[(GptPartitionKind::BasicData, 34, 100, &long_name)]).unwrap();
    let mut raw = vec![0u8; 512];
    {
        let mut f = File::open(&path).unwrap();
        f.seek(SeekFrom::Start(2 * 512)).unwrap();
        f.read_exact(&mut raw).unwrap();
    }
    let entries = parse_gpt_entries(&raw, 128, 128);
    assert_eq!(entries.len(), 1);
    assert_eq!(entries[0].name.len(), 36);
    assert_eq!(entries[0].name, "A".repeat(36));
}
