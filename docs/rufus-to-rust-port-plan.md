# KalaBoot — Rufus থেকে Rust-এ 1:1 পোর্ট প্ল্যান

**তারিখ:** 2026-12-24
**অবস্থা:** প্ল্যান / ম্যাপিং নথি — এখনো কোনো পোর্ট করা কোড লেখা হয়নি
**সিদ্ধান্ত (ব্যবহারকারী, 2026-12-24):** KalaBoot হবে Rufus source code-এর **1:1 পোর্ট Rust-এ, GPLv3 লাইসেন্সে open source** হিসেবে প্রকাশিত। এই সিদ্ধান্ত আগের **clean-room নিয়মকে বদলে দিয়েছে** — এখন আর clean-room নয়, সরাসরি পোর্ট।
**ভিত্তি:** Phase 10 PRD Draft (`docs/phase-10-prd-draft.md`, ৪০টি FR, Rufus behaviour mapping) ও Phase 4 Planning and Budget (`docs/phase-4-planning-and-budget.md`, canonical Phase 5–99 plan, বাজেট ০ টাকা)।

> **"1:1 পোর্ট" মানে কী — এটা আগে পরিষ্কার করে নেওয়া দরকার:**
> 1:1 মানে **একই আচরণ, একই ফিচার, একই মডিউল কাঠামো, একই ফাংশনের কাজ** — লাইন-বাই-লাইন অক্ষরে অক্ষরে অনুবাদ নয়। C-র pointer, `goto`, macro, Win32 callback, `.rc` dialog resource — এগুলো Rust-এ হুবহু হয় না। তাই প্রতিটা C ফাইলের জন্য এই নথিতে তিনটে ভাগের একটায় ফেলা হয়েছে: **(ক) 1:1 পোর্টযোগ্য**, **(খ) Rust-ধাঁচে নতুন করে লেখা (idiomatic rewrite)** — একই আচরণ, Rust-এর মতো করে, **(গ) Rust replacement library** দিয়ে বদলানো। আচরণ 1:1 থাকবে, কোডের রূপ Rust-এর মতো হবে।
> এই নথি শুধু প্ল্যান — কোড পোর্ট করা এখানে শুরু হয়নি।

---

## ০. যাচাই করা তথ্য (2026-12-24)

| বিষয় | যাচাই করা ফল |
|---|---|
| Repo | https://github.com/pbatard/rufus — public, default branch `master` |
| HEAD commit | **`067e3d38`a4c96a122e6d7890faea751a982d010** — 2026-12-17, "[hash] add additional boundary checks for PE parsing" — **PRD-তে লেখা commit-এর সঙ্গে হুবহু মিলেছে** |
| Stars / forks / commit | 38,796 stars, 3,239 fork, 2,459 commit (PRD-র সময়কার সংখ্যা; যাচাইয়ের দিনে একই HEAD) |
| Release | 91 release; `src/Makefile.am`-এ version 4.16 হিসেবে ধরা হয়েছে (PRD §০.১) |
| মূল C ফাইল | `src/*.c` মোট **37,267 লাইন**; header (`.h`) সহ `src/*.c + *.h` মোট **46,691 লাইন** |
| মোট ফাইল (src + res) | 771টি ফাইল |
| লাইসেন্স ফাইল | `LICENSE.txt` — GNU GPL v3.0 (29 June 2007), FSF |
| Build system | Autotools (`configure.ac`, `Makefile.am`) + Visual Studio solution (`rufus.sln`) — MinGW-তে build হয় |

---

## ১. GPLv3 বাধ্যবাধকতা — পোর্ট শুরুর আগেই মানতে হবে

Rufus GPLv3-এর অধীনে। 1:1 পোর্ট মানেই KalaBoot একটি **derivative work** — তাই নিচেরগুলো বাধ্যতামূলক, ঐচ্ছিক নয়:

| # | বাধ্যবাধকতা | কী করতে হবে |
|---|---|---|
| 1.1 | **একই লাইসেন্স** | KalaBoot-কেও **GPLv3**-তে প্রকাশ করতে হবে। Proprietary, MIT, Apache — কোনোটাই চলবে না। Repo-র root-এ `LICENSE` (GPLv3-র সম্পূর্ণ পাঠ, Rufus-এর `LICENSE.txt`-এর মতো) রাখতে হবে। |
| 1.2 | **Copyright attribution** | প্রতিটা পোর্ট করা ফাইলের উপরে Rufus-এর আসল copyright নোটিশ রাখতে হবে — "Copyright © Pete Batard / Rufus authors" ধরনের মূল নোটিশ + "Ported to Rust for KalaBoot" লাইন যোগ করা। `src/license.h`-এর 798 লাইনের লাইসেন্স টেক্সট Rust-এ `LICENSE` ফাইল + About dialog-এ রাখতে হবে। |
| 1.3 | **Source publication** | Binary (`.exe`) বিতরণ করলে **সেই binary-র corresponding source-ও দিতে হবে** — GitHub-এ public repo-তেই source থাকবে, প্রতিটা release-এর সঙ্গে source tag/commit লিঙ্ক থাকবে। |
| 1.4 | **পরিবর্তনের চিহ্ন** | যে ফাইল বদলানো হয়েছে, সেখানে বদলের তারিখ ও বিবরণ লিখতে হবে (GPLv3 §5a)। Rust-এ নতুন করে লেখা ফাইলেও মূল C ফাইলের নাম ও commit উল্লেখ থাকবে। |
| 1.5 | **Derivative-ও GPLv3** | KalaBoot-এর ওপর কেউ কিছু বানালে সেটাও GPLv3 হবে — এটা README-তে স্পষ্ট লিখতে হবে। |
| 1.6 | **তৃতীয় পক্ষের লাইব্রেরির লাইসেন্স** | §৩-এর প্রতিটা library-র নিজের লাইসেন্স (GPL/LGPL/BSD/MIT — যেটা যার) `THIRD_PARTY_NOTICES` / `NOTICE` ফাইলে লিখতে হবে। Rust replacement crate-গুলোর লাইসেন্সও একইভাবে লিখতে হবে — GPL-অসামঞ্জস্যপূর্ণ লাইসেন্সের crate আনা যাবে না। |
| 1.7 | **নাম/ট্রেডমার্ক** | "Rufus" নাম, লোগো, icon KalaBoot-এর নাম হিসেবে ব্যবহার করা যাবে না — KalaBoot নিজের নাম, নিজের কাকের লোগো, নিজের icon ব্যবহার করবে। কিন্তু source-এ ও README-তে "Based on / ported from Rufus (pbatard/rufus, GPLv3)" attribution থাকবে — এটা বাধ্যতামূলক। |
| 1.8 | **Patent / warranty** | GPLv3-র warranty disclaimer ("AS IS", কোনো warranty নেই) About dialog ও README-তে থাকবে। |

