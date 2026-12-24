# Agent 9 — Legacy BIOS / MBR Boot পথের বিশ্লেষণ

তারিখ: 2026-12-24 | Group 6

## ১. Rufus-এ Legacy BIOS/MBR পথ (reference যাচাই)

- Rufus `src/drive.c`-এ `AnalyzeMBR()` — পরিচিত MBR শনাক্তকরণ (`known_mbr[]`): DOS/NT/95A, Windows 95B/98/ME, 2000/XP/2003, Vista, Win7, Rufus MBR, Syslinux, Isolinux, ReactOS, KolibriOS, Grub4DOS, Grub 2.0, Zeroed।
- MBR partition type টেবিল `src/mbr_types.h` (fdisk থেকে): 0x00 Empty, 0x0b/0x0c FAT32, 0x07 NTFS, 0x83 Linux ইত্যাদি।
- Boot পথ: MBR (sector 0, 0x55AA) → active পার্টিশনের PBR/VBR → bootloader (Syslinux/GRUB/BOOTMGR)।
- Rufus-এ target system: BIOS (or UEFI-CSM) বনাম UEFI (non-CSM)।

## ২. KalaBoot core-এ MBR অংশের যাচাই (কোড পড়ে)

| উপাদান | কোথায় | অবস্থা |
|---|---|---|
| MBR লেখা | `format/mod.rs` — `write_mbr(path, partition_type, bootable)` | ✅ এক পার্টিশন, LBA 2048 (1 MiB aligned), entry offset 446, CHS clamped (0xFF), 0x55AA signature, bootable → 0x80 active flag |
| GPT + protective MBR | `format/mod.rs` — `write_gpt()` / `write_gpt_partitions()` | ✅ protective MBR type 0xEE, primary+backup header, 128 entry |
| MBR শনাক্তকরণ (AnalyzeMBR-এর port) | — | ❌ **নেই** — `known_mbr[]`-এর মতো MBR ধরন শনাক্তকরণ core-এ পাওয়া যায়নি |
| PBR লেখা/যাচাই | `format_ext.rs` — `PbrBootType` (Standard/FreeDos/ReactOs/KolibriOs/BootMgr), `is_fat16_fs`/`is_fat32_fs`/`is_ntfs_fs`, `pbr_precheck` | ✅ pure core বাস্তবায়িত |
| MBR/GPT মোছা | `format_ext.rs` — `ClearMBRGPT` core (কোন সেক্টর zero করা হয়) | ✅ |
| Syslinux boot | `syslinux.rs` — version detect, boot sector check, ADV, `ldlinux.sys` | ✅ |
| GRUB শনাক্তকরণ | `iso_ext.rs` — `grub_version_from_buffer`, `grub_filesystems_from_buffer` | ✅ |
| Bootable MBR code (Rufus MBR / Syslinux MBR বাইনারি) | — | ⚠️ **যাচাই হয়নি** — `write_mbr` শুধু পার্টিশন টেবিল লেখে, boot code (sector 0-এর প্রথম 446 বাইট) শূন্য থাকে; আসল boot code কোথায় লেখা হয়, তা এই রানে খুঁজে পাওয়া যায়নি — **ফাঁক** |

## ৩. Legacy BIOS boot পথ (KalaBoot-এ যেভাবে কাজ করার কথা)

```
BIOS → MBR sector 0 (0x55AA যাচাই) → active পার্টিশন (0x80)
  → PBR/VBR (FAT32/NTFS boot sector) → bootloader:
      • Syslinux/Isolinux (ldlinux.sys) — Linux ISO
      • BOOTMGR / bootmgr — Windows ISO (BIOS target)
      • GRUB2 / Grub4DOS — কিছু Linux ISO
  → OS kernel / Windows Setup
```

**শর্ত:** MBR + BIOS target-এ ISO mode-এ Syslinux/GRUB ফাইলগুলো ISO থেকে কপি করতে হয় এবং PBR লিখতে হয়; DD mode-এ ISO-র নিজের MBR-ই কপি হয় (ISO-তে El Torito BIOS boot থাকলে)।

## ৪. ফাঁক ও ঝুঁকি

1. **`AnalyzeMBR`-এর port নেই** — ব্যবহারকারীর USB-তে আগে কী MBR ছিল, তা দেখানো/যাচাই করা যায় না। Rufus লগে এটা দেখায় ("…has a Rufus Master Boot Record")।
2. **Boot code লেখার পথ অস্পষ্ট** — `write_mbr` পার্টিশন টেবিল লেখে, কিন্তু 446 বাইটের boot code (Rufus MBR / Syslinux MBR) কে লেখে, তা খুঁজে পাওয়া যায়নি। এটা না থাকলে MBR+BIOS USB boot করবে না — **v1.0-এর আগে অবশ্যই যাচাই করতে হবে।**
3. **CSM-এর উপর নির্ভরতা:** আধুনিক PC-তে CSM বন্ধ/নেই — Legacy BIOS USB শুধু পুরনো মেশিনে কাজ করবে; UI-তে MBR+BIOS নির্বাচন করলে এটা জানানো উচিত।

## ৫. বাকি

- [ ] Boot code লেখার পথ খুঁজে বের করা (`iso_mode.rs`/`format_ext.rs`/`drive_ext.rs` গভীরভাবে) — না থাকলে বাস্তবায়নের তালিকায় যোগ করা।
- [ ] `AnalyzeMBR` port (MBR ধরন শনাক্তকরণ + লগ) — ছোট কাজ, pure bytes।
- [ ] VM-এ Legacy BIOS boot পরীক্ষা (SeaBIOS/CSM আছে এমন VM) — real-disk write নয়, VM disk image-এ।
