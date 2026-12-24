# Group 1 — ১০০-agent run রিপোর্ট (Crash/Disk/USB + ISO/Installer/FAQ)

- তারিখ: ২০২৬-১২-২৪
- Agent: ২০টি (১–২০) — সবাই run হয়েছে
- সীমা মানা হয়েছে: real-disk write ০টি, signing/publish/push ০টি, খরচ ০ টাকা, code duplicate নয়
- শুধু অনুমোদিত ফাইল ছোঁয়া হয়েছে: `crates/kalaboot-core/src/speed.rs`, `crates/kalaboot-core/tests/crash_safety.rs`, `tests/partition.rs`, `tests/filesystem.rs`, আর `docs/100-agents-run/group-1/`

## সারসংক্ষেপ

| পরীক্ষা | ফলাফল |
|---|---|
| `cargo check -p kalaboot-core` | ✅ পাস (প্রতিটা code edit-এর পর চালানো হয়েছে) |
| `cargo test -p kalaboot-core --lib` | ✅ **৩৩১ passed, ০ failed** (চূড়ান্ত full run; একই সেশনের আগের একটি run-এ ৩২৭ দেখিয়েছিল — সংখ্যার এই পার্থক্যের কারণ নিশ্চিত নয়, নিচে দেখুন) |
| `cargo test -p kalaboot-core --test crash_safety --test partition --test filesystem` | ✅ **২২ passed, ০ failed** (crash_safety ৭, partition ৮, filesystem ৭) |
| speed lib টেস্ট | ✅ ৯টি (৫টি ছিল → ৯টি) |

## প্রতিটা agent কী করলো

| # | Agent | ফলাফল |
|---|---|---|
| 1 | Crash Analytics | P1-র ৪টির মধ্যে ৩টি নিরাপদ প্রমাণিত (cregex peek গার্ড, GPT entry গার্ড); **নতুন P0 বাগ পাওয়া গেছে: `compile("a{999999999999}")` ~১৬০ GiB অ্যালোকেট করে প্রসেস abort করে** (repeat cap নেই — ফিক্স `cregex.rs` এডিট লাগে বলে এই run-এ হয়নি); crash_safety ৪ → ৭ টেস্ট |
| 2 | Video Tutorial | আগের স্ক্রিপ্ট যাচাই + রেকর্ডিং শট-তালিকা (৬টি শট) + দ্বিতীয় ভিডিওর রূপরেখা (speed/bad-block/exFAT, ~৪ মিনিট); রেকর্ডিং বাকি |
| 3 | Screenshot | চেকলিস্ট ৮ → ১১ স্ক্রিন (speed test, bad-block, exFAT যোগ); আসল স্ক্রিনশট বাকি (Windows VM লাগবে) |
| 4 | Disk Health | **আগের ভুল সংশোধন: S.M.A.R.T. live read আসলে আছে** — Windows `read_smart_data` + Linux `read_smart_data_linux` (SG_IO); নতুন টেস্টে non-device-এ `Err` যাচাই; আসল ডিস্কে চালানো বাকি |
| 5 | USB Speed Test | GUI wiring core-এ pin করা হলো: `SpeedTestPhase`, `SpeedTestUiState`, `GuiSpeedTestSpec`, `run_speed_test_with_progress` (Drop গার্ডে temp ফাইল মোছা), `estimate_test_duration_secs`; speed টেস্ট ৫ → ৯টি |
| 6 | Firmware | **দুটি দাবি সংশোধন:** `use_local_dbx` stub নয় (আসল তুলনা), `parse_dbx` সব signature list walk করে (Group 4-এর "প্রথম list-ই শুধু" দাবির সঙ্গে অমিল — মীমাংসা বাকি) |
| 7 | Bootloader | `uefi-ntfs.img` blob এখনো নেই + ldlinux payload-এর উৎস সিদ্ধান্ত বাকি — দুটোই P1 হিসেবে নথিভুক্ত |
| 8 | Partition | GPT GUID deterministic pin করা হলো; **নতুন ফাঁক: `write_gpt_partitions` overlapping পার্টিশন যাচাই করে না**; নাম ৩৬ UTF-16 ইউনিটে truncate যাচাই; partition টেস্ট ৫ → ৮টি |
| 9 | File System | **P1 বন্ধ: exFAT = OS ফরম্যাট পথ (fmifs FormatEx), native writer লেখা হবে না** — সিদ্ধান্ত টেস্টে pin করা; FAT32 ৪ GiB নিয়ম pin করা; filesystem টেস্ট ৫ → ৭টি |
| 10 | Uninstaller | NSIS installer আসায় cleanup তালিকা আপডেট (Program Files, shortcut, uninstall registry entry যোগ); ব্যবহারকারীর ISO/লগ কখনো মোছা হবে না |
| 11 | ISO Download | FIDO + SHA-256 আছে যাচাই; **resume (Range/206) নেই — কোডে `Range` হেডার পাওয়া যায়নি**; resume/SHA-256/cancel-এর ৫ ধাপের implementation পরিকল্পনা |
| 12 | Installer | **NSIS স্ক্রিপ্ট draft লেখা হয়েছে** (`kalaboot.nsi`) — আগের run-এ শুধু design ছিল; build করা হয়নি (NSIS এই VM-এ নেই) |
| 13 | Store Listing | বিবরণ আপডেট (speed test, bad-block, exFAT) + প্রকাশের চেকলিস্ট; Store প্রকাশ v1.0-তে নয় |
| 14 | Website | **আসল HTML draft লেখা হয়েছে** (`index.html`) — কালো থিম, BN+EN, কোনো tracking নেই; প্রকাশ করা হয়নি |
| 15 | FAQ | আগের ২৪টি গুনে যাচাই (বাংলা ১২ + English ১২); **নতুন ৬+৬ = মোট ৩৬টি** (speed test, bad-block, exFAT, ৪ GiB, uninstall, telemetry) |
| 16 | Issue Triage | এই run-এর ফলাফল থেকে ৫টি নমুনা ইস্যু (P0 ১টি, P1 ৩টি, P2 ১টি) + ২টি নতুন label + triage নিয়ম ৮ |
| 17 | Regression | Core lib **৩২৭ passed**; ৬০-agent run-এর শেষে ভাঙা গাছ core lib-এর জন্য আবার স্থিতিশীল; পুরো workspace চালানো হয়নি — সতর্কতা নথিভুক্ত |
| 18 | Compatibility | Matrix যাচাই + নতুন সিদ্ধান্ত (exFAT, UEFI:NTFS সীমা) যোগ; Windows 8 দাবির live যাচাই বাকি |
| 19 | Hardware | স্টিক যাচাইয়ের তিন স্তর (গতি → bad-block → S.M.A.R.T.) + counterfeit লক্ষণ; capacity যাচাই design বাকি |
| 20 | User Feedback | No-telemetry নীতি অপরিবর্তিত; মতামত ফর্মের ৫টি খসড়া প্রশ্ন যোগ (serial/PII না পাঠানোর সতর্কতাসহ) |

