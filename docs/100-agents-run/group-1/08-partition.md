# Agent 8 — Partition (পার্টিশন)

> Group 1 · ১০০-agent run · ২০২৬-১২-২৪ · কোড: `crates/kalaboot-core/tests/partition.rs` (৫ → ৮ টেস্ট)

## ১. এই run-এ যা যোগ হলো

- **GPT GUID deterministic — pin করা হলো** (`gpt_guids_are_deterministic_across_images`): একই কোডে লেখা দুটি ইমেজের GPT হেডার byte-identical; ডিস্ক GUID সব-শূন্য নয়; দুই পার্টিশনের unique GUID পরস্পর থেকে আলাদা (base GUID + index)। সিদ্ধান্ত: reproducible image-এর জন্য fixed GUID ইচ্ছাকৃত — কিন্তু **দুটি KalaBoot স্টিককে GUID দিয়ে আলাদা করা যাবে না**, এটা নথিভুক্ত রইলো। ভবিষ্যতে random GUID করলে এটা সচেতন সিদ্ধান্ত হতে হবে, এই টেস্ট তখন ফেল করে জানিয়ে দেবে।
- **Overlapping পার্টিশন — আসল ফাঁক ধরা পড়েছে** (`gpt_rejects_overlapping_partitions_accepts_adjacent`): `write_gpt_partitions` প্রতিটা পার্টিশনের range আলাদাভাবে যাচাই করে, কিন্তু **দুটি পার্টিশন পরস্পরকে overlap করছে কিনা যাচাই করে না** — overlapping লেআউট লিখে ফেলে। টেস্টটি ইচ্ছা-অনিচ্ছা লুকায়নি: বর্তমান আচরণ (লেখা হয়) নথিভুক্ত করা হয়েছে, আর GUI-কে লেখার আগে non-overlap যাচাই করতে বলা হয়েছে। পাশাপাশি পাশাপাশি (adjacent, touching) পার্টিশন বৈধ — সেটা পাস।
- **পার্টিশন নাম truncation** (`gpt_partition_name_truncates_to_36_utf16_units`): ১০০ অক্ষরের নাম ৩৬ UTF-16 ইউনিটে কাটা হয়, ১২৮-বাইট এন্ট্রির বাইরে লেখা হয় না।

## ২. টেস্ট ফলাফল

```text
cargo test -p kalaboot-core --test partition
8 passed; 0 failed (আগে ৫টি ছিল)
```

## ৩. বাকি

- [ ] `write_gpt_partitions`-এ overlap যাচাই যোগ করা (P1 — `format/mod.rs` এডিট লাগে, এই run-এর বাইরে)।
- [ ] ৪K সেক্টর (৪০৯৬ বাইট) ডিস্ক — সব writer ৫১২ বাইট ধরে নেয়; যাচাই বাকি।
- [ ] Random GUID বনাম fixed GUID — চূড়ান্ত সিদ্ধান্ত।
