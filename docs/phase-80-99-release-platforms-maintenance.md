# KalaBoot — Phase 80–99: Release, Platforms, Maintenance

**তারিখ:** 2026-12-24
**অবস্থা:** পরিকল্পনা (PLAN) — **এখনো কিছুই execute করা হয়নি**
**আগের ধাপ:** Phase 0–79 (Discovery → PRD → Design → Core → Windows GUI → Quality → Hardening/Beta)
**বাজেট সিদ্ধান্ত (ব্যবহারকারী, 2026-12-24): সব free-তে, ০ বাজেট।** কোনো paid tool,
signing certificate, domain বা hosting খরচ নয়।

> **⚠️ সততার নোট — এই নথিটি শুধু পরিকল্পনা।**
>
> এই নথিতে যা লেখা আছে, তা **এখনো করা হয়নি** — ওয়েবসাইট বানানো হয়নি, docs
> প্রকাশ হয়নি, macOS/Linux shell **বানানো হয়নি**, কোনো release দেওয়া হয়নি।
> প্রতিটা অংশের শুরুতে "পরিকল্পনা" / "এখনো হয়নি" স্পষ্ট লেখা আছে।
> কোনো অংশ execute করতে হলে সংশ্লিষ্ট gate-এ যেতে হবে; যেখানে ব্যবহারকারীর
> অনুমোদন লাগবে, তা আলাদা করে চিহ্নিত করা আছে।
> **macOS/Linux shell এই task-এ বানানো হয়নি — শুধু design লেখা হয়েছে।**

---

## ০. Phase 80–99 এক নজরে

| গ্রুপ | Phase | নাম | Gate | ব্যবহারকারীর অনুমোদন? |
|---|---|---|---|---|
| Release | 80 | Release Notes | G80 | না |
| Release | 81 | Changelog | G81 | না |
| Release | 82 | **v1.0 Release** | G82 | **হ্যাঁ — প্রকাশের আগে** |
| Release | 83 | Website | G83 | না |
| Release | 84 | Docs | G84 | না |
| Platforms | 85 | macOS — AppKit | G85 | না |
| Platforms | 86 | macOS Signing | G86 | **হ্যাঁ** |
| Platforms | 87 | Linux — GTK4 | G87 | না |
| Platforms | 88 | Linux Packaging | G88 | না |
| Platforms | 89 | Cross-platform QA | G89 | না |
| Maintenance | 90 | Rust Updates | G90 | না (চলমান) |
| Maintenance | 91 | Dependency Updates | G91 | না (চলমান) |
| Maintenance | 92 | Monitoring | G92 | না (চলমান) |
| Maintenance | 93 | Incident Runbook | G93 | না |
| Maintenance | 94 | User Support | G94 | না |
| Maintenance | 95 | Community | G95 | না |
| Maintenance | 96 | Analytics | G96 | না |
| Maintenance | 97 | Version Support Policy | G97 | না |
| Maintenance | 98 | Deprecation Notice | G98 | না |
| Maintenance | 99 | Sunsetting | G99 | না |

**Milestone:** M5 v1.0 Release (G82) → M6 তিন platform (G89)।
Phase 90–99 একবার করে শেষ হওয়ার কাজ নয় — **চলমান**, প্রতি ৬ সপ্তাহে
(Rust release cycle) পুনরাবৃত্তি হবে।

---

## ১. Phase 80–82 — Release (পরিকল্পনা)

### ১.১ Phase 80 — Release Notes (G80) — পরিকল্পনা, খসড়া তৈরি হয়েছে

- Draft তৈরি হয়েছে: `docs/release-notes-v1.0.0-draft.md` — **DRAFT / NOT RELEASED**
  চিহ্নিত, G82-র আগে হালনাগাদ করতে হবে।
- Release notes-এ থাকবে: নতুন কী আছে (৩-ক্লিক Auto Mode, ভুল-ডিস্ক ব্লক,
  SHA-256 verify, FAT32/NTFS, WUE bypass), কী নেই (non-goals), known issues,
  download link (প্রকাশের সময়), signing/SmartScreen সতর্কতা, GPLv3 attribution
  (Rufus — Pete Batard)।
- **কিছুই publish করা হয়নি** — GitHub Release তৈরি হয়নি।

### ১.২ Phase 81 — Changelog (G81) — পরিকল্পনা, ফাইল তৈরি হয়েছে

