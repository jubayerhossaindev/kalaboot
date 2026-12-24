# Agent 1 — Secure Boot যাচাই (dbx / SBAT)

**তারিখ:** 2026-12-24 · **Group 4** · **স্কোপ:** `crates/kalaboot-core/src/secureboot.rs` (1449 লাইন, pure `std`, কোনো dependency নেই)

## যাচাই করা হয়েছে

| Rufus (`hash.c`) ফাংশন | KalaBoot | অবস্থা |
|---|---|---|
| `efi_image_parse`, `PE256Buffer` | `efi_image_parse`, `pe256` | ✅ পোর্ট আছে; NIST ভেক্টর টেস্ট (`""`, `"abc"`) পাস |
| `IsRevokedByDbx` | `is_revoked_by_dbx` / `parse_dbx` | ⚠️ শুধু **প্রথম** signature list (নিচে দেখুন) |
| `IsRevokedBySbat` | `is_revoked_by_sbat` | ✅ SBAT section পার্স + version তুলনা, টেস্ট আছে |
| `IsRevokedBySvn` | `is_revoked_by_svn` | ✅ resource থেকে SVN, টেস্ট আছে |
| `IsRevokedByCert` | `is_revoked_by_cert` | ✅ SHA-1 thumbprint তালিকা |
| `IsSignedBySecureBootAuthority` | `is_signed_by_secure_boot_authority` | ✅ minimal DER পার্সিং |
| `IsBootloaderRevoked` | `is_bootloader_revoked` | ✅ সিদ্ধান্ত ক্রম DBX → SSP → SBAT → SVN → Cert, `CA_2023_SIGNED` (0x100) ফ্ল্যাগ |
| `UseLocalDbx` | `use_local_dbx` | ⚠️ **স্টাব — সবসময় `false`** |
| `MachineToArch` | `machine_to_arch` | ✅ x86_64 / x86_32 / ARM64 |

## ফাঁক ১ (গুরুত্বপূর্ণ): DBX শুধু প্রথম signature list পড়ে

`parse_dbx` (লাইন 568–608) প্রথম `EFI_SIGNATURE_LIST`-এর পর থেমে যায় — Rufus-এর C কোডের মতোই। বাস্তব `dbx_*.bin`-এ একাধিক list থাকতে পারে (SHA-256 list, তারপর X.509 list ইত্যাদি)। দ্বিতীয় list-এ থাকা revoked hash তাই **"not revoked"** বলে রিপোর্ট হবে — এটি নিরাপত্তা-সংবেদনশীল false negative।

**প্রমাণ (নতুন টেস্ট):** `secureboot::tests::dbx_second_signature_list_is_not_seen_known_gap` — দ্বিতীয় list-এ hash থাকলেও `is_revoked_by_dbx` `false` দেয়; টেস্টটি এই আচরণ lock-in করে যাতে ফাঁকটি চোখের আড়াল না হয়।

**ঠিক করার পথ:** `parse_dbx`-কে `list_size` ধরে পরের list-এ এগিয়ে সব SHA-256 list ঘুরতে হবে; X.509 list এলে cert thumbprint হিসেবে ধরতে হবে। 1:1 fidelity-র সাথে সাংঘর্ষিক নয় — Rufus-ও একই সীমা রাখে, কিন্তু KalaBoot-এর দাবি "Rufus-এর সমস্যা থাকবে না", তাই এটি v1.0-র আগে ঠিক করা উচিত।

## ফাঁক ২: `use_local_dbx` স্টাব

স্থানীয় (নতুন) DBX ফাইল কখনো পড়া হয় না; embedded blob-ই একমাত্র উৎস। ফলে Microsoft-এর নতুন DBX আপডেট ব্যবহারকারী পায় না যতক্ষণ না KalaBoot-এর নতুন release আসে। ঠিক করতে হলে app-data ডিরেক্টরি (`%LOCALAPPDATA%\KalaBoot\dbx_<arch>.bin`) থেকে পড়ার পথ `kalaboot-windows`-এ যোগ করতে হবে — core-এ ডিরেক্টরি জানা নেই, তাই stub-টি core-এ থাকা যুক্তিসঙ্গত, কিন্তু caller-কে blob সরবরাহ করতে হবে।

## ফাঁক ৩: unsigned PE কখনো revocation চেক পায় না

`is_bootloader_revoked` স্বাক্ষরহীন PE-কে `Unsigned` দিয়ে ফেরে, SBAT/DBX চেক না করেই — Rufus-এর মতোই। এটা সঠিক আচরণ (unsigned bootloader Secure Boot-এ চলেই না), তবে UI-তে "Unsigned" আর "NotRevoked" আলাদা করে দেখাতে হবে, নইলে ব্যবহারকারী ভাববে যাচাই হয়েছে।

## নিরাপত্তা-ইতিবাচক দিক

- সব পার্সিং bounds-checked (`le_u32` স্লাইস, `entry + sig_size > len` হলে break); `unwrap()` শুধু `try_into` যেখানে দৈর্ঘ্য আগেই যাচাই করা হয়েছে।
- SHA-256/SHA-1 inline implementation, NIST টেস্ট ভেক্টর আছে।
- `pe256` 512 বাইটের কম / অতিরিক্ত বড় PE প্রত্যাখ্যান করে।

## বাকি

1. Multi-list DBX walk (ফাঁক ১) — v1.0 blocker হিসেবে চিহ্নিত।
2. Local DBX লোডার (Windows app স্তরে)।
3. বাস্তব `dbx_*.bin` + বাস্তব স্বাক্ষরিত `bootx64.efi` দিয়ে integration test (এখন শুধু synthetic PE)।
