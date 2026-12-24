# KalaBoot — Phase 11–19: PRD Review ও Scope (চূড়ান্ত)

**তারিখ:** 2026-12-24
**অবস্থা:** Phase 11–19 সম্পূর্ণ — PRD Review, Scope, Non-Goals, Requirements, Acceptance Criteria, Milestones, Budget, Team, Risk Register
**আগের ধাপ:** Phase 10 (PRD Draft) শেষ; Phase 4 (Planning and Budget, বাজেট ০), Phase 5 (Competitor Research, ১১টি প্রতিযোগী), Phase 6 (Market Research) শেষ
**বাজেট সিদ্ধান্ত (ব্যবহারকারী, 2026-12-24): সব free-তে, ০ বাজেট।**
**লাইসেন্স সিদ্ধান্ত (ব্যবহারকারী, 2026-12-24): KalaBoot হলো Rufus source (`pbatard/rufus`)-এর GPLv3 1:1 port, Rust-এ — GPLv3 open source, source প্রকাশিত, GPL attribution বাধ্যতামূলক।** এই সিদ্ধান্ত Phase 10 PRD-র clean-room নিয়মকে প্রতিস্থাপন করেছে; PRD ফাইল (`docs/phase-10-prd-draft.md`)-এ §০.২, NFR-14, AC-10, OQ-03 ও changelog হালনাগাদ করা হয়েছে।

> **এই ডক কী:** Phase 11 (PRD Review) থেকে Phase 19 (Risk Register) পর্যন্ত ৯টি phase-এর একত্রিত প্রতিবেদন। Phase 16 (Milestones) ও Phase 17 (Budget)-এর কাজ Phase 4-এই করা হয়েছিল — এখানে শুধু যাচাই ও পুনঃনিশ্চিত করা হয়েছে, আবার বানানো হয়নি। Phase 7/8/9 (Pricing, Success Metrics, Go/No-Go) এখনো PENDING — তাই PRD এখনো **Draft** অবস্থায় আছে; এই ডক সেই সীমা মেনেই scope ও acceptance চূড়ান্ত করেছে, আর Phase 7–9 শেষ হলে যা আবার যাচাই করতে হবে তা §৯-এ লেখা আছে।

---

## ১. সারসংক্ষেপ — প্রথমে উত্তর

| বিষয় | উত্তর |
|---|---|
| PRD review-এ ভুল/ফাঁক/বিরোধ পাওয়া গেছে | **১৪টি** — ১টি বড় (লাইসেন্স: clean-room বনাম GPLv3 port), ৯টি ভুল FR রেফারেন্স, ৪টি ফাঁক/বিরোধ |
| ঠিক করা হয়েছে | **সব ১৪টি** — লাইসেন্স PRD-তে হালনাগাদ, FR রেফারেন্স PRD-তে ঠিক করা, বাকিগুলোর সিদ্ধান্ত/সুপারিশ এই ডকে লেখা |
| চূড়ান্ত v1.0 scope | Windows host মাত্র, এক ISO → এক USB, FAT32 + NTFS, GPT/MBR + UEFI/BIOS, SHA-256 verify আগে ও পরে, ভুল-ডিস্ক ব্লক |
| Non-goal | **১০টি** (§৪ দেখুন) |
| চূড়ান্ত requirement | **৪০টি FR + ১৪টি NFR** (§৫ দেখুন) |
| Acceptance criteria | **AC-01–AC-10 চূড়ান্ত** (§৬ দেখুন) |
| Milestone | **M1–M6** — M1 PRD অনুমোদন (G15) → M6 তিন platform (G89) |
| বাজেট | **০ টাকা — পুনঃনিশ্চিত** (§৭ দেখুন) |
| সবচেয়ে বড় ঝুঁকি | **R7 ভুল disk-এ লেখা (CRITICAL)** ও **R1 NTFS লেখা (HIGH)**; signing (R3) ও trademark (R4/R5) খোলা আছে |
| সিদ্ধান্ত | **GO বহাল** — Phase 0, 5 ও 6-এর GO সিদ্ধান্তে কোনো বদল নেই |

---

## ২. Phase 11 — PRD Review: যা পাওয়া গেছে ও ঠিক করা হয়েছে

Phase 10-এর PRD Draft (`docs/phase-10-prd-draft.md`) পুরোটা পড়ে, Phase 4/5/6-এর সঙ্গে মিলিয়ে যাচাই করা হয়েছে। মোট **১৪টি** সমস্যা পাওয়া গেছে।

### ২.১ বড় বিরোধ — লাইসেন্স (ঠিক করা হয়েছে)

| # | সমস্যা | কী ঠিক করা হয়েছে |
|---|---|---|
| F-01 | **লাইসেন্স বিরোধ (CRITICAL):** PRD-র §০.২-তে clean-room নিয়ম ছিল — "Rufus-এর কোনো source code কপি করা যাবে না" — কিন্তু ব্যবহারকারী 2026-12-24-এ সিদ্ধান্ত নিয়েছেন KalaBoot হবে Rufus source-এর **GPLv3 1:1 port, Rust-এ**। দুটো একসাথে চলতে পারে না। | PRD-তে §০.২ পুরো বদলে **"GPLv3 1:1 port নিয়ম"** লেখা হয়েছে; §০.১-এর ভূমিকা, §০.৩-এর mapping row, §১-এর পরিচয়, §১২-এর traceability row, §১৩-এর তথ্যসূত্র — সব হালনাগাদ। **NFR-14** এখন "GPLv3 1:1 port" (আগে "Clean-room")। **AC-10** এখন port fidelity + GPL attribution যাচাই (আগে clean-room যাচাই)। **OQ-03** (লাইসেন্স কী হবে?) সমাধান হয়েছে বলে চিহ্নিত। PRD-র ওপরে changelog যোগ করা হয়েছে (2026-12-24)। |
| F-02 | **লাইসেন্স পরিবর্তনের পার্শ্ব-প্রভাব:** 1:1 port মানে Phase 30–39-এর spike ও Phase 40–49-এর core কাজের ধরন বদলাবে — "নতুন করে লেখা" নয়, "port করা"। NTFS spike (Phase 31)-এ Rufus-এর `format.c`/`res/uefi/uefi-ntfs.img`-এর port-ই প্রথম পথ হবে, OS format path দ্বিতীয়। | এই ডকের §৮-এ R1-এর পরিকল্পনা হালনাগাদ করা হয়েছে — port-কে প্রথম পথ হিসেবে লেখা হয়েছে। Phase 31 spike-এর সিদ্ধান্তের ওপর FR-13-এর নির্ভরতা বহাল আছে। |

