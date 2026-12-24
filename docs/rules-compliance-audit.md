# KalaBoot — Rules Compliance Audit (নিয়ম মানা যাচাই)

**তারিখ:** 2026-12-24
**কাজ:** Fix + DEDUP + Rules Compliance audit
**পরিধি:** `~/workspace/kalaboot/` — পুরো Cargo workspace (`kalaboot-core`,
`kalaboot-cli`, `kalaboot-windows`)
**ভিত্তি:** `docs/phase-10-prd-draft.md`, `docs/phase-11-19-prd-review-and-scope.md`,
`docs/ui/design-tokens.md`, অনুমোদিত UI ছবি (`docs/ui/*.webp`)
**টুলচেইন:** cargo 1.100.1, Linux (x86_64-unknown-linux-gnu) + Windows cross-check
(x86_64-pc-windows-gnu)

> **পড়ার নিয়ম:** প্রতিটা নিয়মের পাশে **PASS** / **FAIL** / **NOT YET VERIFIABLE**
> লেখা আছে, সঙ্গে প্রমাণ। PASS মানে এই audit-এ যাচাই করে পাওয়া গেছে;
> NOT YET VERIFIABLE মানে কোড আছে কিন্তু Linux-এ runtime যাচাই সম্ভব নয়
> (Windows/VM দরকার) — সেটা ব্যর্থতা নয়, খোলা যাচাই।

---

## ১. Build / Test / Lint — ফলাফল

| পরীক্ষা | ফলাফল |
|---|---|
| `cargo build --workspace` (Linux debug) | ✅ পাস — দুটো binary তৈরি হয় |
| `cargo build --workspace --release` | ✅ পাস — GUI `360 KB`, CLI `884 KB` (দুটোই < 10 MB লক্ষ্যের ভেতরে) |
| `cargo test --workspace` | ✅ পাস — **৪৭টি test, ০ fail** (CLI 5, core unit 31, core API 3, windows 8) |
| `cargo fmt --all --check` | ✅ পাস — কোনো diff নেই |
| `cargo clippy --workspace --all-targets -- -D warnings` (Linux) | ✅ পাস — ০ warning/error |
| `cargo clippy --workspace --all-targets --target x86_64-pc-windows-gnu -- -D warnings` | ✅ পাস — ০ warning/error (Windows-only কোডও যাচাই করা) |
| Binary (debug) | `target/debug/kalaboot` (GUI) ও `target/debug/kalaboot-cli` (CLI) — দুটোই আছে |

**ঠিক করা হয়েছে এই audit-এ:**

1. **Binary নামের সংঘাত (ধাপ ১):** `kalaboot-cli` ও `kalaboot-windows`
   দুটোই `[[bin]] name = "kalaboot"` ছিল। CLI-র bin এখন `kalaboot-cli`
   (`crates/kalaboot-cli/Cargo.toml`)। সঙ্গে `tests/cli.rs`-এর ৫টি
   `cargo_bin("kalaboot")` → `cargo_bin("kalaboot-cli")`, help snapshot
   (`tests/snapshots/help.txt`)-এ `Usage: kalaboot-cli`, আর root `README.md`-এর
   CLI উদাহরণ (`kalaboot list/verify/write` → `kalaboot-cli …`)। GUI-র bin
   `kalaboot` অপরিবর্তিত। **খোলা অসঙ্গতি:** clap-এর display name এখনো
   `"kalaboot"` (`main.rs`-এ `#[command(name = "kalaboot" …)]`), তাই
   `kalaboot-cli --version` ছাপে `kalaboot 0.1.0`। এটা ইচ্ছে করে বদলানো হয়নি
   (task-এ main.rs ছোঁয়া নিষেধ ছিল); parent-কে সিদ্ধান্ত নিতে হবে display
   name-ও `kalaboot-cli` হবে কি না।