- ফাইল তৈরি হয়েছে: `CHANGELOG.md` (repo root) — Keep a Changelog ধরনে,
  `v1.0.0 [Unreleased]` বিভাগসহ।
- নিয়ম: প্রতিটা release-এর আগে Changelog হালনাগাদ করতে হবে; প্রতিটা বদল
  Added / Changed / Fixed / Security / Removed বিভাগে লিখতে হবে।
- **এখনো প্রকাশ হয়নি** — Unreleased বিভাগটি v1.0.0 প্রকাশের সময়ই চূড়ান্ত হবে।

### ১.৩ Phase 82 — v1.0 Release (G82) — পরিকল্পনা, অনুমোদন বাকি

**ব্যবহারকারীর অনুমোদন লাগবে — অনুমোদন ছাড়া প্রকাশ নয়।**

প্রকাশের ধাপ (ক্রমানুসারে, এখনো কিছুই করা হয়নি):

1. Release checklist শেষ করা — `docs/release-notes-v1.0.0-draft.md`-এর শেষের
   checklist দেখুন (port fidelity audit AC-10, performance-এর চূড়ান্ত সংখ্যা,
   নাম/trademark যাচাই, signing পথ, Windows minimum version, Known Issues)।
2. Workspace version `0.1.0` → `1.0.0` করা (Cargo.toml — **এই task-এ বদলানো
   হয়নি**, G82-র সময় করতে হবে)।
3. Git tag `v1.0.0` দেওয়া, GitHub Release তৈরি করা — GitHub Releases (free),
   portable `.exe` asset হিসেবে।
4. Release notes-এর DRAFT চিহ্ন সরিয়ে চূড়ান্ত notes প্রকাশ করা।
5. `CHANGELOG.md`-তে `[Unreleased]` → `[1.0.0]` করা, তারিখ লেখা।

**Staged rollout (Phase 79-এর ধারাবাহিকতা):** Beta channel প্রথমে, তারপর
সবাই — একসাথে সব ব্যবহারকারীর কাছে নয়। কোনো critical bug পেলে rollout
থামিয়ে rollback করতে হবে (Velopack, Phase 74)।

---

## ২. Phase 83 — Website পরিকল্পনা (এখনো বানানো হয়নি)

**অবস্থা: পরিকল্পনা মাত্র — ওয়েবসাইট বানানো হয়নি, কোনো domain কেনা হয়নি।**

### ২.১ প্ল্যাটফর্ম — GitHub Pages (free)

- **Hosting:** GitHub Pages (free) — public repo-তে free।
- **ঠিকানা:** GitHub Pages-এর free ঠিকানা (যেমন `kalaboot.github.io` ধরনের)।
- **Domain কেনা হবে না** — `~$10–15/বছর` খরচ, বাজেট ০। নিজের domain শুধু
  তখনই, যখন ব্যবহারকারী পরে আলাদা করে অনুমোদন দেন।
- **নাম যাচাই:** প্রকাশের আগে (Phase 83-এর আগে) "KalaBoot" নাম/trademark free
  search (web search + USPTO/WIPO free search) দিয়ে আবার যাচাই করতে হবে
  (Phase 4, R5)। `*.kalaboot.org` DNS ফল আছে, "Kala" বাংলা টাইপিং অ্যাপ
  আছে, Kali Linux-এর সঙ্গে উচ্চারণে মিল — এগুলো যাচাইয়ের সময় মাথায় রাখতে হবে।

### ২.২ সাইটের কাঠামো (পরিকল্পনা)

| পাতা | কী থাকবে |
|---|---|
| Home | এক লাইনে KalaBoot কী, ৩-ক্লিক, কালো থিমের screenshot, Download বোতাম, "সম্পূর্ণ free, GPLv3 open source" |
| Download | Windows portable `.exe` (GitHub Releases link), system requirement, SmartScreen সতর্কতার ব্যাখ্যা, SHA-256 checksum |
| Guide | ব্যবহারের নির্দেশনা — বাংলা + ইংরেজি (Phase 84-এর docs-এর link) |
| FAQ | সবচেয়ে বেশি জিজ্ঞাসিত প্রশ্ন (নিচে §৩ দেখুন) |
| Safety | ভুল-ডিস্ক ব্লক, SHA-256 verify, "KalaBoot ডিস্কের সব ডেটা মুছে ফেলে" — বড় করে সতর্কতা |
| About / Credits | GPLv3, Rufus attribution (Pete Batard), KalaBoot Contributors, source code link |

