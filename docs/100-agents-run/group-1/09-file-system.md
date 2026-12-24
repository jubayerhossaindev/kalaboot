# Agent 9 — File System (ফাইল সিস্টেম)

> Group 1 · ১০০-agent run · ২০২৬-১২-২৪ · কোড: `crates/kalaboot-core/tests/filesystem.rs` (৫ → ৭ টেস্ট)

## ১. P1 বন্ধ হলো — exFAT ফরম্যাট পথের সিদ্ধান্ত

আগের run-এর প্রধান ফাঁক ছিল: "exFAT বাছলে কী হয় — OS পথে যায় নাকি `NotSupported` — নিশ্চিত করা যায়নি।" এই run-এ কোড পড়ে সিদ্ধান্ত নেওয়া হলো আর টেস্টে pin করা হলো (`exfat_format_path_decision_is_pinned`):

**সিদ্ধান্ত: exFAT = OS ফরম্যাট পথ, NTFS-এর মতোই। Native Rust exFAT writer লেখা হবে না।**

যুক্তি (NTFS-এর Phase 31 সিদ্ধান্তের মতোই): হাতে exFAT লিখলে নীরব corruption-এর ঝুঁকি; কোনো maintained native Rust exFAT writer নেই। বাস্তব পথ:

| ধাপ | কী হয় |
|---|---|
| Backend বাছাই | `format_backend(ExFat, …)` → `Native` (fmifs `FormatEx`, Rufus `FormatNative` পথ)। ৬৪ GiB+ ডিস্কেও LargeFat32 backend-এ যায় না; VDS শুধু caller চাইলে |
| Windows | fmifs `FormatEx` দিয়ে OS ফরম্যাট করে; প্রগতি ১০ ধাপ (`format_nb_steps(ExFat) == 10`) |
| Windows ছাড়া | `format_native` → `NotSupported` — ভান করে ফরম্যাট করে না |
| সনাক্তকরণ | `EXFAT   ` boot sector আগেই চেনে (আগের টেস্টে যাচাই) |

## ২. FAT32 ৪ GiB নিয়ম — UI-র জন্য pin করা হলো

`fat32_four_gib_file_limit_routes_to_uefi_ntfs`: FAT32-এ এক ফাইল সর্বোচ্চ ৪ GiB − ১ বাইট — তাই `install.wim` > ৪ GiB হলে UI-কে UEFI:NTFS split-এ যেতে হবে, নীরবে ব্যর্থ হওয়া চলবে না। `uefi_ntfs_limits()` টেক্সটে তিনটি সত্য আছে (টেস্টে যাচাই): ডেটা পার্টিশন এখানে ফরম্যাট হয় না (`NOT formatted`), `uefi-ntfs.img` blob নেই, ফরম্যাটের কাজ `format_ntfs_os` (OS পথ)-এর।

## ৩. টেস্ট ফলাফল

```text
cargo test -p kalaboot-core --test filesystem
7 passed; 0 failed (আগে ৫টি ছিল)
```

## ৪. বাকি

- [ ] Windows-এ আসল exFAT ফরম্যাট চালিয়ে যাচাই (fmifs পথ — এই VM-এ সম্ভব নয়)।
- [ ] UI-তে ৪ GiB নিয়মের স্বয়ংক্রিয় রাউটিং (FAT32 বাছা + বড় `install.wim` → UEFI:NTFS প্রস্তাব)।
- [ ] ৪K সেক্টর ডিস্কে FAT32 geometry যাচাই।