**সতর্কতা:** এই নথির আগের PRD-তে (§০.২) লেখা clean-room নিয়ম ("GPLv3 code আনলে লাইসেন্স বদলাতে হবে — তাই আনা যাবে না") এখন **আর প্রযোজ্য নয়** — ব্যবহারকারীর 2026-12-24-এর সিদ্ধান্তে লাইসেন্স GPLv3-তেই ঠিক হয়েছে। PRD Draft-এর §০.২, §১১ (OQ-03) ও §১০ (AC-10) — এই পোর্ট প্ল্যান অনুযায়ী Phase 11-এ হালনাগাদ করতে হবে।

---

## ২. Rufus `src/` — প্রতিটা মূল C ফাইলের তালিকা

`src/Makefile.am`-এ `rufus_SOURCES` হিসেবে তালিকাভুক্ত 30টি C ফাইল + header। (সংশোধন 2026-12-24: আগে এখানে "25টি" লেখা ছিল — ভুল ছিল, `Makefile.am` যাচাই করে 30টি পাওয়া গেছে।) লাইন সংখ্যা 2026-12-24-এ clone করা HEAD থেকে মাপা (`wc -l`)।

| # | C ফাইল | লাইন | কী করে (সংক্ষেপ) | PRD-র FR |
|---|---|---|---|---|
| 1 | `rufus.c` | 4,390 | Main dialog, event loop, সব control-এর handler, format/write-এর orchestration, log | FR-35, FR-17, FR-20 |
| 2 | `drive.c` | 2,746 | Drive enumeration (`GetDevices()`), USB বনাম HDD, partition/geometry/layout IOCTL, sector লেখা, lock/dismount | FR-02, FR-03, FR-04 |
| 3 | `hash.c` | 2,764 | MD5, SHA-1, SHA-256, SHA-512 গণনা + checksum dialog-এর হিসাব | FR-07, FR-08 |
| 4 | `stdlg.c` | 2,572 | Dialog helper — selection/notification/license/log dialog, message box | FR-35, FR-20 |
| 5 | `iso.c` | 2,329 | ISO 9660/UDF/hybrid পড়া, bootable শনাক্ত, extract, bootloader patch, WIM | FR-06, FR-10 |
| 6 | `format.c` | 2,084 | `FormatPartition()`, FormatEx/VDS, FAT/NTFS/exFAT/UDF/ReFS/ext format, DD write, progress | FR-11–FR-16, FR-09 |
| 7 | `parser.c` | 1,916 | ISO/config পার্স — UEFI, GRUB, Syslinux config, `autounattend.xml` | FR-10, FR-22 |
| 8 | `ui.c` | 1,617 | UI helper — control enable/disable, combo ভরা, status/progress আপডেট | FR-35, FR-17 |
| 9 | `wue.c` | 1,492 | Windows User Experience — LabConfig bypass + OOBE (`autounattend.xml`) | FR-22–FR-30 |
| 10 | `stdfn.c` | 1,240 | Common string/file/registry helper | সব FR |
| 11 | `dev.c` | 1,230 | Device enumeration (SetupDi*), device property, USB/HDD heuristic | FR-02 |
| 12 | `darkmode.c` | 1,205 | Dark mode — Win32 control-এর রঙ, theme | FR-37 |
| 13 | `net.c` | 1,110 | Windows ISO download (FIDO), update check, DBX update | NG-01 (v1.0-তে নয়) |
| 14 | `xml.c` | 1,094 | ছোট XML পার্সার (ezxml) — `autounattend.xml`, config | FR-22, FR-10 |
| 15 | `process.c` | 1,054 | Process চালানো, thread, `format.com`/বাইরের টুল চালানো | FR-12, FR-15 |
| 16 | `stdio.c` | 1,050 | Log window, log ফাইলে লেখা | FR-20 |
| 17 | `pki.c` | 910 | Certificate/PKI — Secure Boot DBX, signature যাচাই | FR-33 |
| 18 | `localization.c` | 673 | ৩৮ ভাষার localization লোড করা | FR-40 |
| 19 | `badblocks.c` | 606 | Bad-block check, pattern test, fake flash drive ধরা | FR-21 |
| 20 | `smart.c` | 523 | S.M.A.R.T. — disk health পড়া | (PRD-তে আলাদা FR নেই — v1.0-তে ঐচ্ছিক) |
| 21 | `format_ext.c` | 502 | ext2/3/4 format (ext2fs ব্যবহার করে) | NG-08 (v1.0-তে নয়) |
| 22 | `format_fat32.c` | 487 | FAT32 format (নিজের implementation) | FR-12 |
| 23 | `syslinux.c` | 452 | Syslinux/GRUB bootloader install | NG-04 (v1.0-তে নয়) |
| 24 | `dos.c` | 415 | FreeDOS/MS-DOS bootable বানানো | NG-04 (v1.0-তে নয়) |
| 25 | `dos_locale.c` | 1,072 | DOS-এর locale/keyboard | NG-04 (v1.0-তে নয়) |
| 26 | `icon.c` | 196 | Icon লোড/দেখানো | FR-38 |
| 27 | `cregex_compile.c` | 329 | ছোট regex engine — compile | (ISO/config মেলানো) |
| 28 | `cregex_parse.c` | 291 | ছোট regex engine — parse | (ঐ) |
| 29 | `cregex_vm.c` | 211 | ছোট regex engine — VM | (ঐ) |
| 30 | `localization_data.h` | 585 | ভাষার ডেটা (header-এ, C ফাইল নয়) | FR-40 |

