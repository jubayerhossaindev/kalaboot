# Agent 8 — Disk Clone Feature: Design + DD Write-এর সঙ্গে সম্পর্ক

তারিখ: 2026-12-24 | Group 6

## ১. বর্তমানে যা আছে (যাচাই করা কোড — ভিত্তি প্রস্তুত)

| উপাদান | কোথায় | অবস্থা |
|---|---|---|
| Raw DD write | `kalaboot-core/src/write.rs` — `write_dd(source, target, progress, cancel)` | ✅ 1 MiB chunk, progress (%, MB/s, ETA), cancel, flush+sync |
| Safety gate | `disk.rs` — `is_safe_target()` (removable + non-system) | ✅ সব write পথে বাধ্যতামূলক |
| Verify-after-write | `write.rs` — `verify_after_write()` (SHA-256, FR-19) | ✅ |
| Disk list | `disk.rs` — `list_disks()` | ✅ |
| ISO mode (file-copy) write | `iso_mode.rs` — `write_iso_mode()` | ✅ |
| GPT/MBR লেখা | `format/mod.rs` — `write_mbr()`, `write_gpt()`, `write_gpt_partitions()` | ✅ |

**মূল কথা: Disk Clone-এর ৮০% ভিত্তি ইতিমধ্যে আছে।** Clone মানে `write_dd`-এর source-কে ISO ফাইলের বদলে আরেকটি **ডিস্ক** করা — লেখার ইঞ্জিন একই।

## ২. Design: Clone কী করবে

```
Clone(source_disk, target_disk):
  1. যাচাই: দুটো ডিস্কই list_disks()-এ আছে; target is_safe_target() == true
     (source system disk হতে পারে — পড়া যায়, লেখা যায় না)
  2. যাচাই: target.size_bytes >= source.size_bytes (ছোট টার্গেটে clone নয়)
  3. সতর্কতা: target-এর সব ডেটা মুছে যাবে — CLI-তে --yes, GUI-তে confirm ডায়ালগ
  4. পড়া: source ডিস্ক sector-by-sector (512 B / 1 MiB chunk) — write_dd-এর
     reader অংশের মতো, তবে File-এর বদলে \\.\PhysicalDriveN / /dev/sdX
  5. লেখা: write_dd_to_path-এর writer অংশ পুনর্ব্যবহার (নতুন কোড নয় — একই ফাংশন,
     source-কে Read trait হিসেবে নিলে)
  6. Progress: একই Progress struct (bytes_done/total/bytes_per_sec/eta/percent)
  7. যাচাই: verify_after_write-এর মতো — source-এর SHA-256 বনাম target-এর প্রথম N বাইট
  8. শেষে: target-এর পার্টিশন টেবিল (GPT/MBR) অপরিবর্তিত কপি হয় — clone করা ডিস্ক
     source-এর মতোই boot করবে (একই MBR/GPT, একই bootloader)
```

**কোড পরিবর্তন (প্রস্তাবিত, এই রানে করা হয়নি):**

- `write_dd`-কে সাধারণীকরণ: `write_stream(reader: impl Read, target, progress, cancel)` — ISO ফাইল ও ডিস্ক দুটোই `Read`। এতে **code duplicate হয় না** (নিয়ম অনুযায়ী)।
- নতুন ফাংশন: `clone_disk(source: &Disk, target: &Disk, ...)` — শুধু যাচাই + `write_stream` ডাকা।
- নতুন error: `KalabootError::TargetTooSmall` (যদি না থাকে)।
- CLI: `kalaboot-cli clone --source <n> --target <n> --yes`। GUI: v1.0-এর পরে — Figma UI-তে Clone নেই, UI বদলাতে হলে অনুমোদন লাগবে।

## ৩. যা Clone নয় (scope সীমা)

- **পার্টিশন resize নয়:** ছোট ডিস্ক থেকে বড় ডিস্কে clone করলে অতিরিক্ত জায়গা অব্যবহৃত থাকবে (v1.0-এ); resize v2.0-এর কাজ।
- **ফাইল-স্তরের কপি নয়:** এটা sector কপি — NTFS/FAT বোঝার দরকার নেই।
- **System disk-এ লেখা নয়:** `is_safe_target` কখনো বাইপাস করা হবে না — clone-এর target-ও removable হতে হবে।
- **Live system disk clone নয়:** চলমান Windows যে ডিস্কে আছে, সেটা source হিসেবে পড়া ঝুঁকিপূর্ণ (বদলাতে থাকা ফাইল) — v1.0-এ শুধু USB→USB clone।

## ৪. বাকি

- [ ] `write_stream` সাধারণীকরণ + `clone_disk` বাস্তবায়ন (কোড)।
- [ ] টেস্ট: temp ফাইল দিয়ে source→target clone + verify (real disk নয়)।
- [ ] CLI `clone` সাবকমান্ড; GUI-তে Clone যোগ করার সিদ্ধান্ত (UI অনুমোদন লাগবে)।
