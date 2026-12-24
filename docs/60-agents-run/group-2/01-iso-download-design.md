# Agent 1 — ISO Download Design (FIDO-সমতুল্য)

> Group 2 · 2026-12-24 · KalaBoot · বাজেট ০ · real-disk write নেই

## ১. বর্তমান অবস্থা যাচাই (core-এর net মডিউল)

`crates/kalaboot-core/src/net.rs` ইতিমধ্যে Rufus `net.c`-এর 1:1 behaviour port:

- কভার করা ফাংশন: `CheckForUpdates` / `CheckForUpdatesThread`,
  `DownloadToFileOrBufferEx`, `DownloadSignedFile`, `DownloadISO` /
  `DownloadISOThread`, `IsDownloadable`, `UseLocalDbx`,
  `CheckForDBXUpdates`, `GetInternetSession`, `GetShortName`
  (+ `parse_update`, Rufus `parser.c` থেকে)।
- গুরুত্বপূর্ণ সীমা: এই মডিউল **কোনো network I/O করে না** — এটি শুধু
  request spec (URL, user-agent, header) বানায়, version ফাইল parse করে,
  এবং update/DBX ডাউনলোড দরকার কি না সিদ্ধান্ত নেয়। আসল HTTP transfer
  caller-এর দায়িত্ব (Windows-এ WinINet)।
- কনস্ট্যান্ট: `RUFUS_URL = https://rufus.ie`,
  `DOWNLOAD_URL = https://rufus.ie/downloads`,
  `FILES_URL = https://rufus.ie/files`,
  symbol server `https://msdl.microsoft.com/download/symbols`,
  GitHub raw accept header `application/vnd.github.v3.raw`।
- Update channel: Release / Beta / Test (`_beta`, `_test` suffix)।

**ফাঁক:** ISO ডাউনলোডের UI ফ্লো (ডায়ালগ, প্রগ্রেস, cancel) এবং
FIDO-সমতুল্য Microsoft ISO লজিক এখনো core-এ নেই — শুধু transport-এর
ভিত্তি আছে। এই ডিজাইন সেই ফাঁক পূরণের পরিকল্পনা।

## ২. লক্ষ্য

Rufus-এর "Download" বোতাম (FIDO স্ক্রিপ্ট) যেমন Windows 10/11 ISO
সরাসরি Microsoft থেকে ডাউনলোড করে, KalaBoot-এ একই অভিজ্ঞতা — কিন্তু
KalaBoot-এর নিজস্ব কোডে, কোনো paid সার্ভিস ছাড়া, GPLv3-সম্মতভাবে।

## ৩. Free source-সমূহ

| উৎস | কী পাওয়া যায় | যাচাই |
|---|---|---|
| Microsoft (FIDO পদ্ধতি) | Windows 10 / 11 ISO (x64/arm64) | Microsoft-এর নিজস্ব SHA-256 / ESD hash |
| Ubuntu / Debian / Fedora / Arch (official mirror) | Linux ISO | SHA-256 checksum + GPG signature (যেখানে থাকে) |
| GitHub Releases (KalaBoot নিজস্ব) | DBX / update ফাইল | `DownloadSignedFile` — signature verify |
| rufus.ie/files (Rufus-এর ফাইল) | UEFI:NTFS, Syslinux ইত্যাদি | Rufus-এর মতোই, signature সহ |

**নিয়ম:** কোনো third-party ISO mirror থেকে ডাউনলোড নয় — শুধু
official উৎস। কোনো ISO-ই checksum যাচাই ছাড়া "verified" দেখাবে না।

## ৪. FIDO-সমতুল্য পদ্ধতির ডিজাইন

Rufus FIDO (PowerShell স্ক্রিপ্ট) যা করে, KalaBoot Rust-এ তা করবে:

1. **Session:** Microsoft software-download পেজে session তৈরি
   (cookie + `sessionId`), user-agent: আধুনিক Edge/Chrome UA।
2. **Product list:** `getsku` / `getdl` ধাপে product → SKU → language →
   download link ধাপে ধাপে নেওয়া (প্রতিটা ধাপে server-এর দেওয়া
   `sessionId`/`skuId` ফেরত পাঠানো)।
3. **Link:** ফেরত আসা link-এর expiry (সাধারণত 24h) UI-তে দেখানো;
   link expire হলে আবার session শুরু।
4. **Fallback:** Microsoft পদ্ধতি ব্যর্থ হলে ব্যবহারকারীকে সরাসরি
   microsoft.com-এর ডাউনলোড পেজে যাওয়ার নির্দেশ + local ISO বেছে
   নেওয়ার অপশন — নীরবে অন্য mirror-এ যাওয়া যাবে না।

**GPL নোট:** FIDO স্ক্রিপ্টের লজিক/ধাপগুলো public behaviour; KalaBoot
নিজে Rust-এ নতুন করে লিখবে, স্ক্রিপ্ট কপি করবে না।

## ৫. Download engine (core-এ যোগ করার পরিকল্পনা)

- `net.rs`-এ নতুন টাইপ: `IsoDownloadRequest { product, edition,
  language, arch }`, `IsoDownloadProgress { received, total, speed }`।
- Transport: Windows-এ WinINet (ইতিমধ্যে core-এর পরিকল্পনা অনুযায়ী);
  Linux/macOS পরে `curl`-সমতুল্য free লাইব্রেরি (কোনো paid নয়)।
- Resume: HTTP `Range` header — আংশিক ফাইল থাকলে সেখান থেকে চালু।
- Integrity: ডাউনলোড শেষে SHA-256 যাচাই (প্রকাশিত checksum-এর সাথে);
  mismatch হলে ফাইল মুছে আবার ডাউনলোডের প্রস্তাব।
- Cancel: যেকোনো সময় cancel → আংশিক ফাইল রাখা (resume-এর জন্য) বা
  মুছে ফেলা — ব্যবহারকারীর পছন্দ।
- Progress: MB/s + ETA + % — Figma UI-র প্রগ্রেস বারেই দেখাবে।

## ৬. নিরাপত্তা

- শুধু HTTPS; HTTP URL প্রত্যাখ্যান।
- `DownloadSignedFile` পথে signature যাচাই ছাড়া executable চালানো নয়।
- ডাউনলোড করা ISO-তে কোনো modification নয় — যেমন এসেছে তেমনই লেখা হবে।

## ৭. বাকি কাজ

- [ ] `net.rs`-এ `IsoDownloadRequest`/`Progress` টাইপ + unit test
- [ ] Windows WinINet transport + cancel/resume
- [ ] Download ডায়ালগ (Figma UI-তে যুক্ত করা)
- [ ] Microsoft session ধাপের integration test (mock server দিয়ে,
      real Microsoft-এ hit নয়)
