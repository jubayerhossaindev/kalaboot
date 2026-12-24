# Agent 19 — Rust Core — যাচাই নোট

**তারিখ:** 2026-12-24
**দায়িত্ব:** `kalaboot-core`-এ GUI dependency নেই, core API সম্পূর্ণ কি না।

## যাচাই

- **Core-এ কোনো GUI dependency নেই — নিশ্চিত:**
  - `crates/kalaboot-core/Cargo.toml`-এর dependency: `thiserror`, `sha2`, `flate2`, `rsa` + Unix-এ `libc` + Windows-এ `windows` crate (Win32 API — DeviceAndDriverInstallation, USB, Storage, Registry, COM, VDS ইত্যাদি)। কোনো egui/iced/slint/tauri/web UI নেই।
  - `crates/kalaboot-core/src/`-এ `CreateWindow`/`ShowWindow`/`MessageBox`-এর কোনো ব্যবহার নেই (grep করে যাচাই) — `windows` crate-র `Win32_UI` feature থাকলেও তা API surface মাত্র, window তৈরি করে না।
  - `lib.rs`-এ কোনো `gui` উল্লেখ নেই।
- **Core API (lib.rs re-export):** ৩৮টি `pub mod` + re-export — `list_disks`, `is_safe_target`, `analyse_iso`, `list_iso_files`, `checksums_file`, `sha256_file`, `md5/sha1/sha512_file`, `write_dd`, `write_iso_mode`, `verify_after_write`, `check_bad_blocks`, `format_ntfs_os`, `build_autounattend_xml`, `wue_inject_files`, `save_log`, `settings_path`, `Settings`, `ThemeMode`, `require_elevation_for_disk`, `Progress` ইত্যাদি — PRD-র FR-02–FR-21, FR-23–FR-34-এর মূল API সব আছে।
- **Test:** core lib ৩২৩ পাস (unit) + integration ২৩ পাস (core_api ৩, crash_safety ৪, filesystem ৫, fixtures ৬, partition ৫) — মোট core ৩৪৬।
- **Test fixture:** `tests/fixtures/`-এ Windows-UEFI-BIOS ISO, Linux-UEFI-only ISO, non-bootable, bad-magic, truncated ISO + blank image + MANIFEST — parser-এর crash-safety test আছে।

## ফাঁক / বাকি

- **Dead code:** port করা API-র একটা অংশ এখনো কোনো flow থেকে ডাকা হয় না (clippy dead_code warning, audit-এ 152 warning) — core API-র ব্যবহার (call graph) যাচাই বাকি।
- **Windows-only পথ Linux-এ যাচাই হয়নি:** disk enumeration, format, DD write-এর আসল behaviour শুধু Windows-এ যাচাই করা যাবে।
- **Fuzzing বাকি (Phase 66):** fixture-ভিত্তিক crash test আছে, কিন্তু fuzzing হয়নি।