### ২.২ ভুল FR রেফারেন্স — §২ (Persona) ও §৪ (User Flow) (ঠিক করা হয়েছে)

PRD-র §২-এর persona-তে ও §৪-এর flow-তে FR নম্বর ভুল লেখা ছিল — FR টেবিলের (§৫) আসল নম্বরের সঙ্গে মিলছিল না। সবগুলো PRD ফাইলে ঠিক করা হয়েছে:

| # | কোথায় | ভুল ছিল | ঠিক (FR টেবিল অনুযায়ী) |
|---|---|---|---|
| F-03 | §২.১ রহিম | ভুল-ডিস্ক ব্লক FR-06, বাংলা UI FR-12 | ভুল-ডিস্ক ব্লক **FR-03**, বাংলা UI **FR-40** |
| F-04 | §২.২ সুমন | progress FR-08, bad-block FR-09, Secure Boot FR-11 | progress **FR-17**, bad-block **FR-21**, Secure Boot **FR-33** (SHA-256 FR-07 ঠিক ছিল) |
| F-05 | §২.৩ তানভীর | GPT/MBR FR-02, FAT32/NTFS FR-03, TPM bypass FR-10, macOS/Linux FR-13 | GPT/MBR **FR-11**, FAT32/NTFS **FR-12**, TPM bypass **FR-22–FR-30**, macOS/Linux **NG-07** (FR নয়, non-goal) |
| F-06 | §৪ wrong-disk flow | FR-06 লেখা ছিল | **FR-03** |

### ২.৩ ভুল লেবেল ও ভুল section রেফারেন্স (ঠিক করা হয়েছে)

| # | সমস্যা | কী ঠিক করা হয়েছে |
|---|---|---|
| F-07 | §৯-এ "KalaBoot 3.20.1929 layout" — 3.20.1929 Rufus-এর version-ধাঁচের সংখ্যা; KalaBoot-এর কোনো version এখনো নেই, v1.0-ই প্রথম release হবে। | "Rufus 3.20.1929-ধাঁচের layout (KalaBoot v1.0 reference)" লেখা হয়েছে। |
| F-08 | PRD-র ওপরের নোটে "এই PRD-র §১৩ (Pricing)" — কিন্তু PRD-র §১৩ হলো তথ্যসূত্র; pricing-এর কোনো section PRD-তে নেই (Phase 7 pending)। একইভাবে "§১৪-এর Go/No-Go" — §১৪ হলো "পরের ধাপ"। | "Phase 7-এর Pricing সিদ্ধান্ত … Phase 9-এর Go/No-Go সিদ্ধান্ত" লেখা হয়েছে। §১০-এর দ্রষ্টব্যেও যোগ করা হয়েছে যে Phase 7 pending থাকায় PRD-তে pricing section নেই। |

### ২.৪ ফাঁক ও বিরোধ — সিদ্ধান্ত/সুপারিশ (এই ডকে নথিভুক্ত)

