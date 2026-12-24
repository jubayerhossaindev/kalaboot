# Agent 07 — Test Data

**তারিখ:** 2026-12-24 · **Group 2 (100-agent run)** · **বাজেট: ০**

## আগে ছিল

- `scripts/gen-test-fixtures.py` + ৬টি synthetic fixture +
  `crates/kalaboot-core/tests/fixtures.rs` (৬টি টেস্ট, সব পাস — Group 3)।
- `crates/kalaboot-core/tests/`-এ আরও স্যুট আছে (`partition.rs`,
  `filesystem.rs`, `crash_safety.rs` ইত্যাদি)।

## এই রানে যোগ হওয়া টেস্ট (সব `cargo test -p kalaboot-core --lib`-এ পাস)

| টেস্ট | ফাইল | কী ধরে |
|---|---|---|
| `dbx_x509_list_between_sha256_lists_is_skipped` | secureboot.rs | X.509 list-এর মাঝে থাকা SHA-256 list-ও পড়া হয় |
| `dbx_malformed_trailing_list_keeps_earlier_hashes` | secureboot.rs | ভাঙা trailing list আগের revoked hash মুছে না |
| `sha1_incremental_matches_one_shot` | secureboot.rs | FIPS 180-1 vector + ১/৭/৬৩/৬৪/৬৫/১০০০-বাইট chunk-এ একই digest |
| `zip_bomb_regression` | zip.rs | ৬৫ MiB bomb (৬৫ KiB-তে compress) → `TooLarge`; মিথ্যা header; stored entry cap |
| `chunk_layout_rejects_header_claimed_chunk_count` | wim.rs | ১০০-বাইট resource-এ ৩২৭৬৮ chunk দাবি → `BadResource` |

## নোট

- `zip_bomb_regression` প্রথমে ১১০ সেকেন্ড লাগতো (২০০ MiB, naive
  bit-by-bit CRC) — ৬৫ MiB + CRC 0 (refusal CRC চেকের আগেই হয়) দিয়ে
  **০.৬৬ সেকেন্ডে** নামানো হয়েছে।
- Fixture জেনারেটরে নতুন কিছু যোগ করা হয়নি — নতুন টেস্টগুলো
  in-memory fixture বানায়।

## বাকি

- আসল `dbx_x64.bin` (Microsoft-এর) দিয়ে multi-list walk যাচাই — real
  blob নেই, synthetic-ই ভরসা।
- আসল `install.wim`/`install.esd` দিয়ে apply টেস্ট — Windows ISO লাগবে।
