# KalaBoot — Phase 5: Competitor Research (প্রতিযোগী গবেষণা)

**তারিখ:** 2026-12-24
**অবস্থা:** Phase 5 সম্পূর্ণ — gate approval ছাড়াই চলেছে (G5)
**আগের ধাপ:** Phase 0–3 শেষ, Phase 4 (Planning and Budget, বাজেট ০ টাকা) শেষ
**বাজেট সিদ্ধান্ত:** সব free-তে, ০ বাজেট — কোনো paid tool/service কেনা হয়নি, এই গবেষণায়ও নয় (শুধু public web search)

> **যাচাইয়ের সীমা:** এই প্রতিবেদনের সংখ্যা (version, size, দাম) 2026-12-24-এ public web search দিয়ে যাচাই করা। কোনো প্রতিযোগী নিজে install করে চালিয়ে মাপা হয়নি — সেগুলো secondary source (official site, download catalog, তুলনামূলক পরীক্ষা)। যেখানে সংখ্যা উৎসভেদে আলাদা, সেখানে দুটোই লেখা হয়েছে। প্রকাশের আগে (Phase 82-এর আগে) আবার যাচাই করতে হবে।

---

## ১. সারসংক্ষেপ — প্রথমে উত্তর

| বিষয় | উত্তর |
|---|---|
| প্রতিযোগী বিশ্লেষণ করা হয়েছে | **১১টি** (মূল ৫টি + আরও ৬টি) |
| সবচেয়ে শক্ত প্রতিযোগী | **Rufus 4.16** — ১.৯ MB, দ্রুত, free, GPLv3, Windows-only |
| সবচেয়ে বড় ফাঁক (gap) | **কেউই একসাথে দেয় না:** ছোট + হালকা + সহজ (৩-ক্লিক) + auto GPT/MBR + ISO verify + ভুল-ডিস্ক ব্লক + cross-platform + আধুনিক UI |
| KalaBoot-এর সবচেয়ে বড় সুযোগ | **Rufus-এর গতি ও সরলতা + balenaEtcher-এর সহজতা + Ventoy-র cross-platform — একসাথে, ০ টাকায়, macOS/Linux-সহ** |
| সিদ্ধান্ত | **GO** — Phase 0-এর GO সিদ্ধান্ত বহাল। বাজারে জায়গা আছে, কারণ কোনো প্রতিযোগীই KalaBoot-এর পুরো প্রতিশ্রুতি দেয় না |

---

## ২. মূল তুলনা টেবিল (এক নজরে)

| # | টুল | Latest version (যাচাই: 2026-12-24) | দাম / License | আকার (download) | মেমরি (চলার সময়) | Platform (host) | Multi-ISO | Windows 11 TPM bypass |
|---|---|---|---|---|---|---|---|---|
| 1 | **Rufus** | **4.16** (17 Nov 2026) | Free / GPLv3 | **১.৯ MB** (x64), ১.৮ MB (x86), ৫.২ MB (ARM64) | ~৯৯ MB পর্যন্ত | Windows 8+ মাত্র | না | হ্যাঁ (Windows User Experience dialog) |
| 2 | **Ventoy** | **1.1.19** (4 Dec 2026) | Free / GPLv3 | ~২১ MB (zip, উৎসভেদে) | হালকা (bootloader মাত্র) | Windows + Linux | **হ্যাঁ (১৩০০+ ISO)** | না (MOK key enroll লাগে) |
| 3 | **balenaEtcher** | **2.1.12** (7 Dec 2026) | Free / Apache 2.0 | ২৬১ MB (Win installer), install-এ **৯৮৬ MB** | **৩৮০–৮১৫ MB** | Windows + macOS + Linux | না | না |
| 4 | **UNetbootin** | **702** (4 Feb 2021 — থেমে আছে) | Free / GPLv2+ | ~১৪ MB | হালকা | Windows + Linux + macOS | না | না |
| 5 | **YUMI** | **Py 1.1.18** (17 Dec 2026); exFAT 1.0.5.1 (19 Dec 2026) | Free / open source | ছোট (Python build) | হালকা–মাঝারি | Windows + Linux (Py) | **হ্যাঁ** | Ventoy bootloader-এর মাধ্যমে (MOK) |
| 6 | **Raspberry Pi Imager** | **2.1.0** (14 Dec 2026) | Free / Apache 2.0 | ২২.৩ MB (Win) | ~৯৪–২৬০ MB | Windows + macOS + Linux | না | না (Pi-কেন্দ্রিক) |
| 7 | **WinToUSB** | **10.9** (26 Nov 2026) | Freemium — Free (personal), Pro $29.95, Enterprise $199.95 | ৬১.৪ MB | মাঝারি | Windows মাত্র | না | না (Windows To Go) |
| 8 | **PowerISO** | **9.5** (20 Sep 2026) | **$39.95 এককালীন** (trial: 300 MB সীমা) | ~১০ MB | মাঝারি | Windows (+ ARM64, Linux CLI) | না | না |
| 9 | **Easy2Boot** | **2.22** (11 Nov 2026) | Free / donationware (কিছু অংশ closed-source) | ~৫০ MB-এর মতো (self-extracting exe) | হালকা–মাঝারি | Windows (Linux-এ script) | **হ্যাঁ** | agFM shim-এর মাধ্যমে (আংশিক) |
| 10 | **Win32 Disk Imager** | **1.0.0** (8 Mar 2017 — থেমে আছে) | Free / GPLv2 | ~১২.৬ MB installer | ~২৮–৫০ MB | Windows মাত্র | না | না |
| 11 | **AOMEI Partition Assistant** | 2026-এ সক্রিয় (exact version যাচাই হয়নি) | Freemium — Standard free, Pro $49.95/বছর বা $59.95 lifetime | ~৫০ MB-এর বেশি | মাঝারি | Windows মাত্র | না | না (partition tool, bootable media Pro-তে) |