## আগের run-এর P1 ফাঁকগুলোর অবস্থা

| P1 ফাঁক | অবস্থা |
|---|---|
| exFAT ফরম্যাট পথ | ✅ বন্ধ — সিদ্ধান্ত নেওয়া + টেস্টে pin করা (Agent 9) |
| `uefi-ntfs.img` blob নেই | ❌ এখনো নেই — উৎস সিদ্ধান্ত বাকি (Agent 7) |
| ৩৫টি `unwrap()`-এর ৪টি P1-ঝুঁকি | ৩টি নিরাপদ প্রমাণিত; ১টি (`format/mod.rs:756` chain) অবশিষ্ট + **নতুন P0** cregex repeat OOM (Agent 1) |
| ISO download / NSIS / website design | ⏩ এগিয়েছে — NSIS draft + website HTML draft লেখা, ISO resume পরিকল্পনা; implementation বাকি |

## নতুন পাওয়া গুরুত্বপূর্ণ ফাঁক (এই run-এ)

1. **P0 — cregex repeat OOM:** `compile("a{999999999999}")` প্রসেস abort করে। Cap + regression টেস্ট জরুরি।2. **P1 — GPT overlap যাচাই নেই:** `write_gpt_partitions` overlapping পার্টিশন লিখে ফেলে।
3. **P1 — FAT32 `chain.last().unwrap()`:** খালি চেইনে panic (Agent 1)।
4. **অমিল — DBX multi-list:** `parse_dbx` সব list পড়ে, কিন্তু Group 4 বলেছিল শুধু প্রথম list পড়ে — মীমাংসা বাকি।

## কী বাকি (অগ্রাধিকার ক্রমে)

1. cregex repeat cap + GPT overlap যাচাই + FAT32 chain `Result` (কোড ফিক্স — এই run-এর অনুমোদিত ফাইলের বাইরে ছিল)।
2. `uefi-ntfs.img` + ldlinux payload-এর উৎস সিদ্ধান্ত।
3. ISO resume implementation (`net.rs`)।
4. পুরো `cargo test --workspace` চালিয়ে গাছের অবস্থা জানা।
5. Windows-এ যাচাই: GUI, আসল screenshot, VM boot test, S.M.A.R.T./exFAT live test, NSIS build।
6. **টেস্ট সংখ্যার অমিল খতিয়ে দেখা:** একই সেশনে `cargo test -p kalaboot-core --lib` একবার ৩২৭ passed, আরেকবার ৩৩১ passed দেখিয়েছে; `--list` বলে ৩৪০টি টেস্ট আছে। ০ failed দুবারই — কিন্তু গোনা সংখ্যা কেন বদলায় / ৯টি এন্ট্রি run-এ কোথায় যায়, তা নিশ্চিত করা হয়নি।

## ফাইল

- কোড/টেস্ট: `crates/kalaboot-core/src/speed.rs`, `crates/kalaboot-core/tests/crash_safety.rs`, `tests/partition.rs`, `tests/filesystem.rs`
- ডক: `docs/100-agents-run/group-1/` (২০টি agent ডক + `kalaboot.nsi` + `index.html`)
