# KalaBoot — Phase 6: Market Research (বাজার গবেষণা)

**তারিখ:** 2026-12-24
**অবস্থা:** Phase 6 সম্পূর্ণ — gate approval ছাড়াই চলেছে (G6)
**আগের ধাপ:** Phase 0–4 শেষ, Phase 5 (Competitor Research) শেষ — ১১টি প্রতিযোগী, সিদ্ধান্ত GO বহাল
**বাজেট সিদ্ধান্ত:** সব free-তে, ০ বাজেট — এই গবেষণায়ও কোনো paid রিপোর্ট কেনা হয়নি (শুধু public web search)

> **যাচাইয়ের সীমা:** এই প্রতিবেদনের সংখ্যা 2026-12-24-এ public web search দিয়ে যাচাই করা। বাজারের আকারের সংখ্যা (USD 1.42 বিলিয়ন) একটি market-research প্রতিষ্ঠানের অনুমান — কোনো প্রতিষ্ঠান bootable USB টুলের বিক্রির সঠিক হিসাব প্রকাশ করে না, কারণ প্রায় সব টুলই free/open source। Download সংখ্যা ও GitHub star-ও উৎসভেদে আলাদা — যেখানে দুটো সংখ্যা পাওয়া গেছে, সেখানে দুটোই লেখা হয়েছে। প্রকাশের আগে (Phase 82-এর আগে) আবার যাচাই করতে হবে।

---

## ১. সারসংক্ষেপ — প্রথমে উত্তর

| বিষয় | উত্তর |
|---|---|
| বাজারের আকার (bootable media creation software) | **USD 1.42 বিলিয়ন (2024)** → **USD 2.89 বিলিয়ন (2033-এর অনুমান)**, CAGR ৮.৩% (Growth Market Reports) — অনুমান, সঠিক হিসাব নয় |
| বাজারের মূল চালক | Windows 11-এর ১০০ কোটি ব্যবহারকারী + Windows 10 support শেষ (14 Oct 2025) + Linux desktop বাড়ছে (৬.১২%, Nov 2026) |
| সবচেয়ে বড় ব্যবহারকারী গোষ্ঠী | সাধারণ ব্যবহারকারী (Windows reinstall), টেকনিশিয়ান, PC builder, Linux ব্যবহারকারী |
| মূল চাহিদা | সহজ (৩-ক্লিক), ছোট-হালকা, ভুল-ডিস্ক থেকে নিরাপদ, Secure Boot-এ ঝামেলা ছাড়া বুট, ISO যাচাই |
| KalaBoot-এর সুযোগ | কেউই একসাথে দেয় না — ছোট + হালকা + সহজ + নিরাপদ + cross-platform; বাংলাদেশে বাংলা UI ও হালকা আকারের বিশেষ সুযোগ |
| সিদ্ধান্ত | **GO বহাল** — বাজার বাড়ছে, চাহিদা আছে, ফাঁক আছে |

---

## ২. বাজার কত বড়

### ২.১ Bootable media creation software বাজার

| বিষয় | সংখ্যা | উৎস |
|---|---|---|
| বাজারের আকার (2024) | **USD 1.42 বিলিয়ন** | Growth Market Reports |
| অনুমান (2033) | **USD 2.89 বিলিয়ন** | একই প্রতিষ্ঠান |
| বার্ষিক বৃদ্ধি (CAGR 2025–2033) | **৮.৩%** | একই প্রতিষ্ঠান |
| সবচেয়ে বড় অঞ্চল | উত্তর আমেরিকা (USD ৫৭০ মিলিয়ন, 2024) | একই প্রতিষ্ঠান |
| প্রধান কোম্পানি (রিপোর্টে নাম) | Microsoft, Rufus (Akeo Consulting), Balena (balenaEtcher), Ventoy, PowerISO | একই প্রতিষ্ঠান |