**KalaBoot-এর লক্ষ্য (তুলনার জন্য):** <১০ MB, <১০০ MB memory, free, Windows প্রথমে → macOS/Linux পরে, ৩-ক্লিক, auto GPT/MBR + UEFI/BIOS, ISO SHA-256 verify, ভুল-ডিস্ক ব্লক, আধুনিক কালো UI।

---

## ৩. প্রতিটা প্রতিযোগীর বিশ্লেষণ

### ৩.১ Rufus — সবচেয়ে শক্ত প্রতিযোগী, KalaBoot-এর মডেল

- **কী করে:** ISO/disk image থেকে bootable USB বানায়; format (FAT32/NTFS/exFAT), GPT/MBR, UEFI/BIOS, DD mode, bad-block check, ISO download (Windows 11), Windows User Experience dialog (TPM/Secure Boot/Microsoft account bypass)।
- **Latest:** 4.16, 17 Nov 2026। `rufus-4.16.exe` ১.৯ MB (x64), portable ১.৯ MB, x86 ১.৮ MB, ARM64 ৫.২ MB। Windows 8+, GPLv3, rufus.ie।
- **শক্তি:** সবচেয়ে ছোট (১.৯ MB) ও দ্রুত; single file, install লাগে না; checksum (MD5/SHA1/SHA256/SHA512) দেখায়; bad-block check; UEFI:NTFS; Windows 11 bypass; ৩৮ ভাষা; সক্রিয় development (2026-এ 4.15 → 4.16)।
- **দুর্বলতা:**
  - **Windows-only** — macOS/Linux-এ চলে না।
  - **জটিল UI** — নতুন ব্যবহারকারীর কাছে অনেক option (partition scheme, target system, cluster size, advanced format) ভয় দেখায়; ভুল বেছে নিলে বুট হয় না।
  - **ভুল-ডিস্ক সুরক্ষা দুর্বল** — USB hard drive লুকানো থাকে default-এ, কিন্তু system disk-এ লেখার শক্ত block নেই; সতর্কতা dialog-এর ওপর ভরসা।
  - **ISO verify স্বয়ংক্রিয় নয়** — checksum দেখায়, কিন্তু লেখার আগে SHA-256 মিলিয়ে "PASS/FAIL" বলে থামিয়ে দেয় না।
  - **Multi-boot নেই** — এক ISO, এক USB।
- **KalaBoot-এর জন্য শিক্ষা:** Rufus-এর layout ও flow-ই KalaBoot-এর UI reference (same-to-same, clean-room)। গতি ও আকারের benchmark: ১.৯ MB / ~৯৯ MB memory-কে ছুঁতে হবে।

### ৩.২ Ventoy — মাল্টি-বুটের রাজা, কিন্তু MOK ঝামেলা

