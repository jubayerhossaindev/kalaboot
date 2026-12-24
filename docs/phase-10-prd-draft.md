# KalaBoot — Phase 10: PRD Draft (পূর্ণাঙ্গ Product Requirements Document)

**তারিখ:** 2026-12-24
**অবস্থা:** Phase 10 সম্পূর্ণ — PRD Draft (gate G10)
**আগের ধাপ:** Phase 0, 1, 2, 3 শেষ; Phase 4 (Planning and Budget, বাজেট ০ টাকা) শেষ; Phase 5 (Competitor Research, ১১টি প্রতিযোগী) শেষ; Phase 6 (Market Research) শেষ
**বাজেট সিদ্ধান্ত (ব্যবহারকারী, 2026-12-24): সব free-তে, ০ বাজেট।** কোনো paid tool, signing certificate, domain বা hosting খরচ নয়।

> **বাকি থাকা gate — গুরুত্বপূর্ণ নোট:** Phase 7 (Pricing Research, G7), Phase 8 (Success Metrics, G8) ও Phase 9 (Go/No-Go Decision, G9) **timeline-এ PENDING** আছে — এই PRD-তে সেগুলো করা হয়নি। এই তিনটি phase পরে করলে Phase 7-এর Pricing সিদ্ধান্ত, §১০-এর পরিমাপযোগ্য লক্ষ্য, আর Phase 9-এর Go/No-Go সিদ্ধান্ত আবার যাচাই করে হালনাগাদ করতে হবে। Phase 0-তে GO সিদ্ধান্ত ইতিমধ্যে হয়েছে, Phase 5 ও Phase 6-এ GO বহাল আছে — কিন্তু লিখিত Go/No-Go (Phase 9) এখনো বাকি, তাই এই PRD **Draft** — চূড়ান্ত নয়।

## Changelog (পরিবর্তনের খাতা)

| তারিখ | পরিবর্তন |
|---|---|
| 2026-12-24 | **Phase 11 review-এ ঠিক করা ভুল রেফারেন্স:** §২-এর persona-তে ভুল FR নম্বর (ভুল-ডিস্ক FR-06→FR-03, বাংলা UI FR-12→FR-40, progress FR-08→FR-17, bad-block FR-09→FR-21, Secure Boot FR-11→FR-33, GPT/MBR FR-02→FR-11, FAT32/NTFS FR-03→FR-12, TPM bypass FR-10→FR-22–FR-30, macOS/Linux FR-13→NG-07), §৪-এর wrong-disk flow FR-06→FR-03, §৯-এর "KalaBoot 3.20.1929" লেবেল (Rufus-এর version-ধাঁচের) ঠিক করা, ওপরের নোটে ভুল "§১৩ (Pricing)" রেফারেন্স ঠিক করা। বিস্তারিত `docs/phase-11-19-prd-review-and-scope.md`-এ। |

---

## ০. এই PRD কীভাবে বানানো হলো — Rufus source-কে behaviour/spec reference হিসেবে পড়ে

### ০.১ Rufus source অধ্যয়ন (2026-12-24)

এই PRD-র ভিত্তি Phase 3-এর PRD, Phase 1-এর persona, Phase 5-এর প্রতিযোগী গবেষণা, Phase 6-এর বাজার গবেষণা — আর তার সঙ্গে **Rufus-এর public source code**। 2026-12-24-এ ব্যবহারকারীর সিদ্ধান্ত: KalaBoot হবে **Rufus source-এর GPLv3 1:1 port, Rust-এ** (§০.২ দেখুন) — অর্থাৎ Rufus-এর code-ই port করা হবে, শুধু behaviour দেখে নতুন করে লেখা নয়।

যা পড়া হয়েছে (2026-12-24, public GitHub):

| উৎস | যা পাওয়া গেছে |
|---|---|
| GitHub repo `pbatard/rufus` | Public repo, default branch `master`, commit `067e3d38`, 2,459 commit, **38,796 stars**, 3,239 fork, **License: GNU GPL v3.0**, 91 release, তৈরি 2011-11-19 |
| README (repo) | Feature তালিকা: FAT/FAT32/NTFS/UDF/exFAT/ReFS/ext2/ext3 ফরম্যাট; FreeDOS/MS-DOS bootable; BIOS/UEFI, UEFI:NTFS সহ; bootable ISO থেকে; compressed disk image থেকে; TPM/Secure Boot ছাড়া Windows 11; Windows To Go; VHD/DD, VHDX, FFU image; persistent Linux partition; MD5/SHA-1/SHA-256/SHA-512 checksum; UEFI bootable media-র runtime validation; OOBE parameter (local account, privacy); bad-block check, fake flash drive ধরা; Microsoft Windows 8/10/11 retail ISO download; UEFI Shell ISO download; ৩৮টি ভাষা; ছোট, portable, Secure Boot compatible, 100% Free Software (GPL v3) |
| `src/Makefile.am` (v4.16) | Rufus-এর মূল source ফাইল: `badblocks.c darkmode.c dev.c dos.c dos_locale.c drive.c format.c format_ext.c format_fat32.c hash.c icon.c iso.c localization.c net.c parser.c pki.c process.c cregex_compile.c cregex_parse.c cregex_vm.c rufus.c smart.c stdfn.c stdio.c stdlg.c syslinux.c ui.c vhd.c wue.c xml.c` — আর লাইব্রেরি: `bled`, `ext2fs`, `ms-sys`, `syslinux/libfat`, `syslinux/libinstaller`, `libcdio/iso9660`, `libcdio/udf`, `wimlib` |
| `src/` ডিরেক্টরি (GitHub API, master) | নিশ্চিত ফাইল: `badblocks.c/.h`, `darkmode.c/.h`, `dev.c/.h`, `dos.c/.h`, `dos_locale.c`, `drive.c` (103,177 byte), `drive.h`, `efi.h` — আরও `format.c`, `iso.c`, `hash.c`, `wue.c`, `vhd.c`, `syslinux.c`, `net.c`, `localization.c`, `rufus.c`, `rufus.rc` |
| DeepWiki architecture সারাংশ | Layered/modular: UI (`rufus.c`, `rufus.rc` IDD_DIALOG) → core logic → drive management (`drive.c`, `dev.c`) → formatting (`format.c`) → ISO (`iso.c`, `wue.c`) → bootloader (`syslinux.c`, `res/uefi/`) |
| `src/wue.c` (Windows User Experience) | LabConfig registry: `BypassTPMCheck=1`, `BypassSecureBootCheck=1`, `BypassRAMCheck=1` (DWORD) — `HKLM\SYSTEM\Setup\LabConfig`-এ; এছাড়া online Microsoft account সরানো, local account তৈরি, regional option, data collection বন্ধ, BitLocker auto-encryption বন্ধ — `autounattend.xml` / answer file হিসেবে USB-তে লেখা হয়। 24H2-এর CPU শর্ত (POPCNT/SSE4.2) bypass করা যায় না — Rufus-ও পারে না |
| `src/format.c` | `FormatPartition()` entry point; `FormatEx` callback (fmifs); FAT16/FAT32/NTFS/exFAT/UDF/ReFS/ext2/3/4; cluster size; quick/full format; VDS partitioning |
| `src/drive.c` / `src/dev.c` | `GetDevices()` — Windows SetupDi* API-তে drive enumeration; USB flash বনাম HDD আলাদা করা (heuristic + device property); MBR/GPT/SFD partition; sector-এ সরাসরি লেখা |
| `src/iso.c` | ISO 9660, UDF, hybrid ISO; bootable ISO শনাক্ত (BIOS/UEFI); ISO extract + bootloader config patch; compressed image; WIM (wimlib) |
| `src/hash.c` | MD5, SHA-1, SHA-256, SHA-512 |
| `src/badblocks.c` | Bad-block check, pattern test দিয়ে fake/counterfeit flash drive ধরা |
| `src/net.c` | Windows ISO download (FIDO script), update check, DBX update |
| `src/rufus.rc` (33–84) | Main dialog: `IDC_DEVICE`, `IDC_BOOT_SELECTION`, `IDC_PARTITION_TYPE`, `IDC_TARGET_SYSTEM`, `IDC_FILE_SYSTEM`, `IDC_CLUSTER_SIZE`, progress bar, log |