| # | সমস্যা | অবস্থা / সিদ্ধান্ত |
|---|---|---|
| F-09 | **FR-13 শর্তসাপেক্ষ:** NTFS + UEFI:NTFS (FR-13) Phase 31 spike-এর সিদ্ধান্তের ওপর নির্ভরশীল — spike-এ সমাধান না মিললে FR-13 বদলাতে হবে। PRD-তে এটা লেখা আছে, কিন্তু FR-13-কে "চূড়ান্ত" তালিকায় রাখা হবে কি না তা স্পষ্ট ছিল না। | **সিদ্ধান্ত:** FR-13 চূড়ান্ত তালিকায় থাকবে, তবে **শর্তসাপেক্ষ (conditional)** হিসেবে চিহ্নিত — Phase 31-এর ফল অনুযায়ী FR-13 ও AC-06 বদলাতে হতে পারে। এটা R1 ঝুঁকির অংশ (§৮)। |
| F-10 | **TPM bypass সিদ্ধান্ত খোলা (OQ-06):** PRD-তে FR-22–FR-30 (৬টি WUE bypass option) পূর্ণাঙ্গ লেখা আছে, অথচ OQ-06 বলছে "TPM bypass v1.0-তে রাখা হবে কি না — Phase 14-এ সিদ্ধান্ত"। FR লেখা আর সিদ্ধান্ত খোলা — দুটো একসাথে চলে না। | **সুপারিশ (Phase 14-এ সিদ্ধান্ত নিতে হবে):** FR-22–FR-30 **opt-in, warned** হিসেবে রাখা — ব্যবহারকারীকে স্পষ্ট জানিয়ে, Microsoft-এর "unsupported" সতর্কতাসহ। Phase 14-এ এই সুপারিশ অনুমোদন না হলে FR-22–FR-30 ও AC-06-এর সংশ্লিষ্ট অংশ বাদ যাবে। এই review কোনো ব্যবহারকারী-সিদ্ধান্ত নিজে থেকে নেয়নি। |
| F-11 | **ফাঁক — update ও telemetry-র কোনো FR নেই:** Phase 4-এর plan-এ Phase 74 (Updates, Velopack) ও Phase 75 (Telemetry opt-in) আছে, কিন্তু PRD-র ৪০টি FR-এর মধ্যে update check বা telemetry-র কোনো requirement নেই। | **সিদ্ধান্ত:** ৪০টি FR-ই চূড়ান্ত থাকবে; update/telemetry v1.0-র acceptance blocker নয়। Phase 14-এ সিদ্ধান্ত নিতে হবে এগুলো FR-41/FR-42 হিসেবে যোগ হবে কি না, নাকি Phase 74/75-এর নিজস্ব spec-এ থাকবে। NFR-11 (telemetry default OFF) বহাল আছে। |
| F-12 | **ফাঁক — settings সংরক্ষণের জায়গা:** FR-39 (Settings screen) আছে, কিন্তু settings কোথায় সংরক্ষণ হবে (registry / `%APPDATA%` / portable `.ini`) তা PRD-তে লেখা নেই। | **সিদ্ধান্ত:** Phase 14/Phase 39-এ ঠিক হবে; portable `.exe`-এর সঙ্গে সামঞ্জস্য রেখে (NFR-12) `.ini`-ধাঁচের portable settings-কে প্রথম পছন্দ হিসেবে সুপারিশ করা হলো। |
| F-13 | **পরিমাপযোগ্য লক্ষ্য চূড়ান্ত নয়:** NFR-01 (<১০ MB), NFR-02 (<১০০ MB), NFR-03 (Rufus-এর কাছাকাছি গতি), AC-08 — সবই "লক্ষ্য" হিসেবে লেখা, কারণ Phase 8 (Success Metrics) pending। | **বহাল:** এই সংখ্যাগুলো লক্ষ্য হিসেবেই থাকবে; Phase 8 শেষ হলে NFR-01–NFR-03, NFR-10 ও AC-08 হালনাগাদ করতে হবে (§৯ দেখুন)। |
| F-14 | **FR-14 ও FR-13-এর আংশিক পুনরাবৃত্তি:** FR-14 (FAT32 4GB সীমার সতর্কতা) ও FR-13 (NTFS + UEFI:NTFS) একই সমস্যার দুই দিক — দুটো আলাদা FR হিসেবে রাখা ঠিক আছে, কিন্তু FR-14-এর acceptance FR-13-এর spike-এর ওপর নির্ভর করে না, এটা স্পষ্ট করা হয়নি। | **সিদ্ধান্ত:** FR-14 স্বাধীন — FAT32-তে ৫ GB install.wim বাছলে সতর্কতা দেখাতেই হবে, FR-13-এর ফল যাই হোক। FR-13 শর্তসাপেক্ষ, FR-14 নয়। |

### ২.৫ Review-র উপসংহার

- PRD-র কাঠামো, ৪০টি FR, ১৪টি NFR, ১০টি non-goal ও ১০টি acceptance criteria — **সবই ঠিক আছে, কোনো FR বাদ দেওয়া বা নতুন FR যোগ করা হয়নি** (F-11-এর update/telemetry ছাড়া, যা Phase 14-এর সিদ্ধান্ত)।
- Phase 5 ও Phase 6-এর সঙ্গে কোনো বিরোধ নেই — বাজার গবেষণা PRD-র ৬টি চাহিদা (সহজতা, নিরাপত্তা, গতি/হালকা-ভাব, MOK-ছাড়া Secure Boot, cross-platform, free) নিশ্চিত করেছে।
- **PRD এখনো Draft** — কারণ Phase 7/8/9 pending। এই ডকের scope ও acceptance সেই সীমা মেনে চূড়ান্ত।

---

## ৩. Phase 12 — চূড়ান্ত v1.0 Scope

### ৩.১ v1.0-এ যা থাকবে

| এলাকা | v1.0 scope (চূড়ান্ত) |
|---|---|
| Platform (host) | **Windows মাত্র** (Windows 8+; সঠিক minimum Phase 14-এ নিশ্চিত হবে) |
| ISO | এক ISO, এক USB — Windows 11/10, Ubuntu, Debian, Linux Live |
| Boot | BIOS/MBR ও UEFI/GPT — Auto Mode-এ ISO দেখে ঠিক হবে |
| Format | FAT32 (native Rust) + NTFS (Phase 31 spike-এর সিদ্ধান্ত অনুযায়ী; FR-13 শর্তসাপেক্ষ) |
| Write mode | ISO mode (file copy) + DD mode (raw sector write) |
| Verify | SHA-256 লেখার আগে + লেখার পর — দুটোই |
| Safety | System-disk blocklist, লাল সতর্কতা, double-confirm, bad-block check (1 pass, default off) |
| Windows bypass | FR-22–FR-30 (opt-in, warned; Phase 14-এ চূড়ান্ত সিদ্ধান্ত — F-10 দেখুন) |
| UI | একটাই main screen + WARNING dialog + WUE dialog + checksum dialog + Settings; Black theme + White Mode (system-based default); বাংলা + ইংরেজি |
| Distribution | GitHub Releases (free), portable .exe — install লাগে না |
| Licence | **GPLv3** — Rufus source-এর 1:1 Rust port, source প্রকাশিত, GPL attribution |

### ৩.২ Scope-এর সীমা (যা v1.0-র বাইরে)

- macOS/Linux host — Phase 85–89 (M6)।
- Multi-boot, ISO download, Windows To Go, DOS/Syslinux/GRUB, persistence, drive-to-image — §৪-এর non-goal।
- ৩৮ ভাষা — বাংলা + ইংরেজি প্রথমে (Phase 69 i18n)।
- কোনো paid feature / paywall / trial সীমা নেই — সম্পূর্ণ free।

---

## ৪. Phase 13 — Non-Goals (১০টি, চূড়ান্ত)

| # | থাকবে না (v1.0) | কেন | Rufus-এ আছে কি? |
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

## ৫. Phase 14 — চূড়ান্ত Requirements (৪০ FR + ১৪ NFR)

### ৫.১ Functional Requirements (FR-01–FR-40, নিশ্চিত)

#### ৫.১.১ Disk Detection ও Safety

