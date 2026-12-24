# KalaBoot — ৬০টি নতুন Agent (২০২৬-১২-২৪)

**ব্যবহারকারীর নির্দেশ:** ২৫টি নয়, ৪০টি নয় — ৬০টি নতুন Agent যোগ করতে হবে। No duplicate, সব নিয়ম মানতে হবে।
**নীতি:** Autonomous — সব auto, কোনো প্রশ্ন নয়। শুধু real-disk write / signing / release gate-এ থামতে হবে।

## সংখ্যার সংশোধন — গুরুত্বপূর্ণ

ব্যবহারকারীর হিসাবে লেখা ছিল ৮৬ + ৬০ = ১৪৬। Source যাচাই করে দেখা গেছে আসল baseline আলাদা:

| ধাপ | মোট Agent | বিশেষায়িত (Rufus ছাড়া) |
|---|---|---|
| যাচাই করা baseline (দুটো space-এই) | **৮৭** | ৮৬ |
| + প্রথম ২৫টি নতুন Agent | ১১২ | ১১১ |
| + পরের ৩৫টি নতুন Agent | **১৪৭** | **১৪৬** |

তাই ৬০টি নতুন Agent যোগ করার পর সঠিক মোট: **১৪৭টি (Rufus Orchestrator + ১৪৬ জন বিশেষায়িত)**, ব্যবহারকারীর লেখা ১৪৬ নয়।
দুটো space-এর সব সংখ্যার রেফারেন্স (stat, registry, Master Prompt/AGENTS.md template, Activation Matrix সারসংক্ষেপ, Blueprint) ৮৬/৮৭ → ১১১/১১২ → ১৪৬/১৪৭-তে হালনাগাদ করা হয়েছে।

## Duplicate যাচাই — রেকর্ড

**পদ্ধতি:** দুটো space-এর source থেকে Agent-এর নামের তালিকা বের করে গোনা হয়েছে —
KalaBoot space-এ `#agentGrid`-এর `<article class="agent">` কার্ড, Plug-and-Play space-এ JS Agent array-এর entry।
প্রতিটা নতুন Agent যাচাই করা হয়েছে (ক) আগের তালিকার সঙ্গে, (খ) অন্য নতুন Agent-দের সঙ্গে — নামে duplicate নেই, ভূমিকায় overlap নেই।

**বাদ দেওয়া প্রার্থী (overlap বলে):**
Release Notes, Changelog, Recovery, Privacy — আগেই আছে।
Telemetry, Support Ticket, Community Moderator, Docs Translation, Benchmark Comparison, Dependency Bot, Licence Compliance, Accessibility Audit, Performance Profiler, Memory Leak-ধাঁচের প্রার্থী — আগের Agent-দের সঙ্গে overlap করে বলে প্রথম দফায় বাদ দেওয়া হয়েছিল; Memory Leak Agent পরে আলাদা সীমানা দিয়ে যোগ করা হয়েছে (Memory Agent Agent-দের STATE/স্মৃতি রাখে, Memory Leak Agent কোডের RAM leak খোঁজে — দুটো আলাদা, কার্ডে সীমানা লেখা আছে)।
Database, API, Payment, Chatbot Agent — KalaBoot-এ এসব নেই (Not Applicable), তাই যোগ করা হয়নি।

**যাচাইয়ের ফল (builder-দের source যাচাই):**
- KalaBoot space: কার্ড ৮৭ → ১১২ → **১৪৭**, নামে duplicate নেই, stat 146/147, Matrix-এর HTML সারি ও Blueprint লাইন দুটোতেই নতুন Agent-রা Phase অনুযায়ী Active (Phase 30, 44, 83, 99 spot-check), JS syntax ঠিক।
- Plug-and-Play space: JS array-র দৈর্ঘ্য node দিয়ে **১৪৭**, duplicate নাম নেই, প্রথম নতুন VM Lab ও শেষ ARM Support, পুরনো ১১১/১১২ সংখ্যা আর নেই, Activation Matrix-এর ১০০টি Phase সারিতেই নতুন Agent Phase অনুযায়ী যোগ (Phase 7, 30, 83 নমুনা যাচাই), JS parse ঠিক।

## মানা হয়েছে এমন সব নিয়ম