2. **৫০টি dead-code warning (Linux):** `state.rs`/`theme.rs` Linux stub
   binary-তে ব্যবহৃত হতো না। `main.rs`-এ `#[cfg(any(windows, test))]`
   gate + দুটো module-এ `#![cfg_attr(not(windows), allow(dead_code))]`
   যোগ করা হয়েছে — Windows-এ একই কোড live, lint স্বাভাবিকভাবে চলে।
3. **১৭টি dead-code warning (Windows target):** নিচের DEDUP fix-এ মিটেছে।

---

## ২. DEDUP Audit — যা পাওয়া গেছে ও ঠিক করা হয়েছে

সব Rust ফাইল পড়া হয়েছে (`crates/`-এ ৬,২৯৮+ লাইন; `format/mod.rs` ৭২৫ লাইন,
`app.rs` ২,১৬৯ লাইন-সহ)।

### ২.১ ঠিক করা আসল duplicate

| # | Duplicate | Fix |
|---|---|---|
| D-01 | `ctl()` (Win32 control তৈরি, ~৩০ লাইন) `app.rs` ও `dialogs.rs`-এ হুবহু দুবার | `winutil.rs`-এ একটাই shared `ctl()`; দুটো local copy মুছে import করা হয়েছে |
| D-02 | `hinstance()` `app.rs` ও `dialogs.rs`-এ হুবহু দুবার | `winutil.rs`-এ একটাই `hinstance()`; দুটো copy মুছে ফেলা হয়েছে |
| D-03 | `IOCTL_VOLUME_GET_VOLUME_DISK_EXTENTS` ioctl block `disk.rs`-এর Windows কোডে দুবার (`system_disk_number` ও `drive_letters_by_disk`) | একটাই helper `volume_disk_numbers(handle) -> Vec<u32>`; দুটো জায়গাই সেটা ব্যবহার করে |
| D-04 | রঙের literal `app.rs`-এর paint code-তে ছড়ানো (`0x1C_1C_1E`/`0xE5_E5_E5` track, `0x6E_6E_6E` disabled, `0x09_5A_27` pressed) — `theme.rs` token-এর সঙ্গে duplicate | Progress bar-এর track এখন resolved `Theme::track` থেকে আসে (`ProgressView.track`); disabled/pressed-এ `KB_DISABLED`, `KB_GREEN_PRESSED` (নতুন token, `--kb-green-700` `#095A27`), `KB_ON_GREEN` ব্যবহার হয় |
| D-05 | Combo label string `app.rs`-এ hard-coded (`"GPT"`, `"UEFI (non-CSM)"`, `"4096 bytes (Default)"` …) — `state.rs`-এর `label()` method-এর সঙ্গে duplicate | Combo এখন `PartitionScheme`/`TargetSystem`/`FileSystem`/`ClusterSize::label()` থেকে ভরে; hard-coded string মুছে গেছে |
| D-06 | Version string তিন জায়গায় hard-coded (`theme.rs` `"1.0.0"`, `app.rs` log line, `dialogs.rs` settings text) | `theme.rs::VERSION = env!("CARGO_PKG_VERSION")` — একমাত্র উৎস `kalaboot-windows/Cargo.toml`; বাকি দুটো জায়গা `VERSION` ব্যবহার করে |
| D-07 | `winutil::set_font`/`delete_font`/`combo_get_text` কখনো ব্যবহৃত হতো না | `ctl()` এখন `set_font` ব্যবহার করে; `WM_DESTROY`-এ চারটি font `delete_font` দিয়ে মুক্ত করা হয়; অপ্রয়োজনীয় `combo_get_text` মুছে ফেলা হয়েছে |
| D-08 | `WueOptions::any_enabled()` কখনো ব্যবহৃত হতো না | `on_start_clicked`-এ WUE option বাছা হলে log লেখা হয় |
| D-09 | Clippy lint (test কোড): `field_reassign_with_default` ×3 (`state.rs` test), `op_ref` ×1 (`format/mod.rs` test) | Struct-update syntax ও সরাসরি তুলনায় ঠিক করা হয়েছে |

### ২.২ যাচাই করে duplicate নয় বলে রাখা হয়েছে

