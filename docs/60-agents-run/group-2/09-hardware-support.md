# Agent 9 — সমর্থিত Hardware / USB তালিকা ও যাচাই পদ্ধতি

> Group 2 · 2026-12-24 · KalaBoot

## ১. ন্যূনতম প্রয়োজন

| জিনিস | ন্যূনতম |
|---|---|
| USB ড্রাইভ | ৮ GB (Windows 11-এর জন্য ৮ GB+; Linux-এর জন্য ৪ GB যথেষ্ট হতে পারে) |
| USB সংস্করণ | USB 2.0 (কাজ করে; USB 3.0+ সুপারিশ) |
| Host RAM | ৫১২ MB free (KalaBoot নিজে হালকা) |
| Host disk | ১০০ MB free (exe + temp) |
| ISO ফাইলের জন্য জায়গা | ISO-র আকারের সমান free space |

## ২. পরীক্ষিত / সুপারিশকৃত USB ড্রাইভ (সাধারণ, সহজলভ্য)

> নোট: নিচের তালিকা community-রিপোর্ট ও Rufus-এর পরিচিত সামঞ্জস্য
> থেকে নেওয়া সাধারণ নির্দেশিকা — প্রতিটি মডেল KalaBoot দিয়ে
> আলাদাভাবে পরীক্ষা করা হয়নি; যাচাই পদ্ধতি §৪ দেখুন।

| ধরণ | উদাহরণ | নোট |
|---|---|---|
| USB 3.0 flash | SanDisk Ultra, Kingston DataTraveler, Samsung Bar Plus | সবচেয়ে নির্ভরযোগ্য; দ্রুত লেখা |
| USB 2.0 flash | যেকোনো ব্র্যান্ড | ধীর, তবে কাজ করে |
| USB-C flash | SanDisk Ultra Dual, Samsung Duo Plus | USB-C পোর্টের PC-তে |
| USB HDD/SSD (external) | যেকোনো USB enclosure | কাজ করে, তবে "fixed disk" হিসেবে দেখাতে পারে — সতর্কতা দেখানো হয় |
| SD card + reader | microSD + USB reader | কাজ করে, তবে ধীর ও কম নির্ভরযোগ্য |

## ৩. যা সমর্থিত নয় / সতর্কতা

- **UASP-সমস্যাযুক্ত কিছু enclosure** — লেখার সময় disconnect হতে
  পারে; হলে অন্য পোর্ট/ড্রাইভ চেষ্টা করুন।
- **নকল/জাল USB** (আসল capacity-র চেয়ে বেশি দেখায়) — bad-blocks
  check ধরে ফেলবে; সস্তা অজানা ব্র্যান্ড এড়িয়ে চলুন।
- **Write-protected ড্রাইভ** — KalaBoot শনাক্ত করে জানাবে।
- **সিস্টেম ডিস্ক / internal SSD** — কখনোই target হিসেবে আসে না।

## ৪. যাচাই পদ্ধতি (ব্যবহারকারী ও tester-দের জন্য)

1. KalaBoot-এ ড্রাইভ বাছুন → **bad blocks check** চালান (৪ pass
   পর্যন্ত) — খারাপ সেক্টর ধরা পড়লে ড্রাইভটি বদলান।
2. ISO লিখুন → verify (SHA-256 / read-back) চালান।
3. Target PC-তে boot করে দেখুন (UEFI + BIOS দুটোতেই, যদি সম্ভব হয়)।
4. সমস্যা হলে GitHub issue-তে জানান: ড্রাইভের মডেল, capacity,
   USB version, log (Agent 6-এর template অনুযায়ী)।
5. Maintainer-রা রিপোর্ট পেলে §২-এর তালিকা হালনাগাদ করবেন।

## ৫. বাকি কাজ

- [ ] Community-রিপোর্ট সংগ্রহের পর §২-এর তালিকা "পরীক্ষিত" হিসেবে
      চিহ্নিত করা (এখনো কোনো hardware test run হয়নি)
- [ ] VM-এ virtual USB দিয়ে smoke test (real hardware নয়)
