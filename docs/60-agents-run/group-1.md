# Group 1 — ১০টি Agent Run রিপোর্ট

**তারিখ:** 2026-12-24 · **Group:** 1 (১০টি agent) · **সীমা মানা হয়েছে:**
real-disk write নয়, signing/publish/push নয়, paid কিছু নয়, বাজেট ০।

## সারাংশ (এক নজরে)

| # | Agent | কী করলো | ফলাফল | অবস্থা |
|---|---|---|---|---|
| 1 | Crash Analytics | core-এর panic-safety বিশ্লেষণ + নতুন টেস্ট | `tests/crash_safety.rs` (৪ টেস্ট, পাস); production-এ ৩৫টি `unwrap` সাইটের অগ্রাধিকার তালিকা | ✅ সম্পূর্ণ |
| 2 | Video Tutorial | Win11 USB টিউটোরিয়াল স্ক্রিপ্ট (বাংলা + English) | `02-video-tutorial-script.md` — ৮ অধ্যায়, ~৭ মিনিট | ✅ স্ক্রিপ্ট সম্পূর্ণ; রেকর্ডিং বাকি |
| 3 | Screenshot | Figma UI-র ৮ স্ক্রিনের যাচাই তালিকা | `03-screenshot-checklist.md` | ✅ তালিকা সম্পূর্ণ; আসল স্ক্রিনশট বাকি (Windows VM লাগবে) |
| 4 | Disk Health | S.M.A.R.T. + bad-block বিশ্লেষণ | `04-disk-health.md`; সিদ্ধান্ত-টেবিলসহ ৫টি ফাঁক | ✅ সম্পূর্ণ |
| 5 | USB Speed Test | নতুন `speed.rs` মডিউল + টেস্ট | `src/speed.rs` (৩১১ লাইন), ৫ টেস্ট পাস; lib.rs-এ export | ✅ কোড সম্পূর্ণ; GUI wiring বাকি |
| 6 | Firmware | UEFI/BIOS + Secure Boot যাচাই logic বিশ্লেষণ | `06-firmware.md`; `use_local_dbx` stub সহ ৫টি ফাঁক | ✅ সম্পূর্ণ |
| 7 | Bootloader | GRUB/Syslinux/UEFI bootloader বিশ্লেষণ | `07-bootloader.md`; `uefi-ntfs.img` ও ldlinux payload ফাঁক | ✅ সম্পূর্ণ |
| 8 | Partition | GPT/MBR যাচাই + টেস্ট বাড়ানো | `tests/partition.rs` (৫ টেস্ট, পাস); GUID deterministic নোট | ✅ সম্পূর্ণ |
| 9 | File System | FAT32/NTFS/exFAT যাচাই + টেস্ট | `tests/filesystem.rs` (৫ টেস্ট, পাস); **exFAT writer ফাঁক (P1)** | ✅ সম্পূর্ণ |
| 10 | Uninstaller | Portable exe-র cleanup design doc | `10-uninstaller.md` — কী মুছতে হবে, কী মুছবে না | ✅ সম্পূর্ণ |

**১০টির মধ্যে ১০টিই run হয়েছে।**

## কোডে যা যোগ হয়েছে

- `crates/kalaboot-core/src/speed.rs` (নতুন, ৩১১ লাইন) — USB speed
  test: `measure_read_speed`, `measure_write_speed`, `run_speed_test`,
  `SpeedSample`, `SpeedResult`, `SpeedVerdict`, `SpeedTestConfig`।
  `lib.rs`-এ `pub mod speed` + re-export।
- `crates/kalaboot-core/tests/crash_safety.rs` (নতুন, ৪ টেস্ট)।
- `crates/kalaboot-core/tests/partition.rs` (নতুন, ৫ টেস্ট)।
- `crates/kalaboot-core/tests/filesystem.rs` (নতুন, ৫ টেস্ট)।
- `crates/kalaboot-core/src/net.rs`-এ **ন্যূনতম ২ লাইনের ফিক্স**
  (আনুষঙ্গিক, নিচে দেখুন): `ToSocketAddrs` import + `?Sized`
  bound — ছাড়া পুরো crate কম্পাইল হচ্ছিল না।

## টেস্ট ফলাফল (যাচাই করা সময়ের)

