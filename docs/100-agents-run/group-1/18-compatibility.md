# Agent 18 — Compatibility (সামঞ্জস্য)

> Group 1 · ১০০-agent run · ২০২৬-১২-২৪ · ভিত্তি: `docs/60-agents-run/group-2/08-compatibility-matrix.md`

## ১. এই run-এ যা হলো

আগের matrix যাচাই করা হয়েছে আর এই run-এর নতুন সিদ্ধান্তগুলো যোগ করা হয়েছে। **সবকিছুই এখনো Windows-এ যাচাই হয়নি** — এই matrix ডিজাইন/কোড-পড়ার ভিত্তিতে, live test নয়।

## ২. Host OS matrix (KalaBoot চালানো)

| Host | অবস্থা | মন্তব্য |
|---|---|---|
| Windows 11 | ✅ লক্ষ্য | dark title bar (build 1809+), TPM bypass ঐচ্ছিক |
| Windows 10 (build 10240+) | ✅ লক্ষ্য | `is_at_least_win10_build` কোডে আছে |
| Windows 8 / 8.1 | ⚠️ দাবি করা হয় (FAQ-এ "Windows 8 বা নতুন") | কোডে Windows 8-নির্দিষ্ট যাচাই এই run-এ খুঁজে পাওয়া যায়নি — live test বাকি |
| Windows 7 | ❌ নয় | সমর্থনের দাবি নেই |
| macOS / Linux | ❌ v1.0-তে নয় | পরে আসবে |

## ৩. Target matrix (কী বানানো যায়)

| Target | পার্টিশন | ফাইল সিস্টেম | অবস্থা |
|---|---|---|---|
| UEFI, ছোট ISO | GPT | FAT32 (native writer ✅) | ✅ কাজ করে |
| UEFI, `install.wim` > ৪ GiB | GPT (ESP + NTFS) | FAT32 ESP + NTFS (OS পথ) | ⚠️ লেআউট আছে, `uefi-ntfs.img` blob নেই |
| BIOS, Windows | MBR | NTFS (OS পথ) / FAT32 | ✅ লেআউট আছে |
| BIOS, Linux live | MBR | FAT32 | ⚠️ ldlinux payload নেই |
| UEFI, বড় ফাইল, exFAT | GPT | exFAT (OS পথ, এই run-এ সিদ্ধান্ত) | ⚠️ Windows-এ live যাচাই বাকি |

## ৪. ISO সামঞ্জস্য (এই run-এর আপডেট)

- Windows 10/11 ISO: FIDO পথে ডাউনলোড + SHA-256 যাচাই (resume নেই — Agent 11)।
- Linux ISO: DD mode / ISO mode — `analyse_iso` যাচাই করে; El Torito section-header পার্সের ফাঁক (Group 3) এখনো আছে।
- ৪K সেক্টর ডিস্ক: সব FS writer ৫১২ বাইট ধরে নেয় — সামঞ্জস্যের ফাঁক হিসেবে নথিভুক্ত।

## ৫. বাকি

- [ ] Windows 8.1-এ আসল চালানো, Windows 10/11-এ VM boot test।
- [ ] ৪K সেক্টর ডিস্কে যাচাই।