- **কী করে:** USB-তে একবার Ventoy install করলে তারপর ISO/WIM/IMG/VHD(x)/EFI ফাইল শুধু copy করলেই হয়; বুটের সময় menu থেকে বাছা যায়। ১৩০০+ OS image test করা।
- **Latest:** 1.1.19, 4 Dec 2026। GPLv3। Windows + Linux host, macOS নেই।
- **শক্তি:** Multi-boot — এক USB-তে Windows + Linux + rescue tool; ISO বদলাতে আবার লিখতে হয় না; MBR/GPT, Legacy BIOS/UEFI, ARM64; exFAT partition-এ 4 GB-র বেশি ফাইল চলে; update-এ ISO মুছে না।
- **দুর্বলতা:**
  - **Secure Boot MOK ঝামেলা** — প্রথম বুটে প্রতি কম্পিউটারে নীল MokManager screen-এ key enroll করতে হয় (`ENROLL_THIS_KEY_IN_MOKMANAGER.cer`); 1.1.13-এর পর নতুন key-তে আবার enroll লাগে। সাধারণ ব্যবহারকারীর জন্য ভয়ের।
  - **দুই ধাপের কাজ** — প্রথমে Ventoy install, তারপর ISO copy; নতুন ব্যবহারকারী "কেন বুট হচ্ছে না" বোঝে না।
  - **UI নেই বললেই চলে** — Ventoy2Disk.exe ছোট utility; ISO verify, bad-block check, progress detail দুর্বল।
  - **Windows installer ISO-তে সীমা** — কিছু Windows ISO GRUB2/WIMBOOT mode-এ সমস্যা করে।
- **KalaBoot-এর জন্য শিক্ষা:** v1.0-তে multi-boot নয় (PRD-এর সিদ্ধান্ত) — Ventoy-র জায়গা নেওয়া লক্ষ্য নয়। কিন্তু Secure Boot-এ MOK-এর মতো ঝামেলা KalaBoot-এ থাকবে না — ISO-র নিজের signed bootloader ব্যবহার হবে।

### ৩.৩ balenaEtcher — সবচেয়ে সহজ, কিন্তু সবচেয়ে ভারী

- **কী করে:** Image (ISO/IMG, zip-সহ) বেছে, drive বেছে, Flash চাপলেই হয়; লেখার পর verify করে; একসাথে একাধিক drive-এ লেখা যায়।
- **Latest:** 2.1.12, 7 Dec 2026 (2.1.9 ছিল 23 Oct 2026)। Apache 2.0, free। Windows + macOS + Linux।
- **শক্তি:** সবচেয়ে সহজ ৩-ধাপ UI (Select image → Select drive → Flash); cross-platform; লেখার পর automatic verify; drive নির্বাচনে ভুল কম (removable মাত্র দেখায়); compressed image (.img.xz) সমর্থন।
- **দুর্বলতা:**
  - **ভারী:** Windows installer ২৬১ MB, install-এ **৯৮৬ MB**; Mac-এ ৫২০ MB। Memory **৩৮০ MB idle, ৮১৫ MB পর্যন্ত** — একটা USB লেখার টুলের জন্য অযৌক্তিক।
  - **Electron অ্যাপ** — Chromium + Node.js বান্ডল, তাই ভারী ও ধীর (launch ৩–৪ সেকেন্ড)।
  - **কোনো partition/format নিয়ন্ত্রণ নেই** — GPT/MBR, FAT32/NTFS বাছা যায় না; Windows installer USB-তে Rufus-এর মতো fine control নেই; TPM bypass নেই।
  - **Telemetry default ON** — error reporting default-এ চালু; প্রতিবার flash-এ balenaCloud promo দেখায়।
  - **Windows 11 installer-এ ধীর** — একই 6.48 GB ISO-তে Etcher ~১৩:৪৫ মিনিট (write+verify), Rufus ~১১:২৩ মিনিট (তুলনামূলক পরীক্ষা, Fileion, Nov 2026)।
- **KalaBoot-এর জন্য শিক্ষা:** Etcher প্রমাণ করে সহজ UI-এর চাহিদা আছে — কিন্তু native অ্যাপ দিয়ে সেই সহজতা ১০ ভাগের ১ ভাগ আকারে দেওয়া যায়। KalaBoot-এর লক্ষ্য: Etcher-এর সহজতা + Rufus-এর নিয়ন্ত্রণ, Electron ছাড়া।

### ৩.৪ UNetbootin — থেমে যাওয়া পুরনো টুল

