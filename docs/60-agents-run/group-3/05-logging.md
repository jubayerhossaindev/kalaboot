# Agent 5 — Logging যাচাই (format / level)

> তারিখ: 2026-12-24 | Group 3, Agent 5 | উৎস: `crates/kalaboot-core/src/log.rs`,
> `crates/kalaboot-cli/src/main.rs`, `crates/kalaboot-windows/src/` (log
> সংগ্রহের জায়গা)।

## ১. বর্তমান অবস্থা (যাচাই করা)

| বিষয় | অবস্থা |
|---|---|
| Log সংগ্রহ | GUI/CLI মেমরিতে লাইন জমায়; "Save Log" চাপলে `save_log()` ফাইলে লেখে |
| Header | `log_header()`: "KalaBoot log", version + GPLv3 নোট, `Saved: {:?}` (SystemTime Debug ফরম্যাট) |
| Overwrite | `save_log` সবসময় overwrite করে, append নয় — পুরনো log নষ্ট হয় না, নতুন log পরিষ্কার থাকে |
| Error পথ | লেখা ব্যর্থ হলে `KalabootError::Io` (পাথসহ) |
| Level | **ছিল না** — সব লাইন একই রকম; কোনো DEBUG/INFO/WARN/ERROR ভেদ ছিল না |
| Timestamp | প্রতি লাইনে timestamp **নেই** — শুধু header-এ একবার |
| গোপন তথ্য | Log-এ password/token লেখার কোনো কোড পাওয়া যায়নি; তবে নীতিমালা লেখা ছিল না |

## ২. এই agent-এর কোড পরিবর্তন (করা হয়েছে, test পাস)

`crates/kalaboot-core/src/log.rs`-এ যোগ করা হয়েছে:

- **`LogLevel` enum** — `Debug < Info < Warning < Error` (severity অনুযায়ী
  order করা, `PartialOrd` দিয়ে)। Tag: `DEBUG` / `INFO` / `WARN` / `ERROR`।
- **`format_log_line(level, message) -> String`** — `[LEVEL] message`
  ফরম্যাট। উদাহরণ: `[INFO] started`, `[ERROR] write failed`।
- `lib.rs`-এ export: `pub use log::{format_log_line, log_header, save_log, LogLevel};`
- নতুন unit test ২টি: `format_log_line_tags_levels`,
  `log_levels_order_by_severity` — দুটোই পাস (নিচে §৫ দেখুন)।

**যা বদলানো হয়নি (ইচ্ছাকৃত):** প্রতি লাইনে timestamp যোগ করা হয়নি —
header-এ একবার timestamp থাকাই যথেষ্ট; multi-GB write-এ প্রতি লাইনে
timestamp log-এর আকার দ্বিগুণ করত। `save_log`-এর overwrite আচরণও
বদলানো হয়নি (পরীক্ষিত আচরণ)।

## ৩. Logging নিয়ম (প্রস্তাবিত, GUI/CLI-তে প্রয়োগের জন্য)

| Level | কখন | উদাহরণ |
|---|---|---|
| DEBUG | শুধু verbose flag-এ; sector/LBA পর্যায়ের detail | `[DEBUG] sector 16 read` |
| INFO | স্বাভাবিক অগ্রগতি: শুরু, শেষ, verify সফল | `[INFO] write complete` |
| WARN | এগিয়ে যাওয়া যায়, কিন্তু ব্যবহারকারীর জানা উচিত | `[WARN] no El Torito boot entry` |
| ERROR | ব্যর্থতা; সঙ্গে KB-E** কোড (Agent 4) | `[ERROR] KB-E03 hash mismatch` |

নিয়ম:
1. **গোপন তথ্য নয়:** log-এ কখনো password, token, API key লেখা যাবে না।
   Disk serial / পাথ থাকতে পারে — log শেয়ার করার আগে serial মুছে
   দেওয়ার পরামর্শ dialog-এ দিতে হবে।
2. **Default level INFO:** DEBUG শুধু `--verbose`-এ।
3. **এক লাইন = এক ঘটনা:** multi-line log নয়; লম্বা পাথ ছোট করে লেখা।
4. **Header সবসময়:** প্রতিটি saved log-এ product, version, timestamp —
   bug report-এ কাজে লাগে।
5. **Log লেখা ব্যর্থ হলে মূল কাজ থামবে না:** Save Log-এর error শুধু
   দেখাবে, write operation-কে ব্যর্থ করবে না।

## ৪. ফাঁক (যাচাইয়ে পাওয়া)
- GUI-তে log লাইনগুলোতে এখনো `format_log_line` ব্যবহার হয় না — GUI-র
  log সংগ্রহের জায়গায় level প্রয়োগ করা বাকি।
- Header-এর timestamp `{:?}` Debug ফরম্যাটে (যেমন
  `SystemTime { tv_sec: ... }`) — মানুষের পড়ার মতো RFC 3339 ফরম্যাটে
  বদলানো বাকি (chrono নির্ভরতা ছাড়া করা যায় — `std::time` থেকে
  হাতে ফরম্যাট, বা ছোট helper)।
- Log rotation নেই — এক session-এর log মেমরিতে থাকে; খুব লম্বা session-এ
  সীমা (যেমন শেষ 10,000 লাইন) রাখা উচিত।

## ৫. পরীক্ষার ফলাফল
- `cargo test -p kalaboot-core --lib log::` — **4 passed, 0 failed**
  (আগের 2টি + নতুন 2টি)।
- `cargo test -p kalaboot-core --test fixtures` — **6 passed** (Agent 7)।
- পূর্ণ `cargo test -p kalaboot-core` এই run-এ শেষ করা যায়নি — অন্য
  agent-দের সমান্তরাল এডিটে `net.rs`/`crash_safety.rs` সাময়িকভাবে
  ভেঙেছিল; পরে আবার চেষ্টায় fixture টেস্ট পাস হয়েছে। বিস্তারিত
  group report-এ।
