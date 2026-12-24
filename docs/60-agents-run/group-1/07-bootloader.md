# Agent 7 — Bootloader Handling (বুটলোডার)

**তারিখ:** 2026-12-24 · **Group 1** · কোড: `crates/kalaboot-core/src/syslinux.rs`,
`src/dos.rs`, `src/iso_mode.rs`, `src/drive_ext.rs`, `src/format/mod.rs`
· Reference: `~/workspace/kalaboot-reference/rufus/src/` (`syslinux/`,
`ms-sys/`, `drive.c`, `iso.c`)

## ১. Bootloader-এর তিনটি পথ (Rufus-এ যেমন, KalaBoot-এ তেমন)

| পথ | কখন | KalaBoot-এর অবস্থা |
|---|---|---|
| **UEFI** — ISO থেকে `EFI/BOOT/BOOTX64.EFI` কপি | Windows/Linux UEFI ISO | ✅ `iso_mode.rs` FAT32-এ লেখে ও পড়ে যাচাই করে (টেস্টে `EFI/BOOT/BOOTX64.EFI` রাউন্ডট্রিপ আছে) |
| **UEFI:NTFS** — ছোট FAT32 ESP + NTFS ডেটা পার্টিশন | `install.wim` > 4 GiB | ⚠️ লেআউট আছে (`write_uefi_ntfs_split`), কিন্তু **`uefi-ntfs.img` bootloader blob বান্ডল নেই** — `bootloader_present == false` সৎভাবে জানানো হয়; blob ছাড়া এই পথ বুট করবে না |
| **BIOS** — Syslinux / GRUB / MS-DOS | Linux live USB, FreeDOS | ⚠️ আংশিক (নিচে দেখুন) |

## ২. Syslinux (`syslinux.rs`, ৩৮১ লাইন) — যাচাই করা হয়েছে

- `get_syslinux_version` — `SYS`/`ISO` + `LINUX major.minor` স্ক্যান,
  extra-version string sanitize (`<> :|*?\/` → `_`)।
- `check_bootsect` — boot sector যাচাই (Rufus `syslinux_check_bootsect`)।
- `reset_adv` — ADV (Additional Data Vector) শূন্য করা।
- `sectors_for_file`, `cluster_chain_to_sectors` — ldlinux-এর
  সেক্টর-স্থাপন গণিত।
- `InstallPlan` / `use_v5` — v5+ বনাম v6 ldlinux সেটের সিদ্ধান্ত;
  `LDLINUX_FILES = ["ldlinux.sys", "ldlinux.bss", "ldlinux.c32"]`।
- **ফাঁক:** embedded `ldlinux.sys` / `ldlinux.bss` বাইনারি **নেই**
  (ইচ্ছাকৃতভাবে বাদ — data embedding বাদ দেওয়া হয়েছে)। তাই আসল
  Syslinux ইনস্টল এখনো সম্ভব নয়; শুধু pure logic পোর্ট করা।
  বাইনারি কোথা থেকে আসবে (Rufus রিসোর্স থেকে GPL অনুযায়ী নেওয়া
  নাকি syslinux অফিসিয়াল বিল্ড) — সিদ্ধান্ত বাকি।

## ৩. GRUB

- Rufus reference-এ GRUB MBR আছে: `src/ms-sys/inc/mbr_grub.h`,
  `mbr_grub2.h`; `drive.c`-এ `first_partition_offset` GRUB2-এর জন্য
  দ্বিগুণ করা হয় — KalaBoot-এ সেই গণিত `drive_ext.rs:180`-এ পোর্ট করা।
- **কিন্তু:** KalaBoot-ে GRUB ইনস্টল করার কোড (core.img লেখা,
  `grub-install` সমতুল্য) **নেই**। Linux ISO-গুলো সাধারণত নিজেদের
  bootloader (GRUB EFI বা isolinux) ISO-র ভেতরে নিয়ে আসে, তাই
  DD/ISO মোডে সেটা কপি হয়ে যায় — GRUB আলাদা করে ইনস্টল করার
  দরকার পড়ে না। BIOS-বুট করা Linux ISO-র জন্য এটা যথেষ্ট কিনা,
  VM-এ বুট-টেস্ট করে যাচাই বাকি।

## ৪. MS-DOS / FreeDOS (`dos.rs`, ৬২৬ লাইন)

- `patch_command_com`, `patch_io_sys` — DOS বুট ফাইলে প্যাচ।
- `extract_fat_entry`, `parse_dir_entry`, `decode_83_name` —
  FAT ডিরেক্টরি পড়া।
- `set_dos_locale` — কীবোর্ড লেআউট/কোডপেজ (MS-DOS বনাম FreeDOS)।
- DOS বুট ফাইলগুলো (IO.SYS ইত্যাদি) কোথা থেকে আসবে — Syslinux-এর
  মতোই payload প্রশ্ন বাকি।

## ৫. Secure Boot-এর সঙ্গে সম্পর্ক (Agent 6-এর সঙ্গে মিল)

- UEFI bootloader স্বাক্ষরিত কিনা যাচাই: `secureboot.rs`-এর
  `is_bootloader_revoked` — স্বাক্ষরহীন/প্রত্য্যাহৃত bootloader-এ
  Secure Boot চালু PC বুট করবে না। লেখার আগে এই যাচাই UI-তে
  দেখানো বাকি।

## ৬. বাকি (পরের ধাপ)

- [ ] `uefi-ntfs.img` blob-এর উৎস ও লাইসেন্স সিদ্ধান্ত (Rufus GPLv3
      রিসোর্স — ১:১ পোর্টের আওতায় নেওয়া যায় কিনা)।
- [ ] ldlinux payload-এর উৎস সিদ্ধান্ত।
- [ ] VM বুট-টেস্ট: UEFI Windows ISO, BIOS Linux ISO — প্রতিটা পথে
      আসল বুট হয় কিনা।
- [ ] GRUB BIOS ইনস্টল আদৌ দরকার কিনা — VM টেস্টের ফলের উপর সিদ্ধান্ত।