### ২.৩ নিয়ম

- সাইট হবে হালকা, static — কোনো paid hosting, analytics, tracker নয়।
- Telemetry/analytics default OFF — সাইটেও কোনো tracking নয়, যদি না
  ব্যবহারকারী অনুমোদন দেন।
- সাইটের ভাষা: বাংলা + ইংরেজি (প্রথমে ইংরেজি, বাংলা ধাপে ধাপে)।

---

## ৩. Phase 84 — Docs পরিকল্পনা (এখনো প্রকাশ হয়নি)

**অবস্থা: পরিকল্পনা মাত্র — Guide/FAQ লেখা ও প্রকাশ এখনো বাকি।**

### ৩.১ ভাষা — বাংলা + ইংরেজি

- প্রথমে **বাংলা + ইংরেজি** — Rufus-এর ৩৮ ভাষা v1.0-তে নয়।
- বাংলাদেশের সাধারণ ব্যবহারকারী (বাংলা UI) ও বিশ্ববাজারের ব্যবহারকারী
  (ইংরেজি) — দুই দলের জন্যই।
- প্রতিটা পাতার বাংলা ও ইংরেজি version একসঙ্গে রাখতে হবে; এক ভাষায়
  হালনাগাদ হলে অন্য ভাষাও হালনাগাদ করতে হবে।

### ৩.২ Guide outline (পরিকল্পনা)

**ব্যবহারের নির্দেশনা (User Guide):**

1. শুরু করা — download, চালানো, admin অধিকার (UAC) কেন লাগে
2. USB বাছা — কোন disk নিরাপদ, system disk কেন তালিকায় নেই
3. ISO বাছা — Windows 11/10, Ubuntu, Debian, Linux Live
4. ৩-ক্লিক Auto Mode — SELECT → START → CLOSE
5. Advanced Mode — GPT/MBR, UEFI/BIOS, FAT32/NTFS, cluster size, volume label
6. Windows 11 bypass — ৬টি WUE option, সতর্কতা (unsupported install,
   POPCNT/SSE4.2 সীমা)
7. Progress ও Verify — %, MB/s, বাকি সময়, লেখার পর verify
8. শেষ হলে কী করবেন — USB খুলে target PC-তে boot করা (BIOS/UEFI boot menu)
9. Cancel করলে কী হবে — disk "incomplete" হিসেবে চিহ্নিত, আবার লিখতে হবে
10. Bad-block check — কখন চালাবেন, fake drive-এ কী দেখাবে

**টেকনিশিয়ান Guide (সংক্ষেপে):**

- CLI ব্যবহার (`kalaboot list / analyse / write --yes`)
- একদিনে অনেক USB বানানো, log সংরক্ষণ (Save Log)
- Error catalogue — KB-E01–KB-E20 অনুযায়ী বার্তা ও সমাধান

### ৩.৩ FAQ outline (পরিকল্পনা)

1. KalaBoot কি free? — হ্যাঁ, সম্পূর্ণ free, GPLv3 open source।
2. KalaBoot কি Rufus? — না, KalaBoot Rufus-এর Rust-এ port (GPLv3);
   নাম KalaBoot-ই, Rufus-এর নাম public artefact-এ ব্যবহার করা হয় না।
3. ভুল disk-এ লিখে ফেললে কী হবে? — System disk তালিকায় আসে না, লেখা আটকানো
   থাকে; তবুও লেখার আগে WARNING dialog-এ নাম/size/serial মিলিয়ে নিন।
4. Windows SmartScreen সতর্কতা দেখাচ্ছে কেন? — Paid signing certificate
   কেনা হয়নি (বাজেট ০); self-sign + GitHub attestations দিয়ে যাচাই করুন।
5. install.wim ৪ GB-র বেশি — FAT32-তে লেখা যাচ্ছে না কেন? — FAT32-র 4 GB
   সীমা; NTFS বাছুন (UEFI:NTFS split)।
6. Windows 11 পুরনো PC-তে install হচ্ছে না কেন? — TPM/Secure Boot bypass
   opt-in; CPU-র POPCNT/SSE4.2 শর্ত (24H2+) bypass করা যায় না।
