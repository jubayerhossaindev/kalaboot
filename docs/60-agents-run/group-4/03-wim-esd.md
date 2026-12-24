# Agent 3 — WIM / ESD handling: বিশ্লেষণ ও design

**তারিখ:** 2026-12-24 · **Group 4** · **স্কোপ:** `crates/kalaboot-core/src/vhd.rs`, `iso.rs`, `format/mod.rs`, `ntfs.rs`, `iso_mode.rs`; Rufus রেফারেন্স `rufus/src/vhd.c`

## আজকের অবস্থা (যা আছে)

| কাজ | KalaBoot | Rufus রেফারেন্স |
|---|---|---|
| WIM header পার্স (208 বাইট, magic `MSWIM\0\0\0`) | `parse_wim_header`, `wim_version` ✅ | `GetWimVersion` |
| FFU শনাক্তকরণ (`SignedImage `) | `is_ffu_image` ✅ | `IsCompressedBootableImage` |
| Extension দিয়ে ধরন চেনা (`.wim/.esd/.vhdx/.ffu` …) | `compressed_image_kind` ✅ | `file_assoc[]` |
| Boot marker (`0x55AA`) | `classify_boot_marker` ✅ | `IsBootableImage` |
| VHD differencing chain (cycle detection-সহ) | `resolve_differencing_chain` ✅ | parent_name walk |
| WIM split নাম (`install.swm`, `install2.swm` …) | `wim_split_part_name` ✅ | `WimSplitFile` |
| **WIM payload পড়া / extract করা** | ❌ **নেই** | wimlib `wimlib_extract_pathsU` |
| **WIM split করা (আসল বিভাজন)** | ❌ **নেই** (শুধু নাম) | wimlib `WimSplitFile` |
| **WIM apply করা** | ❌ **নেই** | `WimApplyImage` |
| **ESD ডিকোড** | ❌ **নেই** | wimlib (LZMS/solid) |
| `install.wim` > 4 GiB হলে UEFI:NTFS split | ✅ design আছে (`format/mod.rs`, `iso_mode.rs`) | `uefi-ntfs.img` |

## নতুন কোড (এই রান)

`vhd.rs`-এ যোগ করা হয়েছে (টেস্ট-সহ):

- `WimCompression::from_header_flags(flags)` — MS-WIM §2.1.1.2 অনুযায়ী flags বিট: `0x2` XPRESS, `0x4` LZX, `0x8` LZMS।
- `wim_header_is_esd(header)` — header দিয়ে ESD শনাক্তকরণ (extension দিয়ে নয়; LZMS = ESD-style)।
- `wim_split_plan(file_size, part_size)` — FAT32 সীমা (`FAT32_MAX_FILE_SIZE` = 4 GiB − 1) অনুযায়ী কয়টি part, প্রতিটার আকার; 10 GiB → 3 part; ফিট হলে 1 part (split নয়); `part_size` clamp করা হয়।
- টেস্ট: `wim_split_plan_fat32`, `wim_compression_and_esd_detection`।

## ফাঁক ও design সিদ্ধান্ত

1. **Payload ডিকোড নেই — এটাই সবচেয়ে বড় ফাঁক।** KalaBoot আজ `install.wim`-এর ভেতর ঢুকতে পারে না (যেমন `sources/install.wim` থেকে ফাইল বের করা, image index বাছাই)। Rufus এটা wimlib দিয়ে করে। **Design:** Rust-এ wimlib-এর pure-Rust পুনর্লিখন v1.0-র স্কোপের বাইরে (বিশাল, LZMS ডিকোডার জটিল)। বাস্তবসম্মত পথ দুটি:
   - (ক) **Windows-এ DISM / wimlib DLL কল করা** (FFI, `wimgapi.dll` — Windows-এ built-in) — extract/split/apply-এর জন্য। এটাই Rufus-এর পথের সবচেয়ে কাছাকাছি, GPL-সামঞ্জস্যপূর্ণ (সিস্টেম লাইব্রেরি)।
   - (খ) **Split না করে UEFI:NTFS পথে যাওয়া** — বড় `install.wim` FAT32-এ না রেখে NTFS পার্টিশনে রাখা (ইতিমধ্যে design আছে)। এতে split-এর প্রয়োজনই কমে।
   - সুপারিশ: (খ) দিয়ে v1.0, (ক) দিয়ে v1.1-এ `WimExtractFile`/`WimSplitFile`/`WimApplyImage`।
2. **ESD → WIM রূপান্তর নেই।** `install.esd` থাকলে UEFI:NTFS পথেও NTFS-এ কপি করা যায় (ফাইল হিসেবে), কিন্তু index বাছাই/রূপান্তর করতে DISM লাগবে।
3. **Split plan ≠ split।** `wim_split_plan` শুধু হিসাব দেয়; আসল বিভাজন wimlib ছাড়া সম্ভব নয় (WIM ফরম্যাট chunked + compressed)। কেউ যেন `split` করে ফাইল কেটে না ফেলে — ডক-এ সতর্ক করা হলো।
4. **WIM header-এর বাকি ক্ষেত্র (offset 24+ এর lookup table, XML data, integrity table) পার্স করা হয় না** — version/index-এর জন্য যথেষ্ট, কিন্তু image নাম/সংখ্যা যাচাইয়ের জন্য XML পার্স লাগবে (পরে)।

## বাকি

1. `wimgapi.dll` FFI design + `WimSplitFile`/`WimExtractFile` স্পেস (v1.1)।
2. বাস্তব `install.wim` (>4 GiB) + `install.esd` দিয়ে split-plan ও UEFI:NTFS পথের VM যাচাই।
3. WIM XML metadata পার্স (image count/names)।
