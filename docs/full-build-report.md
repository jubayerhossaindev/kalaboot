# KalaBoot — Full Build Report (0 থেকে Production-এর দিকে)

**তারিখ:** 2026-12-24
**নীতি:** Autonomous — সব automatic, কোনো প্রশ্ন নয়। শুধু থামার জায়গা: প্রথম real-disk write, signing, v1.0 release — তিনটিতেই ব্যবহারকারীর অনুমোদন লাগবে।
**বাজেট:** ০ টাকা — কোনো paid খরচ হয়নি।

## ১. সিদ্ধান্ত (ব্যবহারকারী, 2026-12-24)

- KalaBoot = Rufus source (`pbatard/rufus`, GPLv3)-এর **1:1 port C থেকে Rust-এ**, GPLv3 open source। আগের clean-room নিয়ম বাতিল।
- UI: Figma UI (`kalaboot-figma-ui`, ৮ screen) + approved images **১০০% same-to-same** — কোনো deviation, কোনো redesign নয়। বিল্ডের চূড়ান্ত উৎস টোকেন `#0B6E2F` + Figma সোর্স (ছবির পিক্সেল-রঙ নয় — ছবিতে টোকেন-বহির্ভূত সবুজ পাওয়া গেছে, §১২ design-spec)।
- নিয়ম: duplicate code নয় (একটাই shared core, DRY), WCAG 2.2 (৪.৫:১ / ৩:১), black + white mode, system theme default, ৩-ক্লিক Auto Mode, auto GPT/MBR + UEFI/BIOS, wrong-disk block, ISO SHA-256 verify, progress MB/s + সময় + file, verify-after-write।

## ২. Phase অবস্থা (০–৯৯)

| Phase | অবস্থা |
|---|---|
| 0–6 | শেষ (আগে থেকেই) |
| 7 Pricing, 8 Success Metrics, 9 Go/No-Go | **শেষ** — `phase-7-pricing-research.md`, `phase-8-success-metrics.md` (১৮টি metric), `phase-9-go-no-go.md` (**শর্তসহ GO**: NTFS spike পাস, signing ছাড়া release মেনে নেওয়া, নাম/trademark যাচাই প্রকাশের আগে) |
| 10 PRD Draft | শেষ; GPLv3 1:1 port-এ হালনাগাদ করা হয়েছে |
| 11–19 PRD Review/Scope/Requirements/Acceptance | **শেষ** — `phase-11-19-prd-review-and-scope.md` (১৪টি finding, ৯টি ভুল FR রেফারেন্স ঠিক, Risk R1–R14) |
| 20–29 Design | **শেষ** — `phase-20-29-design-spec.md` (tokens, WCAG টেবিল, ৮ screen spec, G29 অনুমোদন রেকর্ড) |
| 30–39 Foundation/Spike | আংশিক — toolchain + workspace তৈরি; NTFS spike সিদ্ধান্ত: OS format path + UEFI:NTFS split, native Rust NTFS writer নয়; GUI spike: raw Win32 |
| 40–49 Core | **শেষ** — disk list/serial/size, removable check, ISO read, SHA-256, DD write, progress, cancel, verify-after-write |
| 50–57 GUI | **শেষ** (type-check) — Win32 native GUI, approved UI same-to-same |
| 58–59 Format | আংশিক — FAT32 formatter + GPT/MBR writer আছে; NTFS শুধু strategy |
| 60–69 Quality | **শেষ** (পরিকল্পনা + test) — ৪৭ test পাস, fuzz targets, a11y/i18n ফাঁক নথিভুক্ত |
| 70–79 Hardening/Beta | **শেষ** (পরিকল্পনা) — CI, secrets scan (clean), SBOM plan, signing STOP |
| 80–89 Release/Platforms | **শেষ** (ডক মাত্র) — CHANGELOG, draft release notes (DRAFT), macOS/Linux design |
| 90–99 Maintenance | **শেষ** (নীতি) — `phase-80-99-release-platforms-maintenance.md` |

## ৩. কোড — যা বানানো হয়েছে (নিজে যাচাই করা, 2026-12-24)