এছাড়া header ফাইল: `rufus.h` (1,038 লাইন — মূল struct/enum, `RUFUS_DRIVE_INFO` সহ), `drive.h` (415), `format.h` (122), `dev.h` (194), `localization.h` (173), `settings.h` (153), `darkmode.h` (151), `xml.h` (174), `smart.h` (402), `gpt_types.h` (543), `mbr_types.h` (183), `efi.h` (70), `hdd_vs_ufd.h` (312), `license.h` (798 — GPL পাঠ), `resource.h` (627 — dialog control ID), `registry.h` (220), `ntdll.h` (439), `msapi_utf8.h` (1,463), `db.h` (162), `winio.h` (177), `badblocks.h` (57), `vhd.h` (116), `wue.h` (33), `ui.h` (118), `dos.h` (140), `vhd.c` (707 — নিচে §২.১-এ)।

### ২.১ `vhd.c` — আলাদা করে

| ফাইল | লাইন | কী করে | PRD |
|---|---|---|---|
| `vhd.c` / `vhd.h` | 707 / 116 | VHD/VHDX/FFU image পড়া ও লেখা (drive-to-image) | NG-06 (v1.0-তে নয়) |

---

## ৩. লাইব্রেরি (bundled, `src/`-এর ভেতরে)

`src/Makefile.am`-এর `SUBDIRS` ও `rufus_LDADD` থেকে যাচাই করা।

| লাইব্রেরি | আকার (ডিস্কে) | কী করে | লাইসেন্স-নোট |
|---|---|---|---|
| `bled/` | 1.4 MB | Compressed image decompress — bzip2, gzip, LZMA, XZ, zstd, unzip | নিজের + zstd/XZ — NOTICE-তে লিখতে হবে |
| `ext2fs/` | 1.2 MB | ext2/3/4 filesystem (e2fsprogs থেকে) | GPLv2 — GPLv3-র সঙ্গে সামঞ্জস্য যাচাই করে NOTICE-তে লিখতে হবে |
| `ms-sys/` | 328 KB | MBR লেখা (MS-DOS/Windows MBR) | GPL |
| `syslinux/libfat`, `libinstaller`, `win/` | 172 KB | Syslinux install + FAT লেখা | GPL |
| `libcdio/iso9660`, `libcdio/udf`, `libcdio/driver` | 708 KB | ISO 9660 + UDF পড়া | GPL |
| `wimlib/` | 2.3 MB | WIM image পড়া/লেখা (install.wim) — 81টি C ফাইল (libcdio সহ) | LGPL/GPL — NOTICE-তে লিখতে হবে |
| `getopt/` | ছোট | Command-line option পার্স (MSVC-র জন্য) | — |
| `msvc-missing/` | ছোট | MSVC-তে নেই এমন header-এর বিকল্প | — |

**মোট bundled লাইব্রেরির আকার ~6 MB-র বেশি** — এগুলোই Rufus-এর আকারের বড় অংশ। Rust-এ পোর্ট করার সময় প্রতিটার জন্য §৬-এর replacement ঠিক করতে হবে।

---

## ৪. `res/` — Resource / Binary Asset

| পাথ | কী আছে | KalaBoot-এ কী হবে |
|---|---|---|
| `res/uefi/uefi-ntfs.img` | UEFI:NTFS bootloader image — NTFS partition-এ UEFI boot করায় | **1:1 পোর্ট করা যাবে না (binary asset, C কোড নয়)** — GPLv3-তে এই ফাইলটাও KalaBoot repo-তে নেওয়া যায় (attribution-সহ), অথবা নিজের UEFI:NTFS-ধাঁচের image বানাতে হবে। সিদ্ধান্ত Phase 31 spike-এ (FR-13)। |
| `res/freedos/` | FreeDOS ফাইল — `KERNEL.SYS`, `COMMAND.COM`, `MODE.COM`, keyboard ফাইল | NG-04 — v1.0-তে নয়; পরে নিলে FreeDOS-এর নিজের লাইসেন্সে নিতে হবে |
| `res/mbr/` | MBR assembly (`mbr.S`, `msg.S`) — Rufus-এর নিজের MBR | পোর্ট: assembly-কে Rust-এ নতুন করে লিখতে হবে, অথবা একই MBR binary GPL attribution-সহ নেওয়া — সিদ্ধান্ত Phase 40-এর আগে |
| `res/syslinux/` | `ldlinux_v4/v6.sys`, `mboot.c32` | NG-04 — v1.0-তে নয় |
| `res/grub/`, `res/grub2/` | GRUB bootloader (`grldr.mbr`, `boot.img`, `core.img`) | NG-04 — v1.0-তে নয় |
| `res/dbx/` | Secure Boot DBX update ফাইল (`.efiauth2`, সব arch) | FR-33 — DBX update v1.0-তে ঐচ্ছিক; নিলে Microsoft-এর DBX ফাইল, নিজের নয় |
| `res/icons/` | Icon PNG/ICO — `rufus.ico`, `rufus-*.png`, `log.svg`, `settings-*.png` ইত্যাদি | **নেওয়া যাবে না** — KalaBoot নিজের কাকের লোগো ও icon বানাবে (FR-38) |
| `res/loc/` | ৩৮ ভাষার locale ফাইল (`embedded.loc`) | বাংলা + ইংরেজি প্রথমে, নিজের locale ফরম্যাটে (FR-40) |
| `res/appstore/`, `res/setup/`, `res/scripts/` | Store/setup script | v1.0-তে নয় (GitHub Releases-এ বিতরণ) |
| `res/rufus.ini` | Default settings | KalaBoot-এর নিজের settings ফরম্যাটে (FR-39) |

---

## ৫. ফাইল-বাই-ফাইল পোর্ট ম্যাপিং — Rufus C → KalaBoot Rust

**শ্রেণি:** 🟢 1:1 পোর্টযোগ্য (সরাসরি অনুবাদ, একই struct/ফাংশন) · 🟡 Rust-ধাঁচে নতুন করে লেখা (একই আচরণ, Rust idiom) · 🔵 Rust replacement library · ⚪ v1.0-তে নয় (পরে)