| বিষয় | কেন duplicate নয় |
|---|---|
| `is_safe_target` — `kalaboot-core` ও `state.rs`-এ (DiskView সংস্করণ) দুবার | ইচ্ছাকৃত mirror, কোডে লেখা আছে: `state.rs` Linux-এও compile হয়, যেখানে `kalaboot-windows`-এর `kalaboot-core` dependency নেই; তাই core-এর function ব্যবহার করা যায় না |
| `human_size` (CLI, 1024-ভিত্তিক) বনাম `format_size_gb` (GUI, 1000-ভিত্তিক) | আলাদা convention: GUI অনুমোদিত UI অনুযায়ী `8_000_000_000` → `"8 GB"` দেখায়; CLI binary হিসাব দেখায়। এক করলে UI বদলে যেত |
| `wide()` (`winutil.rs`) বনাম `wide_null()` (`disk.rs` Windows imp) | এক লাইনের Win32 idiom (`encode_utf16` + NUL); core নিচের layer, `winutil` ব্যবহার করতে পারে না (dependency উল্টো দিকে); ১ লাইনের জন্য public API বাড়ানো হয়নি |
| `validate_gpt` (test-only oracle, `format/mod.rs`) বনাম `gpt_headers_and_entries_are_self_consistent` test | Test oracle ইচ্ছাকৃত: shipped কোডে GPT reader নেই, শুধু writer; validator-ই "bad CRC" edge case-এর oracle। Production duplication নয় |
| `format_speed`/`format_eta` (GUI) বনাম CLI-র inline formatting | আলাদা display convention (GUI 1000-ভিত্তিক, CLI 1024-ভিত্তিক MB/s); এক করলে দেখানো মান বদলাত |

### ২.৩ Public core API অপরিবর্তিত

`Disk`, `list_disks`, `is_safe_target`, `IsoInfo`, `analyse_iso`,
`sha256_file`, `Progress`, `write_dd`, `verify_after_write`, `format`
module, `KalabootError` — সব আগের মতোই আছে; কোনো signature বদলানো হয়নি।
নতুন কিছু যোগ হয়নি core-এর public API-তে (শুধু ভেতরের `volume_disk_numbers`
helper, Windows-only, private)।

---

## ৩. Rules Compliance — মূল টেবিল