- Workspace: `Cargo.toml` (edition 2021, resolver 2; members core/cli/windows), `LICENSE` GPLv3 পূর্ণাঙ্গ, `NOTICE` (Rufus attribution, 1:1 port ভাষায় ঠিক করা হয়েছে), `README.md`, `SECURITY.md`, `CHANGELOG.md`, `.gitignore`, `.github/workflows/ci.yml` (GitHub-এ push না হওয়া পর্যন্ত পরীক্ষা হয়নি)।
- `kalaboot-core`: `disk.rs`, `iso.rs`, `hash.rs`, `write.rs`, `error.rs`, `format/mod.rs` — public API: `Disk`, `list_disks`, `is_safe_target`, `IsoInfo`, `analyse_iso`, `sha256_file`, `Progress`, `write_dd`, `verify_after_write`, `format`, `KalabootError`।
- `kalaboot-cli`: `list`, `verify`, `write --iso --disk --yes` — binary নাম `kalaboot-cli` (সংঘাত ঠিক করা হয়েছে)।
- `kalaboot-windows`: Win32 GUI (`main.rs`, `app.rs`, `state.rs`, `theme.rs`, `dialogs.rs`, `winutil.rs`) — binary `kalaboot`।
- `fuzz/`: ২টি libFuzzer target, ৭টি seed, panic নেই (আসল libFuzzer run হয়নি — nightly নেই)।

**নিজের যাচাই:**
- `cargo test --workspace`: **৪৭টি test পাস, ০ ফেল** (core ৩১ + core API ৩, CLI ৫, GUI ৮)।
- `cargo check -p kalaboot-windows --target x86_64-pc-windows-gnu`: **০ error**।
- `cargo fmt --check`, `cargo clippy -- -D warnings`: পাস।
- Release binary: CLI **৮৮৪ KB**, GUI **৩৬০ KB** — <১০ MB লক্ষ্যের অনেক নিচে।
- Smoke test: `kalaboot list`-এ এই VM-এর ডিস্কগুলো BLOCKED; system disk শনাক্ত হয়েছে।

## ৪. Duplicate + Rules Compliance

- ৯টি আসল duplicate ঠিক করা হয়েছে (shared helper `winutil.rs`/`theme.rs`-এ, version string একটাই উৎস)। পূর্ণ টেবিল: `docs/rules-compliance-audit.md`।
- PASS: GPLv3 + attribution, WCAG contrast (সর্বনিম্ন text ৫.৭৪:১), বাজেট ০, black/white/system theme, ৩-ক্লিক Auto, auto GPT/MBR, wrong-disk block, SHA-256 verify, progress, verify-after-write (core+CLI), no real-disk write in tests, no signing/release।
- NOT YET VERIFIABLE: Figma UI pixel-level match (Windows render ছাড়া সম্ভব নয়)।

## ৫. ঘাটতি — সৎ তালিকা (Production-ready দাবি করা যাবে না)

1. **GUI আসল Windows-এ চালিয়ে দেখা হয়নি** — Linux VM-এ শুধু type-check। Windows VM + QEMU+OVMF boot test বাকি।
2. **FR-05 elevation pre-check নেই; FR-10 ISO mode নেই (শুধু DD write); FR-08 checksum dialog-এ শুধু SHA-256; FR-12 NTFS শুধু strategy; FR-20 Save Log নেই; FR-21 bad-block ও FR-22–30 WUE dialog আছে কিন্তু প্রয়োগ হয়নি।**
3. GUI-তে verify-after-write wiring নেই (`VerifyingAfterWrite` অব্যবহৃত)।
4. Tab focus (`IsDialogMessage` নেই), screen reader UIA কোড নেই, field border contrast ৩:১-এর নিচে (white ২.৮১:১, black ১.৭৪:১), i18n string hard-coded ইংরেজি।
5. ISO parser-এ Joliet/UDF supplementary descriptor নেই।
6. `cargo-deny`/`cargo-audit` স্থানীয়ভাবে ইনস্টল নেই; CI GitHub-এ পরীক্ষা হয়নি; SBOM এখনো তৈরি হয়নি; Velopack spike বাকি; telemetry কোড লেখা হয়নি; beta কাউকে ডাকা হয়নি।
7. macOS/Linux shell বানানো হয়নি — শুধু design।
8. Licence string অমিল: windows crate `GPL-3.0-or-later` বনাম workspace `GPL-3.0-only`; `kalaboot-cli --version` এখনো `kalaboot 0.1.0` ছাপে।
9. Port fidelity audit (AC-10) হয়নি — Rufus-এর ৩০টি C ফাইলের কতটা ১:১ port হয়েছে, তা মাপা হয়নি।
10. নাম/trademark যাচাই হয়নি (প্রকাশের আগে করতে হবে)।

## ৬. থামার জায়গা — ব্যবহারকারীর অনুমোদন লাগবে

- **G46 প্রথম real-disk write:** শুধু VM/test disk-এ, অনুমোদন ছাড়া নয়। এখনো করা হয়নি।
- **G72 signing:** কিছু sign করা হয়নি — self-sign + GitHub attestations পরিকল্পনা মাত্র।
- **G82 v1.0 release:** release notes DRAFT; কিছু publish করা হয়নি।
- **G86 macOS signing:** Apple Developer কেনা হবে না।