**সতর্কতা:** এই সংখ্যা একটি paid market-research রিপোর্টের সারাংশ পাতা থেকে নেওয়া — পুরো রিপোর্ট কেনা হয়নি, তাই পদ্ধতি যাচাই করা যায়নি। Bootable USB টুলের বাজার আসলে প্রায় পুরোটাই free/open source — টাকা আসে enterprise backup/recovery সফটওয়্যার (Acronis, EaseUS, Paragon) থেকে, Rufus/Ventoy-র মতো free টুল থেকে নয়। তাই **USD 1.42 বিলিয়নকে "KalaBoot-এর বাজার" বলে ধরা ভুল হবে** — KalaBoot-এর আসল বাজার হলো free টুলের ব্যবহারকারীর সংখ্যা, টাকার অঙ্ক নয়।

### ২.২ বাজারের আসল চালক — OS-এর সংখ্যা

Bootable USB টুলের চাহিদা তৈরি হয় OS install/reinstall থেকে। OS-এর সংখ্যাই আসল বাজার:

| চালক | সংখ্যা | উৎস / তারিখ |
|---|---|---|
| **Windows 11 ব্যবহারকারী** | **১০০ কোটি (১ বিলিয়ন)** | Microsoft, CEO Satya Nadella, FY2026 Q2 earnings call, Jan 2026 — Windows 10-এর চেয়ে ~১৩০ দিন দ্রুত ১ বিলিয়নে পৌঁছেছে |
| Windows ডিভাইস (সব version) | ১৬০ কোটির বেশি monthly active device | Microsoft, FY2026 Q3 |
| **Windows 10 support শেষ** | **14 Oct 2025** | Microsoft lifecycle — এরপর free security update নেই; ব্যবহারকারীরা Windows 11-এ যাচ্ছে, পুরনো PC-তে bypass লাগছে |
| Windows desktop share (Nov 2026) | ~৭৬% | StatCounter |
| Linux desktop share (Nov 2026) | **৬.১২%** (2026 গড় ৫.৩৫% — StatCounter-এর রেকর্ডে সর্বোচ্চ) | StatCounter, Nov 2026; 2025-এর Nov-এ ছিল ৩.৫৩% |
| macOS desktop share (Nov 2026) | ~১৬.১% (OS X + macOS মিলিয়ে) | StatCounter |

**এর মানে:** Windows 10-এর support শেষ হওয়ার পর কোটি কোটি মানুষ Windows 11 install/reinstall করছে — অনেকেই পুরনো PC-তে, যেখানে TPM 2.0/Secure Boot bypass লাগে। এটাই Rufus-এর Windows User Experience dialog-এর চাহিদা, আর KalaBoot-এর TPM bypass (opt-in, warned) feature-এর চাহিদা। একই সঙ্গে Linux desktop বাড়ছে (ভারতে ১৪.১৬%) — Linux Live USB-র চাহিদাও বাড়ছে।

### ২.৩ প্রতিযোগীদের ব্যবহারকারীর সংখ্যা (চাহিদার প্রমাণ)

| টুল | ব্যবহারকারীর প্রমাণ | উৎস |
|---|---|---|
| **Rufus** | **১০০ মিলিয়ন+ download** (সব version মিলিয়ে); GitHub **৩৮,৭৭৮ stars**; rufus.ie-তে আনুমানিক **৫.১ মিলিয়ন monthly visit**; Uptodown-এ ২২.৫ মিলিয়ন download; TechSpot-এ ১.২ মিলিয়ন download | riverlee/toolcompare, toprepo.dev (Dec 2026), G7J, Uptodown, TechSpot |
| **Ventoy** | GitHub **৮২,২৫৬ stars** (সবচেয়ে বেশি); **১৭ মিলিয়ন+ download**; v1.1.18 (Oct 2026) একাই ৩৯০,০০০+ download; সপ্তাহে ~২৭০–৩০০ star বাড়ছে | GitHub, ReviewRamble, OpenPick, devpik (Dec 2026) |
| **balenaEtcher** | GitHub **৩৪,৯৭০ stars**; Softonic-এ ২৪৫,০০০+ download; webeeky-তে ৬ মিলিয়ন+ download দাবি | GitHub, Softonic, webeeky (Dec 2026) |
| **UNetbootin** | GitHub ২.৫k stars; 2021 থেকে থেমে আছে — তবুও download হচ্ছে | AlternativeTo |
| **Win32 Disk Imager** | সপ্তাহে ~৫৩,০০০ download (SourceForge, Apr 2026) — 2017 থেকে থেমে থাকা সত্ত্বেও | Phase 5 report |