| # | নিয়ম | ফলাফল | প্রমাণ |
|---|---|---|---|
| R-01 | **GPLv3 1:1 port + Rufus attribution আছে** | **PASS** | `LICENSE`-এ GPLv3 full text; `NOTICE`-এ "KalaBoot is a port of Rufus (Copyright Pete Batard, GPLv3)" + `https://github.com/pbatard/rufus` link; workspace `license = "GPL-3.0-only"`, সব crate-এ GPL licence। PRD §০.২/NFR-14/AC-10-এর সঙ্গে মিলে। ⚠️ দুটো ছোট অসঙ্গতি: (a) `kalaboot-windows/Cargo.toml`-এ `GPL-3.0-or-later`, workspace-এ `GPL-3.0-only` — release-এর আগে এক করতে হবে; (b) `NOTICE`-এর "No Rufus source code … has been copied" লাইনটি 1:1 port সিদ্ধান্তের (2026-12-24) সঙ্গে ভাষায় টানাপোড়েন — Rust কোড নতুন করে লেখা, তাই আক্ষরিকভাবে ঠিক, কিন্তু release-এর আগে (R14) ভাষা আবার যাচাই করা উচিত |
| R-02 | **Figma UI 100% same-to-same** (GUI বনাম `design-tokens.md` + অনুমোদিত ছবি) | **NOT YET VERIFIABLE** | Token-স্তরে 1:1 মিল যাচাই করা হয়েছে: `theme.rs`-এর ২৪টি token-ই `design-tokens.md`-এর মানের সঙ্গে হুবহু মেলে (`#0B6E2F`, `#C81E1E`, `#FFC400`, `#005FCC`, `#0A0A0A`, `#1C1C1E`, `#111111`, `#A8A8A8`, `#5A5A5A`, `#3A3A3C`, `#9A9A9A`, `#E5E5E5`, `#ECECEC` …)। Layout order-ও Rufus dialog-এর মতো (Device → Boot selection → Image option → Partition/Target → Volume label → File system/Cluster → Quick/extended/bad-blocks → SHA-256 line → danger panel → আয়তাকার progress → START/CANCEL → log → status line → footer), window 580×1120 (tall), crow logo GDI-তে আঁকা, version footer। কিন্তু pixel-level তুলনা (অনুমোদিত `.webp` + Figma ৮ screen-এর সঙ্গে render করা Windows window-এর) Linux-এ সম্ভব নয় — Windows-এ চালিয়ে visual compare বাকি |
| R-03 | **WCAG 2.2 contrast — normal text ≥ 4.5:1, large/UI/focus ≥ 3:1** | **PASS** | নিচে §৪-এর হিসাব দেখুন। সব text pair AA পাস (সর্বনিম্ন 5.74:1); focus indicator 5.98:1 / 7.54:1 (≥ 3:1); non-text green-on-black 3.10:1 (≥ 3:1)। নিষিদ্ধ সবুজ কোডে কোথাও ব্যবহৃত হয়নি (শুধু `theme.rs`-এর ban-তালিকা comment-এ উল্লেখ আছে)। ⚠️ `design-tokens.md`-এর তিনটি দাবিকৃত সংখ্যা আমার হিসাবে সামান্য আলাদা — `13.15:1` → `11.82:1` (warning, `#111111` দিয়ে), `21.00:1` → `18.88:1` (সাদায় `#111111`), `3.29:1` → `3.10:1` (green-on-black) — সবই এখনো threshold-এর ওপরে, তাই PASS; তবে token doc-এর সংখ্যাগুলো হালনাগাদ করা উচিত (সম্ভবত pure black `#000000` ধরে হিসাব করা হয়েছিল) |
| R-04 | **বাজেট ০** | **PASS** | কোনো paid tool/service/খরচ নেই: workspace dependency মাত্র ৫টি free crates.io crate (`thiserror`, `sha2`, `clap`, `assert_cmd`, `predicates`, `tempfile`) + `windows` crate; CI (`.github/workflows/ci.yml`) free tier only লেখা আছে, কোনো paid action/secret নেই; signing cert কেনা হয়নি, domain কেনা হয়নি, কোনো network/API খরচ নেই (কোডে কোনো HTTP call নেই) |
| R-05 | **Black + White mode + system default** | **PASS** (code-level) | `ThemeMode::{System, Black, White}` (`theme.rs`), `Theme::resolve(mode, os_dark)`, OS dark পড়া হয় registry থেকে (`HKCU\…\Personalize\AppsUseLightTheme`, `app.rs::os_is_dark`), default `System`, Settings dialog-এ override, theme toggle বোতাম (`cycle_theme`)। Runtime যাচাই (আসল Windows-এ দুটো theme দেখা) বাকি — §৫ দেখুন |
| R-06 | **3-click Auto Mode** | **PASS** (code-level) | Flow কোডে আছে: SELECT (ISO বাছা) → `analyse_iso` → `apply_iso_auto` (ISO দেখে GPT/MBR, UEFI/BIOS, NTFS/FAT32 নিজে ঠিক হয়) → START (WARNING dialog → WUE dialog) → CLOSE। নতুন ব্যবহারকারীর হাতে ৩-ক্লিক test (Phase 67) এখনো বাকি |
| R-07 | **Auto GPT/MBR + UEFI/BIOS** | **PASS** (code-level) | `apply_iso_auto`: UEFI-only → GPT + UEFI (non-CSM), BIOS-only → MBR + BIOS, দুটোই → GPT + UEFI; `write_gpt`/`write_mbr` core-এ আছে ও test-এ যাচাই হয়। VM-এ আসল boot test (QEMU+OVMF, AC-05) বাকি |
| R-08 | **Wrong-disk block** | **PASS** | `is_safe_target` (removable + not-system) একটাই gate; `write_dd` unsafe disk-এ লেখা refuse করে (test: system disk ও non-removable — দুটোতেই `UnsafeTarget`, target untouched); GUI-তে system disk-এ লাল danger panel + START disabled (`selected_disk_blocked`, `start_enabled` — ৮টি windows test পাস); `list_disks` system disk-কে `is_system` হিসেবে চিহ্নিত করে। এই VM-এ `kalaboot-cli list`-এ system disk (`vda`) `BLOCKED` দেখা গেছে |
| R-09 | **ISO SHA-256 verify** | **PASS** | `sha256_file` (1 MiB chunk, streaming) + `analyse_iso` (hash-সহ); GUI-তে ISO বাছলেই verify শুরু হয়, PASS না হলে START disabled (`iso_verified` gate, test-এ যাচাই); CLI-তে লেখার আগে আবার hash করে। Test: known-vector ও empty-file hash, বড় ফাইল chunking — সব পাস |
| R-10 | **Progress — %, MB/s, বাকি সময়, বর্তমান ফাইল** | **PASS** | `Progress { bytes_done, total_bytes, bytes_per_sec, eta_secs, current_file, percent }` (`write.rs`); GUI status line `F:\sources\install.wim (4 GB) • 86.0% • 42 MB/s • 00:00:46 remaining` (test-এ যাচাই); CLI-তেও `% + MB/s + ETA + ফাইল` ছাপে; একটাই status state machine (`Status`, KB-UI-12) |
| R-11 | **Verify-after-write** | **PASS** (core + CLI) / **NOT YET VERIFIABLE** (GUI) | Core-এ `verify_after_write` আছে, test-এ যাচাই হয় (roundtrip, corruption ধরা, cancel-এর পর incomplete); CLI লেখার পর verify করে, mismatch-এ `HashMismatch` error দেয়। কিন্তু GUI (`app.rs`) লেখার পর `verify_after_write` ডাকে না — `Status::VerifyingAfterWrite` variant-ও এখনো কোথাও construct হয় না (FR-19-এর GUI wiring, Phase 49-এর কাজ; এই audit-এ শুধু নথিভুক্ত করা হয়েছে, feature যোগ করা হয়নি) |
| R-12 | **No real-disk write — test-এ শুধু temp ফাইল** | **PASS** | সব test `tempfile::tempdir()` ব্যবহার করে; test কোডে `PhysicalDrive`/`/dev/sd*`/`/dev/nvme*`-এর কোনো উল্লেখ নেই; `write_dd`-র test hook (absolute path = temp ফাইল) শুধু test-এ; production disk name কখনো `/` দিয়ে শুরু হয় না |
| R-13 | **No signing / release করা হয়নি** | **PASS** | `docs/release-notes-v1.0.0-draft.md`-এ স্পষ্ট লেখা "DRAFT — প্রকাশ হয়নি (NOT RELEASED)", gate G82-তে ব্যবহারকারীর অনুমোদন লাগবে; কোনো `.exe` release artifact, `.pfx`/`.p12`, signing ধাপ বা publish ধাপ নেই; CI-তে শুধু fmt/clippy/test/release-build/SBOM — "nothing is published here" লেখা আছে; workspace version এখনো `0.1.0` |

