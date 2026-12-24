# Agent 6 — Firmware (ফার্মওয়্যার / Secure Boot revocation)

> Group 1 · ১০০-agent run · ২০২৬-১২-২৪ · কোড: `crates/kalaboot-core/src/secureboot.rs`, `src/net.rs` (শুধু পড়া হয়েছে, এডিট নয়)

## ১. আগের run-এর দাবি যাচাই — দুটি সংশোধন

| আগের দাবি | এই run-এর যাচাই |
|---|---|
| "`use_local_dbx` stub" | **ভুল — stub নয়।** `net.rs:362` আসল যুক্তি: `stored_timestamp > embedded_timestamp` (Rufus `UseLocalDbx`-এর ১:১ port)। Stub যা নেই তা হলো: ডাউনলোড করা DBX ফাইলটি ডিস্কে কোথায় রাখা হবে, আর embedded DBX-এর timestamp কোথা থেকে আসবে — সেই সংরক্ষণের জায়গা এখনো ঠিক হয়নি। |
| "DBX শুধু প্রথম signature list পড়ে" (Group 4-এর দাবি) | **`parse_dbx` সব list পড়ে — কোডে যাচাই করা হয়েছে** (`secureboot.rs:603`: `while off + 28 <= dbx.len()` দিয়ে প্রতিটা `EFI_SIGNATURE_LIST` walk করে, SHA-256 list থেকে hash সংগ্রহ করে)। Group 4-এর regression টেস্টটি কোন ফাংশনে ফেল করেছিল, তা এই run-এ পুনরায় যাচাই হয়নি — `is_bootloader_revoked`-এর ভেতরে DBX hash মেলানোর পথটি আলাদাভাবে যাচাই বাকি। এই দুই দাবির মধ্যে অমিল থাকলে সেটা পরের agent-কে মেলাতে হবে। |

## ২. যা আছে (যাচাই করা)

- `parse_dbx` — EFI_TIME + AuthInfo খুলে সব signature list walk; খারাপ আকারে `None`।
- `is_bootloader_revoked` — garbage PE-তে `(Invalid, false)`, panic নয় (crash_safety টেস্ট)।
- `dbx_update_available` / `dbx_local_filename` (`dbx_<arch>.bin`) / `dbx_should_download` — timestamp-ভিত্তিক সিদ্ধান্ত।
- SBAT / revoked cert / SSP hash ইনপুট `RevocationInputs`-এ আছে।

## ৩. বাকি

- [ ] Group 4-এর "প্রথম list-ই শুধু" দাবি বনাম `parse_dbx`-এর multi-list walk — কোনটা সত্য, একটি টেস্ট দিয়ে মীমাংসা করা।
- [ ] Live firmware variable পড়া (UEFI `dbx` variable) — Windows-এ যাচাই বাকি।
- [ ] ডাউনলোড করা DBX blob-এর সংরক্ষণের জায়গা ঠিক করা (settings/uninstaller-এর সঙ্গে মিলিয়ে)।