### ০.২ GPLv3 1:1 port নিয়ম — Rufus-এর code Rust-এ port করা হবে

**ব্যবহারকারীর সিদ্ধান্ত (2026-12-24): KalaBoot হলো Rufus source code-এর 1:1 port, Rust-এ, GPLv3 লাইসেন্সের অধীনে।** আগের clean-room নিয়ম (কোড কপি করা যাবে না) **বাতিল** — এই সিদ্ধান্ত সেটাকে প্রতিস্থাপন করে।

- **1:1 port:** Rufus-এর C source (`pbatard/rufus`, GPLv3) 1:1 Rust-এ port করা হবে — একই behaviour, একই flow, একই feature। Port করার সময় প্রতিটা module-এর মূল logic অপরিবর্তিত থাকবে; শুধু ভাষা বদলাবে (C → Rust) আর Windows API call-গুলো Rust-এর windows crate দিয়ে করা হবে।
- **লাইসেন্স GPLv3:** Rufus GPLv3-এর অধীনে, তাই port করা KalaBoot-কেও **GPLv3-এর অধীনে open source হিসেবে প্রকাশ করতে হবে** — source code প্রকাশ করা হবে (public GitHub repo), GPLv3 licence text ও copyright notice থাকবে।
- **GPL attribution:** Rufus-এর মূল লেখক (Pete Batard / Akeo Consulting) ও GPLv3-এর কৃতিত্ব (attribution) KalaBoot-এর repo, About dialog ও release note-এ স্পষ্টভাবে লেখা থাকবে। KalaBoot নিজেকে Rufus-এর "fork/port" হিসেবে পরিচয় দেবে না — নাম KalaBoot-ই থাকবে, কিন্তু GPL attribution বাধ্যতামূলক।
- **Icons/assets — যেখানে সম্ভব নিজের:** crow লোগো, KalaBoot-এর নিজের branding asset নিজের হবে। Rufus-এর icon/asset যেখানে GPLv3-এর অধীনে port করা যায়, সেখানে GPL শর্ত মেনে ব্যবহার করা যাবে; যেখানে সম্ভব, KalaBoot-এর নিজের asset বানানো হবে (বিশেষ করে লোগো ও header)।
- **Rufus-এর নাম/ট্রেডমার্ক:** KalaBoot-এর public artefact-এ Rufus-এর নাম ব্যবহার করা যাবে না — শুধু এই internal PRD-তে ও GPL attribution-এ reference হিসেবে। Orchestrator-এর codename-ও public-এ `kala-orchestrator`।
- **Port-এর যাচাই (AC-10):** প্রতিটা port করা module-এর behaviour মূল Rufus-এর সঙ্গে মিলিয়ে যাচাই করা হবে — Phase 11 review-এর পর থেকে port fidelity-ই গ্রহণের শর্ত।

### ০.৩ Rufus behaviour → KalaBoot requirement mapping (সারসংক্ষেপ)

পূর্ণ mapping §৬-এ (প্রতিটা FR-এর পাশে Rufus উৎস)। সংক্ষেপে:

| Rufus behaviour (source) | KalaBoot-এ কী হবে | KalaBoot-এ কী হবে না (v1.0) |
|---|---|---|
| `drive.c`/`dev.c` — SetupDi enumeration, USB বনাম HDD | `kalaboot-core` disk module — IOCTL + SetupDi, removable/serial/size, system-disk blocklist | — |
| `format.c` — FAT32/NTFS/exFAT/UDF/ReFS/ext, FormatEx/VDS | FAT32 (native Rust) + NTFS (Phase 31 spike-এর সিদ্ধান্ত অনুযায়ী OS format path / UEFI:NTFS split) | exFAT/UDF/ReFS/ext2/3/4 — v1.0-তে নয় |
| `iso.c` — ISO 9660/UDF/hybrid, WIM (wimlib) | ISO 9660/UDF পড়া, file extract, install.wim >4GB সামলানো | WIM split-এর পূর্ণ re-implementation নয় — spike-এ সিদ্ধান্ত |
| `hash.c` — MD5/SHA-1/SHA-256/SHA-512 | SHA-256 (লেখার আগে + পরে); MD5/SHA-1/SHA-512 checksum dialog-এ দেখানো | — |
| `badblocks.c` — pattern test, fake drive | Bad-block check 1 pass (default off, Rufus-এর মতো unchecked), fake-capacity সতর্কতা | — |
| `wue.c` — LabConfig + autounattend.xml, OOBE | Windows 11 bypass opt-in dialog — একই ৬টি option, warned, explicit | CPU POPCNT/SSE4.2 bypass-এর দাবি নয় (সম্ভব নয়) |
| `rufus.c`/`rufus.rc` — এক dialog, সব control | একই layout/flow, native Rust GUI, KalaBoot black theme | লোগো/header KalaBoot-এর নিজের asset; GPL attribution থাকবে |
| `net.c` — Windows ISO download (FIDO) | v1.0-তে নয় | ISO download — non-goal (§৮) |
| `dos.c`/`syslinux.c` — FreeDOS/MS-DOS, Syslinux/GRUB | v1.0-তে নয় (DOS bootable পরে ভাবা যাবে) | DOS/Syslinux/GRUB — non-goal |
| `vhd.c` — VHD/VHDX/FFU image | v1.0-তে নয় | Drive-to-image — non-goal |
| Windows To Go (`wue.c`/`iso.c`) | v1.0-তে নয় | Windows To Go — non-goal |
| Persistent Linux partition | v1.0-তে নয় | Persistence — non-goal |
| `localization.c` — ৩৮ ভাষা | বাংলা + ইংরেজি প্রথমে (Phase 69 i18n) | ৩৮ ভাষা v1.0-তে নয় |
| `darkmode.c` | Black theme + White Mode, WCAG 2.2 | — |

