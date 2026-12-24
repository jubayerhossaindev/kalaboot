//! Legacy BIOS tests — KalaBoot 60-agent run 2, Group 6, agent 9/10.
//!
//! Run-1 / 100-agent-run P0-র পুনঃযাচাই: সেক্টর 0-র প্রথম 446 বাইট
//! (MBR boot code) কে লেখে, কোন ISO মোডে লেখে, আর Syslinux/GRUB2
//! নির্বাচনের ফাঁকটা এখনো খোলা আছে কি না।
//!
//! যাচাইয়ের সারাংশ (বিস্তারিত: `docs/60-agents-run-2/group-6/legacy-bios.md`):
//! * প্রথম 446 বাইট লেখে একমাত্র `mbr::write_mbr_boot_code` —
//!   Rufus `ms-sys/br.c` + `mbr_*.h` টেমপ্লেটের 1:1 পোর্ট।
//! * প্রোডাকশনে এর একটাই কলার: `iso_mode.rs:184`, সবসময়
//!   `MbrKind::Win7` — Rufus-এর `windows_mbr:` fallback শাখা।
//! * Syslinux/GRUB2/Grub4DOS/ISOLINUX টেমপ্লেট আছে, আর
//!   `analyze_mbr` সেগুলো শনাক্তও করে — কিন্তু ISO থেকে
//!   bootloader শনাক্ত করার (`img_report` সমতুল্য) কোড নেই,
//!   `IsoInfo`-তে bootloader-kind ফিল্ড নেই। তাই Syslinux/GRUB2
//!   ISO-তেও Win7 MBR যায় — ফাঁকটা **এখনো খোলা**।
//! * GPT পথে protective-message MBR (`MBR_MSG_RUFUS`) লেখা হয়
//!   (`format/mod.rs`), তাই UEFI মোড এই P0-র বাইরে।
//!
//! সব টেস্ট temp ফাইল / in-memory বাফারে চলে — আসল ডিস্ক ছোঁয়া হয় না।

use kalaboot_core::iso::analyse_iso;
use kalaboot_core::iso_mode::{write_iso_mode, IsoModeOptions};
use kalaboot_core::mbr::{
    analyze_mbr, write_mbr_boot_code, MbrKind, MBR_GRUB, MBR_GRUB2, MBR_SYSLINUX, MBR_WIN7,
};
use kalaboot_core::Disk;
use std::io::Cursor;
use std::sync::atomic::AtomicBool;

/// 1. টেমপ্লেটের বাইট আছে — Rufus `ms-sys` টেমপ্লেটগুলো byte-for-byte
///    পোর্ট করা: 16 `MbrKind`-এর প্রতিটার টেমপ্লেট আছে, দৈর্ঘ্য ঠিক, আর
///    প্রথম বাইটগুলো শূন্য নয় (অর্থাৎ আসল boot code, খালি জায়গা নয়)।
///    Syslinux / GRUB2 / Grub4DOS — যাদের নির্বাচনই ফাঁক — তাদের
///    টেমপ্লেটও আছে, শুধু ISO মোডে সেগুলো বাছা হয় না।
#[test]
fn legacy_bios_templates_present() {
    let cases: [(MbrKind, usize); 16] = [
        (MbrKind::Dos, 440),
        (MbrKind::DosF2, 440),
        (MbrKind::Win95b, 218),
        (MbrKind::Mbr2000, 440),
        (MbrKind::Vista, 440),
        (MbrKind::Win7, 440),
        (MbrKind::Rufus, 440),
        (MbrKind::ProtectiveMessage, 432),
        (MbrKind::ReactOs, 267),
        (MbrKind::Grub4Dos, 423),
        (MbrKind::Grub2, 432),
        (MbrKind::Kolibri, 440),
        (MbrKind::Syslinux, 440),
        (MbrKind::SyslinuxGpt, 440),
        (MbrKind::Isolinux, 300),
        (MbrKind::Zero, 446),
    ];
    for (kind, len) in cases {
        let template = kind.template().expect("every kind has a template");
        assert_eq!(template.len(), len, "{kind:?}: template length");
        // Zero ছাড়া বাকি সব টেমপ্লেটে আসল boot code থাকতে হবে।
        if kind != MbrKind::Zero {
            assert!(
                template.iter().any(|&b| b != 0),
                "{kind:?}: template must not be all zeroes"
            );
            assert_ne!(
                template[0], 0,
                "{kind:?}: first opcode byte must be non-zero"
            );
        }
    }
    // ফাঁক-সংশ্লিষ্ট তিন টেমপ্লেট আলাদা, Win7-এর উপনাম নয়।
    assert_ne!(MBR_SYSLINUX[..], MBR_WIN7[..]);
    assert_ne!(MBR_GRUB2[..], MBR_WIN7[..]);
    assert_ne!(MBR_GRUB[..], MBR_WIN7[..]);
    assert_ne!(MBR_SYSLINUX[..], MBR_GRUB2[..]);
}

