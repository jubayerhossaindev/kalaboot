# Agent 4 — Disk Health (ডিস্ক হেলথ)

> Group 1 · ১০০-agent run · ২০২৬-১২-২৪ · কোড: `crates/kalaboot-core/src/smart.rs`, `src/badblocks.rs` · টেস্ট: `tests/crash_safety.rs` (নতুন টেস্ট ১টি)

## ১. আগের run-এর ভুল ধারণা সংশোধন — S.M.A.R.T. live read আসলে আছে

আগের রিপোর্টে লেখা ছিল "S.M.A.R.T. live read নেই — DeviceIoControl বাস্তবায়িত নয়"। এই run-এ কোড পড়ে দেখা গেল সেটা **ভুল**:

- **Windows:** `read_smart_data(handle)` (`smart.rs:1117`) আছে — `IOCTL_SCSI_PASS_THROUGH_DIRECT` পথে `ata_passthrough` দিয়ে IDENTIFY + SMART READ VALUES + READ THRESHOLDS পড়ে, সব USB bridge (SAT/JMicron/SunPlus/Cypress) চেষ্টা করে।
- **Linux:** `read_smart_data_linux(device_path)` (`smart.rs:1278`) আছে — SG_IO ioctl (`0x2285`) দিয়ে একই কাজ।
- **যাচাই (নতুন টেস্ট):** `smart_live_read_refuses_non_devices_without_panicking` — `/nonexistent/...` ও `/dev/null`-এ `Err` ফেরে, panic নয়। `/dev/null` খুলতে পারলেও কোনো bridge IDENTIFY-র উত্তর দেয় না, তাই `Err("no ATA passthrough bridge answered IDENTIFY")`।
- **সত্যিকারের সীমা:** live read-এর কোড আছে, কিন্তু **আসল ডিস্কে চালিয়ে যাচাই হয়নি** (এই VM-এ কোনো USB ডিস্ক নেই, Windows-এও চালানো হয়নি)। আর USB ফ্ল্যাশ স্টিকে ATA passthrough প্রায়ই কাজ করে না — bridge-নির্ভর।

## ২. S.M.A.R.T. মূল্যায়ন — যাচাই করা হয়েছে

| বৈশিষ্ট্য | অবস্থা |
|---|---|
| `parse_identify` (serial/firmware/model, SMART সমর্থন, rotation rate) | ✅ |
| `parse_smart_attributes` / `parse_smart_thresholds` / `failing_attributes` | ✅ (crash_safety টেস্টে threshold অফসেট যাচাই) |
| `SmartReadout::has_failing_attribute()` | ✅ |
| Attribute নাম টেবিল (`smart_attribute_name`) | ✅ নতুন টেস্ট: ৫ = `Reallocated_Sector_Ct`, ১৯৭ = `Current_Pending_Sector`, ১৯৮ = `Offline_Uncorrectable`, অজানা ID → `Unknown_Attribute`, panic নয় |
| NVMe health log | ❌ নেই — Rufus-এও নেই, স্কোপের বাইরে |

## ৩. সমন্বিত সিদ্ধান্ত-টেবিল (আগের run-এর প্রস্তাব, এখনো কোডে নেই)

| S.M.A.R.T. | Bad-block | Speed | সিদ্ধান্ত |
|---|---|---|---|
| failing attr আছে | — | — | ❌ প্রত্যাখ্যান |
| উপলব্ধ নয় | খারাপ রেঞ্জ আছে | — | ❌ প্রত্যাখ্যান |
| OK / উপলব্ধ নয় | clean | < 1 MiB/s লেখা | ⚠️ সতর্কতা + bad-block পুনরায় |
| OK / উপলব্ধ নয় | clean | ≥ 5 MiB/s | ✅ লেখা যাবে |

`DiskHealthReport` টাইপ (তিন রিপোর্ট একত্র করা) এখনো কোডে নেই — পরের ধাপের কাজ। `check_bad_blocks` (`badblocks.rs`) GUI-তে লেখার আগে ডাকা হয় কিনা, এই run-এও যাচাই হয়নি (`kalaboot-windows` এই run-এর স্কোপের বাইরে)।

## ৪. বাকি

- [ ] আসল USB ডিস্কে Windows + Linux-এ live S.M.A.R.T. read চালিয়ে যাচাই।
- [ ] `DiskHealthReport` টাইপ + GUI-তে "S.M.A.R.T. উপলব্ধ নয়" বার্তা।
- [ ] Bad-block check-এর GUI wiring যাচাই।
