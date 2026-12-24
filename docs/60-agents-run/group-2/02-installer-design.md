# Agent 2 — Installer / Setup Design

> Group 2 · 2026-12-24 · KalaBoot · বাজেট ০ · signing/publish নেই

## ১. নীতি

Rufus-এর মতো **portable EXE-ই প্রধান** বিতরণ পদ্ধতি। Installer একটি
অতিরিক্ত সুবিধা, বাধ্যতা নয়। কোনো paid installer, কোনো bundleware,
কোনো adware নয়।

## ২. বিতরণের দুই রূপ

| রূপ | ফাইল | বৈশিষ্ট্য |
|---|---|---|
| Portable (প্রধান) | `kalaboot-1.0.0.exe` (একটাই ফাইল) | ডাবল-ক্লিকেই চলে; install নেই; registry লেখে না; USB-তে নিয়ে যাওয়া যায়; admin শুধু ডিস্ক লেখার সময় দরকার |
| Installer (ঐচ্ছিক) | `kalaboot-1.0.0-setup.exe` | Start Menu shortcut, uninstall entry, file association নেই (ইচ্ছাকৃত — ISO associate করা ঝুঁকিপূর্ণ), ডেস্কটপ shortcut ঐচ্ছিক |

## ৩. Installer টুল — NSIS (free, open source)

- **NSIS 3.x** (Nullsoft Scriptable Install System, zlib/libpng লাইসেন্স —
  free, GPLv3-এর সাথে সামঞ্জস্যপূর্ণ)।
- কেন NSIS: Rufus-ও NSIS-ভিত্তিক installer ব্যবহার করে; ছোট output
  (~1 MB overhead), স্ক্রিপ্ট version control-এ রাখা যায়, CLI-তে build হয়।
- বিকল্প বিবেচনা করা হয়েছে: WiX (MSIX/MSI — ভারী, শেখার খরচ বেশি),
  Inno Setup (free কিন্তু Pascal স্ক্রিপ্ট, NSIS-এর চেয়ে কম পরিচিত)।
  সিদ্ধান্ত: NSIS।
- Installer স্ক্রিপ্ট: `scripts/installer/kalaboot.nsi` (এখনো লেখা হয়নি —
  v1.0-র আগে লিখতে হবে)।

## ৪. Installer-এর আচরণ

1. ভাষা বাছাই (Rufus-এর locale তালিকা অনুযায়ী)।
2. Install পথ: `%ProgramFiles%\KalaBoot` (ডিফল্ট), বদলানো যায়।
3. Component: শুধু `kalaboot.exe` + `LICENSE.txt` + `README` — কোনো
   অতিরিক্ত component নেই।
4. Shortcut: Start Menu (ডিফল্ট on), Desktop (ডিফল্ট off)।
5. Uninstall: `Uninstall KalaBoot` — ফাইল + shortcut + registry entry
   মুছে দেয়; ব্যবহারকারীর ISO/ডাউনলোড ফাইল ছোঁয় না।
6. Portable mode শনাক্তকরণ: exe-র পাশে `kalaboot.ini` থাকলে portable
   হিসেবে চলে (Rufus-এর মতোই)।

## ৫. Update

- In-app update check: `net.rs`-এর `CheckForUpdates` (release/beta/test
  channel) — নতুন version থাকলে ডাউনলোডের প্রস্তাব, silent update নয়।
- Installer দিয়ে update: পুরোনো version uninstall না করেই overwrite
  (NSIS-এ `SetOverwrite on`)।

## ৬. Signing — এখন নয়

- Code signing-এর জন্য certificate লাগে (paid) — বাজেট ০, তাই v1.0-তে
  signing নেই। ব্যবহারকারীকে SmartScreen warning সম্পর্কে FAQ-তে
  জানানো হবে (Agent 5 দেখুন)।
- ভবিষ্যতে: free certificate পাওয়া গেলে (যেমন SignPath Foundation-এর
  free open-source signing) তখন যোগ করা যাবে — সিদ্ধান্ত ব্যবহারকারীর
  অনুমোদন সাপেক্ষে।

## ৭. বাকি কাজ

- [ ] `scripts/installer/kalaboot.nsi` লেখা
- [ ] CI-তে NSIS build ধাপ (GitHub Actions free runner)
- [ ] Installer-এর VM test (install → run → uninstall)
- [ ] SHA-256 checksum প্রকাশের ধাপ (release notes-এ)