- **কী করে:** Linux Live USB বানায় — built-in distro list থেকে download করে বা নিজের ISO দিয়ে।
- **Latest:** **702, 4 Feb 2021** — তারপর কোনো release নেই; development থেমে আছে। GPLv2+, free। Windows + Linux + macOS।
- **শক্তি:** হালকা, portable, cross-platform; Linux Live USB-তে একসময় standard ছিল।
- **দুর্বলতা:**
  - **৫ বছর ধরে update নেই** — built-in distro list পুরনো, download link অনেকগুলো ভাঙা।
  - **পুরনো UI** — Qt 5-ভিত্তিক, আধুনিক নয়; নতুন ব্যবহারকারীর কাছে অপরিচিত।
  - **UEFI/Secure Boot-এ দুর্বল** — legacy syslinux/MBR chain; আধুনিক UEFI মেশিনে বুট নাও হতে পারে; Secure Boot বন্ধ করতে বলে।
  - **Windows installer USB-তে ভালো নয়** — মূলত Linux Live-এর জন্য।
- **KalaBoot-এর জন্য শিক্ষা:** থেমে যাওয়া টুলের জায়গা খালি — Linux Live USB ব্যবহারকারীরাও আধুনিক, maintained টুল চায়। KalaBoot-এর macOS/Linux পরে আসা এই ফাঁক ধরবে।

### ৩.৫ YUMI — মাল্টি-বুট, কিন্তু Ventoy-র ছায়ায়

- **কী করে:** এক USB-তে অনেক Linux distro, Windows installer, antivirus rescue disk — বুট menu থেকে বাছা যায়; persistence (Linux-এ পরিবর্তন সংরক্ষণ) সমর্থন।
- **Latest:** **YUMI Py 1.1.18** (17 Dec 2026, সক্রিয়), **YUMI exFAT 1.0.5.1** (19 Dec 2026)। Legacy ও UEFI edition archived (2022 থেকে)। Free, open source। Windows + Linux (Py)।
- **শক্তি:** সক্রিয় development; drag-and-drop ISO; exFAT-এ 4 GB-র বেশি ফাইল; persistence 40 GB পর্যন্ত; Windows + Linux host।
- **দুর্বলতা:**
  - **এখন Ventoy bootloader ব্যবহার করে** — নিজের boot engine নেই; Secure Boot-এ Ventoy-র MOK ঝামেলাই ফিরে আসে।
  - **চার edition-এর বিভ্রান্তি** — Py / exFAT / UEFI / Legacy — কোনটা নেবে বোঝা কঠিন; পুরনো edition এখনো download পাতায় আছে।
  - **UI পুরনো** — Windows-এর classic look; নতুন ব্যবহারকারীর জন্য জটিল।
  - **প্রথম Prepare-এ পুরো disk মুছে যায়** — hidden partition-সহ; ভুল-ডিস্ক ঝুঁকি বেশি।
- **KalaBoot-এর জন্য শিক্ষা:** YUMI প্রমাণ করে multiboot-এর চাহিদা আছে, কিন্তু v1.0-তে KalaBoot সেটা করবে না — প্রথমে এক ISO-কে নিখুঁত করা, multiboot পরে ভাবা যাবে।

### ৩.৬ Raspberry Pi Imager — Pi-কেন্দ্রিক, কিন্তু cross-platform-এর উদাহরণ

- **কী করে:** Raspberry Pi OS ও অন্যান্য OS microSD/USB-তে লেখে; লেখার আগে Wi-Fi, SSH, hostname, user pre-configure করা যায়; লেখার পর verify করে।
- **Latest:** **2.1.0, 14 Dec 2026**। Apache 2.0, free। Windows + macOS + Linux (Qt-ভিত্তিক, native-ish)।
- **শক্তি:** অফিসিয়াল Pi টুল — বিশ্বাসযোগ্য; cross-platform; pre-configuration (headless setup-এ দারুণ); image download + SHA256 verify built-in; 2.1.0-এ admin ছাড়া চলে (privileged helper)।
- **দুর্বলতা:**
  - **Pi-কেন্দ্রিক** — সাধারণ Windows installer USB-র জন্য নয়; GPT/MBR, NTFS, TPM bypass-এর কোনো নিয়ন্ত্রণ নেই।
  - **Telemetry default ON** — OS, version, locale পাঠায়।
  - **আকার মাঝারি** — Windows installer ~২২ MB, কিন্তু Qt বান্ডলের কারণে install-এ বড়।
- **KalaBoot-এর জন্য শিক্ষা:** Pre-configuration ও verify-এর ধারণা ভালো — KalaBoot-এ ISO verify (SHA-256) ও Windows User Experience option (TPM bypass) একই ধারার। আর 2.1.0-এর privileged-helper প্যাটার্ন KalaBoot-এর admin/elevation design-এ কাজে লাগবে।