---

## ১. Product Overview (পণ্যের পরিচয়)

**KalaBoot** — Rufus-এর GPLv3 1:1 port, Rust-only — Rufus-এর মতো bootable USB টুল। ISO/disk image থেকে bootable USB বানায়, Windows-এ প্রথমে (v1.0), macOS/Linux পরে (Phase 85–89)।

**এক লাইনে:** Rufus-এর গতি ও নিয়ন্ত্রণ + balenaEtcher-এর সহজতা + কারও চেয়ে ভালো নিরাপত্তা — একটা ছোট, হালকা, native, কালো-থিমের অ্যাপে, ০ টাকায়।

**যে সমস্যা সমাধান করে (Phase 0):**
1. ভুল partition scheme / boot mode বেছে নেওয়া (GPT বনাম MBR, UEFI বনাম BIOS) — Auto Mode নিজে ঠিক করবে।
2. যাচাই না করা ISO দিয়ে USB বানানো — লেখার আগে SHA-256 যাচাই, পরে আবার যাচাই।
3. ভুল ডিস্কে লিখে ডেটা মুছে ফেলা — system disk কখনো তালিকায় নয়, লাল সতর্কতা + double-confirm।

**যে সমস্যাগুলো KalaBoot-এ থাকবে না (hard requirement, প্রতিটা phase ও QA-তে যাচাই):**
- Rufus-এর মতো জটিল UI নয় — ৩-ক্লিক, Auto Mode।
- Ventoy-এর মতো Secure Boot MOK ঝামেলা নয় — ISO-র নিজের signed bootloader ব্যবহার হবে, ব্যবহারকারীকে MOK enroll করতে হবে না।
- balenaEtcher-এর মতো ভারী নয় — ৯৮৬ MB install, ৩৮০–৮১৫ MB memory নয়; লক্ষ্য <১০ MB install, <১০০ MB memory।
- UNetbootin/YUMI-এর মতো পুরনো UI নয় — আধুনিক, পরিষ্কার, কালো-থিম native UI।

**বাজার অবস্থান (Phase 5, Phase 6):** প্রধান বাজার Windows সাধারণ ব্যবহারকারী (Windows 11-এর ১০০ কোটি ব্যবহারকারী, Windows 10 support শেষ 14 Oct 2025); দ্বিতীয় বাজার টেকনিশিয়ান; বাংলাদেশ বিশেষ সুযোগ (বাংলা UI, হালকা আকার, পুরনো PC) — প্রধান বাজার নয়।

---

## ২. Target Users — ৩টি Persona (Phase 1, Phase 6-এ যাচাই করা)

### ২.১ রহিম — সাধারণ ব্যবহারকারী (সবচেয়ে বড় দল, কোটির ঘরে)

- **কে:** ২৫ বছর, ঢাকা, নিজের ল্যাপটপে Windows 11 install করতে চায়; কখনো bootable USB বানায়নি।
- **চায়:** ৩-ক্লিকে Windows bootable USB; GPT/MBR জানে না, জানতে চায়ও না।
- **ভয়:** ভুল ডিস্ক বেছে ফেললে সব ডেটা মুছে যাবে।
- **দরকার:** Auto Mode, পরিষ্কার সতর্কতা, ভুল-ডিস্ক ব্লক, বাংলা UI।
- **KalaBoot-এ উত্তর:** FR-01 (Auto Mode), FR-03 (ভুল-ডিস্ক ব্লক), FR-40 (বাংলা UI)।

### ২.২ সুমন — টেকনিশিয়ান (সবচেয়ে ঘন ব্যবহারকারী)

- **কে:** কম্পিউটার দোকান / সার্ভিস সেন্টার, দিনে ৫–১০টি মেশিনে Windows/Linux install করে।
- **চায়:** দ্রুত, verified write — লেখার আগে ও পরে SHA-256 যাচাই; progress-এ MB/s, বাকি সময়, bad-block check।
- **কষ্ট:** এক ISO-র জন্য Rufus, multi-boot-এর জন্য Ventoy — দুটো টুল লাগে; Ventoy-র MOK enroll গ্রাহকের সামনে বিব্রতকর; Etcher ধীর।
- **দরকার:** Rufus-এর কাছাকাছি গতি, দুই ধাপে verify, bad-block check, MOK-ছাড়া Secure Boot।
- **KalaBoot-এ উত্তর:** FR-07 (SHA-256), FR-17 (progress), FR-21 (bad-block), FR-33 (Secure Boot)। Multi-boot v1.0-তে নয় — এই দলের একাংশ Ventoy-তেই থাকবে, সেটা মেনে নেওয়া হয়েছে (Phase 6)।

### ২.৩ তানভীর — PC Builder / Power User (সবচেয়ে দাবিদার)

- **কে:** নিজের PC বানায়, Windows + Linux দুটোই চালায়, UEFI + Legacy দুটোই চায়, TPM bypass চায়।
- **চায়:** GPT/UEFI ও MBR/BIOS দুটোই, TPM/Secure Boot bypass (যেখানে বৈধ), FAT32-র 4GB install.wim সমস্যার সমাধান।
- **কষ্ট:** FAT32-র 4GB সীমায় Windows install.wim (৫ GB+) আটকে যায়; Ventoy-র Secure Boot সমস্যা; macOS-এ Rufus চলে না।
- **দরকার:** Auto GPT/MBR + UEFI/BIOS, UEFI:NTFS-ধাঁচের সমাধান, TPM bypass opt-in, macOS/Linux পরে।
- **KalaBoot-এ উত্তর:** FR-11 (GPT/MBR), FR-12 (FAT32/NTFS), FR-22–FR-30 (TPM bypass), NG-07 (macOS/Linux পরে)।

### ২.৪ Segment 4 — শিক্ষা প্রতিষ্ঠান ও NGO (Phase 6 থেকে)

- স্কুল/কলেজ/ট্রেনিং সেন্টার — একসাথে অনেক PC-তে OS install; Linux Live USB দিয়ে ক্লাস।
- চায়: Free, সহজ, বাংলা নির্দেশনা, পুরনো PC-তে চলে (হালকা)।
- KalaBoot-এ উত্তর: সম্পূর্ণ free, হালকা, বাংলা UI — এই segment-এর জন্য বাজারে ভালো বিকল্প নেই।

---

## ৩. User Stories