**KalaBoot crate কাঠামো (প্রস্তাবিত):** `kalaboot-core` (OS-নিরপেক্ষ logic — ISO, hash, format, partition), `kalaboot-cli` (command-line), `kalaboot-windows` (Win32/WinUI shell, drive, dialog), পরে `kalaboot-macos` / `kalaboot-linux`।

### ৫.১ Core — Disk, Format, ISO, Hash

| Rufus ফাইল | KalaBoot Rust মডিউল | শ্রেণি | মন্তব্য |
|---|---|---|---|
| `drive.c` / `drive.h` | `kalaboot-core/src/drive.rs` + `kalaboot-windows/src/drive_win.rs` | 🟡 | SetupDi/IOCTL Win32 API `windows-rs` দিয়ে ডাকতে হবে; `GetDevices()` → `list_devices()`; `RUFUS_DRIVE_INFO` → Rust struct; raw pointer/buffer → `Vec<u8>` / `&[u8]`; FR-02/03/04 |
| `dev.c` / `dev.h` | `kalaboot-core/src/device.rs` | 🟡 | SetupDi enumeration `windows-sys` দিয়ে; USB/HDD heuristic একই নিয়মে |
| `format.c` / `format.h` | `kalaboot-core/src/format.rs` | 🟡 | `FormatPartition()` → `format_partition()`; FormatEx/VDS Win32 callback → Rust closure + `windows-rs`; progress callback → `mpsc` channel (~100 ms); FR-11–FR-16, FR-09 |
| `format_fat32.c` | `kalaboot-core/src/format_fat32.rs` | 🟢 | FAT32 format logic সরাসরি পোর্টযোগ্য — pure logic, Win32 কম |
| `format_ext.c` | — (পরে) | ⚪ | NG-08 — ext2/3/4 v1.0-তে নয় |
| `iso.c` | `kalaboot-core/src/iso.rs` | 🔵+🟡 | ISO 9660/UDF পার্সিং — Rust crate দিয়ে বদলানো (হয় `isomage` / `hadris` ধরনের pure-Rust reader — **crate নাম ও version পোর্টের সময় crates.io-তে যাচাই করে pin করতে হবে**, এখানে version ধরা হয়নি); bootable শনাক্ত ও extract-এর logic 🟡 নতুন করে লেখা; FR-06/FR-10 |
| `hash.c` | `kalaboot-core/src/hash.rs` | 🔵 | MD5/SHA-1/SHA-256/SHA-512 — RustCrypto crate (`md-5`, `sha1`, `sha2`) দিয়ে বদলানো; checksum dialog-এর হিসাব 🟢; FR-07/FR-08 |
| `badblocks.c` | `kalaboot-core/src/badblocks.rs` | 🟢 | Pattern test logic সরাসরি পোর্টযোগ্য; fake-capacity সতর্কতা একই নিয়মে; FR-21 |
| `smart.c` / `smart.h` | `kalaboot-core/src/smart.rs` (ঐচ্ছিক) | 🟡 | S.M.A.R.T. IOCTL — v1.0-তে ঐচ্ছিক, PRD-তে FR নেই |
| `vhd.c` / `vhd.h` | — (পরে) | ⚪ | NG-06 — VHD/VHDX/FFU v1.0-তে নয় |
| `ms-sys` (lib) | `kalaboot-core/src/mbr.rs` | 🟡 | MBR লেখা — Rust-এ নতুন করে লেখা; `res/mbr/`-এর assembly-র সিদ্ধান্ত §৪ দেখুন |
| `wimlib` (lib) | `kalaboot-core/src/wim.rs` | 🔵 | WIM পড়া — pure-Rust WIM crate না থাকলে OS টুল / `wimlib` FFI — **সিদ্ধান্ত Phase 31 spike-এ**; install.wim >4 GB (FR-10/FR-14) এর ওপর নির্ভরশীল |
| `libcdio` (lib) | `kalaboot-core/src/iso.rs` (§৫.১ `iso.c`) | 🔵 | উপরে দেখুন |
| `ext2fs` (lib) | — (পরে) | ⚪ | NG-08 |
| `bled` (lib) | `kalaboot-core/src/decompress.rs` | 🔵 | bzip2/gzip/LZMA/XZ/zstd — Rust crate (`flate2`, `bzip2`, `xz2`, `zstd`) দিয়ে বদলানো; compressed image v1.0-তে ঐচ্ছিক |

### ৫.২ Windows / UI

| Rufus ফাইল | KalaBoot Rust মডিউল | শ্রেণি | মন্তব্য |
|---|---|---|---|
| `rufus.c` | `kalaboot-windows/src/main.rs` + `app.rs` | 🟡 | Main dialog-এর orchestration — Win32 message loop `windows-rs` দিয়ে; একই control flow, একই ধাপ (FR-35, FR-17) |
| `rufus.rc` | `kalaboot-windows/src/ui/layout.rs` (কোডে layout) | 🟡 | **.rc ফাইল 1:1 পোর্ট করা যায় না** — Rust-এ dialog resource নেই; layout কোডে বানাতে হবে (Win32 `CreateWindowEx` / WinUI 3 — সিদ্ধান্ত Phase 32 spike-এ); control ID (`resource.h`, 627 লাইন) → Rust enum; IDD_DIALOG 232×326 → KalaBoot tall window (অনুমোদিত design অনুযায়ী বড় height) |
| `ui.c` / `ui.h` | `kalaboot-windows/src/ui.rs` | 🟡 | Control enable/disable, combo ভরা, status আপডেট — একই নিয়মে |
| `stdlg.c` | `kalaboot-windows/src/dialog.rs` | 🟡 | Selection/notification/license/log dialog — Win32 dialog → Rust-এ নতুন করে; IDD_HASH/IDD_LOG/IDD_LICENSE/IDD_NOTIFICATION/IDD_SELECTION — ৫টি dialog-ই |
| `darkmode.c` / `darkmode.h` | `kalaboot-windows/src/theme.rs` | 🟡 | Dark mode — Win32 control রঙ; KalaBoot-এ Black theme + White Mode + system default; WCAG 2.2 contrast (§৬.২) |
| `stdio.c` | `kalaboot-core/src/log.rs` | 🟡 | Log window + ফাইল — Rust `tracing` / নিজের log module; FR-20 |
| `localization.c` + `localization_data.h` | `kalaboot-core/src/i18n.rs` | 🟡 | ৩৮ ভাষা → বাংলা + ইংরেজি প্রথমে; locale ফরম্যাট নিজের (Fluent/`rust-i18n` ধরনের crate পোর্টের সময় যাচাই করে); FR-40 |
| `icon.c` | `kalaboot-windows/src/icon.rs` | 🟡 | Icon লোড — KalaBoot-এর নিজের crow icon (Rufus icon নয়) |
| `stdfn.c` | `kalaboot-core/src/util.rs` | 🟢 | String/file/registry helper — সরাসরি পোর্টযোগ্য |
| `process.c` | `kalaboot-core/src/process.rs` | 🟡 | Process/thread — Rust `std::process` + `std::thread`; `format.com` চালানো (FR-12/FR-15) |
| `registry.h` | `kalaboot-windows/src/registry.rs` | 🟡 | Registry helper — `windows-rs` registry API |