---

## ৪. WCAG 2.2 Contrast — হিসাব (এই audit-এ গণনা করা)

WCAG relative luminance সূত্রে হিসাব করা মান (সাদা/কালো লেখা জোড়া):

| জোড়া | হিসাব | Gate | ফল |
|---|---|---|---|
| সাদা লেখা on `#0B6E2F` (START/progress) | **6.39:1** | ≥ 4.5:1 | ✅ AA পাস (token doc-এর সঙ্গে মিলে) |
| সাদা লেখা on `#C81E1E` (danger/error) | **5.74:1** | ≥ 4.5:1 | ✅ AA পাস (মিলে) |
| `#111111` লেখা on `#FFC400` (warning) | **11.82:1** | ≥ 4.5:1 | ✅ AAA (doc-এ 13.15:1 লেখা — pure black ধরে; `#111111` দিয়ে 11.82:1) |
| সাদা লেখা on `#005FCC` (info/focus light) | **5.98:1** | ≥ 4.5:1 | ✅ AA পাস (মিলে) |
| সাদা লেখা on `#0A0A0A` (black bg) | **19.80:1** | ≥ 4.5:1 | ✅ AAA (মিলে) |
| `#111111` লেখা on সাদা (white bg) | **18.88:1** | ≥ 4.5:1 | ✅ AAA (doc-এ 21.00:1 — pure black ধরে) |
| Muted `#A8A8A8` on `#0A0A0A` | **8.33:1** | ≥ 4.5:1 | ✅ AA পাস |
| Muted `#5A5A5A` on সাদা | **6.90:1** | ≥ 4.5:1 | ✅ AA পাস |
| Focus `#4DA3FF` on `#0A0A0A` (dark) | **7.54:1** | ≥ 3:1 | ✅ পাস |
| Focus `#005FCC` on সাদা (light) | **5.98:1** | ≥ 3:1 | ✅ পাস |
| সাদা লেখা on `#095A27` (pressed START) | **8.39:1** | ≥ 4.5:1 | ✅ AA পাস |
| সাদা লেখা on `#6E6E6E` (disabled START) | **5.10:1** | — | ✅ (disabled control WCAG-এ exempt; তবু 4.5:1-এর ওপরে) |
| `#0B6E2F` on `#0A0A0A` (non-text bar/border) | **3.10:1** | ≥ 3:1 | ✅ পাস (doc-এ 3.29:1 লেখা) |
| সাদা লেখা on `#1C1C1E` (field/track) | **17.01:1** | ≥ 4.5:1 | ✅ AAA |
| `#111111` লেখা on `#E5E5E5` (light track) | **14.99:1** | ≥ 4.5:1 | ✅ AAA |

