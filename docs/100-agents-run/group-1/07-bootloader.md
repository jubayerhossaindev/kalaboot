# Agent 7 — Bootloader (বুটলোডার)

> Group 1 · ১০০-agent run · ২০২৬-১২-২৪ · কোড: `src/syslinux.rs`, `src/payload.rs`, `src/format/mod.rs` (শুধু পড়া হয়েছে, এডিট নয়)

## ১. তিন পথের অবস্থা (আগের run থেকে অপরিবর্তিত, পুনরায় যাচাই করা)

| পথ | অবস্থা |
|---|---|
| UEFI — ISO থেকে `EFI/BOOT/BOOTX64.EFI` কপি | ✅ `iso_mode.rs`-এ FAT32-এ লেখা ও পড়ে যাচাই (রাউন্ডট্রিপ টেস্ট আছে) |
| UEFI:NTFS — FAT32 ESP + NTFS ডেটা | ⚠️ লেআউট আছে (`write_uefi_ntfs_split`), কিন্তু **`uefi-ntfs.img` blob এখনো নেই** — `uefi_ntfs_limits()` স্পষ্ট বলে: blob ছাড়া `install.wim` > ৪ GiB-এর স্টিক বুট করবে না; `bootloader_present == false`। blob-টি ESP-তে `\EFI\BOOT\BOOTX64.EFI` হিসেবে কপি করতে হবে। |
| BIOS — Syslinux / GRUB / MS-DOS | ⚠️ pure logic আছে (`get_syslinux_version`, `check_bootsect`, `reset_adv`, sector map), কিন্তু embedded `ldlinux.sys` / `ldlinux.bss` বাইনারি নেই |

## ২. Payload bundle — যা আছে, যা নেই

- `payload.rs`-এ bundle ফরম্যাট + registry আছে: Syslinux v4/v6 সেটের ফাইলের তালিকা (`ldlinux.sys`, `ldlinux.bss`, `ldlinux.c32`) আর উৎসের URL (kernel.org Syslinux archive) নথিভুক্ত।
- **বাইনারি কোথা থেকে আসবে, সিদ্ধান্ত এখনো বাকি:** Rufus রিসোর্স থেকে GPL অনুযায়ী নেওয়া হবে, নাকি Syslinux অফিসিয়াল বিল্ড থেকে — এটা v1.0-এর আগের সিদ্ধান্ত। বাইনারি ছাড়া আসল Syslinux ইনস্টল সম্ভব নয়; শুধু logic port করা আছে।
- `uefi-ntfs.img`-এর ক্ষেত্রেও একই প্রশ্ন: Rufus-এর `uefi-ntfs.img` (GPLv3, Rufus রিসোর্স) ১:১ port-এর অংশ হিসেবে বান্ডল করা হবে কিনা, আর লাইসেন্স attribution কীভাবে থাকবে।

## ৩. বাকি (অগ্রাধিকারসহ)

1. **P1 — `uefi-ntfs.img` blob-এর উৎস সিদ্ধান্ত + বান্ডল করা** (নইলে UEFI:NTFS পথ বুট করবে না)।
2. **P1 — ldlinux payload-এর উৎস সিদ্ধান্ত** (নইলে BIOS Syslinux পথ কাজ করবে না)।
3. GRUB পথের অবস্থা যাচাই (এই run-এ করা হয়নি)।
