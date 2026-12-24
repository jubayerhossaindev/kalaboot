# Agent 11 — Secure Boot

**তারিখ:** 2026-12-24 · **Group 2 (100-agent run)** · **বাজেট: ০**

## P0 ফিক্স — DBX multi-list walk শক্ত করা

Group 4 দেখিয়েছিল `parse_dbx` সব list পড়ে (C কোড শুধু প্রথমটি পড়তো) —
কিন্তু একটি দুর্বলতা ছিল: **যেকোনো malformed list-এ `return None` হতো**,
ফলে একটি ভাঙা trailing list আগের list-এর revoked hash-গুলো মুছে দিতো
(`is_revoked_by_dbx` → `false`)।

### করা হয়েছে (`crates/kalaboot-core/src/secureboot.rs`)

- লুপের ভেতরের ৩টি `return None` → `break`: ভাঙা list-এ walk থামে,
  কিন্তু আগে সংগ্রহ করা hash-গুলো থাকে (revocation-এর জন্য fail-closed)।
- প্রথম list-ই ভাঙা হলে এখনো `None` ফেরে (আগের আচরণ অপরিবর্তিত)।
- Stale doc ঠিক করা হয়েছে: `DbxInfo`-তে "first signature list only"
  লেখা ছিল — এখন "every SHA-256 signature list"।
- `use_local_dbx` + `dbx_timestamp` আগের মতোই আছে (টেস্ট পাস)।

### নতুন টেস্ট (৩টি, সব পাস)

- `dbx_x509_list_between_sha256_lists_is_skipped` — SHA-256, X.509,
  SHA-256 ক্রমে দুটি SHA-256 list-এর hash-ই পাওয়া যায়, X.509 entry
  hash হিসেবে ধরা হয় না।
- `dbx_malformed_trailing_list_keeps_earlier_hashes` — `list_size =
  0xFFFFFFFF` trailing list-এর পরেও প্রথম hash revoked থাকে; প্রথম
  list ভাঙা হলে `None`।
- `sha1_incremental_matches_one_shot` — FIPS 180-1 vector + chunk-ভিত্তিক
  feeding (দেখুন Agent 13-এর incremental SHA-1)।

## যাচাই

- `cargo test -p kalaboot-core --lib secureboot` — **১৬ পাস, ০ ফেল**
  (আগের ১৩টি + নতুন ৩টি)।
- `is_bootloader_revoked` (DBX + SBAT + SVN + cert) — আগের টেস্টগুলো পাস।

## বাকি

1. Live firmware variable (`dbx` EFI variable) পড়া — এখনো নেই; শুধু
   local/embedded blob যাচাই হয়।
2. আসল Microsoft `dbx_x64.bin` দিয়ে যাচাই (real blob নেই)।
3. `use_local_dbx`-এর local ফাইল ডাউনলোড/আপডেট পথ — `net.rs`-এর কাজ।