**পড়া:** শুধু তিনটি free টুলেরই কোটি কোটি download — বাজারে চাহিদা প্রমাণিত, নতুন টুলের জায়গা আছে। Ventoy-র ৮২k star দেখায় multi-boot-এর চাহিদা সবচেয়ে বেশি বাড়ছে; Rufus-এর ১০০ মিলিয়ন+ download দেখায় এক-ISO Windows installer-এর চাহিদা সবচেয়ে বড়।

---

## ৩. কারা ব্যবহার করে — ব্যবহারকারী segment

Phase 1-এর ৩ persona-কে বাজারের তথ্য দিয়ে যাচাই করা হলো:

### ৩.১ Segment 1 — সাধারণ ব্যবহারকারী (সবচেয়ে বড় দল)

- **কে:** নিজের PC-তে Windows reinstall করতে চায় — Windows 10 থেকে 11-এ যাওয়া, ভাইরাসের পর clean install, নতুন SSD-তে install।
- **কতজন:** Windows 11-এর ১০০ কোটি ব্যবহারকারীর মধ্যে যারা বছরে অন্তত একবার reinstall করে — সংখ্যা কোটির ঘরে। Windows 10 support শেষ হওয়ার পর এই দল সবচেয়ে দ্রুত বাড়ছে।
- **কী চায়:** ৩-ক্লিক, ভুল করার ভয় নেই, বাংলা/সহজ ভাষায় নির্দেশনা।
- **কী অভিযোগ করে:**
  - Rufus খুলে ভয় পায় — partition scheme, target system, cluster size — কোনটা বাছবে বোঝে না। ভুল বাছলে USB বুট হয় না।
  - ভুল disk-এ লিখে ফেলার ভয় — Rufus-এ system disk-এর শক্ত block নেই, শুধু সতর্কতা dialog।
  - Etcher সহজ, কিন্তু ৯৮৬ MB install ও ৮১৫ MB memory — পুরনো/কম RAM-এর PC-তে ভারী লাগে।
- **KalaBoot-এর উত্তর:** Auto Mode ৩-ক্লিক, ভুল-ডিস্ক ব্লক (লাল সতর্কতা + START disabled), ISO SHA-256 verify, বাংলা UI (Phase 69 i18n)।

### ৩.২ Segment 2 — টেকনিশিয়ান ও IT পেশাদার (সবচেয়ে ঘন ব্যবহারকারী)

- **কে:** কম্পিউটার দোকান, অফিস IT, সার্ভিস সেন্টার — দিনে ৫–১০টি মেশিনে Windows/Linux install করে (Persona Suman, Phase 1)।
- **কতজন:** সঠিক সংখ্যা প্রকাশিত নয়, কিন্তু Rufus-এর "প্রতি PC fixer-এর USB-তে Rufus থাকে" (UpdateStar, Nov 2026) — এই দলই Rufus-এর মূল ব্যবহারকারী।
- **কী চায়:** গতি (Rufus-এর মতো দ্রুত), verified write (লেখার পর যাচাই), bad-block check, একাধিক ISO-র জন্য multi-boot (Ventoy), নির্ভরযোগ্যতা।
- **কী অভিযোগ করে:**
  - এক ISO-র জন্য Rufus, multi-boot-এর জন্য Ventoy — দুটো টুল লাগে।
  - Ventoy-র Secure Boot MOK enroll — প্রতিটা নতুন মেশিনে নীল MokManager screen-এ key enroll করতে হয়; গ্রাহকের সামনে বিব্রতকর।
  - Etcher ধীর — একই 6.48 GB ISO-তে Etcher ~১৩:৪৫ মিনিট (write+verify), Rufus ~১১:২৩ মিনিট (Fileion, Nov 2026)।
- **KalaBoot-এর উত্তর:** Rufus-এর কাছাকাছি গতি (Phase 67-এ মাপা হবে), লেখার আগে ও পরে SHA-256 verify, bad-block check, MOK-ছাড়া Secure Boot (ISO-র নিজের signed bootloader)। Multi-boot v1.0-তে নয় — এই দলের একাংশ Ventoy-তেই থাকবে, সেটা মেনে নেওয়া হয়েছে।