### ৫.৩ Windows 11 Bypass, Bootloader, Network, Misc

| Rufus ফাইল | KalaBoot Rust মডিউল | শ্রেণি | মন্তব্য |
|---|---|---|---|
| `wue.c` / `wue.h` | `kalaboot-core/src/wue.rs` | 🟢 | LabConfig registry (`BypassTPMCheck` / `BypassSecureBootCheck` / `BypassRAMCheck` = 1, `HKLM\SYSTEM\Setup\LabConfig`) + `autounattend.xml` লেখা — সরাসরি পোর্টযোগ্য; ৬টি option আলাদা করে (FR-22–FR-30); POPCNT/SSE4.2 bypass-এর দাবি নয় |
| `xml.c` / `xml.h` | `kalaboot-core/src/xml.rs` | 🔵 | ezxml → Rust XML crate (`quick-xml` / `roxmltree` — পোর্টের সময় যাচাই করে) |
| `parser.c` | `kalaboot-core/src/parser.rs` | 🟡 | ISO/config পার্স — UEFI/GRUB/Syslinux config, `autounattend.xml` |
| `cregex_compile.c` / `cregex_parse.c` / `cregex_vm.c` | — (replacement) | 🔵 | নিজের regex engine → Rust `regex` crate দিয়ে বদলানো — নিজে পোর্ট করার দরকার নেই |
| `pki.c` | `kalaboot-core/src/pki.rs` | 🟡 | Certificate যাচাই — Rust `x509` crate + Win32 CryptoAPI; DBX update v1.0-তে ঐচ্ছিক |
| `net.c` | — (পরে) | ⚪ | NG-01 — ISO download (FIDO) v1.0-তে নয়; update check পরে |
| `dos.c` / `dos_locale.c` / `dos.h` | — (পরে) | ⚪ | NG-04 — FreeDOS/MS-DOS v1.0-তে নয় |
| `syslinux.c` | — (পরে) | ⚪ | NG-04 — Syslinux/GRUB v1.0-তে নয় |
| `syslinux/*` (lib) | — (পরে) | ⚪ | ঐ |
| `license.h` | `LICENSE` + About dialog | 🟢 | GPL পাঠ — ফাইল হিসেবে নেওয়া, কোড নয় (§১.২) |

---

## ৬. Rust Replacement — কোন C লাইব্রেরির বদলে কোন Rust crate

> **সতর্কতা:** নিচের crate-গুলোর **নাম** দেওয়া হলো, **version pin করা হয়নি** — পোর্টের সময় crates.io-তে latest stable, লাইসেন্স (GPL-সামঞ্জস্য), maintenance ও MSRV যাচাই করে `Cargo.lock`-এ pin করতে হবে। এখানে কোনো version ধরা হয়নি, কারণ version না যাচাই করে লিখলে ভুল হবে।

| দরকার | Rufus-এ ছিল | Rust-এ বদল | শ্রেণি |
|---|---|---|---|
| MD5 / SHA-1 / SHA-256 / SHA-512 | `hash.c` (নিজের) | RustCrypto `md-5`, `sha1`, `sha2` | 🔵 |
| ISO 9660 / UDF পড়া | `libcdio` | Pure-Rust ISO reader (`isomage` / `hadris` ধরনের — পোর্টের সময় যাচাই) | 🔵 |
| FAT32 format | `format_fat32.c` | নিজের পোর্ট (§৫.১) — Rust-এ FAT লেখার crate থাকলে যাচাই করে, না থাকলে পোর্ট | 🟢 |
| NTFS format | `format.c` (FormatEx/VDS) | **OS format path** (`format.com` / VDS / Storage API `windows-rs` দিয়ে) — Phase 31 spike-এ চূড়ান্ত সিদ্ধান্ত; native Rust NTFS writer নেই | 🟡 |
| WIM (install.wim) | `wimlib` | Pure-Rust WIM crate না থাকলে OS টুল / FFI — Phase 31 spike-এ সিদ্ধান্ত | 🔵 |
| Regex | `cregex_*` (নিজের) | `regex` crate | 🔵 |
| XML | `xml.c` (ezxml) | `quick-xml` / `roxmltree` | 🔵 |
| Decompress (gzip/bzip2/XZ/zstd) | `bled` | `flate2`, `bzip2`, `xz2`, `zstd` | 🔵 |
| Win32 API | C Win32 | `windows-rs` / `windows-sys` (দুটো একসঙ্গে pin করতে হবে) | 🟡 |
| Logging | `stdio.c` | `tracing` + `tracing-subscriber` | 🔵 |
| GUI | Win32 dialog (`.rc`) | Raw Win32 (`windows-rs`) প্রথমে, WinUI 3 (`windows-reactor`) পরে — Phase 32 spike-এ সিদ্ধান্ত | 🟡 |

---

## ৭. পোর্টের ক্রম (Port Order) — কোন মডিউল আগে

Phase 4-এর plan (Phase 30–39 Foundation, 40–49 Core, 50–59 GUI) অনুযায়ী, পোর্ট এই ক্রমে হবে। প্রতিটা wave-এর শেষে build + test পাস করতে হবে — এক wave-এ সব নয়।

