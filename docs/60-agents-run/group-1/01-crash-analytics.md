# Agent 1 — Crash Analytics (ক্র্যাশ বিশ্লেষণ)

**তারিখ:** 2026-12-24 · **Group 1** · **সীমা:** real-disk write নয়, শুধু বিশ্লেষণ + টেস্ট

## ১. পদ্ধতি

`crates/kalaboot-core/src`, `kalaboot-cli/src`, `kalaboot-windows/src`-এ
`panic!` / `unwrap()` / `expect(` / `unreachable!` / `todo!` খুঁজে production
কোড (test মডিউলের বাইরে) আর test কোড আলাদা করা হয়েছে। তারপর প্রতিটা
pure parser-কে truncated/empty/garbage ইনপুট দিয়ে টেস্ট করা হয়েছে —
ফলাফল: `crates/kalaboot-core/tests/crash_safety.rs` (৪টি টেস্ট, সব পাস)।

## ২. ফলাফল — সংখ্যায়

| জায়গা | `unwrap()`/`expect(` মোট | production কোডে | test কোডে |
|---|---|---|---|
| `kalaboot-core/src` | ~৪৭০ | **~৩৫** | বাকি সব |
| `format/mod.rs` | ৬৩ | ~১০ (নিচে) | ~৫৩ |
| `cregex.rs` | ৫৫ | ~৫ | ~৫০ |
| `format_ext.rs` | ৩৪ | ~৩ | ~৩১ |
| `iso_mode.rs` | ২৭ | ০ | ২৭ |
| `write.rs` | ২৬ | ~১ | ২৫ |
| `zip.rs` | ২৭ | ~৫ | ২২ |

**কোনো `panic!` / `todo!` / `unimplemented!` production কোডে নেই।**
`KalabootError` enum (`error.rs`) ৭টি ভ্যারিয়েন্টে সব ব্যর্থতা ধরে:
`Io`, `IsoParse`, `HashMismatch`, `UnsafeTarget`, `Cancelled`,
`ElevationRequired`, `NotSupported` — KB-E01–KB-E20 ক্যাটালগে ম্যাপ করা।

## ৩. Production কোডের আসল panic-ঝুঁকি (৩৫টি সাইট, অগ্রাধিকারসহ)

### P1 — যাচাই করা দরকার (input-নির্ভর)
- **`cregex.rs:204,218,290,344,349`** — `self.next().unwrap()` রেগেক্স
  পার্সারে। ইনপুট শেষ হয়ে গেলে panic হতে পারে; পার্সারের প্রতিটা
  `next()`-এর আগে `None` চেক আছে কিনা ফাজ-টেস্ট দিয়ে যাচাই বাকি।
- **`format_ext.rs:1535,1543`** — `journal_single_indirect.unwrap()`,
  `journal_double_indirect.unwrap()` ext জার্নাল বিল্ডে। করাপ্ট ext
  ইমেজে `None` হলে panic; `Result` ফেরানো উচিত।
- **`format/mod.rs:756`** — `chain.last().unwrap()` FAT32 writer-এ;
  খালি চেইন হলে panic (লেখার আগে চেইন খালি হতে পারে না — invariant,
  কিন্তু assert-এর বদলে `Result` ভালো)।
- **`drive_ext.rs:671–673`** — `e[32..40].try_into().unwrap()` GPT
  এন্ট্রি পার্সে; স্লাইস দৈর্ঘ্য caller-এর হাতে — ১২৮ বাইটের কম এন্ট্রি
  দিলে panic। `parse_gpt_entries` দৈর্ঘ্য যাচাই করে, কিন্তু এই সাইটটি
  সরাসরি কল হলে ঝুঁকি।

### P2 — নিরাপদ, কিন্তু পরিষ্কার করা উচিত (fixed-size slice conversion)
`vhd.rs`, `zip.rs`, `process.rs`, `format/mod.rs` (BPB পড়া)-এর
`try_into().unwrap()` গুলো fixed-length স্লাইসে (`[0..8]`, `[11..13]`
ইত্যাদি) — দৈর্ঘ্য কম্পাইল-টাইমে নিশ্চিত নয়, তবে caller আগে দৈর্ঘ্য
যাচাই করে। এগুলো panic করে না বাস্তবে, তবে `let Ok(x) else { return Err(..) }`
প্যাটার্নে বদলালে panic-safety প্রমাণ করা যায়।

### P3 — নিরাপদ
- `stdfn_ext.rs:370–371` `expect("piped stdout")` — child process
  `piped()` দিয়ে তৈরি, invariant সত্য।
- Test কোডের সব `unwrap()` — টেস্ট ব্যর্থতা = টেস্ট ফেইল, ক্র্যাশ নয়।

## ৪. নতুন টেস্টে যা প্রমাণিত (সব পাস)

`tests/crash_safety.rs` — ৪টি টেস্ট:
1. `truncated_and_empty_inputs_never_panic` — ০/১/২/১১/৬৩/৬৪/২৫৫/২৫৬/৫১১/৫১২
   বাইটের `0xFF` ও `0x00` বাফার `get_syslinux_version`, `parse_dbx`,
   `efi_image_parse`, `analyze_mbr`, `analyze_pbr`,
   `fs_name_from_boot_sector`, `parse_gpt_entries`-এ — কোনো panic নেই;
   garbage PE-তে `is_bootloader_revoked` → `(Invalid, false)`।
2. `smart_attribute_tables_with_no_failing_entries` — SMART threshold
   মূল্যায়ন: current ১০০/threshold ৩৬ → OK; current ১০/threshold ৩৬ → failing।
   (টেস্ট লেখার সময় দুটি আসল API-সত্য ধরা পড়েছে: threshold বাইট
   এন্ট্রি-অফসেট +৩-এ, current বাইট +৩-এ — ভুল অফসেটে লেখা টেস্ট ফেইল
   করে সেটা প্রমাণ করেছে।)
3. `format_writers_refuse_undersized_images_with_errors` — ৫১২-বাইট
   ইমেজে MBR/GPT/FAT32 সবাই `Err`; FAT32 সীমা ঠিক ৬৪ MiB;
   non-ISO ও অনুপস্থিত ফাইলে `analyse_iso` → `Err`, panic নয়।
4. `mbr_analysis_rejects_short_and_unsigned_sectors` — ৫১২ বাইটের কম →
   `Err`; স্বাক্ষরহীন সেক্টর → `Ok` + `has_signature == false`
   (caller-কে ফ্ল্যাগ দেখতে হয় — এটা API চুক্তি, ডকুমেন্ট করা হলো)।

## ৫. বাকি (পরের agent-দের জন্য)

- [ ] P1-এর ৪টি সাইটে ফাজ-টেস্ট / `Result`-এ রূপান্তর (cregex, format_ext journal, format chain, drive_ext GPT)।
- [ ] `cargo clippy` + `cargo fuzz` (বাজেট ০ — `cargo-fuzz` ফ্রি, কিন্তু
      আলাদা টাস্কে)।
- [ ] GUI থ্রেডে panic হলে কী হয় — `kalaboot-windows` app.rs-এ
      panic hook / `catch_unwind` আছে কিনা যাচাই (এই run-এ করা হয়নি)।
- [ ] `net.rs`/`locfile.rs`-এর ২টি ফেইলিং lib টেস্ট এই agent-এর নয় —
      অন্য agent-এর in-flight কাজ; Group report দেখুন।