---

## ৫. PRD-র বাকি নিয়ম — অতিরিক্ত যাচাই (এই audit-এ ধরা পড়েছে)

Task-এর ১৩টি নিয়মের বাইরে PRD (FR/NFR) মিলিয়ে যাচাই করতে গিয়ে যা পাওয়া গেছে:

| বিষয় (PRD) | ফলাফল | প্রমাণ / মন্তব্য |
|---|---|---|
| FR-05 Elevation (admin ছাড়া লেখা শুরু হবে না) | **FAIL** | GUI/core-এ admin/elevation check নেই — শুধু error mapping (`KalabootError::Io` → KB-E07) আর `write.rs`-এ "caller is responsible for elevation" মন্তব্য। Admin ছাড়া লেখা শুরু হবে, device open-এ গিয়ে fail করবে। Pre-check + পরিষ্কার বার্তা যোগ করতে হবে |
| FR-08 Checksum dialog (MD5/SHA-1/SHA-256/SHA-512) | **আংশিক** | Dialog আছে, কিন্তু শুধু SHA-256-ই আসল মান দেখায়; MD5/SHA-1/SHA-512 `"—"` (core-এ শুধু `sha256_file` আছে — dialog-এই লেখা আছে)। FR-08 পূর্ণ হতে core-এ বাকি hash API লাগবে |
| FR-10 ISO mode (file copy, install.wim > 4 GB) | **FAIL** | ISO extract/file-copy কোড নেই — শুধু DD write (`write_dd`) আছে। Windows installer-এর জন্য ISO mode এখনো বাস্তবায়ন হয়নি |
| FR-12 File system FAT32 + NTFS | **আংশিক** | FAT32 native formatter আছে ও test-এ যাচাই হয়; NTFS শুধু `ntfs_strategy()` doc string — `FormatEx`/VDS call কোথাও নেই (Phase 31 spike-এর সিদ্ধান্ত অনুযায়ী, FR-13 শর্তসাপেক্ষ) |
| FR-13 NTFS + UEFI:NTFS | **NOT YET VERIFIABLE** | শর্তসাপেক্ষ (Phase 11 review F-09) — Phase 31 spike-এর সিদ্ধান্তের ওপর নির্ভরশীল; GPT ESP partition writer (`write_gpt` + `EfiSystem`) আছে, NTFS format path নেই |
| FR-18 Cancel | **PASS** (code-level) | `AtomicBool` cancel flag `write_dd`-তে প্রতি chunk-এ যাচাই হয়; cancel-এ `Cancelled` error, disk incomplete হিসেবে চিহ্নিত (test: cancel-এর পর verify fail করে); GUI-তে CANCEL বোতাম + log |
| FR-20 Log (UI log area + Save Log) | **আংশিক** | Log area আছে (`ID_LOG`, `append_log`); "Save Log" (ফাইলে সংরক্ষণ) কোথাও নেই |
| FR-21 Bad-block check | **আংশিক** | Checkbox + passes combo UI-তে আছে, state-এ সংরক্ষণ হয় — কিন্তু write flow-তে ব্যবহার হয় না (কোনো bad-block scan কোড নেই) |
| FR-22–FR-30 WUE bypass (৬ option) | **আংশিক** | Dialog আছে — ৬টি option, warned, POPCNT/SSE4.2 সীমার নোট-সহ; কিন্তু option-গুলো USB-তে প্রয়োগ করা হয় না (কোনো LabConfig/`autounattend.xml` লেখা নেই) |
| FR-31 MBR boot record | **আংশিক** | `write_mbr` আছে (test-এ যাচাই); লেখার পর read-back verify নেই |
| FR-33 Secure Boot (MOK ছাড়া) | **PASS** (code-level) | DD mode ISO-র নিজের bootloader হুবহু copy করে; নিজের self-signed bootloader কোথাও ship করা হয় না। Secure Boot on VM-এ boot test বাকি |
| FR-34 Runtime UEFI validation | **NOT YET VERIFIABLE** | ISO-র UEFI bootability শনাক্ত হয় (`analyse_iso`), কিন্তু "লেখার আগেই USB বুট হবে কি না" যাচাইয়ের আলাদা ধাপ কোডে নেই |
| FR-37/FR-38 থিম + crow logo | **PASS** (code-level) | §৩ R-05 দেখুন; crow logo GDI-তে আঁকা, KalaBoot-এর নিজের asset (কোনো Rufus asset copy করা হয়নি) |
| FR-39 Settings (ভাষা/theme/update/telemetry) | **আংশিক** | Settings dialog আছে (theme, ভাষা en/bn, telemetry opt-in default OFF); settings সংরক্ষণের জায়গা ঠিক হয়নি (Phase 11 review F-12 — `.ini` সুপারিশ); ভাষা বাছলেও UI string এখনো English hard-coded (FR-40-এর বাংলা UI বাকি) |
| NFR-01 আকার < 10 MB | **PASS** | Release binary: GUI 360 KB, CLI 884 KB (LTO on, `Cargo.toml` `[profile.release]`) |
| NFR-02 মেমরি < 100 MB | **NOT YET VERIFIABLE** | Runtime memory মাপা হয়নি (Linux-এ GUI চলে না; Windows-এ মাপতে হবে) |
| NFR-03 গতি (Rufus-এর কাছাকাছি) | **NOT YET VERIFIABLE** | Benchmark হয়নি (Phase 67) |
| NFR-12 Portable (single .exe) | **PASS** | একটাই binary, install লাগে না; কোনো installer/packaging ধাপ নেই |
| NFR-13 Rust-only, native GUI | **PASS** | কোনো web UI/Tauri/egui/Iced/Slint নেই — raw Win32 (`windows` crate) মাত্র; `Cargo.toml`-এ তা লেখাও আছে |
| NFR-07 Supply chain (cargo-deny/audit, SBOM) | **আংশিক** | CI-তে SBOM artifact ধাপ আছে; `cargo-deny`/`cargo audit` CI-তে নেই (Phase 70-এর কাজ) |
| AC-10 GPLv3 1:1 port যাচাই | **আংশিক** | Licence + attribution আছে (R-01); port fidelity-র module-by-module যাচাই (Rufus behaviour-এর সঙ্গে মিলিয়ে) এখনো হয়নি — Phase 11 review-এর R13 ঝুঁকি |

