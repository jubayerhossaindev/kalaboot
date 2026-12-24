# Agent 04 — PRD — Traceability নোট (FR-01–FR-40, NFR-01–NFR-14)

**তারিখ:** 2026-12-24
**দায়িত্ব:** PRD-র প্রতিটা requirement-এর বর্তমান অবস্থা — কোডে আছে কি না — যাচাই করে traceability নোট।

## পদ্ধতি

PRD: `docs/phase-10-prd-draft.md` (FR-01–FR-40, NFR-01–NFR-14, AC-01–AC-10)।
কোড: `crates/kalaboot-core/src/*.rs`, `crates/kalaboot-cli/src/main.rs`, `crates/kalaboot-windows/src/*.rs` — শুধু পড়া হয়েছে, এডিট করা হয়নি।
Test: `cargo test --workspace` — **৪২৮ পাস, ০ ফেল** (নিজে চালিয়ে যাচাই, 2026-12-24)।

## FR Traceability

| FR | Requirement | কোডে অবস্থা | মন্তব্য |
|---|---|---|---|
| FR-01 | Auto Mode — ৩ ক্লিক | ✅ আংশিক | `analyse_iso` + `iso_mode` আছে; GUI-তে Auto Mode wiring আছে বলে production-ready-report-এ লেখা; নতুন ব্যবহারকারীর test বাকি (Phase 67) |
| FR-02 | Disk list | ✅ | `disk::list_disks` — নাম, size, serial, drive letter |
| FR-03 | System-disk blocklist | ✅ | `disk::is_safe_target` — একটাই gate, সব write path-এ বাধ্যতামূলক; VM test বাকি (Phase 43/65) |
| FR-04 | Disk size/serial | ✅ | `disk.rs` (২৬টি fn) + `drive_ext.rs` (VDS, IOCTL) |
| FR-05 | Elevation | ✅ | `elevation.rs` — `is_elevated`, `require_elevation`, `require_elevation_for_disk` |
| FR-06 | ISO analyse | ✅ | `iso.rs` + `iso_ext.rs` — ISO 9660/UDF/hybrid, El Torito, Windows/Linux শনাক্ত; test fixture ISO আছে |
| FR-07 | ISO SHA-256 verify (আগে) | ✅ | `hash::sha256_file`; GUI wiring আছে বলে ধাপ ১-এ লেখা |
| FR-08 | Checksum dialog (৪ hash) | ✅ | `hash::checksums_file` — MD5/SHA-1/SHA-256/SHA-512 এক pass-এ |
| FR-09 | DD write | ✅ | `write::write_dd` — lock/dismount, `\\.\PhysicalDriveN`; real-disk test বাকি (G46) |
| FR-10 | ISO mode (file copy) | ✅ | `iso_mode::write_iso_mode` + `format::Fat32Writer`; WIM >4GB — FR-13-এর ওপর নির্ভরশীল |
| FR-11 | Partition scheme GPT/MBR | ✅ | `format/mod.rs` (৬২টি fn) — GPT/MBR লেখা; VM boot test বাকি (Phase 65) |
| FR-12 | File system FAT32/NTFS | ◐ আংশিক | FAT32 native (`format_fat32_at`, `Fat32Writer`) ✅; NTFS OS format path ✅ — কিন্তু UEFI:NTFS split-এ data partition format হয় না (FR-13 দেখুন) |
| FR-13 | NTFS + UEFI:NTFS | ◐ **আংশিক — সবচেয়ে বড় ফাঁক** | `ntfs::format_ntfs_os` (OS path) ✅; `format::write_uefi_ntfs_split` GPT+ESP লেখে কিন্তু `data_ntfs_formatted: false`, `bootloader_present: false` — data partition format হয় না, `uefi-ntfs.img` bundle করা হয়নি (Agent 15-এর নোট দেখুন) |
| FR-14 | FAT32 4GB সীমার সতর্কতা | ✅ | FR-13 থেকে স্বাধীন; সতর্কতার যুক্তি আছে; GUI-তে দেখানো বাকি যাচাই (Phase 59) |
| FR-15 | Quick/Full format | ✅ | `format_ext.rs` — `FormatNative` (fmifs FormatEx), quick/full |
| FR-16 | Volume label / extended label | ✅ | `format_ext::ToValidLabel`, `icon.rs` — autorun.inf, extended label |
| FR-17 | Progress %, MB/s, বাকি সময় | ✅ | `write::Progress`, `speed.rs`; GUI progress wiring আছে |
| FR-18 | Cancel | ✅ | Cancel পথ আছে; "incomplete" চিহ্নিতকরণ integration test-এ যাচাই বাকি (Phase 63) |
| FR-19 | Verify-after-write | ✅ | `write::verify_after_write` — SHA-256; GUI wiring ধাপ ১-এ ঠিক হয়েছে |
| FR-20 | Log + Save Log | ✅ | `log.rs` — `save_log`, `log_header`, `format_log_line` |
| FR-21 | Bad-block check | ✅ | `badblocks.rs` — RW pattern, 1/2/4 pass, bad-range রিপোর্ট |
| FR-22–FR-28 | WUE dialog, ৬ bypass | ✅ | `wue.rs` — ৬ option + `build_autounattend_xml`; `windows::wue_ext` — WinPE, LabConfig |
| FR-29 | POPCNT/SSE4.2 bypass নয় | ✅ | PRD-তে সীমা লেখা; UI-তে সতর্কতা লেখা বাকি যাচাই (Phase 54/57) |
| FR-30 | Bypass = "unsupported" সতর্কতা | ✅ | Dialog-এ সতর্কতা; Phase 14-এর চূড়ান্ত সিদ্ধান্ত (F-10) এখনো খোলা |
| FR-31 | MBR boot record | ✅ | `format_ext::WritePBR`/`WriteSBR` (ms-sys টেবিল + payload) |
| FR-32 | GPT + UEFI boot | ◐ আংশিক | GPT + EFI ফাইল ✅; UEFI:NTFS অংশ FR-13-এর ফাঁকের ওপর নির্ভরশীল |
| FR-33 | Secure Boot (MOK নয়) | ✅ | `secureboot.rs` — dbx/SBAT/SVN, `WinVerifyTrust`; ISO-র নিজের signed bootloader ব্যবহারের নীতি |
| FR-34 | Runtime UEFI validation | ✅ | Rufus 4.16-এর মতো runtime validation-এর port আছে (`secureboot.rs`); VM test বাকি |
| FR-35 | Main screen layout same-to-same | ✅ | `windows::app` + `dialogs` — Rufus layout; Figma ৮ screen-এর সঙ্গে মিল |
| FR-36 | Tall window | ✅ | Design spec-এ tall layout; 700 px frame, 38 px padding |
| FR-37 | Black theme + White Mode | ✅ | `windows::theme` + `darkmode_ext` + `dwm`; system-based default |
| FR-38 | Crow logo | ✅ | KalaBoot-এর নিজের asset; Figma-তে সাদা/কালো কাক |
| FR-39 | Settings screen | ✅ | `settings.rs` + `windows::dialogs` Settings; সংরক্ষণের জায়গা (F-12) এখনো সিদ্ধান্তহীন |
| FR-40 | ভাষা বাংলা + ইংরেজি | ◐ আংশিক | `windows::locales` + `i18n` + `core::locfile` — ৩৮ locale, ১৫,৯৭৬ key/value; বাংলা অনুবাদের সম্পূর্ণতা Phase 69-এ যাচাই বাকি |