### ৩.৩ Segment 3 — PC builder ও power user (সবচেয়ে দাবিদার)

- **কে:** নিজের PC বানায়, Windows + Linux দুটোই চালায়, TPM bypass চায়, UEFI + Legacy দুটোই চায় (Persona Tanvir, Phase 1)।
- **কতজন:** Linux desktop ৬.১২% (Nov 2026) — এই দলের বড় অংশ; ভারতে Linux ১৪.১৬%।
- **কী চায়:** GPT/MBR ও UEFI/BIOS-এর পূর্ণ নিয়ন্ত্রণ, TPM/Secure Boot bypass, FAT32-র 4 GB install.wim সমস্যার সমাধান, persistence (Linux Live USB-তে পরিবর্তন সংরক্ষণ)।
- **কী অভিযোগ করে:**
  - FAT32-র 4 GB সীমায় Windows install.wim (৫ GB+) আটকে যায় — Rufus-এর UEFI:NTFS ছাড়া সমাধান নেই।
  - Ventoy-র Secure Boot সমস্যা — shim SBAT verification fail, Lenovo ThinkPad-এ signed-boot ভাঙে (GitHub issue-তে বারবার)।
  - macOS-এ Rufus চলে না — Mac ব্যবহারকারীকে Etcher (ভারী) বা command-line `dd` ব্যবহার করতে হয়।
- **KalaBoot-এর উত্তর:** Auto GPT/MBR + UEFI/BIOS, UEFI:NTFS-ধাঁচের সমাধান (Phase 31 spike), TPM bypass opt-in, macOS/Linux পরে (Phase 85–89)।

### ৩.৪ Segment 4 — শিক্ষা প্রতিষ্ঠান ও NGO (বড়, কিন্তু অবহেলিত)

- **কে:** স্কুল, কলেজ, ট্রেনিং সেন্টার — একসাথে অনেক PC-তে OS install করে; Linux Live USB দিয়ে ক্লাস চালায়।
- **কী চায়:** Free (বাজেট নেই), সহজ (শিক্ষক নিজে পারবে), বাংলা নির্দেশনা, পুরনো PC-তে চলে (হালকা)।
- **KalaBoot-এর উত্তর:** সম্পূর্ণ free, হালকা (<১০ MB, <১০০ MB memory), বাংলা UI — এই segment-এর জন্য KalaBoot-এর চেয়ে ভালো বিকল্প বাজারে নেই।

### ৩.৫ Segment-এর আকারের অনুমান (সতর্কতার সঙ্গে)

| Segment | আকারের অনুমান | ভিত্তি |
|---|---|---|
| সাধারণ ব্যবহারকারী | **সবচেয়ে বড় — কোটির ঘরে** | Windows 11-এর ১০০ কোটি ব্যবহারকারী; বছরে reinstall-এর হার ধরলে |
| টেকনিশিয়ান / IT | মাঝারি — লাখের ঘরে (বিশ্বব্যাপী) | Rufus-এর ১০০ মিলিয়ন+ download-এর একাংশ |
| PC builder / power user | মাঝারি — Linux desktop ৬.১২% | StatCounter, Nov 2026 |
| শিক্ষা / NGO | বড়, কিন্তু ছড়ানো | বাংলাদেশে কম্পিউটার ব্যবহার ১১.৮% — শিক্ষা প্রতিষ্ঠানেই বেশি |

> এই আকারের সংখ্যা অনুমান — কোনো প্রতিষ্ঠান segment-ভিত্তিক হিসাব প্রকাশ করে না। Phase 8 (Success Metrics)-এ পরিমাপযোগ্য লক্ষ্য ঠিক করার সময় এই অনুমানকে লক্ষ্য হিসেবে ব্যবহার করা হবে, সত্য হিসেবে নয়।

---

## ৪. ব্যবহারকারীর চাহিদা — কী খোঁজে, কী অভিযোগ করে

### ৪.১ সবচেয়ে বেশি খোঁজা বিষয় (web search ও তুলনামূলক নিবন্ধ থেকে)