- Same-to-same: দুটো space-এ একই ৬০টি Agent, একই ক্রম, একই সংখ্যা।
- কালো theme, বাংলায়।
- GPLv3 1:1 port context: Rufus source থেকে Rust-এ port, GPLv3 open source, Rust-only, native GUI-only।
- Figma UI 100% same-to-same (আগের সিদ্ধান্ত, এই task-এ UI বদলানো হয়নি)।
- Budget ০: নতুন Agent-দের জন্য কোনো paid টুল/খরচ নেই।
- Autonomous, no-ask: routine সিদ্ধান্ত নিজে নেওয়া হয়েছে; শুধু real-disk write / signing / release gate-এ থামার নিয়ম বহাল।
- প্রতিটা নতুন Agent Rufus Orchestrator-এর অধীনে, just-in-time activate হবে, নিজের কাজ নিজে approve করবে না।

## ৬০টি নতুন Agent — পূর্ণ তালিকা

### প্রথম ২৫টি (Crash Analytics → Log Agent)

| # | Agent | দল | ভূমিকা | Active Phase | যাচাই করে |
|---|---|---|---|---|---|
| ১ | Crash Analytics Agent | যাচাই | crash dump/minidump সংগ্রহ, গোষ্ঠীবদ্ধ করা, কোন crash বারবার হচ্ছে ও কোন release-এ শুরু হলো তা খোঁজা | 65–69, 92 | Reviewer + Test |
| ২ | Video Tutorial Agent | Release | বাংলা ও ইংরেজিতে tutorial ভিডিওর script ও screen recording নির্দেশনা | 84, 94–95 | UX Research + Docs & i18n |
| ৩ | Screenshot Agent | Release | ডক, website ও store listing-এর screenshot নেওয়া ও annotate করা | 51–57, 83–84 | UI/UX + Docs & i18n |
| ৪ | Disk Health Agent | তৈরি | SMART, bad sector, wear, fake capacity-র ইঙ্গিত; লেখার আগে অসুস্থ disk-এ সতর্কতা | 30, 40–43, 65 | Rust Core + QA/Test |
| ৫ | USB Speed Test Agent | তৈরি | USB stick-এর read/write গতি মাপা, ধীর/নকল stick চিহ্নিত করা | 40–43, 65–67 | Benchmark + Rust Core |
| ৬ | Firmware Agent | তৈরি | USB controller/firmware তথ্য পড়া ও গবেষণা; flash করা নয় — শুধু তথ্য ও সামঞ্জস্য যাচাই | 30, 85–88 | Windows API Research + Security |
| ৭ | Bootloader Agent | তৈরি | bootloader ফাইল ও boot chain যাচাই (UEFI boot, UEFI:NTFS ধাঁচ) | 44, 59 | Rust Core + UEFI |
| ৮ | Partition Agent | তৈরি | GPT/MBR partition table তৈরি, alignment ও যাচাই | 59 | Rust Core + Security |
| ৯ | File System Agent | তৈরি | FAT32/NTFS/exFAT format logic, cluster size, 4GB-র বেশি ফাইল (WIM split) | 58–59 | Rust Core + Test |
| ১০ | Uninstaller Agent | Release | আনইনস্টল: app, leftover ফাইল ও config পরিষ্কার, portable cleanup | 80–83, 99 | Windows + QA/Test |
| ১১ | ISO Download Agent | তৈরি | browser দিয়ে ISO download flow, mirror যাচাই, resume, SHA-256 মেলানো (v1.0-তে optional) | 53 | Security + Error Research |
| ১২ | Installer Agent | Release | installer/package বানানো: portable .exe ও installer, version ও signature যাচাই | 80–83 | Build + Signing |
| ১৩ | Store Listing Agent | Release | Microsoft Store / GitHub Releases listing: বিবরণ, screenshot, নীতি | 83–84 | Marketing + Legal |
| ১৪ | Website Agent | Release | GitHub Pages website: download পাতা, ডক লিংক, release খবর | 83 | Docs & i18n + Marketing |
| ১৫ | FAQ Agent | Release | FAQ ও help centre লেখা ও হালনাগাদ | 84, 94 | Support & Telemetry + UX Research |
| ১৬ | Issue Triage Agent | যাচাই | GitHub issue triage: label, duplicate, reproduce-এর অনুরোধ, অগ্রাধিকার | 76–78, 94 | QA/Test + Support & Telemetry |
| ১৭ | Regression Agent | যাচাই | regression suite-এর মালিক; পুরনো কাজ নতুন build-এ ভাঙলো কি না, bisect | 62–65, 90–91 | Test + E2E Test |
| ১৮ | Compatibility Agent | যাচাই | OS ও hardware সামঞ্জস্যের matrix (Windows build, UEFI/BIOS, Secure Boot) | 65, 89 | Platform + E2E Test |
| ১৯ | Hardware Agent | তৈরি | hardware শনাক্তকরণ: USB controller, chipset, test hardware-এর তালিকা | 30, 40–43 | Windows API Research + Rust Core |
| ২০ | User Feedback Agent | Release | অ্যাপের ভেতরে feedback সংগ্রহ: survey, rating, feature দাবি | 74–78, 94–96 | Analytics + UX Research |
| ২১ | Penetration Test Agent | যাচাই | আক্রমণের অনুকরণ করে দুর্বলতা খোঁজা | 66, 70 | Security + Threat Modeling |
| ২২ | Supply Chain Agent | যাচাই | dependency provenance, SLSA, attestation যাচাই | 70–73, 91 | SBOM + Security |
| ২৩ | UEFI Agent | তৈরি | UEFI spec, Secure Boot database, OVMF test | 30–32, 59, 65 | Windows API Research + E2E Test |
| ২৪ | Error Message Agent | যাচাই | ব্যবহারকারীর সামনে আসা error বার্তার ভাষা ও recovery ধাপ লেখা | 57, 68 | UX Research + Error Research |
| ২৫ | Log Agent | তৈরি/যাচাই | log সংগ্রহ, log viewer, log থেকে ব্যক্তিগত তথ্য ছাঁটা | 47, 92 | Privacy + Monitoring |