7. Secure Boot-এ বুট হচ্ছে না কেন? — ISO-র নিজের signed bootloader ব্যবহার
   হয়; পুরনো ISO (2011 cert expire) সমস্যা করতে পারে।
8. macOS/Linux-এ KalaBoot চলবে? — v1.0 Windows মাত্র; macOS/Linux পরে
   (Phase 85–89)।
9. KalaBoot কি আমার তথ্য সংগ্রহ করে? — না, telemetry default OFF, opt-in
   মাত্র, কোনো ব্যক্তিগত তথ্য নয়।
10. ISO-র SHA-256 FAIL দেখাচ্ছে — কী করবো? — লেখা শুরু হবে না; ISO আবার
    download করুন, checksum মিলিয়ে নিন।

### ৩.৪ Docs কোথায় থাকবে (পরিকল্পনা)

- GitHub repo-তে `docs/` (এই repo-তেই) + GitHub Pages সাইটে (Phase 83)।
- কোনো paid docs hosting নয়।

---

## ৪. Phase 85–86 — macOS Design (পরিকল্পনা — shell বানানো হয়নি)

**অবস্থা: শুধু design — macOS shell এই task-এ বানানো হয়নি, কোনো কোড লেখা হয়নি।**

### ৪.১ Phase 85 — macOS AppKit shell (G85) — design

- **GUI framework:** AppKit — `objc2` crate দিয়ে Rust থেকে AppKit call।
  কোনো web UI, Tauri, Electron নয় — native GUI মাত্র (ব্যবহারকারীর সিদ্ধান্ত)।
- **Shared core:** একটাই shared Rust core (`kalaboot-core`) — Windows-এর
  সঙ্গে একই core, শুধু platform shell আলাদা। Disk/ISO/write/verify logic
  নতুন করে লেখা হবে না।
- **macOS-specific কাজ (পরিকল্পনা):**
  - Disk enumeration — macOS-এর DiskArbitration / IOKit পথ (Windows-এর
    SetupDi/IOCTL-এর বদলে) — spike দিয়ে যাচাই করতে হবে।
  - Disk লেখা — raw device (`/dev/rdiskN`) + unmount; system disk blocklist
    macOS-এও একইভাবে (root disk কখনো target নয়)।
  - Elevation — admin অধিকার (macOS-এর authorization prompt)।
  - UI — AppKit window, Rufus layout same-to-same, KalaBoot black theme +
    White Mode (macOS-এর system appearance অনুযায়ী default)।
  - FAT32/NTFS — macOS-এ NTFS লেখা সীমিত; NTFS কৌশল (Phase 31-এর মতো)
    macOS-এর জন্য আলাদা spike দিয়ে সিদ্ধান্ত নিতে হবে — এখানে কোনো সিদ্ধান্ত
    নেওয়া হয়নি।
- **বিতরণ:** GitHub Releases থেকে `.app` (নিচে §৪.২ দেখুন)।
- **টেস্ট:** GitHub Actions-এর macOS runner (public repo-তে free); local
  Mac কেনা হবে না।

### ৪.২ Phase 86 — macOS Signing (G86) — পরিকল্পনা, অনুমোদন বাকি

**⚠️ ব্যবহারকারীর অনুমোদন লাগবে (G86) — Apple Developer কেনা হবে কি না, তা
ব্যবহারকারী ঠিক করবেন। এই নথি কোনো সিদ্ধান্ত নেয়নি।**

- **Apple Developer ($99/বছর) কেনা হবে না** — বাজেট ০। Notarisation ছাড়া
  free পথ নেওয়া হবে।
- **Free পথ (পরিকল্পনা):** unsigned `.app` GitHub-এ দেওয়া হবে; ব্যবহারকারী
  **right-click → Open** করে চালাবেন (Gatekeeper সতর্কতা bypass করার
  macOS-এর নিজের পথ)। Download পাতায় এই ধাপটি পরিষ্কার করে লেখা থাকবে।
- **সীমা (আগে থেকে জানানো):** unsigned app-এ Gatekeeper সতর্কতা আসবে;
  কিছু ব্যবহারকারী ভয় পেতে পারেন। Notarisation শুধু তখনই, যখন ব্যবহারকারী
  পরে আলাদা করে অনুমোদন দেন — এখন নয়।
