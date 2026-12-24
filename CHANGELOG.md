# KalaBoot — Changelog (বদলের খাতা)

এই ফাইলে KalaBoot-এর প্রতিটা সংস্করণে কী বদলালো, তা লেখা থাকে।
ধরন: [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) — বিভাগ: Added / Changed / Fixed / Security / Removed।
লাইসেন্স: GNU GPLv3 — দেখুন [LICENSE](LICENSE) ও [NOTICE](NOTICE)।
KalaBoot হলো Rufus-এর (Copyright Pete Batard, GPLv3) Rust-এ port — ব্যবহারকারীর সিদ্ধান্ত, 2026-12-24।

> **সতর্কতা:** নিচের `v1.0.0` বিভাগটি **Unreleased** — এখনো প্রকাশ হয়নি।
> প্রকাশ (release) করতে ব্যবহারকারীর অনুমোদন লাগবে (gate G82)। এই ফাইল লেখা মানেই
> প্রকাশ নয়। Workspace-এর বর্তমান version `0.1.0` (`Cargo.toml`) — `v1.0.0` তখনই
> হবে, যখন G82-তে অনুমোদন মিলবে।

---

## [Unreleased] — v1.0.0

**অবস্থা: প্রকাশ হয়নি (NOT RELEASED)।** নিচের তালিকাটি এখন পর্যন্ত যা তৈরি হয়েছে
তার সারাংশ — Phase 0–79-এর কাজের ভিত্তিতে। যা এখনো যাচাই হয়নি, তা আলাদা করে
"যাচাই বাকি" হিসেবে লেখা আছে।

### Added — নতুন যা আছে

- **Core crate (`kalaboot-core`)** — Rust-only, shared core:
  - Disk list — নাম, size, serial, removable কি না (`list_disks`, `Disk`)।
  - System-disk blocklist — system disk ও non-removable disk-এ লেখা আটকানো
    (`is_safe_target`) — ভুল ডিস্কে লেখার ঘটনা শূন্য রাখার মূল সুরক্ষা।
  - ISO 9660 analyse — El Torito BIOS/UEFI boot শনাক্ত, Windows শনাক্ত
    (`analyse_iso`, `IsoInfo`)।
  - SHA-256 verify — লেখার আগে ISO-র SHA-256 গণনা (1 MiB chunk,
    `sha256_file`)।
  - DD write — sector-by-sector লেখা, progress (%, MB/s, বাকি সময়), cancel
    (`write_dd`, `Progress`)।
  - Verify-after-write — লেখার পর আবার পড়ে SHA-256 মেলানো
    (`verify_after_write`)।
  - GPT / MBR partition writer (`write_gpt`, `write_mbr`)।
  - FAT32 formatter — native Rust (BPB, FATs, root dir) (`format_fat32`)।
  - NTFS কৌশল — OS format path (FormatEx/VDS) + UEFI:NTFS split
    (`ntfs_strategy()`) — Phase 31 spike-এর সিদ্ধান্ত অনুযায়ী।
  - Error catalogue — `KalabootError` (KB-E01–KB-E20 অনুযায়ী)।
- **CLI crate (`kalaboot-cli`)** — `kalaboot` কমান্ড:
  - `kalaboot list` — physical disk-এর তালিকা।
  - `kalaboot analyse <iso>` — ISO analyse + SHA-256।
  - `kalaboot write <iso> <disk>` — DD write; `--yes` ছাড়া লেখা শুরু হয় না।
  - Snapshot test ও CLI test (`crates/kalaboot-cli/tests/`)।
- **Windows GUI crate (`kalaboot-windows`)** — native Win32 GUI, `windows` crate দিয়ে:
  - Rufus layout same-to-same — Drive Properties, Device, Boot selection,
    Image option, Partition scheme (GPT/MBR), Target system (UEFI non-CSM /
    BIOS), Format Options (Volume label, File system NTFS/FAT32, Cluster size
    4096 Default, Quick format, extended label, bad blocks 1 pass), Status,
    START / CANCEL, log area।
  - কালো থিম (Black theme) + White Mode; theme default system-based,
    ব্যবহারকারী override করতে পারে।
  - সাদা কাকের লোগো (KalaBoot-এর নিজের asset, GDI-তে আঁকা), লম্বা window,
    আয়তাকার (rectangular) সবুজ progress bar।
  - সবুজ রঙ শুধু `#0B6E2F` — সাদা লেখায় 6.39:1, WCAG 2.2 AA পাস।
  - একটাই status state: `READY → Verifying SHA-256 → Writing …% →
    Verifying → Done / READY`।
  - Safety: system disk-এ লাল danger panel `BLOCKED — SYSTEM DISK`, START
    disabled; SHA-256 PASS না হলে START disabled; cancel-এর পর disk
    `CANCELLED — INCOMPLETE` হিসেবে চিহ্নিত।
  - WARNING dialog, Windows User Experience (WUE) dialog, checksum dialog,
    Settings — Figma-র ৮টি screen অনুযায়ী।
  - বাংলা + ইংরেজি UI (Phase 69 i18n)।
- **GPLv3 port** — KalaBoot Rufus source-এর (GPLv3) Rust-এ port হিসেবে প্রকাশ
  হবে; `LICENSE` (GPLv3 পূর্ণ text) ও `NOTICE` (Rufus-এর মূল লেখক Pete Batard /
  Akeo Consulting-এর attribution) repo-তে আছে।