| Wave | কী পোর্ট হবে | Rufus উৎস | KalaBoot লক্ষ্য | Phase |
|---|---|---|---|---|
| **Wave 0 — ভিত্তি** | Workspace, `Cargo.toml`, LICENSE (GPLv3), attribution, `NOTICE`, CI | `LICENSE.txt`, `rufus.sln` | খালি crate build হয়; লাইসেন্স ফাইল ঠিক আছে | Phase 33–34 |
| **Wave 1 — Util + Hash + Log** | `stdfn.c`, `hash.c`, `stdio.c`, `cregex_*` → `regex` | `stdfn.c`, `hash.c`, `stdio.c` | `cargo test` পাস — hash-এর test vector (MD5/SHA-256) Rufus-এর সঙ্গে মিলে | Phase 35–36 |
| **Wave 2 — Disk (spike)** | `dev.c`, `drive.c` (enumeration মাত্র) | `dev.c`, `drive.c` | Windows-এ USB disk-এর তালিকা আসে; system disk blocklist কাজ করে — **real disk-এ লেখা নয়, শুধু তালিকা** | Phase 30, 40–43 |
| **Wave 3 — ISO + Parser + XML** | `iso.c`, `parser.c`, `xml.c` → crate | `iso.c`, `parser.c`, `xml.c` | Windows 11 / Ubuntu / Debian ISO analyse হয়, boot property শনাক্ত হয় | Phase 44–45 |
| **Wave 4 — NTFS spike** | NTFS পথের সিদ্ধান্ত (OS format / UEFI:NTFS split) | `format.c`, `res/uefi/uefi-ntfs.img` | **সবচেয়ে বড় ঝুঁকি** — spike-এ সমাধান না মিললে FR-13 বদলাতে হবে | Phase 31 |
| **Wave 5 — Format + DD Write** | `format.c`, `format_fat32.c`, `badblocks.c` | `format.c`, `format_fat32.c`, `badblocks.c` | FAT32 format + DD write + progress/cancel + verify-after-write — **শুধু VM/test disk-এ, ব্যবহারকারীর অনুমোদনে (G46)** | Phase 46–49 |
| **Wave 6 — WUE + Bootloader** | `wue.c`, MBR/GPT, UEFI boot | `wue.c`, `format.c` (partition), `res/mbr/` | WUE dialog-এর ৬ option, GPT/UEFI ও MBR/BIOS VM-এ boot হয় | Phase 50–59 |
| **Wave 7 — GUI** | `rufus.c`, `rufus.rc`, `ui.c`, `stdlg.c`, `darkmode.c`, `localization.c`, `icon.c` | `rufus.c`, `rufus.rc`, `ui.c`, `stdlg.c`, `darkmode.c` | অনুমোদিত UI (tall window, black theme + White Mode, crow logo) — native Rust GUI | Phase 50–57 |
| **Wave 8 — বাকি (v1.0-র পরে)** | `net.c`, `dos.c`, `syslinux.c`, `vhd.c`, `format_ext.c`, `smart.c` | §৫-এর ⚪ ফাইলগুলো | NG-01/04/06/08 — v1.0-র পরে, আলাদা phase-এ | Phase 85+ / পরে |

**নির্ভরতা:** Wave 5 (DD write) Wave 2 (disk) ও Wave 3 (ISO) ছাড়া চলবে না। Wave 7 (GUI) Wave 5 ছাড়া শুধু খোলস হিসেবে চলবে — GUI-র ভেতরের কাজ Wave 5-এর core-কে ডাকে। Wave 4 (NTFS spike) Wave 5-এর আগেই শেষ করতে হবে — না হলে Wave 5-এর NTFS অংশ আটকে যাবে।

---

## ৮. যা 1:1 পোর্ট করা যাবে না — আর প্রতিটার সমাধান

| # | জিনিস | কেন 1:1 নয় | সমাধান |
|---|---|---|---|
| 8.1 | **C macro** (`#define`, `RUFUS_*`, `GET_*`) | Rust-এ C macro নেই; `macro_rules!` / `const` / `enum` আলাদা | প্রতিটা macro-কে Rust `const` / `enum` / `macro_rules!`-এ বদলানো; macro-র আচরণ test দিয়ে যাচাই |
| 8.2 | **Raw pointer, `goto`, `setjmp`** | Rust-এ raw pointer `unsafe`-তে, `goto` নেই | `unsafe` শুধু Win32 FFI সীমানায়, ছোট block-এ, `// SAFETY:` কমেন্টসহ; `goto`-র cleanup pattern → Rust `Drop` / `?` operator |
| 8.3 | **Win32 dialog resource (`rufus.rc`)** | Rust-এ `.rc` dialog নেই | Layout কোডে বানানো (§৫.২); control ID → Rust enum; tall window অনুমোদিত design অনুযায়ী |
| 8.4 | **Win32 callback (FormatEx, WndProc)** | C function pointer → Rust closure সরাসরি নয় | `windows-rs` callback + `extern "system"` fn; progress → `mpsc` channel |
| 8.5 | **C struct packing / bitfield** (`gpt_types.h`, `mbr_types.h`, `efi.h`) | Rust-এ `#[repr(C, packed)]` দিয়ে একই layout রাখতে হবে | `#[repr(C, packed)]` + size test (`std::mem::size_of` — C-র `sizeof`-এর সঙ্গে মিলিয়ে) |
| 8.6 | **Dark mode (`darkmode.c`)** | Win32 dark-mode API version-ভেদে আলাদা, undocumented অংশ আছে | `windows-rs` দিয়ে যতটা হয়; বাকিটা KalaBoot-এর নিজের theme module (Black + White Mode, WCAG 2.2) |
| 8.7 | **Localization (৩৮ ভাষা)** | ৩৮ ভাষার `.loc` ফাইল একসঙ্গে পোর্ট করা বিশাল কাজ | বাংলা + ইংরেজি প্রথমে; বাকি ভাষা পরে, একটা করে (FR-40, Phase 69) |
| 8.8 | **Binary asset (`uefi-ntfs.img`, FreeDOS, GRUB)** | Binary — কোড নয়, অনুবাদ করা যায় না | §৪ দেখুন — GPL attribution-সহ নেওয়া, অথবা নিজে বানানো; সিদ্ধান্ত spike-এ |
| 8.9 | **Assembly (MBR `mbr.S`)** | x86 assembly Rust-এ হুবহু নয় | Rust-এ নতুন করে লেখা, অথবা একই MBR binary GPL attribution-সহ নেওয়া |
| 8.10 | **Build system (Autotools + `.sln`)** | Rust-এ Autotools নেই | Cargo workspace (`kalaboot-core`, `kalaboot-cli`, `kalaboot-windows`); CI GitHub Actions (Phase 38) |
| 8.11 | **`rufus.ini` settings** | INI ফরম্যাট C-র মতো করে পোর্ট করার দরকার নেই | KalaBoot-এর নিজের settings (TOML/JSON — পোর্টের সময় ঠিক করা) |
| 8.12 | **Threading / async (NUM_BUFFERS)** | C thread + buffer pool → Rust-এ আলাদা মডেল | Rust `std::thread` + channel; DD write-এর async buffer একই আচরণে, Rust-ধাঁচে |