---

## ৬. খোলা বিষয় (parent-এর সিদ্ধান্ত লাগবে)

1. **CLI display name:** `kalaboot-cli --version` এখনো `kalaboot 0.1.0` ছাপে —
   clap `name = "kalaboot"` বদলে `kalaboot-cli` করা হবে কি না।
2. **Licence string এক করা:** workspace `GPL-3.0-only` বনাম
   `kalaboot-windows` `GPL-3.0-or-later` (আর workspace version `0.1.0`
   বনাম GUI `1.0.0`) — release-এর আগে এক করা উচিত।
3. **`NOTICE` ভাষা:** 1:1 port সিদ্ধান্তের আলোকে "No Rufus source code …
   has been copied" লাইনটি আবার যাচাই (R14)।
4. **`design-tokens.md` সংখ্যা:** contrast-এর তিনটি দাবিকৃত মান
   (13.15 / 21.00 / 3.29) হিসাবে (11.82 / 18.88 / 3.10) — doc হালনাগাদ
   করা উচিত।
5. **GUI-তে বাকি wiring:** verify-after-write (FR-19), bad-block check
   (FR-21), WUE প্রয়োগ (FR-22–FR-30), ISO mode (FR-10), NTFS format path
   (FR-12/13), elevation pre-check (FR-05), Save Log (FR-20), checksum-এ
   MD5/SHA-1/SHA-512 (FR-08) — এগুলো এই audit-এর scope-এর বাইরে (feature
   কাজ), আলাদা phase-এ করতে হবে।