| ID | Requirement | অবস্থা |
|---|---|---|
| FR-01 | **Auto Mode — ৩ ক্লিক:** ISO বাছলেই Partition scheme, Target system, File system নিজে থেকে ঠিক হবে | নিশ্চিত |
| FR-02 | **Disk list:** USB removable disk-এর তালিকা — নাম, size, serial, drive letter; USB HDD দেখানোর option (default off) | নিশ্চিত |
| FR-03 | **System-disk blocklist:** System disk কখনো তালিকায় আসবে না; non-removable disk-এ লেখা আটকানো হবে | নিশ্চিত |
| FR-04 | **Disk size/serial পড়া:** প্রতিটা ডিস্কের size ও serial পড়ে UI-তে ও WARNING dialog-এ দেখানো হবে | নিশ্চিত |
| FR-05 | **Elevation:** Admin অধিকার ছাড়া লেখা শুরু হবে না; elevation না পেলে পরিষ্কার বার্তা (Error 5 / 0x80070005) | নিশ্চিত |

#### ৫.১.২ ISO ও Image

| ID | Requirement | অবস্থা |
|---|---|---|
| FR-06 | **ISO analyse:** ISO 9660/UDF/hybrid পড়া; BIOS/UEFI bootable কি না, Windows/Linux কি না শনাক্ত করা | নিশ্চিত |
| FR-07 | **ISO SHA-256 verify (লেখার আগে):** ISO বাছলেই SHA-256 গণনা; PASS না হলে START disabled | নিশ্চিত |
| FR-08 | **Checksum dialog:** MD5, SHA-1, SHA-256, SHA-512 — চারটাই দেখানো হবে, copy করা যাবে | নিশ্চিত |
| FR-09 | **DD write:** Raw sector-by-sector লেখা — `\\.\PhysicalDriveN` lock/dismount করে | নিশ্চিত |
| FR-10 | **ISO mode (file copy):** ISO extract করে ফাইল copy করা — install.wim >4GB সামলানো | নিশ্চিত |

#### ৫.১.৩ Format ও Partition

| ID | Requirement | অবস্থা |
|---|---|---|
| FR-11 | **Partition scheme:** GPT (UEFI) ও MBR (BIOS) — Auto Mode-এ ISO দেখে ঠিক হবে; Advanced-এ বদলানো যাবে | নিশ্চিত |
| FR-12 | **File system:** FAT32 (default) ও NTFS; cluster size বাছা যাবে (4096 Default) | নিশ্চিত |
| FR-13 | **NTFS + UEFI:NTFS:** NTFS partition-এ UEFI boot — ছোট FAT32 boot partition + NTFS data partition | **শর্তসাপেক্ষ — Phase 31 spike-এর সিদ্ধান্তের ওপর নির্ভরশীল (F-09)** |
| FR-14 | **FAT32 4GB সীমা:** install.wim >4GB হলে ব্যবহারকারীকে জানানো হবে — NTFS-এ যাওয়া, অথবা WIM split-এর পরামর্শ | নিশ্চিত (FR-13 থেকে স্বাধীন — F-14) |
| FR-15 | **Quick format (default on) ও Full format:** Quick format default; Full format-এ bad-block check | নিশ্চিত |
| FR-16 | **Volume label ও extended label:** Volume label বাছা যাবে; "Create extended label and icon files" option | নিশ্চিত |

#### ৫.১.৪ Write, Progress, Verify

| ID | Requirement | অবস্থা |
|---|---|---|
| FR-17 | **Progress:** %, MB/s, বাকি সময়, বর্তমান ফাইলের নাম — একটাই status state (READY → Verifying → Writing → Verifying → Done/READY) | নিশ্চিত |
| FR-18 | **Cancel:** লেখা মাঝপথে থামানো যাবে; অর্ধেক লেখা disk "ভালো" বলে দেখানো যাবে না | নিশ্চিত |
| FR-19 | **Verify-after-write:** লেখার পর আবার পড়ে SHA-256 মেলানো; মিললে READY, না মিললে error | নিশ্চিত |
| FR-20 | **Log:** সব কাজের log — UI-তে log area, Save Log-এ ফাইল হিসেবে সংরক্ষণ | নিশ্চিত |
| FR-21 | **Bad-block check:** 1 pass option (default unchecked); pattern test দিয়ে fake-capacity drive ধরা | নিশ্চিত |

#### ৫.১.৫ Windows 11 Bypass (opt-in, warned)

| ID | Requirement | অবস্থা |
|---|---|---|
| FR-22 | **Windows User Experience dialog:** Windows 11 ISO বাছলে START চাপলে dialog খুলবে — ৬টি option | নিশ্চিত (Phase 14-এ চূড়ান্ত সিদ্ধান্ত — F-10) |
| FR-23 | **Bypass ১:** Remove requirement for 4GB+ RAM, Secure Boot and TPM 2.0 (LabConfig registry) | নিশ্চিত (F-10-এর শর্তে) |
| FR-24 | **Bypass ২:** Remove requirement for an online Microsoft account | নিশ্চিত (F-10-এর শর্তে) |
| FR-25 | **Bypass ৩:** Create a local account with username | নিশ্চিত (F-10-এর শর্তে) |
| FR-26 | **Bypass ৪:** Set regional options to the same values as this user's | নিশ্চিত (F-10-এর শর্তে) |
| FR-27 | **Bypass ৫:** Disable data collection (privacy questions skip) | নিশ্চিত (F-10-এর শর্তে) |
| FR-28 | **Bypass ৬:** Disable BitLocker automatic device encryption | নিশ্চিত (F-10-এর শর্তে) |
| FR-29 | **সীমা:** CPU-র POPCNT/SSE4.2 শর্ত (Windows 11 24H2+) bypass করা যায় না — UI-তে স্পষ্ট লেখা থাকবে | নিশ্চিত |
| FR-30 | **সতর্কতা:** Bypass মানে Microsoft-এর "unsupported" install — ব্যবহারকারীকে স্পষ্ট জানাতে হবে | নিশ্চিত |