---

## ৯. প্রস্তাবিত Workspace কাঠামো (পোর্টের লক্ষ্য)

```
kalaboot/
├── LICENSE                  # GPLv3 সম্পূর্ণ পাঠ
├── NOTICE                   # Rufus attribution + third-party licence
├── Cargo.toml               # workspace
├── crates/
│   ├── kalaboot-core/src/
│   │   ├── lib.rs
│   │   ├── drive.rs         # drive.c / dev.c (core অংশ)
│   │   ├── device.rs        # dev.c
│   │   ├── format.rs        # format.c
│   │   ├── format_fat32.rs  # format_fat32.c
│   │   ├── iso.rs           # iso.c (libcdio-র বদলে Rust crate)
│   │   ├── hash.rs          # hash.c (RustCrypto)
│   │   ├── badblocks.rs     # badblocks.c
│   │   ├── wue.rs           # wue.c
│   │   ├── parser.rs        # parser.c
│   │   ├── xml.rs           # xml.c (quick-xml/roxmltree)
│   │   ├── pki.rs           # pki.c
│   │   ├── smart.rs         # smart.c (ঐচ্ছিক)
│   │   ├── log.rs           # stdio.c
│   │   ├── util.rs          # stdfn.c
│   │   ├── process.rs       # process.c
│   │   ├── i18n.rs          # localization.c
│   │   ├── mbr.rs           # ms-sys
│   │   ├── wim.rs           # wimlib-র বদলে (Phase 31 spike)
│   │   └── decompress.rs    # bled-এর বদলে (ঐচ্ছিক)
│   ├── kalaboot-cli/src/
│   │   └── main.rs          # CLI — rufus.c-র orchestration-এর CLI রূপ
│   └── kalaboot-windows/src/
│       ├── main.rs          # Win32 entry
│       ├── app.rs           # rufus.c orchestration
│       ├── drive_win.rs     # drive.c-র Win32 অংশ (SetupDi/IOCTL)
│       ├── ui.rs            # ui.c
│       ├── dialog.rs        # stdlg.c (৫টি dialog)
│       ├── layout.rs        # rufus.rc-র বদলে (কোডে layout)
│       ├── theme.rs         # darkmode.c
│       ├── registry.rs      # registry.h
│       └── icon.rs          # icon.c (crow logo)
└── docs/
    └── rufus-to-rust-port-plan.md   # এই নথি
```

**বর্তমান অবস্থা:** `~/workspace/kalaboot/crates/`-এ `kalaboot-core/src`, `kalaboot-cli/src`, `kalaboot-windows/src` ডিরেক্টরি আছে, কিন্তু ভেতরে কোনো ফাইল নেই — skeleton আগেই থেমে গিয়েছিল। এই প্ল্যান অনুযায়ী Wave 0-তে এই কাঠামো ভরা হবে।

---

## ১০. ঝুঁকি ও খোলা প্রশ্ন

| # | ঝুঁকি / প্রশ্ন | অবস্থা |
|---|---|---|
| R-P1 | NTFS লেখার পথ — OS format না UEFI:NTFS split? (Phase 4 R1) | Phase 31 spike-এ সিদ্ধান্ত; Wave 4-এর আগে |
| R-P2 | GUI framework — raw Win32 না WinUI 3? (Phase 4 R2) | Phase 32 spike-এ সিদ্ধান্ত; Wave 7-এর আগে |
| R-P3 | WIM (install.wim) — pure-Rust crate না FFI? | Phase 31 spike-এ সিদ্ধান্ত |
| R-P4 | `uefi-ntfs.img` ও MBR binary — GPL-সহ নেওয়া না নিজে বানানো? | Phase 31 / Phase 40-এর আগে সিদ্ধান্ত |
| R-P5 | ext2fs-এর GPLv2 — GPLv3-র সঙ্গে সামঞ্জস্য | ext2 v1.0-তে নয়, তাই এখনই বাধা নয়; পরে নিলে যাচাই |
| R-P6 | 1:1 পোর্টে `unsafe` কোডের পরিমাণ — Win32 FFI-তে `unsafe` লাগবেই | `unsafe` শুধু FFI সীমানায়, `// SAFETY:` কমেন্টসহ; `cargo clippy` ও review-তে যাচাই |
| R-P7 | PRD-র clean-room ধারা (§০.২, AC-10, OQ-03) এখন ভুল — GPLv3 পোর্টের সঙ্গে মেলে না | Phase 11 PRD Review-এ হালনাগাদ করতে হবে |
| R-P8 | Phase 7/8/9 pending — pricing, success metrics, Go/No-Go লিখিতভাবে বাকি | এই প্ল্যানের লক্ষ্য (NFR-01/02-র সংখ্যা) Phase 8 হলে আবার যাচাই |
| R-P9 | KalaBoot নাম/trademark যাচাই | প্রকাশের আগে (Phase 83-এর আগে) — Phase 4 R5 |

---

## ১১. পরের ধাপ

1. **Phase 11 — PRD Review:** এই পোর্ট সিদ্ধান্ত অনুযায়ী PRD Draft হালনাগাদ করা (§০.২, AC-10, OQ-03)।
2. **Wave 0:** Workspace + LICENSE + NOTICE + CI — কোনো পোর্ট করা কোড নয়, শুধু কাঠামো।
3. **Wave 1:** `hash.rs` + `util.rs` + `log.rs` — প্রথম পোর্ট করা কোড, test-সহ।
4. **Wave 2–3:** Disk spike + ISO — VM-এ test, real disk নয়।

