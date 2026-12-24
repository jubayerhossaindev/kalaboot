# Agent 4 — Settings (Group 5)

## Settings dialog-এর spec

Dialog-টি main window-এর নিচের গিয়ার (⚙) আইকন থেকে খুলবে। Black/White
দুটো থিমেই একই layout, WCAG 2.2 contrast।

| Section | Setting | Default | নোট |
|---|---|---|---|
| Appearance | Theme: System / Black / White | System | OS theme অনুসরণ (user সিদ্ধান্ত 2026-12-24) |
| Appearance | Language | OS ভাষা | en, bn; না থাকলে en |
| General | Show tutorial on first run | ON | প্রথমবার interactive tutorial (Agent 5) |
| General | Check for updates on startup | OFF | OFF মানেই কোনো network নয় |
| Safety | Verify ISO SHA-256 before START | ON | OFF করলে সতর্কবার্তা দেখাবে |
| Format | Quick format | ON | অনুমোদিত UI অনুযায়ী |
| Format | Create extended label and icon files | ON | অনুমোদিত UI অনুযায়ী |
| Format | Check device for bad blocks | OFF | ON হলে passes 1–4 |
| Format | Bad-block passes | 1 | 1–4 |
| Advanced | Log level: error / info / debug | info | |
| Advanced | Reset to defaults | — | সব default-এ ফেরায় + audit-এ লেখে |

## Core-এ সংরক্ষণের design (বাস্তবায়ন করা হয়েছে)

- ফাইল: `crates/kalaboot-core/src/settings.rs` — `Settings` struct,
  `ThemeMode::{System, Black, White}`, `to_text` / `from_text` /
  `load` / `save`, `settings_path(exe_dir)`।
- ফরম্যাট: plain `key=value` text, `# KalaBoot settings v1` হেডার।
  নতুন dependency নেই (serde/toml নয়) — ফাইল হাতে সম্পাদনযোগ্য।
- নষ্ট লাইন skip করা হয়, পুরো settings মোছা হয় না; অজানা key উপেক্ষা
  করা হয় (forward-compatible); সীমার বাইরের মান default-এ ফেরে।
- অবস্থান: Agent 3 অনুযায়ী — portable হলে exe-র পাশে `kalaboot.ini`,
  নইলে `%APPDATA%\KalaBoot\kalaboot.ini` (Linux/macOS: `~/.config/kalaboot/`)।
- Settings বদল audit trail-এ যায় (`settings_changed`, Agent 8)।

## পরীক্ষা

- 13টি unit test-এর মধ্যে settings-এর 5টি পাস (standalone harness-এ,
  `/tmp/kb-g5-test`): defaults, round-trip, corrupt-line সহনশীলতা,
  save/load, portable শনাক্তকরণ।
- সীমা: in-tree `cargo test -p kalaboot-core --lib` আগে থেকেই ভাঙা
  (`net.rs` / `locfile.rs`-এ test-profile-এর compile error) — তাই
  standalone harness-এ চালানো হয়েছে; `cargo check -p kalaboot-core` পাস।

## বাকি

- GUI-তে Settings dialog বসানো (spec আছে, UI code বাকি)।
- Startup-এ settings load করে theme/language প্রয়োগ করা।