/// 2. Boot signature 0x55AA — লেখার পর সেক্টরের 0x1FE-তে `0x55AA`
///    থাকতে হবে; না লিখলে (খালি সেক্টর) থাকবে না। লেখা যায় এমন 14
///    kind-এর প্রতিটার জন্য যাচাই।
#[test]
fn legacy_bios_boot_signature_55aa() {
    let blank = vec![0u8; 512];
    assert_ne!((blank[510], blank[511]), (0x55, 0xAA));
    assert_eq!(analyze_mbr(&blank), Some("Zeroed"));

    for kind in [
        MbrKind::Dos,
        MbrKind::Win95b,
        MbrKind::Mbr2000,
        MbrKind::Vista,
        MbrKind::Win7,
        MbrKind::Rufus,
        MbrKind::ProtectiveMessage,
        MbrKind::ReactOs,
        MbrKind::Grub4Dos,
        MbrKind::Grub2,
        MbrKind::Kolibri,
        MbrKind::Syslinux,
        MbrKind::SyslinuxGpt,
        MbrKind::Zero,
    ] {
        let mut buf = Cursor::new(vec![0u8; 512]);
        write_mbr_boot_code(&mut buf, kind).unwrap();
        let img = buf.into_inner();
        assert_eq!(
            (img[510], img[511]),
            (0x55, 0xAA),
            "{kind:?}: bootmark 0x55AA missing at 0x1FE"
        );
        assert_eq!(img[0x1FE], 0x55, "{kind:?}");
        assert_eq!(img[0x1FF], 0xAA, "{kind:?}");
    }
}

/// 3. Boot-code অঞ্চল লেখার পর শূন্য নয় — শূন্য দিয়ে ভরা সেক্টরে
///    লিখলে 0..446 অঞ্চলে আসল code বসে (Win7, Syslinux, GRUB2);
///    পার্টিশন টেবিল (446..510) ও disk signature (440..443) ছোঁয়া
///    হয় না। এটাই P0-র মূল কথা: আগে এই 446 বাইট শূন্য থাকত, BIOS
///    সেক্টর 0 execute করে কিছুই পেত না।
#[test]
fn legacy_bios_boot_code_region_nonzero_after_write() {
    for kind in [MbrKind::Win7, MbrKind::Syslinux, MbrKind::Grub2] {
        let mut buf = Cursor::new(vec![0xA5u8; 512]);
        write_mbr_boot_code(&mut buf, kind).unwrap();
        let img = buf.into_inner();
        // 0..446-তে boot code আছে — শূন্য নয়।
        assert!(
            img[..446].iter().any(|&b| b != 0),
            "{kind:?}: boot-code region must be non-zero after write"
        );
        let template = kind.template().unwrap();
        assert_eq!(&img[..template.len()], template, "{kind:?}");
        // পার্টিশন টেবিল (446..510) untouched।
        assert!(
            img[446..510].iter().all(|&b| b == 0xA5),
            "{kind:?}: partition table touched"
        );
        // Disk signature (440..443) untouched (Zero ছাড়া)।
        assert_eq!(&img[440..444], &[0xA5; 4], "{kind:?}: signature touched");
    }
    // শূন্য-ভরা সেক্টর থেকে শুরু করলেও একই কথা: code অঞ্চল শূন্য নয়।
    let mut buf = Cursor::new(vec![0u8; 512]);
    write_mbr_boot_code(&mut buf, MbrKind::Win7).unwrap();
    let img = buf.into_inner();
    assert!(img[..440].iter().any(|&b| b != 0));
    assert_eq!(&img[..440], &MBR_WIN7);
}

