# Agent 18 — Architect — যাচাই নোট

**তারিখ:** 2026-12-24
**দায়িত্ব:** Workspace architecture — layering, dependency দিক, shared core।

## যাচাই

- **তিন স্তর, এক দিক:**
  - `kalaboot-core` — platform-agnostic core (disk, ISO, hash, format, write, verify, NTFS, WUE, badblocks, log, settings) — কোনো GUI dependency নেই (Agent 19)।
  - `kalaboot-cli` — `kalaboot-core`-এর ওপর thin shell (clap + core মাত্র)।
  - `kalaboot-windows` — native Win32 GUI shell, `kalaboot-core`-এর ওপর; core-র contract অনুযায়ী code করে (Cargo.toml-এর comment-এ লেখা)।
- **Dependency দিক সঠিক:** CLI → core; windows → core; core → কারও ওপর নয় (শুধু crate: thiserror, sha2, flate2, rsa + Windows-এ `windows` crate)।
- **Safety-র একটাই gate:** `is_safe_target` — lib.rs-এর doc-এ লেখা, `write_dd` ও `write_iso_mode` দুটোতেই বাধ্যতামূলক — একটাই safety module (risk R7-এর উত্তর)।
- **Port layering:** Rufus-এর layered নকশা (UI → core → drive → format → ISO → bootloader) KalaBoot-এ core/windows ভাগে মিলেছে; Rufus-এর 30টি `.c` ফাইলের প্রতিটার সমতুল্য আছে (Agent 16)।
- **Cross-platform নকশা:** shared Rust core একটাই; Windows প্রথমে, macOS/Linux পরে (Phase 85–89) — core-র Windows-only অংশ `cfg(windows)` guard-এ, Linux-এ একই signature-এ platform gate।

## ফাঁক / বাকি

- **NTFS split chain বাঁধা নেই:** split → OS format → ISO copy — তিন ধাপের সংযোগ কোনো এক জায়গায় বাঁধা নেই (Agent 15) — architecture-স্তরে এই chain-এর owner ঠিক করতে হবে (Phase 59)।
- **Settings-এর জায়গা (F-12):** `settings.rs` আছে, কিন্তু portable `.ini` না registry — সিদ্ধান্ত হয়নি।
- **Update/telemetry (F-11):** architecture-এ এগুলোর জায়গা ঠিক হয়নি — FR-41/FR-42 না Phase 74/75-এর নিজস্ব spec, Phase 14-এ সিদ্ধান্ত বাকি।
- **GUI framework সিদ্ধান্তের ডক নেই:** raw Win32 নেওয়া হয়েছে, কিন্তু Phase 32 spike-এর লিখিত সিদ্ধান্ত বাকি।