#### ৫.১.৬ Bootloader ও Boot

| ID | Requirement | অবস্থা |
|---|---|---|
| FR-31 | **MBR boot record:** MBR scheme-এ boot record লেখা + যাচাই | নিশ্চিত |
| FR-32 | **GPT + UEFI boot:** GPT partition + EFI boot ফাইল; UEFI:NTFS (FR-13) | নিশ্চিত (FR-13 শর্তসাপেক্ষ হলে এই অংশও তাই) |
| FR-33 | **Secure Boot:** ISO-র নিজের signed bootloader ব্যবহার হবে — MOK enroll লাগবে না; নিজের self-signed bootloader ship করা যাবে না | নিশ্চিত |
| FR-34 | **Runtime UEFI validation:** লেখা USB UEFI-তে বুট হবে কি না — লেখার আগেই যাচাই | নিশ্চিত |

#### ৫.১.৭ UI ও Settings

| ID | Requirement | অবস্থা |
|---|---|---|
| FR-35 | **Main screen layout:** Rufus layout same-to-same — Drive Properties, Device, Boot selection, Image option, Partition scheme, Target system, Format Options, Volume label, File system, Cluster size, Quick format, extended label, bad blocks, Status, START/CANCEL, log | নিশ্চিত |
| FR-36 | **Tall window:** Rufus-এর চেয়ে বড় height, spacious layout, বড় START/progress, পড়তে সহজ ফন্ট | নিশ্চিত |
| FR-37 | **Black theme + White Mode:** Black theme + White Mode; theme default system-based; ব্যবহারকারী override করতে পারবে | নিশ্চিত |
| FR-38 | **Crow logo:** সাদা কাকের লোগো, KalaBoot — Bootable USB Creator header (KalaBoot-এর নিজের asset) | নিশ্চিত |
| FR-39 | **Settings screen:** ভাষা, theme, update, telemetry opt-in (default OFF) | নিশ্চিত (সংরক্ষণের জায়গা Phase 14/39-এ — F-12) |
| FR-40 | **ভাষা:** বাংলা + ইংরেজি প্রথমে; বাকি ভাষা পরে | নিশ্চিত |

### ৫.২ Non-Functional Requirements (NFR-01–NFR-14, নিশ্চিত/পরিবর্তিত)

| ID | Requirement | লক্ষ্য / মাপ | অবস্থা |
|---|---|---|---|
| NFR-01 | **আকার** | Install/download <১০ MB (লক্ষ্য) | নিশ্চিত (Phase 8-এ চূড়ান্ত হবে — F-13) |
| NFR-02 | **মেমরি** | চলার সময় <১০০ MB (লক্ষ্য) | নিশ্চিত (Phase 8-এ চূড়ান্ত হবে — F-13) |
| NFR-03 | **গতি** | Rufus-এর কাছাকাছি বা দ্রুত (Phase 67-এ মাপা হবে) | নিশ্চিত (Phase 8-এ চূড়ান্ত হবে — F-13) |
| NFR-04 | **Startup** | দ্রুত চালু — Electron-এর মতো ৩–৪ সেকেন্ড নয় | নিশ্চিত |
| NFR-05 | **নিরাপত্তা — ভুল ডিস্ক** | ভুল ডিস্কে লেখার ঘটনা **শূন্য** — prevention-only, detection নয় | নিশ্চিত |
| NFR-06 | **নিরাপত্তা — ISO parser** | ISO parser bounded/fuzzed — ভাঙা ISO-তে crash নয় | নিশ্চিত |
| NFR-07 | **নিরাপত্তা — supply chain** | cargo-deny/audit, SBOM, pinned dependency | নিশ্চিত |
| NFR-08 | **Accessibility — contrast** | WCAG 2.2: normal text ≥4.5:1, large text ≥3:1, UI component ও focus indicator ≥3:1 | নিশ্চিত |
| NFR-09 | **Accessibility — keyboard/screen reader** | Tab/Enter/Space-এ পুরো flow; screen reader-এ প্রতিটা control-এর নাম পড়া যায় | নিশ্চিত |
| NFR-10 | **Reliability** | লেখার পর verify ১০০%; VM-এ boot test ১০০% | নিশ্চিত (Phase 8-এ চূড়ান্ত হবে — F-13) |
| NFR-11 | **Telemetry** | Default OFF, opt-in মাত্র, কোনো ব্যক্তিগত তথ্য নয় | নিশ্চিত |
| NFR-12 | **Portable** | Single portable .exe, install লাগে না (Rufus-এর মতো) | নিশ্চিত |
| NFR-13 | **ভাষা** | Rust-only — কোনো web UI, Tauri, egui/Iced/Slint নয়; native GUI মাত্র | নিশ্চিত |
| NFR-14 | **GPLv3 1:1 port** | Rufus source (`pbatard/rufus`) 1:1 Rust-এ port করা হবে; KalaBoot GPLv3-এর অধীনে open source, source প্রকাশিত, GPL attribution repo/About/release note-এ থাকবে; লোগো/branding asset যেখানে সম্ভব KalaBoot-এর নিজের | **পরিবর্তিত — আগে "Clean-room" ছিল (F-01)** |

**সবুজ রঙের নিয়ম (design-tokens.md):** START/progress-এ শুধু `#0B6E2F` — সাদা লেখায় 6.39:1, WCAG AA পাস। নিষিদ্ধ সবুজ: `#00BD23`, `#239654`, `#009238`, `#2FFF7C` ইত্যাদি (সব AA ফেল)।

---

## ৬. Phase 15 — Acceptance Criteria AC-01–AC-10 (চূড়ান্ত)

