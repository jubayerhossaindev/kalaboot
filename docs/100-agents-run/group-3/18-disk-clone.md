# Agent 18 — Disk Clone: সম্পূর্ণ Design (Group 3)

তারিখ: 2026-12-24 | ভিত্তি: Group 6-এর `60-agents-run/group-6/08-disk-clone.md`
(design ছিল; এই রানে design পূর্ণ করা হয়েছে — কোড লেখা হয়নি, `write.rs`
এই agent-এর ফাইল-সীমার বাইরে)

## ভিত্তি (আবার যাচাই করা — ৮০% আছে)

| উপাদান | কোথায় | অবস্থা |
|---|---|---|
| Raw DD write | `write.rs` — `write_dd(source, target, progress, cancel)` | ✅ 1 MiB chunk, progress, cancel, flush+sync |
| Safety gate | `disk.rs` — `is_safe_target()` | ✅ সব write পথে বাধ্যতামূলক |
| Verify-after-write | `write.rs` — `verify_after_write()` (SHA-256) | ✅ |
| Disk list | `disk.rs` — `list_disks()` | ✅ |
| GPT/MBR লেখা | `format/mod.rs` — `write_mbr()`, `write_gpt()` | ✅ (তবে MBR boot code ফাঁক — Agent 19) |

**মূল কথা: Clone মানে `write_dd`-এর source-কে ISO ফাইলের বদলে আরেকটি ডিস্ক করা।**

## Design: `clone_disk()` (সম্পূর্ণ spec)

```rust
// ভবিষ্যৎ: write.rs-এ সাধারণীকরণ + clone_disk
pub fn write_stream(
    reader: impl std::io::Read,   // ISO ফাইল বা source ডিস্ক — দুটোই Read
    target: &Disk,
    total_bytes: u64,
    progress: &mut dyn FnMut(Progress),
    cancel: &AtomicBool,
) -> Result<(), KalabootError>;

pub fn clone_disk(
    source: &Disk,
    target: &Disk,
    progress: &mut dyn FnMut(Progress),
    cancel: &AtomicBool,
) -> Result<(), KalabootError>;
```

**`clone_disk`-এর ধাপ:**
1. যাচাই: দুটো ডিস্কই `list_disks()`-এ আছে; `target.is_safe_target() == true`
   (source system disk হতে পারে — পড়া যায়, লেখা যায় না)।
2. যাচাই: `target.size_bytes >= source.size_bytes` — ছোট টার্গেটে clone নয়;
   না হলে নতুন error `KalabootError::TargetTooSmall`।
3. সতর্কতা: target-এর সব ডেটা মুছে যাবে — CLI-তে `--yes`, GUI-তে confirm ডায়ালগ।
4. পড়া: source sector-by-sector (1 MiB chunk) — `\\.\PhysicalDriveN` থেকে।
5. লেখা: `write_stream` পুনর্ব্যবহার — **code duplicate নয়** (নিয়ম)।
6. Progress: একই `Progress` struct (bytes_done/total/MB/s/ETA/percent)।
7. যাচাই: `verify_after_write`-এর মতো — source-এর SHA-256 বনাম target-এর
   প্রথম N বাইট।
8. শেষে: target-এর পার্টিশন টেবিল (GPT/MBR) অপরিবর্তিত কপি হয় — clone করা
   ডিস্ক source-এর মতোই boot করবে (একই MBR/GPT, একই bootloader — তবে
   Agent 19-এর MBR boot code ফাঁক মনে রাখতে হবে: source-এর MBR code থাকলে
   সেটা sector কপিতে চলেই আসবে, ISO mode-এর মতো নতুন করে লিখতে হয় না)।

## Scope সীমা (অপরিবর্তিত)

- **পার্টিশন resize নয়:** ছোট থেকে বড় ডিস্কে clone করলে অতিরিক্ত জায়গা
  অব্যবহৃত থাকবে (v1.0-এ); resize v2.0-এর কাজ।
- **ফাইল-স্তরের কপি নয়:** sector কপি — NTFS/FAT বোঝার দরকার নেই।
- **System disk-এ লেখা নয়:** `is_safe_target` কখনো বাইপাস হবে না।
- **Live system disk clone নয়:** চলমান Windows যে ডিস্কে আছে, সেটা source
  হিসেবে পড়া ঝুঁকিপূর্ণ (বদলাতে থাকা ফাইল) — **v1.0-এ শুধু USB→USB clone**।

## CLI + GUI

- CLI: `kalaboot-cli clone --source <n> --target <n> --yes` (draft; কোড বাকি)।
- GUI: v1.0-এ নয় — Figma UI-তে Clone নেই; UI বদলাতে হলে অনুমোদন লাগবে।

## টেস্ট পরিকল্পনা (real disk নয়)

- Temp ফাইল দিয়ে source→target clone + verify (byte-for-byte)।
- ছোট target-এ `TargetTooSmall` error-এর টেস্ট।
- System disk target-এ `UnsafeTarget` error-এর টেস্ট।
- Cancel মাঝখানে থামায় কি না — টেস্ট।

## বাকি

- [ ] `write_stream` সাধারণীকরণ + `clone_disk` বাস্তবায়ন।
- [ ] উপরের টেস্টগুলো।
- [ ] CLI `clone` সাবকমান্ড; GUI-তে Clone যোগ করার সিদ্ধান্ত।
