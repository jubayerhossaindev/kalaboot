# Agent 6 — Memory Leak বিশ্লেষণ (core)

**তারিখ:** 2026-12-24 · **Group 4** · **স্কোপ:** `crates/kalaboot-core/src/` (সব মডিউল) · **পদ্ধতি:** static grep + code review + টেস্ট; Valgrind/Miri চালানো হয়নি (এই রানে সময়/পরিবেশ সীমা)

## সারাংশ

Rust-এ "leak" বলতে সাধারণত দুটি জিনিস: (ক) সত্যিকারের leak (`Box::leak`, `mem::forget`, cyclic `Rc`) — **কোথাও পাওয়া যায়নি**; (খ) সীমাহীন বৃদ্ধি / header-নিয়ন্ত্রিত allocation — **দুটি আসল ফাঁক পাওয়া গেছে, একটি ঠিক করা হয়েছে, একটি এখনো আছে**।

## ফাঁক ১ (ঠিক করা হয়েছে): ZIP header-দাবিকৃত আকারে pre-allocation — zip bomb

`zip.rs` `extract_zip_entry`: `Vec::with_capacity(entry.uncompressed_size as usize)` — `uncompressed_size` ZIP header থেকে আসে, অর্থাৎ archive লেখকের নিয়ন্ত্রণে। একটি crafted ZIP "4 GiB uncompressed" দাবি করে কয়েক KiB ডেটা রাখতে পারে; decode-এর আগেই 4 GiB allocation চেষ্টা হতো।

**ফিক্স:** প্রাথমিক capacity `min(uncompressed_size, 16 MiB)`-এ সীমাবদ্ধ; `read_to_end` প্রয়োজনমতো বাড়ে, আর শেষের size-check এখনো mismatch ধরে। (`zip.rs` দেখুন)

## ফাঁক ২ (এখনো আছে): `stdfn_ext.rs` — child process-এর stdout/stderr পুরো মেমোরিতে

`stdfn_ext.rs:414–415`: `stdout.read_to_end(&mut out_buf)` / stderr-ও তাই। কোনো child process বিপুল আউটপুট দিলে মেমোরি সীমাহীন বাড়ে। **সুপারিশ:** আউটপুটে cap (যেমন 16 MiB-র বেশি হলে truncate + সতর্কতা) অথবা streaming পড়া।

## পরীক্ষা করা অন্যান্য জায়গা — সমস্যা নেই

| জায়গা | ফল |
|---|---|
| `write.rs` / `hash.rs` / `badblocks.rs` | 1 MiB fixed chunk (`CHUNK_SIZE`), streaming; ISO আকারের সাথে মেমোরি বাড়ে না ✅ |
| `secureboot.rs` | PE/DBX স্লাইসে কাজ করে; কোনো copy-all নেই ✅ |
| `cregex.rs` | VM thread list প্রতি step-এ বদলায়; `visited` সেট bounded ✅ (তবে বড় regex-এ thread সংখ্যা pattern-এর উপর নির্ভরশীল — DoS সীমা নেই, নোট) |
| `iso.rs` / `iso_ext.rs` | ISO পুরো মেমোরিতে তোলা হয় না; directory walk streaming ✅ |
| `format/mod.rs:1101` `Vec::with_capacity(n)` | `n` পার্টিশন সংখ্যা থেকে — ছোট, bounded ✅ |
| `zip.rs` central directory `Vec::with_capacity(total)` | `total` u16 (সর্বোচ্চ 65535) ✅ |
| `disk.rs` `/proc/*` `read_to_string` | ছোট proc ফাইল ✅ |
| `Box::leak` / `mem::forget` / `ManuallyDrop` / `transmute` / `set_len` | **শূন্য ব্যবহার** ✅ |
| `log.rs` | লগ লাইন append; লগ ফাইল বড় হতে পারে কিন্তু মেমোরিতে জমে না ✅ |

## টেস্ট

- ZIP ফিক্সের জন্য বিদ্যমান `zip` টেস্টগুলো আছে (CRC/size mismatch ধরে); header-এ বিশাল `uncompressed_size` দাবি করা crafted ZIP-এর জন্য **নতুন টেস্ট এখনো লেখা হয়নি** — বাকি কাজ। এই রানে lib-test কম্পাইল অন্য এজেন্টের `net.rs` এডিটে ভাঙা ছিল, তাই নতুন টেস্ট চালিয়ে যাচাই করা যায়নি (Group report দেখুন)।
- প্রস্তাবিত regression টেস্ট: `uncompressed_size = u32::MAX` দাবি করা ছোট DEFLATE entry → `Truncated` (বা `BadCrc`) দিয়ে ফেরা, এবং allocation 16 MiB-র বেশি না হওয়া।

## বাকি

1. `stdfn_ext.rs` child-output cap (ফাঁক ২)।
2. ZIP bomb regression টেস্ট লেখা ও চালানো।
3. Miri/Valgrind দিয়ে একবার পুরো core চালানো (VM/Windows-এ)।
