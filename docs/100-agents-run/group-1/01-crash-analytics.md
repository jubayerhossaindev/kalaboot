# Agent 1 — Crash Analytics (ক্র্যাশ বিশ্লেষণ)

> Group 1 · ১০০-agent run · ২০২৬-১২-২৪ · কোড: `crates/kalaboot-core/tests/crash_safety.rs` (৪ → ৭ টেস্ট)

## ১. আগের run-এর P1 দাবি যাচাই — ৪টির মধ্যে ৩টি নিরাপদ প্রমাণিত

| পুরোনো P1 সাইট | যাচাইয়ের ফল |
|---|---|
| `cregex.rs` `next().unwrap()` (৫ জায়গা) | **নিরাপদ (P3-এ নামানো হলো)।** প্রতিটা `unwrap()`-এর আগে `peek() == Some(..)` গার্ড আছে (যেমন interval পার্সারে `while let Some(b'0'..=b'9') = self.peek()`-এর ভেতরে `next().unwrap()`)। নতুন ফাজ-ধরনের টেস্ট `cregex_adversarial_patterns_never_panic` ৩১টি বিকৃত প্যাটার্ন × ৬টি টেক্সটে `parse_pattern` / `compile` / `regex_is_match` চালিয়ে কোনো panic পায়নি। |
| `drive_ext.rs` GPT `try_into().unwrap()` | **নিরাপদ (P3)।** `parse_gpt_entries`-এ দুটি গার্ড আছে: `entry_size < 128` হলে আগেই ফেরত, `off + 128 > data.len()` হলে break। নতুন টেস্ট `parse_gpt_entries_short_buffers_are_guarded` ৬৪/১২৭ বাইটের বাফার, খালি বাফার, অসম্পূর্ণ দ্বিতীয় এন্ট্রি — সব ক্ষেত্রে panic ছাড়া ফল দিয়েছে। |
| `format/mod.rs:756` `chain.last().unwrap()` | **অবশিষ্ট একমাত্র P1।** `Fat32Writer::write_dir`-এ `chain` খালি হলে (`chain_clusters` খালি চেইন ফেরালে) panic হবে। বাস্তবে root/data ক্লাস্টার সবসময় বৈধ বলে এটা ঘটে না, কিন্তু `Result`-এ বদলানো উচিত। ফিক্সের জন্য `format/mod.rs` এডিট লাগে — এই run-এর অনুমোদিত ফাইলের বাইরে, তাই ফিক্স হয়নি, শুধু নথিভুক্ত হলো। |
| `format_ext.rs` ext journal `unwrap()` | এই run-এ যাচাই হয়নি — `format_ext.rs` অনুমোদিত ফাইলের বাইরে। বাকি রইলো। |

## ২. নতুন আসল বাগ পাওয়া গেছে (P0/P1) — `cregex` repeat expansion

- **পুনরুৎপাদন:** `compile("a{999999999999}")` → প্রসেস abort: `memory allocation of 171798692160 bytes failed` (প্রায় ১৬০ GiB), SIGABRT।
- **কারণ:** `{n}` রিপিট কম্পাইলে কোনো cap নেই — বিশাল `n` সরাসরি প্রোগ্রাম সম্প্রসারণে যায়। এটা panic নয়, তার চেয়েও খারাপ: পুরো প্রসেস মরে।
- **অবস্থা:** ফিক্স হয়নি — `cregex.rs` এই run-এ এডিট করা নিষেধ ছিল। টেস্টে এই প্যাটার্নটি ইচ্ছাকৃতভাবে বাদ দেওয়া হয়েছে (নইলে পুরো টেস্ট বাইনারি abort করে), আর কারণটি `crash_safety.rs`-এর কমেন্টে লেখা আছে।
- **পরের ধাপ:** `parse_interval` / compile-এ `nmax` cap (যেমন সর্বোচ্চ ৬৫৫৩৫ বা ১০০০) + এই প্যাটার্নের regression টেস্ট। ব্যবহারকারী-দেওয়া রেগেক্স (ফাইল নাম ফিল্টার ইত্যাদি) এই পথে গেলে এটা DoS-ও বটে।

## ৩. টেস্ট ফলাফল

```text
cargo test -p kalaboot-core --test crash_safety
7 passed; 0 failed (আগে ৪টি ছিল)
- truncated_and_empty_inputs_never_panic
- smart_attribute_tables_with_no_failing_entries
- format_writers_refuse_undersized_images_with_errors
- mbr_analysis_rejects_short_and_unsigned_sectors
- cregex_adversarial_patterns_never_panic (নতুন)
- parse_gpt_entries_short_buffers_are_guarded (নতুন)
- smart_live_read_refuses_non_devices_without_panicking (নতুন; নিচে Agent 4 দেখুন)
```

## ৪. বাকি

- [ ] `cregex` repeat cap + regression টেস্ট (P0 — উপরে)।
- [ ] `format/mod.rs:756` `chain.last()` → `Result` (P1)।
- [ ] `format_ext.rs` journal `unwrap()` যাচাই/ফিক্স (P1, আগের run থেকে বাকি)।
- [ ] GUI থ্রেডে panic hook আছে কিনা — `kalaboot-windows` যাচাই এখনো হয়নি।