শেষ সফল run-এ (crate কম্পাইল হচ্ছিল সেই সময়ে):
- `cargo test -p kalaboot-core --lib speed` — ৫ পাস (speed মডিউল)।
- `--test crash_safety` — **৪ পাস**; `--test partition` — **৫ পাস**;
  `--test filesystem` — **৫ পাস**; `--test core_api` — **৩ পাস** (আগের)।
- পূর্ণ lib suite: **২৬১ পাস, ২ ফেইল** — ফেইল দুটি আমার কাজ নয়:
  `locfile::tests::load_locale_table_dispatch` ও
  `net::tests::std_http_transport_against_local_server` (অন্য agent-এর
  in-flight মডিউলে আগে থেকে ভাঙা)।

## ⚠️ সৎ নোট — concurrent edit-এর কারণে শেষ অবস্থা

এই run চলাকালীন **অন্য agent-রা একই crate-এ একসঙ্গে কাজ করছিল**
(ফাইলের timestamp প্রমাণ: `net.rs`/`locfile.rs`/`pki.rs` ০০:৫৪ UTC-তে
বদলেছে, আমার শেষ টেস্টের ঠিক পরে)। তার ফল:

1. আমার কাজের মাঝে `net.rs` ভাঙা অবস্থায় পাওয়া যায় (২টি কম্পাইল
   এরর) — উপরের ন্যূনতম ফিক্স দিয়ে crate কম্পাইল করিয়ে আমার টেস্ট
   চালানো হয়েছে।
2. রিপোর্ট লেখার সময় শেষ যাচাইয়ে (`cargo test -p kalaboot-cli`)
   crate **আবার কম্পাইল হচ্ছে না** — এবার `pki.rs`-এ `rsa::RsaPublicKey`
   মেথড এরর (৩টি), অন্য agent-এর এডিট থেকে। আমার ফাইলগুলো
   (`speed.rs`, ৩টি টেস্ট) ০০:৫২-এর পর ছোঁয়া হয়নি।
3. তাই উপরের "পাস" সংখ্যাগুলো **শেষ সফল কম্পাইলের সময়ের**, চূড়ান্ত
   মুহূর্তের নয়। **পরের ধাপ:** সব agent-এর এডিট শেষ হলে একবার পূর্ণ
   `cargo test -p kalaboot-core` চালিয়ে নিশ্চিত করতে হবে।

## প্রধান ফাঁক (পরের group-দের জন্য, অগ্রাধিকারসহ)

1. **P1 — exFAT ফরম্যাট পথ** (Agent 9): সনাক্তকরণ আছে, writer/OS
   পথ যাচাই হয়নি।
2. **P1 — `uefi-ntfs.img` blob নেই** (Agent 7): >৪ GiB `install.wim`
   পথ বুট করবে না যতক্ষণ blob না আসে।
3. **P1 — P1 panic সাইট** (Agent 1): cregex/format_ext/drive_ext-এর
   ৪টি `unwrap` সাইটে ফাজ/Result রূপান্তর।
4. **P2 — S.M.A.R.T. live read নেই** (Agent 4/6): Windows
   `DeviceIoControl` বাস্তবায়ন + host firmware detect বাকি।
5. **P2 — GUI wiring বাকি:** speed test বোতাম, "Delete settings"
   বোতাম, স্ক্রিনশট (Windows VM) ও ভিডিও রেকর্ডিং।
6. **P3 — GPT GUID deterministic** (Agent 8): random GUID-এ বদলানো
   উচিত কিনা সিদ্ধান্ত বাকি।

## ফাইল তালিকা

- `docs/60-agents-run/group-1/01-crash-analytics.md`
- `docs/60-agents-run/group-1/02-video-tutorial-script.md`
- `docs/60-agents-run/group-1/03-screenshot-checklist.md`
- `docs/60-agents-run/group-1/04-disk-health.md`
- `docs/60-agents-run/group-1/05-usb-speed-test.md`
- `docs/60-agents-run/group-1/06-firmware.md`
- `docs/60-agents-run/group-1/07-bootloader.md`
- `docs/60-agents-run/group-1/08-partition.md`
- `docs/60-agents-run/group-1/09-file-system.md`
- `docs/60-agents-run/group-1/10-uninstaller.md`
- `docs/60-agents-run/group-1.md` (এই ফাইল)