| # | শর্ত | কীভাবে যাচাই হবে | Phase |
|---|---|---|---|
| AC-01 | নতুন ব্যবহারকারী ৩ ক্লিকে bootable USB বানাতে পারে | নতুন ব্যবহারকারীর test | Phase 67 |
| AC-02 | ভুল ডিস্কে লেখার ঘটনা শূন্য | VM-এ system-disk test; code review | Phase 43, 70 |
| AC-03 | ISO SHA-256 verify লেখার আগেই হয়; FAIL হলে লেখা শুরু হয় না | Step 8 test (Figma screen) | Phase 45, 67 |
| AC-04 | লেখার পর verify ১০০% | FR-19 test | Phase 49 |
| AC-05 | VM-এ GPT/UEFI ও MBR/BIOS — দুটোতেই boot হয় (QEMU+OVMF) | E2E VM test | Phase 65 |
| AC-06 | Windows 11 ISO (install.wim >4GB) NTFS-এ লেখা যায় ও বুট হয় | FR-13/FR-14 test | Phase 59 — **FR-13 শর্তসাপেক্ষ (F-09)** |
| AC-07 | WCAG 2.2 contrast — সব থিমে পাস | design-tokens gate | Phase 68 |
| AC-08 | <১০ MB install, <১০০ MB memory (লক্ষ্য) | Performance test | Phase 67 — **সংখ্যা Phase 8-এ চূড়ান্ত হবে (F-13)** |
| AC-09 | কোনো critical bug নেই; সব test পাস | Quality gate | Phase 60–69 |
| AC-10 | **GPLv3 1:1 port যাচাই পাস** — Rufus source 1:1 Rust-এ port করা হয়েছে, KalaBoot GPLv3-এর অধীনে open source, source প্রকাশিত, GPL attribution আছে | Port fidelity audit + licence check | Phase 11 review — **পরিবর্তিত (F-01); আগে clean-room যাচাই ছিল** |

**Milestone M1 (PRD অনুমোদন, G15)** পাসের শর্ত: AC-01–AC-10-এর এই চূড়ান্ত তালিকা + §৩-এর scope + §৪-এর non-goal — সব একসাথে অনুমোদিত।

---

## ৭. Phase 16–17 — Milestones (M1–M6) ও Budget ০ (পুনঃনিশ্চিত)

Phase 16 ও Phase 17-এর কাজ Phase 4-এই করা হয়েছিল — এখানে যাচাই করে পুনঃনিশ্চিত করা হলো, আবার বানানো হয়নি।

### ৭.১ Milestones M1–M6 (Phase 4 §৩ অনুযায়ী, যাচাই করা)

| Milestone | নাম | Gate | আনুমানিক সময় (শুরু থেকে, ক্রমান্বয়ে) |
|---|---|---|---|
| M1 | **PRD অনুমোদন** | G15 | ~দিন ২৫ |
| M2 | **Design অনুমোদন** | G29 | ~দিন ৬০ (UI ইতিমধ্যে approve — বাস্তবে আগেই হবে) |
| M3 | **Core সম্পূর্ণ** (CLI দিয়ে পুরো write+verify চলে) | G49 | ~দিন ১২০ |
| M4 | **Windows GUI সম্পূর্ণ** | G59 | ~দিন ১৬০ |
| M5 | **v1.0 Release** (GitHub Releases, free) | G82 | ~দিন ২৪০ |
| M6 | **তিন platform** (Windows + macOS + Linux) | G89 | ~দিন ২৭০ |

মোট timeline: ~২৯০ agent-কর্মদিবস ≈ ৫৮ সপ্তাহ ≈ **১৪ মাস** (ক্রমান্বয়ে); সমান্তরালে ~৮–১০ মাস। এগুলো অনুমান, প্রতিশ্রুতি নয় — Phase 31 (NTFS) ও Phase 32 (GUI) spike-এর ফলে timeline বদলাতে পারে।

### ৭.২ Budget — ০ টাকা (পুনঃনিশ্চিত)

| বিষয় | সিদ্ধান্ত |
|---|---|
| মোট নগদ বাজেট | **০ টাকা** — সব free বিকল্পে (Phase 4 §৪ অনুযায়ী) |
| Rust toolchain, editor, GitHub, CI, hosting, update, SBOM | সব free (public repo, GitHub Actions/Pages/Releases, Velopack, Syft/CycloneDX) |
| Windows code signing cert (~$200–500/বছর) | **কেনা হবে না** — self-sign + GitHub Artifact Attestations (free); SmartScreen সতর্কতা সম্পর্কে ব্যবহারকারীকে জানানো হবে |
| Apple Developer ($99/বছর) | **কেনা হবে না** — macOS-এ unsigned .app, right-click → Open |
| Domain (~$10–15/বছর) | **কেনা হবে না** — GitHub Pages-এর free ঠিকানা |
| টাকা লাগলে কী হবে | সেই ধাপ থামিয়ে ব্যবহারকারীকে জানাতে হবে — নিজে থেকে টাকা খরচ করা যাবে না; ব্যবহারকারী অনুমোদন দিলে তবেই খরচ হবে, আর বাজেট আবার লেখা হবে |
| লাইসেন্স পরিবর্তনের বাজেট-প্রভাব | **নেই** — GPLv3 1:1 port-এ কোনো paid খরচ নেই; Rufus GPLv3 source public ও free |

---

## ৮. Phase 18–19 — Team (Just-in-Time) ও Risk Register (হালনাগাদ)

### ৮.১ Team — Just-in-Time Activation (Phase 4 §৫ অনুযায়ী, যাচাই করা)

**নিয়ম:** সব agent একসাথে কাজ করবে না। যে সময় যাকে দরকার, তখন তাকে ডাকা হবে।

| সময় | Active agent/skill | Standby |
|---|---|---|
| Phase 10–19 (এই ডক) | PRD, Product, Architect, Planning, Gate, Reviewer | Design, Core |
| Phase 20–29 | UI/UX, Prototype, Color Design & Color Intelligence, Accessibility, Icon & Logo | Core, Windows |
| Phase 30–39 | Spike, Windows API Research, Build, Rust Core, DevOps/Release | GUI, Test |
| Phase 40–49 | Rust Core, Windows, Security, Test, QA/Test | GUI, macOS/Linux |
| Phase 50–59 | Windows, UI/UX, Animation, Error Research | macOS/Linux |
| Phase 60–69 | Test, QA/Test, Fuzzing, Benchmark, Accessibility, Localization | Release |
| Phase 70–79 | Security, Threat Modeling, Signing, SBOM, Update, Beta, Community | macOS/Linux |
| Phase 80–89 | DevOps/Release, Marketing, Docs, macOS, Linux | Core |
| Phase 90–99 | Maintenance, Dependency Update, Monitoring, Support, Community | সবাই, প্রয়োজনে ডাকা হবে |