1. **"Windows 11 bootable USB"** — সবচেয়ে বেশি খোঁজা; YouTube-এ Rufus টিউটোরিয়াল (IT. Next, Nov 2026, ৯.৫K views) — সাধারণ ব্যবহারকারী ভিডিও দেখে শেখে।
2. **"Rufus vs Ventoy vs Etcher"** — 2026-এ একাধিক তুলনামূলক নিবন্ধ (TrendsWheel, BrowserStay, iTechGuides) — ব্যবহারকারী কোনটা নেবে বুঝতে পারে না।
3. **"Ventoy Secure Boot fix / MOK enroll"** — Ventoy-র সবচেয়ে বেশি জিজ্ঞাসিত সমস্যা।
4. **"Rufus TPM bypass Windows 11"** — পুরনো PC-তে Windows 11 install-এর সবচেয়ে বেশি খোঁজা বিষয়।
5. **"Etcher alternative lightweight"** — Etcher-এর ভারী হওয়ার কারণে হালকা বিকল্প খোঁজা হয়।

### ৪.২ অভিযোগের তালিকা (প্রতিযোগী অনুযায়ী)

| প্রতিযোগী | মূল অভিযোগ | প্রমাণ |
|---|---|---|
| Rufus | **জটিল UI** — নতুন ব্যবহারকারী option-এর ভিড়ে হারিয়ে যায়; ভুল partition scheme বাছলে বুট হয় না | Phase 5; iTechGuides 2026 — "requires correct firmware settings" |
| Rufus | **Windows-only** — macOS/Linux ব্যবহারকারীর কাছে কোনো Rufus নেই | Phase 5; Ventoy Linux গাইড — "Rufus is Windows-based" |
| Rufus | **ISO verify স্বয়ংক্রিয় নয়** — checksum দেখায়, কিন্তু মিলিয়ে থামায় না | Phase 5 |
| Ventoy | **Secure Boot MOK ঝামেলা** — প্রথম বুটে "Verification failed: (0x1A) Security Violation", MokManager-এ key enroll করতে হয়; প্রতি মেশিনে একবার | TrendsWheel Dec 2026; BrowserStay Dec 2026; GitHub issue-তে বারবার |
| Ventoy | **দুই ধাপের কাজ** — প্রথমে install, তারপর ISO copy; নতুন ব্যবহারকারী বোঝে না | Phase 5 |
| balenaEtcher | **ভারী** — ৯৮৬ MB install, ৩৮০–৮১৫ MB memory; Electron-এর কারণে ধীর (launch ৩–৪ সেকেন্ড) | Phase 5; Fileion Nov 2026 |
| balenaEtcher | **Telemetry default ON** — anonymous usage analytics default-এ চালু; gear icon-এর পেছনে toggle | BrowserStay Dec 2026 |
| balenaEtcher | **Windows installer-এ ধীর ও নিয়ন্ত্রণ নেই** — GPT/MBR, FAT32/NTFS বাছা যায় না | Phase 5; iTechGuides 2026 |
| UNetbootin / Win32 DI | **থেমে আছে** — 2021 / 2017 থেকে update নেই; নতুন OS-এ সমস্যা | Phase 5 |
| সব টুল | **ভুল disk-এ লেখার ভয়** — কোনো টুলেই system-disk-এর শক্ত block নেই | Phase 5; iTechGuides — "Every tool can erase the selected device" |

### ৪.৩ চাহিদার সারাংশ — ব্যবহারকারী যা চায় (অগ্রাধিকার ক্রমে)

1. **সহজতা** — ৩-ক্লিক, কোনো সিদ্ধান্ত নিতে না হয় (Auto Mode)।
2. **নিরাপত্তা** — ভুল disk-এ লেখা অসম্ভব; লেখার আগে ISO যাচাই।
3. **গতি ও হালকা-ভাব** — Rufus-এর মতো দ্রুত, Etcher-এর মতো ভারী নয়।
4. **Secure Boot-এ ঝামেলা নেই** — MOK enroll ছাড়া বুট।
5. **Cross-platform** — Windows-এ Rufus, macOS/Linux-এ একই টুল।
6. **Free** — কোনো paywall, trial সীমা, telemetry default ON নয়।

এই ৬টি চাহিদাই KalaBoot-এর PRD-তে (Phase 3) আছে — বাজার গবেষণা PRD-কে ভুল প্রমাণ করেনি, বরং নিশ্চিত করেছে।

