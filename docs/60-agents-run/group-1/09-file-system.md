# Agent 9 — File System: FAT32/NTFS/exFAT (ফাইল সিস্টেম)

**তারিখ:** 2026-12-24 · **Group 1** · কোড: `crates/kalaboot-core/src/format/mod.rs`
(FAT32), `src/format_ext.rs` (FAT/ext/FS সনাক্তকরণ), `src/ntfs.rs`,
`src/drive_ext.rs` (`fs_name_from_boot_sector`)
· টেস্ট: `crates/kalaboot-core/tests/filesystem.rs` (নতুন, ৫টি টেস্ট, সব পাস)

## ১. যা আছে — যাচাই করা হয়েছে

### FAT32 — native Rust writer ✅ (`format/mod.rs`)
- `fat32_geometry(size)` — ৬৪ MiB ন্যূনতম, ≥ ৬৫৫২৫ ক্লাস্টার;
  sectors/cluster আকার অনুযায়ী ১/৮/১৬/৩২ (নতুন টেস্টে ৬টি আকারে
  সীমানা যাচাই: ৬৪ MiB→১, ১ GiB→৮, ৮ GiB→১৬, ১৬ GiB→৩২)।
- `format_fat32` / `format_fat32_at` — boot sector + backup boot
  sector (সেক্টর ৬, নতুন টেস্টে byte-identical যাচাই), FSInfo +
  backup, ২টি FAT, ভলিউম-লেবেল এন্ট্রিসহ root directory।
- `Fat32Writer` — ফরম্যাট করা ইমেজে ফাইল লেখা (ISO মোডে
  `EFI/BOOT/BOOTX64.EFI` রাউন্ডট্রিপ টেস্ট আছে)।
- লেবেল ১১ অক্ষরে truncate + uppercase (DOS 8.3) — নতুন টেস্টে যাচাই।
- **সীমা:** FAT32-এ এক ফাইল সর্বোচ্চ ৪ GiB − ১ বাইট — `install.wim`
  বড় হলে UEFI:NTFS পথ লাগে (নিচে দেখুন)।

### NTFS — OS format path ✅ (ইচ্ছাকৃত সিদ্ধান্ত, Phase 31)
- `ntfs::format_ntfs_os` — Windows-এ `format.com <letter>: /FS:NTFS /Q /Y`
  (Rufus-এর `FormatEx` পরিবারের সমতুল্য); Linux-এ `NotSupported`
  + স্পষ্ট বার্তা, ভান করে না।
- **Native Rust NTFS writer নেই — ইচ্ছাকৃত।** হাতে NTFS লিখলে নীরব
  corruption-এর ঝুঁকি; কোনো maintained native NTFS writer নেই।
  `ntfs_strategy()` এই সিদ্ধান্ত স্পষ্ট করে।

### UEFI:NTFS split ✅ লেআউট, ⚠️ অসম্পূর্ণ
- `write_uefi_ntfs_split` — GPT: ৬৪ MiB FAT32 ESP (LBA ২০৪৮ থেকে)
  + NTFS-typed ডেটা পার্টিশন। নতুন টেস্ট: ৩২ MiB-তে `Err`; ২৫৬ MiB-তে
  ESP আসলেই FAT32 (BPB যাচাই), `data_ntfs_formatted == false`,
  `bootloader_present == false` — সৎ ফ্ল্যাগ।
- ডেটা পার্টিশন ফরম্যাট করা হয় না এখানে (OS format path-এর কাজ),
  আর `uefi-ntfs.img` blob নেই (Agent 7 দেখুন)।

### exFAT — ⚠️ সনাক্তকরণ আছে, writer নেই (এই run-এর প্রধান ফাঁক)
- `fs_name_from_boot_sector` exFAT চেনে (`EXFAT   `, অফসেট ৩) —
  নতুন টেস্টে যাচাই।
- কিন্তু **native exFAT writer নেই**, আর NTFS-এর মতো OS format
  path-ও exFAT-এর জন্য বাঁধা নেই (`format_ext.rs`-এ `FileSystem::ExFat`
  enum আছে, `format_native`/`format_backend` আছে — কিন্তু exFAT
  ফরম্যাটের বাস্তব পথ যাচাই করা হয়নি)।
- ফল: ব্যবহারকারী File system-এ exFAT বাছলে কী হয় — OS পথে যায়
  নাকি `NotSupported` ফেরে — এই run-এ নিশ্চিত করা যায়নি। **পরের
  ধাপে অবশ্যই যাচাই করতে হবে**, কারণ Rufus exFAT সমর্থন করে।

### ext2/3/4 — `format_ext.rs` (১৪০০+ লাইন)
- ext superblock, group descriptor, inode, dir block, JBD2 journal
  বিল্ডার আছে; `format_ext_image` টেস্টে journal যাচাই আছে।
- Linux persistent USB-র জন্য; Windows ISO পথের সঙ্গে সম্পর্ক নেই।

### Boot-sector সনাক্তকরণ (নতুন টেস্টে সব যাচাই)
| FS | চিহ্ন | ফল |
|---|---|---|
| FAT32 | `FAT32   ` @ 0x52 + 0x55AA | ✅ |
| FAT16 | `FAT16   ` @ 0x36 + 0x55AA | ✅ |
| NTFS | `NTFS    ` @ 0x03 + 0x55AA | ✅ |
| exFAT | `EXFAT   ` @ 0x03 + 0x55AA | ✅ (শুধু সনাক্তকরণ) |
| garbage / ছোট বাফার | — | `None`, panic নয় ✅ |

## ২. টেস্ট ফলাফল

```
cargo test -p kalaboot-core --test filesystem
  5 passed; 0 failed
  - fat32_geometry_cluster_size_steps
  - fat32_formatted_image_has_valid_boot_sector_and_label
  - boot_sector_detection_covers_all_filesystems
  - format_fat32_at_offset_for_uefi_ntfs_esp
  - uefi_ntfs_split_requires_minimum_size
```
সব temp ফাইলে — কোনো real-disk write নয়।

## ৩. বাকি (অগ্রাধিকারসহ)

1. **P1 — exFAT ফরম্যাট পথ যাচাই:** exFAT বাছলে কী হয় তা Windows-এ
   পরীক্ষা করা; না থাকলে OS format path (`format.com /FS:exFAT`)
   যোগ করা — NTFS-এর মতো।
2. **P2 — FAT32 ৪ GiB সীমা:** `install.wim` > ৪ GiB হলে UI যেন
   স্বয়ংক্রিয়ভাবে UEFI:NTFS-এ যায়, নীরবে ব্যর্থ না হয়।
3. **P2 — `format_fat32_at` অফসেট-বহির্ভূত বাইট:** ESP-র আগের বাইট
   অপরিবর্তিত থাকে (নতুন টেস্টে যাচাই ✅)।
4. **P3 — ৪K সেক্টর:** সব FS writer ৫১২ বাইট ধরে নেয় (Agent 8-এর
   নোটের মতো)।
