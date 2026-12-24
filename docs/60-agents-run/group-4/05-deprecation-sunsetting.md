# Agent 5 — Deprecation & Sunsetting নীতি

**তারিখ:** 2026-12-24 · **Group 4** · **KalaBoot v1.0-র আগের নীতি (এখনো কোনো release নেই, তাই নীতি প্রস্তুতিমূলক)**

## নীতি (সংক্ষেপ)

| বিষয় | নিয়ম |
|---|---|
| Versioning | SemVer: `MAJOR.MINOR.PATCH`; breaking change মানেই MAJOR বাড়বে |
| Support window | প্রতিটা MINOR release-কে পরের **দুটি** MINOR release পর্যন্ত security fix দেওয়া হবে; তারপর EOL |
| Deprecation ঘোষণা | বাদ দেওয়ার **কমপক্ষে এক MINOR release আগে** release notes + UI log-এ সতর্কবার্তা; হঠাৎ করে কিছু বাদ দেওয়া যাবে না |
| সরানোর শর্ত | (ক) ঘোষণার পর এক MINOR পার হয়েছে, **এবং** (খ) বিকল্প পথ আছে ও ডক-এ লেখা আছে |
| Data loss নয় | কোনো deprecation ব্যবহারকারীর তৈরি করা bootable USB নষ্ট করবে না; পুরনো ISO ফরম্যাট সমর্থন হঠাৎ বন্ধ করা যাবে না |
| Windows সংস্করণ | Windows 10 1809+ সমর্থন; তার নিচের Windows বাদ দিতে হলে উপরের ঘোষণা-নিয়ম মানতে হবে |
| Update-check | EOL release ব্যবহারকারীকে update-check "আপনার সংস্করণ আর security fix পাবে না" জানাবে, জোর করে আপডেট করাবে না |
| GPLv3 | সোর্স সবসময় প্রকাশিত থাকবে; পুরনো tag-এর সোর্স মুছে ফেলা যাবে না (GitHub Releases-এ tag অপরিবর্তিত থাকবে) |

## কী বাদ দেওয়ার তালিকায় আছে (ভবিষ্যৎ)

- **MBR/BIOS-only পথ** — UEFI হার্ডওয়্যার সার্বজনীন হলে, তবে ঘোষণা দিয়ে।
- **FAT32-only UEFI:NTFS ছাড়া বড়-WIM পথ** — UEFI:NTFS স্থিতিশীল হলে।
- **32-bit (x86) build** — চাহিদা না থাকলে, এক MINOR আগে ঘোষণা দিয়ে।

## কী কখনো বাদ দেওয়া যাবে না

- DD mode (raw write) — KalaBoot-এর মূল কাজ।
- Verify-after-write।
- `is_safe_target` নিরাপত্তা গেট — এটা feature নয়, নিরাপত্তা; সরানো নিষিদ্ধ।

## বাকি

1. এই নীতি `docs/`-এর মূল release নীতিতে অন্তর্ভুক্ত করা (এখন শুধু এই ফাইলে)।
2. প্রথম release-এর সময় EOL তারিখ প্রকাশের পদ্ধতি ঠিক করা।