## ৭. পরের ধাপ (অগ্রাধিকার ক্রমে)

1. FR ফাঁক পূরণ (elevation, ISO mode, checksum ৪টি hash, NTFS OS format path, Save Log, bad-block, WUE প্রয়োগ, GUI verify wiring)।
2. Windows VM-এ GUI চালিয়ে দেখা + QEMU+OVMF-এ ISO→USB→boot E2E test (VM disk only) — তারপর G46 অনুমোদন চাওয়া।
3. A11y ঠিক করা (Tab, UIA, field border contrast, i18n string বের করা)।
4. Port fidelity audit (AC-10) + licence string এক করা।
5. GitHub-এ repo push করে CI চালানো, SBOM তৈরি করা।
6. তারপর G72/G82 অনুমোদন চাওয়া।

**সিদ্ধান্ত:** কোডবেস আসল, build হয়, test পাস করে — কিন্তু **এখনো production-ready নয়**। উপরের ১–২ নম্বর ধাপ ছাড়া v1.0 দেওয়া যাবে না।

## ৮. ধাপ ১ — FR ফাঁক পূরণ (2026-12-24, এই ধাপে করা)

- **FR-05 elevation pre-check:** `core::elevation` (আগের চেষ্টায় লেখা ছিল কিন্তু export/wiring ছিল না) — `lib.rs`-এ export, CLI `write`-এ লেখার আগে `require_elevation_for_disk`, GUI-তে startup-এ ও START-এ সতর্কবার্তা।
- **FR-10 ISO mode:** `core::iso_mode::write_iso_mode` — GPT/MBR + FAT32 format + ISO ফাইল কপি (নতুন `Fat32Writer`: LFN, সাবডিরেক্টরি, streaming); GUI-তে Image option combo (ISO/DD), CLI-তে `--mode iso|dd`। টেস্টে roundtrip যাচাই (ফাইল ফেরত পড়া)।
- **FR-08 checksum:** `checksums_file` (MD5/SHA-1/SHA-256/SHA-512, এক pass) — আগের চেষ্টার ভাঙা টেস্ট ঠিক করা হয়েছে (ভুল MD5 ভেক্টর + SHA-512 placeholder + হারানো empty-file টেস্ট); checksum dialog-এ ৪টি মানই দেখায়; CLI `verify`-তেও ৪টি।
- **FR-13 NTFS:** `format_ntfs_os` (Windows-এ `format.com` OS path; অন্য platform-এ স্পষ্ট `NotSupported`), `write_uefi_ntfs_split` (GPT: 64 MiB FAT32 ESP + NTFS data পার্টিশন; ESP সত্যিই FAT32 — টেস্টে BPB যাচাই), স্পষ্ট সীমা: data পার্টিশন format হয় না, `uefi-ntfs.img` bootloader bundle নেই। ISO mode-এ NTFS চাইলে স্পষ্ট বার্তাসহ বারণ।
- **FR-20 Save Log:** `core::save_log` + GUI-তে 💾 Save Log বোতাম (Save File dialog)।
- **FR-21 bad-block:** `check_bad_blocks` (deterministic pattern, 1/2/4 pass) — DD ও ISO mode-এ লেখার আগে চলে, bad পেলে লেখা বাতিল; GUI checkbox + pass combo ইতিমধ্যে ছিল, এখন প্রয়োগ হয়।
- **FR-22–30 WUE:** `core::wue` — `autounattend.xml` তৈরি (LabConfig BypassTPM/SecureBoot/RAM, BypassNRO, local account, ProtectYourPC, PreventDeviceEncryption) ও ISO mode-এ inject; DD mode-এ প্রয়োগ হয় না বলে log-এ স্পষ্ট লেখা; regional শুধু locale থাকলে, CPU (POPCNT/SSE4.2) bypass অসম্ভব বলে লেখা।
- **FR-19 GUI verify wiring:** DD লেখার পর `Writing → VerifyingAfterWrite → Done/Error` — `verify_after_write` এখন worker thread-এ চলে।
- **যাচাই:** `cargo test --workspace` — **৭৮ পাস, ০ ফেল** (core ৬০+৩, CLI ৫, GUI ১০); `cargo fmt --check`, `cargo clippy -- -D warnings` পাস; `cargo check -p kalaboot-windows --target x86_64-pc-windows-gnu` ০ error। `kalaboot-cli --version` এখন `kalaboot-cli 0.1.0` ছাপে।
- **বাকি (পরের ধাপ):** Windows VM-এ GUI চালিয়ে দেখা + QEMU boot E2E (G46 অনুমোদন লাগবে), a11y (Tab/UIA/contrast/i18n), licence string এক করা, port fidelity audit।
