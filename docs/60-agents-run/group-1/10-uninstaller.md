# Agent 10 — Uninstaller / Cleanup Design (আনইনস্টলার)

**তারিখ:** 2026-12-24 · **Group 1** · ভিত্তি: `crates/kalaboot-core/src/settings.rs`
(`settings_path`, `kalaboot.ini`), `crates/kalaboot-windows/src/dialogs.rs`
("Portable, no installation"), Rufus locales MSG_248/249 (registry keys মুছে ফেলা)

## ১. মূল সত্য: KalaBoot portable — কোনো ইনস্টলার নেই

KalaBoot একটাই portable `.exe`। Rufus-এর মতোই: চালালেই চলে,
আনইনস্টল করতে ফাইল মুছে ফেললেই হয়। তাই "uninstaller" মানে
আলাদা আনইনস্টল প্রোগ্রাম নয় — **cleanup পদ্ধতি**: কী কী জায়গায়
KalaBoot কিছু লিখে, আর সেগুলো কীভাবে সম্পূর্ণ মুছতে হয়।

## ২. KalaBoot যা যা লেখে (মুছতে হবে এমন সবকিছু)

| # | জিনিস | অবস্থান | কখন তৈরি হয় |
|---|---|---|---|
| 1 | এক্সিকিউটেবল | ব্যবহারকারী যেখানে রেখেছেন (`KalaBoot.exe`) | ডাউনলোড |
| 2 | সেটিংস — portable মোড | exe-র পাশে `kalaboot.ini` | `kalaboot.ini` exe-র পাশে থাকলে portable মোড; সেটিংস এখানেই লেখা হয় |
| 3 | সেটিংস — installed মোড | Windows: `%APPDATA%\KalaBoot\kalaboot.ini`; Linux/macOS: `$XDG_CONFIG_HOME/kalaboot/kalaboot.ini` বা `~/.config/kalaboot/kalaboot.ini` | exe-র পাশে `kalaboot.ini` না থাকলে |
| 4 | লগ ফাইল | ব্যবহারকারী যেখানে সংরক্ষণ করেন (Save log); ডিফল্টে কোথাও স্বয়ংক্রিয়ভাবে লেখা হয় না | ব্যবহারকারী Save করলে |
| 5 | ডাউনলোড করা ISO/ফাইল | ব্যবহারকারীর বাছা ডাউনলোড ফোল্ডার | FIDO/ISO ডাউনলোড করলে (KalaBoot নিজে মুছবে না — ব্যবহারকারীর ফাইল) |
| 6 | DBX আপডেট blob | (ভবিষ্যৎ — Agent 6 দেখুন) স্থানীয় DBX সংরক্ষণের জায়গা এখনো ঠিক হয়নি | ভবিষ্যতে |
| 7 | Registry | **কিছু লেখে না** (বর্তমান কোডে) | — |

**Registry নোট:** Rufus-এর locale-তে MSG_248/249 ("Application
registry keys successfully deleted / Failed to delete…") আছে — Rufus
নিজের registry key মুছতে পারে। KalaBoot-এর বর্তমান কোডে নিজস্ব
registry key লেখার জায়গা পাওয়া যায়নি; তবে Windows-এ চালানোর সময়
OS নিজে (যেমন MUI cache, RecentDocs) কিছু লিখতে পারে — সেগুলো
KalaBoot-এর নয়, মুছতে হবে না।

## ৩. Cleanup পদ্ধতি (design)

### ৩.১ ব্যবহারকারীর জন্য — হাতে করা (v1.0)
1. KalaBoot বন্ধ করুন (লেখা চললে শেষ হতে দিন বা Cancel করুন)।
2. `KalaBoot.exe` মুছে ফেলুন।
3. exe-র পাশে `kalaboot.ini` থাকলে সেটাও মুছে ফেলুন।
4. `%APPDATA%\KalaBoot\` ফোল্ডার থাকলে মুছে ফেলুন
   (File Explorer-এ `%APPDATA%\KalaBoot` লিখে Enter)।
5. লগ ফাইল সংরক্ষণ করে থাকলে সেটা মুছে ফেলুন (ঐচ্ছিক)।
6. USB স্টিকের কিছু মুছতে হবে না — KalaBoot স্টিকে স্থায়ী কিছু
   রাখে না; স্টিকের ডেটা শুধু লেখার সময় বদলায়।

### ৩.২ অ্যাপের ভেতরে — "Remove settings" (পরের ধাপের প্রস্তাব)
- Settings/About ডায়ালগে **"Delete settings and close"** বোতাম:
  `settings_path()` দিয়ে বর্তমান `kalaboot.ini`-র অবস্থান বের করে
  ফাইলটি মুছে ফেলে, তারপর অ্যাপ বন্ধ করে।
- মুছতে না পারলে স্পষ্ট ত্রুটি দেখাবে (Rufus MSG_249 ধাঁচে), চুপচাপ
  সফল দাবি করবে না।
- **কখনোই** ব্যবহারকারীর ISO/ডাউনলোড/USB ডেটা মুছবে না।

### ৩.৩ যাচাই তালিকা (cleanup-এর পর)
- [ ] exe নেই
- [ ] exe-র পাশে `kalaboot.ini` নেই
- [ ] `%APPDATA%\KalaBoot\` নেই (Windows) / `~/.config/kalaboot/` নেই (Linux)
- [ ] Registry-তে `KalaBoot` নামে নিজস্ব key নেই (regedit-এ খুঁজে দেখা)
- [ ] লগ ফাইল (যদি সংরক্ষণ করা হয়ে থাকে) মুছে ফেলা হয়েছে

## ৪. যা করবে না (নিরাপত্তা নিয়ম)

- ❌ অন্য প্রোগ্রামের ফাইল/সেটিংস মুছবে না।
- ❌ ব্যবহারকারীর ISO, ডাউনলোড, বা USB-র ডেটা মুছবে না।
- ❌ লেখা চলাকালীন cleanup চালাবে না (আগে লেখা শেষ/বাতিল করতে হবে)।
- ❌ Registry-র অন্য key স্পর্শ করবে না।
- ❌ নীরবে ব্যর্থ হবে না — মুছতে না পারলে কারণ জানাবে।

## ৫. বাকি

- [ ] "Delete settings" বোতামের UI wiring (`kalaboot-windows` dialogs)।
- [ ] Windows VM-এ হাতে cleanup পদ্ধতি পরীক্ষা (৩.১-এর ধাপগুলো)।
- [ ] DBX blob সংরক্ষণের জায়গা ঠিক হলে এই ডকে #6 আপডেট করা।
