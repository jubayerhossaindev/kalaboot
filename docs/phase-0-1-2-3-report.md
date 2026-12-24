# KalaBoot — Phase 0, 1, 2, 3 সম্পূর্ণ প্রতিবেদন

**তারিখ:** 2026-12-23 (সম্পন্ন), প্রতিবেদন তৈরি: 2026-12-24
**প্রোডাক্ট:** KalaBoot — clean-room, Rust-only, Rufus-এর মতো bootable USB টুল
**অবস্থা:** Phase 0, 1, 2, 3 — সব শেষ। এখন Phase 4 (Planning and Budget) চলছে।

---

## Phase 0 — Idea and Discovery

**সিদ্ধান্ত: GO**

**সমস্যা যা সমাধান করবে KalaBoot:**
- ভুল partition scheme / boot mode বেছে নেওয়া (GPT বনাম MBR, UEFI বনাম BIOS)
- অসৎ / ধীর USB স্টিক — লেখার সময় ধরা পড়ে না
- যাচাই না করা ISO — ভুল বা দূষিত ISO দিয়ে USB বানানো

**প্রতিযোগী (প্রাথমিক):** Rufus, Ventoy, balenaEtcher।

**মূল ধারণা:**
- ৩-ক্লিক: ISO বাছো → USB বাছো → START
- Auto GPT/MBR ও UEFI/BIOS
- ছোট, হালকা, native — ভারী Electron অ্যাপ নয়
- শুধু Rust, native GUI — web UI / Tauri নয়

---

## Phase 1 — User Research

**৩টি persona:**

### ১. Rahim — ২৫ বছর, ঢাকা, সাধারণ ব্যবহারকারী
- চায়: ৩-ক্লিকে Windows bootable USB
- ভয়: ভুল ডিস্ক বেছে ফেললে সব ডেটা মুছে যাবে
- দরকার: পরিষ্কার সতর্কতা, ভুল-ডিস্ক ব্লক

### ২. Suman — টেকনিশিয়ান
- দিনে ৫–১০টি মেশিনে কাজ করেন
- চায়: দ্রুত, verified write — লেখার আগে ও পরে SHA-256 যাচাই
- দরকার: progress-এ MB/s, বাকি সময়, bad-block check

### ৩. Tanvir — PC builder
- Windows + Linux দুটোই বানান
- চায়: UEFI + Legacy দুটোই, TPM bypass (যেখানে বৈধ), FAT32-এর 4GB install.wim সমস্যার সমাধান
- দরকার: GPT/UEFI ও MBR/BIOS দুটোই, NTFS সাপোর্ট

**গবেষণার সিদ্ধান্ত:** সহজতা (Rahim) + গতি ও যাচাই (Suman) + নমনীয়তা (Tanvir) — তিনটাই v1.0-এ থাকতে হবে।

---

## Phase 2 — Competitor Research

| প্রতিযোগী | ভালো দিক | সমস্যা | KalaBoot-এ যা থাকবে না |
|---|---|---|---|
| Rufus | খুব দ্রুত, নির্ভরযোগ্য | Windows-only, জটিল UI | Windows-only ও জটিলতা নয় — সহজ, ৩-ক্লিক, macOS/Linux পরে |
| Ventoy | এক USB-তে অনেক ISO | Secure Boot MOK ঝামেলা | MOK ঝামেলা নয় |
| balenaEtcher | সহজ UI | খুব ভারী — ৯৮৬ MB install, ৩৮০–৮১৫ MB memory | ভারী নয় — ছোট, হালকা, native |
| UNetbootin / YUMI | পুরনো, পরিচিত | পুরনো UI | পুরনো UI নয় — আধুনিক, পরিষ্কার, কালো-থিম native UI |

**KalaBoot-এর পার্থক্য:** Rufus-এর গতি + Etcher-এর সহজতা + Ventoy-এর ঝামেলা ছাড়া — সব একসাথে, ছোট native অ্যাপে।

---

## Phase 3 — PRD (Product Requirements Document)

### করবে (v1.0)
- ISO থেকে bootable USB বানানো
- DD write
- FAT32 ফরম্যাট
- GPT/UEFI ও MBR/BIOS — auto
- Disk detection: removable, serial, size — ভুল ডিস্ক ব্লক
- লেখার আগে ও পরে SHA-256 verify
- Windows 11 TPM / Secure Boot bypass — যেখানে বৈধ
- Progress / Cancel / bad-block check
- লেখার পর READY + verify

### করবে না (v1.0)
- ISO download করা (পরে, আলাদা ধাপে)
- Windows install করা
- Multi-boot — v1.0-এ এক ISO, এক USB
- macOS / Linux — v1.0 Windows মাত্র, পরে আসবে

### UI (PRD-এর অংশ)
- Rufus-এর মতো same to same layout ও flow — drive selection, ISO boot selection, partition scheme, target system, file system, volume label, format options, Start, progress, log
- কিন্তু clean-room: Rufus-এর source code, icon বা asset কপি নয় — নতুন করে native Rust GUI-তে, KalaBoot কালো থিমে
- UI design ব্যবহারকারী approve করেছেন (2026-12-24): কালো থিম, সাদা কাক লোগো, লম্বা window, সবুজ START বোতাম
- White Mode-ও থাকবে, WCAG 2.2 অনুযায়ী (normal text 4.5:1, large text 3:1)
- Theme default system-based; সবুজ #0B6E2F + সাদা লেখা (6.4:1, WCAG AA pass)

### গেট নিয়ম
- Phase 1, 2, 3 গেট approval ছাড়াই চলে; ব্যবহারকারী গেট approve করেন ১, ২, ৩ বলে (১ = G1, ২ = G2, ৩ = G3)
- GUI code-এর আগে শুধু UI approval দরকার — সেটা পাওয়া গেছে

---

## পরের ধাপ

**Phase 4 — Planning and Budget** চলছে। শেষ হলে পূর্ণ বিবরণসহ জানানো হবে।
