# Agent 9 — Threat Intelligence: KalaBoot নামে ভুয়া Download নজরদারি (Group 3)

তারিখ: 2026-12-24 | এই রানে নতুন করে web search করা হয়েছে।

## এই রানে যা যাচাই করা হয়েছে (2026-12-24)

| খোঁজ | ফলাফল |
|---|---|
| `"KalaBoot bootable USB download"` | সব ফলাফল **Kali Linux** নিয়ে (Rufus/balenaEtcher/dd গাইড) — "KalaBoot" নামে কোনো পণ্য/download পাওয়া যায়নি। |
| `"KalaBoot" software` | Katapult (ARM bootloader), **Kala** (বাংলা কিবোর্ড অ্যাপ, robispider.github.io), kboot (Rust utility), kiloboot, kwboot, KBOOT (NXP), KopherBoot — **"KalaBoot" নামে কোনো bootable-USB টুল বা ভুয়া download পাওয়া যায়নি।** |
| Robtex `*.kalaboot.org` পেজ | পেজ আছে, কিন্তু খালি/generated — কোনো DNS রেকর্ড দেখায় না; নিবন্ধনের প্রমাণ নয়। |

**সিদ্ধান্ত: আজ পর্যন্ত "KalaBoot" নামে কোনো আসল পণ্য, ভুয়া download সাইট,
বা phishing পাওয়া যায়নি।** (Group 5-এর ফলের সঙ্গে মিলে যাচ্ছে।)

## বিভ্রান্তির ঝুঁকি (আগের মতোই, এখনো আছে)

- **"Kala" — বাংলা কিবোর্ড অ্যাপ** (robispider.github.io/kala-releases,
  সর্বশেষ v0.15.0-alpha.1, Windows x64 setup `KalaSetup-*.exe`, unsigned)।
  নাম কাছাকাছি ("Kala" বনাম "KalaBoot"), দুটোই Windows exe, দুটোই unsigned
  (SmartScreen সতর্কবার্তা দেখাবে)। ব্যবহারকারী ভুল করে একটাকে আরেকটা
  ভাবতে পারে। এটা প্রতারণা নয় — আলাদা পণ্য, আলাদা কাজ — কিন্তু নামের
  মিলটা release note / FAQ-তে স্পষ্ট করে লেখা উচিত ("KalaBoot is not Kala")।

## নজরদারির পদ্ধতি (মাসে একবার, ফ্রি)

1. Web search: `"KalaBoot"`, `"KalaBoot download"`, `"kalaboot.exe"`।
2. দেখতে হবে: ভুয়া download সাইট, "KalaBoot Pro / Crack" পোস্ট, GitHub-এ
   নকল রেপো, YouTube-এ ভুয়া download লিংক।
3. ভুয়া কিছু পেলে: (ক) hosting/registrar-এ রিপোর্ট, (খ) SECURITY.md-এর
   পথে জানানো, (গ) প্রয়োজনে kill-switch ফাইল (Agent 7) + release page-এ
   সতর্কতা, (ঘ) GitHub-এ নকল রেপো থাকলে DMCA/impersonation রিপোর্ট।

## বাকি

- [ ] মাসিক নজরদারি চালু রাখা (এই রানে একবার করা হয়েছে)।
- [ ] FAQ-তে "KalaBoot is not Kala" লাইন যোগ করা।
