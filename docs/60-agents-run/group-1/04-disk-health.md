# Agent 4 — Disk Health (ডিস্ক হেলথ যাচাই)

**তারিখ:** 2026-12-24 · **Group 1** · কোড: `crates/kalaboot-core/src/smart.rs`,
`crates/kalaboot-core/src/badblocks.rs`

## ১. যা আছে — যাচাই করা হয়েছে

### S.M.A.R.T. (`smart.rs`, ৫৫০ লাইন, Rufus `smart.c`/`smart.h`-এর পোর্ট)
| Rufus ফাংশন | KalaBoot | অবস্থা |
|---|---|---|
| `ScsiPassthroughDirect` / `SatAtaPassthrough` / USB bridge passthrough (JMicron, Prolific, SunPlus, Cypress) | `BridgeKind`, `build_sat_cdb12`, `AtaPassthroughCmd` | CDB গঠন পোর্ট করা; আসল `DeviceIoControl` Windows-only, Linux-এ নেই |
| `GetAtaDirection` | `get_ata_direction` | ✅ সম্পূর্ণ |
| `SptStrerr` | `spt_strerr` | ✅ সম্পূর্ণ |
| `Identify` | `parse_identify` (৫১২ বাইট) | ✅ serial/firmware/model, SMART সমর্থন, rotation rate, fixed ফ্ল্যাগ |
| SMART attribute/threshold parse | `parse_smart_attributes`, `parse_smart_thresholds` | ✅ (নতুন টেস্টে যাচাই — threshold বাইট অফসেট +৩) |
| SMART মূল্যায়ন | `failing_attributes` | ✅ threshold ≠ 0 ও current ≤ threshold হলে failing |
| `IsHDD` | `is_hdd` / `is_hdd_score` | ✅ হিউরিস্টিক স্কোর |
| SMART attribute নাম | `smart_attribute_name` | ✅ smartmontools টেবিলের সাবসেট |

**গুরুত্বপূর্ণ সীমা:** S.M.A.R.T. মূলত HDD/SSD (ATA/SATA) প্রযুক্তি।
বেশিরভাগ USB ফ্ল্যাশ স্টিকে ATA passthrough কাজ করে না — bridge
চিপের উপর নির্ভর করে। তাই KalaBoot-এ S.M.A.R.T. **সহায়ক** তথ্য,
সিদ্ধান্তের ভিত্তি নয়।

### Bad-block check (`badblocks.rs`, ২৭৬ লাইন, FR-21)
- পদ্ধতি: পুরো টার্গেটে deterministic xorshift প্যাটার্ন লিখে পড়ে
  মেলানো; মিল না-মেলা রেঞ্জ `(offset, length)` হিসেবে `BadBlockReport`-এ।
- পাস: ১/২/৪ (GUI অপশন); প্রতিটা chunk-এর পর progress + cancel চেক।
- `is_clean()` / `bad_bytes()` হেল্পার আছে।
- **নীতি:** bad block পাওয়া গেলে লেখা চলবে না — caller-কে abort
  করতে হবে ("never write onto a failing stick")।
- টেস্ট শুধু temp ফাইলে (disk-name test hook)।

## ২. Bad-block রিপোর্টের বিশ্লেষণ

`BadBlockReport { bytes_checked, passes, bad_ranges }`:
- `bad_ranges` খালি = clean। একটি রেঞ্জও থাকলে ডিস্ক প্রত্যাখ্যান।
- রিপোর্টে **কোন** রেঞ্জ খারাপ তা থাকে, কিন্তু **কেন** (wear-out vs
  manufacturing defect) তা বলা যায় না — S.M.A.R.T.-এর
  Reallocated Sector Count (attr 5), Current Pending Sector (197),
  Uncorrectable (198) মিলিয়ে দেখলে কারণ অনুমান করা যায়।
- প্যাটার্নটি পুরো ডিস্ক overwrite করে (destructive) — লেখার আগে
  চালানোই ঠিক, কারণ টার্গেট মুছে যাবেই।

## ৩. ফাঁক (gap) — সৎ তালিকা

1. **S.M.A.R.T. live read নেই:** `DeviceIoControl` কল Windows-এও
   এখনো বাস্তবায়িত নয় — শুধু pure parser আছে। Windows-এ
   `IOCTL_SCSI_PASS_THROUGH_DIRECT` বাস্তবায়ন বাকি।
2. **USB ফ্ল্যাশের health:** ফ্ল্যাশ স্টিকে S.M.A.R.T. প্রায়ই
   অনুপস্থিত; সেক্ষেত্রে একমাত্র ভরসা bad-block check + speed test
   (Agent 5)। GUI-তে "S.M.A.R.T. উপলব্ধ নয়" স্পষ্ট জানাতে হবে।
3. **Bad-block check GUI-তে যুক্ত কিনা** — `kalaboot-windows` app.rs-এ
   চেকবক্স আছে (i18n: "Check device for bad blocks"), কিন্তু লেখার
   আগে `check_bad_blocks` কল হয় কিনা এই run-এ যাচাই করা হয়নি।
4. **S.M.A.R.T. + bad-block সমন্বিত সিদ্ধান্ত নেই:** দুটি রিপোর্ট
   একত্র করে "এই স্টিক ব্যবহার করবেন না" সিদ্ধান্ত দেওয়ার
   `DiskHealthReport` টাইপ নেই — পরের ধাপে যোগ করার প্রস্তাব।
5. **NVMe health** (NVMe SMART log) একদম নেই — Rufus-এও নেই;
   USB টুলের স্কোপের বাইরে বলে নোট করা হলো।

## ৪. প্রস্তাবিত health সিদ্ধান্ত-টেবিল (পরের ধাপের design)

| S.M.A.R.T. | Bad-block | Speed (Agent 5) | সিদ্ধান্ত |
|---|---|---|---|
| failing attr আছে | — | — | ❌ প্রত্যাখ্যান |
| উপলব্ধ নয় | খারাপ রেঞ্জ আছে | — | ❌ প্রত্যাখ্যান |
| OK / উপলব্ধ নয় | clean | < 1 MiB/s লেখা | ⚠️ সতর্কতা + bad-block পুনরায় |
| OK / উপলব্ধ নয় | clean | ≥ 5 MiB/s | ✅ লেখা যাবে |