| # | Persona | User Story | গ্রহণের শর্ত (সংক্ষেপ) |
|---|---|---|---|
| US-01 | রহিম | আমি একজন সাধারণ ব্যবহারকারী হিসেবে, আমি শুধু ISO আর USB বাছতে চাই, যাতে ভুল না হয় | ৩ ক্লিকে USB তৈরি; GPT/MBR/UEFI/BIOS নিজে ঠিক হয় |
| US-02 | রহিম | আমি ভুল ডিস্কে লেখার ভয় ছাড়া USB বানাতে চাই, যাতে আমার ডেটা নিরাপদ থাকে | System disk তালিকায় নেই; ভুল ডিস্কে START disabled + লাল সতর্কতা |
| US-03 | রহিম | আমি জানতে চাই ISO-টা ঠিক আছে কি না, লেখার আগেই | SHA-256 PASS না হলে লেখা শুরু হয় না |
| US-04 | সুমন | আমি একজন টেকনিশিয়ান হিসেবে, আমি দ্রুত আর যাচাই করা USB চাই, যাতে মেশিনের সামনে দাঁড়িয়ে অপেক্ষা করতে না হয় | Progress-এ MB/s + বাকি সময় + বর্তমান ফাইল; লেখার পর verify |
| US-05 | সুমন | আমি USB-র bad sector আগেই ধরতে চাই, যাতে গ্রাহকের মেশিনে বুট ব্যর্থ না হয় | Bad-block check 1 pass option; খারাপ সেক্টর পেলে সতর্কতা |
| US-06 | সুমন | আমি Secure Boot-এর মেশিনে MOK enroll ছাড়া বুট করাতে চাই | ISO-র নিজের signed bootloader; MOK ধাপ নেই |
| US-07 | তানভীর | আমি একজন PC builder হিসেবে, আমি Windows 11-এর TPM bypass আর UEFI/Legacy — দুটোই চাই | WUE dialog-এ ৬টি option, warned, opt-in |
| US-08 | তানভীর | আমি ৫ GB-র install.wim-সহ Windows ISO লিখতে চাই, FAT32-র 4GB সীমায় আটকে না গিয়ে | NTFS + UEFI:NTFS-ধাঁচের সমাধান (Phase 31 spike) |
| US-09 | সবাই | আমি অ্যাপটা ছোট আর হালকা চাই, যাতে পুরনো PC-তেও চলে | <১০ MB install, <১০০ MB memory (লক্ষ্য) |
| US-10 | সবাই | আমি কালো থিমে, বড় আর পড়তে সহজ UI চাই | Black theme + White Mode, WCAG 2.2 contrast, tall window |

---

## ৪. User Flow (ব্যবহারের ধাপ)

**Auto Mode (default, ৩ ক্লিক):**

1. USB লাগানো → KalaBoot খোলে → Device তালিকায় USB দেখায় (system disk নেই)।
2. **ক্লিক ১ — SELECT:** ISO বাছা → ISO analyse হয় (ISO 9660/UDF, BIOS/UEFI, Windows/Linux শনাক্ত) → Partition scheme, Target system, File system নিজে থেকে ঠিক হয় (Rufus-এর `rufus.c` 451–640-এর মতো allowed-filesystem logic — KalaBoot-এ নিজের Rust implementation)।
3. **ক্লিক ২ — START:** WARNING dialog — "ALL DATA WILL BE DESTROYED" + ডিস্কের নাম/size/serial দেখানো → OK।
4. Windows ISO হলে Windows User Experience dialog (opt-in bypass) → OK।
5. লেখা চলে: Format → ISO extract/copy → Bootloader → Verify-after-write → **READY**।
6. **ক্লিক ৩ — CLOSE:** USB খুলে নেওয়া।

**Advanced Mode (ঐচ্ছিক):** ব্যবহারকারী নিজে Partition scheme (GPT/MBR), Target system (UEFI/BIOS), File system (FAT32/NTFS), Cluster size, Volume label, Quick format, Bad-block check বদলাতে পারে — Rufus-এর মতোই, কিন্তু default Auto।

**ISO verify flow (FR-07):** ISO বাছলেই SHA-256 গণনা শুরু → "Verifying…" অবস্থায় START disabled → PASS হলে START enabled → FAIL হলে লাল বার্তা + START disabled, আবার যাচাই করার option।

**Wrong-disk flow (FR-03):** System disk বা non-removable disk বাছার চেষ্টা করলে — তালিকাতেই আসবে না; যদি কোনোভাবে বাছা হয়, লাল danger panel + "BLOCKED — SYSTEM DISK" + START disabled + "Do not write" / "Choose another device"।

---

## ৫. Functional Requirements (FR)

প্রতিটা FR-এর পাশে Rufus উৎস (behaviour reference) লেখা আছে — কোড নয়, behaviour।

### ৫.১ Disk Detection ও Safety

| ID | Requirement | Rufus উৎস (behaviour) | Acceptance (সংক্ষেপ) |
|---|---|---|---|
| FR-01 | **Auto Mode — ৩ ক্লিক:** ISO বাছলেই Partition scheme, Target system, File system নিজে থেকে ঠিক হবে; ব্যবহারকারীকে কিছু বুঝতে হবে না | `rufus.c` 451–640 — ISO property দেখে allowed file system/cluster গণনা; `iso.c` 634–679 — boot property শনাক্ত | US-01; Phase 67-এ নতুন ব্যবহারকারীর test |
| FR-02 | **Disk list:** USB removable disk-এর তালিকা — নাম, size, serial, drive letter; USB HDD দেখানোর option (default off) | `drive.c`/`dev.c` — `GetDevices()`, SetupDi* enumeration; USB flash বনাম HDD heuristic | তালিকায় শুধু removable; system disk কখনো নয় |
| FR-03 | **System-disk blocklist:** System disk (OS যে ডিস্কে আছে) কখনো তালিকায় আসবে না; non-removable disk-এ লেখা আটকানো হবে | Rufus-এর থেকে **শক্তিশালী** — Rufus-এ শুধু সতর্কতা dialog; KalaBoot-এ blocklist + START disabled | VM-এ system-disk test |
| FR-04 | **Disk size/serial পড়া:** প্রতিটা ডিস্কের size ও serial পড়ে UI-তে দেখানো হবে; WARNING dialog-এও দেখানো হবে | `drive.c` — geometry/extents/layout IOCTL; `RUFUS_DRIVE_INFO` (`rufus.h`) | WARNING-এ নাম + size + serial — তিনটাই |
| FR-05 | **Elevation:** Admin অধিকার ছাড়া লেখা শুরু হবে না; elevation না পেলে পরিষ্কার বার্তা (Error 5 / 0x80070005) | Rufus — admin ছাড়া format অসম্ভব (FAQ); UAC prompt | Error catalogue KB-E07 অনুযায়ী বার্তা |

### ৫.২ ISO ও Image