/// 4. Fallback আচরণ নথিভুক্ত — ISO মোডে BIOS-only ISO-তে সেক্টর 0-তে
///    সবসময় Win7 MBR যায় (Rufus `format.c` `windows_mbr:` fallback)।
///    এটা end-to-end পিন করা: BIOS-only ISO বানিয়ে `write_iso_mode`
///    চালালে সেক্টর 0 `MBR_WIN7`-এর সঙ্গে byte-for-byte মেলে।
///
/// ⚠ খোলা ফাঁক: এই ISO-তে Syslinux/GRUB2 থাকলেও একই Win7 MBR
/// যেত — ISO bootloader detection (`img_report` সমতুল্য) এখনো
/// নেই, `IsoInfo`-তে bootloader-kind ফিল্ড নেই। এই টেস্ট পাস
/// করা মানেই fallback-টা ইচ্ছাকৃতভাবে পিন করা, ফাঁকটা বন্ধ
/// হওয়া নয়; detection এলে এই টেস্ট বদলাতে হবে।
#[test]
fn legacy_bios_fallback_win7_for_all_bios_isos() {
    let dir = tempfile::tempdir().unwrap();
    let iso = dir.path().join("bios-only.iso");
    std::fs::write(&iso, build_bios_only_iso()).unwrap();
    let info = analyse_iso(&iso).unwrap();
    assert!(info.is_bios_bootable);
    assert!(!info.is_uefi_bootable, "EFI dir must be absent");

    let target = dir.path().join("target.img");
    {
        let f = std::fs::File::create(&target).unwrap();
        f.set_len(128 * 1024 * 1024).unwrap();
    }
    let disk = Disk {
        index: 99,
        name: target.to_string_lossy().into_owned(), // absolute → test hook
        size_bytes: 0,
        serial: "TEST".to_string(),
        removable: true,
        is_system: false,
        drive_letter: None,
        bus_type: "USB".to_string(),
    };
    let cancel = AtomicBool::new(false);
    write_iso_mode(
        &iso,
        &disk,
        &IsoModeOptions::default(),
        &mut |_| {},
        &cancel,
    )
    .unwrap();

    let image = std::fs::read(&target).unwrap();
    let sector = &image[..512];
    assert_eq!(
        &sector[..440],
        &MBR_WIN7,
        "BIOS ISO fallback must be the Windows 7 MBR (Rufus windows_mbr:)"
    );
    assert_eq!((sector[510], sector[511]), (0x55, 0xAA));
    assert_eq!(analyze_mbr(sector), Some("Windows 7"));
    assert_eq!(sector[446], 0x80, "active flag must be set");
}

/// 5. Syslinux/GRUB2 detection আছে, নির্বাচন নেই — `analyze_mbr`
///    Syslinux, GRUB 2.0 ও Grub4DOS সেক্টর শনাক্ত করে (টেমপ্লেট +
///    detection দুটোই তৈরি), কিন্তু ISO মোডে সেগুলো বাছার কোনো
///    পথ নেই: `analyse_iso` শুধু BIOS/UEFI/Windows জানায়,
///    bootloader-kind জানায় না। তাই এই টেস্ট detection-টা পিন করে
///    আর ফাঁকটা নথিভুক্ত করে — detection থাকলেই selection হয় না।
#[test]
fn legacy_bios_syslinux_grub_detection_exists_but_no_iso_selection() {
    let cases = [
        (&MBR_SYSLINUX[..], "Syslinux"),
        (&MBR_GRUB2[..], "Grub 2.0"),
        (&MBR_GRUB[..], "Grub4DOS"),
    ];
    for (template, expected) in cases {
        // Detection: টেমপ্লেট + bootmark থাকলে শনাক্ত হয়।
        let mut img = vec![0u8; 512];
        img[..template.len()].copy_from_slice(template);
        img[510] = 0x55;
        img[511] = 0xAA;
        assert_eq!(analyze_mbr(&img), Some(expected), "{expected}");
        // Selection: এই টেমপ্লেটগুলো Win7-এর সঙ্গে মেলে না — ISO
        // মোড আজ এগুলোর কোনোটাই লিখতে পারে না, শুধু Win7 লেখে।
        assert_ne!(&img[..template.len()], &MBR_WIN7[..template.len()]);
        // লেখার পথও আছে (write_mbr_boot_code) — শুধু কলার নেই।
        let mut buf = Cursor::new(vec![0u8; 512]);
        let kind = match expected {
            "Syslinux" => MbrKind::Syslinux,
            "Grub 2.0" => MbrKind::Grub2,
            _ => MbrKind::Grub4Dos,
        };
        write_mbr_boot_code(&mut buf, kind).unwrap();
        assert_eq!(analyze_mbr(&buf.into_inner()), Some(expected));
    }
    // ISO বিশ্লেষণে bootloader-kind নেই: BIOS-only ISO-তেও শুধু
    // BIOS/UEFI/Windows ফ্ল্যাগই ফেরে — selection-এর ইনপুট নেই।
    let dir = tempfile::tempdir().unwrap();
    let iso = dir.path().join("bios-only.iso");
    std::fs::write(&iso, build_bios_only_iso()).unwrap();
    let info = analyse_iso(&iso).unwrap();
    assert!(info.is_bios_bootable);
    assert!(!info.is_uefi_bootable);
    // `IsoInfo`-তে syslinux/grub-সংক্রান্ত কোনো ফিল্ড নেই — এটা
    // struct-এর সংজ্ঞার সত্য (compile-time); এখানে নথিভুক্ত রইল।
}

