# Agent 20 — CLI — যাচাই নোট

**তারিখ:** 2026-12-24
**দায়িত্ব:** CLI core-কেই ডাকে কি না — CLI-তে আলাদা লজিক নেই তো।

## যাচাই

- **CLI core-কেই ডাকে — নিশ্চিত:** `crates/kalaboot-cli/src/main.rs` — `use kalaboot_core::{analyse_iso, checksums_file, is_safe_target, list_disks, require_elevation_for_disk, sha256_file, verify_after_write, write_dd, write_iso_mode, Disk, IsoModeOptions, KalabootError, WriteMode}` — সব কাজ core API-তেই হয়।
- **CLI-র নিজের dependency:** `kalaboot-core` (path) + `clap` + `thiserror` — কোনো GUI, কোনো disk/ISO লজিক CLI-তে নেই।
- **৩টি subcommand:** `list` (disk তালিকা), `verify` (ISO analyse + ৪ checksum), `write` (DD বা ISO mode)।
- **Safety CLI-তেও বহাল:** `write`-এ `--yes` লাগে **আর** `is_safe_target` পাস করতে হয় — system disk ও non-removable disk `--yes` দিলেও লেখা হয় না (main.rs-এর doc-এ লেখা)।
- **Test:** CLI integration test ৫ পাস (`tests/cli.rs`, assert_cmd)।
- **M3 milestone-এর ভিত্তি:** "GUI ছাড়াই CLI দিয়ে পুরো write+verify চলে" — API-স্তরে সব আছে; আসল disk-এ write হয়নি (G46 বাকি)।

## ফাঁক / বাকি

- **CLI-তে progress/cancel-এর UX:** `Progress` core-তে আছে, কিন্তু CLI-তে progress দেখানোর wiring যাচাই হয়নি।
- **Windows-এ CLI চালানো হয়নি** — Linux-এ test পাস করেছে মাত্র।
- **CLI-র help/error বার্তা বাংলায় নেই** — Phase 69 i18n-এ (FR-40)।
