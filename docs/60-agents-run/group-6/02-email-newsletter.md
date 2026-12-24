# Agent 2 — Email ও Newsletter পদ্ধতি (draft, ফ্রি বিকল্প)

তারিখ: 2026-12-24 | Group 6 | বাজেট: ০ — কোনো paid ESP (Mailchimp paid plan, SendGrid paid ইত্যাদি) নয়।

## ১. নীতি

- KalaBoot একটি ডেস্কটপ টুল; এর **নিউজলেটার বাধ্যতামূলক নয়** — v1.0-এর জন্য release notes + GitHub Releases-ই যথেষ্ট।
- ইমেইল ঠিকানা সংগ্রহ করলে GDPR/privacy দায় আসে — তাই **opt-in ছাড়া কোনো ঠিকানা সংগ্রহ নয়**, unsubscribe সবসময় এক ক্লিকে।
- কোনো tracking pixel / third-party tracker নয়।

## ২. ফ্রি বিকল্প (ক্রম অনুযায়ী)

| পদ্ধতি | খরচ | কখন |
|---|---|---|
| **GitHub Releases + Watch** — রিলিজ নোটই "নিউজলেটার" | ০ | এখনই, v1.0 থেকে |
| **GitHub Discussions (Announcements category)** | ০ | v1.0-এর সঙ্গে |
| **RSS/Atom feed** — GitHub Releases-এর ফিড (`github.com/kalaboot/kalaboot/releases.atom`) | ০ | সাইটের সঙ্গে |
| **Buttondown / Substack ফ্রি টিয়ার** — শুধু যদি সত্যিকারের মেইলিং লিস্ট লাগে | ০ (সীমা পর্যন্ত) | চাহিদা দেখা গেলে, পরে |
| **নিজের ডোমেইনের ইমেইল** (যেমন `contact@kalaboot.com`) | ডোমেইন কেনা লাগে | ডোমেইন সিদ্ধান্তের পর (Agent 1) |

**সুপারিশ:** v1.0 পর্যন্ত শুধু GitHub Releases + Discussions। মেইলিং লিস্ট পরে, চাহিদা প্রমাণিত হলে।

## ৩. Draft: প্রথম রিলিজ ঘোষণা (বাংলা + English)

> **বিষয়:** KalaBoot 1.0 — Rufus-এর মতো bootable USB টুল, এখন Rust-এ
>
> KalaBoot 1.0 প্রকাশিত হয়েছে — GPLv3 ওপেন সোর্স, সম্পূর্ণ Rust-এ লেখা।
> যা আছে: ISO/DD মোড, GPT/MBR, UEFI/BIOS, FAT32/NTFS, SHA-256 verify, Windows 11 (WUE) সমর্থন।
> ডাউনলোড: GitHub Releases। বাগ রিপোর্ট: GitHub Issues — লগ ফাইল সংযুক্ত করুন (Agent 7-এর diagnostics দেখুন)।
> KalaBoot 1.0 is out — GPLv3 open source, written entirely in Rust. Download from GitHub Releases.

## ৪. Draft: সাপোর্ট ইমেইল টেমপ্লেট (ব্যবহারকারী পাঠালে)

> Subject: KalaBoot — [সমস্যার সংক্ষেপ]
> KalaBoot সংস্করণ: __ | Windows সংস্করণ: __ | USB মডেল/সাইজ: __
> কী করছিলেন, কী হলো, কী হওয়ার কথা ছিল:
> সংযুক্তি: Save Log-এর `.log` ফাইল (কোনো পাসওয়ার্ড/ব্যক্তিগত তথ্য পাঠাবেন না)।

## ৫. বাকি

- [ ] GitHub Discussions-এ Announcements category খোলা (রেপো তৈরি/প্রকাশের পর)।
- [ ] মেইলিং লিস্টের সিদ্ধান্ত — ব্যবহারকারীর অনুমোদন সাপেক্ষে, চাহিদা দেখা গেলে।
- [ ] কোনো ঠিকানা সংগ্রহের আগে privacy নোট লেখা।