6. **Windows runtime যাচাই বাকি:** Figma pixel-compare, দুই theme-এ
   আসল render, VM boot test (GPT/UEFI + MBR/BIOS), memory benchmark —
   সব Windows/VM দরকার, Linux-এ করা যায়নি।

---

## ৭. বদলানো ফাইল (এই audit-এ)

- `crates/kalaboot-cli/Cargo.toml` — bin `kalaboot` → `kalaboot-cli`
- `crates/kalaboot-cli/tests/cli.rs` — `cargo_bin("kalaboot-cli")` (৫ জায়গা)
- `crates/kalaboot-cli/tests/snapshots/help.txt` — `Usage: kalaboot-cli`
- `README.md` — CLI উদাহরণে `kalaboot-cli`
- `crates/kalaboot-core/src/disk.rs` — `volume_disk_numbers` helper (dedup D-03)
- `crates/kalaboot-core/src/format/mod.rs` — clippy `op_ref` fix (test)
- `crates/kalaboot-windows/src/main.rs` — `state`/`theme` gate `cfg(any(windows, test))`
- `crates/kalaboot-windows/src/state.rs` — non-Windows `allow(dead_code)`,
  `VerifyingAfterWrite` নোট, test-এ struct-update syntax (clippy fix)
- `crates/kalaboot-windows/src/theme.rs` — `VERSION = env!("CARGO_PKG_VERSION")`,
  `KB_GREEN_PRESSED` token, non-Windows `allow(dead_code)`
- `crates/kalaboot-windows/src/winutil.rs` — shared `ctl()` + `hinstance()`
  (dedup D-01/D-02), `set_font` ব্যবহার, `combo_get_text` অপসারণ, clippy fix
- `crates/kalaboot-windows/src/app.rs` — local `ctl`/`hinstance` অপসারণ,
  label() ব্যবহার (D-05), token ব্যবহার (D-04), track plumbing, font cleanup,
  WUE log, clippy fix, unused import অপসারণ
- `crates/kalaboot-windows/src/dialogs.rs` — local `ctl`/`hinstance` অপসারণ,
  `VERSION` ব্যবহার (D-06), unused import অপসারণ
- `docs/rules-compliance-audit.md` — এই ফাইল (নতুন)
