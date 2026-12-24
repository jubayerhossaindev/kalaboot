# Agent 19 — Hardware (হার্ডওয়্যার)

> Group 1 · ১০০-agent run · ২০২৬-১২-২৪ · ভিত্তি: `docs/60-agents-run/group-2/09-hardware-support.md`, `src/smart.rs`, `src/badblocks.rs`, `src/speed.rs`

## ১. ন্যূনতম ও সুপারিশকৃত প্রয়োজন (অপরিবর্তিত + আপডেট)

| | ন্যূনতম | সুপারিশকৃত |
|---|---|---|
| USB আকার | ৮ GB (Windows 11 ISO-র জন্য) | ১৬ GB+ (বড় `install.wim` + ভবিষ্যৎ আপডেটের জন্য) |
| USB গতি | USB 2.0 (লেখা ≥ ৫ MiB/s) | USB 3.0+ (লেখা ≥ ৩৫ MiB/s; speed test-এ Normal/Fast) |
| Host | Windows 8+ PC, admin অধিকার (ডিস্ক লেখার সময়) | Windows 10/11 |
| RAM/ডিস্ক | ISO ফাইলের জন্য ফাঁকা জায়গা | SSD-তে ISO রাখলে ডাউনলোড/কপি দ্রুত হয় |

## ২. স্টিক যাচাইয়ের তিন স্তর (এই run-এ সম্পূর্ণ নকশা)

| স্তর | টুল | কী ধরে |
|---|---|---|
| ১. গতি | Speed test (Agent 5) — ৬৪ MiB লেখা+পড়া | ধীর/ভুয়া (counterfeit) স্টিক, failing flash (< ১ MiB/s) |
| ২. Bad-block | `check_bad_blocks` — ১/২/৪ পাস, xorshift প্যাটার্ন | খারাপ রেঞ্জ (offset, length) |
| ৩. S.M.A.R.T. | `read_smart_data` / `read_smart_data_linux` (Agent 4) | Reallocated/Pending/Uncorrectable — **শুধু ATA ডিস্কে; বেশিরভাগ USB ফ্ল্যাশে অনুপলব্ধ** |

**সিদ্ধান্তের নিয়ম:** যেকোনো স্তরে প্রত্যাখ্যান (Failing গতি, খারাপ রেঞ্জ, failing SMART attr) মানে ওই স্টিকে লিখবেন না। S.M.A.R.T. অনুপলব্ধ হলে সেটা নিজে কোনো দোষ নয় — তখন গতি + bad-block-ই ভরসা।

## ৩. ভুয়া (counterfeit) স্টিক

- লক্ষণ: লেখার গতি ১–৫ MiB/s-এর নিচে, বা বড় ফাইল লিখতে গিয়ে হঠাৎ ব্যর্থতা; speed test-এ `Slow`/`Failing`।
- KalaBoot-এ capacity যাচাই (দাবিকৃত আকার বনাম আসল আকার) এখনো নেই — bad-block check পুরো ডিস্কে লিখে পড়ে বলে আংশিক ধরা পড়ে, কিন্তু পূর্ণ capacity test পরের ধাপের কাজ।

## ৪. বাকি

- [ ] আসল USB স্টিকে তিন স্তরের যাচাই চালিয়ে সংখ্যা মাপা (Windows VM)।
- [ ] Capacity যাচাই (counterfeit ধরা) — design বাকি।
- [ ] NVMe health — স্কোপের বাইরে (Rufus-এও নেই)।