---

## ১২. তথ্যসূত্র

- Rufus repo (public, যাচাই 2026-12-24): https://github.com/pbatard/rufus — HEAD `067e3d38` (2026-12-17), `src/Makefile.am`, `src/rufus.rc`, `LICENSE.txt`, `README.md`
- Phase 10 PRD Draft: `docs/phase-10-prd-draft.md` (৪০টি FR, Rufus source mapping, §০.১–§০.৩)
- Phase 4 Planning and Budget: `docs/phase-4-planning-and-budget.md` (canonical Phase 5–99, বাজেট ০, risk R1–R12)
- Phase 5 Competitor Research: `docs/phase-5-competitor-research.md` (Rufus 4.16, Ventoy 1.1.19, balenaEtcher 2.1.12)
- GPLv3: https://www.gnu.org/licenses/gpl-3.0.html — derivative work, source publication, same-licence শর্ত
- UI: `docs/ui/design-tokens.md`, `docs/ui/kalaboot-final-ui-approved.webp`, Figma space "KalaBoot Figma UI" (৮টি screen)

---

## ১৩. যাচাই নোট — এই পাসে (2026-12-24, GitHub API)

এই পাসে ফাইলটি পড়ে GitHub API দিয়ে আবার যাচাই করা হয়েছে — আগের লেখা অন্ধভাবে বদলানো হয়নি, শুধু ভুল ও ফাঁক ধরা হয়েছে:

| বিষয় | এই পাসের ফল |
|---|---|
| `src/Makefile.am` — `rufus_SOURCES` | **30টি C ফাইল** নিশ্চিত: `badblocks.c darkmode.c dev.c dos.c dos_locale.c drive.c format.c format_ext.c format_fat32.c hash.c icon.c iso.c localization.c net.c parser.c pki.c process.c cregex_compile.c cregex_parse.c cregex_vm.c rufus.c smart.c stdfn.c stdio.c stdlg.c syslinux.c ui.c vhd.c wue.c xml.c` — §২-এর "25টি" ভুল ছিল, ঠিক করা হয়েছে |
| `SUBDIRS` / `rufus_LDADD` | Bundled lib নিশ্চিত: `bled`, `ext2fs`, `ms-sys`, `syslinux/libfat`, `syslinux/libinstaller`, `syslinux/win`, `libcdio/iso9660`, `libcdio/udf`, `libcdio/driver`, `wimlib`, `res/loc` — §৩-এর সঙ্গে মিলেছে |
| `src/` ডিরেক্টরির তালিকা | API listing (crawl 2026-12-23 21:56 UTC, master): উপরের 30টি C ফাইল + `getopt/`, `msvc-missing/` ডিরেক্টরি + সব header ফাইল আছে |
| ফাইলের byte size (GitHub API, master) | `rufus.c` 180,459; `drive.c` 103,177; `iso.c` 93,294; `stdlg.c` 91,085; `hash.c` 90,058; `format.c` 74,873; `parser.c` 53,607; `dev.c` 48,777; `net.c` 41,999; `stdfn.c` 39,245; `darkmode.c` 35,850; `pki.c` 34,233; `stdio.c` 32,509; `process.c` 31,940; `dos_locale.c` 30,136; `localization.c` 19,863; `smart.c` 18,255; `format_ext.c` 17,507; `format_fat32.c` 17,406; `badblocks.c` 15,605; `syslinux.c` 14,983; `dos.c` 14,316; `icon.c` 6,328; `rufus.rc` 29,462; `rufus.h` 46,429; `drive.h` 25,382; `gpt_types.h` 38,705; `license.h` 43,035; `resource.h` 27,860; `msapi_utf8.h` 43,775 — §২-এর লাইন সংখ্যার সঙ্গে মোটামুটি সামঞ্জস্যপূর্ণ |
| `res/` ডিরেক্টরি | নিশ্চিত: `appstore`, `dbx`, `freedos`, `grub`, `grub2`, `hogger`, `icons`, `loc`, `mbr`, `md5`, `scripts`, `setup`, `syslinux`, `uefi` + `rufus.ico` (34,494 byte), `rufus.ini` |
| `res/uefi/uefi-ntfs.img` | **1,048,576 byte** নিশ্চিত + `readme.txt` (1,718 byte) |
| `src/wimlib/` | বড় bundled lib নিশ্চিত (অনেক C ফাইল — `avl_tree.c`, `blob_table.c`, `compress*.c`, `dentry.c`, `extract.c` ইত্যাদি) |

**এই পাসে যাচাই হয়নি (অযাচাইকৃত হিসেবে চিহ্নিত):**
- `ui.c`, `vhd.c`, `wue.c`, `xml.c`-এর byte size — API listing-এর শেষাংশ কাটা গিয়েছিল; তবে `Makefile.am`-এ এদের অস্তিত্ব নিশ্চিত।
- §০-এর HEAD commit (`067e3d38`), stars/forks (38,796 / 3,239), commit সংখ্যা (2,459), release সংখ্যা (91) — এই পাসে repo metadata endpoint 403 দিয়েছে, তাই পুনরায় যাচাই হয়নি; PRD ও আগের যাচাইয়ের ওপর নির্ভরশীল।
- §০-এর লাইন সংখ্যা (`src/*.c` 37,267 লাইন, header-সহ 46,691 লাইন) ও মোট 771 ফাইল — clone ছাড়া এই পাসে যাচাই করা যায়নি; আগের পাসের মাপ হিসেবে রাখা হলো।
- `wimlib`-এর "81টি C ফাইল" সংখ্যা — এই পাসে গোনা হয়নি।
- §৬-এর Rust crate-গুলোর নাম (`sha2`, `md-5`, `windows-rs`, `regex`, `quick-xml` ইত্যাদি) — crates.io-তে এই পাসে যাচাই করা হয়নি; পোর্টের সময় version, লাইসেন্স ও maintenance যাচাই করে pin করতে হবে (নথিতে আগেই এই সতর্কতা লেখা আছে)।