### পরের ৩৫টি (VM Lab → ARM Support)

| # | Agent | দল | ভূমিকা (ও পাশের Agent-এর সঙ্গে সীমানা) | Active Phase | যাচাই করে |
|---|---|---|---|---|---|
| ২৬ | VM Lab Agent | তৈরি | VM lab-এর মালিক: QEMU/OVMF image, snapshot, VM-এর ব্যবস্থা; E2E Test VM-এ test চালায়, এটা lab-টাই চালায় | 30–32, 65 | E2E Test + Build |
| ২৭ | Test Data Agent | যাচাই | test fixture ও test ডেটা: test ISO, test USB image, ভাঙা ISO-র নমুনা; Test Agent test লেখে, এটা ডেটা জোগায় | 62–64 | Test + Fuzzing |
| ২৮ | Press & Launch Agent | Release | press kit, launch ঘোষণা, release-এর খবর; Marketing অবস্থান দেখে, এটা press/launch করে | 80–84 | Marketing + Legal |
| ২৯ | Donation & Sponsorship Agent | Release | GitHub Sponsors, donation, sponsor-দের ব্যবস্থা; Sales দাম/বিক্রি দেখে, এটা free OSS-এর donation দেখে | 83–84, 95 | Legal + Community |
| ৩০ | OS Update Watch Agent | তৈরি | Windows/macOS/Linux OS update নজরদারি; Compatibility matrix রাখে, এটা OS update-এর খবর জোগায় | 30, 90–91 | Compatibility + Windows API Research |
| ৩১ | Secure Boot Agent | তৈরি | Secure Boot key, certificate, DB/DBX, enrolment, revocation; UEFI spec দেখে, এটা Secure Boot-এর key/নীতি দেখে | 30–32, 59, 65 | UEFI + Security |
| ৩২ | TPM Agent | তৈরি | TPM 2.0, attestation, Windows 11-এর TPM শর্ত; Secure Boot Agent Secure Boot দেখে, এটা TPM দেখে | 44, 59 | Windows API Research + Security |
| ৩৩ | WIM/ESD Agent | তৈরি | Windows imaging: WIM split, ESD; File System format logic দেখে, এটা Windows image ফাইল দেখে | 44, 58–59 | Rust Core + File System |
| ৩৪ | Mirror & CDN Agent | Release | download mirror ও CDN: mirror তালিকা, download অখণ্ডতা; ISO Download flow দেখে, এটা mirror/CDN ব্যবস্থা দেখে | 74, 83 | DevOps/Release + Security |
| ৩৫ | Deprecation & Sunsetting Agent | Release | deprecation নোটিস ও sunsetting: ১২ মাস আগে জানানো; Maintenance নিয়মিত update দেখে, এটা feature তোলার নীতি দেখে | 97–99 | Legal + Maintenance |
| ৩৬ | Memory Leak Agent | যাচাই | RAM memory leak খোঁজা: heap tracking, sanitizer; Memory Agent Agent-দের STATE/স্মৃতি রাখে, এটা কোডের RAM leak খোঁজে | 62, 66–67 | Profiling + Test |
| ৩৭ | Threading & Concurrency Agent | তৈরি | async/threading, race condition, deadlock; Rust Core মূল logic লেখে, এটা concurrency-র নিরাপত্তা দেখে | 40–49 | Rust Core + Reviewer |
| ৩৮ | Unsafe Code Audit Agent | যাচাই | Rust unsafe block-এর audit ও soundness; Security সাধারণ নিরাপত্তা দেখে, Audit নিয়ম মানা যাচাই করে — এটা শুধু unsafe কোডের audit করে | 60–62, 70 | Security + Code Review |
| ৩৯ | FFI Agent | তৈরি | foreign function interface: Win32 API binding, windows-rs; Windows API Research docs থেকে উত্তর দেয়, এটা FFI binding লেখে | 30–32, 40 | Windows API Research + Rust Core |
| ৪০ | Build Reproducibility Agent | তৈরি | reproducible build: একই source থেকে একই binary; Build build ব্যবস্থা ও CI চালায়, এটা পুনরুৎপাদনযোগ্যতা যাচাই করে | 33–38 | Build + SBOM |
| ৪১ | Visual Regression Agent | যাচাই | UI-র pixel-diff তুলনা; Screenshot Agent screenshot নেয়, এটা মিলিয়ে পার্থক্য খোঁজে | 51–57, 64 | UI/UX + E2E Test |
| ৪২ | Performance Budget Agent | যাচাই | performance budget-এর মালিক: লক্ষ্য ছাড়ালে সতর্কতা; Performance মাপে, Benchmark তুলনা রাখে — এটা budget/সীমা ঠিক করে | 65–67 | Performance + Benchmark |
| ৪৩ | Portable Mode Agent | তৈরি | portable সংস্করণের আচরণ: config/ডেটা কোথায় থাকবে; Installer installer বানায়, এটা portable mode দেখে | 34, 50, 80 | Windows + Installer |
| ৪৪ | Settings Agent | তৈরি | settings/preferences ব্যবস্থা: schema, সংরক্ষণ, পুরনো settings migration; UI/UX design করে, এটা ব্যবস্থা দেখে | 50–51, 69 | UI/UX + Data |
| ৪৫ | Interactive Tutorial Agent | Release | অ্যাপের ভেতরে guided tour ও interactive শেখানো; Video Tutorial ভিডিও বানায়, Onboarding প্রথমবারের পরিচিতি দেয় — এটা ভেতরের ধাপে ধাপে শেখানো দেখে | 55, 84 | Onboarding + UX Research |
| ৪৬ | Feature Flag Agent | তৈরি | feature flag ব্যবস্থা: অসম্পূর্ণ feature লুকানো, ধাপে ধাপে চালু; DevOps/Release rollout করে, এটা flag ব্যবস্থা দেখে | 38, 74, 79 | DevOps/Release + Gate |
| ৪৭ | Kill Switch Agent | যাচাই | kill switch-এর ব্যবস্থা ও পরীক্ষা: খারাপ release বা rogue agent থামানো; Incident runbook দেখে, এটা mechanism দেখে | 70, 93 | Incident + Security |
| ৪৮ | Audit Trail Agent | যাচাই | tamper-evident audit log-এর ব্যবস্থা; Audit নিয়ম মানা যাচাই করে, এটা log ব্যবস্থা বানায় | 71, 92 | Audit + Security |
| ৪৯ | Threat Intelligence Agent | যাচাই | CVE ও threat feed থেকে খবর সংগ্রহ; Threat Modeling আক্রমণের পথ ভাবে, এটা বাইরের threat খবর জোগায় | 66, 70, 91 | Threat Modeling + Security |
| ৫০ | Trademark Watch Agent | Release | trademark ও domain-এর চলমান নজরদারি; Legal প্রাথমিক যাচাই করে, এটা নিয়মিত নজর রাখে | 7, 83, 96–99 | Legal + License |
| ৫১ | Domain Agent | Release | domain ও DNS-এর ব্যবস্থা; Website content চালায়, এটা domain/DNS দেখে | 83 | Website + Legal |
| ৫২ | Email & Newsletter Agent | Release | email নোটিফিকেশন ও newsletter; Support & Telemetry সাহায্য দেখে, এটা email যোগাযোগ দেখে | 84, 95 | Community + Privacy |
| ৫৩ | Code Documentation Agent | তৈরি | কোডের ডকুমেন্টেশন: rustdoc, কোডের মন্তব্য; Docs & i18n ব্যবহারকারীর ডক লেখে, এটা কোডের ডক লেখে | 60–62, 84 | Style Guide + Docs & i18n |
| ৫৪ | Migration Guide Agent | Release | Rufus/Ventoy/Etcher থেকে KalaBoot-এ আসার গাইড; Migration Agent কোডের migration দেখে, এটা ব্যবহারকারীর গাইড লেখে | 84, 94 | Docs & i18n + Competitor |
| ৫৫ | USB Driver Agent | তৈরি | USB driver গবেষণা: WinUSB, libusb ধাঁচ; Firmware firmware তথ্য দেখে, এটা driver দেখে | 30, 40–43 | Windows API Research + Hardware |
| ৫৬ | Encryption Agent | যাচাই | encrypted disk শনাক্তকরণ ও সতর্কতা; Security সাধারণ নিরাপত্তা দেখে, এটা encryption শনাক্তকরণ দেখে | 43, 70 | Security + Disk Health |
| ৫৭ | Diagnostics Agent | যাচাই | diagnostic bundle: bug report-এর জন্য system তথ্য; Log log সংগ্রহ করে, Crash Analytics crash বিশ্লেষণ করে — এটা bundle বানায় | 47, 92, 94 | Log + Support & Telemetry |
| ৫৮ | Disk Clone Agent | তৈরি | disk clone: এক USB থেকে আরেক USB-তে হুবহু কপি; Rust Core DD লেখা দেখে, এটা clone feature-এর মালিক (v1.1-এর পরের feature) | 40–49 | Rust Core + Test |
| ৫৯ | Legacy BIOS Agent | তৈরি | BIOS/CSM ও MBR boot: পুরনো hardware-এ boot; Bootloader bootloader ফাইল দেখে, UEFI UEFI দেখে — এটা legacy BIOS পথ দেখে | 44, 59 | Bootloader + E2E Test |
| ৬০ | ARM Support Agent | তৈরি | ARM64 support: Windows on ARM, ARM device-এ boot; Platform সব platform-এর মিল দেখে, এটা ARM-এর কাজ দেখে (ভবিষ্যৎ) | 85–89 | Platform + Compatibility |