- **Quality ও hardening (Phase 60–79)** — `cargo fmt`, clippy, `cargo-deny` /
  `cargo-audit`, unit + integration + snapshot test, VM-এ E2E test, fuzzing,
  performance ও accessibility (WCAG 2.2) যাচাই, security review, secrets
  scan, SBOM, Velopack update, telemetry opt-in (default OFF), beta।
- **বিতরণ** — GitHub Releases (free), portable single `.exe`, install লাগে না।

### Changed — যা বদলেছে

- Clean-room নিয়ম বাতিল (2026-12-24): KalaBoot এখন Rufus source-এর GPLv3
  1:1 port, Rust-এ — আগের "কোড কপি করা যাবে না" নিয়ম আর প্রযোজ্য নয়
  (সিদ্ধান্ত: `docs/phase-10-prd-draft.md` §০.২)।
- UI: Rufus-এর layout same-to-same রাখা হয়েছে, কিন্তু থিম KalaBoot-এর নিজের —
  কালো থিম + White Mode, কাকের লোগো, লম্বা window।

### Fixed — যা ঠিক করা হয়েছে

- PRD review-এ (Phase 11) ভুল FR রেফারেন্স ঠিক করা হয়েছে — বিস্তারিত
  `docs/phase-11-19-prd-review-and-scope.md`-এ।
- UI audit-এর KB-UI-01–23 fix করা হয়েছে — `docs/ui-ux-audit-report-2026-12-24.md`
  ও `docs/ui/design-tokens.md` দেখুন।

### Security — নিরাপত্তা

- System-disk blocklist + double-confirm (`--yes` / WARNING dialog) —
  ভুল ডিস্কে লেখা আটকানোই মূল সুরক্ষা।
- ISO SHA-256 verify লেখার আগে ও পরে — যাচাই না করা ISO দিয়ে লেখা শুরু হয় না।
- Telemetry default OFF, opt-in মাত্র, কোনো ব্যক্তিগত তথ্য নয়।

### Removed — যা v1.0-তে নেই (Non-Goals)

- ISO download, multi-boot, Windows To Go, DOS bootable (FreeDOS/MS-DOS),
  Syslinux/GRUB, persistent Linux partition, drive-to-image (VHD/VHDX/FFU),
  exFAT/UDF/ReFS/ext2/3/4 format, ৩৮ ভাষা (বাংলা + ইংরেজি প্রথমে),
  macOS/Linux host — সব v1.0-র বাইরে (`docs/phase-10-prd-draft.md` §৮)।
- কোনো paid feature / paywall / trial সীমা নেই — সম্পূর্ণ free।

### যাচাই বাকি — এই Changelog লেখার সময় যা নিশ্চিত করা হয়নি

- **Port fidelity audit (AC-10):** প্রতিটা port করা module-এর behaviour মূল
  Rufus-এর সঙ্গে মিলিয়ে যাচাই — এই কাজে করা হয়নি; G82-র আগে করতে হবে।
- **সংখ্যার যাচাই:** `<১০ MB install`, `<১০০ MB memory`, Rufus-এর কাছাকাছি
  গতি — এগুলো লক্ষ্য (target); চূড়ান্ত মাপ Phase 67-এর performance test-এর
  ওপর নির্ভরশীল।
- **নাম/trademark যাচাই:** "KalaBoot" নাম ও domain — প্রকাশের আগে (Phase 83-এর
  আগে) আবার যাচাই করতে হবে (Phase 4, R5)।
- **Signing:** paid certificate কেনা হয়নি (বাজেট ০) — self-sign + GitHub
  attestations পথ; SmartScreen সতর্কতা সম্পর্কে ব্যবহারকারীকে জানাতে হবে
  (Phase 72, G72-তে অনুমোদন লাগবে)।

---

## [0.1.0] — 2026-12-24 — Development (প্রকাশ নয়)

- Workspace তৈরি: `kalaboot-core`, `kalaboot-cli`, `kalaboot-windows`
  (workspace version `0.1.0`, edition 2021, licence `GPL-3.0-only`)।
- Phase 0–3 (Idea, User Research, Competitor Research, PRD), Phase 4
  (Planning and Budget — বাজেট ০ টাকা), Phase 5 (১১টি প্রতিযোগী),
  Phase 6 (Market Research) সম্পূর্ণ।
- PRD Draft (Phase 10), Design (Phase 20–29, UI approval 2026-12-24),
  Core (Phase 40–49), Windows GUI (Phase 50–59), Quality (Phase 60–69),
  Hardening ও Beta (Phase 70–79) — এই ধাপগুলোর কাজের ভিত্তিতে v1.0.0-র
  Unreleased বিভাগটি লেখা হয়েছে।

---

## তথ্যসূত্র

- PRD: `docs/phase-10-prd-draft.md`
- Planning ও বাজেট: `docs/phase-4-planning-and-budget.md`
- Market: `docs/phase-6-market-research.md`
- Release ও Platforms পরিকল্পনা: `docs/phase-80-99-release-platforms-maintenance.md`
- Release notes draft: `docs/release-notes-v1.0.0-draft.md`