### ৩.৭ WinToUSB — Windows To Go, কিন্তু freemium ফাঁদ

- **কী করে:** Windows ISO থেকে portable Windows (Windows To Go) USB বানায়; Windows installation USB ও WinPE-ও বানায়।
- **Latest:** **10.9, 26 Nov 2026**। Free (personal use মাত্র), Pro $29.95, Enterprise $199.95।
- **শক্তি:** Windows To Go-তে সেরা; ISO/WIM/ESD/SWM/VHD থেকে বানায়; clone feature (Pro)।
- **দুর্বলতা:**
  - **Freemium** — cloning, BitLocker, VHDX, business use সব paid; free edition personal use মাত্র।
  - **Windows-only**, installer লাগে (৬১.৪ MB), portable নেই।
  - **KalaBoot-এর কাজ নয়** — Windows To Go আর Windows installer USB আলাদা জিনিস; KalaBoot installer USB বানাবে, portable Windows নয়।
- **KalaBoot-এর জন্য শিক্ষা:** Freemium paywall ব্যবহারকারীর বিরক্তির কারণ — KalaBoot সম্পূর্ণ free থাকবে, কোনো feature paywall-এ নয়।

### ৩.৮ PowerISO — ISO টুলবক্স, bootable USB শুধু একটা feature

- **কী করে:** ISO তৈরি/এডিট/convert/burn/mount + bootable USB + virtual drive (২৩টি পর্যন্ত)।
- **Latest:** **9.5, 20 Sep 2026**। **$39.95 এককালীন**; trial-এ 300 MB-র বেশি image বানানো/এডিট করা যায় না।
- **শক্তি:** সবচেয়ে বহুমুখী ISO টুল; UEFI/BIOS bootable USB; ZIP/RAR/7Z থেকে bootable USB (9.4 থেকে)।
- **দুর্বলতা:**
  - **Paid** — $39.95; trial 300 MB সীমায় Windows ISO (৫ GB+) লেখা যায় না — কার্যত bootable USB-র জন্য paid-ই লাগে।
  - **জটিল, পুরনো UI** — অনেক feature-এর ভিড়ে bootable USB খুঁজে পাওয়া কঠিন।
  - Bootable USB তার মূল কাজ নয় — Rufus-এর মতো গতি/নিয়ন্ত্রণ নেই।
- **KalaBoot-এর জন্য শিক্ষা:** Paid টুলের বিরুদ্ধে free-ই সবচেয়ে বড় অস্ত্র। KalaBoot-এর কোনো trial সীমা থাকবে না।

### ৩.৯ Easy2Boot — টেকনিশিয়ানের মাল্টি-বুট, কিন্তু জটিল

- **কী করে:** এক USB-তে তিনটি menu system (grub4dos, agFM/grubfm, Ventoy); ISO/IMG/VHD ফাইল copy করলেই বুট menu; .imgPTN দিয়ে Secure Boot।
- **Latest:** **2.22, 11 Nov 2026**। Free/donationware; কিছু অংশ closed-source (source চাইলে দেওয়া হয়)।
- **শক্তি:** সবচেয়ে নমনীয় multiboot — ৯৯% Linux Live ISO বুট করে বলে দাবি; agFM shim দিয়ে unsigned payload-ও Secure Boot-এ বুট করে; NTFS-এ 4 GB+ ফাইল।
- **দুর্বলতা:**
  - **খুব জটিল** — .mnu ফাইল, .imgPTN, partition switch — সাধারণ ব্যবহারকারীর জন্য নয়, টেকনিশিয়ানের টুল।
  - **Windows 11-এ সমস্যা** — WMIC লাগে (Windows 11-এ default-এ নেই); নতুন Windows 11 release ব্যবহার করা যায় না বলে সতর্কতা আছে।
  - **Secure Boot সব firmware-এ চলে না** — DBx blacklist-এ আটকায়।
  - পুরোপুরি open source নয়।
- **KalaBoot-এর জন্য শিক্ষা:** নমনীয়তা আর সহজতা বিপরীত দিকে যায় — KalaBoot সহজতাকে বেছে নিয়েছে। টেকনিশিয়ানের জন্য advanced option পরে, default সহজ থাকবে।

### ৩.১০ Win32 Disk Imager — ছোট, কিন্তু থেমে আছে