- **কোনো paid খরচ এই task-এ করা হয়নি।**

---

## ৫. Phase 87–88 — Linux Design (পরিকল্পনা — shell বানানো হয়নি)

**অবস্থা: শুধু design — Linux shell এই task-এ বানানো হয়নি, কোনো কোড লেখা হয়নি।**

### ৫.১ Phase 87 — Linux GTK4 shell (G87) — design

- **GUI framework:** GTK4 — `gtk4-rs` crate দিয়ে Rust থেকে GTK4।
  কোনো web UI, Tauri, Electron নয় — native GUI মাত্র।
- **Shared core:** একটাই shared Rust core (`kalaboot-core`) — Windows/macOS-এর
  সঙ্গে একই core, শুধু platform shell আলাদা।
- **Linux-specific কাজ (পরিকল্পনা):**
  - Disk enumeration — `udisks` / sysfs পথ (Windows-এর SetupDi-এর বদলে) —
    spike দিয়ে যাচাই করতে হবে।
  - Disk লেখা — raw device (`/dev/sdX`) + unmount; system disk blocklist
    Linux-এও একইভাবে (root disk কখনো target নয়)।
  - Elevation — `pkexec` / sudo prompt (distro অনুযায়ী)।
  - UI — GTK4 window, Rufus layout same-to-same, KalaBoot black theme +
    White Mode (GNOME/KDE system theme অনুযায়ী default)।
  - FAT32/NTFS — Linux-এ NTFS লেখা (ntfs-3g / kernel driver) — spike দিয়ে
    সিদ্ধান্ত নিতে হবে; এখানে কোনো সিদ্ধান্ত নেওয়া হয়নি।
- **টেস্ট:** GitHub Actions-এর Linux runner (public repo-তে free); local
  Linux VM free।

### ৫.২ Phase 88 — Linux Packaging (G88) — design

- **প্যাকেজ:** Flatpak ও AppImage (free) — প্রথমে এই দুটো।
- **.deb / .rpm পরে** — প্রথম release-এ নয়।
- **কোনো paid packaging নয়** — কোনো paid store, signing, hosting নয়।
- **বিতরণ:** GitHub Releases থেকে Flatpak/AppImage (free)।

---

## ৬. Phase 89 — Cross-platform QA পরিকল্পনা (এখনো হয়নি)

**অবস্থা: পরিকল্পনা মাত্র — তিন platform-এর QA এখনো হয়নি, কারণ macOS/Linux
shell-ই এখনো বানানো হয়নি।**

### ৬.১ কী যাচাই হবে

| এলাকা | Windows | macOS | Linux |
|---|---|---|---|
| Disk list + system-disk block | ✅ (Phase 40–43) | পরিকল্পনা | পরিকল্পনা |
| ISO analyse + SHA-256 | ✅ | পরিকল্পনা | পরিকল্পনা |
| DD write + verify-after-write | ✅ | পরিকল্পনা | পরিকল্পনা |
| GPT/MBR + FAT32/NTFS | ✅ | পরিকল্পনা | পরিকল্পনা |
| GUI layout (Rufus same-to-same) | ✅ | পরিকল্পনা | পরিকল্পনা |
| Black theme + White Mode, WCAG 2.2 | ✅ | পরিকল্পনা | পরিকল্পনা |
| VM-এ boot test (GPT/UEFI, MBR/BIOS) | ✅ (Phase 65) | পরিকল্পনা | পরিকল্পনা |
| Secure Boot (MOK ছাড়া) | ✅ | পরিকল্পনা | পরিকল্পনা |

### ৬.২ QA নিয়ম

- **একটাই shared core** — core-এর test তিন platform-এ একইভাবে চলবে;
  platform shell-এর test আলাদা।
- **VM-এ test, real disk নয়** — প্রথম real-disk write-এর মতোই, QA-তেও
  শুধু VM/test disk।
- **CI:** GitHub Actions-এ তিন platform-এর runner (Windows, macOS, Linux —
  public repo-তে free) — প্রতিটা commit-এ build + test।
- **Acceptance:** তিন platform-এই AC-01–AC-10 (PRD §১০) পাস করতে হবে;
  কোনো platform-এ critical bug থাকলে সেই platform-এর release আটকে যাবে,
  অন্য platform-এর release আটকাবে না।

---

## ৭. Phase 90–99 — Maintenance নীতি (চলমান — প্রথম পাসের পরিকল্পনা)