| ID | Requirement | Rufus উৎস (behaviour) | Acceptance (সংক্ষেপ) |
|---|---|---|---|
| FR-06 | **ISO analyse:** ISO 9660/UDF/hybrid পড়া; BIOS/UEFI bootable কি না, Windows/Linux কি না শনাক্ত করা | `iso.c` — ISO 9660, UDF, hybrid; boot property শনাক্ত; `RUFUS_IMG_REPORT` | Windows 11, Ubuntu, Debian ISO-তে test |
| FR-07 | **ISO SHA-256 verify (লেখার আগে):** ISO বাছলেই SHA-256 গণনা; expected hash থাকলে মেলানো; PASS না হলে START disabled | `hash.c` — MD5/SHA-1/SHA-256/SHA-512; Rufus checksum দেখায় কিন্তু থামায় না — KalaBoot **থামাবে** | Step 8 Figma screen; SHA-256 PASS/FAIL test |
| FR-08 | **Checksum dialog:** MD5, SHA-1, SHA-256, SHA-512 — চারটাই দেখানো হবে, copy করা যাবে | `hash.c` + checksum dialog (`rufus.c`) | চারটি hash-ই সঠিক |
| FR-09 | **DD write:** Raw sector-by-sector লেখা (DD mode) — `\\.\PhysicalDriveN` lock/dismount করে | `format.c` — DD write, NUM_BUFFERS async; `drive.c` lock/dismount | VM-এ DD write + boot test |
| FR-10 | **ISO mode (file copy):** ISO extract করে ফাইল copy করা (Windows installer-এর জন্য) — install.wim >4GB সামলানো | `iso.c` — extract + file patch; `wue.c` — WIM handling (wimlib) | Windows 11 ISO (install.wim ৫ GB+) test |

### ৫.৩ Format ও Partition

| ID | Requirement | Rufus উৎস (behaviour) | Acceptance (সংক্ষেপ) |
|---|---|---|---|
| FR-11 | **Partition scheme:** GPT (UEFI) ও MBR (BIOS) — Auto Mode-এ ISO দেখে ঠিক হবে; Advanced-এ বদলানো যাবে | `format.c` — GPT/MBR/SFD partition; `drive.c` partition management | GPT+UEFI, MBR+BIOS — দুটোতেই VM boot |
| FR-12 | **File system:** FAT32 (default) ও NTFS; cluster size বাছা যাবে (4096 Default) | `format.c` — `FormatPartition()`, FormatEx callback, VDS; FS তালিকা FAT16/FAT32/NTFS/exFAT/UDF/ReFS/ext | FAT32 ও NTFS — দুটোতেই format + boot |
| FR-13 | **NTFS + UEFI:NTFS:** NTFS partition-এ UEFI boot — ছোট FAT32 boot partition + NTFS data partition (Rufus-ধাঁচের split) | `res/uefi/uefi-ntfs.img` + `format.c` — UEFI:NTFS driver | **Phase 31 spike-এর সিদ্ধান্তের ওপর নির্ভরশীল** — spike-এ সমাধান না মিললে এই FR বদলাতে হবে |
| FR-14 | **FAT32 4GB সীমা:** install.wim >4GB হলে ব্যবহারকারীকে জানানো হবে — NTFS-এ যাওয়া, অথবা WIM split-এর পরামর্শ | Rufus — UEFI:NTFS দিয়ে সমাধান; FAT32-তে 4GB সীমা | ৫ GB install.wim-এ FAT32 বাছলে সতর্কতা |
| FR-15 | **Quick format (default on) ও Full format:** Quick format default; Full format-এ bad-block check | `format.c` — quick/full format | দুটোতেই test |
| FR-16 | **Volume label ও extended label:** Volume label বাছা যাবে; "Create extended label and icon files" option | `rufus.c` — label handling | Label ঠিকভাবে লেখা হয় |

### ৫.৪ Write, Progress, Verify

| ID | Requirement | Rufus উৎস (behaviour) | Acceptance (সংক্ষেপ) |
|---|---|---|---|
| FR-17 | **Progress:** %, MB/s, বাকি সময়, বর্তমান ফাইলের নাম — একটাই status state (READY → Verifying → Writing → Verifying → Done/READY) | `format.c` — `format_percent`, task number; `rufus.c` progress/log | Status state machine (design-tokens.md KB-UI-12) |
| FR-18 | **Cancel:** লেখা মাঝপথে থামানো যাবে; অর্ধেক লেখা disk "ভালো" বলে দেখানো যাবে না | Rufus — cancel support; `format.c` FormatEx callback FALSE দিলে থামে | Cancel-এর পর disk "incomplete" হিসেবে চিহ্নিত |
| FR-19 | **Verify-after-write:** লেখার পর আবার পড়ে SHA-256 মেলানো; মিললে READY, না মিললে error | Rufus-এর থেকে **শক্তিশালী** — Rufus-এ লেখার পর যাচাই নেই (bad-block check ছাড়া); KalaBoot-এ default verify | Verify PASS/FAIL test |
| FR-20 | **Log:** সব কাজের log — UI-তে log area, Save Log-এ ফাইল হিসেবে সংরক্ষণ | `stdio.c` — log window; Rufus "easily accessible log" | Log-এ প্রতিটা ধাপের সময় + ফল |
| FR-21 | **Bad-block check:** 1 pass option (default unchecked, Rufus-এর মতো); pattern test দিয়ে fake-capacity drive ধরা | `badblocks.c` — pattern test, fake flash drive ধরা | 1 pass test; fake drive-এ সতর্কতা |

### ৫.৫ Windows 11 Bypass (opt-in, warned)

| ID | Requirement | Rufus উৎস (behaviour) | Acceptance (সংক্ষেপ) |
|---|---|---|---|
| FR-22 | **Windows User Experience dialog:** Windows 11 ISO বাছলে START চাপলে dialog খুলবে — ৬টি option | `wue.c` — Windows User Experience dialog | Dialog-এর ৬টি option-ই কাজ করে |
| FR-23 | **Bypass option ১:** Remove requirement for 4GB+ RAM, Secure Boot and TPM 2.0 | `wue.c` — `BypassTPMCheck`, `BypassSecureBootCheck`, `BypassRAMCheck` (DWORD=1, `HKLM\SYSTEM\Setup\LabConfig`) + `autounattend.xml` | Registry value USB-তে লেখা হয় |
| FR-24 | **Bypass option ২:** Remove requirement for an online Microsoft account | `wue.c` — OOBE parameter | Local account দিয়ে setup চলে |
| FR-25 | **Bypass option ৩:** Create a local account with username | `wue.c` — OOBE local account | Username preset হয় |
| FR-26 | **Bypass option ৪:** Set regional options to the same values as this user's | `wue.c` — regional OOBE | Regional option preset হয় |
| FR-27 | **Bypass option ৫:** Disable data collection (privacy questions skip) | `wue.c` — OOBE privacy | Privacy question skip হয় |
| FR-28 | **Bypass option ৬:** Disable BitLocker automatic device encryption | `wue.c` — BitLocker auto-encryption বন্ধ | BitLocker auto-encrypt হয় না |
| FR-29 | **সীমা — যা দাবি করা যাবে না:** CPU-র POPCNT/SSE4.2 শর্ত (Windows 11 24H2+) bypass করা যায় না — UI-তে এটা স্পষ্ট লেখা থাকবে | Rufus-ও পারে না (24H2 থেকে); XDA/rufus.tools-এ নিশ্চিত | UI-তে সতর্কতা লেখা আছে |
| FR-30 | **সতর্কতা:** Bypass মানে Microsoft-এর "unsupported" install — ব্যবহারকারীকে স্পষ্ট জানাতে হবে, update-এর নিশ্চয়তা নেই | Rufus FAQ + Microsoft lifecycle | Dialog-এ সতর্কতা লেখা আছে |

