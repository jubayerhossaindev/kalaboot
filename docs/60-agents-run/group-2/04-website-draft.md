# Agent 4 — Website Structure / Content Draft (GitHub Pages, free)

> Group 2 · 2026-12-24 · KalaBoot · বাজেট ০

## ১. হোস্টিং সিদ্ধান্ত

**GitHub Pages** (free, custom domain পরে যোগ করা যাবে, বাজেট ০)।
Static site — কোনো server, কোনো database, কোনো tracking নয়।
Build: হাতে লেখা HTML/CSS অথবা Jekyll (GitHub Pages-এর built-in) —
সিদ্ধান্ত: প্রথমে সাধারণ static HTML, কারণ ডিজাইন Figma UI-র মতো
কালো থিমে, সহজ রাখতে হবে।

## ২. Site map

```
kalaboot.org (GitHub Pages)
├── /                  — Home: hero, 3-click, download button, screenshot
├── /download/         — Download: portable exe, installer, checksum, পুরোনো version
├── /faq/              — FAQ (Agent 5 — বাংলা + ইংরেজি)
├── /docs/             — ব্যবহারের নির্দেশিকা (step-by-step, screenshot সহ)
├── /changelog/        — Release notes (CHANGELOG.md থেকে)
├── /contribute/       — Contribute নির্দেশিকা + Code of Conduct
├── /privacy/          — Privacy: কোনো tracking নেই, কোনো data সংগ্রহ নেই
└── /source/           — GitHub repo-তে redirect
```

## ৩. Home page content draft (EN)

- **Hero:** "Create a bootable USB in 3 clicks." + crow logo + Download
  বোতাম (Windows) + "Free & open source (GPLv3)".
- **3 steps:** ① Plug in USB ② Pick ISO ③ Press START.
- **Why KalaBoot:** ছোট, দ্রুত, native; UEFI/BIOS auto; Windows 11 ready;
  কোনো বিজ্ঞাপন নেই।
- **Screenshot:** Figma-অনুমোদিত UI (black theme)।
- **Compare:** Rufus / Ventoy / balenaEtcher-এর সাথে তুলনা — সৎভাবে,
  প্রতিযোগীদের সমস্যা না লুকিয়ে, KalaBoot-এর সুবিধা তুলে ধরে।
- **Footer:** GPLv3, GitHub, FAQ, Privacy।

Home page-এর বাংলা version-ও থাকবে (`/bn/`), কারণ ব্যবহারকারী বাংলা
ভাষী — ভাষা switcher header-এ।

## ৪. Download page নোট

- প্রতিটি release-এর পাশে SHA-256 checksum + "কীভাবে যাচাই করবেন" নির্দেশ।
- SmartScreen warning সম্পর্কে ব্যাখ্যা (signing নেই বলে) — FAQ-তে link।
- পুরোনো version-এর archive + "শুধু latest ব্যবহার করুন" সতর্কতা।

## ৫. ডিজাইন নিয়ম

- KalaBoot black theme (Figma UI-র মতো) + White Mode toggle; WCAG 2.2
  contrast (normal text 4.5:1, large 3:1)।
- কোনো third-party tracker/cookie নেই; কোনো font CDN নয় (self-host)।
- Mobile responsive; পেজ 1 MB-এর নিচে রাখার চেষ্টা।

## ৬. বাকি কাজ

- [ ] `docs/website/`-এ static HTML লেখা (এই draft থেকে)
- [ ] GitHub Pages enable + `CNAME` (domain পরে, বাজেট ০-তে domain কেনা নয়)
- [ ] Screenshot তোলা (আসল UI থেকে, mock নয়)
- [ ] বাংলা অনুবাদ (`/bn/`)
