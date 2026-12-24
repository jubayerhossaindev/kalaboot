# kalaboot-windows — KalaBoot Native Windows GUI

Native Win32 GUI for KalaBoot — Bootable USB Creator. Raw Win32 controls
via the `windows` crate. **No web UI, no Tauri, no egui.** Rust edition
2021, binary name `kalaboot`.

## UI spec (approved, same-to-same — no redesign)

- Sources: `docs/phase-10-prd-draft.md`, `docs/ui/design-tokens.md`,
  `docs/ui/kalaboot-final-ui-approved.webp`,
  `docs/ui/kalaboot-dark-mode.webp`, `docs/ui/kalaboot-white-mode.webp`,
  Figma space "KalaBoot Figma UI" (8 screens).
- Tall window. Header: white/black crow logo (drawn with GDI — KalaBoot's
  own mark, no copied assets) + "KalaBoot" / "Bootable USB Creator" +
  `v1.0.0` top-right.
- Drive Properties: Device combo. Boot selection: ISO combo + SELECT
  button. Image option, Partition scheme GPT/MBR, Target system
  UEFI (non-CSM)/BIOS, Format Options: Volume label, File system
  NTFS/FAT32, Cluster size 4096 bytes (Default), Quick format (checked),
  Create extended label (checked), Check device for bad blocks 1 pass
  (unchecked).
- Status: **rectangular** green progress bar with centred text
  (`READY`, `Verifying SHA-256…`, `Copying ISO files: 86.0%`, …).
  START left, CANCEL right. Log area, bottom file path + MB/s + ETA +
  timer line, version footer `v1.0.0 • WCAG 2.2 AA`.
- Colours: green `#0B6E2F` only (white text 6.39:1, WCAG AA). Black theme
  `#0A0A0A` + White mode `#FFFFFF`, system theme by default, user can
  override (◐ button / Settings). Danger red `#C81E1E`, warning yellow
  `#FFC400`. Banned greens are never used (see `src/theme.rs`).
- One status at a time (KB-UI-12): `READY → Verifying SHA-256 →
  Writing …% → Verifying → Done / READY`.

## Safety rules (enforced in `src/state.rs`, unit-tested)

- A system disk (or any non-removable disk) is **blocked**: red danger
  panel `BLOCKED — SYSTEM DISK`, START disabled. `kalaboot-core::write_dd`
  refuses it a second time.
- START stays disabled until the ISO's SHA-256 has **PASSED**.
  Verifying or FAILED → START disabled. A new ISO resets verification.
- Cancel mid-write leaves the disk marked `CANCELLED — INCOMPLETE`,
  never shown as good.

## Dialogs

- **WARNING** — `ALL DATA WILL BE DESTROYED` + disk name / size / serial
  + OK / Cancel. Header strip is warning yellow `#FFC400`.
- **Windows User Experience** — 6 LabConfig/OOBE bypass options, warned
  opt-in. States that the CPU POPCNT/SSE4.2 requirement (Windows 11
  24H2+) **cannot** be bypassed.
- **Checksum** — MD5 / SHA-1 / SHA-256 / SHA-512 rows with a Copy button.
- **Settings** — theme (System/Black/White), language, telemetry
  (off by default).

## Layout of the code

| File | What |
|---|---|
| `src/main.rs` | Entry point. On non-Windows prints that the GUI needs Windows and exits. |
| `src/theme.rs` | Design tokens — single source of truth (`#0B6E2F`, `#C81E1E`, `#FFC400`, …). No Win32. |
| `src/state.rs` | Platform-independent state + safety rules + Auto Mode. Unit-tested on Linux. |
| `src/app.rs` | Win32 main window, controls, owner-draw START/CANCEL, custom rectangular progress bar, worker threads, message loop. |
| `src/dialogs.rs` | Modal WARNING / WUE / checksum / settings dialogs. |
| `src/winutil.rs` | Wide-string, combo/checkbox/font/clipboard helpers. |

`kalaboot-core` is used through exactly the contract in `Cargo.toml`:
`Disk`, `list_disks`, `is_safe_target`, `IsoInfo`, `analyse_iso`,
`sha256_file`, `Progress`, `write_dd`. Nothing else is assumed.

## Build

```sh
# On Windows (builds the real GUI):
cargo build --release            # produces target/release/kalaboot.exe

# On Linux (verifies the non-Windows stub + state tests only):
cargo check -p kalaboot-windows
cargo test -p kalaboot-windows

# Type-check the Win32 code from Linux (needs the windows-gnu target):
cargo check -p kalaboot-windows --target x86_64-pc-windows-gnu
```

The GUI **does not run on Linux** — the Linux binary only prints that
Windows is required. `cargo fmt` keeps the formatting.

## Known gaps (honest)

- **Checksum dialog:** MD5 / SHA-1 / SHA-512 rows show `—`. The
  `kalaboot-core` contract in this phase exposes only `sha256_file`, so
  only SHA-256 is a real computed value. The dialog says so, and the
  rows will fill in once core adds a hash API for them.
- **Verify-after-write:** `Status::VerifyingAfterWrite` exists in the
  state machine, but the post-write verify step is a later phase — the
  task's core contract lists only `sha256_file` / `write_dd`, so the GUI
  does not invent a verify call here. The write thread reports Done
  when `write_dd` returns `Ok`.
- The crow logo is drawn with GDI shapes (ellipse + polygons), not the
  Figma vector asset — same silhouette, no copied asset.