**Skill (৫২টি install আছে):** Color skill (৩৭টি) Phase 20–21, 68-এ; Frontend/UI skill Phase 20–29, 50–57, 68-এ; Accessibility skill (১০টি) Phase 21, 68-এ। বাকি skill (image-to-ui, design-taste-frontend, core-web-vitals, figma, accessibility, tailwind-design-system + নতুন ২০ candidate) background-এ পরে add হবে, কোনোটা বাদ দেওয়া যাবে না — list: `docs/skills-pending-background.md`।

**লাইসেন্স পরিবর্তনের team-প্রভাব:** GPLv3 1:1 port-এর জন্য port fidelity যাচাইয়ের দায়িত্ব Reviewer/QA agent-এর — প্রতিটা port করা module-এর behaviour মূল Rufus-এর সঙ্গে মিলিয়ে যাচাই করা হবে (AC-10)। আলাদা কোনো agent লাগবে না।

### ৮.২ Risk Register (Phase 4 §৬ অনুযায়ী, হালনাগাদ)

| # | ঝুঁকি | প্রভাব | সম্ভাবনা | Free সমাধান / পরিকল্পনা | অবস্থা |
|---|---|---|---|---|---|
| R1 | **NTFS লেখা** — Rust-এ native NTFS writer নেই (hadris-ntfs read-only preview) | HIGH — Windows-এ NTFS ছাড়া বড় ISO লেখা যাবে না | নিশ্চিত | Phase 31 spike: **(a) Rufus-এর `format.c`/UEFI:NTFS-এর 1:1 Rust port — প্রথম পথ (GPLv3 port সিদ্ধান্তের পর)**; (b) Windows format API / `format.com` / VDS Rust থেকে ডাকা। "Native Rust NTFS writer" বলে দাবি করা যাবে না। FR-13 এই spike-এর ওপর নির্ভরশীল। | **খোলা — সবচেয়ে বড় technical ঝুঁকি** |
| R2 | **GUI framework** — WinUI 3 via windows-reactor preview, raw Win32 জটিল | MEDIUM | মাঝারি | Phase 32 spike-এ সিদ্ধান্ত: কম ঝুঁকির পথ (raw Win32) প্রথমে; WinUI পরে, যদি স্থিতিশীল হয়। | খোলা |
| R3 | **Signing ছাড়া SmartScreen সতর্কতা** — unsigned exe-তে Windows সতর্ক করবে | MEDIUM — ব্যবহারকারী ভয় পেতে পারে | নিশ্চিত | Self-sign + GitHub attestations; ডাউনলোড পাতায় পরিষ্কার লেখা থাকবে কেন সতর্কতা আসে, কী করতে হবে। Paid cert শুধু ব্যবহারকারীর অনুমোদনে (Phase 72-এ gate)। | খোলা |
| R4 | **Orchestrator-এর নাম "Rufus"** — আসল Rufus USB tool-এর সঙ্গে মিল, trademark/বিভ্রান্তির ঝুঁকি | MEDIUM | মাঝারি | Public artefact-এ orchestrator-কে অন্য নামে ডাকা (যেমন `kala-orchestrator`); "Rufus" শুধু private codename। **GPLv3 port সিদ্ধান্তের পর এই ঝুঁকি আরও গুরুত্বপূর্ণ** — KalaBoot public-এ নিজেকে Rufus-এর port/fork হিসেবে পরিচয় দেবে না; শুধু GPL attribution-এ Rufus-এর নাম থাকবে। | খোলা |
| R5 | **KalaBoot নাম/domain/trademark** — `*.kalaboot.org` DNS ফল আছে, "Kala" বাংলা টাইপিং অ্যাপ আছে, Kali Linux-এর সঙ্গে উচ্চারণে মিল | MEDIUM | মাঝারি | প্রকাশের আগে (Phase 83-এর আগে) free search দিয়ে আবার যাচাই; domain না কিনে GitHub Pages ঠিকানা ব্যবহার। | খোলা |
| R6 | **Secure Boot** — 2011 Microsoft cert 2026-এ expire; পুরনো ISO বুট নাও হতে পারে | MEDIUM | মাঝারি | ISO-র নিজের signed bootloader ব্যবহার (DD/copy mode-এ এমনিতেই হয়); পুরনো ISO-তে সতর্কতা দেখানো; নিজের self-signed bootloader ship করা যাবে না। | খোলা |
| R7 | **ভুল disk-এ লেখা** — agent বা ব্যবহারকারীর ভুলে system disk মুছে যাওয়া | **CRITICAL** | কম (কিন্তু প্রভাব ভয়াবহ) | একটাই safety module, removable+USB check, system disk blocklist (FR-03), double-confirm, VM-এ test, agent পরিবেশে real disk কখনো নয়। **Prevention-only** — detection নয় (NFR-05)। প্রথম real-disk write-এ ব্যবহারকারীর অনুমোদন লাগবে (G46/G65)। | **খোলা — সবচেয়ে বড় safety ঝুঁকি** |
| R8 | **Windows 11 TPM/Secure Boot bypass** — আইনি/support ঝামেলা, Microsoft "unsupported" বলে | MEDIUM | মাঝারি | শুধু explicit, warned, opt-in হিসেবে (FR-22–FR-30); অথবা v1.0-তে না রাখা। সিদ্ধান্ত Phase 14-এ (F-10)। | খোলা |
| R9 | **তিন platform = তিনগুণ UI রক্ষণাবেক্ষণ** | MEDIUM — সময় বাড়বে | নিশ্চিত | Shared Rust core একটাই; Windows প্রথমে, macOS/Linux পরে (Phase 85–89); Windows-only বেশি দিন থাকার সিদ্ধান্তও খোলা। | খোলা |
| R10 | **Skill-এর নিরাপত্তা** — skills.sh-এ ~৯,১০০ malicious skill, fake installs | MEDIUM | মাঝারি | শুধু official repo (anthropics, vercel-labs, nutlope, uizze) থেকে, SKILL.md পড়ে install; audit SKIPPED skill-গুলো UNVERIFIED হিসেবে চিহ্নিত। | খোলা |
| R11 | **Agent-এর ভুল** — agent নিজে থেকে paid কিছু কেনা, ভুল file বদলানো | HIGH | কম | Paid কাজে approval card ছাড়া কিছু হবে না; audit-এ কোনো modification নয়; release/signing/real-disk-এ gate। | খোলা |
| R12 | **Timeline পেছানো** — spike-এর ফল খারাপ হলে | MEDIUM | মাঝারি | প্রতিটা spike-এর শেষে Go/No-Go; plan বদলালে timeline আবার হিসাব করে জানানো হবে। **Phase 31 (NTFS) এখানে সবচেয়ে বড় অনিশ্চয়তা।** | খোলা |
| R13 | **GPLv3 port fidelity** — 1:1 port-এ মূল Rufus behaviour থেকে বিচ্যুতি (নতুন ঝুঁকি, এই review-তে যোগ) | MEDIUM — ভুল port মানে ভুল boot/format | মাঝারি | প্রতিটা port করা module-এর behaviour মূল Rufus-এর সঙ্গে মিলিয়ে যাচাই (AC-10); port-এর সময় মূল logic অপরিবর্তিত রাখা; GPL attribution যাচাই। | **নতুন — এই review-তে যোগ** |
| R14 | **GPLv3 compliance** — source প্রকাশ না করা বা attribution না থাকলে লাইসেন্স লঙ্ঘন (নতুন ঝুঁকি, এই review-তে যোগ) | HIGH — প্রকাশ আটকে যেতে পারে | কম | Public repo-তে source + GPLv3 licence text + copyright notice; About dialog ও release note-এ attribution; Phase 72/82-এর gate-এ licence check। | **নতুন — এই review-তে যোগ** |