**অবস্থা: নীতি (policy) লেখা হয়েছে — চলমান কাজ এখনো শুরু হয়নি, কারণ v1.0-ই
এখনো প্রকাশ হয়নি। Phase 90–99 একবার করে শেষ হওয়ার কাজ নয়; প্রথম পাস
~২০ দিনে নীতি ও ব্যবস্থা বানানো হবে, তারপর প্রতি ৬ সপ্তাহে পুনরাবৃত্তি হবে।**

### ৭.১ Phase 90 — Rust Updates (G90)

- **প্রতি ৬ সপ্তাহে** Rust হালনাগাদ — Rust-এর release cycle অনুযায়ী।
- নতুন Rust version এলে: toolchain হালনাগাদ → `cargo test` + clippy →
  কোনো breaking change থাকলে fix → release notes-এ লেখা।
- MSRV (Minimum Supported Rust Version) ঠিক করে রাখতে হবে; MSRV বদলালে
  Changelog-এ লিখতে হবে।

### ৭.২ Phase 91 — Dependency Updates (G91)

- নির্ভরতা (dependency) হালনাগাদ + নিরাপত্তা যাচাই — Dependabot (GitHub-এ
  free) + `cargo-audit` / `cargo-deny`।
- নিরাপত্তা দুর্বলতা (vulnerability) পেলে: critical আগে, তারপর বাকি।
- SBOM (CycloneDX/SPDX) প্রতিটা release-এ হালনাগাদ করতে হবে (Phase 73)।
- Pinned dependency — হঠাৎ করে major version বদলানো যাবে না; বদলালে
  Changelog-এ লিখতে হবে।

### ৭.৩ Phase 92 — Monitoring (G92)

- নজরদারি — crash/bug report, **opt-in মাত্র**।
- Default OFF — ব্যবহারকারীর সম্মতি ছাড়া কোনো crash report, telemetry,
  বা ব্যক্তিগত তথ্য পাঠানো হবে না।
- Report-এ থাকবে: KalaBoot version, OS version, error-এর ধরন — কোনো disk-এর
  তথ্য, ISO-র নাম, বা ব্যক্তিগত তথ্য নয়।
- Free পথ: GitHub issue-ভিত্তিক feedback; paid monitoring service নয়।

### ৭.৪ Phase 93 — Incident Runbook (G93)

বড় সমস্যা হলে কী করবে, কাকে জানাবে — আগেই লেখা পরিকল্পনা।

**সাধারণ নিয়ম:**

1. **থামো:** ক্ষতি বাড়তে পারে এমন rollout/কাজ থামাও।
2. **যাচাই করো:** সমস্যাটা আসল কি না, কতজন আক্রান্ত, কোন version-এ।
3. **জানাও:** GitHub issue + release notes-এ লেখো; ব্যবহারকারীকে জানাও।
4. **ঠিক করো:** fix বানাও, test করো, patch release দাও।
5. **শেখো:** পরে কী বদলাতে হবে, তা runbook-এ লেখো।

**ভুল-ডিস্ক incident (সবচেয়ে গুরুত্বপূর্ণ — CRITICAL):**

- **সংজ্ঞা:** KalaBoot ভুল disk-এ লিখেছে, বা system disk-এর ডেটা মুছে গেছে —
  এমন কোনো report।
- **তাৎক্ষণিক পদক্ষেপ:**
  1. সেই version-এর download/rollout **অবিলম্বে থামাও** (GitHub Release-এ
     "pre-release" বা সরিয়ে নেওয়া)।
  2. Report-টি যাচাই করো — আসলেই KalaBoot-এর দোষ কি না, কোন disk, কোন
     version, কোন ধাপে blocklist কাজ করেনি।
  3. ব্যবহারকারীকে জানাও — কী হয়েছে, কী করতে হবে (ডেটা recovery-র চেষ্টা,
     backup থেকে ফেরানো)।
  4. Root cause খুঁজে fix করো — blocklist, `is_safe_target`, WARNING dialog,
     double-confirm — যেখানে ফাঁক, সেখানে fix।
  5. Fix-এর test: VM-এ system-disk test আবার চালাও; regression test যোগ করো।
  6. Patch release দাও (যেমন v1.0.1) + release notes-এ incident-টি লেখো।
  7. Runbook হালনাগাদ করো — এই incident থেকে কী শেখা গেল।
