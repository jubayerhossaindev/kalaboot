# Agent 13 — WIM / ESD

**তারিখ:** 2026-12-24 · **Group 2 (100-agent run)** · **বাজেট: ০**

## গুরুত্বপূর্ণ সংশোধন — Group 4-এর "বাকি" আর বাকি নেই (অধিকাংশ)

Group 4 লিখেছিল "payload extract/split/apply নেই — DISM/wimlib পথ v1.1-এ"।
আসলে `wim.rs` (৩৭৪২ লাইন, wimlib-এর 1:1 port) ইতিমধ্যে তিনটি দেয়:

| কাজ | অবস্থা |
|---|---|
| **Extract** | `WimFile::read_blob` / `read_resource_raw` — XPRESS, LZX, LZMS decompress + SHA-1 যাচাই; solid resource-ও পড়ে |
| **Split** | `vhd.rs::wim_split_plan` — FAT32 (`4 GiB − 1`) পরিকল্পনা + `wim_split_part_name` (`.swm`, `2.swm`…) |
| **Apply** | `WimFile::apply_image` — ফাইল, ডিরেক্টরি, symlink, hard link, timestamp, read-only attribute; named stream Windows-এ |

## এই রানে করা ফিক্স (`wim.rs`)

1. **Chunk-count bound (P1):** `chunk_layout`-এ header-দাবিকৃত
   `uncompressed_size` থেকে `num_chunks` বের হতো — crafted header
   `Vec::with_capacity(num_chunks)`-এ multi-GiB allocation চাইতে পারতো।
   এখন `num_chunks > size_in_wim` হলে `BadResource` (প্রতি chunk ফাইলে
   অন্তত ১ বাইট জায়গা নেয়)।
2. **Chunk-table bound:** table-র আকার resource-এর আকারে বাঁধা — `read_at`
   allocation আর header-নিয়ন্ত্রিত নয়।
3. **প্রথম allocation cap:** `read_resource_data`-তে
   `with_capacity(uncompressed_size)` → 64 MiB cap, তারপর chunk-by-chunk
   বৃদ্ধি।
4. **Incremental SHA-1:** `write_stream_to` পুরো blob `hasher_data`-তে
   জমিয়ে hash করতো — multi-GiB ফাইল apply-তে OOM হতো। নতুন
   `secureboot::Sha1` struct (incremental, FIPS 180-1 vector-সহ টেস্ট করা)
   দিয়ে chunk-by-chunk hash করা হয়।
5. **Stale doc ঠিক:** `vhd.rs`-এ "KalaBoot does not decode payloads itself"
   লেখা ছিল — এখন সঠিক: native decode আছে, DISM/wimlib fallback।

## নতুন টেস্ট

- `chunk_layout_rejects_header_claimed_chunk_count` — ১০০-বাইট resource-এ
  ১ GiB দাবি → `BadResource`।
- `sha1_incremental_matches_one_shot` (`secureboot.rs`) — incremental
  SHA-1-এর সঠিকতা।

## স্পষ্ট সীমা (এখনো বাকি)

- **Spanned WIM** (`total_parts > 1`) বাতিল হয় — `Unsupported`।
- **Solid blob** apply-তে পুরো solid resource একবারে পড়া হয় (শেয়ার্ড
  resource বলে)।
- **Symlink absolute target** যাচাই হয় না (দেখুন `01-penetration-test.md`)।
- NTFS security descriptor / reparse point (symlink ছাড়া) পার্স হয়,
  materialize হয় না।
- ESD শনাক্তকরণ header-ভিত্তিক (`wim_header_is_esd`, LZMS) — extension
  দিয়ে নয়।

## যাচাই

`cargo test -p kalaboot-core --lib wim` — সব পাস (নতুন টেস্ট-সহ);
`cargo test -p kalaboot-core --lib` মোট **৩৪১ পাস, ০ ফেল**।