### ৫.৬ Bootloader ও Boot

| ID | Requirement | Rufus উৎস (behaviour) | Acceptance (সংক্ষেপ) |
|---|---|---|---|
| FR-31 | **MBR boot record:** MBR scheme-এ boot record লেখা + যাচাই | `format.c`/`drive.c` — MBR লেখা ও যাচাই; `ms-sys` | VM-এ MBR/BIOS boot |
| FR-32 | **GPT + UEFI boot:** GPT partition + EFI boot ফাইল; UEFI:NTFS (FR-13) | `format.c` — GPT; `res/uefi/` | VM-এ GPT/UEFI boot (QEMU+OVMF) |
| FR-33 | **Secure Boot:** ISO-র নিজের signed bootloader ব্যবহার হবে — MOK enroll লাগবে না; নিজের self-signed bootloader ship করা যাবে না | Rufus — Secure Boot compatible (ISO-র signed bootloader); 2011 cert expire (2026) — Phase 4 R6 | Secure Boot on VM-এ boot test |
| FR-34 | **Runtime UEFI validation:** লেখা USB UEFI-তে বুট হবে কি না — লেখার আগেই যাচাই (Rufus-এর runtime validation-এর মতো) | Rufus README — "runtime validation of UEFI bootable media" | Invalid ISO-তে সতর্কতা |

### ৫.৭ UI ও Settings

