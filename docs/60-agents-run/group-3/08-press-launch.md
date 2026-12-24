# Agent 8 — Press & Launch Announcement (Draft)

> তারিখ: 2026-12-24 | Group 3, Agent 8 | অবস্থা: **Draft মাত্র — প্রকাশ
> করা হয়নি**। v1.0 release-এর আগে (signing + release অনুমোদন লাগবে)
> প্রকাশ করা যাবে না। তথ্য যাচাই করা হয়েছে: KalaBoot = Rufus-এর
> GPLv3 1:1 Rust port, Windows GUI, black theme, crow logo, 3-click,
> auto GPT/MBR + UEFI/BIOS, ছোট ও হালকা (balenaEtcher-এর বিপরীতে)।

## বাংলা সংস্করণ (Draft)

### শিরোনাম
**KalaBoot — কাকের মতো কালো, বাজের মতো দ্রুত: Rufus-এর মতো bootable USB টুল, এবার সম্পূর্ণ Rust-এ**

### ঘোষণা
KalaBoot v1.0 এসেছে — Windows-এর জন্য bootable USB তৈরির টুল, Rufus-এর
পরিচিত অভিজ্ঞতা এখন সম্পূর্ণ Rust-এ নতুন করে লেখা, GPLv3 open source
লাইসেন্সে।

**যা পাবেন:**
- **পরিচিত ইন্টারফেস:** Rufus-এর মতো একই layout — ড্রাইভ বাছুন, ISO
  বাছুন, Start চাপুন। শেখার কিছু নেই।
- **৩ ক্লিকেই তৈরি:** Partition scheme (GPT/MBR) আর target system
  (UEFI/BIOS) নিজে থেকেই ঠিক হয়।
- **ছোট ও হালকা:** ভারী Electron অ্যাপ নয় — native Windows GUI, ছোট
  ফাইল, কম মেমরি।
- **নিরাপদ:** ভুল ডিস্কে লেখা আটকানো হয়; লেখার পর SHA-256 যাচাই;
  Secure Boot revoked bootloader শনাক্ত করা হয়।
- **কালো থিম:** KalaBoot-এর নিজস্ব কালো থিম, সাদা কাকের লোগো — সঙ্গে
  সাদা (light) মোডও আছে।
- **বিনামূল্যে, চিরদিন:** GPLv3 open source — কোনো বিজ্ঞাপন, কোনো
  টেলিমেট্রি, কোনো লুকানো খরচ নেই।

**ডাউনলোড:** [GitHub release পাতা — v1.0-এ যোগ হবে]
**সোর্স কোড:** [GitHub repo — push-এর পর যোগ হবে]

> দ্রষ্টব্য: KalaBoot Rufus-এর একটি স্বাধীন port; Rufus প্রকল্পের সঙ্গে
> এর কোনো অফিসিয়াল সম্পর্ক নেই। Rufus-এর মূল লেখক Pete Batard-কে
> ধন্যবাদ — KalaBoot তাঁর কাজের উপর ভিত্তি করে GPLv3-এর অধীনে তৈরি।

## English Version (Draft)

### Headline
**KalaBoot — Black as a crow, fast as a hawk: the Rufus-like bootable USB tool, now fully in Rust**

### Announcement
KalaBoot v1.0 is here — a bootable USB creator for Windows, rebuilding
the familiar Rufus experience entirely in Rust, released as GPLv3 open source.

**What you get:**
- **A familiar interface:** the same layout as Rufus — pick a drive,
  pick an ISO, press Start. Nothing new to learn.
- **Ready in 3 clicks:** partition scheme (GPT/MBR) and target system
  (UEFI/BIOS) are detected automatically.
- **Small and light:** a native Windows GUI, not a heavy Electron app —
  a small download and low memory use.
- **Safe:** writes to the wrong disk are blocked; SHA-256 verification
  after writing; revoked Secure Boot bootloaders are detected.
- **Black theme:** KalaBoot's own black theme with the white crow logo —
  plus a light mode.
- **Free, forever:** GPLv3 open source — no ads, no telemetry, no hidden cost.

**Download:** [GitHub releases page — to be added at v1.0]
**Source code:** [GitHub repo — to be added after push]

> Note: KalaBoot is an independent port of Rufus; it is not affiliated
> with the Rufus project. Thanks to Pete Batard, the author of Rufus —
> KalaBoot is built on his work under the GPLv3.

## প্রকাশের চেকলিস্ট (v1.0-এর আগে)
- [ ] Repo GitHub-এ push (ব্যবহারকারীর অনুমোদন লাগবে)
- [ ] Signing সিদ্ধান্ত (Phase 72 — কোনো paid certificate নয়)
- [ ] v1.0 release অনুমোদন (ব্যবহারকারী)
- [ ] Release পাতার লিংক + checksum এই draft-এ বসানো
- [ ] স্ক্রিনশট (কালো + সাদা মোড) যোগ করা
- [ ] বাংলা ও ইংরেজি — দুটি ভাষায় প্রকাশ
