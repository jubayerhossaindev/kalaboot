# Agent 3 — Portable Mode (Group 3, 100-agent run)

তারিখ: 2026-12-24 | ভিত্তি: Group 5-এর `60-agents-run/group-5/03-portable-mode.md`

## এই রানে যা যাচাই করা হয়েছে

- **Portable শনাক্তকরণের কোড আবার পড়া + টেস্ট চালানো হয়েছে:**
  `settings.rs`-এ `settings_path(exe_dir)` — exe-র পাশে `kalaboot.ini`
  থাকলে portable, নইলে `%APPDATA%\KalaBoot\kalaboot.ini` (Windows) /
  `~/.config/kalaboot/kalaboot.ini` (Linux/macOS)।
- **নতুন টেস্ট পাস:** `Settings::load_for_exe` (Agent 4) — portable ini
  থাকলে সেটাই পড়ে (`theme=white`, `language=bn` যাচাই), না থাকলে defaults।
  Settings filter-এ **৯টি টেস্ট পাস, ০ ফেল**।
- **নতুন:** audit log-ও settings ফাইলের পাশে যায় — `audit_log_path()`
  (Agent 8)। Portable হলে audit log-ও exe-র পাশে থাকবে, installed হলে
  config ডিরেক্টরিতে। দুই ফাইল কখনো আলাদা জায়গায় যাবে না।

## রেপো রুটের portable exe যাচাই

- `kalaboot-portable.exe` (রেপো রুটে): PE32+ GUI x86-64, **1,001,690 B**,
  24 Dec 01:34-এর build। `target/release/kalaboot` (364,568 B) থেকে আকারে
  আলাদা — ভিন্ন profile/build-এর artifact বলে মনে হয়; কোনটি "আসল" portable
  release artifact, তা রিলিজ প্রক্রিয়ায় স্পষ্ট করতে হবে (একটি মাত্র
  portable exe থাকা উচিত, নাম ও উৎস নির্দিষ্ট করে)।

## নিয়ম (অপরিবর্তিত, আবার যাচাই করা)

| অবস্থা | settings ফাইল | audit log |
|---|---|---|
| exe-র পাশে `kalaboot.ini` আছে | exe-র পাশের `kalaboot.ini` | exe-র পাশে `kalaboot-audit.log` |
| নেই (installed) | `%APPDATA%\KalaBoot\kalaboot.ini` / `~/.config/kalaboot/kalaboot.ini` | settings-এর পাশে |

- Portable exe কোনো registry / AppData লেখে না; USB-তে নিয়ে গেলে settings
  সঙ্গে যায়। Uninstall মানে ফোল্ডার মুছে ফেলা।

## বাকি (সৎভাবে)

- **Windows-এ live যাচাই হয়নি:** portable exe + `kalaboot.ini` এক ফোল্ডারে
  রেখে চালিয়ে দেখা বাকি যে আসলেই ওই ini পড়ে (কোড পড়ে + Linux টেস্টে
  যাচাই হয়েছে, Windows-এ নয়)।
- রেপো রুটের `kalaboot-portable.exe` বনাম `target/release/kalaboot` —
  কোনটি প্রকাশিত artifact হবে, তা ঠিক করা বাকি।