- **কখনো যা করা যাবে না:** incident লুকানো, বা "ব্যবহারকারীর দোষ" বলে
  দায় এড়ানো। ভুল ডিস্কে লেখার ঘটনা শূন্য রাখাই KalaBoot-এর মূল প্রতিশ্রুতি।

**অন্য incident:**

| Incident | পদক্ষেপ |
|---|---|
| ভুল ISO verify (SHA-256 ভুল PASS) | Rollout থামাও, hash logic যাচাই, patch release |
| লেখার পর verify FAIL (ব্যাপক) | কোন disk/ISO-তে, তা যাচাই; write logic দেখো |
| SmartScreen / Gatekeeper-এ block | ব্যবহারকারীকে জানাও, signing পথ আবার দেখো |
| GitHub Releases / Pages down | অপেক্ষা করো, বিকল্প link দিও না (কোনো paid mirror নয়) |

### ৭.৫ Phase 94 — User Support (G94)

- **সাহায্যের পথ:** FAQ (Phase 84) → GitHub Issues → GitHub Discussions।
- **Issue template:** bug report (version, OS, disk, ISO, log) ও feature
  request — আলাদা template।
- **নিয়ম:** প্রতিটা issue-তে সাড়া দেওয়া হবে; critical bug আগে, বাকি পরে।
- **কোনো paid support নয়** — community support, free।
- **বাংলা support:** বাংলা issue-তেও বাংলায় উত্তর দেওয়া হবে।

### ৭.৬ Phase 95 — Community (G95)

- **GitHub Discussions (free)** — মূল সম্প্রদায়ের জায়গা: প্রশ্ন, পরামর্শ,
  showcase।
- **নিয়ম:** সম্মানজনক আচরণ; spam/self-promotion নয়; বাংলা ও ইংরেজি দুটোতেই
  স্বাগত।
- **কোনো paid community platform নয়** — Discord/Slack-এর paid tier নয়;
  যদি কখনো দরকার হয়, free tier-এ, ব্যবহারকারীর অনুমোদনে।
- **অবদান (contribution):** GPLv3-এর অধীনে pull request স্বাগত; contributor
  guide repo-তে থাকবে।

### ৭.৭ Phase 96 — Analytics (G96)

- **Opt-in বিশ্লেষণ — default OFF।** কোনো ব্যক্তিগত তথ্য নয়।
- কী মাপা হবে (শুধু opt-in করলে): কোন feature বেশি ব্যবহৃত হয় (Auto বনাম
  Advanced, FAT32 বনাম NTFS), কোন error বেশি আসে — যাতে পরের version-এ
  সিদ্ধান্ত নেওয়া যায়।
- কী মাপা হবে **না**: disk-এর নাম/serial, ISO-র নাম, ব্যবহারকারীর পরিচয়,
  অবস্থান — কখনো নয়।
- Free পথ: নিজের GitHub issue-ভিত্তিক feedback; paid analytics service নয়।

### ৭.৮ Phase 97 — Version Support Policy (G97)

- **সমর্থন:** সর্বশেষ major version + তার আগের একটি major version
  (যেমন v1.x চলাকালীন v1.0-র security fix)।
- **Security fix:** সমর্থিত version-গুলোতে critical security fix দেওয়া হবে।
- **পুরনো version:** সমর্থন শেষ হলে Changelog ও release notes-এ লেখা হবে।
- **Windows version:** KalaBoot যে Windows version-এ চলে, তা প্রতিটা release
  notes-এ লেখা থাকবে; minimum Windows version বদলালে আগে জানানো হবে।

### ৭.৯ Phase 98 — Deprecation Notice (G98)

- **১২ মাস আগে জানানো:** কোনো feature তুলে নেওয়ার আগে, বা কোনো platform /
  Windows version-এর সমর্থন বন্ধ করার আগে, **কমপক্ষে ১২ মাস আগে** জানাতে হবে।
- জানানোর পথ: release notes + Changelog + GitHub Discussions + website।
- **ব্যতিক্রম:** security-র কারণে জরুরি ভিত্তিতে কিছু বন্ধ করতে হলে, যত
  তাড়াতাড়ি সম্ভব জানাতে হবে — কিন্তু ১২ মাসের নিয়মই সাধারণ নিয়ম।