---

## ৯. খোলা বিষয় — Phase 7/8/9 শেষ হলে যা আবার যাচাই করতে হবে

| # | বিষয় | কখন |
|---|---|---|
| O-01 | **Phase 7 (Pricing):** PRD-তে pricing section যোগ করা — KalaBoot সম্পূর্ণ free, কোনো paywall নেই — এই সিদ্ধান্তের লিখিত যুক্তি | Phase 7 শেষ হলে |
| O-02 | **Phase 8 (Success Metrics):** NFR-01 (<১০ MB), NFR-02 (<১০০ MB), NFR-03 (গতি), NFR-10 (verify/boot ১০০%), AC-08-এর সংখ্যা চূড়ান্ত করা | Phase 8 শেষ হলে |
| O-03 | **Phase 9 (Go/No-Go):** লিখিত Go/No-Go সিদ্ধান্ত — Phase 0/5/6-এর GO বহাল আছে, কিন্তু লিখিত নিশ্চিতকরণ বাকি; তারপর PRD "Draft" থেকে "চূড়ান্ত" হবে | Phase 9 শেষ হলে |
| O-04 | **Phase 14-এর সিদ্ধান্ত:** F-10 (TPM bypass রাখা হবে কি না), F-11 (update/telemetry FR-41/FR-42 যোগ হবে কি না), F-12 (settings সংরক্ষণের জায়গা), Windows-এর সঠিক minimum version | Phase 14-এ |
| O-05 | **Phase 31 spike:** FR-13 (NTFS + UEFI:NTFS) ও AC-06-এর ভাগ্য — port পথে সমাধান মিললে FR-13 নিশ্চিত, না মিললে FR-13 বদলাতে হবে | Phase 31-এ |
| O-06 | **Phase 83-এর আগে:** KalaBoot নাম/trademark/domain আবার যাচাই (R5); প্রতিযোগীদের version/আকার আবার যাচাই (Phase 5-এর সংখ্যা 2026-12-24-এর) | Phase 82–83-এর আগে |

---

## ১০. তথ্যসূত্র

- Phase 10 PRD Draft (হালনাগাদ, changelog 2026-12-24): `docs/phase-10-prd-draft.md`
- Phase 4 report: `docs/phase-4-planning-and-budget.md` (canonical Phase 5–99 plan, বাজেট ০, risk register R1–R12)
- Phase 5 report: `docs/phase-5-competitor-research.md` (১১টি প্রতিযোগী, Rufus 4.16, Ventoy 1.1.19, balenaEtcher 2.1.12)
- Phase 6 report: `docs/phase-6-market-research.md` (বাজার, Windows 11 ১০০ কোটি, বাংলাদেশ)
- Rufus source (public, GPLv3): https://github.com/pbatard/rufus — KalaBoot-এর 1:1 port-এর মূল source
- UI: `docs/ui/design-tokens.md`, `docs/ui/kalaboot-final-ui-approved.webp`, Figma space "KalaBoot Figma UI" (৮টি screen)
- Error catalogue: `research_notes/kalaboot-error-research-20261223-1709/report.md` (KB-E01–KB-E20)

---

## ১১. পরের ধাপ

**Phase 20 — Design Tokens:** অনুমোদিত UI design-কে token/spec-এ বাঁধা (`#0B6E2F`, 54px field, 60px START) — নতুন করে design বানানো নয়, কারণ UI approval ইতিমধ্যে পাওয়া গেছে (2026-12-24)। তার আগে Phase 7/8/9 pending থাকায় এই ডকের §৯-এর খোলা বিষয়গুলো মনে রাখতে হবে।