- **কী করে:** .img ফাইল sector-by-sector USB/SD-তে লেখে; উল্টোটাও পারে (drive → .img backup); Verify Only আছে।
- **Latest:** **1.0.0, 8 Mar 2017** — ৯ বছর ধরে কোনো release নেই (maintainer 2024-এ ফিরেছেন বলে জানিয়েছেন, কিন্তু release আসেনি)। GPLv2, free, Windows-only।
- **শক্তি:** খুব ছোট (~১২.৬ MB installer), সহজ, raw write-এ নির্ভরযোগ্য; SD card backup-এ এখনো জনপ্রিয় (সপ্তাহে ~৫৩,০০০ download, SourceForge, Apr 2026)।
- **দুর্বলতা:**
  - **ISO filesystem বোঝে না** — Windows installer USB বানাতে পারে না (raw byte লিখলেও Windows ISO-র জন্য যথেষ্ট নয়)।
  - **কোনো GPT/MBR, format, TPM, UEFI নিয়ন্ত্রণ নেই**; UI 2017-এর।
  - ভুল drive letter বাছলে পুরো drive মুছে যায় — কোনো শক্ত সুরক্ষা নেই।
- **KalaBoot-এর জন্য শিক্ষা:** ছোট ও সহজ টুলের চাহিদা এখনো আছে — কিন্তু ISO বোঝা, verify করা, ভুল-ডিস্ক ব্লক করা ছাড়া 2026-এ টুল অসম্পূর্ণ।

### ৩.১১ AOMEI Partition Assistant — পাশের বিভাগের প্রতিযোগী

- **কী করে:** Partition manager — resize/move/merge/clone/convert; Pro-তে WinPE bootable media ও Windows To Go creator।
- **Latest:** 2026-এ সক্রিয়। Standard free, **Pro $49.95/বছর বা $59.95 lifetime** (২ PC)।
- **শক্তি:** Partition কাজে সেরা; bootable media offline কাজে লাগে।
- **দুর্বলতা:** Bootable USB creator তার মূল কাজ নয় — ISO থেকে installer USB বানায় না; bootable media Pro-তে paywall-এর পেছনে; Windows-only।
- **KalaBoot-এর জন্য শিক্ষা:** সরাসরি প্রতিযোগী নয়, কিন্তু দেখায় — "bootable media" feature-কে paywall-এ রাখলে ব্যবহারকারী free বিকল্প খোঁজে। KalaBoot-এ সব feature free থাকবে।

---

## ৪. Feature-by-feature তুলনা (KalaBoot-এর প্রতিশ্রুতির বিরুদ্ধে)

| Feature | Rufus | Ventoy | Etcher | UNetbootin | YUMI | Pi Imager | WinToUSB | PowerISO | E2B | Win32DI | **KalaBoot (লক্ষ্য)** |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Free (সম্পূর্ণ) | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ⚠️ freemium | ❌ $39.95 | ✅ | ✅ | ✅ |
| ছোট (<১০ MB) | ✅ ১.৯ MB | ⚠️ ~২১ MB | ❌ ৯৮৬ MB | ✅ | ✅ | ⚠️ ২২ MB | ❌ ৬১ MB | ✅ | ⚠️ | ✅ | ✅ |
| হালকা (<১০০ MB RAM) | ✅ ~৯৯ MB | ✅ | ❌ ৮১৫ MB | ✅ | ✅ | ⚠️ | ⚠️ | ✅ | ✅ | ✅ | ✅ |
| Windows host | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ | ✅ (প্রথমে) |
| macOS host | ❌ | ❌ | ✅ | ✅ | ❌ | ✅ | ❌ | ❌ | ❌ | ❌ | ✅ (পরে) |
| Linux host | ❌ | ✅ | ✅ | ✅ | ✅ | ✅ | ❌ | ⚠️ CLI | ⚠️ script | ❌ | ✅ (পরে) |
| ৩-ক্লিক সহজতা | ⚠️ জটিল | ⚠️ ২ ধাপ | ✅ | ✅ | ⚠️ | ✅ | ⚠️ wizard | ❌ | ❌ | ✅ | ✅ |
| Auto GPT/MBR + UEFI/BIOS | ✅ | ✅ | ⚠️ auto মাত্র | ⚠️ legacy | ✅ | ⚠️ | ✅ | ✅ | ✅ | ❌ | ✅ |
| ISO SHA-256 verify (লেখার আগে) | ⚠️ দেখায়, থামায় না | ❌ | ✅ (লেখার পর) | ❌ | ❌ | ✅ download-এ | ❌ | ❌ | ❌ | ⚠️ verify only | ✅ (আগে + পরে) |
| Bad-block check | ✅ | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ | ❌ | ✅ |
| ভুল-ডিস্ক শক্ত ব্লক | ⚠️ সতর্কতা মাত্র | ⚠️ | ✅ removable মাত্র | ⚠️ | ⚠️ | ⚠️ | ⚠️ | ⚠️ | ⚠️ | ❌ | ✅ (system disk block) |
| Multi-boot | ❌ | ✅ | ❌ | ❌ | ✅ | ❌ | ❌ | ❌ | ✅ | ❌ | ❌ (v1.0-তে নয়) |
| TPM/Secure Boot bypass | ✅ | ❌ (MOK) | ❌ | ❌ | ❌ (MOK) | ❌ | ❌ | ❌ | ⚠️ | ❌ | ✅ (opt-in, warned) |
| ISO download built-in | ✅ Win11 | ❌ | ❌ | ✅ distro | ❌ | ✅ Pi OS | ✅ Win ISO | ❌ | ❌ | ❌ | ❌ (v1.0-তে নয়) |
| আধুনিক UI | ⚠️ পুরনো ধাঁচ | ❌ | ✅ | ❌ | ❌ | ✅ | ⚠️ | ❌ | ❌ | ❌ | ✅ (কালো + সাদা mode) |
| সক্রিয় development | ✅ | ✅ | ✅ | ❌ (2021 থেকে থেমে) | ✅ | ✅ | ✅ | ✅ | ✅ | ❌ (2017 থেকে থেমে) | ✅ (লক্ষ্য) |