## যাচাই — চূড়ান্ত ফল

- [x] KalaBoot space: Agent কার্ড ১৪৭টি, নামে duplicate নেই, stat 146/147, Activation Matrix (HTML ও Blueprint) হালনাগাদ।
- [x] Plug-and-Play space: Agent entry ১৪৭টি, duplicate নাম নেই, Activation Matrix-এর ১০০টি Phase সারি হালনাগাদ, JS parse ঠিক।
- [x] Same-to-same: দুটো space-এ একই ৬০টি নতুন Agent, একই ক্রম।
- [x] পুরনো Agent-এর কার্ড, theme, নেভিগেশন, Figma/UI অংশ অপরিবর্তিত।

## অমীমাংসিত / বাকি

- Share link এখনো আগের version দেখাচ্ছে (builder-দের share state: `current_build_published: false`, share update দরকার) — parent agent-কে publish/sync করতে হবে, নাহলে link-এ নতুন ৩৫টি দেখা যাবে না। এটা এই task-এর বাইরে, link-কে updated বলে দাবি করা যাবে না।
- Full code build: coordinator সমান্তরালে চলছে — এই task-এ তার code কাজ duplicate করা হয়নি। এখনো বাকি (আগের রিপোর্ট অনুযায়ী): VM-এ E2E যাচাই, NTFS spike-এর চূড়ান্ত সিদ্ধান্ত, signing/release gate (ব্যবহারকারীর অনুমোদন ছাড়া নয়), প্রথম real-disk write gate (শুধু VM/test disk), macOS/Linux shell, v1.0 release।
- আগের রিপোর্ট `25-new-agents.md` এই রিপোর্ট দিয়ে supersede করা হয়েছে; ৪০টি Agent-এর আলাদা রিপোর্ট বানানো হয়নি, কারণ ব্যবহারকারী শেষে ৬০টি বলেছেন — এই একটাই রিপোর্টে ৬০টির পূর্ণ তালিকা আছে।
