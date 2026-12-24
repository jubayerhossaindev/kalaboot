# Agent 6 — Firmware: UEFI/BIOS যাচাই (ফার্মওয়্যার)

**তারিখ:** 2026-12-24 · **Group 1** · কোড: `crates/kalaboot-core/src/secureboot.rs`
(১৪৪৯ লাইন), `src/net.rs` (DBX আপডেট), `src/drive_ext.rs` (ESP খোঁজা)

## ১. যা আছে — যাচাই করা হয়েছে

### Secure Boot revocation (`secureboot.rs`, Rufus `secureboot.c`-এর পোর্ট)
| Rufus ফাংশন | KalaBoot | অবস্থা |
|---|---|---|
| `pe256` / `efi_image_parse` | `pe256`, `efi_image_parse` | ✅ PE হ্যাশ, image region পার্স |
| `IsRevokedByDbx` | `parse_dbx`, `is_revoked_by_dbx` | ✅ DBX blob পার্স + হ্যাশ মেলানো |
| `IsRevokedBySsp` | `is_bootloader_revoked` (SSP হ্যাশ তালিকা) | ✅ |
| `IsRevokedBySbat` | `parse_sbat_level`, `is_revoked_by_sbat` | ✅ SBAT লেভেল এন্ট্রি |
| `IsRevokedBySvn` | `is_revoked_by_svn` | ✅ |
| `IsRevokedByCert` | `is_revoked_by_cert`, `parse_thumbprints` | ✅ thumbprint মেলানো |
| `IsBootloaderRevoked` | `is_bootloader_revoked` → `(Revocation, bool)` | ✅ ৯টি outcome: Unsigned / NotRevoked / Dbx / Ssp / Sbat / Svn / Cert / Invalid / HashError; `CA 2023`-signed ফ্ল্যাগ |
| `IsSignedBySecureBootAuthority` | `is_signed_by_secure_boot_authority` | ✅ |
| `machine_to_arch` | `machine_to_arch` | ✅ x86_64 / ARM64 ইত্যাদি |
| `UseLocalDbx` | `use_local_dbx` | ⚠️ **stub — সবসময় `false`** (নিচে দেখুন) |

Crash-safety টেস্টে যাচাই: garbage PE (৫১২ বাইট `0x00`) →
`(Revocation::Invalid, false)`, panic নয়।

### DBX আপডেট (`net.rs`)
- `dbx_should_download(server, embedded, stored)` — টাইমস্ট্যাম্প
  তুলনা করে নতুন DBX ডাউনলোড করবে কিনা সিদ্ধান্ত নেয়।
- `use_local_dbx(stored, embedded)` (net.rs:362) — স্থানীয় DBX
  নতুন হলে সেটা ব্যবহারের সিদ্ধান্ত (secureboot.rs-এর stub থেকে আলাদা)।

### ESP / firmware লক্ষ্য খোঁজা (`drive_ext.rs`)
- `find_esp_offset_gpt` / `find_esp_offset_mbr` — EFI System
  Partition-এর অফসেট খোঁজা।
- `toggle_esp_in_gpt_entries` / `toggle_esp_in_mbr` — ESP ফ্ল্যাগ
  টগল করা।
- `plan_partitions` — UEFI:NTFS অতিরিক্ত পার্টিশনসহ লেআউট পরিকল্পনা।

## ২. ফাঁক (gap) — সৎ তালিকা

1. **`use_local_dbx` stub:** secureboot.rs-এ সবসময় `false` —
   "this crate has no app-data directory"। অর্থাৎ ডাউনলোড করা নতুন
   DBX স্থানীয়ভাবে ব্যবহারের পথ এখনো জোড়া হয়নি। net.rs-এর
   সিদ্ধান্ত-ফাংশন আছে, কিন্তু blob সংরক্ষণ/লোডের জায়গা নেই।
2. **Live firmware variable পড়া নেই:** Windows-এ
   `GetFirmwareEnvironmentVariable` দিয়ে `SecureBoot`, `SetupMode`,
   `PK/KEK/db/dbx` পড়া — Rufus যেভাবে বর্তমান Secure Boot অবস্থা
   জানায় — KalaBoot-এ এখনো নেই। তাই "এই PC-তে Secure Boot চালু
   আছে কিনা" বলা যায় না।
3. **UEFI vs BIOS নির্ণয় (host):** টার্গেট USB-র জন্য GPT/UEFI
   বনাম MBR/BIOS সিদ্ধান্ত ISO থেকে নেওয়া হয়; host PC-র firmware
   মোড (UEFI না Legacy BIOS) জানার কোড নেই।
4. **DBX blob বান্ডল নেই:** embedded `dbx_*.bin` Rufus-এর মতো
   KalaBoot-এ নেই — revocation যাচাই করতে caller-কে blob দিতে হয়।
5. **CSM (Compatibility Support Module) সনাক্তকরণ নেই** — Target
   system "UEFI (non-CSM)" লেখা হয়, কিন্তু host-এ CSM চালু আছে
   কিনা যাচাই হয় না।

## ৩. Design — পরের ধাপে যা করতে হবে

```
host firmware detect (Windows: GetFirmwareEnvironmentVariable "SecureBoot")
        │
        ├─ SecureBoot=1, SetupMode=0  →  "Secure Boot চালু — স্বাক্ষরিত bootloader লাগবে"
        ├─ SecureBoot=0               →  "Secure Boot বন্ধ — যেকোনো bootloader চলবে"
        └─ পড়া যায় না (Linux/VM)    →  "অজানা — অনুমান নয়, 'জানা যায়নি' দেখাও"
                │
                ▼
is_bootloader_revoked(pe, inputs)   ←  DBX blob: embedded → local → downloaded
        │
        ├─ Revoked (Dbx/Ssp/Sbat/Svn/Cert) → ❌ লেখা বন্ধ + কারণ দেখাও
        ├─ Unsigned                         → ⚠️ সতর্কতা (Secure Boot চালু থাকলে বুট হবে না)
        └─ NotRevoked                       → ✅ এগোনো যাবে
```

**নিয়ম:** firmware সম্পর্কে যা জানা যায় না, তা অনুমান করা যাবে না —
UI-তে "জানা যায়নি" দেখাতে হবে, ভুল তথ্য নয়। কোনো firmware সেটিং
পরিবর্তন করা যাবে না (শুধু পড়া)।
