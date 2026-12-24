# Agent 3 — Store / Website Listing Draft

> Group 2 · 2026-12-24 · KalaBoot · বাজেট ০

## ১. Short description (Microsoft Store / website hero)

**EN:** KalaBoot — Create a bootable USB drive in 3 clicks. Free, open
source (GPLv3), small and fast. Windows, Linux and more — UEFI & BIOS,
GPT & MBR, automatic.

**BN:** KalaBoot — ৩ ক্লিকে bootable USB বানান। সম্পূর্ণ ফ্রি, ওপেন সোর্স
(GPLv3), ছোট ও দ্রুত। Windows, Linux আরও অনেক কিছু — UEFI ও BIOS,
GPT ও MBR, সবকিছু স্বয়ংক্রিয়।

## ২. Long description (EN)

KalaBoot creates bootable USB drives from ISO images — the easy way.

- **3 clicks:** pick your USB drive, pick your ISO, press START.
- **Automatic:** GPT/MBR and UEFI/BIOS are detected for you.
- **Windows 11 ready:** optional bypasses for TPM, Secure Boot, RAM,
  Microsoft account, data collection and BitLocker auto-encryption —
  all opt-in, all clearly labelled. (Windows 11 24H2+ CPU requirements
  cannot be bypassed.)
- **Every ISO:** Windows 10/11, Ubuntu, Debian, Fedora, Arch and more —
  ISO mode or DD (raw image) mode.
- **Small and light:** native Rust, native GUI. No Electron, no 900 MB
  installer, no hundreds of MB of memory.
- **Safe:** the system disk can never be selected; every write is
  confirmed; SHA-256 verification for downloads.
- **Free forever:** GPLv3 open source. No ads, no bundleware, no account.

## ৩. Long description (BN — সংক্ষেপ)

KalaBoot দিয়ে ISO থেকে bootable USB বানান — সহজভাবে। ৩ ক্লিকেই শেষ।
GPT/MBR ও UEFI/BIOS স্বয়ংক্রিয়ভাবে শনাক্ত হয়। Windows 11-এর জন্য
ঐচ্ছিক bypass সুবিধা আছে। সম্পূর্ণ ফ্রি ও ওপেন সোর্স (GPLv3) — কোনো
বিজ্ঞাপন নেই, কোনো অ্যাকাউন্ট লাগে না।

## ৪. Screenshot list (Figma UI অনুযায়ী, 8টি)

1. Main window — drive + ISO selected, GPT/UEFI, NTFS (dark/black theme)
2. START pressed — progress 86%, MB/s, file copy detail
3. Windows User Experience (WUE) dialog — bypass options
4. ISO download dialog — Windows 11 edition/language selection
5. Log view — full operation log
6. White Mode (light theme) — একই window, WCAG contrast
7. DD mode warning dialog
8. Bad blocks check in progress

প্রতিটি screenshot-এর জন্য: 1920×1080, UI-র আসল অবস্থা (mock নয়),
বাংলা + ইংরেজি caption।

## ৫. Metadata

| ক্ষেত্র | মান |
|---|---|
| নাম | KalaBoot |
| ট্যাগলাইন | Bootable USB Creator |
| ক্যাটাগরি | Utilities / System Tools |
| বয়স রেটিং | Everyone |
| ভাষা | English, বাংলা + Rufus-এর সব locale |
| লাইসেন্স | GPLv3 |
| মূল্য | Free |
| ন্যূনতম OS | Windows 8 (দেখুন Agent 8 compatibility matrix) |
| ওয়েবসাইট | GitHub Pages (Agent 4) |
| সোর্স কোড | GitHub (GPLv3) |
| Keywords | bootable usb, iso to usb, windows 11 usb, rufus alternative, uefi, gpt |

## ৬. Store নীতি নোট

- Microsoft Store-এ প্রকাশ করতে developer account + signing লাগে —
  বাজেট ০ বলে v1.0-তে Store প্রকাশ **নয়**; প্রথমে GitHub Releases +
  website। Store-এর জন্য এই draft প্রস্তুত রাখা হলো।
- Store listing-এ "Rufus alternative" দাবি করা যাবে — কিন্তু Rufus-এর
  logo/trademark ব্যবহার করা যাবে না।
