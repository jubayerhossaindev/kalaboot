# Agent 12 — Installer (NSIS ইনস্টলার)

> Group 1 · ১০০-agent run · ২০২৬-১২-২৪ · ফাইল: `kalaboot.nsi` (এই ডিরেক্টরিতে, draft) · টুল: NSIS 3.x (free, open source)

## ১. এই run-এ যা হলো — NSIS স্ক্রিপ্ট draft লেখা হয়েছে

আগের run-এ শুধু design ছিল ("`scripts/installer/kalaboot.nsi` এখনো লেখা হয়নি")। এই run-এ draft স্ক্রিপ্ট লেখা হলো: `kalaboot.nsi` (এই ডিরেক্টরিতে)। **এটা draft — build করা হয়নি** (NSIS এই VM-এ নেই, Windows-এ build করতে হবে), আর signing নেই (বাজেট ০)।

## ২. স্ক্রিপ্টে যা আছে

- Install পথ: `%ProgramFiles%\KalaBoot` (বদলানো যায়); শুধু `kalaboot.exe` + `LICENSE.txt` + `README.md`।
- Shortcut: Start Menu (ডিফল্ট on), Desktop (ডিফল্ট off)।
- Uninstall entry + `Uninstall KalaBoot` — ফাইল, shortcut, registry entry মোছে; ব্যবহারকারীর ISO/লগ ছোঁয় না (Agent 10-এর তালিকার সঙ্গে মিলানো)।
- Portable শনাক্তকরণ: exe-র পাশে `kalaboot.ini` থাকলে portable (installer সেটা লেখে না)।
- কোনো bundleware/adware নেই; file association নেই (ইচ্ছাকৃত — ISO associate করা ঝুঁকিপূর্ণ)।
- সংস্করণ/নাম placeholder হিসেবে `1.0.0` — আসল release-এ বদলাতে হবে।

## ৩. বাকি

- [ ] Windows-এ NSIS দিয়ে build করে install → চালানো → uninstall পরীক্ষা।
- [ ] `scripts/installer/kalaboot.nsi`-এ আসল জায়গায় রাখা (এই draft এখন docs ডিরেক্টরিতে)।
- [ ] Signing — বাজেট ০ বলে v1.0-তে নয়; SmartScreen সতর্কবার্তা থাকবে (FAQ দেখুন)।
