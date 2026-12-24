# Agent 16 — Memory Leak

**তারিখ:** 2026-12-24 · **Group 2 (100-agent run)** · **বাজেট: ০**

## এই রানে বন্ধ হওয়া leak / unbounded-allocation পথ

| পথ | ফিক্স | ফাইল |
|---|---|---|
| ZIP bomb — DEFLATE decode `read_to_end` অসীম | `take(limit)` + 64 MiB/entry + 512 MiB মোট cap | `zip.rs` |
| WIM header lie — `num_chunks` থেকে allocation | chunk সংখ্যা `size_in_wim`-এ বাঁধা | `wim.rs` |
| WIM chunk table — `num_chunks * 8` allocation | table আকার resource-এ বাঁধা | `wim.rs` |
| WIM `read_resource_data` — `with_capacity(declared)` | প্রথম allocation 64 MiB cap | `wim.rs` |
| WIM apply — পুরো blob hash-এর জন্য RAM-এ রাখা | incremental `Sha1` | `wim.rs` + `secureboot.rs` |

## যাচাই করা হয়েছে — leak নয়

- `parse_zip_central_directory`-র `Vec::with_capacity(total)`: `total`
  u16 (সর্বোচ্চ ৬৫৫৩৫) — bounded, ঠিক আছে।
- `dialogs.rs` `Box::from_raw` — এখন null-guard আছে; সফল dialog-এ box
  একবারই free হয় (`run_modal`)।
- `open_dialog` ব্যর্থ হলে box সঙ্গে সঙ্গে free হয় — leak নেই।
- `run_modal`-এ null পয়েন্টার পেলে box leak হয় (ইচ্ছাকৃত — UB-এর চেয়ে
  leak নিরাপদ; বাস্তবে ঘটে না, কারণ window তৈরি হলে `WM_NCCREATE`
  USERDATA বসায়)।

## বাকি (এই গ্রুপের স্কোপের বাইরে)

1. **`stdfn_ext.rs` child-output unbounded `read_to_end`** (Group 4-এর
   ফাঁক) — ফাইলটি অনুমোদিত তালিকায় নেই, ছোঁয়া হয়নি।
2. **Solid WIM blob** apply-তে পুরো solid resource RAM-এ পড়া হয়।
3. `cargo test`-এ `valgrind`/leak স্যানিটাইজার চালানো হয়নি (Linux-এ
   `cargo valgrind` নেই; Windows-এ Application Verifier দিয়ে যাচাই বাকি)।
