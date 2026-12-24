# Agent 8 — Partition: GPT/MBR যাচাই (পার্টিশন)

**তারিখ:** 2026-12-24 · **Group 1** · কোড: `crates/kalaboot-core/src/format/mod.rs`
(`write_mbr`, `write_gpt`, `write_gpt_partitions`), `src/drive_ext.rs`
(`plan_partitions`, `analyze_mbr`, `parse_gpt_entries`, ESP খোঁজা)
· টেস্ট: `crates/kalaboot-core/tests/partition.rs` (নতুন, ৫টি টেস্ট, সব পাস)

## ১. যা যাচাই করা হয়েছে (নতুন টেস্ট)

| টেস্ট | যা প্রমাণ করে |
|---|---|
| `mbr_all_common_types_and_bootable_flag` | 0x0C/0x07/0x83/0x0B/0xEE + bootable ফ্ল্যাগ — সেক্টর বাইট ও `analyze_mbr` একমত; পার্টিশন LBA 2048 (1 MiB aligned); নাম: "FAT32 LBA", "NTFS/exFAT/UDF", "GPT Protective MBR" |
| `mbr_rejects_too_small_and_exact_boundary` | ঠিক ২০৪৮ সেক্টর (১ MiB) → `Err`; ২০৪৯ সেক্টর → OK (সীমানা ঠিক) |
| `gpt_two_partition_uefi_ntfs_layout_roundtrips` | ২-পার্টিশন GPT (ESP + DATA): primary header CRC স্ব-সঙ্গত; backup header (my_lba=last, alternate=1); এন্ট্রি পার্স করে ESP অফসেট পাওয়া যায় |
| `gpt_rejects_invalid_ranges_and_counts` | খালি তালিকা, LBA ৩৪-এর আগে শুরু, last usable-এর পরে শেষ, উল্টো রেঞ্জ, ১২৯ পার্টিশন — সব `Err` |
| `protective_mbr_marks_gpt_disk` | GPT ডিস্কের সেক্টর ০-এ type 0xEE + 0x55AA |

আগের টেস্ট (`format/mod.rs`-এ) ছিল: একক-পার্টিশন GPT/MBR, CRC যাচাই,
GPT backup header। নতুন টেস্ট সেই ফাঁকগুলো ভরেছে: multi-partition,
সীমানা মান, ভুল ইনপুট প্রত্যাখ্যান, writer ↔ analyser সামঞ্জস্য।

## ২. GPT লেখার নিয়ম (কোডে যাচাই করা)

- Protective MBR (type 0xEE) + primary header (LBA 1) + ১২৮ এন্ট্রি
  (LBA 2–৩৩) + backup এন্ট্রি + backup header (শেষ LBA)।
- First usable LBA ৩৪, শেষ usable = last − ৩২; header CRC32 (IEEE)
  হেডারের ৯২ বাইটের উপর; entries CRC আলাদা।
- GUID: BasicData `EBD0A0A2-…`, ESP `C12A7328-…` (UEFI spec)।
- **Deterministic GUID:** ডিস্ক/পার্টিশন GUID স্থির
  (`KALABOOT-GPT-001` ধাঁচ) — ইমেজ বিল্ড reproducible; তবে দুটি
  স্টিকে একই GUID থাকবে — Rufus প্রতিবার random GUID দেয় কিনা
  পরের ধাপে যাচাই করা উচিত (দুটি একই GUID-এর ডিস্ক এক PC-তে
  লাগালে Windows বিভ্রান্ত হতে পারে — কম ঝুঁকি, কিন্তু নোট করা হলো)।

## ৩. MBR লেখার নিয়ম

- এক পার্টিশন, LBA 2048 থেকে, বাকি সব সেক্টর; CHS ক্ল্যাম্প
  (0xFF); bootable হলে `0x80` ফ্ল্যাগ; `0x55AA` স্বাক্ষর।
- ২ TB সীমা: MBR পার্টিশন সাইজ `u32::MAX` সেক্টরে ক্ল্যাম্প করা হয়
  (`part_sectors = min(remaining, u32::MAX)`) — ২ TB-এর বেশি
  ডিস্কে বাকি জায়গা অব্যবহৃত থাকবে; UI-তে সতর্কতা আছে কিনা
  যাচাই বাকি (Rufus MSG_134 ধাঁচে)।

## ৪. ফাঁক (gap)

1. **GUID deterministic** (উপরে) — random GUID-এ বদলানো উচিত কিনা সিদ্ধান্ত বাকি।
2. **`plan_partitions` (drive_ext) টেস্ট কভারেজ কম** — লেআউট
   পরিকল্পনা (UEFI:NTFS অতিরিক্ত পার্টিশন, GRUB2-এর জন্য দ্বিগুণ
   অফসেট) writer-টেস্টে ধরা হয়নি; শুধু writer-টেস্ট আছে।
3. **GPT repair/যাচাই পথ নেই:** করাপ্ট GPT (primary নষ্ট হলে
   backup থেকে পুনরুদ্ধার) KalaBoot করে না — লেখার আগে মুছে
   ফেলে, তাই স্কোপের বাইরে; কিন্তু *পড়ার* সময় (existing USB
   বিশ্লেষণে) backup header যাচাই করা হয় না।
4. **৪K সেক্টর (4096-byte) ডিস্ক:** সব writer ৫১২-বাইট সেক্টর ধরে
   নেয় (`SECTOR_SIZE = 512`); ৪K native ডিস্কে LBA গণিত ভুল হতে
   পারে — USB স্টিকে বিরল, নোট করা হলো।
5. **MBR ২ TB সতর্কতা** UI-তে আছে কিনা যাচাই বাকি।

## ৫. চালানো টেস্টের ফল

```
cargo test -p kalaboot-core --test partition
  5 passed; 0 failed
cargo test -p kalaboot-core --test core_api
  3 passed; 0 failed (আগের টেস্ট, ভাঙেনি)
```
সব temp ফাইলে — কোনো real-disk write নয়।