---

## ৫. KalaBoot-এর সুযোগ (Gap বিশ্লেষণ)

### ৫.১ কেউই পুরো প্রতিশ্রুতি দেয় না

প্রতিটা প্রতিযোগী কিছু দেয়, কিছু দেয় না:

| প্রতিযোগী দেয় | কিন্তু দেয় না |
|---|---|
| Rufus: গতি + নিয়ন্ত্রণ + ছোট | সহজতা, macOS/Linux, ভুল-ডিস্ক ব্লক, auto verify |
| Ventoy: multi-boot | সহজতা, MOK-ছাড়া Secure Boot, ISO verify |
| Etcher: সহজতা + cross-platform | ছোট/হালকা, নিয়ন্ত্রণ, TPM bypass |
| Pi Imager: cross-platform + verify | Windows installer নিয়ন্ত্রণ, GPT/MBR |
| YUMI/E2B: multi-boot | সহজতা, আধুনিক UI |

**KalaBoot-এর জায়গা:** এই সবগুলোর মাঝখানে — Rufus-এর গতি ও নিয়ন্ত্রণ + Etcher-এর সহজতা + Pi Imager-এর cross-platform + কারও চেয়ে ভালো নিরাপত্তা (ভুল-ডিস্ক ব্লক + দুই ধাপে verify)।

### ৫.২ সবচেয়ে বড় ৫টি সুযোগ

1. **"Rufus-এর মতো, কিন্তু সহজ"** — নতুন ব্যবহারকারী (Persona Rahim, Phase 1) Rufus খুলে ভয় পায়। KalaBoot-এর Auto Mode ৩-ক্লিকে GPT/MBR, UEFI/BIOS নিজে ঠিক করবে — এটাই সবচেয়ে বড় সুযোগ।
2. **"Etcher-এর মতো সহজ, কিন্তু হালকা"** — Etcher-এর ব্যবহারকারী ৯৮৬ MB install ও ৮১৫ MB memory-তে বিরক্ত। Native Rust অ্যাপে একই সহজতা ১০ ভাগের ১ ভাগ আকারে দেওয়া যায়।
3. **"Rufus Windows-এ, KalaBoot সবখানে"** — macOS/Linux ব্যবহারকারীর কাছে Rufus নেই; Etcher ভারী, UNetbootin থেমে আছে। KalaBoot-এর macOS/Linux (Phase 85–89) এই ফাঁক ধরবে।
4. **"ভুল ডিস্কে লেখা অসম্ভব"** — কোনো প্রতিযোগীরই system-disk block + লাল সতর্কতা + double-confirm একসাথে নেই। এটা KalaBoot-এর সবচেয়ে শক্ত নিরাপত্তা-প্রতিশ্রুতি (CRITICAL risk R7-এর উত্তর)।
5. **"থেমে যাওয়া টুলের ব্যবহারকারী"** — UNetbootin (2021 থেকে থেমে) ও Win32 Disk Imager (2017 থেকে থেমে)-এর ব্যবহারকারীরা maintained, আধুনিক বিকল্প খুঁজছে।