---

## ৫. বাংলাদেশ — আলাদা বাজার

### ৫.১ বাংলাদেশের সংখ্যা

| বিষয় | সংখ্যা | উৎস |
|---|---|---|
| ইন্টারনেট ব্যবহারকারী (৫ বছর+) | **৫৯.২%** (Apr–Jun 2026), এক বছর আগে ৫৫.০% | BBS ICT Access and Use Survey 2025-26 |
| ইন্টারনেট subscriber | **১৩৭.৬৬ মিলিয়ন** (Aug 2026), Jan-এ ছিল ১২৮.৯৯ মিলিয়ন | BTRC |
| মোবাইল ফোন ব্যবহার | ৮৯.৬% | BBS |
| **কম্পিউটার ব্যবহারকারী** | **মাত্র ১১.৮%** (এক বছর আগে ১১.৬%) | BBS |
| পরিবারে কম্পিউটার আছে | **মাত্র ৯.১%** (আগের বছর ৯.২% — কমেছে) | BBS |
| শহরে কম্পিউটার আছে (পরিবার) | ২১.১% | BBS |
| গ্রামে কম্পিউটার আছে (পরিবার) | মাত্র ৩.৬% | BBS |
| ঢাকায় ইন্টারনেট ব্যবহার | ৭৭.১% (সবচেয়ে বেশি জেলা) | BBS |
| শহর-গ্রাম ইন্টারনেট ফাঁক | ৩২.১ percentage point | BBS |

### ৫.২ বাংলাদেশের জন্য এর মানে

- **কম্পিউটার ব্যবহারকারী কম (১১.৮%), কিন্তু বাড়ছে** — বাংলাদেশে KalaBoot-এর বাজার বিশ্ববাজারের চেয়ে ছোট, কিন্তু বাড়ন্ত। কম্পিউটার যাদের আছে, তারাই Windows reinstall করে — তারাই KalaBoot-এর প্রথম ব্যবহারকারী।
- **পুরনো/কম RAM-এর PC বেশি** — বাংলাদেশে নতুন PC কম, পুরনো PC-তে Windows 11 bypass-এর চাহিদা বেশি। Etcher-এর মতো ভারী টুল পুরনো PC-তে চলে না — KalaBoot-এর হালকা-ভাব এখানে সবচেয়ে বড় সুবিধা।
- **বাংলা UI-র সুযোগ** — কোনো প্রতিযোগীরই বাংলা UI নেই (Rufus-এ ৩৮ ভাষা আছে, বাংলাও আছে — কিন্তু UI জটিল)। KalaBoot-এর বাংলা UI + সহজ ৩-ক্লিক বাংলাদেশের সাধারণ ব্যবহারকারীর জন্য সবচেয়ে বড় আকর্ষণ।
- **টেকনিশিয়ান-কেন্দ্রিক বাজার** — ঢাকায় (IDB ভবন, এলিফ্যান্ট রোড) শত শত কম্পিউটার দোকান দিনে ৫–১০টি মেশিনে Windows install করে — তারাই KalaBoot-এর প্রথম দিকের সবচেয়ে গুরুত্বপূর্ণ ব্যবহারকারী (word-of-mouth-এর উৎস)।
- **ইন্টারনেট ধীর/মহার্ঘ হতে পারে** — ১ GB-র ISO download-এর চেয়ে ছোট টুল download (KalaBoot <১০ MB বনাম Etcher ২৬১ MB) বাংলাদেশে বাস্তব সুবিধা।

### ৫.৩ বাংলাদেশে বিতরণ (distribution) — free-তে

- GitHub Releases (free) — মূল বিতরণ।
- Facebook/YouTube টিউটোরিয়াল (বাংলায়) — বাংলাদেশের ব্যবহারকারী ভিডিও দেখে শেখে (Rufus টিউটোরিয়াল ভিডিওর ৯.৫K views-এর মতো)।
- কম্পিউটার দোকানের টেকনিশিয়ান — তাদের কাছে পৌঁছালে তারাই ছড়িয়ে দেবে।
- কোনো paid বিজ্ঞাপন নয় — বাজেট ০।

---

