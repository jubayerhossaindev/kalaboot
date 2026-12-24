# Agent 3 — Portable Mode (Group 5)

## সিদ্ধান্ত

- KalaBoot শুধু portable exe হবে — কোনো installer নেই, কোনো install ধাপ নেই।
  Rufus-এর portable ধাঁচেই: exe ডাউনলোড → চালাও → শেষ।
- একটাই ফাইল বিতরণ: `KalaBoot-v1.0.0.exe` (Windows x64)। কোনো DLL, sidecar
  বা registry লেখা নেই।

## Settings কোথায় থাকবে

| অবস্থা | settings ফাইল | log/audit |
|---|---|---|
| Portable (exe-র পাশে `kalaboot.ini` আছে) | exe-র পাশে `kalaboot.ini` | exe-র পাশে `kalaboot.log`, `kalaboot-audit.log` |
| Installed/প্রথম চালানো (পাশে ini নেই) | `%APPDATA%\KalaBoot\kalaboot.ini` | `%APPDATA%\KalaBoot\` |
| Linux/macOS (ভবিষ্যৎ) | `~/.config/kalaboot/kalaboot.ini` | `~/.config/kalaboot/` |

নিয়ম: exe-র পাশে `kalaboot.ini` থাকলেই portable ধরা হবে — ব্যবহারকারী
একটা খালি `kalaboot.ini` বানিয়ে যেকোনো copy-কে portable করতে পারবে।
USB stick-এ exe + ini রাখলে settings stick-এর সঙ্গেই ঘুরবে।

## বাস্তবায়ন (কোডে করা হয়েছে)

- `crates/kalaboot-core/src/settings.rs`: `settings_path(exe_dir)` —
  portable ini থাকলে সেটাই, নইলে platform config dir। `Settings::load/save`
  (plain `key=value`, নতুন dependency নেই)।
- Portable শনাক্তকরণের unit test আছে (`portable_ini_next_to_exe_wins`)।

## যা করবে না

- Registry-তে কিছু লিখবে না; Start Menu/Desktop shortcut বানাবে না।
- Uninstall-এর দরকার নেই — ফাইল মুছলেই শেষ; `%APPDATA%` copy-র ক্ষেত্রে
  `kalaboot.ini` মুছে দিলেই settings মুছে যায়।
- Portable copy কখনো `%APPDATA%`-তে লিখবে না (নইলে USB-তে ঘোরার অর্থ নেই)।

## বাকি

- GUI (`kalaboot-windows`) থেকে `settings_path` ডেকে startup-এ settings
  load করা — এখনো বসানো হয়নি।
- "Portable" চিহ্ন (যেমন About dialog-এ "Portable mode") দেখানো — বাকি।
