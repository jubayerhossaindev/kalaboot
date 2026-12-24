# Agent 10 — Uninstaller / Cleanup (আনইনস্টলার)

> Group 1 · ১০০-agent run · ২০২৬-১২-২৪ · ভিত্তি: `src/settings.rs` (`settings_path`, portable শনাক্তকরণ), `docs/60-agents-run/group-1/10-uninstaller.md`

## ১. এই run-এ যা হলো — Installer আসার পর cleanup তালিকা আপডেট

আগের run-এ KalaBoot ছিল শুধু portable exe — তাই uninstall মানে ফাইল মোছা। এই run-এ Agent 12 NSIS installer draft করেছে, তাই cleanup তালিকায় **installer-এর লেখা জিনিসগুলো যোগ** হলো। মূল নীতি অপরিবর্তিত: ব্যবহারকারীর ISO/ডাউনলোড ফাইল কখনো মোছা হবে না।

## ২. KalaBoot যা যা লেখে (আপডেট করা তালিকা)

| # | জিনিস | অবস্থান | মোছার নিয়ম |
|---|---|---|---|
| 1 | এক্সিকিউটেবল (portable) | ব্যবহারকারী যেখানে রেখেছেন | ফাইল মুছলেই আনইনস্টল |
| 2 | সেটিংস — portable | exe-র পাশে `kalaboot.ini` | exe মুছলে সঙ্গে মুছবে (ব্যবহারকারী চাইলে) |
| 3 | সেটিংস — installed | `%APPDATA%\KalaBoot\kalaboot.ini` | Uninstaller মুছে দেবে |
| 4 | প্রোগ্রাম ফাইল (installer) | `%ProgramFiles%\KalaBoot\` — `kalaboot.exe` + `LICENSE.txt` + `README` | Uninstaller সব মুছে দেবে |
| 5 | Shortcut | Start Menu (+ ঐচ্ছিক Desktop) | Uninstaller মুছে দেবে |
| 6 | Uninstall registry entry | `HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\KalaBoot` (NSIS লেখে) | Uninstaller মুছে দেবে |
| 7 | লগ ফাইল | ব্যবহারকারী যেখানে সংরক্ষণ করেন | মুছবে না — ব্যবহারকারীর ফাইল |
| 8 | ডাউনলোড করা ISO/DBX | ব্যবহারকারীর বাছা ফোল্ডার / app-data `files` | মুছবে না — ব্যবহারকারীর ফাইল; DBX সংরক্ষণের জায়গা এখনো ঠিক হয়নি (Agent 6 দেখুন) |
| 9 | Registry (অন্য) | KalaBoot নিজে আর কোনো registry key লেখে না | — |

## ৩. Uninstaller-এর আচরণ (NSIS draft-এর সঙ্গে মিলিয়ে)

1. চলমান `kalaboot.exe` থাকলে বন্ধ করতে বলবে, নইলে uninstall থামবে।
2. ফাইল + shortcut + uninstall entry মুছবে; `kalaboot.ini` (installed) মুছবে — তবে ব্যবহারকারীকে জিজ্ঞেস করবে সেটিংস রাখতে চান কিনা (ঐচ্ছিক)।
3. ব্যবহারকারীর ISO, ডাউনলোড, লগ ছোঁবে না।
4. Portable exe-র ক্ষেত্রে কোনো uninstaller নেই — ফাইল মুছে ফেললেই হয় (এটাই Rufus-এর মতো আচরণ)।

## ৪. বাকি

- [ ] NSIS স্ক্রিপ্টে uninstall section লেখা হলে এই তালিকার সঙ্গে মিলিয়ে যাচাই (Agent 12-এর `kalaboot.nsi` দেখুন)।
- [ ] Windows-এ আসল install → uninstall চালিয়ে যাচাই।
