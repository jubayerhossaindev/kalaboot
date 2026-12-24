# Volume label auto-detect fix — report (2026-12-24)

## User question
"volume level auto decte hoina keno?" (2026-12-24 17:42 Dhaka)

## Root cause (confirmed by code inspection)
- `analyse_iso` read the ISO 9660 Primary Volume Descriptor volume id
  (`pvd[40..72]`) but threw it away: `let _volume_id = ...`.
- `IsoInfo` had no `volume_label` field at all.
- The GUI (`WM_APP_ISO_ANALYSED` in `app.rs`) therefore built the label
  only from the ISO **file name** (file stem, upper-cased,
  alphanumeric + `_`, truncated to 11 chars).
- Rufus uses the ISO's own volume id as the label. So a file named
  `Win11_22H2_EnglishInternational_x64.iso` produced a label from the
  file name, never from inside the ISO. (In the user's screenshot no ISO
  was selected at all, so the default `WINDOWS11_23H2` was showing.)

## Fix
- `crates/kalaboot-core/src/iso.rs`
  - `IsoInfo` gains `volume_label: String` — the PVD volume id, trimmed.
  - `analyse_iso` now keeps it instead of discarding it.
  - `ascii_field` now also trims NUL padding, not just whitespace
    (a test ISO padded with NULs exposed this: the raw field came back
    as `"TESTVOL\0\0..."`).
  - Test: `analyse_synthetic_windows_iso` now asserts
    `info.volume_label == "TESTVOL"`.
- `crates/kalaboot-windows/src/app.rs` (`WM_APP_ISO_ANALYSED`)
  - Label source order: ISO volume id first, file stem only as fallback
    when the image carries no volume id. Same Rufus-style sanitising
    as before (upper-case, alphanumeric + `_`, max 11 chars).

## Verification (2026-12-24 evening, local)
- `cargo fmt --all` — pass
- `cargo test -p kalaboot-core --lib` — 385 passed, 0 failed
- `cargo test -p kalaboot-windows` — 97 passed, 0 failed
- `cargo test --workspace` — all suites pass
- `cargo clippy -p kalaboot-windows --all-targets` (Linux) — 0 errors
- `cargo clippy -p kalaboot-windows --target x86_64-pc-windows-msvc --all-targets` — 0 errors

## Status
- Committed locally on top of `7b04de4` (UI layout fix).
- **NOT pushed**: the GitHub token expired; the push waits for the user
  to complete device authorisation (code `D5B7-43DC` expired after
  15 minutes at 18:36 Dhaka). Once authorised, this commit goes out
  together with `7b04de4`, then CI builds the new exe for real-Windows
  testing.
- Real-Windows proof still pending: select a real Windows ISO and check
  the Volume label field shows the ISO's own volume id, not the file name.