### ৫.৩ যা KalaBoot করবে না (প্রতিযোগীদের দেখে শেখা)

- **Multi-boot v1.0-তে নয়** — Ventoy/YUMI/E2B ইতিমধ্যে ভালো করে; ওদের সঙ্গে লড়ে সময় নষ্ট নয়। এক ISO-কে নিখুঁত করা প্রথমে।
- **Windows To Go নয়** — WinToUSB-র জায়গা; KalaBoot installer USB বানাবে।
- **ISO editor নয়** — PowerISO-র জায়গা; KalaBoot শুধু লিখবে ও যাচাই করবে।
- **Electron নয়** — Etcher-এর ভারী হওয়ার কারণ; native GUI-ই KalaBoot-এর পরিচয়।

---

## ৬. বাজার-অবস্থান (Positioning)

```
সহজতা ↑
        |
  Etcher ●      ● KalaBoot (লক্ষ্য)
        |    ● Pi Imager
        |
  Rufus ●
        |              ● Ventoy/YUMI/E2B
  Win32DI ●  ● UNetbootin
        |
        +----------------------------→ নিয়ন্ত্রণ/শক্তি
```

- **Rufus:** শক্তি বেশি, সহজতা কম।
- **Etcher:** সহজতা বেশি, শক্তি ও হালকা-ভাব কম।
- **KalaBoot-এর লক্ষ্য:** উপরের-ডান কোণ — সহজ + শক্তিশালী + হালকা একসাথে। এটাই বাজারে খালি জায়গা।

---

## ৭. সিদ্ধান্ত

1. **GO বহাল** — Phase 0-এর সিদ্ধান্ত ঠিক আছে। কোনো প্রতিযোগী KalaBoot-এর পুরো প্রতিশ্রুতি দেয় না।
2. **প্রধান প্রতিদ্বন্দ্বী Rufus** — গতি (১.৯ MB) ও feature-এর benchmark Rufus-ই। KalaBoot-কে Rufus-এর কাছাকাছি বা দ্রুত হতে হবে (Phase 67-এ মাপা হবে)।
3. **দ্বিতীয় প্রতিদ্বন্দ্বী balenaEtcher** — সহজতার benchmark। KalaBoot-এর Auto Mode Etcher-এর চেয়ে সহজ হতে হবে, কিন্তু ১০ ভাগের ১ ভাগ আকারে।
4. **Ventoy/YUMI/E2B-র সঙ্গে লড়াই নয়** — multi-boot v1.0-র scope-এর বাইরে।
5. **থেমে যাওয়া টুল (UNetbootin, Win32 Disk Imager)** — এদের ব্যবহারকারী KalaBoot-এর প্রথম দিকের লক্ষ্য দর্শক।
6. **পরের ধাপ:** Phase 6 — Market Research (কারা ব্যবহার করে, কতজন, কোন platform)।

---

## ৮. তথ্যসূত্র (যাচাই: 2026-12-24, public web search)

- Rufus 4.16: rufus.ie / GitHub pbatard/rufus — 1.9 MB x64, 17 Nov 2026
- Ventoy 1.1.19: ventoy.net / GitHub ventoy/Ventoy — 4 Dec 2026, 1300+ ISO
- balenaEtcher 2.1.12: balena.io/etcher — 7 Dec 2026; Fileion তুলনামূলক পরীক্ষা (Nov 2026) — 986 MB install, 380–815 MB memory
- UNetbootin 702: unetbootin.github.io — 4 Feb 2021, তারপর থেমে আছে
- YUMI Py 1.1.18 / exFAT 1.0.5.1: yumiusb.com — Dec 2026
- Raspberry Pi Imager 2.1.0: raspberrypi.com — 14 Dec 2026
- WinToUSB 10.9: Hasleo — 26 Nov 2026, Free/Pro $29.95/Enterprise $199.95
- PowerISO 9.5: poweriso.com — 20 Sep 2026, $39.95 এককালীন
- Easy2Boot 2.22: easy2boot.xyz — 11 Nov 2026
- Win32 Disk Imager 1.0.0: SourceForge — 8 Mar 2017, তারপর থেমে আছে
- AOMEI Partition Assistant: diskpart.com — Pro $49.95/বছর বা $59.95 lifetime (Dec 2026)
- আগের গবেষণা: `research_notes/kalaboot-deep-research-20261223-1654/report.md`, Phase 0–3 report, Phase 4 report
