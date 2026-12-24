# Agent 08 — Press & Launch

**তারিখ:** 2026-12-24 · **Group 2 (100-agent run)** · **বাজেট: ০**

## অবস্থা

- Group 3-এর বাংলা + ইংরেজি announcement draft আছে; **প্রকাশ হয়নি** —
  v1.0-এর আগে প্রকাশ করার কিছু নেই।
- এই রানে নতুন কিছু প্রকাশ করা হয়নি (signing/publish/push নিষিদ্ধ)।

## Launch-এর আগে যা লাগবে (চেকলিস্ট)

1. `cargo test --workspace` সবুজ + VM boot test (G46)।
2. P0 ফাঁক শূন্য (এই রানে ৩টি P0 বন্ধ হয়েছে — দেখুন গ্রুপ রিপোর্ট)।
3. GitHub Releases + checksum (দেখুন `14-mirror-cdn.md`)।
4. Website (GitHub Pages) live।
5. Announcement draft-এ এই রানের ফিক্সগুলো যোগ করা: DBX multi-list,
   ZIP-bomb cap, dialogs null-safety, WIM native apply।

## বাকি

সবই v1.0 গেটের উপর নির্ভরশীল — এই agent-এর কাজ draft পর্যায়েই থাকবে।
