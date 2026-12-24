# Agent 8 — Compatibility Matrix (Windows 8 / 10 / 11, UEFI / BIOS)

> Group 2 · 2026-12-24 · KalaBoot

## ১. Host OS (KalaBoot চালানোর জন্য)

| OS | অবস্থা | নোট |
|---|---|---|
| Windows 11 (21H2–25H2) | ✅ সমর্থিত (প্রধান) | সব feature; WUE bypass সহ |
| Windows 10 (1809–22H2) | ✅ সমর্থিত | সব feature |
| Windows 8 / 8.1 | ✅ সমর্থিত (ন্যূনতম) | Rufus-এর মতোই ন্যূনতম Windows 8; কিছু নতুন API অনুপস্থিত থাকতে পারে — fallback আছে |
| Windows 7 | ❌ নয় | Rufus-ও নতুন version-এ Win7 ছেড়েছে; KalaBoot v1.0-তে নয় |
| Windows Server 2016+ | ⚠️ পরীক্ষিত নয় | কাজ করার কথা, তবে আনুষ্ঠানিকভাবে নয় |
| macOS / Linux | ❌ v1.0-তে নয় | পরে আসবে |

## ২. Target system (USB দিয়ে যা boot হবে)

| Target | Partition | File system | নোট |
|---|---|---|---|
| UEFI (non-CSM) | GPT | FAT32 (বা NTFS, UEFI:NTFS-সহ) | ডিফল্ট; Windows 11-এর জন্য এটাই |
| UEFI + CSM / Legacy BIOS | MBR | NTFS / FAT32 | পুরোনো PC-র জন্য |
| BIOS only | MBR | NTFS / FAT32 | auto-detect: ISO দেখে ঠিক হয় |
| ARM64 UEFI | GPT | FAT32 | Windows 11 ARM64 ISO-র জন্য |

Auto নিয়ম (core `state` test-এ যাচাই করা): Windows ISO + UEFI →
GPT/FAT32 (ISO mode) বা GPT/NTFS (DD mode); BIOS-only হলে MBR।

## ৩. ISO সামঞ্জস্য

| ISO | Mode | অবস্থা |
|---|---|---|
| Windows 11 (23H2/24H2/25H2) | ISO (+WUE bypass) | ✅ |
| Windows 10 (22H2) | ISO | ✅ |
| Windows 8.1 | ISO | ✅ |
| Ubuntu 22.04/24.04 LTS | ISO / DD | ✅ |
| Debian 12 | ISO / DD | ✅ |
| Fedora 40+ | DD | ✅ |
| Arch Linux | DD | ✅ |

## ৪. যাচাই পদ্ধতি

- Matrix-এর প্রতিটি ঘর: VM-এ (Hyper-V/VirtualBox, free) boot test —
  UEFI VM + BIOS VM দুটোতেই।
- Real hardware test: শুধু test PC/USB-তে, host disk কখনোই নয়।
- প্রতিটি release-এর আগে matrix-এর ✅ ঘরগুলো আবার চালানো (Agent 7-এর
  regression plan-এর অংশ)।

## ৫. জানা সীমা

- Windows 11 24H2+ CPU শর্ত (POPCNT/SSE4.2) bypass করা যায় না —
  পুরোনো CPU-তে 24H2+ ইনস্টল হবে না, KalaBoot যত bypass-ই দিক।
- Secure Boot on থাকলে স্বাক্ষরবিহীন bootloader (কিছু Linux ISO) boot
  নাও হতে পারে — Secure Boot off করতে হবে।
- 4 GB-এর বেশি একক ফাইল (install.wim) FAT32-তে যায় না — NTFS +
  UEFI:NTFS ব্যবহার হয়।