## NFR Traceability (সংক্ষেপ)

| NFR | অবস্থা |
|---|---|
| NFR-01 <১০ MB | ✅ Linux release binary: GUI ৩৬০ KB, CLI ৮৮৪ KB (production-ready-report) — Windows .exe মাপা হয়নি |
| NFR-02 <১০০ MB memory | ⏳ মাপা হয়নি — Phase 67-এ মাপা হবে |
| NFR-03 গতি (Rufus-এর কাছাকাছি) | ⏳ মাপা হয়নি — Phase 67 |
| NFR-04 Startup <২ সেকেন্ড | ⏳ মাপা হয়নি — Phase 67 |
| NFR-05 ভুল ডিস্ক ০ | ✅ কোডে prevention (`is_safe_target`); VM test বাকি |
| NFR-06 ISO parser bounded/fuzzed | ◐ parser আছে, fixture ISO-তে crash test আছে; fuzzing (Phase 66) বাকি |
| NFR-07 Supply chain (SBOM, audit) | ◐ SBOM তৈরি (৮২ প্যাকেজ); `cargo audit` চালানো যায়নি (tool ইনস্টল নেই) |
| NFR-08 WCAG 2.2 contrast | ✅ token-এ পাস (Agent 14) |
| NFR-09 Keyboard/screen reader | ✅ `windows::uia` — পূর্ণ UIA provider; NVDA test বাকি (Phase 68) |
| NFR-10 Reliability (verify/boot ১০০%) | ⏳ VM test বাকি (Phase 65) |
| NFR-11 Telemetry default OFF | ✅ নীতি; network traffic যাচাই বাকি (Phase 70/75) |
| NFR-12 Portable single .exe | ✅ নকশা; Windows build মাপা হয়নি |
| NFR-13 Rust-only, native GUI | ✅ কোনো web UI/Tauri/egui নেই (Agent 19) |
| NFR-14 GPLv3 1:1 port | ✅ license `GPL-3.0-only`; port 30/30 ফাইল (Agent 16); attribution যাচাই Phase 72/82-এ |

## সবচেয়ে বড় ফাঁক

1. **FR-13 (UEFI:NTFS):** split লেখে কিন্তু data partition format করে না, bootloader blob নেই — Phase 31 spike-এর সিদ্ধান্তের "প্রথম পথ" (Rufus `uefi-ntfs.img`-এর port) এখনো খোলা।
2. **PRD এখনো Draft:** Phase 7/8/9 শেষ (2026-12-24) — কিন্তু PRD ফাইলে এখনো "Phase 7/8/9 PENDING" নোট ও Draft লেখা। Phase 11–19 ডকের §৯-এর O-01, O-02, O-03 এখন বন্ধ করা যায় — PRD finalization pass বাকি।
3. **F-10 (TPM bypass চূড়ান্ত সিদ্ধান্ত), F-11 (update/telemetry FR), F-12 (settings-এর জায়গা)** — Phase 14-এর সিদ্ধান্ত এখনো খোলা।