### ৭.১০ Phase 99 — Sunsetting (G99)

- **সম্মানজনক সমাপ্তি — কখনো দরকার হলে, হঠাৎ বন্ধ নয়।**
- KalaBoot যদি কখনো বন্ধ করতে হয় (যেমন: রক্ষণাবেক্ষণকারী নেই, বা Rufus-এর
  মতো ভালো বিকল্প সবাই ব্যবহার করে), তাহলে:
  1. **১২ মাস আগে** ঘোষণা (Phase 98-এর নিয়ম)।
  2. শেষ release-এ migration নির্দেশনা — বিকল্প টুলে কীভাবে যাবেন।
  3. Source code GPLv3-এর অধীনে GitHub-এ থাকবে — কেউ চাইলে fork করে
     চালিয়ে নিতে পারবে।
  4. Website/docs archive করে রাখা হবে, হঠাৎ মুছে ফেলা হবে না।
- **এখন sunsetting-এর কোনো পরিকল্পনা নেই** — এই নীতিটি শুধু আগাম লেখা।

---

## ৮. বাজেট — Phase 80–99-এর খরচ: ০ টাকা

| খরচের জায়গা | Paid দাম | KalaBoot-এর free বিকল্প | খরচ |
|---|---|---|---|
| GitHub Releases / Pages / Actions | — | Public repo-তে free | ০ |
| Domain | ~$10–15/বছর | কেনা হবে না — GitHub Pages ঠিকানা | ০ |
| Apple Developer (notarisation) | $99/বছর | কেনা হবে না — unsigned .app, right-click → Open | ০ |
| Windows signing cert | ~$200–500/বছর | কেনা হবে না — self-sign + GitHub attestations | ০ |
| Linux packaging | — | Flatpak/AppImage (free) | ০ |
| Monitoring / analytics | Paid tier আছে | Opt-in, GitHub issue-ভিত্তিক; default OFF | ০ |
| Community | — | GitHub Discussions (free) | ০ |
| Docs hosting | — | GitHub Pages (free) | ০ |

**মোট: ০ টাকা।** কোনো ধাপে free বিকল্প না থাকলে সেই ধাপ থামিয়ে
ব্যবহারকারীকে জানাতে হবে — নিজে থেকে টাকা খরচ করা যাবে না।

---

## ৯. যা এই নথিতে করা হয়নি (স্পষ্ট করে)

- [ ] v1.0 প্রকাশ করা হয়নি (G82 অনুমোদন বাকি) — কিছুই publish করা হয়নি।
- [ ] ওয়েবসাইট বানানো হয়নি (Phase 83 পরিকল্পনা মাত্র)।
- [ ] Guide/FAQ প্রকাশ হয়নি (Phase 84 পরিকল্পনা মাত্র)।
- [ ] macOS AppKit shell বানানো হয়নি (Phase 85 design মাত্র)।
- [ ] macOS signing সিদ্ধান্ত হয়নি (G86 অনুমোদন বাকি) — Apple Developer
      কেনা হয়নি।
- [ ] Linux GTK4 shell বানানো হয়নি (Phase 87 design মাত্র)।
- [ ] Linux packaging করা হয়নি (Phase 88 design মাত্র)।
- [ ] Cross-platform QA হয়নি (Phase 89 — shell না থাকায় সম্ভব নয়)।
- [ ] Maintenance-এর চলমান কাজ শুরু হয়নি (Phase 90–99 — v1.0 প্রকাশের পর)।
- [ ] কোনো Cargo.toml বদলানো হয়নি, কোনো কোড লেখা হয়নি — এই task শুধু docs।

---

## ১০. তথ্যসূত্র

- PRD: `docs/phase-10-prd-draft.md` (§৭ scope, §৮ non-goals, §১০ acceptance)
- Planning ও বাজেট: `docs/phase-4-planning-and-budget.md` (§২ Phase 80–99 plan,
  §৪ বাজেট ০, §৬ risk register R1–R12)
- Market: `docs/phase-6-market-research.md` (§৩ segment, §৪ চাহিদা, §৫ বাংলাদেশ)
- Changelog: `CHANGELOG.md` (repo root)
- Release notes draft: `docs/release-notes-v1.0.0-draft.md`
- UI: `docs/ui/design-tokens.md`, `docs/ui/kalaboot-final-ui-approved.webp`