## ৬. বাজারের সুযোগ — KalaBoot কোথায় জিতবে

### ৬.১ সুযোগের মানচিত্র

| সুযোগ | কত বড় | কে দখল করে আছে | KalaBoot-এর জবাব |
|---|---|---|---|
| "Rufus-এর মতো, কিন্তু সহজ" | **সবচেয়ে বড়** — সাধারণ ব্যবহারকারী, কোটির ঘরে | কেউ না — Rufus জটিল, Etcher ভারী | Auto Mode ৩-ক্লিক |
| "Etcher-এর মতো সহজ, কিন্তু হালকা" | বড় — পুরনো PC, কম RAM | কেউ না | Native Rust, <১০ MB, <১০০ MB memory |
| "Rufus Windows-এ, KalaBoot সবখানে" | মাঝারি, বাড়ছে — Linux ৬.১২% | Etcher (ভারী), UNetbootin (থেমে আছে) | macOS/Linux পরে (Phase 85–89) |
| "ভুল ডিস্কে লেখা অসম্ভব" | সব segment-এ | কেউ না — কারও শক্ত block নেই | System-disk block + লাল সতর্কতা + double-confirm |
| "থেমে যাওয়া টুলের ব্যবহারকারী" | মাঝারি | UNetbootin, Win32 DI থেমে আছে | Maintained, আধুনিক, free |
| "বাংলাদেশের বাংলা ব্যবহারকারী" | ছোট, কিন্তু একচেটিয়া | কেউ না | বাংলা UI, হালকা আকার |

### ৬.২ বাজারে ঢোকার ক্রম (go-to-market, free-তে)

1. **প্রথমে Windows সাধারণ ব্যবহারকারী + টেকনিশিয়ান** (v1.0) — সবচেয়ে বড় বাজার, Rufus-এর জায়গা।
2. **তারপর Linux ব্যবহারকারী** (Windows-এ Linux Live USB) — Linux desktop বাড়ছে।
3. **তারপর macOS/Linux host** (Phase 85–89) — Rufus-এর অনুপস্থিতির ফাঁক।
4. **বাংলাদেশে টেকনিশিয়ান ও শিক্ষা প্রতিষ্ঠান** — word-of-mouth-এর উৎস।

### ৬.৩ যা বাজারে নেই, KalaBoot-এ থাকবে (একসাথে)

- ছোট (<১০ MB) + হালকা (<১০০ MB) + সহজ (৩-ক্লিক) + নিরাপদ (ভুল-ডিস্ক ব্লক + দুই ধাপে verify) + cross-platform + সম্পূর্ণ free + বাংলা UI।
- Phase 5-এর সিদ্ধান্তের সঙ্গে মিলে যায়: **Rufus-এর গতি ও নিয়ন্ত্রণ + Etcher-এর সহজতা + Pi Imager-এর cross-platform, একসাথে, ০ টাকায়।**

---

## ৭. ঝুঁকি — বাজারের দিক থেকে

| # | ঝুঁকি | প্রভাব | মোকাবিলা |
|---|---|---|---|
| M1 | **Rufus-ই যথেষ্ট ভালো** — বেশিরভাগ ব্যবহারকারী Rufus-এ সন্তুষ্ট, বদলাতে চাইবে না | HIGH | KalaBoot-কে Rufus-এর চেয়ে স্পষ্টভাবে সহজ ও নিরাপদ হতে হবে; "Rufus-এর মতো, কিন্তু সহজ" — পার্থক্য চোখে দেখা যেতে হবে |
| M2 | **Ventoy multi-boot-এর চাহিদা বাড়ছে** (৮২k star) — KalaBoot v1.0-তে multi-boot নেই | MEDIUM | v1.0-তে এক ISO-কে নিখুঁত করা; multi-boot পরে ভাবা যাবে (PRD-এর সিদ্ধান্ত বহাল) |
| M3 | **বাংলাদেশের বাজার ছোট** — কম্পিউটার ব্যবহারকারী মাত্র ১১.৮% | MEDIUM | বাংলাদেশ প্রথম বাজার নয় — বিশ্ববাজার প্রথমে, বাংলাদেশ বিশেষ সুযোগ হিসেবে |
| M4 | **বাজারের আকারের সংখ্যা অনিশ্চিত** — USD 1.42 বিলিয়ন অনুমান, free টুলের বাজারের সঠিক হিসাব নেই | LOW | টাকার অঙ্কে নয়, ব্যবহারকারীর সংখ্যায় (download/star) সাফল্য মাপা হবে — Phase 8-এ |
| M5 | **Microsoft Media Creation Tool** — অফিসিয়াল, সহজ, free — সাধারণ Windows ব্যবহারকারীর প্রথম পছন্দ | MEDIUM | MCT শুধু Windows ISO, কোনো নিয়ন্ত্রণ নেই, TPM bypass নেই — KalaBoot-এর পার্থক্য এখানেই |