// --- helpers ---------------------------------------------------------------

const SECTOR_SIZE: usize = 2048;

/// ন্যূনতম BIOS-only ISO: PVD (16) + El Torito (17) + terminator (18)
/// boot catalog (19) + root dir (20, শুধু SETUP.EXE;1) + ফাইল (21)।
/// EFI ডিরেক্টরি নেই, তাই `is_uefi_bootable == false`।
fn build_bios_only_iso() -> Vec<u8> {
    let mut iso = vec![0u8; 26 * SECTOR_SIZE];

    let pvd = &mut iso[16 * SECTOR_SIZE..17 * SECTOR_SIZE];
    pvd[0] = 1;
    pvd[1..6].copy_from_slice(b"CD001");
    pvd[6] = 1;
    pvd[8..24].copy_from_slice(b"KALABOOT-TEST   ");
    pvd[40..47].copy_from_slice(b"TESTVOL");
    let root = dir_record(&[0x00], 20, SECTOR_SIZE as u32, true);
    pvd[156..156 + root.len()].copy_from_slice(&root);

    let brvd = &mut iso[17 * SECTOR_SIZE..18 * SECTOR_SIZE];
    brvd[0] = 0;
    brvd[1..6].copy_from_slice(b"CD001");
    brvd[6] = 1;
    brvd[7..30].copy_from_slice(b"EL TORITO SPECIFICATION");
    brvd[0x47..0x4b].copy_from_slice(&19u32.to_le_bytes());

    iso[18 * SECTOR_SIZE] = 255;
    iso[18 * SECTOR_SIZE + 1..18 * SECTOR_SIZE + 6].copy_from_slice(b"CD001");

    let cat = &mut iso[19 * SECTOR_SIZE..20 * SECTOR_SIZE];
    cat[0] = 0x01; // validation entry
    cat[1] = 0x00; // platform: x86
    cat[28] = 0x55;
    cat[29] = 0xAA;
    cat[32] = 0x88; // default entry: bootable
    cat[33] = 0x00; // media type: no emulation

    write_dir(&mut iso, 20, &[dir_record(b"SETUP.EXE;1", 21, 4, false)]);
    iso
}

fn dir_record(name: &[u8], extent: u32, size: u32, is_dir: bool) -> Vec<u8> {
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

fn write_dir(iso: &mut [u8], sector: usize, records: &[Vec<u8>]) {
    let base = sector * SECTOR_SIZE;
    let mut off = base;
    let dot = dir_record(&[0x00], sector as u32, SECTOR_SIZE as u32, true);
    let dotdot = dir_record(&[0x01], sector as u32, SECTOR_SIZE as u32, true);
    for rec in std::iter::once(&dot)
        .chain(std::iter::once(&dotdot))
        .chain(records.iter())
    {
        iso[off..off + rec.len()].copy_from_slice(rec);
        off += rec.len();
    }
}