| ID | Requirement | Rufus উৎস (behaviour) | Acceptance (সংক্ষেপ) |
|---|---|---|---|
| FR-35 | **Main screen layout:** Rufus layout same-to-same — Drive Properties, Device, Boot selection, Image option, Partition scheme, Target system, Format Options, Volume label, File system, Cluster size, Quick format, extended label, bad blocks, Status, START/CANCEL, log | `rufus.rc` 33–84 (IDD_DIALOG) + `rufus.c` control handles | Figma ৮ screen-এর সঙ্গে মিল; KB-UI audit |
| FR-36 | **Tall window:** Rufus-এর চেয়ে বড় height, spacious layout, বড় START/progress, পড়তে সহজ ফন্ট | ব্যবহারকারীর সিদ্ধান্ত (2026-12-24) | Figma-তে tall layout |
| FR-37 | **Black theme + White Mode:** Black theme default-এর পাশে White Mode; theme default system-based; ব্যবহারকারী override করতে পারবে | `darkmode.c` — Rufus-এর dark mode; KalaBoot-এ দুটো theme + system default | WCAG 2.2 contrast (§৭) |
| FR-38 | **Crow logo:** সাদা কাকের লোগো, KalaBoot — Bootable USB Creator header | KalaBoot-এর নিজের asset — Rufus logo কপি নয় | Figma approved design |
| FR-39 | **Settings screen:** ভাষা, theme, update, telemetry opt-in (default OFF) | Rufus settings (`rufus.ini`, `%APPDATA%\Rufus\`) — KalaBoot-এ নিজের settings | Settings save হয় |
| FR-40 | **ভাষা:** বাংলা + ইংরেজি প্রথমে; বাকি ভাষা পরে | `localization.c` — Rufus-এ ৩৮ ভাষা; KalaBoot-এ Phase 69 i18n | বাংলা UI সম্পূর্ণ |

---

## ৬. Non-Functional Requirements (NFR)

| ID | Requirement | লক্ষ্য / মাপ | উৎস |
|---|---|---|---|
| NFR-01 | **আকার** | Install/download <১০ MB (লক্ষ্য) | Phase 4, Phase 5 — Rufus ১.৯ MB benchmark; Etcher ৯৮৬ MB-র বিপরীত |
| NFR-02 | **মেমরি** | চলার সময় <১০০ MB (লক্ষ্য) | Phase 4 — Rufus ~৯৯ MB; Etcher ৩৮০–৮১৫ MB-র বিপরীত |
| NFR-03 | **গতি** | Rufus-এর কাছাকাছি বা দ্রুত (Phase 67-এ মাপা হবে) | Phase 5 — Rufus benchmark |
| NFR-04 | **Startup** | দ্রুত চালু — Electron-এর মতো ৩–৪ সেকেন্ড নয় | Phase 5 — Etcher launch ধীর |
| NFR-05 | **নিরাপত্তা — ভুল ডিস্ক** | ভুল ডিস্কে লেখার ঘটনা **শূন্য** — prevention-only, detection নয় | Phase 4 R7 (CRITICAL) |
| NFR-06 | **নিরাপত্তা — ISO parser** | ISO parser bounded/fuzzed — ভাঙা ISO-তে crash নয় | Phase 4, error research KB-E03 |
| NFR-07 | **নিরাপত্তা — supply chain** | cargo-deny/audit, SBOM, pinned dependency | Phase 4 |
| NFR-08 | **Accessibility — contrast** | WCAG 2.2: normal text ≥4.5:1, large text ≥3:1, UI component ও focus indicator ≥3:1 | design-tokens.md (KB-UI-20) |
| NFR-09 | **Accessibility — keyboard/screen reader** | Tab/Enter/Space-এ পুরো flow; screen reader-এ প্রতিটা control-এর নাম পড়া যায় | Phase 68 |
| NFR-10 | **Reliability** | লেখার পর verify ১০০%; VM-এ boot test ১০০% | Phase 8 (pending — লক্ষ্য হিসেবে, মাপা হয়নি) |
| NFR-11 | **Telemetry** | Default OFF, opt-in মাত্র, কোনো ব্যক্তিগত তথ্য নয় | Phase 4, Phase 75 |
| NFR-12 | **Portable** | Single portable .exe, install লাগে না (Rufus-এর মতো) | Rufus README — "Small footprint. No installation required." |
| NFR-13 | **ভাষা** | Rust-only — কোনো web UI, Tauri, egui/Iced/Slint নয়; native GUI মাত্র | ব্যবহারকারীর সিদ্ধান্ত |
| NFR-14 | **GPLv3 1:1 port** | Rufus source (`pbatard/rufus`) 1:1 Rust-এ port করা হবে; KalaBoot GPLv3-এর অধীনে open source হিসেবে প্রকাশিত হবে, source প্রকাশ করা হবে, GPL attribution (মূল লেখক ও লাইসেন্স) repo/About/release note-এ থাকবে; লোগো/branding asset যেখানে সম্ভব KalaBoot-এর নিজের | §০.২, ব্যবহারকারীর সিদ্ধান্ত 2026-12-24 |

**সবুজ রঙের নিয়ম (design-tokens.md):** START/progress-এ শুধু `#0B6E2F` — সাদা লেখায় 6.39:1, WCAG AA পাস। নিষিদ্ধ সবুজ: `#00BD23`, `#239654`, `#009238`, `#2FFF7C` ইত্যাদি (সব AA ফেল)।

---

## ৭. Scope — v1.0-এ যা থাকবে

| এলাকা | v1.0-এ থাকবে |
|---|---|
| Platform (host) | **Windows মাত্র** (Windows 8+ — Rufus-এর মতো; সঠিক minimum Phase 14-এ) |
| ISO | এক ISO, এক USB — Windows 11/10, Ubuntu, Debian, Linux Live |
| Boot | BIOS/MBR ও UEFI/GPT — Auto Mode-এ ISO দেখে ঠিক হবে |
| Format | FAT32 (native Rust) + NTFS (Phase 31 spike-এর সিদ্ধান্ত অনুযায়ী) |
| Verify | SHA-256 লেখার আগে + লেখার পর |
| Safety | System-disk blocklist, লাল সতর্কতা, double-confirm, bad-block check |
| Windows bypass | FR-22–FR-30 (opt-in, warned) |
| UI | একটাই main screen + WARNING dialog + WUE dialog + checksum dialog + Settings; Black theme + White Mode; বাংলা + ইংরেজি |
| Distribution | GitHub Releases (free), portable .exe |

---

## ৮. Non-Goals — v1.0-এ যা থাকবে না

| # | থাকবে না | কেন | Rufus-এ আছে কি? |
|---|---|---|---|
| NG-01 | ISO download (Microsoft Windows ISO, UEFI Shell) | v1.0-র scope ছোট রাখা; পরে আলাদা ধাপে | হ্যাঁ (`net.c`, FIDO) — KalaBoot-এ পরে |
| NG-02 | Multi-boot (এক USB-তে অনেক ISO) | Ventoy/YUMI/E2B ইতিমধ্যে ভালো করে; এক ISO-কে নিখুঁত করা প্রথমে | না (Ventoy-র কাজ) |
| NG-03 | Windows To Go (portable Windows) | Installer USB আর portable Windows আলাদা জিনিস | হ্যাঁ (`wue.c`) — KalaBoot-এ নয় |
| NG-04 | DOS bootable (FreeDOS/MS-DOS), Syslinux/GRUB | v1.0-তে নয়; পরে ভাবা যাবে | হ্যাঁ (`dos.c`, `syslinux.c`) |
| NG-05 | Persistent Linux partition | v1.0-তে নয় | হ্যাঁ |
| NG-06 | Drive-to-image (VHD/VHDX/FFU save) | v1.0-তে নয় | হ্যাঁ (`vhd.c`) |
| NG-07 | macOS/Linux host | v1.0 Windows মাত্র; macOS Phase 85–86, Linux Phase 87–88 | Rufus Windows-only |
| NG-08 | exFAT/UDF/ReFS/ext2/3/4 format | v1.0-তে FAT32 + NTFS মাত্র | হ্যাঁ (`format.c`) — KalaBoot-এ পরে |
| NG-09 | ৩৮ ভাষা | বাংলা + ইংরেজি প্রথমে | হ্যাঁ (৩৮ ভাষা) |
| NG-10 | Paid feature / paywall / trial সীমা | সম্পূর্ণ free — কোনো feature paywall-এ নয় | Rufus free; WinToUSB/PowerISO-র paywall-এর বিপরীত |

---

## ৯. UI Reference (অনুমোদিত design)

- **অনুমোদিত design (ব্যবহারকারী, 2026-12-24):** কালো থিম, সাদা কাক লোগো, লম্বা window, `KalaBoot — Bootable USB Creator` header, GPT / UEFI (non-CSM), NTFS, `WINDOWS11_23H2` label, সবুজ START বোতাম, 86% progress + MB/s + file copy detail।
- **Final combined UI (save করা):** `~/workspace/kalaboot/docs/ui/kalaboot-final-ui-approved.webp` — Rufus layout + crow header style, আয়তাকার progress bar, crisp/sharp।
- **Final main screen reference (2026-12-24):** Rufus 3.20.1929-ধাঁচের layout (KalaBoot v1.0 reference) — Device `CCCOMA_X64FRE_EN-GB_DV9 (F:) [8 GB]`, Boot selection `Win11_22H2_EnglishInternational_x64.iso`, Image option Standard Windows installation, GPT, UEFI (non CSM), Volume label `CCCOMA_X64FRE_EN-GB_DV9`, NTFS, Cluster 4096 bytes (Default), Quick format + extended label checked, bad blocks 1 pass, Status সবুজ progress "Copying ISO files: 86.0%", START/CANCEL, নিচে `F:\sources\install.wim (4.4 GB) 00:00:46`।
- **Figma space:** "KalaBoot Figma UI" — ৮টি screen (Step 1–8: main, Ubuntu, download dialog, WUE dialog, checksum dialog, settings, wrong-disk warning, ISO verify)।
- **UI audit:** KB-UI-01–23 fix করা; design tokens `docs/ui/design-tokens.md` — `--kb-green #0B6E2F`, `--kb-danger #C81E1E`, `--kb-warning #FFC400`, `--kb-info #005FCC`।
- **UI approval:** দেওয়া হয়েছে (2026-12-24) — GUI code এই design অনুযায়ী বানানো যাবে।

---

## ১০. Acceptance Criteria — রূপরেখা (Phase 15-এ পূর্ণাঙ্গ হবে)

এই ধাপে রূপরেখা মাত্র — পূর্ণাঙ্গ acceptance criteria Phase 15-এ লেখা হবে।

| # | শর্ত | কীভাবে যাচাই হবে |
|---|---|---|
| AC-01 | নতুন ব্যবহারকারী ৩ ক্লিকে bootable USB বানাতে পারে | নতুন ব্যবহারকারীর test (Phase 67) |
| AC-02 | ভুল ডিস্কে লেখার ঘটনা শূন্য | VM-এ system-disk test; code review (Phase 43, 70) |
| AC-03 | ISO SHA-256 verify লেখার আগেই হয়; FAIL হলে লেখা শুরু হয় না | Step 8 test |
| AC-04 | লেখার পর verify ১০০% | FR-19 test |
| AC-05 | VM-এ GPT/UEFI ও MBR/BIOS — দুটোতেই boot হয় (QEMU+OVMF) | E2E VM test (Phase 65) |
| AC-06 | Windows 11 ISO (install.wim >4GB) NTFS-এ লেখা যায় ও বুট হয় | FR-13/FR-14 test |
| AC-07 | WCAG 2.2 contrast — সব থিমে পাস | design-tokens gate (Phase 68) |
| AC-08 | <১০ MB install, <১০০ MB memory (লক্ষ্য) | Phase 67 performance test |
| AC-09 | কোনো critical bug নেই; সব test পাস | Phase 60–69 quality gate |
| AC-10 | GPLv3 1:1 port যাচাই পাস — Rufus source 1:1 Rust-এ port করা হয়েছে, KalaBoot GPLv3-এর অধীনে open source, source প্রকাশিত, GPL attribution আছে | Phase 11 review — port fidelity audit + licence check |

**দ্রষ্টব্য:** AC-08-এর সংখ্যা (লক্ষ্য) Phase 8 (Success Metrics) pending থাকায় এখনো চূড়ান্ত নয় — Phase 8 হলে এই টেবিল হালনাগাদ করতে হবে। একইভাবে Phase 7 (Pricing) pending থাকায় PRD-তে কোনো pricing section নেই — Phase 7 শেষ হলে যোগ করতে হবে।

---

## ১১. Open Questions ও Risks (Phase 11-এ যাচাই)

| # | প্রশ্ন / ঝুঁকি | অবস্থা |
|---|---|---|
| OQ-01 | NTFS লেখার পথ — OS format path না UEFI:NTFS split? | Phase 31 spike-এ সিদ্ধান্ত; FR-13 এর ওপর নির্ভরশীল (Phase 4 R1) |
| OQ-02 | GUI framework — raw Win32 না WinUI 3? | Phase 32 spike-এ সিদ্ধান্ত (Phase 4 R2) |
| OQ-03 | KalaBoot-এর লাইসেন্স কী হবে? | **সমাধান হয়েছে (2026-12-24): GPLv3** — Rufus-এর 1:1 port হিসেবে KalaBoot GPLv3 open source; §০.২ ও NFR-14 দেখুন |
| OQ-04 | KalaBoot নাম/trademark/domain যাচাই | প্রকাশের আগে (Phase 83-এর আগে) — Phase 4 R5 |
| OQ-05 | Signing — paid cert ছাড়া SmartScreen সতর্কতা কীভাবে সামলানো হবে? | Phase 72 — self-sign + GitHub attestations (Phase 4 R3) |
| OQ-06 | TPM bypass — v1.0-তে রাখা হবে কি না? (Microsoft "unsupported") | Phase 14-এ সিদ্ধান্ত (Phase 4 R8) |
| OQ-07 | Phase 7/8/9 pending — pricing, success metrics, Go/No-Go লিখিতভাবে বাকি | এই PRD Draft থাকবে যতক্ষণ না Phase 7–9 শেষ হয় |

---

## ১২. Traceability — Phase 3 PRD থেকে এই Draft-এ কী যোগ হলো

| Phase 3-এ ছিল | এই Draft-এ যোগ হলো |
|---|---|
| ISO থেকে bootable USB, DD write, FAT32, GPT/UEFI, MBR/BIOS | FR-01–FR-16 — Rufus source-এর module অনুযায়ী ভাগ করা, প্রতিটার Rufus উৎস লেখা |
| Disk detection, SHA-256 verify | FR-02–FR-08, FR-17–FR-21 — bad-block, checksum dialog, verify-after-write যোগ |
| Windows 11 TPM/Secure Boot bypass | FR-22–FR-30 — ৬টি WUE option আলাদা করে, LabConfig registry value-সহ, POPCNT সীমা লেখা |
| Progress/Cancel/bad-block, READY | FR-17–FR-20 — status state machine, cancel-এর পর incomplete চিহ্নিত করা |
| Rufus layout same-to-same, black theme, White Mode, WCAG | FR-35–FR-40 + §৯ — final main screen reference, ৮টি Figma screen, design tokens |
| করবে না: ISO download, multi-boot, macOS/Linux | §৮ — ১০টি non-goal, প্রতিটার Rufus-এ আছে কি না লেখা |
| — | §০ — Rufus source অধ্যয়ন ও GPLv3 1:1 port নিয়ম (clean-room নিয়ম বাতিল, 2026-12-24) |
| — | §৩ — ১০টি user story, §৪ — Auto Mode flow, §১০ — acceptance রূপরেখা, §১১ — open questions |

---

## ১৩. তথ্যসূত্র

- Phase 0–3 report: `docs/phase-0-1-2-3-report.md`
- Phase 4 report: `docs/phase-4-planning-and-budget.md` (canonical Phase 5–99 plan, budget ০, risk register R1–R12)
- Phase 5 report: `docs/phase-5-competitor-research.md` (১১টি প্রতিযোগী, Rufus 4.16, Ventoy 1.1.19, balenaEtcher 2.1.12)
- Phase 6 report: `docs/phase-6-market-research.md` (বাজার, Windows 11 ১০০ কোটি, বাংলাদেশ)
- Rufus source (public, 2026-12-24): https://github.com/pbatard/rufus — README, `src/Makefile.am` (v4.16), `src/` listing (GitHub API), DeepWiki architecture সারাংশ — **KalaBoot-এর GPLv3 1:1 port-এর মূল source (licence: GNU GPL v3.0)**
- Rufus WUE / LabConfig: https://rufus.tools/guide-windows-11-bypass.html ; https://devquarry.net/install-windows-11-on-unsupported-pc/ (wue.c-র LabConfig value নিশ্চিত)
- UI: `docs/ui/design-tokens.md`, `docs/ui/kalaboot-final-ui-approved.webp`, `docs/ui-ux-audit-report-2026-12-24.md` (KB-UI-01–23), Figma space "KalaBoot Figma UI" (৮টি screen)
- Error catalogue: `research_notes/kalaboot-error-research-20261223-1709/report.md` (KB-E01–KB-E20)
- Deep research: `research_notes/kalaboot-deep-research-20261223-1654/report.md`

---

## ১৪. পরের ধাপ

**Phase 11 — PRD Review:** এই Draft-এর ভুল, ফাঁক, বিরোধ খোঁজা — বিশেষ করে OQ-01–OQ-07, আর Phase 7/8/9 pending থাকায় §১০ ও §১৩-এর সংখ্যা আবার যাচাই করা। তারপর Phase 12 (Scope), Phase 13 (Non-Goals), Phase 14 (Requirements), Phase 15 (Acceptance Criteria — M1 PRD অনুমোদন, G15)।