---

## ৮. সিদ্ধান্ত

1. **GO বহাল** — Phase 0 ও Phase 5-এর সিদ্ধান্ত ঠিক আছে। বাজার বাড়ছে (CAGR ৮.৩%), চাহিদা প্রমাণিত (Rufus ১০০ মিলিয়ন+ download, Ventoy ৮২k star), ফাঁক আছে (কেউই ছোট+হালকা+সহজ+নিরাপদ+cross-platform একসাথে দেয় না)।
2. **প্রধান বাজার: Windows সাধারণ ব্যবহারকারী** — Windows 11-এর ১০০ কোটি ব্যবহারকারী ও Windows 10 support শেষ হওয়ার ঢেউ KalaBoot-এর সবচেয়ে বড় সুযোগ।
3. **দ্বিতীয় বাজার: টেকনিশিয়ান** — তারাই প্রথম দিকের ব্যবহারকারী ও প্রচারক হবে।
4. **বাংলাদেশ বিশেষ সুযোগ, প্রধান বাজার নয়** — বাংলা UI ও হালকা আকার বাংলাদেশে একচেটিয়া সুবিধা, কিন্তু কম্পিউটার ব্যবহারকারী মাত্র ১১.৮% — বিশ্ববাজারই প্রধান।
5. **PRD-র ৬টি চাহিদা বাজার গবেষণায় নিশ্চিত হয়েছে** — সহজতা, নিরাপত্তা, গতি/হালকা-ভাব, MOK-ছাড়া Secure Boot, cross-platform, free।
6. **পরের ধাপ:** Phase 7 — Pricing Research (প্রতিযোগীরা free নাকি paid, KalaBoot free রাখার যুক্তি)।

---

## ৯. তথ্যসূত্র (যাচাই: 2026-12-24, public web search)

- বাজারের আকার: Growth Market Reports — Bootable Media Creation Software Market, USD 1.42B (2024) → USD 2.89B (2033), CAGR 8.3%
- Rufus: 100M+ download (riverlee/toolcompare), GitHub 38,778 stars (toprepo.dev), rufus.ie ~5.1M monthly visit (G7J), Uptodown 22.5M download, TechSpot 1.2M download
- Ventoy: GitHub 82,256 stars, 17M+ download (devpik), v1.1.18 390,000+ download (ReviewRamble, Dec 2026)
- balenaEtcher: GitHub 34,970 stars, Softonic 245K+ download
- Windows 11: 1 বিলিয়ন ব্যবহারকারী — Microsoft FY2026 Q2 earnings call, Jan 2026 (PCWorld, WindowsForum, pbxscience)
- Windows 10 support শেষ: 14 Oct 2025 (Microsoft lifecycle)
- Linux desktop: 6.12% Nov 2026, 2026 গড় 5.35% (StatCounter); ভারতে 14.16%
- বাংলাদেশ: BBS ICT Access and Use Survey 2025-26 (ইন্টারনেট 59.2%, কম্পিউটার 11.8%, পরিবারে কম্পিউটার 9.1%); BTRC (ইন্টারনেট subscriber 137.66M, Aug 2026)
- অভিযোগ ও তুলনা: TrendsWheel (Dec 2026), BrowserStay (Dec 2026), iTechGuides (2026), Fileion তুলনামূলক পরীক্ষা (Nov 2026), win32diskimager.org Ubuntu গাইড (Apr 2026)
- আগের ধাপ: Phase 0–3 report, Phase 4 report, Phase 5 report (`docs/phase-5-competitor-research.md`)
